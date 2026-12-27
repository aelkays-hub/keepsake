//! App state shared by commands: the open library, a read connection, the
//! open view snapshots, and handles to background work.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};

use keepsake_core::catalog::{AssetId, Catalog, VolumeId};
use keepsake_core::library::Library;
use keepsake_core::render::Cache;
use keepsake_core::settings::Settings;

pub type CmdResult<T> = Result<T, String>;

pub fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// A filtered, sorted snapshot of asset ids.
pub struct View {
    pub ids: Vec<AssetId>,
}

/// The places in `view` of the items not in `now` (ADR-065).
pub fn gone(view: &[AssetId], now: &[AssetId]) -> Vec<u64> {
    let now: std::collections::HashSet<&AssetId> = now.iter().collect();
    view.iter()
        .enumerate()
        .filter(|(_, id)| !now.contains(id))
        .map(|(i, _)| i as u64)
        .collect()
}

/// The open library and what goes with it.
pub struct Open {
    pub lib: Library,
    pub cache: Cache,
    pub settings: Settings,
    /// Idle read connections (see [`Open::cat`]).
    pub readers: Mutex<Vec<Catalog>>,
}

/// Read connections kept for reuse. SQLite in WAL mode runs readers side
/// by side, so a long read (opening a 300,000-item view) never holds up a
/// short one (a calendar level, a page of the grid).
const IDLE_READERS: usize = 6;

/// A read connection lent from the pool; it goes back when dropped.
pub struct Reader<'a> {
    cat: Option<Catalog>,
    pool: &'a Mutex<Vec<Catalog>>,
}

impl std::ops::Deref for Reader<'_> {
    type Target = Catalog;
    fn deref(&self) -> &Catalog {
        self.cat.as_ref().expect("present until dropped")
    }
}

impl std::ops::DerefMut for Reader<'_> {
    fn deref_mut(&mut self) -> &mut Catalog {
        self.cat.as_mut().expect("present until dropped")
    }
}

impl Drop for Reader<'_> {
    fn drop(&mut self) {
        if let Some(c) = self.cat.take() {
            let mut idle = lock(self.pool);
            if idle.len() < IDLE_READERS {
                idle.push(c);
            }
        }
    }
}

/// Whether the default library is still being opened at start-up. Opening
/// can take a while (a catalog upgrade on a slow drive), so it runs off the
/// main thread and `app_info` waits here instead of the window freezing.
#[derive(Default)]
pub struct StartGate {
    opening: Mutex<bool>,
    done: Condvar,
}

impl StartGate {
    pub fn begin(&self) {
        *lock(&self.opening) = true;
    }

    pub fn finish(&self) {
        *lock(&self.opening) = false;
        self.done.notify_all();
    }

    /// Return once the start-up opening, if any, has finished.
    pub fn wait(&self) {
        let mut opening = lock(&self.opening);
        while *opening {
            opening = self.done.wait(opening).unwrap_or_else(|p| p.into_inner());
        }
    }
}

#[derive(Default)]
pub struct AppState {
    open: Mutex<Option<Arc<Open>>>,
    /// The default library is being opened at start-up.
    pub start: StartGate,
    views: Mutex<HashMap<u32, View>>,
    next_view: Mutex<u32>,
    /// Stop flag of the running import, if any.
    pub import_cancel: Mutex<Option<Arc<AtomicBool>>>,
    /// An import is running.
    pub import_running: AtomicBool,
    /// The device watcher has been started for this process.
    pub watcher_started: AtomicBool,
    /// The folder watcher (ADR-069) has been started for this process.
    pub folder_watch_started: AtomicBool,
    pub render: crate::render::RenderState,
    /// The running backup or verify.
    pub maint: crate::maintenance::MaintState,
    /// Backups of the library alone (ADR-088).
    pub library_backup: crate::library_backup::LibraryBackupState,
    /// On-device AI status and the model download.
    pub ai: crate::ai::AiState,
    pub faces: crate::faces::FacesState,
    /// Read aircraft's status and the text models' download.
    pub aircraft: crate::aircraft::AircraftState,
    /// National aircraft registers being updated (ADR-045).
    pub registers: crate::registers::RegistersState,
}

/// WebView2 arguments for the UI tests: `KEEPSAKE_UI_DEBUG_PORT=<port>`
/// opens Chromium's debugging port so Playwright can attach. Passed to
/// WebView2 directly rather than through `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS`,
/// which some machines ignore. Keeps wry's default `--disable-features`.
pub fn browser_args() -> Option<String> {
    let port: u16 = std::env::var("KEEPSAKE_UI_DEBUG_PORT").ok()?.parse().ok()?;
    Some(format!(
        "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --remote-debugging-port={port}"
    ))
}

