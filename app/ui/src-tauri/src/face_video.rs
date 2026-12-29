//! The face video for the UI (ADR-077): choosing the best photo of each
//! day for a person, the user's picks, and making the video. The work is
//! in `keepsake_core::face_video`; choosing (it reads thumbnails) and
//! making run on a thread of their own, one at a time, and the UI polls
//! where they stand.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

use keepsake_core::ai::faces::primary;
use keepsake_core::ai::faces::strangers::Strangers;
use keepsake_core::ai::prints::Answers;
use keepsake_core::catalog::{AssetId, Catalog};
use keepsake_core::face_video::plan::{self, Mode, Plan};
use keepsake_core::face_video::{self, render, Picks, Quality, Scored};
use keepsake_core::render::{film, source, Cache, RenderTools, Variant};
use tauri::State;

use crate::api::{
    FaceVideoChoiceDto, FaceVideoDayDto, FaceVideoDaysDto, FaceVideoPhotoDto, FaceVideoPicksDto,
    FaceVideoStatusDto,
};
use crate::convert;
use crate::state::{err, AppState, CmdResult};

#[derive(Default)]
struct Job {
    phase: &'static str,
    person: Option<i64>,
    done: u64,
    total: u64,
    error: Option<String>,
    path: Option<String>,
    days: u64,
    skipped: u64,
    length_s: f32,
}

static JOB: LazyLock<Mutex<Job>> = LazyLock::new(|| {
    Mutex::new(Job {
        phase: "idle",
        ..Default::default()
    })
});
static CANCEL: AtomicBool = AtomicBool::new(false);
/// A person's scored photos, and those in which they are the primary face.
#[derive(Clone)]
struct Chosen {
    person: i64,
    scored: Vec<Scored>,
    primary: HashSet<AssetId>,
}
/// The last person's, kept while the window is used.
static CHOSEN: Mutex<Option<Chosen>> = Mutex::new(None);
/// Faces' sharpness and light already read, by face id.
static KNOWN: LazyLock<Mutex<HashMap<i64, Quality>>> = LazyLock::new(Default::default);

fn job() -> MutexGuard<'static, Job> {
    JOB.lock().unwrap_or_else(|e| e.into_inner())
}

fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn running(j: &Job) -> bool {
    matches!(j.phase, "choosing" | "making")
}

fn status_dto() -> FaceVideoStatusDto {
    let j = job();
    FaceVideoStatusDto {
        phase: j.phase.to_owned(),
        person: j.person,
        done: count(j.done),
        total: count(j.total),
        error: j.error.clone(),
        path: j.path.clone(),
        days: count(j.days),
        skipped: count(j.skipped),
        length_s: j.length_s,
    }
}

/// Mark a job started, unless one is running.
fn begin(phase: &'static str, person: i64) -> CmdResult<()> {
    let mut j = job();
    if running(&j) {
        return Err("the face video is busy: wait for it or stop it".into());
    }
    *j = Job {
        phase,
        person: Some(person),
        ..Default::default()
    };
    CANCEL.store(false, Ordering::SeqCst);
    Ok(())
}

fn progress(done: u64, total: u64) {
    let mut j = job();
    j.done = done;
    j.total = total;
}

fn person_name(cat: &Catalog, person: i64) -> CmdResult<String> {
    cat.read(|tx| tx.faces().person(person))
        .map_err(err)?
        .map(|p| p.name)
        .ok_or_else(|| "that person is no longer named".into())
}

/// Choose the best photo of each day for `person`, in the background.
#[tauri::command(async)]
pub fn face_video_choose(state: State<'_, AppState>, person: i64) -> CmdResult<FaceVideoStatusDto> {
    let open = state.open()?;
    begin("choosing", person)?;
    let spawned = std::thread::Builder::new()
        .name("face-video-choose".into())
        .spawn(move || {
            let result = (|| -> Result<Chosen, String> {
                let mut cat = open.lib.open_catalog().map_err(err)?;
                let name = person_name(&cat, person)?;
                let primary = primary::photos_of(&open.lib, &cat, &name)
                    .map_err(err)?
                    .into_iter()
                    .collect();
                let strangers = Strangers::load(&open.lib).map_err(err)?;
                let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
                let scored = face_video::photos(
                    &mut cat,
                    &open.cache,
                    person,
                    &strangers,
                    &mut known,
                    &mut progress,
                    &CANCEL,
                )
                .map_err(err)?;
                Ok(Chosen {
                    person,
                    scored,
                    primary,
                })
            })();
            let mut j = job();
            match result {
                Ok(found) => {
                    if let Ok(mut c) = CHOSEN.lock() {
                        *c = Some(found);
                    }
                    j.phase = "ready";
                }
                Err(e) if CANCEL.load(Ordering::SeqCst) => {
                    j.phase = "stopped";
                    tracing::info!("face video: choosing stopped: {e}");
                }
                Err(e) => {
                    tracing::warn!("face video: choosing failed: {e}");
                    j.phase = "failed";
                    j.error = Some(e);
                }
            }
        });
    if let Err(e) = spawned {
        let mut j = job();
        j.phase = "failed";
        j.error = Some(e.to_string());
    }
    Ok(status_dto())
}

