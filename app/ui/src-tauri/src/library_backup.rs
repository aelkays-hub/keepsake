//! Backups of the library alone (ADR-088): made by themselves once a day or
//! a week, or when asked, and put back from Settings.
//!
//! One thread looks every minute whether a backup is due. The backup runs on
//! its own thread, never while photos are imported, another backup or scan
//! runs, or (when Settings say so) on battery. A folder that is not there
//! means its drive is not connected: the user is told once, and it is tried
//! again until it is there.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use keepsake_core::library::Library;
use keepsake_core::library_backup::{self as core, Step};
use keepsake_core::settings::{LibraryBackupSettings, Settings};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::api::{LibraryBackupInfo, LibraryBackupItem, LibraryBackupPrefs};
use crate::convert;
use crate::state::{err, AppState, CmdResult};

/// The first look, after the library opens: takes nothing from start-up.
const START_AFTER: Duration = Duration::from_secs(120);
const EVERY: Duration = Duration::from_secs(60);
/// After a backup that failed with its folder there.
const RETRY_AFTER_MS: i64 = 60 * 60 * 1000;

#[derive(Default)]
pub struct LibraryBackupState {
    started: AtomicBool,
    now: Mutex<Now>,
}

#[derive(Default)]
struct Now {
    /// `backup` or `restore` while one runs, and what it is doing; then
    /// `restart` when a restore is ready.
    running: Option<(&'static str, Option<Step>)>,
    cancel: Option<Arc<AtomicBool>>,
    problem: Option<String>,
    failed_ms: Option<i64>,
    /// The problem the user was last told about.
    told: Option<String>,
}

impl LibraryBackupState {
    fn lock(&self) -> std::sync::MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(|p| p.into_inner())
    }

    pub(crate) fn is_running(&self) -> bool {
        // Waiting for the restart is not work the exit should wait for.
        self.lock().running.is_some_and(|(w, _)| w != "restart")
    }

    pub(crate) fn request_stop(&self) {
        if let Some(c) = &self.lock().cancel {
            c.store(true, Ordering::SeqCst);
        }
    }

    fn begin(&self, what: &'static str) -> CmdResult<Arc<AtomicBool>> {
        let mut n = self.lock();
        if n.running.is_some() {
            return Err("a database backup or restore is already running".into());
        }
        let cancel = Arc::new(AtomicBool::new(false));
        n.running = Some((what, None));
        n.cancel = Some(Arc::clone(&cancel));
        n.problem = None;
        Ok(cancel)
    }

    fn step(&self, s: Step) {
        if let Some(r) = &mut self.lock().running {
            r.1 = Some(s);
        }
    }

    fn end(&self, problem: Option<String>) {
        let mut n = self.lock();
        n.running = None;
        n.cancel = None;
        n.failed_ms = problem.as_ref().map(|_| keepsake_core::jobs::now_ms());
        if problem.is_none() {
            n.told = None;
        }
        n.problem = problem;
    }

    /// Record a problem; true when the user has not been told of it yet.
    fn tell(&self, problem: &str) -> bool {
        let mut n = self.lock();
        n.problem = Some(problem.to_owned());
        if n.told.as_deref() == Some(problem) {
            return false;
        }
        n.told = Some(problem.to_owned());
        true
    }
}

pub fn start(app: &AppHandle, state: &AppState) {
    if state.library_backup.started.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("library-backup-clock".into())
        .spawn(move || {
            std::thread::sleep(START_AFTER);
            loop {
                look(&app);
                std::thread::sleep(EVERY);
            }
        });
    if let Err(e) = spawned {
        tracing::warn!("automatic database backups: {e}");
    }
}

/// What to do now.
#[derive(Debug, PartialEq, Eq)]
enum Next {
    Nothing,
    Missing(PathBuf),
    BackUp,
}

fn next(s: &LibraryBackupSettings, lib: &Library, today: chrono::NaiveDate) -> CmdResult<Next> {
    let Some(folder) = s.folder.as_ref().filter(|_| s.auto) else {
        return Ok(Next::Nothing);
    };
    if !folder.is_dir() {
        return Ok(Next::Missing(folder.clone()));
    }
    let last = core::list(folder, lib.id())
        .map_err(err)?
        .first()
        .map(|f| f.when.date());
    Ok(if core::due(s.weekly, last, today) {
        Next::BackUp
    } else {
        Next::Nothing
    })
}