/// Running under the UI tests: allows destinations on one disk.
pub fn ui_test() -> bool {
    std::env::var_os("KEEPSAKE_UI_TEST").is_some_and(|v| v == "1")
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

impl AppState {
    /// Open `lib` as the current library (closing views of the previous one).
    pub fn set_library(&self, lib: Library) -> CmdResult<Arc<Open>> {
        let settings = Settings::load().map_err(err)?;
        let cache = Cache::new(settings.render.cache_root().map_err(err)?);
        std::fs::create_dir_all(cache.root()).map_err(err)?;
        let cat = lib.open_catalog().map_err(err)?;
        let open = Arc::new(Open {
            lib,
            cache,
            settings,
            readers: Mutex::new(vec![cat]),
        });
        *lock(&self.open) = Some(Arc::clone(&open));
        lock(&self.views).clear();
        Ok(open)
    }

    /// Reload settings for the open library (new cache folder or limits),
    /// keeping its views.
    pub fn reload_settings(&self) -> CmdResult<Arc<Open>> {
        let lib = self.open()?.lib.clone();
        let settings = Settings::load().map_err(err)?;
        let cache = Cache::new(settings.render.cache_root().map_err(err)?);
        std::fs::create_dir_all(cache.root()).map_err(err)?;
        let cat = lib.open_catalog().map_err(err)?;
        let open = Arc::new(Open {
            lib,
            cache,
            settings,
            readers: Mutex::new(vec![cat]),
        });
        *lock(&self.open) = Some(Arc::clone(&open));
        Ok(open)
    }

    /// Open `lib` with its cache under `dir`, without the settings.
    #[cfg(test)]
    pub(crate) fn adopt_for_test(&self, lib: Library, dir: &Path) {
        *lock(&self.open) = Some(Arc::new(Open {
            lib,
            cache: Cache::new(dir.join("cache")),
            settings: Settings::default(),
            readers: Mutex::default(),
        }));
    }

    pub fn open(&self) -> CmdResult<Arc<Open>> {
        lock(&self.open)
            .clone()
            .ok_or_else(|| "no library is open".to_owned())
    }

    pub fn try_open(&self) -> Option<Arc<Open>> {
        lock(&self.open).clone()
    }

    pub fn add_view(&self, v: View) -> u32 {
        let mut n = lock(&self.next_view);
        *n += 1;
        let id = *n;
        let mut views = lock(&self.views);
        // Keep a few views: the grid, the details table, the calendar.
        if views.len() >= 8 {
            if let Some(oldest) = views.keys().min().copied() {
                views.remove(&oldest);
            }
        }
        views.insert(id, v);
        id
    }

    pub fn with_view<T>(&self, id: u32, f: impl FnOnce(&View) -> T) -> CmdResult<T> {
        let views = lock(&self.views);
        let v = views
            .get(&id)
            .ok_or_else(|| format!("view {id} is closed"))?;
        Ok(f(v))
    }
}

impl Open {
    /// A connection for reads, from the pool (a new one if all are busy).
    /// Commands that write use [`Self::writer`] instead, so a slow write
    /// (waiting on the render service, say) never holds up reads.
    pub fn cat(&self) -> CmdResult<Reader<'_>> {
        let idle = lock(&self.readers).pop();
        let cat = match idle {
            Some(c) => c,
            None => self.lib.open_catalog().map_err(err)?,
        };
        Ok(Reader {
            cat: Some(cat),
            pool: &self.readers,
        })
    }

    /// A fresh connection for a command that writes.
    pub fn writer(&self) -> CmdResult<Catalog> {
        self.lib.open_catalog().map_err(err)
    }

    /// Volumes mounted right now.
    pub fn online_volumes(&self, cat: &Catalog) -> HashSet<VolumeId> {
        cat.read(|tx| tx.volumes().list())
            .unwrap_or_default()
            .into_iter()
            .filter(|v| keepsake_core::verify::mount_of(cat, &self.lib, v.id).is_some())
            .map(|v| v.id)
            .collect()
    }

    pub fn root(&self) -> &Path {
        self.lib.root()
    }

    pub fn cache_root(&self) -> PathBuf {
        self.cache.root().to_path_buf()
    }
}

#[cfg(test)]
mod tests {
    use super::{gone, AssetId, StartGate};

    #[test]
    fn gone_lists_the_places_of_items_no_longer_matched() {
        let ids: Vec<AssetId> = (0..5).map(|_| AssetId::new_random()).collect();
        let now = vec![ids[4], ids[0], ids[2], AssetId::new_random()];
        assert_eq!(gone(&ids, &now), vec![1, 3]);
        assert_eq!(gone(&ids, &ids), Vec::<u64>::new());
        assert_eq!(gone(&ids, &[]), vec![0, 1, 2, 3, 4]);
    }
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    #[test]
    fn wait_returns_at_once_when_nothing_is_opening() {
        let gate = StartGate::default();
        let t = Instant::now();
        gate.wait();
        assert!(t.elapsed() < Duration::from_millis(100));
    }

    #[test]
    fn wait_holds_until_the_opening_finishes() {
        let gate = Arc::new(StartGate::default());
        gate.begin();
        let g = Arc::clone(&gate);
        let opener = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            g.finish();
        });
        let t = Instant::now();
        gate.wait();
        assert!(t.elapsed() >= Duration::from_millis(150));
        opener.join().unwrap();
    }
}