/// Where choosing or making stands.
#[tauri::command]
pub fn face_video_status() -> FaceVideoStatusDto {
    status_dto()
}

/// Stop choosing or making (an unfinished video is removed).
#[tauri::command]
pub fn face_video_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

pub(crate) fn thumb(cat: &Catalog, cache: &Cache, asset: AssetId) -> Option<String> {
    let hash = source::source_hash(cat, asset).ok()??;
    convert::cached(cache, Some(&hash), Variant::Thumb1024)
        .or_else(|| convert::cached(cache, Some(&hash), Variant::Thumb256))
}

/// The best score there is, for 0–100.
const MAX_SCORE: f32 = 8.0;

fn photo_dto(cat: &Catalog, cache: &Cache, typed: &Answers, s: &Scored) -> FaceVideoPhotoDto {
    let f = &s.photo.face;
    FaceVideoPhotoDto {
        photo: f.asset_id.to_string(),
        face_id: f.id,
        thumb: thumb(cat, cache, f.asset_id),
        pw: f.picture_width.unwrap_or(1024),
        ph: s.photo.picture_height.unwrap_or(768),
        x: f.face.x,
        y: f.face.y,
        w: f.face.w,
        h: f.face.h,
        alone: s.photo.others == 0,
        score: ((s.score / MAX_SCORE).clamp(0.0, 1.0) * 100.0).round() as u8,
        date: plan::date_of(s, typed),
        soft: s.parts.soft(),
    }
}

fn mode_key(m: Mode) -> &'static str {
    match m {
        Mode::Days => "days",
        Mode::Years => "years",
        Mode::Year => "year",
    }
}

fn mode_of(key: &str) -> CmdResult<Mode> {
    [Mode::Days, Mode::Years, Mode::Year]
        .into_iter()
        .find(|m| mode_key(*m) == key)
        .ok_or_else(|| format!("there is no video called {key}"))
}

fn picks_dto(p: &Picks) -> FaceVideoPicksDto {
    FaceVideoPicksDto {
        removed: p.removed.iter().cloned().collect(),
        chosen: p
            .chosen
            .iter()
            .map(|(date, a)| FaceVideoChoiceDto {
                date: date.clone(),
                photo: a.to_string(),
            })
            .collect(),
        from: p.from.clone(),
        to: p.to.clone(),
        seconds_per_day: p.seconds(),
        undated_order: p.undated_order.iter().map(ToString::to_string).collect(),
        day_order: p.day_order.clone(),
        all_photos: p.all_photos,
        mode: mode_key(p.mode).into(),
        year: p.year,
        month: p.month,
        even_light: !p.own_light,
        soft_smaller: !p.fill,
    }
}

/// The scored photos of `person`, once chosen.
fn chosen(person: i64) -> CmdResult<Chosen> {
    let c = CHOSEN.lock().unwrap_or_else(|e| e.into_inner());
    match c.as_ref() {
        Some(c) if c.person == person => Ok(c.clone()),
        _ => Err("the photos are not chosen yet".into()),
    }
}

/// A person's video as it stands.
struct Shown {
    name: String,
    picks: Picks,
    plan: Plan,
    /// Dated days with no photo in which they are the primary face.
    hidden: usize,
    typed: Answers,
}

fn shown(state: &AppState, person: i64) -> CmdResult<Shown> {
    let open = state.open()?;
    let cat = open.cat()?;
    let name = person_name(&cat, person)?;
    let mut picks = face_video::load_picks(&open.lib, &name).map_err(err)?;
    picks.person = name.clone();
    let c = chosen(person)?;
    let (scored, hidden) = face_video::usable(c.scored, &c.primary, &picks);
    // Read each time: a date may have been typed since.
    let typed = Answers::load(&open.lib).map_err(err)?;
    let plan = plan::plan(scored, &picks, &typed);
    Ok(Shown {
        name,
        picks,
        plan,
        hidden,
        typed,
    })
}

