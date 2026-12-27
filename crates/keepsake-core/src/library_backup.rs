//! Backups of the library alone (ADR-088): the catalog, sidecars, recipes and
//! the other files Keepsake keeps, without a single photo or video.
//!
//! ```text
//! <folder>/2026-12-27 07-30-12/
//!   backup.json     what it is, written last
//!   catalog.db      a consistent, compacted copy, checked after writing
//!   sidecars.zip    the library's `sidecars/` folder
//!   library.json, volumes.json, …, recipes/, cards/
//! ```
//!
//! A backup is built as `<name>.<library>.partial` and renamed when it has
//! been checked, so a folder without `.partial` is always whole. Old ones
//! are removed only after a new one is in place, and only folders this
//! module made for this library (`backup.json` says so).
//!
//! Restoring has two halves. [`prepare_restore`] unpacks and checks the
//! backup inside the library folder while Keepsake runs. [`finish_restore`]
//! swaps it in at the next start, before the catalog is opened; what was
//! there moves to `<library>/backups/before-restore-<time>/`, whole.

use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveDateTime};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};

use crate::catalog::{Catalog, LATEST_VERSION};
use crate::library::{write_json_atomic, Library, LibraryError};

const MANIFEST: &str = "backup.json";
const CATALOG: &str = "catalog.db";
const SIDECARS: &str = "sidecars.zip";
const NAME_FORMAT: &str = "%Y-%m-%d %H-%M-%S";
const FORMAT: u32 = 1;

/// Single files copied as they are, when the library has them.
const FILES: &[&str] = &[
    "library.json",
    "volumes.json",
    "cards.json",
    "presets.json",
    "history.json",
];
/// Folders copied as they are.
const DIRS: &[&str] = &["recipes", "cards"];

/// Where a restore is unpacked, inside the library.
const STAGE: &str = ".restore";
const READY: &str = "ready.json";

/// What a restore replaces. `library.json` stays: it is the same library.
const REPLACED: &[&str] = &[
    "catalog.db",
    "catalog.db-wal",
    "catalog.db-shm",
    "catalog.db-journal",
    "volumes.json",
    "cards.json",
    "presets.json",
    "history.json",
    "recipes",
    "sidecars",
    "cards",
];

/// `backup.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub format: u32,
    pub library: uuid::Uuid,
    pub made_ms: i64,
    pub app_version: String,
    pub schema: i64,
    /// Photos and videos in the catalog.
    pub items: u64,
    pub sidecars: u64,
    pub bytes: u64,
}

/// A finished backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub dir: PathBuf,
    /// Local time it was made, from its name.
    pub when: NaiveDateTime,
    pub manifest: Manifest,
}

/// What a backup or a restore is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Catalog,
    Sidecars,
    Checking,
}

fn stopped(cancel: &AtomicBool) -> Result<(), LibraryError> {
    if cancel.load(Ordering::Relaxed) {
        return Err(LibraryError::Cancelled);
    }
    Ok(())
}

fn bad(what: impl std::fmt::Display) -> LibraryError {
    LibraryError::Invalid(what.to_string())
}

/// The backups of library `id` in `folder`, newest first. Anything else in
/// the folder is left out.
pub fn list(folder: &Path, id: uuid::Uuid) -> Result<Vec<Found>, LibraryError> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(folder)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(when) = NaiveDateTime::parse_from_str(&name, NAME_FORMAT) else {
            continue;
        };
        let Ok(bytes) = std::fs::read(e.path().join(MANIFEST)) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_slice::<Manifest>(&bytes) else {
            continue;
        };
        if manifest.library == id && manifest.format == FORMAT {
            out.push(Found {
                name,
                dir: e.path(),
                when,
                manifest,
            });
        }
    }
    out.sort_by_key(|f| std::cmp::Reverse(f.when));
    Ok(out)
}

