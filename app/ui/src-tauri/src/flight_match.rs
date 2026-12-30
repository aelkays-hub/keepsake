//! Flight matching for the UI (ADR-075; Tools → Flight matching): export
//! the photos for the matching process, import what it sends back (a dry
//! run first), and review the matches. The work is in
//! `keepsake_core::flights`; the export runs on a thread of its own and the
//! UI polls its progress.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use keepsake_core::catalog::{AssetId, FlightFields, FlightMatchListed, MatchFilter};
use keepsake_core::flights::export::{self, ExportOptions, ExportSummary};
use keepsake_core::flights::import::{self, Entered, Preview};
use keepsake_core::flights::review;
use tauri::State;

use crate::api::{
    CameraCountDto, FlightCandidateDto, FlightConflictDto, FlightExportStatusDto,
    FlightExportSummaryDto, FlightFieldsDto, FlightImportPreviewDto, FlightImportResultDto,
    FlightKeywordsDto, FlightMatchCountsDto, FlightMatchDto, FlightReplacementDto, StatusCountDto,
};
use crate::state::{err, AppState, CmdResult};

pub(crate) fn count(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

fn id_of(id: &str) -> CmdResult<AssetId> {
    id.trim()
        .parse()
        .map_err(|_| format!("{id} is not a photo id"))
}

// ── Export ──────────────────────────────────────────────────────────────

#[derive(Default)]
struct ExportState {
    running: bool,
    done: u64,
    total: u64,
    path: Option<String>,
    error: Option<String>,
    summary: Option<ExportSummary>,
}

static EXPORT: Mutex<ExportState> = Mutex::new(ExportState {
    running: false,
    done: 0,
    total: 0,
    path: None,
    error: None,
    summary: None,
});
static CANCEL: AtomicBool = AtomicBool::new(false);

fn export_state() -> MutexGuard<'static, ExportState> {
    EXPORT.lock().unwrap_or_else(|e| e.into_inner())
}

fn summary_dto(s: &ExportSummary) -> FlightExportSummaryDto {
    FlightExportSummaryDto {
        rows: count(s.rows),
        with_registration: count(s.with_registration),
        missing_capture_time: count(s.missing_capture_time),
        from_catalog: count(s.from_catalog),
        first_date: s.first_date.clone(),
        last_date: s.last_date.clone(),
        by_camera: s
            .by_camera
            .iter()
            .map(|(camera, n)| CameraCountDto {
                camera: camera.clone(),
                count: count(*n),
            })
            .collect(),
    }
}

fn export_dto() -> FlightExportStatusDto {
    let s = export_state();
    FlightExportStatusDto {
        running: s.running,
        done: count(s.done),
        total: count(s.total),
        path: s.path.clone(),
        error: s.error.clone(),
        summary: s.summary.as_ref().map(summary_dto),
    }
}

/// The file name the save dialog suggests
/// (`keepsake_flight_export_20261213.csv`).
#[tauri::command]
pub fn flight_export_default_name() -> String {
    export::default_file_name(chrono::Local::now().date_naive())
}

/// Start exporting to `path` (from the save dialog), aircraft photos only
/// unless `aviation_only` is false. Returns where it stands.
#[tauri::command(async)]
pub fn flight_export_start(
    state: State<'_, AppState>,
    path: String,
    aviation_only: bool,
) -> CmdResult<FlightExportStatusDto> {
    let path = path.trim();
    if path.is_empty() {
        return Err("choose where to save the export".into());
    }
    let mut out = PathBuf::from(path);
    if out.extension().is_none() {
        out.set_extension("csv");
    }
    let open = state.open()?;
    let exif = crate::import::exiftool()
        .ok_or("ExifTool could not be started, so the photos' EXIF cannot be read.")?;
    {
        let mut s = export_state();
        if s.running {
            return Err("an export is running already".into());
        }
        *s = ExportState {
            running: true,
            ..Default::default()
        };
    }
    CANCEL.store(false, Ordering::SeqCst);
    let spawned = std::thread::Builder::new()
        .name("flight-export".into())
        .spawn(move || {
            let result = (|| -> Result<ExportSummary, String> {
                let cat = open.lib.open_catalog().map_err(err)?;
                let opts = ExportOptions {
                    aviation_only,
                    ..Default::default()
                };
                let (rows, summary) = export::build(
                    &cat,
                    &open.lib,
                    exif,
                    &opts,
                    &mut |done, total| {
                        let mut s = export_state();
                        s.done = done;
                        s.total = total;
                    },
                    &CANCEL,
                )
                .map_err(err)?;
                export::write_csv(&rows, &out).map_err(err)?;
                Ok(summary)
            })();
            let mut s = export_state();
            s.running = false;
            match result {
                Ok(summary) => {
                    s.path = Some(crate::convert::path_text(&out));
                    s.summary = Some(summary);
                }
                Err(e) => {
                    tracing::warn!("flight export: {e}");
                    s.error = Some(e);
                }
            }
        });
    if let Err(e) = spawned {
        let mut s = export_state();
        s.running = false;
        s.error = Some(e.to_string());
    }
    Ok(export_dto())
}