fn days_dto(state: &AppState, person: i64) -> CmdResult<FaceVideoDaysDto> {
    let Shown {
        name,
        picks,
        plan,
        hidden,
        typed,
    } = shown(state, person)?;
    let days = &plan.days;
    let open = state.open()?;
    let cat = open.cat()?;
    let included = days.iter().filter(|d| d.included).count();
    Ok(FaceVideoDaysDto {
        person,
        name,
        days: days
            .iter()
            .map(|d| FaceVideoDayDto {
                date: d.date.clone(),
                label: d.label.clone(),
                photos: d
                    .photos
                    .iter()
                    .map(|s| photo_dto(&cat, &open.cache, &typed, s))
                    .collect(),
                chosen: count(d.chosen as u64),
                chosen_by_user: d.chosen_by_user,
                undated: d.undated,
                placed: d.placed,
                between: d.between,
                included: d.included,
                removed: d.removed,
            })
            .collect(),
        included: count(included as u64),
        hidden_days: count(hidden as u64),
        length_s: render::length_s(included, picks.seconds()),
        picks: picks_dto(&picks),
        min_seconds: face_video::MIN_SECONDS,
        max_seconds: face_video::MAX_SECONDS,
        year: plan.year,
        month: plan.month,
        no_date: count(plan.no_date as u64),
        years: plan.years,
    })
}

/// The person's days, with their saved picks.
#[tauri::command(async)]
pub fn face_video_days(state: State<'_, AppState>, person: i64) -> CmdResult<FaceVideoDaysDto> {
    days_dto(&state, person)
}

/// A key of a day that can be left out: a date, a year (`year-2014`), or a
/// photo with no date (`undated-<photo id>`).
fn day_key_ok(k: &str) -> bool {
    if let Some(y) = k.strip_prefix(plan::YEAR_PREFIX) {
        return y.len() == 4 && y.bytes().all(|b| b.is_ascii_digit());
    }
    match k.strip_prefix(face_video::UNDATED_PREFIX) {
        Some(id) => id.parse::<AssetId>().is_ok(),
        None => date_ok(k),
    }
}

fn date_ok(d: &str) -> bool {
    chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok()
}

/// Save the user's picks for `person`; returns the days with them.
#[tauri::command(async)]
pub fn face_video_save(
    state: State<'_, AppState>,
    person: i64,
    picks: FaceVideoPicksDto,
) -> CmdResult<FaceVideoDaysDto> {
    let open = state.open()?;
    let name = person_name(&*open.cat()?, person)?;
    let mut p = face_video::load_picks(&open.lib, &name).map_err(err)?;
    p.person = name;
    p.removed = picks
        .removed
        .into_iter()
        .filter(|d| day_key_ok(d))
        .collect();
    p.chosen = picks
        .chosen
        .iter()
        .filter(|c| day_key_ok(&c.date))
        .map(|c| Ok((c.date.clone(), convert::id::<AssetId>(&c.photo, "photo")?)))
        .collect::<CmdResult<_>>()?;
    let range = |d: Option<String>| d.filter(|d| date_ok(d));
    p.from = range(picks.from);
    p.to = range(picks.to);
    // Kept only once moved off the default, so a later default still
    // reaches people whose slider was never touched.
    let moved = (picks.seconds_per_day - face_video::DEFAULT_SECONDS).abs() > 0.001;
    if moved || p.seconds_per_day.is_some() {
        p.seconds_per_day = Some(picks.seconds_per_day);
        p.seconds_per_day = Some(p.seconds());
    }
    p.undated_order = picks
        .undated_order
        .iter()
        .map(|a| convert::id::<AssetId>(a, "photo"))
        .collect::<CmdResult<_>>()?;
    p.day_order = picks
        .day_order
        .into_iter()
        .filter(|d| day_key_ok(d))
        .collect();
    p.all_photos = picks.all_photos;
    p.mode = mode_of(&picks.mode)?;
    p.year = picks.year;
    p.month = picks.month.filter(|m| (1..=12).contains(m));
    p.own_light = !picks.even_light;
    p.fill = !picks.soft_smaller;
    face_video::save_picks(&open.lib, &p).map_err(err)?;
    days_dto(&state, person)
}

/// A file name safe on Windows and macOS.
pub(crate) fn file_safe(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect::<String>()
        .trim()
        .trim_end_matches('.')
        .to_owned()
}