/// Is a backup due? Every calendar day, or 7 days after the last one.
pub fn due(weekly: bool, last: Option<NaiveDate>, today: NaiveDate) -> bool {
    match last {
        None => true,
        // A clock set back: the last one looks later than today.
        Some(d) if d > today => false,
        Some(d) if weekly => (today - d).num_days() >= 7,
        Some(d) => d != today,
    }
}

/// Which of `made` (newest first) to remove. Made daily: kept are the newest
/// of each of the last `recent` days that have one, then the newest of each
/// of the `older` weeks before those. Made weekly: the same with weeks, then
/// months. The newest is always kept.
pub fn to_remove(made: &[NaiveDateTime], weekly: bool, recent: usize, older: usize) -> Vec<usize> {
    let week = |d: NaiveDate| (d.iso_week().year(), d.iso_week().week());
    // The short and the long period a day is in.
    let periods = |d: NaiveDate| {
        if weekly {
            (week(d), (d.year(), d.month()))
        } else {
            ((d.year(), d.ordinal()), week(d))
        }
    };
    let mut kept_short = BTreeSet::new();
    let mut covered = BTreeSet::new();
    let mut kept_long = BTreeSet::new();
    let mut gone = Vec::new();
    for (i, t) in made.iter().enumerate() {
        let (short, long) = periods(t.date());
        if kept_short.contains(&short) {
            gone.push(i);
        } else if kept_short.len() < recent.max(1) {
            kept_short.insert(short);
            covered.insert(long);
        } else if !covered.contains(&long) && !kept_long.contains(&long) && kept_long.len() < older
        {
            kept_long.insert(long);
        } else {
            gone.push(i);
        }
    }
    gone
}

/// Remove this library's backups in `folder` beyond what is kept. Returns
/// how many went.
pub fn clean(
    folder: &Path,
    id: uuid::Uuid,
    weekly: bool,
    recent: usize,
    older: usize,
) -> Result<u64, LibraryError> {
    let all = list(folder, id)?;
    let times: Vec<NaiveDateTime> = all.iter().map(|f| f.when).collect();
    let mut n = 0;
    for i in to_remove(&times, weekly, recent, older) {
        remove_backup(&all[i].dir)?;
        n += 1;
    }
    Ok(n)
}

