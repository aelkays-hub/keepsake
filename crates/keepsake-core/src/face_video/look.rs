//! A look at the pictures worth it (ADR-093): how sharp and well lit the
//! face is, as big as the thumbnail has it, and how much the photo must be
//! enlarged. Only what is on this computer is read: the photos may be on a
//! slow network drive, where asking for one's size takes a third of a
//! second. Paths are found first (that takes the catalog); the pictures
//! are then read side by side.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

use image::RgbImage;

use super::render::{enlargement, straightened};
use super::{landmarks_px, quality, Quality, Scored};
use crate::ai::faces::align::{SIZE, TEMPLATE};
use crate::catalog::{Catalog, CatalogError, PersonPhoto};
use crate::render::{Cache, Variant};

/// The recogniser's face, this many times its size: about as big as a big
/// face is in a thumbnail.
const CLOSE: u32 = 2;
/// The video's size that [`super::Parts::enlarge`] is for (HD).
const VIDEO: u32 = 1080;
/// The longest side of a preview.
const PREVIEW: f32 = 2560.0;
/// The longest side a RAW has, about, and the most any photo is taken for.
const MOST_LONG: f32 = 6000.0;
/// Bytes of a photo file for each pixel: few, so that a photo is rather
/// taken for bigger than it is than called soft for nothing.
const BYTES_A_PIXEL: f32 = 0.2;
/// Enlarged more than this, a face looks soft in the video.
pub const SOFT: f32 = 1.5;
/// Pictures read at a time.
const READERS: usize = 4;

/// The face straightened, [`CLOSE`] times the recogniser's size.
pub fn close_up(img: &RgbImage, landmarks: &[[f32; 2]; 5]) -> Option<RgbImage> {
    let k = CLOSE as f32;
    let to = TEMPLATE.map(|[x, y]| [x * k, y * k]);
    straightened(img, landmarks, &to, SIZE * CLOSE)
}

/// How much the face must be enlarged for an HD video when the photo's
/// longest side is `long`.
fn enlarged(p: &PersonPhoto, long: f32) -> Option<f32> {
    let lm = landmarks_px(p)?;
    let was = p.face.picture_width?.max(p.picture_height?) as f32;
    Some(enlargement(&lm, VIDEO)? * was / long.max(1.0))
}

/// The photo's longest side, about, from its file's size.
fn about_long(p: &PersonPhoto) -> Option<f32> {
    if p.raw {
        return Some(MOST_LONG);
    }
    let (w, h) = (p.face.picture_width? as f32, p.picture_height? as f32);
    let (long, short) = (w.max(h), w.min(h).max(1.0));
    let pixels = p.bytes? as f32 / BYTES_A_PIXEL;
    // Never smaller than the thumbnail made of it.
    Some((pixels * long / short).sqrt().clamp(long, MOST_LONG))
}

/// One picture to look at.
struct Job {
    index: usize,
    face: i64,
    landmarks: [[f32; 2]; 5],
    /// Read for sharpness and light; `None`: known, or not needed.
    picture: Option<PathBuf>,
    /// Read for its size: a photo smaller than a preview can be has one of
    /// its own size.
    preview: Option<PathBuf>,
}

/// What one read gave: the job's index and face, the quality, and the
/// photo's longest side when its preview tells.
type Read = (usize, i64, Option<Quality>, Option<f32>);

/// What was seen.
#[derive(Default)]
pub struct Seen {
    pub quality: Option<Quality>,
    pub enlarge: Option<f32>,
}

fn read(j: &Job) -> Read {
    let q = j.picture.as_ref().and_then(|p| {
        let img = image::load_from_memory(&std::fs::read(p).ok()?).ok()?;
        let img = img.into_rgb8();
        // The thumbnail read now may differ in size from the one searched.
        let (w, h) = (img.width() as f32, img.height() as f32);
        let lm = j.landmarks.map(|[x, y]| [x * w, y * h]);
        Some(quality(&close_up(&img, &lm)?))
    });
    let long = j
        .preview
        .as_ref()
        .and_then(|p| image::image_dimensions(p).ok())
        .map(|(w, h)| w.max(h) as f32)
        .filter(|l| *l < PREVIEW - 1.0);
    (j.index, j.face, q, long)
}

/// Look at `scored[i]` for each of `judge` (sharpness and light too) and
/// `size_only`. `known` keeps the qualities by face id. `progress(done,
/// total)` counts the pictures; stops early when `cancel` is set.
#[allow(clippy::too_many_arguments)]
pub fn look(
    cat: &mut Catalog,
    cache: &Cache,
    scored: &[Scored],
    judge: &[usize],
    size_only: &[usize],
    known: &mut HashMap<i64, Quality>,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<HashMap<usize, Seen>, CatalogError> {
    let mut out: HashMap<usize, Seen> = HashMap::new();
    let mut jobs = Vec::new();
    let all = judge
        .iter()
        .map(|i| (*i, true))
        .chain(size_only.iter().map(|i| (*i, false)));
    for (index, judged) in all {
        if cancel.load(Ordering::Relaxed) {
            return Ok(out);
        }
        let p = &scored[index].photo;
        let id = p.face.asset_id;
        let seen = out.entry(index).or_default();
        seen.enlarge = about_long(p).and_then(|l| enlarged(p, l));
        let mut picture = None;
        if judged {
            seen.quality = known.get(&p.face.id).copied();
            if seen.quality.is_none() {
                for v in [Variant::Thumb1024, Variant::Thumb256] {
                    if picture.is_none() {
                        picture = cache.lookup(cat, id, v).ok().flatten();
                    }
                }
            }
        }
        let preview = if p.raw {
            None
        } else {
            cache.lookup(cat, id, Variant::Preview2560).ok().flatten()
        };
        if picture.is_some() || preview.is_some() {
            jobs.push(Job {
                index,
                face: p.face.id,
                landmarks: p.face.face.landmarks,
                picture,
                preview,
            });
        }
    }

    let total = jobs.len() as u64;
    progress(0, total);
    let next = AtomicUsize::new(0);
    let done = AtomicU64::new(0);
    let found: Mutex<Vec<Read>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        let work = || {
            while !cancel.load(Ordering::Relaxed) {
                let Some(j) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else {
                    break;
                };
                let r = read(j);
                found.lock().unwrap_or_else(|e| e.into_inner()).push(r);
                done.fetch_add(1, Ordering::Relaxed);
            }
        };
        let hands: Vec<_> = (0..READERS.min(jobs.len()))
            .map(|_| s.spawn(work))
            .collect();
        while hands.iter().any(|h| !h.is_finished()) {
            progress(done.load(Ordering::Relaxed), total);
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
    });
    progress(done.load(Ordering::Relaxed), total);
    for (index, face, q, long) in found.into_inner().unwrap_or_else(|e| e.into_inner()) {
        let seen = out.entry(index).or_default();
        if let Some(q) = q {
            known.insert(face, q);
            seen.quality = Some(q);
        }
        if let Some(l) = long {
            seen.enlarge = enlarged(&scored[index].photo, l);
        }
    }
    Ok(out)
}
