//! Watching catalogued folders for new files (ADR-069).
//!
//! A [`FolderWatcher`] sends the path of every file created or written
//! under the folders it watches. [`SystemFolderWatcher`] asks the OS
//! through the `notify` crate: `ReadDirectoryChangesW` on Windows, FSEvents
//! on macOS. [`FakeFolderWatcher`] is told what happened, for tests.
//!
//! [`pump`] is one turn of the app's watch loop: what the watcher sent goes
//! into the core's [`Debouncer`], and each folder whose new files have
//! stopped changing gets one catalogue job.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use keepsake_core::folder_watch::Debouncer;
use notify::{EventKind, RecursiveMode, Watcher};

use crate::devices::PlatformError;

/// Reports files created or written under the folders it watches.
pub trait FolderWatcher: Send {
    /// Watch `roots` and everything below them, instead of what was
    /// watched before. A root that cannot be watched (gone, offline) is
    /// left out and logged.
    fn watch(&mut self, roots: &[PathBuf]) -> Result<(), PlatformError>;
}

/// The OS's file notifications.
pub struct SystemFolderWatcher {
    inner: notify::RecommendedWatcher,
    watched: Vec<PathBuf>,
}

/// Start watching nothing yet; paths go to `tx` once [`FolderWatcher::watch`]
/// is given folders.
pub fn system_folder_watcher(tx: Sender<PathBuf>) -> Result<SystemFolderWatcher, PlatformError> {
    let inner = notify::recommended_watcher(move |res: notify::Result<notify::Event>| {
        let ev = match res {
            Ok(ev) => ev,
            Err(e) => {
                tracing::debug!("folder watcher: {e}");
                return;
            }
        };
        // Created, written, or renamed into place (editors often write a
        // temporary file and rename it).
        if matches!(
            ev.kind,
            EventKind::Create(_) | EventKind::Modify(_) | EventKind::Any
        ) {
            for p in ev.paths {
                let _ = tx.send(p);
            }
        }
    })
    .map_err(|e| PlatformError::Os(e.to_string()))?;
    Ok(SystemFolderWatcher {
        inner,
        watched: Vec::new(),
    })
}

impl FolderWatcher for SystemFolderWatcher {
    fn watch(&mut self, roots: &[PathBuf]) -> Result<(), PlatformError> {
        for old in std::mem::take(&mut self.watched) {
            if !roots.contains(&old) {
                let _ = self.inner.unwatch(&old);
            } else {
                self.watched.push(old);
            }
        }
        for r in roots {
            if self.watched.contains(r) {
                continue;
            }
            match self.inner.watch(r, RecursiveMode::Recursive) {
                Ok(()) => self.watched.push(r.clone()),
                Err(e) => tracing::warn!(folder = %r.display(), "cannot watch: {e}"),
            }
        }
        Ok(())
    }
}

/// A watcher told what happened ([`FakeFolderWatcher::created`]), for
/// tests. Clones share their state.
#[derive(Clone)]
pub struct FakeFolderWatcher {
    tx: Sender<PathBuf>,
    roots: Arc<Mutex<Vec<PathBuf>>>,
}

impl FakeFolderWatcher {
    pub fn new(tx: Sender<PathBuf>) -> Self {
        Self {
            tx,
            roots: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// A file was created (or written) at `path`: sent if it is under a
    /// watched folder. Returns whether it was.
    pub fn created(&self, path: &Path) -> bool {
        let watched = self
            .roots
            .lock()
            .map(|r| r.iter().any(|root| path.starts_with(root)))
            .unwrap_or(false);
        watched && self.tx.send(path.to_path_buf()).is_ok()
    }

    /// The folders being watched.
    pub fn roots(&self) -> Vec<PathBuf> {
        self.roots.lock().map(|r| r.clone()).unwrap_or_default()
    }
}

impl FolderWatcher for FakeFolderWatcher {
    fn watch(&mut self, roots: &[PathBuf]) -> Result<(), PlatformError> {
        if let Ok(mut r) = self.roots.lock() {
            *r = roots.to_vec();
        }
        Ok(())
    }
}

/// One turn of the watch loop at `now_ms`: take what the watcher sent into
/// `deb`, then call `start_job` for each folder due (see
/// [`Debouncer::due`], sizes read with `size_of`). A job that cannot start
/// now (`start_job` returns `false`: a scan or an import is running) is
/// tried again on a later turn. Returns the jobs started.
pub fn pump(
    rx: &Receiver<PathBuf>,
    deb: &mut Debouncer,
    now_ms: i64,
    size_of: impl Fn(&Path) -> Option<u64>,
    mut start_job: impl FnMut(&Path) -> bool,
) -> usize {
    while let Ok(p) = rx.try_recv() {
        deb.saw(p, now_ms);
    }
    let mut started = 0;
    for folder in deb.due(now_ms, size_of) {
        if start_job(&folder) {
            started += 1;
        } else {
            deb.retry(&folder);
        }
    }
    started
}