/// Remove a backup: only what [`make`] put there, so a file someone added
/// to the folder stays (and keeps the folder). `backup.json` goes first:
/// what is left of an interrupted removal is not taken for a backup.
fn remove_backup(dir: &Path) -> Result<(), LibraryError> {
    for f in [MANIFEST, CATALOG, SIDECARS].iter().chain(FILES) {
        match std::fs::remove_file(dir.join(f)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
    }
    for d in DIRS {
        let d = dir.join(d);
        if d.is_dir() {
            std::fs::remove_dir_all(d)?;
        }
    }
    if let Err(e) = std::fs::remove_dir(dir) {
        tracing::warn!("{} kept: {e}", dir.display());
    }
    Ok(())
}

fn partial_suffix(id: uuid::Uuid) -> String {
    let id = id.simple().to_string();
    format!(".{}.partial", &id[..8])
}

/// Unfinished backups of this library, left by a stop or a crash.
fn remove_partials(folder: &Path, id: uuid::Uuid) -> Result<(), LibraryError> {
    let suffix = partial_suffix(id);
    for e in std::fs::read_dir(folder)? {
        let e = e?;
        let name = e.file_name().to_string_lossy().into_owned();
        let ours = name
            .strip_suffix(&suffix)
            .is_some_and(|n| NaiveDateTime::parse_from_str(n, NAME_FORMAT).is_ok());
        if ours && e.file_type()?.is_dir() {
            std::fs::remove_dir_all(e.path())?;
        }
    }
    Ok(())
}

/// Back `lib` up into `folder`, which must exist (a missing one means its
/// drive is not connected). One at a time.
pub fn make(
    cat: &Catalog,
    lib: &Library,
    folder: &Path,
    now: DateTime<Local>,
    cancel: &AtomicBool,
    step: &mut dyn FnMut(Step),
) -> Result<Found, LibraryError> {
    if !folder.is_dir() {
        return Err(bad(format!("{} is not connected", folder.display())));
    }
    check_folder(lib, folder)?;
    remove_partials(folder, lib.id())?;
    let name = now.format(NAME_FORMAT).to_string();
    let dir = folder.join(&name);
    if dir.exists() {
        return Err(bad(format!("{} is already there", dir.display())));
    }
    let tmp = folder.join(format!("{name}{}", partial_suffix(lib.id())));
    std::fs::create_dir(&tmp)?;
    let built = build(cat, lib, &tmp, now, cancel, step)
        .and_then(|m| Ok(std::fs::rename(&tmp, &dir).map(|()| m)?));
    match built {
        Ok(manifest) => Ok(Found {
            name,
            dir,
            when: now.naive_local(),
            manifest,
        }),
        Err(e) => {
            let _ = std::fs::remove_dir_all(&tmp);
            Err(e)
        }
    }
}

/// `folder` must not be in the library folder (or the other way round).
pub fn check_folder(lib: &Library, folder: &Path) -> Result<(), LibraryError> {
    let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let (root, folder) = (real(lib.root()), real(folder));
    if folder.starts_with(&root) || root.starts_with(&folder) {
        return Err(bad(
            "choose a folder outside the library, on another drive if you can",
        ));
    }
    Ok(())
}

fn build(
    cat: &Catalog,
    lib: &Library,
    tmp: &Path,
    now: DateTime<Local>,
    cancel: &AtomicBool,
    step: &mut dyn FnMut(Step),
) -> Result<Manifest, LibraryError> {
    stopped(cancel)?;
    step(Step::Catalog);
    cat.snapshot_to(&tmp.join(CATALOG))?;
    for f in FILES {
        let p = lib.root().join(f);
        if p.is_file() {
            std::fs::copy(&p, tmp.join(f))?;
        }
    }
    for d in DIRS {
        copy_tree(&lib.root().join(d), &tmp.join(d), cancel)?;
    }
    step(Step::Sidecars);
    let zip = tmp.join(SIDECARS);
    let sidecars = zip_tree(&lib.sidecars_dir(), &zip, cancel)?;
    step(Step::Checking);
    let (schema, items) = check_catalog(&tmp.join(CATALOG))?;
    check_zip(&zip, sidecars, cancel)?;
    let manifest = Manifest {
        format: FORMAT,
        library: lib.id(),
        made_ms: now.timestamp_millis(),
        app_version: crate::version().to_owned(),
        schema,
        items,
        sidecars,
        bytes: tree_bytes(tmp)?,
    };
    write_json_atomic(&tmp.join(MANIFEST), &manifest)?;
    Ok(manifest)
}

/// Read a catalog copy through (`quick_check`): its schema and item count.
fn check_catalog(path: &Path) -> Result<(i64, u64), LibraryError> {
    let sql = |e: rusqlite::Error| bad(format!("the catalog copy cannot be read: {e}"));
    let c = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(sql)?;
    let said: String = c
        .query_row("PRAGMA quick_check(1)", [], |r| r.get(0))
        .map_err(sql)?;
    if said != "ok" {
        return Err(bad(format!("the catalog copy is damaged: {said}")));
    }
    let schema = c
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(sql)?;
    let items: i64 = c
        .query_row("SELECT count(*) FROM assets", [], |r| r.get(0))
        .map_err(sql)?;
    Ok((schema, items.max(0) as u64))
}

/// Every file under `dir`, as paths relative to it.
fn files_under(dir: &Path) -> Result<Vec<PathBuf>, LibraryError> {
    let mut out = Vec::new();
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        let at = dir.join(&rel);
        if !at.is_dir() {
            continue;
        }
        for e in std::fs::read_dir(at)? {
            let e = e?;
            let rel = rel.join(e.file_name());
            if e.file_type()?.is_dir() {
                todo.push(rel);
            } else {
                out.push(rel);
            }
        }
    }
    out.sort();
    Ok(out)
}

