//! Flight matching → Missing details (ADR-099): export the aircraft photos
//! with a flight detail missing, and fill the blanks from the file sent
//! back. The work is in `keepsake_core::flights::blanks`; filling runs on a
//! thread of its own and the screen asks how it stands.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use keepsake_core::flights::blanks::{self, Counts};
use tauri::{AppHandle, Emitter, State};

use crate::api::{EditProgress, FlightBlanksDto, FlightBlanksPreviewDto, FlightBlanksStatusDto};
use crate::flight_match::{count, hex, read_file, unhex};
use crate::state::{err, AppState, CmdResult};

const IDLE: FlightBlanksStatusDto = FlightBlanksStatusDto {
    running: false,
    done: 0,
    total: 0,
    filled: None,
    stopped: false,
    problem: None,
};

static NOW: Mutex<FlightBlanksStatusDto> = Mutex::new(IDLE);
static STOP: AtomicBool = AtomicBool::new(false);

fn now() -> MutexGuard<'static, FlightBlanksStatusDto> {
    NOW.lock().unwrap_or_else(|p| p.into_inner())
}

fn counts_dto(c: &Counts) -> FlightBlanksDto {
    FlightBlanksDto {
        photos: count(c.photos),
        airline: count(c.airline),
        flight_number: count(c.flight_number),
        from: count(c.from),
        to: count(c.to),
    }
}

/// How many photos have something missing.
#[tauri::command(async)]
pub fn flight_blanks_scan(state: State<'_, AppState>, started: bool) -> CmdResult<FlightBlanksDto> {
    let open = state.open()?;
    let cat = open.cat()?;
    let rows = blanks::scan(&cat, started).map_err(err)?;
    Ok(counts_dto(&blanks::counts(&rows)))
}

/// Save them to `path` (from the save dialog).
#[tauri::command(async)]
pub fn flight_blanks_export(
    state: State<'_, AppState>,
    path: String,
    started: bool,
) -> CmdResult<FlightBlanksDto> {
    let mut out = PathBuf::from(path.trim());
    if out.as_os_str().is_empty() {
        return Err("choose where to save the file".into());
    }
    if out.extension().is_none() {
        out.set_extension("csv");
    }
    let open = state.open()?;
    let cat = open.cat()?;
    let rows = blanks::scan(&cat, started).map_err(err)?;
    blanks::write(&rows, &out).map_err(err)?;
    Ok(counts_dto(&blanks::counts(&rows)))
}

/// What filling from the file at `path` would do. Writes nothing.
#[tauri::command(async)]
pub fn flight_blanks_preview(
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<FlightBlanksPreviewDto> {
    let bytes = read_file(&path)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let p = blanks::preview(&cat, &bytes).map_err(err)?;
    let [registration, airline, flight_number, from, to] = p.filled.map(count);
    Ok(FlightBlanksPreviewDto {
        file_blake3: hex(&p.file_blake3),
        rows_in_file: count(p.rows_in_file),
        photos: count(p.photos),
        registration,
        airline,
        flight_number,
        from,
        to,
        kept: p.kept,
        unknown: count(p.unknown),
        problems: p.problems,
    })
}

/// Fill the blanks from the file at `path`, which must still be the file
/// previewed, in the background: follow with `flight_blanks_status`.
#[tauri::command(async)]
pub fn flight_blanks_fill(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
    file_blake3: String,
) -> CmdResult<FlightBlanksStatusDto> {
    let expected = unhex(&file_blake3).ok_or("choose the file first")?;
    let bytes = read_file(&path)?;
    let lib = state.open()?.lib.clone();
    {
        let mut n = now();
        if n.running {
            return Err("blanks are being filled already".into());
        }
        *n = FlightBlanksStatusDto {
            running: true,
            ..IDLE
        };
    }
    STOP.store(false, Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("flight-blanks".into())
        .spawn(move || {
            let backup = lib.root().join("backups").join(format!(
                "catalog-before-flight-details-{}.db",
                chrono::Utc::now().format("%Y%m%d-%H%M%S")
            ));
            let r = lib.open_catalog().map_err(err).and_then(|mut cat| {
                let mut progress = |done, total| {
                    let mut n = now();
                    (n.done, n.total) = (count(done), count(total));
                };
                blanks::fill(
                    &lib,
                    &mut cat,
                    &bytes,
                    &expected,
                    &backup,
                    &mut progress,
                    &STOP,
                )
                .map_err(err)
            });
            {
                let mut n = now();
                n.running = false;
                match r {
                    Ok(o) => {
                        n.filled = Some(count(o.photos));
                        n.stopped = o.stopped;
                        n.problem = o.failed.first().map(|(_, why)| {
                            format!("{} photos could not be filled: {why}", o.failed.len())
                        });
                    }
                    Err(e) => n.problem = Some(e),
                }
                if let Some(p) = &n.problem {
                    tracing::warn!("flight details: {p}");
                }
            }
            // The library's own lists follow.
            let _ = app.emit(
                "edit://progress",
                EditProgress {
                    done: 1,
                    total: 1,
                    finished: true,
                    errors: Vec::new(),
                },
            );
        });
    if let Err(e) = spawned {
        now().running = false;
        return Err(err(e));
    }
    Ok(now().clone())
}

#[tauri::command]
pub fn flight_blanks_status() -> FlightBlanksStatusDto {
    now().clone()
}

/// Stop filling: the photos done keep what they got.
#[tauri::command]
pub fn flight_blanks_stop() {
    STOP.store(true, Ordering::SeqCst);
}
