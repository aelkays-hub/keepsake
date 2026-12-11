//! Metadata edits from the inspector and keyboard. Every edit goes through
//! `MetadataService`, which updates the catalog and writes the XMP
//! sidecars. Up to [`INLINE`] assets are edited at once; larger selections
//! run on a background thread and report with `edit://progress`.

use std::sync::Arc;

use keepsake_core::catalog::{AssetId, Rating, Shared, TagPath};
use keepsake_core::metadata::{Change, MetadataService};
use tauri::{AppHandle, Emitter, State};

use crate::api::{
    EditProgress, EditResult, KeywordCount, Selection, SelectionSummary, ShiftSample,
    TimeShiftPreview,
};
use crate::convert;
use crate::state::{err, AppState, CmdResult, Open};

const INLINE: usize = 50;

pub(crate) fn resolve(state: &AppState, sel: &Selection) -> CmdResult<Vec<AssetId>> {
    let mut out = convert::ids(&sel.ids)?;
    if let Some(v) = sel.view {
        state.with_view(v, |view| {
            for (from, to) in &sel.ranges {
                let a = (*from as usize).min(view.ids.len());
                let b = (*to as usize).min(view.ids.len());
                if a < b {
                    out.extend_from_slice(&view.ids[a..b]);
                }
            }
        })?;
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// Items per progress report in the background (and per `edit_many` call).
const REPORT_EVERY: usize = 200;

fn apply(
    app: &AppHandle,
    open: Arc<Open>,
    ids: Vec<AssetId>,
    change: Change,
) -> CmdResult<EditResult> {
    if ids.len() <= INLINE {
        let mut cat = open.writer()?;
        let failed = MetadataService::new(&open.lib, &mut cat).edit_many(&ids, &change);
        if let Some((_, e)) = failed.into_iter().next() {
            return Err(err(e));
        }
        return Ok(EditResult {
            changed: ids.len() as u64,
            background: false,
        });
    }
    let total = ids.len() as u64;
    let app = app.clone();
    std::thread::Builder::new()
        .name("metadata-edit".into())
        .spawn(move || {
            let mut errors = Vec::new();
            let Ok(mut cat) = open.lib.open_catalog() else {
                return;
            };
            let mut svc = MetadataService::new(&open.lib, &mut cat);
            let mut done = 0u64;
            for chunk in ids.chunks(REPORT_EVERY) {
                for (id, e) in svc.edit_many(chunk, &change) {
                    if errors.len() < 20 {
                        errors.push(format!("{id}: {e}"));
                    }
                }
                done += chunk.len() as u64;
                let _ = app.emit(
                    "edit://progress",
                    EditProgress {
                        done,
                        total,
                        finished: done == total,
                        errors: errors.clone(),
                    },
                );
            }
        })
        .map_err(err)?;
    Ok(EditResult {
        changed: total,
        background: true,
    })
}

#[tauri::command(async)]
pub fn edit_rating(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    rating: u8,
) -> CmdResult<EditResult> {
    let r = Rating::new(rating.min(5)).map_err(err)?;
    let ids = resolve(&state, &selection)?;
    apply(&app, state.open()?, ids, Change::Rating(r))
}

#[tauri::command(async)]
pub fn edit_label(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    label: Option<String>,
) -> CmdResult<EditResult> {
    let ids = resolve(&state, &selection)?;
    let label = label.filter(|l| !l.is_empty());
    apply(&app, state.open()?, ids, Change::Label(label))
}

/// Set (or clear, with `None`) the comment of every selected item.
#[tauri::command(async)]
pub fn edit_comment(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    comment: Option<String>,
) -> CmdResult<EditResult> {
    let ids = resolve(&state, &selection)?;
    apply(&app, state.open()?, ids, Change::Comment(comment))
}

/// What the selection has in common: rating, label, comment and keywords.
#[tauri::command(async)]
pub fn selection_summary(
    state: State<'_, AppState>,
    selection: Selection,
) -> CmdResult<SelectionSummary> {
    let ids = resolve(&state, &selection)?;
    let open = state.open()?;
    let s = keepsake_core::metadata::selection_summary(&*open.cat()?, &ids).map_err(err)?;
    let (label, label_mixed) = split(s.fields.label);
    let (comment, comment_mixed) = split(s.fields.comment);
    Ok(SelectionSummary {
        count: s.fields.count,
        rating: match s.fields.rating {
            Shared::Same(r) => Some(r),
            _ => None,
        },
        label,
        label_mixed,
        comment,
        comment_mixed,
        keywords: counts(s.keywords),
        ai_tags: counts(s.ai_tags),
    })
}

fn counts(v: Vec<(TagPath, u64)>) -> Vec<KeywordCount> {
    v.into_iter()
        .map(|(k, count)| KeywordCount {
            keyword: k.to_lightroom(),
            count,
        })
        .collect()
}

/// A shared optional value as (value, mixed).
fn split(v: Shared<Option<String>>) -> (Option<String>, bool) {
    match v {
        Shared::Same(x) => (x, false),
        Shared::Mixed => (None, true),
        Shared::Empty => (None, false),
    }
}

/// Add and remove keywords (Lightroom-style paths, `Places|Lake`).
#[tauri::command(async)]
pub fn edit_keywords(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    add: Vec<String>,
    remove: Vec<String>,
) -> CmdResult<EditResult> {
    let parse = |v: &[String]| -> CmdResult<Vec<TagPath>> {
        v.iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| TagPath::parse_lightroom(s).map_err(err))
            .collect()
    };
    let add = parse(&add)?;
    let remove = parse(&remove)?;
    let ids = resolve(&state, &selection)?;
    apply(&app, state.open()?, ids, Change::Keywords { add, remove })
}

/// Photos dropped on a line of the sidebar's aircraft tree: each keyword
/// (`Aircraft|Airline|KLM`) replaces the photos' others of its kind; their
/// other keywords stay.
#[tauri::command(async)]
pub fn edit_replace_keywords(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    keywords: Vec<String>,
) -> CmdResult<EditResult> {
    let set: Vec<TagPath> = keywords
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| TagPath::parse_lightroom(s).map_err(err))
        .collect::<CmdResult<_>>()?;
    if set.is_empty() {
        return Err("no keyword to set".into());
    }
    let ids = resolve(&state, &selection)?;
    apply(&app, state.open()?, ids, Change::ReplaceKind(set))
}