/// Where the export stands.
#[tauri::command]
pub fn flight_export_status() -> FlightExportStatusDto {
    export_dto()
}

/// Stop the export (nothing is written).
#[tauri::command]
pub fn flight_export_cancel() {
    CANCEL.store(true, Ordering::SeqCst);
}

// ── Import ──────────────────────────────────────────────────────────────

pub(crate) fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub(crate) fn unhex(s: &str) -> Option<[u8; 32]> {
    let s = s.trim();
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        *o = u8::from_str_radix(s.get(i * 2..i * 2 + 2)?, 16).ok()?;
    }
    Some(out)
}

fn preview_dto(p: &Preview) -> FlightImportPreviewDto {
    FlightImportPreviewDto {
        file_blake3: hex(&p.file_blake3),
        rows_in_file: count(p.rows_in_file),
        to_write: count(p.to_write),
        by_status: p
            .by_status
            .iter()
            .map(|(status, n)| StatusCountDto {
                status: status.clone(),
                count: count(*n),
            })
            .collect(),
        new: count(p.new),
        changed: count(p.changed),
        unchanged: count(p.unchanged),
        conflicts: p
            .conflicts
            .iter()
            .map(|c| FlightConflictDto {
                id: c.asset_id.to_string(),
                line: count(c.line as u64),
                file_name: c.file_name.clone(),
                why: c.why.clone(),
            })
            .collect(),
        unknown_ids: p.unknown_ids.clone(),
        problems: p.problems.clone(),
        warnings: p.warnings.clone(),
    }
}

pub(crate) fn read_file(path: &str) -> CmdResult<Vec<u8>> {
    let path = path.trim();
    if path.is_empty() {
        return Err("choose the CSV file of flight matches".into());
    }
    std::fs::read(path).map_err(|e| format!("{path} could not be read: {e}"))
}

/// The dry run: what importing the file at `path` would do. Writes
/// nothing.
#[tauri::command(async)]
pub fn flight_import_preview(
    state: State<'_, AppState>,
    path: String,
) -> CmdResult<FlightImportPreviewDto> {
    let bytes = read_file(&path)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let p = import::preview(&cat, &bytes).map_err(err)?;
    Ok(preview_dto(&p))
}

/// Import the file at `path`, which must still be the file previewed
/// (`file_blake3`): the catalog is copied to the library's `backups`
/// folder first.
#[tauri::command(async)]
pub fn flight_import_apply(
    state: State<'_, AppState>,
    path: String,
    file_blake3: String,
) -> CmdResult<FlightImportResultDto> {
    let expected = unhex(&file_blake3).ok_or("preview the file first")?;
    let bytes = read_file(&path)?;
    let name = std::path::Path::new(path.trim())
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let open = state.open()?;
    let mut cat = open.writer()?;
    let backup = import::backup_path(open.lib.root(), chrono::Utc::now());
    let done = import::apply(&mut cat, &bytes, &name, &expected, &backup).map_err(err)?;
    Ok(FlightImportResultDto {
        preview: preview_dto(&done.preview),
        backup: crate::convert::path_text(&done.backup),
    })
}

// ── Review ──────────────────────────────────────────────────────────────