fn tree_bytes(dir: &Path) -> Result<u64, LibraryError> {
    let mut n = 0;
    for f in files_under(dir)? {
        n += std::fs::metadata(dir.join(f))?.len();
    }
    Ok(n)
}

/// A file being saved is a temporary for a moment, then renamed.
fn is_temporary(rel: &Path) -> bool {
    rel.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with('.') && n.ends_with(".tmp"))
}

fn copy_tree(from: &Path, to: &Path, cancel: &AtomicBool) -> Result<(), LibraryError> {
    for rel in files_under(from)? {
        stopped(cancel)?;
        if is_temporary(&rel) {
            continue;
        }
        let dst = to.join(&rel);
        if let Some(p) = dst.parent() {
            std::fs::create_dir_all(p)?;
        }
        match std::fs::copy(from.join(&rel), dst) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            r => {
                r?;
            }
        }
    }
    Ok(())
}

/// Pack the files under `from` into a new zip at `to`; returns how many.
fn zip_tree(from: &Path, to: &Path, cancel: &AtomicBool) -> Result<u64, LibraryError> {
    let zipped = |e: zip::result::ZipError| bad(format!("sidecars: {e}"));
    let mut z = zip::ZipWriter::new(std::io::BufWriter::new(std::fs::File::create(to)?));
    let opts = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let mut n = 0;
    for rel in files_under(from)? {
        stopped(cancel)?;
        if is_temporary(&rel) {
            continue;
        }
        let bytes = match std::fs::read(from.join(&rel)) {
            Ok(b) => b,
            // Removed since the folder was listed.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(e.into()),
        };
        let name = rel
            .to_str()
            .ok_or_else(|| bad(format!("not a UTF-8 name: {}", rel.display())))?
            .replace('\\', "/");
        z.start_file(name, opts).map_err(zipped)?;
        z.write_all(&bytes)?;
        n += 1;
    }
    let f = z
        .finish()
        .map_err(zipped)?
        .into_inner()
        .map_err(|e| LibraryError::Io(e.into_error()))?;
    f.sync_all()?;
    Ok(n)
}

/// Read every file of the zip back (each has a checksum) and count them.
fn check_zip(path: &Path, expected: u64, cancel: &AtomicBool) -> Result<(), LibraryError> {
    let damaged = |e: &dyn std::fmt::Display| bad(format!("the sidecars copy is damaged: {e}"));
    let f = std::io::BufReader::new(std::fs::File::open(path)?);
    let mut z = zip::ZipArchive::new(f).map_err(|e| damaged(&e))?;
    if z.len() as u64 != expected {
        return Err(damaged(&format!("{} of {expected} files", z.len())));
    }
    for i in 0..z.len() {
        stopped(cancel)?;
        let mut e = z.by_index(i).map_err(|e| damaged(&e))?;
        std::io::copy(&mut e, &mut std::io::sink()).map_err(|e| damaged(&e))?;
    }
    Ok(())
}

/// A restore waiting for the next start.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Ready {
    /// The backup's name.
    from: String,
    /// Where what is there now goes, under `<library>/backups/`.
    before: String,
    /// What was there when the swap began (`None`: not begun).
    old: Option<Vec<String>>,
}

