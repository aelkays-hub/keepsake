//! The photos with no date for the UI (ADR-081): sorted, looking at how old
//! the faces look (on a thread of its own, one at a time; the UI polls),
//! and the user's corrections and dates. The work is in
//! `keepsake_core::ai::undated`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard};

use keepsake_core::ai::faces::age::Band;
use keepsake_core::ai::undated::{self, Kind, Photo, Section};
use keepsake_core::ai::{prints, AiError, ImageModel};
use keepsake_core::catalog::{AssetId, Catalog};
use keepsake_core::render::{source, Cache, Variant};
use keepsake_core::settings::Settings;
use tauri::State;

use crate::api::{
    AgeBandDto, UndatedDto, UndatedGroupDto, UndatedLookDto, UndatedPhotoDto, UndatedSectionDto,
};
use crate::convert;
use crate::state::{err, AppState, CmdResult};

#[derive(Default)]
struct Job {
    phase: &'static str,
    done: u64,
    total: u64,
    error: Option<String>,
}

static JOB: LazyLock<Mutex<Job>> = LazyLock::new(|| {
    Mutex::new(Job {
        phase: "idle",
        ..Job::default()
    })
});
static CANCEL: AtomicBool = AtomicBool::new(false);

fn job() -> MutexGuard<'static, Job> {
    JOB.lock().unwrap_or_else(|e| e.into_inner())
}

fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn status() -> UndatedLookDto {
    let j = job();
    UndatedLookDto {
        phase: j.phase.to_owned(),
        done: count(j.done),
        total: count(j.total),
        error: j.error.clone(),
    }
}

fn photo_dto(cat: &Catalog, cache: &Cache, p: Photo) -> UndatedPhotoDto {
    let hash = source::source_hash(cat, p.id).ok().flatten();
    UndatedPhotoDto {
        photo: p.id.to_string(),
        name: p.name,
        face: p.face,
        thumb: hash.and_then(|h| {
            convert::cached(cache, Some(&h), Variant::Thumb256)
                .or_else(|| convert::cached(cache, Some(&h), Variant::Thumb1024))
        }),
        scan: p.camera.is_some_and(|c| prints::is_scanner(&c)),
        taken: p.taken,
    }
}

fn label(kind: &Kind) -> String {
    match kind {
        Kind::Dated => "Dated by you".into(),
        Kind::Looks(b) => b.label().into(),
        Kind::AgeUnknown => "Age not known".into(),
        Kind::People(names) => names.join(", "),
        Kind::Alike(tag) => tag.clone(),
        Kind::NotAnalysed => "Not analysed yet".into(),
    }
}

/// Tools → Report → No date.
#[tauri::command(async)]
pub fn undated_report(state: State<'_, AppState>) -> CmdResult<UndatedDto> {
    let open = state.open()?;
    let cat = open.cat()?;
    let sorted = undated::sort(&open.lib, &cat).map_err(err)?;
    let sections = |v: Vec<Section>| -> Vec<UndatedSectionDto> {
        v.into_iter()
            .map(|s| UndatedSectionDto {
                label: label(&s.kind),
                photos: s
                    .photos
                    .into_iter()
                    .map(|p| photo_dto(&cat, &open.cache, p))
                    .collect(),
            })
            .collect()
    };
    let mut groups: Vec<UndatedGroupDto> = sorted
        .people
        .into_iter()
        .map(|(name, s)| UndatedGroupDto {
            key: format!("person:{name}"),
            label: name,
            ages: true,
            sections: sections(s),
        })
        .collect();
    for (key, name, s) in [
        ("together", "People together", sorted.together),
        ("others", "Nobody named", sorted.others),
    ] {
        if !s.is_empty() {
            groups.push(UndatedGroupDto {
                key: key.into(),
                label: name.into(),
                ages: false,
                sections: sections(s),
            });
        }
    }
    Ok(UndatedDto {
        groups,
        bands: Band::ALL
            .into_iter()
            .map(|b| AgeBandDto {
                key: b.key().into(),
                label: b.label().into(),
            })
            .collect(),
        to_look: count(sorted.to_look),
    })
}

/// Look at how old the faces look, in the background, unless it is running.
#[tauri::command(async)]
pub fn undated_look(state: State<'_, AppState>) -> CmdResult<UndatedLookDto> {
    let open = state.open()?;
    {
        let mut j = job();
        if j.phase == "looking" {
            drop(j);
            return Ok(status());
        }
        *j = Job {
            phase: "looking",
            ..Job::default()
        };
        CANCEL.store(false, Ordering::SeqCst);
    }
    let spawned = std::thread::Builder::new()
        .name("no-date-ages".into())
        .spawn(move || {
            let result = (|| -> Result<u64, String> {
                let gpu = Settings::load().map(|s| s.ai.gpu).unwrap_or(true);
                let mut model = ImageModel::load_installed(gpu).map_err(err)?;
                let mut cat = open.lib.open_catalog().map_err(err)?;
                undated::look(
                    &open.lib,
                    &mut cat,
                    &open.cache,
                    &mut |img| match model.embed(img) {
                        // The graphics card hung: go on with the processor.
                        Err(AiError::GpuLost(_)) => {
                            model = ImageModel::load_installed(false)?;
                            model.embed(img)
                        }
                        r => r,
                    },
                    &mut |done, total| {
                        let mut j = job();
                        j.done = done;
                        j.total = total;
                    },
                    &CANCEL,
                )
                .map_err(err)
            })();
            let mut j = job();
            match result {
                Ok(n) => {
                    tracing::info!("no-date photos: looked at {n} faces");
                    j.phase = if CANCEL.load(Ordering::SeqCst) {
                        "stopped"
                    } else {
                        "done"
                    };
                }
                Err(e) => {
                    tracing::warn!("no-date photos: looking at ages failed: {e}");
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

#[tauri::command]
pub fn undated_look_status() -> UndatedLookDto {
    status()
}

/// Stop looking; what was found is kept.
#[tauri::command]
pub fn undated_look_stop() {
    CANCEL.store(true, Ordering::SeqCst);
}

fn ids(ids: &[String]) -> CmdResult<Vec<AssetId>> {
    ids.iter().map(|i| i.parse().map_err(err)).collect()
}

/// Put these photos in an age band; null: as they look.
#[tauri::command(async)]
pub fn undated_move(
    state: State<'_, AppState>,
    ids: Vec<String>,
    band: Option<String>,
) -> CmdResult<()> {
    let open = state.open()?;
    let band = match band {
        None => None,
        Some(b) => Some(Band::parse(&b).ok_or_else(|| format!("no such age: {b}"))?),
    };
    let photos = self::ids(&ids)?;
    let cat = open.cat()?;
    undated::move_to(&open.lib, &cat, &photos, band).map_err(err)
}

/// Keep when these photos were really taken; "" for not known.
#[tauri::command(async)]
pub fn undated_date(state: State<'_, AppState>, ids: Vec<String>, taken: String) -> CmdResult<()> {
    let open = state.open()?;
    let photos = self::ids(&ids)?;
    let today = chrono::Local::now().date_naive();
    let cat = open.cat()?;
    prints::set_taken(&open.lib, &cat, &photos, &taken, today).map_err(err)
}