/// The file name the save dialog suggests: `Sara 2014–2026.mp4`, or
/// `Sara 2014–2026, a photo a year.mp4`.
#[tauri::command(async)]
pub fn face_video_default_name(state: State<'_, AppState>, person: i64) -> CmdResult<String> {
    let Shown {
        name,
        picks,
        plan,
        typed,
        ..
    } = shown(&state, person)?;
    let years: Vec<String> = plan
        .days
        .iter()
        .filter(|d| d.included && !d.undated)
        .filter_map(|d| plan::date_of(d.photo(), &typed)?.get(..4).map(Into::into))
        .collect();
    let span = match (years.first(), years.last()) {
        (Some(a), Some(b)) if a == b => format!(" {a}"),
        (Some(a), Some(b)) => format!(" {a}–{b}"),
        _ => String::new(),
    };
    let what = if picks.mode == Mode::Years {
        ", a photo a year"
    } else {
        ""
    };
    Ok(format!("{}{span}{what}.mp4", file_safe(&name)))
}

/// The path chosen in the save dialog, ending in `.mp4`.
pub(crate) fn mp4_path(path: &str) -> CmdResult<PathBuf> {
    let path = path.trim();
    if path.is_empty() {
        return Err("choose where to save the video".into());
    }
    let out = PathBuf::from(path);
    if out
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mp4"))
    {
        return Ok(out);
    }
    let mut s = out.into_os_string();
    s.push(".mp4");
    Ok(PathBuf::from(s))
}

/// The size the user chose: `hd` or `4k`.
pub(crate) fn quality_of(size: &str) -> CmdResult<film::Quality> {
    film::Quality::from_key(size).ok_or_else(|| format!("there is no video size {size}"))
}

/// Make the video of `person`'s included days at `path` (from the save
/// dialog), `size` big, in the background.
#[tauri::command(async)]
pub fn face_video_make(
    state: State<'_, AppState>,
    person: i64,
    size: String,
    path: String,
) -> CmdResult<FaceVideoStatusDto> {
    let out = mp4_path(&path)?;
    let quality = quality_of(&size)?;
    let Shown { picks, plan, .. } = shown(&state, person)?;
    let inputs: Vec<render::Input> = plan
        .days
        .iter()
        .filter(|d| d.included)
        .map(|d| render::Input {
            asset: d.photo().asset(),
            landmarks: d.photo().photo.face.face.landmarks,
        })
        .collect();
    if inputs.is_empty() {
        return Err("no days are included, so there is nothing to make".into());
    }
    let seconds = picks.seconds();
    let (even, smaller) = (!picks.own_light, !picks.fill);
    let open = state.open()?;
    begin("making", person)?;
    let spawned = std::thread::Builder::new()
        .name("face-video-make".into())
        .spawn(move || {
            let result = (|| -> Result<render::Made, String> {
                let mut cat = open.lib.open_catalog().map_err(err)?;
                render::make(
                    &mut cat,
                    &open.lib,
                    &open.cache,
                    &RenderTools::discover(),
                    &inputs,
                    seconds,
                    quality,
                    even,
                    smaller,
                    &out,
                    &mut progress,
                    &CANCEL,
                )
                .map_err(err)
            })();
            let mut j = job();
            match result {
                Ok(m) => {
                    j.phase = "made";
                    j.path = Some(convert::path_text(&m.path));
                    j.days = m.days;
                    j.skipped = m.skipped;
                    j.length_s = m.seconds;
                }
                Err(e) if CANCEL.load(Ordering::SeqCst) => {
                    j.phase = "stopped";
                    tracing::info!("face video: making stopped: {e}");
                }
                Err(e) => {
                    tracing::warn!("face video: making failed: {e}");
                    j.phase = "failed";
                    j.error = Some(e);
                }
            }
        });
    if let Err(e) = spawned {
        let mut j = job();
        j.phase = "failed";
        j.error = Some(e.to_string());
    }
    Ok(status_dto())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn photos_with_no_date_can_be_left_out() {
        let id = AssetId::new_random();
        assert!(day_key_ok(&face_video::undated_key(id)));
        assert!(day_key_ok("2020-02-29"));
        assert!(!day_key_ok("undated-nonsense"));
        assert!(!day_key_ok("2020-13-01"));
        assert!(day_key_ok("year-2014"));
        assert!(!day_key_ok("year-20x4") && !day_key_ok("year-"));
    }

    #[test]
    fn each_video_has_a_key() {
        for m in [Mode::Days, Mode::Years, Mode::Year] {
            assert_eq!(mode_of(mode_key(m)), Ok(m));
        }
        assert!(mode_of("weeks").is_err());
    }

    #[test]
    fn the_video_is_an_mp4() {
        assert_eq!(mp4_path(" a/b.MP4 "), Ok(PathBuf::from("a/b.MP4")));
        assert_eq!(mp4_path("a/b.c"), Ok(PathBuf::from("a/b.c.mp4")));
        assert!(mp4_path(" ").is_err());
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_safe("Sara: \"the best\"?"), "Sara_ _the best__");
        assert_eq!(file_safe(" Ali. "), "Ali");
    }
}