fn fields_dto(f: &FlightFields) -> FlightFieldsDto {
    FlightFieldsDto {
        registration: f.registration.clone(),
        flight_number: f.flight_number.clone(),
        callsign: f.callsign.clone(),
        airline: f.airline.clone(),
        aircraft_type: f.aircraft_type.clone(),
        origin_icao: f.origin_icao.clone(),
        destination_icao: f.destination_icao.clone(),
        event: f.event.clone(),
        event_time_utc: f.event_time_utc.clone(),
    }
}

fn taken(ts_ms: Option<i64>, offset_min: Option<i64>) -> Option<String> {
    let t = ts_ms? + offset_min.unwrap_or(0) * 60_000;
    chrono::DateTime::from_timestamp_millis(t).map(|d| d.format("%Y-%m-%d %H:%M").to_string())
}

fn match_dto(l: &FlightMatchListed, yours: &Entered) -> FlightMatchDto {
    let m = &l.m;
    FlightMatchDto {
        id: m.asset_id.to_string(),
        file_name: l.primary_name.clone(),
        taken: taken(l.capture_ts_ms, l.capture_utc_offset_min),
        status: m.match_status.clone(),
        review: m.review.clone(),
        conflict: m.conflict.clone(),
        flight: fields_dto(&m.fields),
        confidence: m.confidence,
        camera_offset_minutes: m.camera_offset_applied_minutes,
        notes: m.notes.clone(),
        candidates: review::candidates_of(m)
            .iter()
            .map(|c| FlightCandidateDto {
                flight: fields_dto(&c.fields),
                confidence: c.confidence,
            })
            .collect(),
        accepted_index: m.accepted_index,
        confirmed: (m.review == "accepted").then(|| fields_dto(&m.confirmed)),
        keywords_added: m.keywords_added,
        your_registrations: yours.registrations.clone(),
        your_flights: yours.flights.clone(),
    }
}

/// The kept matches: of `statuses` and `reviews` (empty: all), only
/// conflicts with `conflicts_only`.
#[tauri::command(async)]
pub fn flight_matches(
    state: State<'_, AppState>,
    statuses: Vec<String>,
    reviews: Vec<String>,
    conflicts_only: bool,
) -> CmdResult<Vec<FlightMatchDto>> {
    let open = state.open()?;
    let cat = open.cat()?;
    let filter = MatchFilter {
        statuses,
        reviews,
        conflicts_only,
    };
    let rows = review::list(&cat, &filter).map_err(err)?;
    Ok(rows.iter().map(|(l, yours)| match_dto(l, yours)).collect())
}

/// How many matches are kept, by status and review.
#[tauri::command(async)]
pub fn flight_match_counts(state: State<'_, AppState>) -> CmdResult<FlightMatchCountsDto> {
    let open = state.open()?;
    let cat = open.cat()?;
    let c = cat.read(|tx| tx.flight_match().counts()).map_err(err)?;
    let list = |v: &[(String, u64)]| {
        v.iter()
            .map(|(status, n)| StatusCountDto {
                status: status.clone(),
                count: count(*n),
            })
            .collect()
    };
    Ok(FlightMatchCountsDto {
        by_status: list(&c.by_status),
        by_review: list(&c.by_review),
        conflicts: count(c.conflicts),
    })
}

fn one(state: &AppState, id: AssetId) -> CmdResult<FlightMatchDto> {
    let open = state.open()?;
    let cat = open.cat()?;
    let rows = cat
        .read(|tx| tx.flight_match().list(&MatchFilter::default()))
        .map_err(err)?;
    let l = rows
        .iter()
        .find(|l| l.m.asset_id == id)
        .ok_or_else(|| format!("photo {id} has no flight match"))?;
    let tags = cat.read(|tx| tx.tags().for_asset(id)).map_err(err)?;
    Ok(match_dto(l, &Entered::of(&tags)))
}

fn replacement_dto(r: &review::Replacement) -> FlightReplacementDto {
    let names =
        |v: &[keepsake_core::catalog::TagPath]| v.iter().map(|t| t.to_lightroom()).collect();
    FlightReplacementDto {
        removed: names(&r.removed),
        added: names(&r.added),
    }
}