fn look(app: &AppHandle) {
    let state = app.state::<AppState>();
    let busy = state.import_running.load(Ordering::SeqCst)
        || state.maint.is_running()
        || state.library_backup.is_running();
    let (Some(open), Ok(settings), false) = (state.try_open(), Settings::load(), busy) else {
        return;
    };
    if settings.render.pause_on_battery && keepsake_platform::on_battery() {
        return;
    }
    let failed = state.library_backup.lock().failed_ms;
    if failed.is_some_and(|t| keepsake_core::jobs::now_ms() - t < RETRY_AFTER_MS) {
        return;
    }
    let today = chrono::Local::now().date_naive();
    match next(&settings.library_backup, &open.lib, today) {
        Ok(Next::Nothing) => {}
        Ok(Next::Missing(f)) => problem(
            app,
            &format!(
                "{} is not connected. Keepsake will try again when it is.",
                convert::path_text(&f)
            ),
        ),
        Ok(Next::BackUp) => {
            if let Err(e) = back_up(app, &state) {
                problem(app, &e);
            }
        }
        Err(e) => problem(app, &e),
    }
}

/// Tell the user, once for each problem.
fn problem(app: &AppHandle, text: &str) {
    if app.state::<AppState>().library_backup.tell(text) {
        tracing::warn!("database backup: {text}");
        let _ = app.emit("library-backup://problem", text);
    }
}

/// Start a backup now, on its own thread.
fn back_up(app: &AppHandle, state: &AppState) -> CmdResult<()> {
    let open = state.open()?;
    let s = Settings::load().map_err(err)?.library_backup;
    let folder = s
        .folder
        .clone()
        .ok_or("choose a folder for the backups first")?;
    let cancel = state.library_backup.begin("backup")?;
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("library-backup".into())
        .spawn(move || {
            let state = app.state::<AppState>();
            let started = std::time::Instant::now();
            let made = (|| {
                let cat = open.writer()?;
                let made = core::make(
                    &cat,
                    &open.lib,
                    &folder,
                    chrono::Local::now(),
                    &cancel,
                    &mut |s| state.library_backup.step(s),
                )
                .map_err(err)?;
                tracing::info!(
                    name = made.name,
                    bytes = made.manifest.bytes,
                    secs = started.elapsed().as_secs(),
                    "database backed up"
                );
                let (recent, older) = (s.keep_recent as usize, s.keep_older as usize);
                core::clean(&folder, open.lib.id(), s.weekly, recent, older)
                    .map_err(|e| format!("backed up, but an old backup could not go: {e}"))
            })();
            let failed = made.err().filter(|_| !cancel.load(Ordering::SeqCst));
            state.library_backup.end(failed.clone());
            if let Some(e) = failed {
                problem(&app, &e);
            }
        });
    if let Err(e) = spawned {
        state.library_backup.end(None);
        return Err(err(e));
    }
    Ok(())
}

fn prefs(s: &LibraryBackupSettings) -> LibraryBackupPrefs {
    LibraryBackupPrefs {
        auto: s.auto,
        folder: s.folder.as_deref().map(convert::path_text),
        weekly: s.weekly,
        keep_recent: s.keep_recent,
        keep_older: s.keep_older,
    }
}

#[tauri::command(async)]
pub fn library_backup_info(state: State<'_, AppState>) -> CmdResult<LibraryBackupInfo> {
    let open = state.open()?;
    let s = Settings::load().map_err(err)?.library_backup;
    let folder = s.folder.as_deref().filter(|f| f.is_dir());
    let backups = match folder {
        Some(f) => core::list(f, open.lib.id()).map_err(err)?,
        None => Vec::new(),
    };
    let n = state.library_backup.lock();
    Ok(LibraryBackupInfo {
        prefs: prefs(&s),
        connected: folder.is_some(),
        backups: backups
            .into_iter()
            .map(|b| LibraryBackupItem {
                name: b.name,
                made_ms: b.manifest.made_ms,
                bytes: b.manifest.bytes,
                items: b.manifest.items,
            })
            .collect(),
        running: n.running.map(|(what, _)| what.to_owned()),
        step: n.running.and_then(|(_, step)| step).map(|s| {
            match s {
                Step::Catalog => "catalog",
                Step::Sidecars => "sidecars",
                Step::Checking => "checking",
            }
            .to_owned()
        }),
        problem: n.problem.clone(),
    })
}

