//! Aircraft videos for the UI (ADR-090): one aircraft over the years, or
//! those of an airline or a type. The work is in
//! `keepsake_core::aircraft_video`; choosing (it reads thumbnails) and
//! making run on a thread of their own, one at a time, and the UI polls
//! where they stand.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

use keepsake_core::aircraft_video::{self, captions, render, Group, Looks, Per, Picks, Shown};
use keepsake_core::catalog::{AircraftOf, AssetId, Catalog, Unused};
use keepsake_core::render::{Cache, RenderTools};
use keepsake_core::settings::Settings;
use tauri::State;

use crate::api::{
    AircraftOfDto, AircraftVideoChoiceDto, AircraftVideoDto, AircraftVideoItemDto,
    AircraftVideoPhotoDto, AircraftVideoPicksDto, AircraftVideoStatusDto,
};
use crate::convert;
use crate::face_video::{file_safe, mp4_path, quality_of, thumb};
use crate::state::{err, AppState, CmdResult};

#[derive(Default)]
struct Job {
    phase: &'static str,
    done: u64,
    total: u64,
    error: Option<String>,
    made: Option<render::Made>,
}

static JOB: LazyLock<Mutex<Job>> = LazyLock::new(|| {
    Mutex::new(Job {
        phase: "idle",
        ..Default::default()
    })
});
static CANCEL: AtomicBool = AtomicBool::new(false);

/// The photos chosen among, kept while the screen is used.
#[derive(Clone)]
struct Chosen {
    of: AircraftOf,
    per: Per,
    groups: Vec<Group>,
    unused: Unused,
}
static CHOSEN: Mutex<Option<Chosen>> = Mutex::new(None);
/// What was seen in photos looked at already.
static KNOWN: LazyLock<Mutex<Looks>> = LazyLock::new(Default::default);

fn job() -> MutexGuard<'static, Job> {
    JOB.lock().unwrap_or_else(|e| e.into_inner())
}

fn known() -> MutexGuard<'static, Looks> {
    KNOWN.lock().unwrap_or_else(|e| e.into_inner())
}

fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn status_dto() -> AircraftVideoStatusDto {
    let j = job();
    let m = j.made.as_ref();
    AircraftVideoStatusDto {
        phase: j.phase.to_owned(),
        done: count(j.done),
        total: count(j.total),
        error: j.error.clone(),
        path: m.map(|m| convert::path_text(&m.path)),
        pictures: m.map_or(0, |m| count(m.pictures)),
        skipped: m.map_or(0, |m| count(m.skipped)),
        small: m.map_or(0, |m| count(m.small)),
        no_text: m.is_some_and(|m| m.no_text),
        length_s: m.map_or(0.0, |m| m.seconds),
    }
}

fn progress(done: u64, total: u64) {
    let mut j = job();
    j.done = done;
    j.total = total;
}

