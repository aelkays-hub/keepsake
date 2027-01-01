//! Tools → Place locations (ADR-103): coordinates for photos from the place
//! names the user gave them. The work is in `keepsake_core::geotag`; asking
//! and saving run on a thread of their own and the screen asks how it stands.
//! Nothing is sent but by `geotag_ask`, which only the user's click calls.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use keepsake_core::ai::cloud::UreqHttp;
use keepsake_core::geotag::{self, Decision, Pace, Rename, Saved, Spot, SpotName};
use keepsake_core::library::Library;
use keepsake_core::settings::{PlacesSettings, Settings};
use tauri::{AppHandle, Emitter, State};

use crate::api::{
    EditProgress, GeotagDecisionDto, GeotagDto, GeotagPlaceDto, GeotagRenameDto, GeotagStatusDto,
    PlaceSpotDto, SpotDto, SpotNameDto,
};
use crate::state::{err, AppState, CmdResult};

const IDLE: GeotagStatusDto = GeotagStatusDto {
    asking: false,
    saving: false,
    renaming: false,
    done: 0,
    total: 0,
    saved: None,
    stopped: false,
    problem: None,
};

static NOW: Mutex<GeotagStatusDto> = Mutex::new(IDLE);
static STOP: AtomicBool = AtomicBool::new(false);
/// One for the whole program: its rule is a question a second in all.
static PACE: Pace = Pace::new(geotag::EVERY);

fn now() -> MutexGuard<'static, GeotagStatusDto> {
    NOW.lock().unwrap_or_else(|p| p.into_inner())
}

fn spot(s: Spot) -> SpotDto {
    SpotDto {
        lat: s.lat,
        lon: s.lon,
        label: s.label,
    }
}

fn spots(v: Option<Vec<Spot>>) -> Option<Vec<SpotDto>> {
    v.map(|v| v.into_iter().map(spot).collect())
}

/// Every place, what was found for it and what the user said.
#[tauri::command(async)]
pub fn geotag_list(state: State<'_, AppState>) -> CmdResult<GeotagDto> {
    let settings = Settings::load().map_err(err)?.places;
    let open = state.open()?;
    let cat = open.cat()?;
    let o = geotag::overview(&open.lib, &cat).map_err(err)?;
    Ok(GeotagDto {
        places: o
            .places
            .into_iter()
            .map(|p| GeotagPlaceDto {
                key: p.key,
                country: p.country,
                city: p.city,
                name: p.name,
                home: p.home,
                private: p.private,
                called: p.called,
                address: p.address,
                all: p.all,
                items: p.items,
                located: p.located,
                waiting: p.waiting,
                found: spots(p.found),
                city_found: spots(p.city_found),
                skip: matches!(p.decision, Some(Decision::Skip)),
                confirmed: matches!(p.decision, Some(Decision::Confirmed)),
                spot: match p.decision {
                    Some(Decision::Use(s)) => Some(spot(s)),
                    _ => None,
                },
                spots: p
                    .spots
                    .into_iter()
                    .map(|s| PlaceSpotDto {
                        name: s.name,
                        photos: s.items,
                        lat: s.at.map(|p| p.0),
                        lon: s.at.map(|p| p.1),
                    })
                    .collect(),
            })
            .collect(),
        country_only: o.country_only,
        camera: o.camera,
        enabled: settings.enabled,
        service: settings.service,
        own_service: geotag::SERVICE.to_owned(),
    })
}

/// Turn the place search off, or use another one.
#[tauri::command(async)]
pub fn geotag_service(enabled: bool, service: String) -> CmdResult<()> {
    let service = geotag::service_url(&service).map_err(err)?;
    let mut s = Settings::load().map_err(err)?;
    s.places = PlacesSettings { enabled, service };
    s.save().map_err(err)?;
    Ok(())
}

/// Keep what the user said of these places. No photo's record changes yet.
#[tauri::command(async)]
pub fn geotag_decide(
    state: State<'_, AppState>,
    decisions: Vec<GeotagDecisionDto>,
) -> CmdResult<()> {
    let lib = state.open()?.lib.clone();
    let said = decisions
        .into_iter()
        .map(|d| {
            let to = match d.spot {
                Some(s) => Some(Decision::Use(Spot {
                    lat: s.lat,
                    lon: s.lon,
                    label: s.label,
                })),
                None => d.skip.then_some(Decision::Skip),
            };
            (d.key, to)
        })
        .collect();
    geotag::decide(&lib, said).map_err(err)
}

