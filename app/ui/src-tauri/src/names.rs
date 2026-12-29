//! Tools → Names (ADR-097): everyone's name, and correcting them in every
//! photo. The work is in `keepsake_core::ai::faces::names`, on its own
//! thread, one set of changes at a time; the screen asks how it stands.
//! Changes cut short last time are finished once the library is open.

use std::sync::Mutex;
use std::time::Duration;

use keepsake_core::ai::faces::names;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::api::{EditProgress, NameChangeDto, NameDto, NamesStatusDto};
use crate::state::{err, AppState, CmdResult, Open};

/// Takes nothing from start-up.
const FINISH_AFTER: Duration = Duration::from_secs(30);

static NOW: Mutex<Option<NamesStatusDto>> = Mutex::new(None);

fn idle() -> NamesStatusDto {
    NamesStatusDto {
        running: false,
        done: 0,
        total: 0,
        names: 0,
        photos: 0,
        problem: None,
        unfinished: 0,
    }
}

fn change(f: impl FnOnce(&mut NamesStatusDto)) {
    let mut n = NOW.lock().unwrap_or_else(|p| p.into_inner());
    f(n.get_or_insert_with(idle));
}

/// Everyone named, A to Z.
#[tauri::command(async)]
pub fn names_list(state: State<'_, AppState>) -> CmdResult<Vec<NameDto>> {
    let open = state.open()?;
    let cat = open.cat()?;
    Ok(names::names(&cat)
        .map_err(err)?
        .into_iter()
        .map(|n| NameDto {
            name: n.name,
            photos: n.photos,
            faces: n.faces,
        })
        .collect())
}

/// How many photos both people are in.
#[tauri::command(async)]
pub fn names_together(state: State<'_, AppState>, a: String, b: String) -> CmdResult<u64> {
    let open = state.open()?;
    let cat = open.cat()?;
    names::together(&cat, &a, &b).map_err(err)
}

#[tauri::command(async)]
pub fn names_status(state: State<'_, AppState>) -> CmdResult<NamesStatusDto> {
    let mut s = {
        let n = NOW.lock().unwrap_or_else(|p| p.into_inner());
        n.clone().unwrap_or_else(idle)
    };
    if !s.running {
        s.unfinished = names::unfinished(&state.open()?.lib).map_err(err)?.len() as u32;
    }
    Ok(s)
}

/// Make these changes, in the background: follow with `names_status`.
#[tauri::command(async)]
pub fn names_rename(
    app: AppHandle,
    state: State<'_, AppState>,
    changes: Vec<NameChangeDto>,
) -> CmdResult<()> {
    let open = state.open()?;
    start(&app, &open, changes)
}

/// Finish the changes that were cut short, in the background.
#[tauri::command(async)]
pub fn names_finish(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    let open = state.open()?;
    start(&app, &open, Vec::new())
}

/// The library is open: finish what was cut short, a little later.
pub fn finish_later(app: &AppHandle) {
    let app = app.clone();
    let _ = std::thread::Builder::new()
        .name("names-later".into())
        .spawn(move || {
            std::thread::sleep(FINISH_AFTER);
            let state = app.state::<AppState>();
            let Some(open) = state.try_open() else { return };
            if names::unfinished(&open.lib).is_ok_and(|v| !v.is_empty()) {
                if let Err(e) = start(&app, &open, Vec::new()) {
                    tracing::warn!("names not finished: {e}");
                }
            }
        });
}

/// `changes`, or with none the unfinished ones.
fn start(app: &AppHandle, open: &Open, changes: Vec<NameChangeDto>) -> CmdResult<()> {
    {
        let mut n = NOW.lock().unwrap_or_else(|p| p.into_inner());
        if n.as_ref().is_some_and(|s| s.running) {
            return Err("names are being changed already: wait until that is done".into());
        }
        *n = Some(NamesStatusDto {
            running: true,
            ..idle()
        });
    }
    let app = app.clone();
    let lib = open.lib.clone();
    let spawned = std::thread::Builder::new()
        .name("names".into())
        .spawn(move || {
            let mut failed: Vec<String> = Vec::new();
            let r = lib.open_catalog().map_err(err).and_then(|mut cat| {
                let mut progress = |done, total| change(|s| (s.done, s.total) = (done, total));
                if changes.is_empty() {
                    let out = names::finish(&lib, &mut cat, &mut progress).map_err(err)?;
                    failed.extend(out.failed.into_iter().map(|(_, e)| e));
                    change(|s| s.photos += out.photos);
                }
                for c in &changes {
                    let out = names::rename(&lib, &mut cat, &c.from, &c.to, c.join, &mut progress)
                        .map_err(|e| format!("{}: {e}", c.from))?;
                    failed.extend(out.failed.into_iter().map(|(_, e)| e));
                    change(|s| {
                        s.names += 1;
                        s.photos += out.photos;
                    });
                }
                Ok(())
            });
            let problem = match (r, failed.first()) {
                (Err(e), _) => Some(e),
                (Ok(()), Some(first)) => Some(format!(
                    "{} photos could not be changed: {first}",
                    failed.len()
                )),
                _ => None,
            };
            if let Some(p) = &problem {
                tracing::warn!("changing names: {p}");
            }
            change(|s| {
                s.running = false;
                s.problem = problem;
            });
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
        change(|s| s.running = false);
        return Err(err(e));
    }
    Ok(())
}
