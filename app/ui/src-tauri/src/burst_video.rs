//! Tools → Burst videos (ADR-082): the bursts of the library and a smooth
//! video of one, or of several one after the other. The work is in `keepsake_core::bursts`;
//! making runs on a thread of its own, one at a time, and the UI polls.

use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

use keepsake_core::bursts::sound::{self, Sound, Source};
use keepsake_core::bursts::{self, render, Burst};
use keepsake_core::catalog::{AssetId, Catalog};
use keepsake_core::render::{source, Cache, RenderTools, Variant};
use tauri::State;

use crate::api::{BurstDto, BurstPhotoDto, BurstPickDto, BurstSoundDto, BurstVideoStatusDto};
use crate::convert;
use crate::face_video::{mp4_path, quality_of};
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
        ..Job::default()
    })
});
static CANCEL: AtomicBool = AtomicBool::new(false);
/// The bursts found last.
static FOUND: Mutex<Vec<Burst>> = Mutex::new(Vec::new());

fn job() -> MutexGuard<'static, Job> {
    JOB.lock().unwrap_or_else(|e| e.into_inner())
}

fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn status() -> BurstVideoStatusDto {
    let j = job();
    let made = j.made.as_ref();
    BurstVideoStatusDto {
        phase: j.phase.to_owned(),
        done: count(j.done),
        total: count(j.total),
        error: j.error.clone(),
        path: made.map(|m| convert::path_text(&m.path)),
        length_s: made.map_or(0.0, |m| m.seconds),
        bursts: made.map_or(0, |m| count(m.bursts)),
        skipped: made.map_or(0, |m| count(m.skipped)),
        small: made.map_or(0, |m| count(m.small)),
    }
}

fn thumb(cat: &Catalog, cache: &Cache, asset: AssetId, sizes: [Variant; 2]) -> Option<String> {
    let hash = source::source_hash(cat, asset).ok()??;
    sizes
        .into_iter()
        .find_map(|v| convert::cached(cache, Some(&hash), v))
}

/// The bursts of the library, newest first.
#[tauri::command(async)]
pub fn burst_list(state: State<'_, AppState>) -> CmdResult<Vec<BurstDto>> {
    let open = state.open()?;
    let cat = open.cat()?;
    let found = bursts::find(&cat).map_err(err)?;
    let out = found
        .iter()
        .map(|b| BurstDto {
            id: b.id().to_string(),
            date: b.photos[0].date.clone(),
            time_ms: b.photos[0].time_ms,
            name: b.photos[0].name.clone(),
            camera: b.photos[0].camera.clone(),
            kind: b.kind.key().into(),
            photos: count(b.photos.len() as u64),
            rate: b.rate,
            seconds: b.seconds(),
            thumb: thumb(
                &cat,
                &open.cache,
                b.photos[b.photos.len() / 2].id,
                [Variant::Thumb256, Variant::Thumb1024],
            ),
        })
        .collect();
    *FOUND.lock().unwrap_or_else(|e| e.into_inner()) = found;
    Ok(out)
}

fn find(id: &str) -> CmdResult<Burst> {
    let id = convert::id::<AssetId>(id, "burst")?;
    let found = FOUND.lock().unwrap_or_else(|e| e.into_inner());
    found
        .iter()
        .find(|b| b.id() == id)
        .cloned()
        .ok_or_else(|| "that burst is no longer there: open Burst videos again".into())
}

/// The photos of a burst the user chose.
fn inputs(pick: &BurstPickDto) -> CmdResult<Vec<render::Input>> {
    let b = find(&pick.burst)?;
    let left_out = pick
        .left_out
        .iter()
        .map(|p| convert::id::<AssetId>(p, "photo"))
        .collect::<CmdResult<HashSet<_>>>()?;
    let inputs = bursts::inputs(&b, &left_out);
    if inputs.len() < 2 {
        return Err(format!(
            "{}: a video needs at least two photos of a burst",
            b.photos[0].name
        ));
    }
    Ok(inputs)
}

/// The photos of a burst, in order.
#[tauri::command(async)]
pub fn burst_photos(state: State<'_, AppState>, burst: String) -> CmdResult<Vec<BurstPhotoDto>> {
    let b = find(&burst)?;
    let open = state.open()?;
    let cat = open.cat()?;
    Ok(b.photos
        .into_iter()
        .map(|s| BurstPhotoDto {
            photo: s.id.to_string(),
            thumb: thumb(
                &cat,
                &open.cache,
                s.id,
                [Variant::Thumb1024, Variant::Thumb256],
            ),
            name: s.name,
        })
        .collect())
}

