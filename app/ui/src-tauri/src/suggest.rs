//! Edit suggestions for the UI (ADR-042): one photo's suggestions (kept,
//! or measured now from its thumbnail), asking an AI (a job on the render
//! service's cloud worker), stopping that, and Send to Camera Raw
//! (ADR-070). The work is in `keepsake_core::ai::suggest`; the original is
//! not read or changed.

use keepsake_core::ai::cloud::Provider;
use keepsake_core::ai::suggest::camera_raw;
use keepsake_core::ai::suggest::{self, Advice, AiAdvice, Asking, CameraRaw, Suggestion};
use keepsake_core::ai::AiError;
use keepsake_core::catalog::{AssetId, Priority};
use tauri::{AppHandle, State};

use std::path::PathBuf;

use crate::api::{
    AiAdviceDto, AskingDto, CameraRawDto, CameraRawPicksDto, EditAdviceDto, EditPhotoDto,
    EditSuggestionDto, MeasuredDto, Selection,
};
use crate::convert;
use crate::state::{err, AppState, CmdResult};

fn camera_raw_dto(c: CameraRaw) -> CameraRawDto {
    CameraRawDto {
        exposure: c.exposure,
        contrast: c.contrast,
        highlights: c.highlights,
        shadows: c.shadows,
        whites: c.whites,
        blacks: c.blacks,
        dehaze: c.dehaze,
        vibrance: c.vibrance,
        luminance_nr: c.luminance_nr,
        color_nr: c.color_nr,
    }
}

fn camera_raw_of(d: &CameraRawDto) -> CameraRaw {
    CameraRaw {
        exposure: d.exposure,
        contrast: d.contrast,
        highlights: d.highlights,
        shadows: d.shadows,
        whites: d.whites,
        blacks: d.blacks,
        dehaze: d.dehaze,
        vibrance: d.vibrance,
        luminance_nr: d.luminance_nr,
        color_nr: d.color_nr,
    }
}

fn suggestion(s: Suggestion) -> EditSuggestionDto {
    let c = s.camera_raw.clamped();
    EditSuggestionDto {
        title: s.title,
        why: s.why,
        photoshop: s.photoshop,
        topaz: s.topaz,
        camera_raw: (!c.is_empty()).then(|| camera_raw_dto(c)),
        camera_raw_text: c.describe(),
    }
}

fn provider_name(id: &str) -> String {
    Provider::parse(id).map_or_else(|| id.to_owned(), |p| p.name().to_owned())
}

fn ai_dto(a: AiAdvice) -> AiAdviceDto {
    AiAdviceDto {
        provider_name: provider_name(&a.provider),
        provider: a.provider,
        model: a.model,
        summary: a.summary,
        suggestions: a.suggestions.into_iter().map(suggestion).collect(),
        made_ms: a.made_ms,
    }
}

fn asking_dto(a: Asking) -> AskingDto {
    AskingDto {
        provider: a.provider.id().to_owned(),
        provider_name: a.provider.name().to_owned(),
        pending: a.pending,
        problem: a.problem,
    }
}

fn dto(id: AssetId, a: Advice, asking: Option<Asking>) -> EditAdviceDto {
    EditAdviceDto {
        id: id.to_string(),
        waiting: false,
        measured: a
            .measured()
            .into_iter()
            .map(|m| MeasuredDto {
                label: m.label.to_owned(),
                value: m.value,
            })
            .collect(),
        summary: a.summary(),
        suggestions: a.suggestions().into_iter().map(suggestion).collect(),
        made_ms: a.made_ms,
        ai: a.ai.map(ai_dto),
        asking: asking.map(asking_dto),
    }
}

fn waiting(id: AssetId) -> EditAdviceDto {
    EditAdviceDto {
        id: id.to_string(),
        waiting: true,
        measured: Vec::new(),
        summary: String::new(),
        suggestions: Vec::new(),
        made_ms: 0,
        ai: None,
        asking: None,
    }
}

fn is_photo(state: &AppState, id: AssetId) -> CmdResult<()> {
    let open = state.open()?;
    let cat = open.cat()?;
    let a = cat.read(|tx| tx.assets().require(id)).map_err(err)?;
    if a.media_kind == keepsake_core::catalog::MediaKind::Video {
        return Err("Edit suggestions are for photos.".into());
    }
    Ok(())
}

