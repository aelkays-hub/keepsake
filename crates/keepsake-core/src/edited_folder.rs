//! Edited photos saved in another folder (ADR-071): a JPG that Camera Raw,
//! Photoshop or Topaz Photo saved into one of the user's **edited photos
//! folders** (Settings), matched to the RAW it was made from anywhere in
//! the library, so it takes the RAW's keywords as an edit saved beside its
//! RAW does (ADR-069).
//!
//! A match needs the file name **and** the moment it was taken:
//! - The name: the JPG's name is the RAW's (`A7405195.jpg`, as Camera Raw
//!   saves it), or the RAW's followed by what an editor added after a `-`,
//!   `_`, space or `(` (`A7405195-denoise-sharpen.jpg`, as Topaz Photo
//!   saves it). The longest name that is some RAW's wins.
//! - The moment: camera numbers repeat (a new card, a second camera), so
//!   when the JPG kept its capture time (the editors keep EXIF) only a RAW
//!   taken within [`SAME_MOMENT_MS`] of it, by the same camera model when
//!   both say, matches. A JPG with no capture time matches only a name that
//!   one RAW in the whole library has.
//!
//! Two or more RAWs left, or none: nothing is copied, and the scan says so.

use std::path::{Path, PathBuf};

use crate::catalog::{Asset, AssetId};
use crate::grouping;

/// A RAW and the JPG made from it were taken at the same moment: within
/// this many milliseconds (EXIF times are whole seconds; an editor may
/// round sub-seconds away).
pub const SAME_MOMENT_MS: i64 = 2_000;

/// Shorter names are not tried on their own (`DSC` of `DSC_0001-edit`).
const MIN_STEM: usize = 4;

/// The names to look for a RAW under, longest first: the JPG's own stem,
/// then cut at each `-`, `_`, space or `(` from the right.
/// `A7405195-denoise-sharpen` → `A7405195-denoise-sharpen`,
/// `A7405195-denoise`, `A7405195`.
pub fn candidate_stems(file_name: &str) -> Vec<String> {
    let stem = grouping::stem_of(file_name).trim();
    let mut out = vec![stem.to_owned()];
    for (i, c) in stem.char_indices().rev() {
        if matches!(c, '-' | '_' | ' ' | '(') {
            let s = stem[..i].trim_end();
            if s.chars().count() >= MIN_STEM && !out.iter().any(|o| o == s) {
                out.push(s.to_owned());
            }
        }
    }
    out
}

/// `path` is one of `folders` or below one. Both are compared as given and
/// after resolving links, ignoring case on Windows and macOS.
pub fn is_within(path: &Path, folders: &[PathBuf]) -> bool {
    Roots::new(folders).holds(path)
}

/// Edited photos folders, as given and with links resolved once, to test
/// many paths against ([`is_within`] for one).
#[derive(Debug, Clone)]
pub struct Roots {
    roots: Vec<PathBuf>,
}

impl Roots {
    pub fn new(folders: &[PathBuf]) -> Self {
        let mut roots = Vec::new();
        for f in folders {
            roots.push(f.clone());
            if let Ok(r) = std::fs::canonicalize(f) {
                roots.push(r);
            }
        }
        Self { roots }
    }

    /// `path` is one of the folders or below one. The path's links are
    /// resolved only when it is not below one as given.
    pub fn holds(&self, path: &Path) -> bool {
        let below = |p: &Path| self.roots.iter().any(|r| starts_with(p, r));
        below(path) || std::fs::canonicalize(path).is_ok_and(|r| below(&r))
    }
}

fn starts_with(p: &Path, root: &Path) -> bool {
    if cfg!(any(windows, target_os = "macos")) {
        let lower = |x: &Path| x.to_string_lossy().to_lowercase().replace('\\', "/");
        let (p, r) = (lower(p), lower(root));
        let r = r.trim_end_matches('/');
        p == r || p.starts_with(&format!("{r}/"))
    } else {
        p.starts_with(root)
    }
}

/// What the RAWs with the JPG's name come to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// This RAW asset, and its file name.
    Found(AssetId, String),
    /// No RAW has the name, or none was taken at the JPG's moment.
    None,
    /// This many RAWs fit equally: nothing is copied.
    Ambiguous(usize),
}

/// The moment the camera recorded, before any time-shift the user gave
/// the asset (the JPG an editor saves keeps the camera's time).
fn camera_ms(a: &Asset) -> Option<i64> {
    a.capture
        .map(|c| c.utc_ms - a.capture_shift_s.saturating_mul(1000))
}

fn same_camera(a: &Asset, b: &Asset) -> bool {
    match (&a.camera_model, &b.camera_model) {
        (Some(x), Some(y)) => x.trim().eq_ignore_ascii_case(y.trim()),
        _ => true,
    }
}