/// Unpack `from` inside the library and check it. Nothing the library uses
/// changes until [`finish_restore`].
pub fn prepare_restore(
    lib: &Library,
    from: &Found,
    now: DateTime<Local>,
    cancel: &AtomicBool,
    step: &mut dyn FnMut(Step),
) -> Result<(), LibraryError> {
    if from.manifest.library != lib.id() {
        return Err(bad("that backup is of another library"));
    }
    if from.manifest.schema > LATEST_VERSION {
        return Err(bad(format!(
            "that backup was made by a newer Keepsake ({}); update Keepsake first",
            from.manifest.app_version
        )));
    }
    let stage = lib.root().join(STAGE);
    if stage.exists() {
        std::fs::remove_dir_all(&stage)?;
    }
    let new = stage.join("new");
    let done = (|| {
        std::fs::create_dir_all(&new)?;
        stopped(cancel)?;
        step(Step::Catalog);
        std::fs::copy(from.dir.join(CATALOG), new.join(CATALOG))?;
        for f in FILES.iter().filter(|f| **f != "library.json") {
            let p = from.dir.join(f);
            if p.is_file() {
                std::fs::copy(&p, new.join(f))?;
            }
        }
        for d in DIRS {
            copy_tree(&from.dir.join(d), &new.join(d), cancel)?;
        }
        step(Step::Sidecars);
        let n = unzip(&from.dir.join(SIDECARS), &new.join("sidecars"), cancel)?;
        step(Step::Checking);
        let (schema, items) = check_catalog(&new.join(CATALOG))?;
        let m = &from.manifest;
        if (schema, items, n) != (m.schema, m.items, m.sidecars) {
            return Err(bad("that backup is damaged: something is missing from it"));
        }
        write_json_atomic(
            &stage.join(READY),
            &Ready {
                from: from.name.clone(),
                before: format!("before-restore-{}", now.format("%Y%m%d-%H%M%S")),
                old: None,
            },
        )
    })();
    if done.is_err() {
        let _ = std::fs::remove_dir_all(&stage);
    }
    done
}

fn unzip(from: &Path, to: &Path, cancel: &AtomicBool) -> Result<u64, LibraryError> {
    let damaged = |e: &dyn std::fmt::Display| bad(format!("the sidecars copy is damaged: {e}"));
    std::fs::create_dir_all(to)?;
    let f = std::io::BufReader::new(std::fs::File::open(from)?);
    let mut z = zip::ZipArchive::new(f).map_err(|e| damaged(&e))?;
    let mut bytes = Vec::new();
    for i in 0..z.len() {
        stopped(cancel)?;
        let mut e = z.by_index(i).map_err(|e| damaged(&e))?;
        // Never outside `to`, whatever the zip says.
        let rel = e
            .enclosed_name()
            .ok_or_else(|| damaged(&"a bad file name"))?;
        let dst = to.join(rel);
        if let Some(p) = dst.parent() {
            std::fs::create_dir_all(p)?;
        }
        bytes.clear();
        e.read_to_end(&mut bytes).map_err(|e| damaged(&e))?;
        std::fs::write(dst, &bytes)?;
    }
    Ok(z.len() as u64)
}

/// Is a restore waiting for the next start?
pub fn restore_waiting(root: &Path) -> bool {
    root.join(STAGE).join(READY).is_file()
}

/// Swap a prepared restore in. Call it before the catalog is opened, with
/// nothing else using the library. Returns the restored backup's name.
///
/// Only renames within the library folder, each done at most once: if the
/// computer stops half-way, the next start carries on from there.
pub fn finish_restore(root: &Path) -> Result<Option<String>, LibraryError> {
    let stage = root.join(STAGE);
    let ready = stage.join(READY);
    let bytes = match std::fs::read(&ready) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            // Unpacking was stopped: nothing was swapped.
            if stage.is_dir() {
                std::fs::remove_dir_all(&stage)?;
            }
            return Ok(None);
        }
        Err(e) => return Err(e.into()),
    };
    let mut r: Ready = serde_json::from_slice(&bytes)?;
    let new = stage.join("new");
    let before = root.join("backups").join(&r.before);
    let old = match &r.old {
        Some(o) => o.clone(),
        None => {
            let o: Vec<String> = REPLACED
                .iter()
                .filter(|n| root.join(n).exists())
                .map(|n| (*n).to_owned())
                .collect();
            r.old = Some(o.clone());
            write_json_atomic(&ready, &r)?;
            o
        }
    };
    std::fs::create_dir_all(&before)?;
    for n in REPLACED {
        let (here, kept, next) = (root.join(n), before.join(n), new.join(n));
        if old.iter().any(|o| o == n) && !kept.exists() {
            rename(&here, &kept)?;
        }
        if next.exists() {
            rename(&next, &here)?;
        }
    }
    // The marker goes first, and must go: with it, a later start would
    // look for a swap to finish.
    std::fs::remove_file(&ready)?;
    if let Err(e) = std::fs::remove_dir_all(&stage) {
        tracing::warn!("{}: {e}", stage.display());
    }
    Ok(Some(r.from))
}