/// The sound the user chose.
fn sound_of(s: &BurstSoundDto) -> CmdResult<Sound> {
    let source = match (s.kind.as_str(), &s.path) {
        ("file", Some(p)) => Source::File(p.into()),
        ("file", None) => return Err("choose a sound first".into()),
        (key, _) => Source::built_in(key).ok_or_else(|| format!("there is no sound {key}"))?,
    };
    Ok(Sound {
        source,
        volume: s.volume,
    })
}

/// How long the sound is that one listens to (seconds).
const LISTEN_S: u32 = 6;

/// A few seconds of `sound` as it is in a video, as a WAV file, to listen to.
#[tauri::command(async)]
pub fn burst_sound_sample(sound: BurstSoundDto) -> CmdResult<tauri::ipc::Response> {
    let ffmpeg = RenderTools::discover().ffmpeg;
    sound::sample(&ffmpeg, &sound_of(&sound)?, LISTEN_S)
        .map(tauri::ipc::Response::new)
        .map_err(err)
}

/// Make the video of `bursts`, in this order, at `path` (from the save
/// dialog), without the photos left out of each, at `speed` (1: as fast as it was), the subject held
/// steady or not, the whole video from its last photo to its first if
/// `reverse`, with `sound` under it, `size` big, in the background.
#[tauri::command(async)]
#[allow(clippy::too_many_arguments)]
pub fn burst_video_make(
    state: State<'_, AppState>,
    bursts: Vec<BurstPickDto>,
    speed: f32,
    steady: bool,
    reverse: bool,
    sound: Option<BurstSoundDto>,
    size: String,
    path: String,
) -> CmdResult<BurstVideoStatusDto> {
    let out = mp4_path(&path)?;
    if !render::SPEEDS.contains(&speed) {
        return Err(format!("{speed} is not one of the speeds"));
    }
    let quality = quality_of(&size)?;
    if bursts.is_empty() {
        return Err("choose a burst first".into());
    }
    let sound = sound.as_ref().map(sound_of).transpose()?;
    let mut inputs = bursts.iter().map(inputs).collect::<CmdResult<Vec<_>>>()?;
    if reverse {
        inputs = bursts::all_reversed(&inputs);
    }
    let open = state.open()?;
    {
        let mut j = job();
        if j.phase == "making" {
            return Err("a burst video is being made: wait for it or stop it".into());
        }
        *j = Job {
            phase: "making",
            total: inputs.iter().map(|b| b.len() as u64 * 2).sum(),
            ..Job::default()
        };
        CANCEL.store(false, Ordering::SeqCst);
    }
    let spawned = std::thread::Builder::new()
        .name("burst-video".into())
        .spawn(move || {
            let result = open.lib.open_catalog().map_err(err).and_then(|mut cat| {
                render::make(
                    &mut cat,
                    &open.lib,
                    &open.cache,
                    &RenderTools::discover(),
                    &inputs,
                    speed,
                    steady,
                    sound.as_ref(),
                    quality,
                    &out,
                    &mut |done, total| {
                        let mut j = job();
                        j.done = done;
                        j.total = total;
                    },
                    &CANCEL,
                )
                .map_err(err)
            });
            let mut j = job();
            match result {
                Ok(m) => {
                    j.phase = "made";
                    j.made = Some(m);
                }
                Err(e) if CANCEL.load(Ordering::SeqCst) => {
                    j.phase = "stopped";
                    tracing::info!("burst video: stopped: {e}");
                }
                Err(e) => {
                    tracing::warn!("burst video: failed: {e}");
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
    Ok(status())
}

/// Where making stands.
#[tauri::command]
pub fn burst_video_status() -> BurstVideoStatusDto {
    status()
}

/// Stop making (the unfinished video is removed).
#[tauri::command]
pub fn burst_video_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sound_is_one_of_ours_or_a_file() {
        let dto = |kind: &str, path: Option<&str>| BurstSoundDto {
            kind: kind.into(),
            path: path.map(Into::into),
            volume: 0.5,
        };
        for b in &sound::BUILT_IN {
            assert_eq!(sound_of(&dto(b.key, None)).unwrap().volume, 0.5);
        }
        let own = sound_of(&dto("file", Some("C:/a.mp3"))).unwrap();
        assert_eq!(own.source, Source::File("C:/a.mp3".into()));
        assert!(sound_of(&dto("file", None)).is_err());
        assert!(sound_of(&dto("train", None)).is_err());
    }
}
