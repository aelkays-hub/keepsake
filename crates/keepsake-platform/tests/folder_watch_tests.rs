//! The folder watcher (ADR-069) behind a fake: a file an editor saves into
//! a watched folder leads to one catalogue job for its folder, once its
//! size has stopped changing.

use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use keepsake_core::folder_watch::{size_on_disk, Debouncer};
use keepsake_platform::folder_watch::pump;
use keepsake_platform::{system_folder_watcher, FakeFolderWatcher, FolderWatcher};

#[test]
fn a_created_file_leads_to_one_catalogue_job_after_the_debounce() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Pictures");
    let folder = root.join("2025");
    std::fs::create_dir_all(&folder).unwrap();
    let (tx, rx) = channel();
    let mut w = FakeFolderWatcher::new(tx);
    w.watch(std::slice::from_ref(&root)).unwrap();
    assert_eq!(w.roots(), vec![root.clone()]);

    let mut deb = Debouncer::new(2_000);
    let mut jobs: Vec<PathBuf> = Vec::new();
    let turn = |deb: &mut Debouncer, now: i64, jobs: &mut Vec<PathBuf>| {
        pump(&rx, deb, now, size_on_disk, |f: &Path| {
            jobs.push(f.to_path_buf());
            true
        })
    };

    // Photoshop writes the JPG in steps, each reported.
    let jpg = folder.join("A7405195.jpg");
    std::fs::write(&jpg, b"first part").unwrap();
    assert!(w.created(&jpg));
    assert_eq!(turn(&mut deb, 0, &mut jobs), 0);
    std::fs::write(&jpg, b"first part, second part").unwrap();
    assert!(w.created(&jpg));
    assert_eq!(turn(&mut deb, 1_000, &mut jobs), 0, "still being written");
    // Its sidecar and a file outside the library are no reason to scan.
    std::fs::write(folder.join("A7405195.jpg.xmp"), b"<x/>").unwrap();
    assert!(w.created(&folder.join("A7405195.jpg.xmp")));
    assert!(!w.created(&tmp.path().join("elsewhere.jpg")));
    assert_eq!(turn(&mut deb, 2_000, &mut jobs), 0, "not quiet long enough");

    // Quiet for two seconds: one job, for its folder.
    assert_eq!(turn(&mut deb, 3_000, &mut jobs), 1);
    assert_eq!(jobs, vec![folder.clone()]);
    assert_eq!(turn(&mut deb, 10_000, &mut jobs), 0, "only once");
    assert_eq!(jobs.len(), 1);
}

#[test]
fn a_job_that_cannot_start_now_is_tried_again() {
    let tmp = tempfile::tempdir().unwrap();
    let (tx, rx) = channel();
    let mut w = FakeFolderWatcher::new(tx);
    w.watch(&[tmp.path().to_path_buf()]).unwrap();
    let jpg = tmp.path().join("A.jpg");
    std::fs::write(&jpg, b"jpeg").unwrap();
    w.created(&jpg);
    let mut deb = Debouncer::new(0);
    // A scan is running: refused, kept.
    assert_eq!(pump(&rx, &mut deb, 0, size_on_disk, |_| false), 0);
    assert_eq!(pump(&rx, &mut deb, 1, size_on_disk, |_| false), 0);
    let mut started = Vec::new();
    assert_eq!(
        pump(&rx, &mut deb, 2, size_on_disk, |f| {
            started.push(f.to_path_buf());
            true
        }),
        1
    );
    assert_eq!(started, vec![tmp.path().to_path_buf()]);
    assert_eq!(deb.waiting(), 0);
}

/// The OS watcher reports a file saved into a watched folder.
#[test]
fn the_system_watcher_reports_a_new_file() {
    let tmp = tempfile::tempdir().unwrap();
    // FSEvents reports real paths (`/private/var/…` for `/var/…`).
    let root = std::fs::canonicalize(tmp.path()).unwrap();
    let (tx, rx) = channel();
    let mut w = system_folder_watcher(tx).unwrap();
    w.watch(std::slice::from_ref(&root)).unwrap();
    // Some backends start delivering only a moment after watching starts.
    std::thread::sleep(Duration::from_millis(300));
    std::fs::create_dir_all(root.join("2025")).unwrap();
    std::fs::write(root.join("2025").join("A7405195.jpg"), b"jpeg").unwrap();
    let end = Instant::now() + Duration::from_secs(20);
    let mut seen = false;
    while Instant::now() < end && !seen {
        if let Ok(p) = rx.recv_timeout(Duration::from_millis(200)) {
            seen = p.file_name().is_some_and(|n| n == "A7405195.jpg");
        }
    }
    assert!(seen, "no event for the new file");
}
