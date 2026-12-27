//! Backups of the library alone (ADR-088): what is in one, which go, and
//! putting one back, also when the swap is cut short.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use chrono::{DateTime, Duration, Local, TimeZone};
use keepsake_core::library::Library;
use keepsake_core::library_backup::{
    clean, finish_restore, list, make, prepare_restore, restore_waiting, Found,
};

fn at(day: i64) -> DateTime<Local> {
    Local.with_ymd_and_hms(2026, 12, 1, 9, 0, 0).unwrap() + Duration::days(day)
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn read(root: &Path, rel: &str) -> Option<String> {
    std::fs::read_to_string(root.join(rel)).ok()
}

fn mark(lib: &Library, value: &str) {
    lib.open_catalog()
        .unwrap()
        .write(|tx| tx.meta().set("test_mark", value))
        .unwrap();
}

fn marked(lib: &Library) -> Option<String> {
    lib.open_catalog()
        .unwrap()
        .read(|tx| tx.meta().get("test_mark"))
        .unwrap()
}

/// A library as it was on "monday", and an empty folder for backups.
fn world() -> (tempfile::TempDir, Library, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let lib = Library::create(&d.path().join("library")).unwrap();
    mark(&lib, "monday");
    write(lib.root(), "recipes/pictures-of-pictures.json", "monday");
    write(lib.root(), "sidecars/v1/Été/a.jpg.xmp", "monday");
    write(lib.root(), "sidecars/v1/b.jpg.xmp", "monday");
    write(lib.root(), "sidecars/v1/.0a.tmp", "being saved");
    write(lib.root(), "cards/c.json", "monday");
    let folder = d.path().join("backups of keepsake");
    std::fs::create_dir(&folder).unwrap();
    (d, lib, folder)
}

fn back_up(lib: &Library, folder: &Path, day: i64) -> Found {
    let cat = lib.open_catalog().unwrap();
    make(
        &cat,
        lib,
        folder,
        at(day),
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .unwrap()
}

/// Tuesday: everything edited, one sidecar and one file new.
fn edit(lib: &Library) {
    mark(lib, "tuesday");
    write(lib.root(), "recipes/pictures-of-pictures.json", "tuesday");
    write(lib.root(), "sidecars/v1/b.jpg.xmp", "tuesday");
    write(lib.root(), "sidecars/v1/new.jpg.xmp", "tuesday");
    write(lib.root(), "presets.json", "tuesday");
}

fn assert_monday(lib: &Library) {
    let r = lib.root();
    assert_eq!(marked(lib).as_deref(), Some("monday"));
    assert_eq!(
        read(r, "recipes/pictures-of-pictures.json").as_deref(),
        Some("monday")
    );
    assert_eq!(read(r, "sidecars/v1/b.jpg.xmp").as_deref(), Some("monday"));
    assert_eq!(
        read(r, "sidecars/v1/Été/a.jpg.xmp").as_deref(),
        Some("monday")
    );
    assert_eq!(read(r, "sidecars/v1/new.jpg.xmp"), None);
    assert_eq!(read(r, "presets.json"), None);
    assert!(!r.join(".restore").exists());
}

#[test]
fn a_backup_is_whole_checked_and_listed() {
    let (_d, lib, folder) = world();
    let made = back_up(&lib, &folder, 0);
    assert_eq!(made.name, "2026-12-01 09-00-00");
    assert_eq!(made.manifest.sidecars, 2, "not the one being saved");
    assert!(made.manifest.bytes > 0);
    assert_eq!(list(&folder, lib.id()).unwrap(), [made]);
    assert!(list(&folder, uuid::Uuid::new_v4()).unwrap().is_empty());
    let names: Vec<_> = std::fs::read_dir(&folder).unwrap().flatten().collect();
    assert_eq!(names.len(), 1, "nothing unfinished is left");
}

#[test]
fn a_stopped_backup_leaves_nothing_and_a_crashed_one_is_cleared() {
    let (_d, lib, folder) = world();
    let cat = lib.open_catalog().unwrap();
    let stop = AtomicBool::new(true);
    assert!(make(&cat, &lib, &folder, at(0), &stop, &mut |_| {}).is_err());
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    // A crash leaves its unfinished folder; another library's stays.
    let mine = format!(
        "2026-12-01 09-00-00.{}.partial",
        &lib.id().simple().to_string()[..8]
    );
    write(&folder, &format!("{mine}/catalog.db"), "half");
    write(&folder, "2026-12-01 09-00-00.ffffffff.partial/x", "theirs");
    assert!(list(&folder, lib.id()).unwrap().is_empty());
    back_up(&lib, &folder, 1);
    assert!(!folder.join(mine).exists());
    assert!(folder.join("2026-12-01 09-00-00.ffffffff.partial").exists());
}

#[test]
fn the_folder_must_be_connected_and_outside_the_library() {
    let (d, lib, _) = world();
    let cat = lib.open_catalog().unwrap();
    let go = |f: &Path| make(&cat, &lib, f, at(0), &AtomicBool::new(false), &mut |_| {});
    let gone = d.path().join("unplugged");
    assert!(go(&gone).unwrap_err().to_string().contains("not connected"));
    assert!(!gone.exists(), "not made on whatever drive is there");
    assert!(go(&lib.recipes_dir()).is_err());
    assert!(go(d.path()).is_err(), "the library is in it");
}

#[test]
fn cleaning_removes_only_its_own_old_backups() {
    let (_d, lib, folder) = world();
    for day in 0..4 {
        back_up(&lib, &folder, day);
    }
    // A copy made by hand, and a file someone put in an old backup.
    write(&folder, "2026-12-27/catalog.db", "by hand");
    write(&folder, "2026-11-01 09-00-00/catalog.db", "no backup.json");
    write(&folder, "2026-12-01 09-00-00/my notes.txt", "mine");
    let other = Library::create(&_d.path().join("other")).unwrap();
    back_up(&other, &folder, -5);
    assert_eq!(clean(&folder, lib.id(), false, 2, 0).unwrap(), 2);
    let names: Vec<String> = list(&folder, lib.id())
        .unwrap()
        .into_iter()
        .map(|f| f.name)
        .collect();
    assert_eq!(names, ["2026-12-04 09-00-00", "2026-12-03 09-00-00"]);
    assert!(folder.join("2026-12-27/catalog.db").exists());
    assert!(folder.join("2026-11-01 09-00-00/catalog.db").exists());
    assert!(folder.join("2026-12-01 09-00-00/my notes.txt").exists());
    assert!(!folder.join("2026-12-01 09-00-00/catalog.db").exists());
    assert_eq!(list(&folder, other.id()).unwrap().len(), 1);
}

#[test]
fn restoring_puts_everything_back_and_keeps_what_was_there() {
    let (_d, lib, folder) = world();
    let b = back_up(&lib, &folder, 0);
    edit(&lib);
    let go = AtomicBool::new(false);
    prepare_restore(&lib, &b, at(1), &go, &mut |_| {}).unwrap();
    assert!(restore_waiting(lib.root()));
    assert_eq!(marked(&lib).as_deref(), Some("tuesday"), "not yet");
    assert_eq!(finish_restore(lib.root()).unwrap(), Some(b.name.clone()));
    assert_monday(&lib);
    let before = lib.root().join("backups/before-restore-20261202-090000");
    assert_eq!(
        read(&before, "sidecars/v1/new.jpg.xmp").as_deref(),
        Some("tuesday")
    );
    assert_eq!(read(&before, "presets.json").as_deref(), Some("tuesday"));
    assert!(before.join("catalog.db").exists());
    assert!(b.dir.join("catalog.db").exists(), "the backup stays");
    // Nothing more to do at the next start.
    assert_eq!(finish_restore(lib.root()).unwrap(), None);
    assert_monday(&lib);
}

/// Stop after each rename in turn; the next start finishes the swap.
#[test]
fn a_swap_cut_short_anywhere_is_finished_at_the_next_start() {
    let order = [
        "catalog.db",
        "volumes.json",
        "presets.json",
        "recipes",
        "sidecars",
        "cards",
    ];
    for cut in 0..order.len() * 2 {
        let (_d, lib, folder) = world();
        let b = back_up(&lib, &folder, 0);
        edit(&lib);
        let go = AtomicBool::new(false);
        prepare_restore(&lib, &b, at(1), &go, &mut |_| {}).unwrap();
        let (root, stage) = (lib.root(), lib.root().join(".restore"));
        let before = root.join("backups/before-restore-20261202-090000");
        std::fs::create_dir_all(&before).unwrap();
        let mut ready: serde_json::Value =
            serde_json::from_slice(&std::fs::read(stage.join("ready.json")).unwrap()).unwrap();
        ready["old"] = serde_json::json!(order);
        std::fs::write(stage.join("ready.json"), ready.to_string()).unwrap();
        for i in 0..cut {
            let n = order[i / 2];
            if i % 2 == 0 {
                std::fs::rename(root.join(n), before.join(n)).unwrap();
            } else if stage.join("new").join(n).exists() {
                std::fs::rename(stage.join("new").join(n), root.join(n)).unwrap();
            }
        }
        finish_restore(root).unwrap();
        assert_monday(&lib);
        assert_eq!(read(&before, "presets.json").as_deref(), Some("tuesday"));
        assert_eq!(
            read(&before, "sidecars/v1/b.jpg.xmp").as_deref(),
            Some("tuesday"),
            "cut after {cut}"
        );
    }
}

#[test]
fn a_damaged_newer_or_foreign_backup_changes_nothing() {
    let (d, lib, folder) = world();
    let go = AtomicBool::new(false);
    let b = back_up(&lib, &folder, 0);
    edit(&lib);
    let mut newer = b.clone();
    newer.manifest.schema = 999;
    let e = prepare_restore(&lib, &newer, at(1), &go, &mut |_| {}).unwrap_err();
    assert!(e.to_string().contains("newer Keepsake"), "{e}");
    let other = Library::create(&d.path().join("other")).unwrap();
    assert!(prepare_restore(&other, &b, at(1), &go, &mut |_| {}).is_err());
    let zip = b.dir.join("sidecars.zip");
    let whole = std::fs::read(&zip).unwrap();
    std::fs::write(&zip, &whole[..whole.len() / 2]).unwrap();
    assert!(prepare_restore(&lib, &b, at(1), &go, &mut |_| {}).is_err());
    assert!(!restore_waiting(lib.root()));
    assert!(!lib.root().join(".restore").exists());
    assert_eq!(finish_restore(lib.root()).unwrap(), None);
    assert_eq!(marked(&lib).as_deref(), Some("tuesday"));
}