/// Pick the RAW the JPG `still` was made from among `raws` (the RAW assets
/// whose file has one of the JPG's [`candidate_stems`], with that file's
/// name), by the moment and the camera.
pub fn choose(still: &Asset, raws: &[(Asset, String)]) -> Outcome {
    let mut distinct: Vec<&(Asset, String)> = Vec::new();
    for r in raws {
        if r.0.id != still.id && !distinct.iter().any(|d| d.0.id == r.0.id) {
            distinct.push(r);
        }
    }
    let fits: Vec<&(Asset, String)> = match camera_ms(still) {
        Some(t) => distinct
            .into_iter()
            .filter(|(raw, _)| {
                camera_ms(raw).is_some_and(|r| (r - t).abs() <= SAME_MOMENT_MS)
                    && same_camera(still, raw)
            })
            .collect(),
        None => distinct,
    };
    match fits.as_slice() {
        [] => Outcome::None,
        [(raw, name)] => Outcome::Found(raw.id, name.clone()),
        many => Outcome::Ambiguous(many.len()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{CaptureTime, MediaKind};

    fn asset(ms: Option<i64>, model: Option<&str>) -> Asset {
        let mut a = Asset::new(AssetId::new_random(), MediaKind::Photo, 0);
        a.capture = ms.map(|utc_ms| CaptureTime {
            utc_ms,
            utc_offset_min: Some(60),
        });
        a.camera_model = model.map(str::to_owned);
        a
    }

    #[test]
    fn stems_are_cut_at_what_an_editor_adds() {
        assert_eq!(candidate_stems("A7405195.jpg"), ["A7405195"]);
        assert_eq!(
            candidate_stems("A7405195-denoise-sharpen.jpg"),
            ["A7405195-denoise-sharpen", "A7405195-denoise", "A7405195"]
        );
        assert_eq!(
            candidate_stems("DSC00012_topaz (2).jpeg"),
            ["DSC00012_topaz (2)", "DSC00012_topaz", "DSC00012"]
        );
        // Too short to stand alone.
        assert_eq!(
            candidate_stems("DSC_0001-edit.jpg"),
            ["DSC_0001-edit", "DSC_0001"]
        );
    }

    #[test]
    fn the_moment_and_the_camera_decide() {
        let jpg = asset(Some(1_000_000), Some("ILCE-7M4"));
        let right = asset(Some(1_000_400), Some("ILCE-7M4"));
        let other_day = asset(Some(90_000_000), Some("ILCE-7M4"));
        let other_camera = asset(Some(1_000_000), Some("ZV-1"));
        let raws = vec![
            (right.clone(), "A7405195.ARW".to_owned()),
            (other_day, "A7405195.ARW".to_owned()),
            (other_camera, "A7405195.ARW".to_owned()),
        ];
        assert_eq!(
            choose(&jpg, &raws),
            Outcome::Found(right.id, "A7405195.ARW".to_owned())
        );
        // The RAW's time was shifted afterwards: its camera time counts.
        let mut shifted = right.clone();
        shifted.capture_shift_s = 3600;
        shifted.capture = Some(CaptureTime {
            utc_ms: 1_000_400 + 3_600_000,
            utc_offset_min: Some(60),
        });
        assert!(matches!(
            choose(&jpg, &[(shifted, "x.ARW".to_owned())]),
            Outcome::Found(..)
        ));
        // Two cameras of the same model at the same second: not guessed.
        let twin = asset(Some(1_000_900), Some("ILCE-7M4"));
        let both = vec![
            (right.clone(), "A.ARW".to_owned()),
            (twin, "A.ARW".to_owned()),
        ];
        assert_eq!(choose(&jpg, &both), Outcome::Ambiguous(2));
        assert_eq!(choose(&jpg, &[]), Outcome::None);
    }

    #[test]
    fn without_a_capture_time_only_a_name_one_raw_has_matches() {
        let jpg = asset(None, None);
        let a = asset(Some(1), None);
        let b = asset(Some(2), None);
        assert!(matches!(
            choose(&jpg, &[(a.clone(), "x.ARW".to_owned())]),
            Outcome::Found(..)
        ));
        assert_eq!(
            choose(&jpg, &[(a, "x.ARW".to_owned()), (b, "x.ARW".to_owned())]),
            Outcome::Ambiguous(2)
        );
    }

    #[test]
    fn within_a_folder_or_below_it() {
        let dir = tempfile::tempdir().unwrap();
        let edits = dir.path().join("Edits");
        std::fs::create_dir_all(edits.join("2026")).unwrap();
        let roots = vec![edits.clone()];
        assert!(is_within(&edits.join("2026").join("a.jpg"), &roots));
        assert!(is_within(&edits, &roots));
        assert!(!is_within(&dir.path().join("Edits2").join("a.jpg"), &roots));
        assert!(!is_within(&dir.path().join("a.jpg"), &roots));
    }
}