/// Keep a place's address, whether it is private, and what it is called on
/// Flickr while it is. No photo's record
/// changes yet.
#[tauri::command(async)]
pub fn geotag_describe(
    state: State<'_, AppState>,
    key: String,
    address: Option<String>,
    private: bool,
    called: Option<String>,
) -> CmdResult<()> {
    let lib = state.open()?.lib.clone();
    if busy(&now()) {
        return Err(BUSY.into());
    }
    geotag::describe(&lib, &key, address.as_deref(), private, called.as_deref()).map_err(err)
}

/// The user's word for a place's address, and its coordinates if they have
/// them (ADR-107). No photo's record changes yet.
#[tauri::command(async)]
pub fn geotag_confirm(
    state: State<'_, AppState>,
    key: String,
    address: String,
    lat: Option<f64>,
    lon: Option<f64>,
) -> CmdResult<()> {
    let lib = state.open()?.lib.clone();
    if busy(&now()) {
        return Err(BUSY.into());
    }
    geotag::confirm(&lib, &key, &address, lat.zip(lon)).map_err(err)
}

const BUSY: &str = "places are being worked on already";

fn busy(n: &GeotagStatusDto) -> bool {
    n.asking || n.saving || n.renaming
}

/// Take the turn as `to` says; an error while something else runs.
fn begin(to: GeotagStatusDto) -> CmdResult<()> {
    let mut n = now();
    if busy(&n) {
        return Err(BUSY.into());
    }
    *n = to;
    STOP.store(false, Ordering::SeqCst);
    Ok(())
}

fn spawn(work: impl FnOnce() -> CmdResult<()> + Send + 'static) -> CmdResult<()> {
    let spawned = std::thread::Builder::new()
        .name("place-locations".into())
        .spawn(move || {
            let r = work();
            let mut n = now();
            (n.asking, n.saving, n.renaming) = (false, false, false);
            if let Err(e) = r {
                n.problem = Some(e);
            }
            if let Some(p) = &n.problem {
                tracing::warn!("place locations: {p}");
            }
        });
    spawned.map(drop).map_err(|e| {
        *now() = IDLE;
        err(e)
    })
}

fn progress(done: u64, total: u64) {
    let mut n = now();
    (n.done, n.total) = (done, total);
}

/// Ask the place search about these places, in the background: follow with
/// `geotag_status`.
#[tauri::command(async)]
pub fn geotag_ask(state: State<'_, AppState>, keys: Vec<String>) -> CmdResult<()> {
    let settings = Settings::load().map_err(err)?.places;
    if !settings.enabled {
        return Err("the place search is turned off".into());
    }
    let lib = state.open()?.lib.clone();
    begin(GeotagStatusDto {
        asking: true,
        ..IDLE
    })?;
    spawn(move || {
        let cat = lib.open_catalog().map_err(err)?;
        let r = geotag::look_up(
            &lib,
            &cat,
            &keys,
            &UreqHttp::new(),
            &settings.service,
            &PACE,
            &mut progress,
            &STOP,
        )
        .map_err(err)?;
        now().stopped = r.stopped;
        Ok(())
    })
}

/// Give the photos of the accepted places their location, in the background:
/// follow with `geotag_status`.
#[tauri::command(async)]
pub fn geotag_save(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let lib = state.open()?.lib.clone();
    begin(GeotagStatusDto {
        saving: true,
        ..IDLE
    })?;
    spawn(move || {
        let backup = backup(&lib, "locations");
        let mut cat = lib.open_catalog().map_err(err)?;
        let r = geotag::save(&lib, &mut cat, &backup, &mut progress, &STOP).map_err(err)?;
        ended(&app, &r);
        Ok(())
    })
}