/// The keywords accepting candidate `index` (or the row's own flight)
/// would change (with `replace`, also those it disagrees with); nothing
/// is written.
#[tauri::command(async)]
pub fn flight_match_replacement(
    state: State<'_, AppState>,
    id: String,
    index: Option<u32>,
    replace: Option<bool>,
) -> CmdResult<FlightReplacementDto> {
    let id = id_of(&id)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let r = review::plan_for(&cat, id, index, replace.unwrap_or(true)).map_err(err)?;
    Ok(replacement_dto(&r))
}

/// Accept candidate `index` (0-based) of a photo's match, or its own
/// flight without `index`, and give the photo the flight's registration
/// and route keywords where it has none. With `replace`, its registration
/// or route keywords the flight disagrees with are replaced by its own.
/// Returns the keywords removed and added.
#[tauri::command(async)]
pub fn flight_match_accept(
    state: State<'_, AppState>,
    id: String,
    index: Option<u32>,
    replace: Option<bool>,
) -> CmdResult<FlightReplacementDto> {
    let id = id_of(&id)?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    let (_, change) =
        review::accept_with_keywords(&mut cat, &open.lib, id, index, replace.unwrap_or(false))
            .map_err(err)?;
    Ok(replacement_dto(&change))
}

fn ids_of(ids: &[String]) -> CmdResult<Vec<AssetId>> {
    ids.iter().map(|s| id_of(s)).collect()
}

/// What accepting candidate `index` for every photo of `ids` (a group: the
/// same flight on the same day) would change in their keywords, each once.
#[tauri::command(async)]
pub fn flight_match_replacement_many(
    state: State<'_, AppState>,
    ids: Vec<String>,
    index: Option<u32>,
    replace: Option<bool>,
) -> CmdResult<FlightReplacementDto> {
    let ids = ids_of(&ids)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let r = review::plan_many(&cat, &ids, index, replace.unwrap_or(true)).map_err(err)?;
    Ok(replacement_dto(&r))
}

/// What the Accept box proposes for the flight chosen (candidate `index`)
/// across the photos of `ids`: every keyword of it they lack, and those
/// it disagrees with to remove.
#[tauri::command(async)]
pub fn flight_match_proposal(
    state: State<'_, AppState>,
    ids: Vec<String>,
    index: Option<u32>,
) -> CmdResult<FlightReplacementDto> {
    let ids = ids_of(&ids)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let r = review::proposal_many(&cat, &ids, index).map_err(err)?;
    Ok(replacement_dto(&r))
}

/// Accept candidate `index` for every photo of `ids`, each with its own
/// keywords; returns the keywords removed and added across them.
#[tauri::command(async)]
pub fn flight_match_accept_many(
    state: State<'_, AppState>,
    ids: Vec<String>,
    index: Option<u32>,
    replace: Option<bool>,
) -> CmdResult<FlightReplacementDto> {
    let ids = ids_of(&ids)?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    let r = review::accept_many(&mut cat, &open.lib, &ids, index, replace.unwrap_or(false))
        .map_err(err)?;
    Ok(replacement_dto(&r))
}

/// Accept candidate `index` for every photo of `ids` with the keywords the
/// user settled on (`Aircraft|Flight|EK242` form): those of `remove` are
/// taken out, those of `add` put in where missing. Returns what changed.
#[tauri::command(async)]
pub fn flight_match_accept_with(
    state: State<'_, AppState>,
    ids: Vec<String>,
    index: Option<u32>,
    add: Vec<String>,
    remove: Vec<String>,
) -> CmdResult<FlightReplacementDto> {
    let ids = ids_of(&ids)?;
    let paths = |v: &[String]| -> CmdResult<Vec<keepsake_core::catalog::TagPath>> {
        v.iter()
            .map(|s| keepsake_core::catalog::TagPath::parse_lightroom(s.trim()).map_err(err))
            .collect()
    };
    let (add, remove) = (paths(&add)?, paths(&remove)?);
    let open = state.open()?;
    let mut cat = open.writer()?;
    let r =
        review::accept_many_with(&mut cat, &open.lib, &ids, index, &add, &remove).map_err(err)?;
    Ok(replacement_dto(&r))
}

