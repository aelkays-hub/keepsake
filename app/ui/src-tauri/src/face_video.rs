//! The face video for the UI (ADR-077): choosing the best photo of each
//! day for a person, the user's picks, and making the video. The work is
//! in `keepsake_core::face_video`; choosing (it reads thumbnails) and
//! making run on a thread of their own, one at a time, and the UI polls
//! where they stand.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

use keepsake_core::ai::faces::{age::AgeModel, install as face_install};
use keepsake_core::catalog::{AssetId, Catalog};
use keepsake_core::face_video::{self, render, Day, Picks, Quality, Scored};
use keepsake_core::render::{source, Cache, RenderTools, Variant};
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
/// The last person's scored photos, kept while the window is used.
static CHOSEN: Mutex<Option<(i64, Vec<Scored>)>> = Mutex::new(None);
/// Faces' sharpness and light already read, by face id.
static KNOWN: LazyLock<Mutex<HashMap<i64, Quality>>> = LazyLock::new(Default::default);
/// Faces' estimated ages, by face id.
static AGES: LazyLock<Mutex<HashMap<i64, f32>>> = LazyLock::new(Default::default);

fn job() -> MutexGuard<'static, Job> {
    JOB.lock().unwrap_or_else(|e| e.into_inner())
}

fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn running(j: &Job) -> bool {
    matches!(j.phase, "choosing" | "making" | "getting")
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
            let result = (|| -> Result<Vec<Scored>, String> {
                let mut cat = open.lib.open_catalog().map_err(err)?;
                let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
                let mut scored = face_video::photos(
                    &mut cat,
                    &open.cache,
                    person,
                    &mut known,
                    &mut progress,
                    &CANCEL,
                )
                .map_err(err)?;
                // Ages for the photos with no date, if the age model is
                // here; without it they keep the guessed order.
                let undated = scored.iter().any(|s| s.photo.local_date.is_none());
                if undated && face_install::AGE.find().is_some() {
                    match AgeModel::load_installed() {
                        Ok(mut model) => {
                            let mut ages = AGES.lock().unwrap_or_else(|e| e.into_inner());
                            face_video::estimate_ages(
                                &mut cat,
                                &open.cache,
                                &mut scored,
                                &mut model,
                                &mut ages,
                                &mut progress,
                                &CANCEL,
                            )
                            .map_err(err)?;
                        }
                        Err(e) => tracing::warn!("face video: age model not loaded: {e}"),
                    }
                }
                Ok(scored)
            })();
            let mut j = job();
            match result {
                Ok(scored) => {
                    if let Ok(mut c) = CHOSEN.lock() {
                        *c = Some((person, scored));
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

/// Download the age model that orders the photos with no date, in the
/// background (`getting`, then `got`).
#[tauri::command]
pub fn face_video_get_age_model() -> CmdResult<FaceVideoStatusDto> {
    {
        let mut j = job();
        if running(&j) {
            return Err("the face video is busy: wait for it or stop it".into());
        }
        let person = j.person;
        *j = Job {
            phase: "getting",
            person,
            ..Default::default()
        };
    }
    CANCEL.store(false, Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("face-video-age-model".into())
        .spawn(|| {
            let r = face_install::install_age(&CANCEL, &mut progress);
            let mut j = job();
            match r {
                Ok(()) => j.phase = "got",
                Err(_) if CANCEL.load(Ordering::SeqCst) => j.phase = "stopped",
                Err(e) => {
                    tracing::warn!("face video: age model not downloaded: {e}");
                    j.phase = "failed";
                    j.error = Some(e.to_string());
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

fn thumb(cat: &Catalog, cache: &Cache, asset: AssetId) -> Option<String> {
    let hash = source::source_hash(cat, asset).ok()??;
    convert::cached(cache, Some(&hash), Variant::Thumb1024)
        .or_else(|| convert::cached(cache, Some(&hash), Variant::Thumb256))
}

/// The best score there is, for 0–100.
const MAX_SCORE: f32 = 8.0;

fn photo_dto(cat: &Catalog, cache: &Cache, s: &Scored) -> FaceVideoPhotoDto {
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
        age: s.age.map(|a| a.round().max(0.0) as u32),
    }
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
    }
}

/// The scored photos of `person`, once chosen.
fn chosen(person: i64) -> CmdResult<Vec<Scored>> {
    let c = CHOSEN.lock().unwrap_or_else(|e| e.into_inner());
    match c.as_ref() {
        Some((p, s)) if *p == person => Ok(s.clone()),
        _ => Err("the photos are not chosen yet".into()),
    }
}

fn days_of(state: &AppState, person: i64) -> CmdResult<(String, Picks, Vec<Day>)> {
    let open = state.open()?;
    let cat = open.cat()?;
    let name = person_name(&cat, person)?;
    let mut picks = face_video::load_picks(&open.lib, &name).map_err(err)?;
    picks.person = name.clone();
    let days = face_video::days(chosen(person)?, &picks);
    Ok((name, picks, days))
}

fn days_dto(state: &AppState, person: i64) -> CmdResult<FaceVideoDaysDto> {
    let (name, picks, days) = days_of(state, person)?;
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
                photos: d
                    .photos
                    .iter()
                    .map(|s| photo_dto(&cat, &open.cache, s))
                    .collect(),
                chosen: count(d.chosen as u64),
                chosen_by_user: d.chosen_by_user,
                undated: d.undated,
                included: d.included,
                removed: d.removed,
            })
            .collect(),
        included: count(included as u64),
        length_s: render::length_s(included, picks.seconds()),
        picks: picks_dto(&picks),
        min_seconds: face_video::MIN_SECONDS,
        max_seconds: face_video::MAX_SECONDS,
        age_model: face_install::AGE.find().is_some(),
        age_model_bytes: face_install::AGE.bytes,
    })
}

/// The person's days, with their saved picks.
#[tauri::command(async)]
pub fn face_video_days(state: State<'_, AppState>, person: i64) -> CmdResult<FaceVideoDaysDto> {
    days_dto(&state, person)
}

/// A key of a day that can be left out: a date, or a photo with no date
/// (`undated-<photo id>`).
fn day_key_ok(k: &str) -> bool {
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
        .filter(|c| date_ok(&c.date))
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
    face_video::save_picks(&open.lib, &p).map_err(err)?;
    days_dto(&state, person)
}

/// A file name safe on Windows and macOS.
fn file_safe(s: &str) -> String {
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

/// The file name the save dialog suggests: `Sara 2014–2026.mp4`.
#[tauri::command(async)]
pub fn face_video_default_name(state: State<'_, AppState>, person: i64) -> CmdResult<String> {
    let (name, _, days) = days_of(&state, person)?;
    let years: Vec<&str> = days
        .iter()
        .filter(|d| d.included && !d.undated)
        .filter_map(|d| d.date.get(..4))
        .collect();
    let span = match (years.first(), years.last()) {
        (Some(a), Some(b)) if a == b => format!(" {a}"),
        (Some(a), Some(b)) => format!(" {a}–{b}"),
        _ => String::new(),
    };
    Ok(format!("{}{span}.mp4", file_safe(&name)))
}

/// Make the video of `person`'s included days at `path` (from the save
/// dialog), in the background.
#[tauri::command(async)]
pub fn face_video_make(
    state: State<'_, AppState>,
    person: i64,
    path: String,
) -> CmdResult<FaceVideoStatusDto> {
    let path = path.trim();
    if path.is_empty() {
        return Err("choose where to save the video".into());
    }
    let mut out = PathBuf::from(path);
    if out
        .extension()
        .is_none_or(|e| !e.eq_ignore_ascii_case("mp4"))
    {
        let mut s = out.into_os_string();
        s.push(".mp4");
        out = PathBuf::from(s);
    }
    let (_, picks, days) = days_of(&state, person)?;
    let inputs: Vec<render::Input> = days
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
    }

    #[test]
    fn file_names_are_safe() {
        assert_eq!(file_safe("Sara: \"the best\"?"), "Sara_ _the best__");
        assert_eq!(file_safe(" Ali. "), "Ali");
    }
}