/// Remove on-device AI tags (Lightroom-style paths) from every selected item
/// that carries them, for good: the next analysis does not give them again.
#[tauri::command(async)]
pub fn edit_reject_ai_tags(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    tags: Vec<String>,
) -> CmdResult<EditResult> {
    let tags: Vec<TagPath> = tags
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| TagPath::parse_lightroom(s).map_err(err))
        .collect::<CmdResult<_>>()?;
    if tags.is_empty() {
        return Err("no AI tag to remove".into());
    }
    let ids = resolve(&state, &selection)?;
    apply(&app, state.open()?, ids, Change::RejectAiTags(tags))
}

/// Every keyword in the library (for suggestions).
#[tauri::command(async)]
pub fn keywords(state: State<'_, AppState>) -> CmdResult<Vec<String>> {
    let open = state.open()?;
    let mut v: Vec<String> = open
        .cat()?
        .read(|tx| tx.tags().all_paths())
        .map_err(err)?
        .iter()
        .map(|t| t.to_lightroom())
        .collect();
    v.sort_by_key(|s| s.to_lowercase());
    Ok(v)
}

// ── Time shift ──────────────────────────────────────────────────────────────

/// How many before → after examples the dialog shows.
const SAMPLES: usize = 10;

fn parse_local(s: &str) -> CmdResult<chrono::NaiveDateTime> {
    let s = s.trim().replace(' ', "T");
    chrono::NaiveDateTime::parse_from_str(&s, "%Y-%m-%dT%H:%M:%S")
        .or_else(|_| chrono::NaiveDateTime::parse_from_str(&s, "%Y-%m-%dT%H:%M"))
        .map_err(|_| format!("not a date and time: {s} (use YYYY-MM-DD HH:MM:SS)"))
}

/// The offset that makes `reference` read `correct` (camera-local time),
/// and what it does to the selection. Writes nothing.
#[tauri::command(async)]
pub fn time_shift_preview(
    state: State<'_, AppState>,
    selection: Selection,
    reference: String,
    correct: String,
) -> CmdResult<TimeShiftPreview> {
    let open = state.open()?;
    let reference = convert::id(&reference, "asset")?;
    let correct = parse_local(&correct)?;
    let ids = resolve(&state, &selection)?;
    let cat = open.cat()?;
    let r = cat
        .read(|tx| tx.assets().require(reference))
        .map_err(err)?
        .capture
        .ok_or("the reference photo has no capture time")?;
    let offset = keepsake_core::select::shift_for(r, correct);
    let mut rows = cat.read(|tx| tx.browse().rows(&ids)).map_err(err)?;
    drop(cat);
    let undated = rows.iter().filter(|r| r.capture_ms.is_none()).count() as u64;
    rows.retain(|r| r.capture_ms.is_some());
    rows.sort_by_key(|r| r.capture_ms);
    let fmt = |ms: Option<i64>, off: Option<i16>| {
        convert::local_time(ms, off)
            .unwrap_or_default()
            .replace('T', " ")
    };
    let samples = rows
        .iter()
        .take(SAMPLES)
        .map(|r| ShiftSample {
            id: r.id.to_string(),
            name: r.name.clone(),
            before: fmt(r.capture_ms, r.utc_offset_min),
            after: fmt(r.capture_ms.map(|t| t + offset * 1000), r.utc_offset_min),
        })
        .collect();
    Ok(TimeShiftPreview {
        offset_s: offset,
        total: rows.len() as u64,
        undated,
        samples,
        reference_before: fmt(Some(r.utc_ms), r.utc_offset_min),
    })
}

/// Set the time zone of the selection (`offset_min` from UTC): the time the
/// camera's clock showed stays. Only the catalog and the XMP sidecars
/// change; originals are never written.
#[tauri::command(async)]
pub fn time_zone_apply(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    offset_min: i16,
) -> CmdResult<EditResult> {
    let open = state.open()?;
    let ids = resolve(&state, &selection)?;
    let dated: Vec<AssetId> = open
        .cat()?
        .read(|tx| tx.browse().rows(&ids))
        .map_err(err)?
        .into_iter()
        .filter(|r| r.capture_ms.is_some())
        .map(|r| r.id)
        .collect();
    apply(&app, open, dated, Change::CaptureOffset(offset_min))
}

/// Shift the capture time of the selection by `offset_s` seconds. Only the
/// catalog and the XMP sidecars change; originals are never written.
#[tauri::command(async)]
pub fn time_shift_apply(
    app: AppHandle,
    state: State<'_, AppState>,
    selection: Selection,
    offset_s: i64,
) -> CmdResult<EditResult> {
    if offset_s == 0 {
        return Ok(EditResult {
            changed: 0,
            background: false,
        });
    }
    let open = state.open()?;
    let ids = resolve(&state, &selection)?;
    let dated: Vec<AssetId> = open
        .cat()?
        .read(|tx| tx.browse().rows(&ids))
        .map_err(err)?
        .into_iter()
        .filter(|r| r.capture_ms.is_some())
        .map(|r| r.id)
        .collect();
    apply(&app, open, dated, Change::ShiftCapture(offset_s))
}