/// The photo's edit suggestions: those kept, or (with `again`, or when
/// none are kept) measured now from its thumbnail. With no thumbnail yet,
/// one is made first and `waiting` is true: ask again shortly.
#[tauri::command(async)]
pub fn edit_suggestions(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    again: Option<bool>,
) -> CmdResult<EditAdviceDto> {
    let asset: AssetId = convert::id(&id, "asset")?;
    is_photo(&state, asset)?;
    let open = state.open()?;
    let advice = {
        let mut cat = open.writer()?;
        match suggest::advice(&mut cat, &open.cache, asset, again.unwrap_or(false)) {
            Ok(a) => a,
            Err(AiError::NoThumbnail) => {
                keepsake_core::render::enqueue(&mut cat, &[asset], Priority::Recent, true)
                    .map_err(err)?;
                drop(cat);
                crate::render::start_service(&app)?;
                return Ok(waiting(asset));
            }
            Err(e) => return Err(err(e)),
        }
    };
    let cat = open.cat()?;
    let answered = advice.ai.as_ref().map(|a| a.made_ms);
    let asking = suggest::asking(&cat, asset, answered).map_err(err)?;
    Ok(dto(asset, advice, asking))
}

/// Ask `provider` for the photo's edit suggestions (in the background):
/// its thumbnail and the measurements are sent.
#[tauri::command(async)]
pub fn edit_suggestions_ask(
    app: AppHandle,
    state: State<'_, AppState>,
    id: String,
    provider_id: String,
) -> CmdResult<EditAdviceDto> {
    let asset: AssetId = convert::id(&id, "asset")?;
    let p = Provider::parse(&provider_id).ok_or_else(|| format!("unknown AI {provider_id}"))?;
    if keepsake_platform::secrets::api_key(p.id())
        .map_err(err)?
        .is_none()
    {
        return Err(format!(
            "Add your {p} API key in Settings first (Settings → Tag with AI)."
        ));
    }
    is_photo(&state, asset)?;
    {
        let open = state.open()?;
        let mut cat = open.writer()?;
        suggest::enqueue_ask(&mut cat, p, asset).map_err(err)?;
    }
    crate::render::start_service(&app)?;
    edit_suggestions(app, state, id, Some(false))
}

/// Stop: a question not sent yet is not sent. A kept answer stays.
#[tauri::command(async)]
pub fn edit_suggestions_stop(state: State<'_, AppState>, id: String) -> CmdResult<()> {
    let asset: AssetId = convert::id(&id, "asset")?;
    let open = state.open()?;
    let mut cat = open.writer()?;
    suggest::stop_asking(&mut cat, asset).map_err(err)?;
    Ok(())
}

/// The photos of `selection` for the Edit suggestions window (ADR-076),
/// in the order shown: videos are left out, and at most
/// [`camera_raw::MAX_PHOTOS`] photos are taken.
#[tauri::command(async)]
pub fn edit_suggestions_photos(
    state: State<'_, AppState>,
    selection: Selection,
) -> CmdResult<Vec<EditPhotoDto>> {
    let mut ids = convert::ids(&selection.ids)?;
    if let Some(v) = selection.view {
        state.with_view(v, |view| {
            for (from, to) in &selection.ranges {
                let a = (*from as usize).min(view.ids.len());
                let b = (*to as usize).min(view.ids.len());
                if a < b {
                    ids.extend_from_slice(&view.ids[a..b]);
                }
            }
        })?;
    }
    let mut seen = std::collections::HashSet::new();
    ids.retain(|id| seen.insert(*id));
    let open = state.open()?;
    let cat = open.cat()?;
    let photos = cat
        .read(|tx| {
            let mut out = Vec::new();
            for id in &ids {
                let a = tx.assets().require(*id)?;
                if a.media_kind == keepsake_core::catalog::MediaKind::Video {
                    continue;
                }
                let title = tx
                    .flight_match()
                    .primary_name(*id)?
                    .unwrap_or_else(|| "this photo".to_owned());
                out.push(EditPhotoDto {
                    id: id.to_string(),
                    title,
                });
            }
            Ok::<_, keepsake_core::catalog::CatalogError>(out)
        })
        .map_err(err)?;
    check_count(photos.len())?;
    Ok(photos)
}

fn check_count(n: usize) -> CmdResult<()> {
    if n == 0 {
        return Err("Edit suggestions are for photos: select a photo first.".into());
    }
    if n > camera_raw::MAX_PHOTOS {
        return Err(format!(
            "Edit suggestions take up to {} photos at a time: {n} are selected.",
            camera_raw::MAX_PHOTOS
        ));
    }
    Ok(())
}

/// The file Photoshop is to open for a photo (its RAW, if it has one) and
/// whether it is a RAW.
fn file_for(open: &crate::state::Open, asset: AssetId) -> CmdResult<(PathBuf, bool)> {
    let src = keepsake_core::render::source::locate(&*open.cat()?, &open.lib, asset).map_err(
        |e| match e {
            keepsake_core::render::RenderError::Offline => {
                "the drive with this photo is not connected".to_owned()
            }
            other => other.to_string(),
        },
    )?;
    Ok(match src.raw {
        Some(r) => (r, true),
        None => (src.still, false),
    })
}

