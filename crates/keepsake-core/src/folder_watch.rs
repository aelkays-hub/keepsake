//! Noticing new photos in catalogued folders (ADR-069): an editor saves
//! `A7405195.jpg` beside `A7405195.ARW`, and the folder is scanned again by
//! itself, as **Scan again** would.
//!
//! The OS reports files as they are created and written
//! (`keepsake_platform::folder_watch`). Editors write in steps, so a file
//! is not scanned until its size has stopped changing for a while: the
//! [`Debouncer`] holds each new file until then, and gives the folders to
//! scan, each once however many of its files came in. It knows nothing of
//! the OS or of time, so it is tested with made-up sizes and clocks.

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

use crate::catalog::VolumeId;
use crate::grouping;
use crate::relpath::RelPath;

/// How long a new file's size must stay the same before its folder is
/// scanned.
pub const QUIET_MS: i64 = 2_000;

/// A file a watcher reports that may be a new photo or video: media by its
/// extension, and not a sidecar, a hidden file or an editor's temporary
/// file (`~A7405195.tmp`, `.A7405195.jpg.part`).
pub fn is_watched_name(name: &str) -> bool {
    if name.starts_with('.') || name.starts_with('~') {
        return false;
    }
    if crate::xmp::sidecar::is_sidecar_name(name) {
        return false;
    }
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    grouping::is_raw_name(name)
        || grouping::is_edited_still_name(name)
        || grouping::VIDEO_EXT.contains(&ext.as_str())
}

/// New files waiting for their size to settle.
#[derive(Debug)]
pub struct Debouncer {
    quiet_ms: i64,
    pending: HashMap<PathBuf, Pending>,
    /// Folders whose scan could not start, to give again.
    again: BTreeSet<PathBuf>,
}

#[derive(Debug, Clone, Copy)]
struct Pending {
    size: Option<u64>,
    /// When it was first seen with this size.
    since_ms: i64,
}

impl Default for Debouncer {
    fn default() -> Self {
        Self::new(QUIET_MS)
    }
}

impl Debouncer {
    pub fn new(quiet_ms: i64) -> Self {
        Self {
            quiet_ms,
            pending: HashMap::new(),
            again: BTreeSet::new(),
        }
    }

    /// The watcher reported `path` (created or written) at `now_ms`. Files
    /// that are not media are left out.
    pub fn saw(&mut self, path: PathBuf, now_ms: i64) {
        let watched = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(is_watched_name);
        if !watched {
            return;
        }
        self.pending
            .entry(path)
            .and_modify(|p| p.since_ms = now_ms)
            .or_insert(Pending {
                size: None,
                since_ms: now_ms,
            });
    }

    /// Files (and folders to try again) still waiting.
    pub fn waiting(&self) -> usize {
        self.pending.len() + self.again.len()
    }

    /// The folders to scan now: those holding a file whose size (read with
    /// `size_of`; `None` when it is gone) has not changed for the quiet
    /// time. Each folder once, sorted; its files stop waiting. A file that
    /// is gone (an editor's temporary file, renamed) is dropped.
    pub fn due(&mut self, now_ms: i64, size_of: impl Fn(&Path) -> Option<u64>) -> Vec<PathBuf> {
        let mut ready: BTreeSet<PathBuf> = std::mem::take(&mut self.again);
        let mut done: Vec<PathBuf> = Vec::new();
        for (path, p) in self.pending.iter_mut() {
            let size = size_of(path);
            if size.is_none() {
                done.push(path.clone());
                continue;
            }
            if size != p.size {
                p.size = size;
                p.since_ms = now_ms;
                continue;
            }
            if now_ms - p.since_ms >= self.quiet_ms {
                if let Some(dir) = path.parent() {
                    ready.insert(dir.to_path_buf());
                }
                done.push(path.clone());
            }
        }
        for p in done {
            self.pending.remove(&p);
        }
        ready.into_iter().collect()
    }

    /// Give `folder` again on the next [`due`]: its scan could not start
    /// (another scan or an import was running).
    ///
    /// [`due`]: Debouncer::due
    pub fn retry(&mut self, folder: &Path) {
        self.again.insert(folder.to_path_buf());
    }
}