/// Check and take over `p`.
fn apply(s: &mut LibraryBackupSettings, p: &LibraryBackupPrefs) -> CmdResult<()> {
    let (recent, older) = if p.weekly {
        ("weeks", "months")
    } else {
        ("days", "weeks")
    };
    if !(1..=60).contains(&p.keep_recent) {
        return Err(format!("keep between 1 and 60 {recent}"));
    }
    if p.keep_older > 52 {
        return Err(format!("keep at most 52 {older}"));
    }
    let folder = p
        .folder
        .as_deref()
        .map(str::trim)
        .filter(|f| !f.is_empty())
        .map(PathBuf::from);
    if folder.as_ref().is_some_and(|f| !f.is_absolute()) {
        return Err("choose a full path for the backups".into());
    }
    *s = LibraryBackupSettings {
        auto: p.auto,
        folder,
        weekly: p.weekly,
        keep_recent: p.keep_recent,
        keep_older: p.keep_older,
    };
    Ok(())
}

/// Save the choices. A new folder is made here, while the user is choosing
/// it, and never later: then a missing one means its drive is not connected.
#[tauri::command(async)]
pub fn library_backup_set(
    state: State<'_, AppState>,
    prefs: LibraryBackupPrefs,
) -> CmdResult<LibraryBackupInfo> {
    let open = state.open()?;
    let mut s = Settings::load().map_err(err)?;
    let before = s.library_backup.folder.clone();
    apply(&mut s.library_backup, &prefs)?;
    if let Some(f) = s
        .library_backup
        .folder
        .as_ref()
        .filter(|f| before.as_ref() != Some(*f))
    {
        core::check_folder(&open.lib, f).map_err(err)?;
        std::fs::create_dir_all(f).map_err(|e| format!("cannot use {}: {e}", f.display()))?;
    }
    s.save().map_err(err)?;
    {
        let mut n = state.library_backup.lock();
        n.problem = None;
        n.failed_ms = None;
        n.told = None;
    }
    library_backup_info(state)
}

#[tauri::command(async)]
pub fn library_backup_now(app: AppHandle, state: State<'_, AppState>) -> CmdResult<()> {
    back_up(&app, &state)
}

#[tauri::command(async)]
pub fn library_backup_stop(state: State<'_, AppState>) {
    state.library_backup.request_stop();
}

/// Put the backup `name` back: unpack and check it, then restart Keepsake,
/// which swaps it in before it opens the library.
#[tauri::command(async)]
pub fn library_backup_restore(
    app: AppHandle,
    state: State<'_, AppState>,
    name: String,
) -> CmdResult<()> {
    let open = state.open()?;
    if state.import_running.load(Ordering::SeqCst) || state.maint.is_running() {
        return Err("wait for the import, backup or scan that is running to finish".into());
    }
    let folder = Settings::load()
        .map_err(err)?
        .library_backup
        .folder
        .ok_or("choose a folder for the backups first")?;
    let from = core::list(&folder, open.lib.id())
        .map_err(err)?
        .into_iter()
        .find(|b| b.name == name)
        .ok_or("that backup is not there any more")?;
    let cancel = state.library_backup.begin("restore")?;
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("library-restore".into())
        .spawn(move || {
            let state = app.state::<AppState>();
            let done =
                core::prepare_restore(&open.lib, &from, chrono::Local::now(), &cancel, &mut |s| {
                    state.library_backup.step(s)
                });
            match done {
                Ok(()) => {
                    // Not ended: nothing else starts before the restart.
                    state.library_backup.lock().running = Some(("restart", None));
                    tracing::info!(name = from.name, "restarting to restore a backup");
                    crate::restart::request(&app);
                }
                Err(e) => state
                    .library_backup
                    .end((!cancel.load(Ordering::SeqCst)).then(|| err(e))),
            }
        });
    if let Err(e) = spawned {
        state.library_backup.end(None);
        return Err(err(e));
    }
    Ok(())
}