/// The keywords for an airport typed in the Accept box: its code (IATA
/// where known) and its country, as Add route writes them.
#[tauri::command(async)]
pub fn flight_airport_keywords(code: String, to: bool) -> CmdResult<Vec<String>> {
    Ok(review::airport_keywords(&code, to)
        .map_err(err)?
        .iter()
        .map(|t| t.to_lightroom())
        .collect())
}

/// The thumbnail of each photo of `ids` (a file path, when made) and when
/// it was taken to the millisecond (`2022-12-04 14:19:05.120`, its local
/// time); the review's grid of a group's photos.
#[tauri::command(async)]
pub fn flight_thumbs(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> CmdResult<Vec<(Option<String>, Option<String>)>> {
    let ids = ids_of(&ids)?;
    let open = state.open()?;
    let cat = open.cat()?;
    ids.iter()
        .map(|&a| {
            let hash = keepsake_core::render::source::source_hash(&cat, a).map_err(err)?;
            let thumb = crate::convert::cached(
                &open.cache,
                hash.as_ref(),
                keepsake_core::render::Variant::Thumb256,
            );
            let at = cat
                .read(|tx| tx.assets().get(a))
                .map_err(err)?
                .and_then(|x| x.capture)
                .and_then(|c| {
                    let t = c.utc_ms + i64::from(c.utc_offset_min.unwrap_or(0)) * 60_000;
                    chrono::DateTime::from_timestamp_millis(t)
                })
                .map(|d| d.format("%Y-%m-%d %H:%M:%S%.3f").to_string());
            Ok((thumb, at))
        })
        .collect()
}

/// Reject every photo of `ids`.
#[tauri::command(async)]
pub fn flight_match_reject_many(state: State<'_, AppState>, ids: Vec<String>) -> CmdResult<()> {
    let ids = ids_of(&ids)?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    review::reject_many(&mut cat, &ids).map_err(err)
}

/// Undo the decision for every photo of `ids`.
#[tauri::command(async)]
pub fn flight_match_reopen_many(state: State<'_, AppState>, ids: Vec<String>) -> CmdResult<()> {
    let ids = ids_of(&ids)?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    review::reopen_many(&mut cat, &ids).map_err(err)
}

/// Reject every flight of a photo's match.
#[tauri::command(async)]
pub fn flight_match_reject(state: State<'_, AppState>, id: String) -> CmdResult<FlightMatchDto> {
    let id = id_of(&id)?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    review::reject(&mut cat, id).map_err(err)?;
    one(&state, id)
}

/// Undo an accept or reject.
#[tauri::command(async)]
pub fn flight_match_reopen(state: State<'_, AppState>, id: String) -> CmdResult<FlightMatchDto> {
    let id = id_of(&id)?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    review::reopen(&mut cat, id).map_err(err)?;
    one(&state, id)
}

/// Give accepted matches (those of `ids`, else all) their route keywords.
#[tauri::command(async)]
pub fn flight_match_add_route_keywords(
    state: State<'_, AppState>,
    ids: Option<Vec<String>>,
) -> CmdResult<FlightKeywordsDto> {
    let ids: Option<Vec<AssetId>> = ids
        .map(|v| v.iter().map(|s| id_of(s)).collect::<CmdResult<_>>())
        .transpose()?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    let r = review::add_route_keywords(&mut cat, &open.lib, ids.as_deref()).map_err(err)?;
    Ok(FlightKeywordsDto {
        added: count(r.added),
        already: count(r.already),
        other_route: count(r.other_route.len() as u64),
        nothing_to_add: count(r.nothing_to_add),
    })
}

/// Add the accepted registration as the photo's registration keyword
/// (refused when it has one). Returns the keyword.
#[tauri::command(async)]
pub fn flight_match_add_registration(state: State<'_, AppState>, id: String) -> CmdResult<String> {
    let id = id_of(&id)?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    let k = review::add_registration(&mut cat, &open.lib, id).map_err(err)?;
    Ok(k.to_lightroom())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_travel_as_hex() {
        let h: [u8; 32] = std::array::from_fn(|i| (i * 37) as u8);
        assert_eq!(unhex(&hex(&h)), Some(h));
        assert_eq!(unhex("zz"), None);
    }
}