/// The size of the file at `path`, for [`Debouncer::due`]; `None` if it is
/// gone or not a file.
pub fn size_on_disk(path: &Path) -> Option<u64> {
    std::fs::metadata(path)
        .ok()
        .filter(|m| m.is_file())
        .map(|m| m.len())
}

/// Which catalogued volume holds `folder`, and the folder's path on it
/// (`None`: the volume's top). `mounts` are the volumes' mount points.
pub fn locate(
    mounts: &[(VolumeId, PathBuf)],
    folder: &Path,
) -> Option<(VolumeId, Option<RelPath>)> {
    // The deepest mount holding the folder.
    let (id, mount) = mounts
        .iter()
        .filter(|(_, m)| folder.starts_with(m))
        .max_by_key(|(_, m)| m.components().count())?;
    let rest = folder.strip_prefix(mount).ok()?;
    let parts: Vec<String> = rest
        .components()
        .map(|c| c.as_os_str().to_str().map(str::to_owned))
        .collect::<Option<_>>()?;
    if parts.is_empty() {
        return Some((*id, None));
    }
    Some((*id, Some(RelPath::parse(&parts.join("/")).ok()?)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_only() {
        assert!(is_watched_name("A7405195.jpg"));
        assert!(is_watched_name("A7405195.TIF"));
        assert!(is_watched_name("C0001.MP4"));
        assert!(!is_watched_name("A7405195.jpg.xmp"));
        assert!(!is_watched_name("A7405195.xmp"));
        assert!(!is_watched_name("~A7405195.tmp"));
        assert!(!is_watched_name(".A7405195.jpg"));
        assert!(!is_watched_name("notes.txt"));
    }

    #[test]
    fn a_file_is_due_once_its_size_stops_changing() {
        let dir = PathBuf::from("pics").join("2025");
        let jpg = dir.join("A7405195.jpg");
        let size = std::cell::Cell::new(10u64);
        let mut d = Debouncer::new(2_000);
        d.saw(jpg.clone(), 0);
        d.saw(dir.join("A7405195.jpg.xmp"), 0);
        assert_eq!(d.waiting(), 1, "sidecars are not waited for");
        assert!(d.due(0, |_| Some(size.get())).is_empty());
        // Still being written.
        size.set(500);
        assert!(d.due(1_500, |_| Some(size.get())).is_empty());
        assert!(d.due(3_000, |_| Some(size.get())).is_empty());
        // Settled for two seconds: its folder, once.
        assert_eq!(d.due(3_500, |_| Some(size.get())), vec![dir.clone()]);
        assert_eq!(d.waiting(), 0);
        assert!(d.due(10_000, |_| Some(size.get())).is_empty());
    }

    #[test]
    fn a_temporary_file_that_is_gone_is_dropped_and_a_retry_comes_back() {
        let dir = PathBuf::from("pics");
        let mut d = Debouncer::new(2_000);
        d.saw(dir.join("A.jpg"), 0);
        assert!(d.due(0, |_| None).is_empty());
        assert_eq!(d.waiting(), 0);
        d.retry(&dir);
        assert_eq!(d.waiting(), 1);
        assert_eq!(d.due(5_000, size_on_disk), vec![dir]);
        assert_eq!(d.waiting(), 0);
    }

    #[test]
    fn a_folder_is_found_on_the_deepest_volume_holding_it() {
        let a = VolumeId::new_random();
        let b = VolumeId::new_random();
        let mounts = vec![
            (a, PathBuf::from("pics")),
            (b, PathBuf::from("pics").join("inner")),
        ];
        let f = PathBuf::from("pics").join("2025").join("May");
        assert_eq!(
            locate(&mounts, &f),
            Some((a, Some(RelPath::parse("2025/May").unwrap())))
        );
        assert_eq!(
            locate(&mounts, &PathBuf::from("pics").join("inner")),
            Some((b, None))
        );
        assert_eq!(locate(&mounts, Path::new("elsewhere")), None);
    }
}