/// Finish a restore prepared before the restart. Only while nothing has
/// been opened yet: the swap moves the catalog.
pub(crate) fn finish_restore(state: &AppState, lib: &Library) -> CmdResult<()> {
    if state.try_open().is_some() {
        if core::restore_waiting(lib.root()) {
            return Err("restart Keepsake to finish putting the backup back".into());
        }
        return Ok(());
    }
    if let Some(name) = core::finish_restore(lib.root())
        .map_err(|e| format!("a backup could not be put back yet: {e}. Restart Keepsake."))?
    {
        tracing::info!(name, "database backup restored");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(d: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    #[test]
    fn nothing_without_a_folder_waits_for_a_drive_and_runs_when_due() {
        let d = tempfile::tempdir().unwrap();
        let lib = Library::create(&d.path().join("lib")).unwrap();
        let mut s = LibraryBackupSettings::default();
        assert_eq!(next(&s, &lib, day(27)).unwrap(), Next::Nothing);
        let folder = d.path().join("b");
        s.folder = Some(folder.clone());
        assert_eq!(
            next(&s, &lib, day(27)).unwrap(),
            Next::Missing(folder.clone())
        );
        std::fs::create_dir(&folder).unwrap();
        assert_eq!(next(&s, &lib, day(27)).unwrap(), Next::BackUp);
        let now = chrono::Local::now();
        let cat = lib.open_catalog().unwrap();
        core::make(
            &cat,
            &lib,
            &folder,
            now,
            &AtomicBool::new(false),
            &mut |_| {},
        )
        .unwrap();
        let today = now.date_naive();
        assert_eq!(next(&s, &lib, today).unwrap(), Next::Nothing);
        let tomorrow = today.succ_opt().unwrap();
        assert_eq!(next(&s, &lib, tomorrow).unwrap(), Next::BackUp);
        s.weekly = true;
        assert_eq!(next(&s, &lib, tomorrow).unwrap(), Next::Nothing);
        s.weekly = false;
        s.auto = false;
        assert_eq!(next(&s, &lib, tomorrow).unwrap(), Next::Nothing);
    }

    #[test]
    fn choices_are_checked() {
        let mut s = LibraryBackupSettings::default();
        let mut p = prefs(&s);
        p.folder = Some("relative".into());
        assert!(apply(&mut s, &p).is_err());
        p.folder = Some("  ".into());
        p.keep_recent = 0;
        assert!(apply(&mut s, &p).is_err());
        p.keep_recent = 14;
        p.keep_older = 53;
        assert!(apply(&mut s, &p).is_err());
        assert_eq!(s, LibraryBackupSettings::default(), "nothing taken");
        p.keep_older = 0;
        apply(&mut s, &p).unwrap();
        assert_eq!((s.folder, s.keep_recent, s.keep_older), (None, 14, 0));
    }

    #[test]
    fn one_at_a_time_and_each_problem_is_told_once() {
        let s = LibraryBackupState::default();
        s.begin("backup").unwrap();
        assert!(s.begin("restore").is_err());
        s.end(Some("no room".into()));
        assert!(s.tell("no room"));
        assert!(!s.tell("no room"));
        assert!(s.tell("not connected"));
        s.begin("backup").unwrap();
        s.end(None);
        assert!(s.tell("not connected"), "worked in between: told again");
    }

    #[test]
    fn a_waiting_restore_is_never_swapped_in_under_an_open_library() {
        let d = tempfile::tempdir().unwrap();
        let lib = Library::create(&d.path().join("lib")).unwrap();
        let folder = d.path().join("b");
        std::fs::create_dir(&folder).unwrap();
        let go = AtomicBool::new(false);
        let now = chrono::Local::now();
        let cat = lib.open_catalog().unwrap();
        let b = core::make(&cat, &lib, &folder, now, &go, &mut |_| {}).unwrap();
        drop(cat);
        core::prepare_restore(&lib, &b, now, &go, &mut |_| {}).unwrap();
        let state = AppState::default();
        // At start-up nothing is open: swapped in.
        finish_restore(&state, &lib).unwrap();
        assert!(!core::restore_waiting(lib.root()));
        core::prepare_restore(&lib, &b, now, &go, &mut |_| {}).unwrap();
        state.adopt_for_test(lib.clone(), d.path());
        assert!(finish_restore(&state, &lib)
            .unwrap_err()
            .contains("restart Keepsake"));
        assert!(core::restore_waiting(lib.root()));
    }
}