/// Look at `photos` not seen before. What was seen is copied out and back,
/// so that the screen does not wait for it.
fn look_at(
    cat: &mut Catalog,
    cache: &Cache,
    photos: &[AssetId],
    gpu: bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<(), String> {
    let mut looks = known().clone();
    let done = aircraft_video::look_at(
        cat,
        cache,
        photos,
        &mut *aircraft_video::installed_finder(gpu),
        &mut looks,
        progress,
        &CANCEL,
    );
    *known() = looks;
    done.map_err(err)
}

/// Run `work` in the background as `phase`, unless something is running.
fn run(
    phase: &'static str,
    work: impl FnOnce() -> Result<Option<render::Made>, String> + Send + 'static,
) -> CmdResult<AircraftVideoStatusDto> {
    {
        let mut j = job();
        if matches!(j.phase, "choosing" | "making") {
            return Err("the aircraft video is busy: wait for it or stop it".into());
        }
        *j = Job {
            phase,
            ..Default::default()
        };
        CANCEL.store(false, Ordering::SeqCst);
    }
    let spawned = std::thread::Builder::new()
        .name(format!("aircraft-video-{phase}"))
        .spawn(move || {
            let result = work();
            let mut j = job();
            match result {
                Ok(made) => {
                    j.phase = if made.is_some() { "made" } else { "ready" };
                    j.made = made;
                }
                Err(e) if CANCEL.load(Ordering::SeqCst) => {
                    j.phase = "stopped";
                    tracing::info!("aircraft video: {phase} stopped: {e}");
                }
                Err(e) => {
                    tracing::warn!("aircraft video: {phase} failed: {e}");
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

fn of_dto(of: AircraftOfDto) -> CmdResult<AircraftOf> {
    let some = |s: Option<String>| s.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
    let of = AircraftOf {
        registration: some(of.registration),
        airline: some(of.airline),
        aircraft_type: some(of.aircraft_type),
    };
    if of == AircraftOf::default() {
        return Err("choose an aircraft, an airline or a type".into());
    }
    Ok(of)
}

fn per_of(key: &str) -> CmdResult<Per> {
    Per::from_key(key).ok_or_else(|| format!("there is no video with a picture per {key}"))
}

/// Choose the best photos of `of`, one `per` aircraft, year or day (null:
/// as last time), in the background.
#[tauri::command(async)]
pub fn aircraft_video_choose(
    state: State<'_, AppState>,
    of: AircraftOfDto,
    per: Option<String>,
) -> CmdResult<AircraftVideoStatusDto> {
    let of = of_dto(of)?;
    let per = per.as_deref().map(per_of).transpose()?;
    let open = state.open()?;
    let gpu = Settings::load().map_err(err)?.ai.gpu;
    run("choosing", move || {
        let mut picks = aircraft_video::load_picks(&open.lib, &of).map_err(err)?;
        if per.is_some_and(|p| p != picks.per()) {
            picks.per = per;
            aircraft_video::save_picks(&open.lib, &picks).map_err(err)?;
        }
        let per = picks.per();
        let mut cat = open.lib.open_catalog().map_err(err)?;
        let (photos, unused) = cat
            .read(|tx| tx.aircraft_report().photos_of(&of))
            .map_err(err)?;
        let groups = aircraft_video::groups(&photos, per);
        let photos: Vec<AssetId> = groups
            .iter()
            .flat_map(|g| aircraft_video::candidates(g))
            .map(|p| p.asset)
            .chain(picks.chosen.values().copied())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        look_at(&mut cat, &open.cache, &photos, gpu, &mut progress)?;
        if let Ok(mut c) = CHOSEN.lock() {
            *c = Some(Chosen {
                of,
                per,
                groups,
                unused,
            });
        }
        Ok(None)
    })
}

/// Where choosing or making stands.
#[tauri::command]
pub fn aircraft_video_status() -> AircraftVideoStatusDto {
    status_dto()
}

/// Stop choosing or making (an unfinished video is removed).
#[tauri::command]
pub fn aircraft_video_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// What was chosen last, if it is of `of`.
fn chosen(of: &AircraftOf) -> CmdResult<Chosen> {
    let c = CHOSEN.lock().unwrap_or_else(|e| e.into_inner());
    match c.as_ref() {
        Some(c) if c.of == *of => Ok(c.clone()),
        _ => Err("the photos are not chosen yet".into()),
    }
}

fn shown(state: &AppState, of: &AircraftOf) -> CmdResult<(Chosen, Picks, Vec<Shown>)> {
    let c = chosen(of)?;
    let picks = aircraft_video::load_picks(&state.open()?.lib, of).map_err(err)?;
    let items = aircraft_video::shown(&c.groups, &picks, &known());
    Ok((c, picks, items))
}

fn picks_dto(p: &Picks) -> AircraftVideoPicksDto {
    AircraftVideoPicksDto {
        by_registration: p.by_registration,
        order: p.order.clone(),
        removed: p.removed.iter().cloned().collect(),
        chosen: p
            .chosen
            .iter()
            .map(|(key, a)| AircraftVideoChoiceDto {
                key: key.clone(),
                photo: a.to_string(),
            })
            .collect(),
        seconds: p.seconds(),
        captions: !p.no_captions,
    }
}

fn video_dto(state: &AppState, of: &AircraftOf) -> CmdResult<AircraftVideoDto> {
    let (c, picks, items) = shown(state, of)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let included = items.iter().filter(|s| !s.removed).count();
    Ok(AircraftVideoDto {
        title: aircraft_video::title(of),
        per: c.per.key().into(),
        items: items
            .into_iter()
            .map(|s| AircraftVideoItemDto {
                photo: s.photo.asset.to_string(),
                thumb: thumb(&cat, &open.cache, s.photo.asset),
                name: s.photo.name,
                registration: s.photo.registration,
                airline: s.photo.airline,
                aircraft_type: s.photo.aircraft_type,
                date: s.photo.day,
                photos: count(s.photos as u64),
                chosen_by_user: s.by_user,
                removed: s.removed,
                key: s.key,
            })
            .collect(),
        included: count(included as u64),
        length_s: aircraft_video::length_s(included, picks.seconds()),
        picks: picks_dto(&picks),
        undated: count(c.unused.undated),
        two_registrations: count(c.unused.two_registrations),
        min_seconds: aircraft_video::MIN_SECONDS,
        max_seconds: aircraft_video::MAX_SECONDS,
        finder: aircraft_video::finder_installed(),
    })
}

/// The pictures of `of`, once chosen, with the saved picks.
#[tauri::command(async)]
pub fn aircraft_video_show(
    state: State<'_, AppState>,
    of: AircraftOfDto,
) -> CmdResult<AircraftVideoDto> {
    video_dto(&state, &of_dto(of)?)
}

/// The photos to choose from for the picture `key`, as they were taken.
#[tauri::command(async)]
pub fn aircraft_video_photos(
    state: State<'_, AppState>,
    of: AircraftOfDto,
    key: String,
) -> CmdResult<Vec<AircraftVideoPhotoDto>> {
    let c = chosen(&of_dto(of)?)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let g = c.groups.into_iter().find(|g| g.key == key);
    let g = g.ok_or("that picture is no longer there")?;
    Ok(g.photos
        .into_iter()
        .map(|p| AircraftVideoPhotoDto {
            photo: p.asset.to_string(),
            thumb: thumb(&cat, &open.cache, p.asset),
            name: p.name,
            date: p.day,
        })
        .collect())
}

/// Save the user's picks for `of`; returns the pictures with them.
#[tauri::command(async)]
pub fn aircraft_video_save(
    state: State<'_, AppState>,
    of: AircraftOfDto,
    picks: AircraftVideoPicksDto,
) -> CmdResult<AircraftVideoDto> {
    let of = of_dto(of)?;
    let open = state.open()?;
    let mut p = aircraft_video::load_picks(&open.lib, &of).map_err(err)?;
    p.by_registration = picks.by_registration;
    p.order = picks.order;
    p.removed = picks.removed.into_iter().collect();
    p.chosen = picks
        .chosen
        .iter()
        .map(|c| Ok((c.key.clone(), convert::id::<AssetId>(&c.photo, "photo")?)))
        .collect::<CmdResult<_>>()?;
    // Only once moved, so that a later default reaches the others.
    let moved = (picks.seconds - aircraft_video::DEFAULT_SECONDS).abs() > 0.001;
    if moved || p.seconds.is_some() {
        p.seconds = Some(picks.seconds);
        p.seconds = Some(p.seconds());
    }
    p.no_captions = !picks.captions;
    aircraft_video::save_picks(&open.lib, &p).map_err(err)?;
    video_dto(&state, &of)
}

/// The file name the save dialog suggests: `C-FTJP 2016–2024.mp4`.
#[tauri::command(async)]
pub fn aircraft_video_default_name(
    state: State<'_, AppState>,
    of: AircraftOfDto,
) -> CmdResult<String> {
    let of = of_dto(of)?;
    let (_, _, items) = shown(&state, &of)?;
    Ok(default_name(&of, &items))
}

fn default_name(of: &AircraftOf, items: &[Shown]) -> String {
    let years: BTreeSet<&str> = items
        .iter()
        .filter(|s| !s.removed)
        .filter_map(|s| s.photo.day.get(..4))
        .collect();
    let span = match (years.first(), years.last()) {
        (Some(a), Some(b)) if a == b => format!(" {a}"),
        (Some(a), Some(b)) => format!(" {a}–{b}"),
        _ => String::new(),
    };
    format!("{}{span}.mp4", file_safe(&aircraft_video::title(of)))
}

/// Make the video of the pictures not left out at `path` (from the save
/// dialog), `size` big, in the background.
#[tauri::command(async)]
pub fn aircraft_video_make(
    state: State<'_, AppState>,
    of: AircraftOfDto,
    size: String,
    path: String,
) -> CmdResult<AircraftVideoStatusDto> {
    let out = mp4_path(&path)?;
    let quality = quality_of(&size)?;
    let of = of_dto(of)?;
    let (_, picks, items) = shown(&state, &of)?;
    let items: Vec<Shown> = items.into_iter().filter(|s| !s.removed).collect();
    if items.is_empty() {
        return Err("every picture is left out, so there is nothing to make".into());
    }
    let gpu = Settings::load().map_err(err)?.ai.gpu;
    let open = state.open()?;
    run("making", move || {
        let mut cat = open.lib.open_catalog().map_err(err)?;
        // Photos the user chose may not have been looked at.
        let photos: Vec<AssetId> = items.iter().map(|s| s.photo.asset).collect();
        look_at(&mut cat, &open.cache, &photos, gpu, &mut |_, _| {})?;
        let looks = known().clone();
        let inputs: Vec<render::Input> = items
            .iter()
            .map(|s| render::Input {
                asset: s.photo.asset,
                plane: looks.get(&s.photo.asset).and_then(|l| l.plane),
                caption: if picks.no_captions {
                    String::new()
                } else {
                    captions::text(&s.photo)
                },
            })
            .collect();
        render::make(
            &mut cat,
            &open.lib,
            &open.cache,
            &RenderTools::discover(),
            &inputs,
            picks.seconds(),
            quality,
            &out,
            &mut progress,
            &CANCEL,
        )
        .map(Some)
        .map_err(err)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepsake_core::catalog::AircraftPhoto;

    #[test]
    fn a_video_is_of_something() {
        let dto = |r: &str| AircraftOfDto {
            registration: Some(r.into()),
            airline: None,
            aircraft_type: Some(String::new()),
        };
        assert!(of_dto(dto(" ")).is_err());
        let of = of_dto(dto(" C-FTJP ")).unwrap();
        assert_eq!(of.registration.as_deref(), Some("C-FTJP"));
        assert_eq!(of.aircraft_type, None);
        assert!(per_of("month").is_err());
    }

    #[test]
    fn the_file_is_named_after_the_aircraft_and_its_years() {
        let of = AircraftOf {
            airline: Some("A/B".into()),
            aircraft_type: Some("Boeing 747".into()),
            ..Default::default()
        };
        let item = |day: &str, removed| Shown {
            key: day.into(),
            photo: AircraftPhoto {
                asset: AssetId::new_random(),
                registration: "X".into(),
                airline: None,
                aircraft_type: None,
                day: day.into(),
                time_ms: 0,
                name: String::new(),
                rating: 0,
            },
            look: None,
            photos: 1,
            by_user: false,
            removed,
        };
        let items = [
            item("2024-01-02", false),
            item("2016-01-02", false),
            item("2010-01-02", true),
        ];
        assert_eq!(default_name(&of, &items), "A_B Boeing 747 2016–2024.mp4");
        assert_eq!(default_name(&of, &items[..1]), "A_B Boeing 747 2024.mp4");
        assert_eq!(default_name(&of, &[]), "A_B Boeing 747.mp4");
    }
}
