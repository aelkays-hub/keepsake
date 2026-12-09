//! New photos in catalogued folders show up by themselves (ADR-069): an
//! editor saves `A7405195.jpg` beside `A7405195.ARW` and the folder is
//! scanned again, as **Scan again** does, without the user asking.
//!
//! One thread watches the folders of the library's volumes (folders added
//! in place and import destinations) with the OS's notifications
//! (`keepsake_platform::folder_watch`). A new file waits until its size has
//! stopped changing (`keepsake_core::folder_watch::Debouncer`); then its
//! folder is scanned as the maintenance job, never on this thread or a
//! command thread, and reports `folder://saved` and `folder://done` (with
//! `auto`) as any scan does. While an import, a backup, a verification or
//! another scan runs, the folder waits and is tried again.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

use keepsake_core::catalog::{VolumeId, VolumeKind};
use keepsake_core::folder_watch::{locate, size_on_disk, Debouncer};
use keepsake_platform::folder_watch::pump;
use keepsake_platform::{system_folder_watcher, FolderWatcher};
use tauri::{AppHandle, Manager};

use crate::state::AppState;

/// How often the list of folders to watch is read again (volumes added,
/// connected or removed).
const ROOTS_EVERY: Duration = Duration::from_secs(30);
/// How long the loop waits for an event before it looks at sizes again.
const TICK: Duration = Duration::from_millis(500);
/// Watching starts this long after the library opens, so it takes nothing
/// from start-up (the 300,000-item first launch was slower with it).
const START_AFTER: Duration = Duration::from_secs(15);

/// Start the watcher thread, once per process.
pub fn start(app: &AppHandle, state: &AppState) {
    if state.folder_watch_started.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("folder-watcher".into())
        .spawn(move || run(app));
    if let Err(e) = spawned {
        tracing::warn!("folder watcher: {e}");
    }
}

/// The volumes to watch: online, not camera cards (an import source), and
/// not inside the library's own folder (Keepsake's storage, not where an
/// editor saves).
fn mounts(state: &AppState) -> Vec<(VolumeId, PathBuf)> {
    let Some(open) = state.try_open() else {
        return Vec::new();
    };
    let root = open.lib.root().to_path_buf();
    match open.lib.volumes() {
        Ok(v) => v
            .into_iter()
            .filter(|v| v.kind != VolumeKind::Card)
            .filter_map(|v| Some((v.id, v.last_mount.filter(|m| m.is_dir())?)))
            .filter(|(_, m)| !m.starts_with(&root))
            .collect(),
        Err(e) => {
            tracing::warn!("folder watcher: {e}");
            Vec::new()
        }
    }
}

fn run(app: AppHandle) {
    std::thread::sleep(START_AFTER);
    let (tx, rx) = channel();
    let mut watcher = match system_folder_watcher(tx) {
        Ok(w) => w,
        Err(e) => {
            tracing::warn!("folder watcher unavailable: {e}");
            return;
        }
    };
    let started = Instant::now();
    let now_ms = || started.elapsed().as_millis() as i64;
    let mut deb = Debouncer::default();
    let mut known: Vec<(VolumeId, PathBuf)> = Vec::new();
    let mut roots_at: Option<Instant> = None;
    loop {
        let state = app.state::<AppState>();
        if roots_at.is_none_or(|t| t.elapsed() >= ROOTS_EVERY) {
            let now = mounts(&state);
            if now != known {
                let roots: Vec<PathBuf> = now.iter().map(|(_, m)| m.clone()).collect();
                if let Err(e) = watcher.watch(&roots) {
                    tracing::warn!("folder watcher: {e}");
                }
                tracing::debug!(folders = roots.len(), "watching folders");
                known = now;
            }
            roots_at = Some(Instant::now());
        }
        match rx.recv_timeout(TICK) {
            Ok(p) => deb.saw(p, now_ms()),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        if deb.waiting() == 0 {
            continue;
        }
        pump(&rx, &mut deb, now_ms(), size_on_disk, |folder| {
            scan_folder(&app, &state, &known, folder)
        });
    }
}

/// Start the scan of `folder` as the maintenance job. `false`: not now
/// (an import or another job is running); `true`: started, or nothing to
/// do (not in the library, Keepsake's own cache).
fn scan_folder(
    app: &AppHandle,
    state: &AppState,
    mounts: &[(VolumeId, PathBuf)],
    folder: &Path,
) -> bool {
    let Some(open) = state.try_open() else {
        return true;
    };
    if folder.starts_with(open.cache_root()) || folder.starts_with(open.lib.root()) {
        return true;
    }
    let Some((volume, rel)) = locate(mounts, folder) else {
        return true;
    };
    if state.import_running.load(Ordering::SeqCst) || state.maint.busy() {
        return false;
    }
    tracing::info!(folder = %folder.display(), "new files: scanning the folder again");
    match crate::folders::rescan_auto(app.clone(), state, volume, rel) {
        Ok(()) => true,
        // Started by someone else between the check and now.
        Err(e) if e.contains("already running") => false,
        Err(e) => {
            tracing::warn!(folder = %folder.display(), "scan: {e}");
            true
        }
    }
}