/// Photoshop, when it is set up in Settings → Open in for this file's type.
fn photoshop_for(
    prefs: &keepsake_core::settings::Settings,
    file: &std::path::Path,
) -> Option<String> {
    prefs
        .open
        .apps_for(file)
        .into_iter()
        .find(|a| {
            crate::viewer::app_name(a)
                .to_lowercase()
                .contains("photoshop")
        })
        .map(str::to_owned)
}

/// Send to Camera Raw (ADR-070): the sliders of the suggestions ticked
/// (`picks`), together, written where Camera Raw reads them for this photo
/// (its RAW, if it has one), then the photo opened in Photoshop when
/// Photoshop is set up for its type. Returns what was done, for the window.
#[tauri::command(async)]
pub fn edit_suggestions_camera_raw(
    state: State<'_, AppState>,
    id: String,
    picks: Vec<CameraRawDto>,
) -> CmdResult<String> {
    edit_suggestions_camera_raw_many(state, vec![CameraRawPicksDto { id, picks }])
}

/// Send to Camera Raw for several photos at once (ADR-076): each photo's
/// ticked sliders written for it (`camera_raw::send_many`: each RAW its
/// `<stem>.xmp`, each other photo its own preset), then every photo opened
/// in Photoshop where it is set up. A photo with nothing ticked is left
/// out. Returns what was done, for the window.
#[tauri::command(async)]
pub fn edit_suggestions_camera_raw_many(
    state: State<'_, AppState>,
    items: Vec<CameraRawPicksDto>,
) -> CmdResult<String> {
    let mut wanted = Vec::new();
    for it in &items {
        let asset: AssetId = convert::id(&it.id, "asset")?;
        let picked: Vec<CameraRaw> = it.picks.iter().map(camera_raw_of).collect();
        let settings = CameraRaw::merge(&picked);
        if !settings.is_empty() {
            wanted.push((asset, settings));
        }
    }
    if wanted.is_empty() {
        return Err("Tick a suggestion with Camera Raw values first.".into());
    }
    check_count(wanted.len())?;
    let open = state.open()?;
    let mut batch = Vec::with_capacity(wanted.len());
    let mut problems = Vec::new();
    for (asset, settings) in &wanted {
        is_photo(&state, *asset)?;
        match file_for(&open, *asset) {
            Ok((file, is_raw)) => batch.push(camera_raw::BatchItem {
                settings: *settings,
                file,
                is_raw,
            }),
            // One photo of several offline: send the others.
            Err(e) if wanted.len() > 1 => problems.push(e),
            Err(e) => return Err(e),
        }
    }
    if batch.is_empty() {
        return Err(format!(
            "Nothing was sent: {}.",
            problems
                .first()
                .map_or("the photos could not be found", |p| p)
        ));
    }
    let presets = keepsake_core::paths::camera_raw_presets_dir()
        .ok_or("Camera Raw's presets folder could not be found")?;
    let sent = camera_raw::send_many(&batch, &presets).map_err(err)?;
    for (it, s) in batch.iter().zip(&sent) {
        tracing::info!(file = %it.file.display(), sent = ?s, "send to camera raw: {}", it.settings.describe());
    }
    let mut line = camera_raw::batch_line(&sent);
    if !problems.is_empty() {
        line.push_str(&format!(
            " {} not sent: {}.",
            if problems.len() == 1 {
                "1 photo was"
            } else {
                "Some photos were"
            },
            problems.join("; ")
        ));
    }
    let prefs = keepsake_core::settings::Settings::load().map_err(err)?;
    // Every file for the same Photoshop in one launch, so its RAWs open
    // together in one Camera Raw window (ADR-076), not one at a time.
    let mut by_app: Vec<(String, Vec<&std::path::Path>)> = Vec::new();
    let mut missing = 0;
    for it in &batch {
        match photoshop_for(&prefs, &it.file) {
            Some(app) => match by_app.iter_mut().find(|(a, _)| *a == app) {
                Some((_, files)) => files.push(&it.file),
                None => by_app.push((app, vec![&it.file])),
            },
            None => missing += 1,
        }
    }
    let opened: usize = by_app.iter().map(|(_, f)| f.len()).sum();
    for (app, files) in &by_app {
        keepsake_core::external::open_many(files, app).map_err(err)?;
    }
    if opened > 0 {
        line.push_str(if opened == 1 {
            " Opening it in Photoshop."
        } else {
            " Opening them in Photoshop together."
        });
    }
    if missing > 0 {
        line.push_str(
            " Add Photoshop for this file type in Settings → Open in to open it from here.",
        );
    }
    Ok(line)
}