/// Rename a place on every photo and video that has it, in the background:
/// follow with `geotag_status`.
#[tauri::command(async)]
pub fn geotag_rename(
    app: AppHandle,
    state: State<'_, AppState>,
    rename: GeotagRenameDto,
) -> CmdResult<()> {
    let lib = state.open()?.lib.clone();
    begin(GeotagStatusDto {
        renaming: true,
        ..IDLE
    })?;
    let to = Rename {
        key: rename.key,
        country: rename.country,
        city: rename.city,
        name: rename.name,
        whole_city: rename.whole_city,
    };
    spawn(move || {
        let backup = backup(&lib, "names");
        let mut cat = lib.open_catalog().map_err(err)?;
        let r = geotag::rename(&lib, &mut cat, &backup, &to, &mut progress, &STOP).map_err(err)?;
        ended(&app, &r);
        Ok(())
    })
}

/// Make these the spots within a place (ADR-106), on its photos and videos
/// too, in the background: follow with `geotag_status`.
#[tauri::command(async)]
pub fn geotag_spots(
    app: AppHandle,
    state: State<'_, AppState>,
    key: String,
    spots: Vec<SpotNameDto>,
) -> CmdResult<()> {
    let lib = state.open()?.lib.clone();
    begin(GeotagStatusDto {
        renaming: true,
        ..IDLE
    })?;
    let to: Vec<SpotName> = spots
        .into_iter()
        .map(|s| SpotName {
            was: s.was,
            name: s.name,
            at: s.lat.zip(s.lon),
        })
        .collect();
    spawn(move || {
        let backup = backup(&lib, "spots");
        let mut cat = lib.open_catalog().map_err(err)?;
        let r = geotag::set_spots(&lib, &mut cat, &backup, &key, &to, &mut progress, &STOP)
            .map_err(err)?;
        ended(&app, &r);
        Ok(())
    })
}

/// The spots listed within a place, for the inspector.
#[tauri::command(async)]
pub fn place_spots(
    state: State<'_, AppState>,
    country: Option<String>,
    city: Option<String>,
    name: Option<String>,
) -> CmdResult<Vec<String>> {
    let key = geotag::key(country.as_deref(), city.as_deref(), name.as_deref());
    geotag::spots(&state.open()?.lib, &key).map_err(err)
}

/// List a spot typed in the inspector within its place.
#[tauri::command(async)]
pub fn place_spot_add(
    state: State<'_, AppState>,
    country: Option<String>,
    city: Option<String>,
    name: Option<String>,
    spot: String,
) -> CmdResult<()> {
    let key = geotag::key(country.as_deref(), city.as_deref(), name.as_deref());
    geotag::add_spot(&state.open()?.lib, &key, &spot).map_err(err)
}

fn backup(lib: &Library, what: &str) -> std::path::PathBuf {
    lib.root().join("backups").join(format!(
        "catalog-before-place-{what}-{}.db",
        chrono::Utc::now().format("%Y%m%d-%H%M%S")
    ))
}

fn ended(app: &AppHandle, r: &Saved) {
    {
        let mut n = now();
        n.saved = Some(r.items);
        n.stopped = r.stopped;
        n.problem = r
            .failed
            .first()
            .map(|(_, why)| format!("{} items could not be saved: {why}", r.failed.len()));
    }
    // An open inspector shows the change.
    let _ = app.emit(
        "edit://progress",
        EditProgress {
            done: 1,
            total: 1,
            finished: true,
            errors: Vec::new(),
        },
    );
}

#[tauri::command]
pub fn geotag_status() -> GeotagStatusDto {
    now().clone()
}

/// Stop asking or saving: what is done stays.
#[tauri::command]
pub fn geotag_stop() {
    STOP.store(true, Ordering::SeqCst);
}

/// Show a spot on OpenStreetMap in the browser; with none, the page about
/// its copyright.
#[tauri::command(async)]
pub fn geotag_open(lat: Option<f64>, lon: Option<f64>) -> CmdResult<()> {
    let url = match lat.zip(lon) {
        Some((lat, lon)) => geotag::map_page(lat, lon).map_err(err)?,
        None => "https://www.openstreetmap.org/copyright".to_owned(),
    };
    keepsake_core::external::open_url(&url).map_err(err)
}