/// Rename, trying again for a few seconds: a virus scanner may hold a file
/// that was just written.
fn rename(from: &Path, to: &Path) -> Result<(), LibraryError> {
    let mut left = 50;
    loop {
        match std::fs::rename(from, to) {
            Ok(()) => return Ok(()),
            Err(e) if left > 0 && e.kind() == std::io::ErrorKind::PermissionDenied => {
                left -= 1;
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            Err(e) => return Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, m, d).unwrap()
    }

    #[test]
    fn due_once_a_day_or_a_week() {
        let today = day(12, 27);
        assert!(due(false, None, today));
        assert!(!due(false, Some(today), today));
        assert!(due(false, Some(day(12, 26)), today));
        assert!(!due(true, Some(day(12, 21)), today));
        assert!(due(true, Some(day(12, 20)), today));
        assert!(!due(false, Some(day(12, 30)), today), "clock set back");
    }

    #[test]
    fn a_daily_habit_settles_at_seven_days_and_four_weeks() {
        // One a day for 90 days, cleaned after each, as the app does.
        let mut have: Vec<NaiveDateTime> = Vec::new();
        for i in 0..90 {
            let d = day(9, 1) + chrono::Duration::days(i);
            have.insert(0, d.and_hms_opt(9, 0, 0).unwrap());
            for i in to_remove(&have, false, 7, 4).into_iter().rev() {
                have.remove(i);
            }
            assert!(have.len() <= 11, "{}", have.len());
        }
        assert_eq!(have.len(), 11);
        let last = have[0].date();
        for (i, t) in have[..7].iter().enumerate() {
            assert_eq!((last - t.date()).num_days(), i as i64);
        }
        // Then one a week, a week apart, going back about a month more.
        for w in have[7..].windows(2) {
            assert_eq!((w[0].date() - w[1].date()).num_days(), 7);
        }
        assert!((last - have[10].date()).num_days() >= 28);
    }

    #[test]
    fn a_weekly_habit_settles_at_seven_weeks_and_four_months() {
        let mut have: Vec<NaiveDateTime> = Vec::new();
        for i in 0..60 {
            let d = day(1, 4) + chrono::Duration::weeks(i);
            have.insert(0, d.and_hms_opt(9, 0, 0).unwrap());
            for i in to_remove(&have, true, 7, 4).into_iter().rev() {
                have.remove(i);
            }
            assert!(have.len() <= 11, "{}", have.len());
        }
        assert_eq!(have.len(), 11);
        for w in have[..7].windows(2) {
            assert_eq!((w[0].date() - w[1].date()).num_days(), 7);
        }
        // Then one a month: each in the month before the last.
        for w in have[6..].windows(2) {
            let n = |t: &NaiveDateTime| t.date().year() * 12 + t.date().month0() as i32;
            assert_eq!(n(&w[0]) - n(&w[1]), 1);
        }
    }

    #[test]
    fn made_weekly_two_in_one_week_keep_the_newest() {
        let t = |d| day(12, d).and_hms_opt(9, 0, 0).unwrap();
        // December 21 to 27, 2026 is one week.
        assert_eq!(to_remove(&[t(27), t(25), t(20)], true, 7, 4), [1]);
        assert_eq!(to_remove(&[t(27), t(25), t(20)], false, 7, 4), [0usize; 0]);
    }

    #[test]
    fn several_on_one_day_keep_the_newest_and_the_newest_always_stays() {
        let t = |h| day(12, 27).and_hms_opt(h, 0, 0).unwrap();
        assert_eq!(to_remove(&[t(12), t(9), t(8)], false, 7, 4), [1, 2]);
        assert_eq!(to_remove(&[t(12)], false, 0, 0), Vec::<usize>::new());
    }
}
