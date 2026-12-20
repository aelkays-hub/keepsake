//! The face video (ADR-077): one photo of a person for each day they were
//! photographed, oldest to newest, lined up on their eyes, as a video of
//! how they changed.
//!
//! - [`photos`] reads the person's confirmed faces and scores each photo
//!   ([`score`]): alone in the picture first, then facing the camera,
//!   sharp and well lit, and big. Sharpness and light are read from the
//!   thumbnail ([`quality`]), only where a day has a choice.
//! - [`days`] groups the scored photos by capture day and applies the
//!   user's [`Picks`]: days removed, another photo chosen, a date range.
//!   Photos with no date come first, each on its own, as older than the
//!   first dated day; their order is a guess ([`guess_order`]) the user
//!   can correct.
//! - [`Picks`] are saved per person in the library's recipes folder, so
//!   they are there next time. They hold only the user's changes: new
//!   photos of the person appear by themselves.
//! - [`render`] makes the video.
//!
//! Originals are never read for scoring (thumbnails only) and never
//! changed; the video is a new file.

pub mod render;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use image::{GrayImage, RgbImage};
use serde::{Deserialize, Serialize};

use crate::ai::embedding::Embedding;
use crate::ai::faces::age::AgeModel;
use crate::ai::faces::align;
use crate::catalog::{AssetId, Catalog, CatalogError, PersonPhoto};
use crate::library::Library;
use crate::render::{Cache, RenderError};

/// What can go wrong.
#[derive(Debug, thiserror::Error)]
pub enum FaceVideoError {
    #[error(transparent)]
    Catalog(#[from] CatalogError),
    #[error(transparent)]
    Render(#[from] RenderError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("the saved picks could not be read: {0}")]
    Json(#[from] serde_json::Error),
    #[error("there is no person with id {0}")]
    NoPerson(i64),
    #[error("no days are included, so there is nothing to make")]
    Nothing,
    #[error("ffmpeg: {0}")]
    Ffmpeg(String),
    #[error("stopped")]
    Cancelled,
}

/// The time each day shows by default, in seconds: one photo a second
/// (the owner found 0.2 s too fast).
pub const DEFAULT_SECONDS: f32 = 1.0;
/// The shortest and longest time a day can show, in seconds.
pub const MIN_SECONDS: f32 = 0.05;
pub const MAX_SECONDS: f32 = 2.0;

/// Days with a choice: only this many of the best photos (before
/// sharpness and light are known) have their thumbnail read.
pub const QUALITY_TOP: usize = 3;

/// How sharp and well lit a face is, each 0–1.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Quality {
    pub sharp: f32,
    pub light: f32,
}

/// Why a photo scored as it did, each part 0–1.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Parts {
    /// 1 if the person is alone in the picture.
    pub alone: f32,
    /// 1 when facing the camera, 0 in profile.
    pub facing: f32,
    /// 1 with the head upright.
    pub upright: f32,
    /// 1 for a big face.
    pub size: f32,
    /// How sure the face finder was.
    pub sure: f32,
    /// From the thumbnail, when read.
    pub quality: Option<Quality>,
}

/// A photo of the person, scored.
#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub photo: PersonPhoto,
    pub parts: Parts,
    pub score: f32,
    /// How old the face looks, in years, for photos with no date, once
    /// [`estimate_ages`] ran with the age model.
    pub age: Option<f32>,
}

impl Scored {
    pub fn asset(&self) -> AssetId {
        self.photo.face.asset_id
    }
}

/// How much each part counts. Alone weighs most: a photo of the person
/// alone wins unless it is much worse in every other way.
const W_ALONE: f32 = 3.0;
const W_FACING: f32 = 1.5;
const W_UPRIGHT: f32 = 0.5;
const W_SIZE: f32 = 1.0;
const W_SURE: f32 = 0.5;
const W_SHARP: f32 = 1.0;
const W_LIGHT: f32 = 0.5;

/// A face this wide in the thumbnail (pixels) is big enough.
const BIG_FACE_PX: f32 = 160.0;

/// The face's landmarks in the pixels of the picture it was found in.
pub fn landmarks_px(p: &PersonPhoto) -> Option<[[f32; 2]; 5]> {
    let w = p.face.picture_width? as f32;
    let h = p.picture_height? as f32;
    Some(p.face.face.landmarks.map(|[x, y]| [x * w, y * h]))
}

/// The parts of a photo's score that need no picture.
pub fn parts(p: &PersonPhoto) -> Parts {
    let alone = if p.others == 0 { 1.0 } else { 0.0 };
    let sure = ((p.face.face.score - 0.8) / 0.2).clamp(0.0, 1.0);
    let size = p
        .face
        .width_px()
        .map_or(0.5, |w| (w / BIG_FACE_PX).clamp(0.0, 1.0));
    let (facing, upright) = match landmarks_px(p) {
        Some(lm) => pose(&lm),
        None => (0.5, 0.5),
    };
    Parts {
        alone,
        facing,
        upright,
        size,
        sure,
        quality: None,
    }
}

/// How much the face looks at the camera and how upright the head is,
/// from its landmarks: the nose half-way between the eyes is facing; the
/// eyes level is upright.
pub fn pose(lm: &[[f32; 2]; 5]) -> (f32, f32) {
    let ([rx, ry], [lx, ly], [nx, ny]) = (lm[0], lm[1], lm[2]);
    let (dx, dy) = (lx - rx, ly - ry);
    let d2 = dx * dx + dy * dy;
    if d2 <= f32::EPSILON {
        return (0.0, 0.0);
    }
    // Where the nose falls along the line between the eyes: 0.5 is
    // straight on, 0 or 1 is turned to a side.
    let t = ((nx - rx) * dx + (ny - ry) * dy) / d2;
    let facing = (1.0 - (t - 0.5).abs() * 2.0 * 1.6).clamp(0.0, 1.0);
    let roll = dy.atan2(dx).abs().to_degrees();
    let upright = (1.0 - roll / 45.0).clamp(0.0, 1.0);
    (facing, upright)
}

/// The score: higher is better.
pub fn score(p: &Parts) -> f32 {
    let (sharp, light) = p.quality.map_or((0.5, 0.5), |q| (q.sharp, q.light));
    W_ALONE * p.alone
        + W_FACING * p.facing
        + W_UPRIGHT * p.upright
        + W_SIZE * p.size
        + W_SURE * p.sure
        + W_SHARP * sharp
        + W_LIGHT * light
}

/// How sharp and well lit a straightened face (from [`align::align`]) is:
/// sharpness from the spread of its edges (variance of the Laplacian),
/// light from how far its brightness is from the middle.
pub fn quality(face: &RgbImage) -> Quality {
    let g: GrayImage = image::imageops::grayscale(face);
    let (w, h) = g.dimensions();
    if w < 3 || h < 3 {
        return Quality {
            sharp: 0.0,
            light: 0.0,
        };
    }
    let px = |x: u32, y: u32| f32::from(g.get_pixel(x, y).0[0]);
    let (mut sum, mut sum2, mut n) = (0.0f64, 0.0f64, 0.0f64);
    let mut luma = 0.0f64;
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let l = 4.0 * px(x, y) - px(x - 1, y) - px(x + 1, y) - px(x, y - 1) - px(x, y + 1);
            sum += f64::from(l);
            sum2 += f64::from(l) * f64::from(l);
            n += 1.0;
            luma += f64::from(px(x, y));
        }
    }
    let var = (sum2 / n - (sum / n).powi(2)).max(0.0);
    let mean = luma / n;
    Quality {
        sharp: (var / 400.0).min(1.0) as f32,
        light: (1.0 - ((mean - 125.0).abs() / 125.0)).clamp(0.0, 1.0) as f32,
    }
}

/// The person's photos, scored, oldest first (photos with no capture day
/// too). Days with a choice have their best few photos' thumbnails
/// read for sharpness and light (`known` keeps what was read, by face id,
/// so asking again is quick). `progress(done, total)` counts those reads.
pub fn photos(
    cat: &mut Catalog,
    cache: &Cache,
    person: i64,
    known: &mut HashMap<i64, Quality>,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Vec<Scored>, FaceVideoError> {
    let rows = cat.read(|tx| tx.faces().person_photos(person))?;
    let mut scored: Vec<Scored> = rows
        .into_iter()
        .map(|photo| {
            let parts = parts(&photo);
            let score = score(&parts);
            Scored {
                photo,
                parts,
                score,
                age: None,
            }
        })
        .collect();

    // Which photos are worth a look at their thumbnail.
    let mut by_day: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, s) in scored.iter().enumerate() {
        if let Some(d) = &s.photo.local_date {
            by_day.entry(d.clone()).or_default().push(i);
        }
    }
    let mut look: Vec<usize> = Vec::new();
    for idx in by_day.values().filter(|v| v.len() > 1) {
        let mut idx = idx.clone();
        idx.sort_by(|a, b| scored[*b].score.total_cmp(&scored[*a].score));
        look.extend(idx.into_iter().take(QUALITY_TOP));
    }
    let total = look.len() as u64;
    for (done, i) in look.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(FaceVideoError::Cancelled);
        }
        progress(done as u64, total);
        let face_id = scored[i].photo.face.id;
        let q = match known.get(&face_id) {
            Some(q) => Some(*q),
            None => {
                let q = read_quality(cat, cache, &scored[i].photo);
                if let Some(q) = q {
                    known.insert(face_id, q);
                }
                q
            }
        };
        scored[i].parts.quality = q;
        scored[i].score = score(&scored[i].parts);
    }
    progress(total, total);
    Ok(scored)
}

/// The face's quality from the photo's thumbnail; `None` if the thumbnail
/// cannot be read (not made yet, say): the photo keeps a middle score.
fn read_quality(cat: &mut Catalog, cache: &Cache, p: &PersonPhoto) -> Option<Quality> {
    let img = crate::ai::analyze::thumbnail(cat, cache, p.face.asset_id).ok()?;
    let rgb = img.to_rgb8();
    // The thumbnail read now may differ in size from the one searched.
    let (w, h) = (rgb.width() as f32, rgb.height() as f32);
    let lm = p.face.face.landmarks.map(|[x, y]| [x * w, y * h]);
    let face = align::align(&rgb, &lm)?;
    Some(quality(&face))
}

/// Estimate how old the face looks in each photo with no date, from its
/// thumbnail, with the age model (ADR-077). `known` keeps what was
/// estimated, by face id. `progress(done, total)` counts the photos. A
/// thumbnail that cannot be read leaves that photo without an age.
pub fn estimate_ages(
    cat: &mut Catalog,
    cache: &Cache,
    scored: &mut [Scored],
    model: &mut AgeModel,
    known: &mut HashMap<i64, f32>,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<(), FaceVideoError> {
    let undated: Vec<usize> = (0..scored.len())
        .filter(|i| scored[*i].photo.local_date.is_none())
        .collect();
    let total = undated.len() as u64;
    for (done, i) in undated.into_iter().enumerate() {
        if cancel.load(Ordering::Relaxed) {
            return Err(FaceVideoError::Cancelled);
        }
        progress(done as u64, total);
        let id = scored[i].photo.face.id;
        let age = match known.get(&id) {
            Some(a) => Some(*a),
            None => {
                let a = read_age(cat, cache, model, &scored[i].photo);
                if let Some(a) = a {
                    known.insert(id, a);
                }
                a
            }
        };
        scored[i].age = age;
    }
    progress(total, total);
    Ok(())
}

fn read_age(
    cat: &mut Catalog,
    cache: &Cache,
    model: &mut AgeModel,
    p: &PersonPhoto,
) -> Option<f32> {
    let img = crate::ai::analyze::thumbnail(cat, cache, p.face.asset_id).ok()?;
    let rgb = img.to_rgb8();
    let (w, h) = (rgb.width() as f32, rgb.height() as f32);
    let f = &p.face.face;
    match model.estimate(&rgb, [f.x * w, f.y * h, f.w * w, f.h * h]) {
        Ok(a) => Some(a),
        Err(e) => {
            tracing::warn!("face video: no age for face {}: {e}", p.face.id);
            None
        }
    }
}

/// The guessed order with ages: photos with an age youngest first (the
/// chain's order between equal ages), after those with none, which keep
/// the chain's order.
pub fn by_age(chain: &[usize], ages: &[Option<f32>]) -> Vec<usize> {
    let mut out = chain.to_vec();
    out.sort_by(|a, b| match (ages[*a], ages[*b]) {
        (Some(x), Some(y)) => x.total_cmp(&y),
        (None, Some(_)) => std::cmp::Ordering::Less,
        (Some(_), None) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });
    out
}

/// What the user changed for one person's video, saved between visits.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Picks {
    /// The person's name, as it was when saved.
    pub person: String,
    /// Days left out (`YYYY-MM-DD`).
    pub removed: BTreeSet<String>,
    /// Days whose photo the user chose, in place of the best one.
    pub chosen: BTreeMap<String, AssetId>,
    /// Only days from and to these (`YYYY-MM-DD`, both included).
    pub from: Option<String>,
    pub to: Option<String>,
    /// How long each day shows, in seconds, once the user set it (else
    /// [`DEFAULT_SECONDS`], so a new default reaches everyone who never
    /// moved the slider).
    pub seconds_per_day: Option<f32>,
    /// A soundtrack, for later: kept, not used yet.
    pub music: Option<PathBuf>,
    /// The photos with no date in the order the user put them (oldest
    /// first); others keep their guessed place.
    pub undated_order: Vec<AssetId>,
}

impl Picks {
    /// The time per day, within the allowed range.
    pub fn seconds(&self) -> f32 {
        match self.seconds_per_day {
            Some(s) if s.is_finite() => s.clamp(MIN_SECONDS, MAX_SECONDS),
            _ => DEFAULT_SECONDS,
        }
    }

    /// Is `date` inside the date range?
    pub fn in_range(&self, date: &str) -> bool {
        self.from.as_deref().is_none_or(|f| date >= f)
            && self.to.as_deref().is_none_or(|t| date <= t)
    }
}

/// Where a person's picks are saved: `recipes/face-videos/<name>.json`,
/// the name made safe for a file and kept apart from look-alikes by a
/// short hash.
pub fn picks_path(lib: &Library, person_name: &str) -> PathBuf {
    let key = crate::catalog::name_key(person_name);
    let safe: String = key
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .take(40)
        .collect();
    let hash = blake3::hash(key.as_bytes()).to_hex();
    lib.recipes_dir()
        .join("face-videos")
        .join(format!("{safe}-{}.json", &hash[..8]))
}

/// The person's saved picks, or none yet.
pub fn load_picks(lib: &Library, person_name: &str) -> Result<Picks, FaceVideoError> {
    read_picks(&picks_path(lib, person_name), person_name)
}

fn read_picks(path: &Path, person_name: &str) -> Result<Picks, FaceVideoError> {
    match std::fs::read(path) {
        Ok(b) => Ok(serde_json::from_slice(&b)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Picks {
            person: person_name.to_owned(),
            ..Picks::default()
        }),
        Err(e) => Err(e.into()),
    }
}

/// Save the person's picks (a temporary file, then renamed over).
pub fn save_picks(lib: &Library, picks: &Picks) -> Result<(), FaceVideoError> {
    let path = picks_path(lib, &picks.person);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(picks)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

/// A photo with no date is a "day" of its own, keyed `undated-<asset>`.
pub const UNDATED_PREFIX: &str = "undated-";

/// The key of the "day" of a photo with no date.
pub fn undated_key(asset: AssetId) -> String {
    format!("{UNDATED_PREFIX}{asset}")
}

/// The photos with no date are ordered from the person's faces on this
/// many of their earliest dated days.
pub const REFERENCE_DAYS: usize = 5;

/// The order of photos with no date, oldest first, from their faces'
/// descriptions (`None`: a face read from another app's sidecar, with no
/// description) and `reference`, the person's faces on their earliest
/// dated days.
///
/// A chain from the reference back in time: the face most like the
/// reference, then the one most like that one, and so on. A face changes
/// little from one step to the next, so each step is likely a little
/// older; the chain is then turned round. Faces with no description can
/// not be placed: they come first, in the order given (by file name).
pub fn guess_order(reference: &[Embedding], faces: &[Option<Embedding>]) -> Vec<usize> {
    let mut lost: Vec<usize> = Vec::new();
    let mut left: Vec<usize> = Vec::new();
    for (i, f) in faces.iter().enumerate() {
        if f.is_some() {
            left.push(i);
        } else {
            lost.push(i);
        }
    }
    let emb = |i: usize| faces[i].as_ref();
    // Start from the reference's average face; with no reference, from
    // the first face with a description.
    let mut cur: Option<Embedding> = mean(reference);
    let mut chain: Vec<usize> = Vec::new();
    while !left.is_empty() {
        let at = match &cur {
            Some(c) => left
                .iter()
                .enumerate()
                .max_by(|(_, a), (_, b)| {
                    let (sa, sb) = (
                        emb(**a).map_or(-1.0, |e| e.cosine(c)),
                        emb(**b).map_or(-1.0, |e| e.cosine(c)),
                    );
                    sa.total_cmp(&sb).then(b.cmp(a))
                })
                .map_or(0, |(k, _)| k),
            None => 0,
        };
        let i = left.remove(at);
        cur = emb(i).cloned();
        chain.push(i);
    }
    chain.reverse();
    lost.extend(chain);
    lost
}

/// The average of unit vectors, made unit length again.
fn mean(v: &[Embedding]) -> Option<Embedding> {
    let first = v.first()?;
    let mut sum = vec![0f32; first.len()];
    let n = sum.len();
    for e in v.iter().filter(|e| e.len() == n) {
        for (s, x) in sum.iter_mut().zip(e.values()) {
            *s += x;
        }
    }
    Embedding::new(sum).ok()
}

/// `order` with the photos in `saved` put in that order, in the places
/// they hold in `order`; the others keep their place.
pub fn apply_saved(order: &[AssetId], saved: &[AssetId]) -> Vec<AssetId> {
    let in_order: BTreeSet<AssetId> = order.iter().copied().collect();
    let mut seen = BTreeSet::new();
    let wanted: Vec<AssetId> = saved
        .iter()
        .copied()
        .filter(|a| in_order.contains(a) && seen.insert(*a))
        .collect();
    let wanted_set: BTreeSet<AssetId> = wanted.iter().copied().collect();
    let mut next = wanted.into_iter();
    order
        .iter()
        .map(|a| {
            if wanted_set.contains(a) {
                next.next().unwrap_or(*a)
            } else {
                *a
            }
        })
        .collect()
}

/// One day of the video.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// `YYYY-MM-DD`, or [`undated_key`] for a photo with no date.
    pub date: String,
    /// A photo with no date (one photo; placed before the dated days).
    pub undated: bool,
    /// Its photos, best first.
    pub photos: Vec<Scored>,
    /// The photo used: the user's choice, else the best.
    pub chosen: usize,
    /// The user chose the photo.
    pub chosen_by_user: bool,
    /// In the video: not removed, and inside the date range.
    pub included: bool,
    /// Removed by the user (a day outside the range is not removed).
    pub removed: bool,
}

impl Day {
    pub fn photo(&self) -> &Scored {
        &self.photos[self.chosen]
    }
}

/// The days, oldest first, with the picks applied: first the photos with
/// no date, one each, in the guessed order with the user's corrections
/// (included unless left out or a From date is set: they are older than
/// any date); then the dated days. A chosen photo that is no longer the
/// person's (unnamed since) falls back to the best.
pub fn days(scored: Vec<Scored>, picks: &Picks) -> Vec<Day> {
    let mut by_day: BTreeMap<String, Vec<Scored>> = BTreeMap::new();
    let mut undated: Vec<Scored> = Vec::new();
    for s in scored {
        match s.photo.local_date.clone() {
            Some(d) => by_day.entry(d).or_default().push(s),
            None => undated.push(s),
        }
    }
    // One "day" per photo with no date (its best face of the person).
    undated.sort_by(|a, b| {
        a.photo
            .name
            .cmp(&b.photo.name)
            .then(b.score.total_cmp(&a.score))
    });
    let mut seen = BTreeSet::new();
    undated.retain(|s| seen.insert(s.asset()));
    let embedding = |s: &Scored| {
        Embedding::from_quantized(&s.photo.face.face.embedding, s.photo.face.face.emb_scale).ok()
    };
    let reference: Vec<Embedding> = by_day
        .values()
        .take(REFERENCE_DAYS)
        .flatten()
        .filter_map(embedding)
        .collect();
    let faces: Vec<Option<Embedding>> = undated.iter().map(embedding).collect();
    let ages: Vec<Option<f32>> = undated.iter().map(|s| s.age).collect();
    let guessed: Vec<AssetId> = by_age(&guess_order(&reference, &faces), &ages)
        .into_iter()
        .map(|i| undated[i].asset())
        .collect();
    let order = apply_saved(&guessed, &picks.undated_order);
    let mut by_asset: HashMap<AssetId, Scored> =
        undated.into_iter().map(|s| (s.asset(), s)).collect();
    let mut out: Vec<Day> = order
        .into_iter()
        .filter_map(|a| by_asset.remove(&a))
        .map(|s| {
            let date = undated_key(s.asset());
            let removed = picks.removed.contains(&date);
            Day {
                included: !removed && picks.from.is_none(),
                removed,
                chosen: 0,
                chosen_by_user: false,
                undated: true,
                date,
                photos: vec![s],
            }
        })
        .collect();
    let dated = by_day.into_iter().map(|(date, mut photos)| {
        photos.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then(a.photo.face.capture_ms.cmp(&b.photo.face.capture_ms))
                .then(a.photo.face.id.cmp(&b.photo.face.id))
        });
        let user = picks
            .chosen
            .get(&date)
            .and_then(|a| photos.iter().position(|p| p.asset() == *a));
        let removed = picks.removed.contains(&date);
        let included = !removed && picks.in_range(&date);
        Day {
            chosen: user.unwrap_or(0),
            chosen_by_user: user.is_some(),
            included,
            removed,
            undated: false,
            date,
            photos,
        }
    });
    out.extend(dated);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::faces::align::TEMPLATE;

    #[test]
    fn a_face_turned_to_the_side_scores_lower() {
        let straight = TEMPLATE;
        let mut turned = TEMPLATE;
        // The nose moved most of the way to one eye.
        turned[2][0] = TEMPLATE[0][0] + 4.0;
        let (f1, u1) = pose(&straight);
        let (f2, _) = pose(&turned);
        assert!(f1 > 0.9, "{f1}");
        assert!(f2 < 0.3, "{f2}");
        assert!(u1 > 0.95, "{u1}");
    }

    #[test]
    fn a_tilted_head_is_less_upright() {
        let tilted = TEMPLATE.map(|[x, y]| [x - y * 0.5, y + x * 0.5]);
        let (_, u) = pose(&tilted);
        assert!(u < 0.5, "{u}");
    }

    #[test]
    fn alone_beats_company_unless_much_worse() {
        let good = Parts {
            alone: 0.0,
            facing: 1.0,
            upright: 1.0,
            size: 1.0,
            sure: 1.0,
            quality: Some(Quality {
                sharp: 1.0,
                light: 1.0,
            }),
        };
        let alone_ok = Parts {
            alone: 1.0,
            facing: 0.7,
            upright: 0.9,
            size: 0.6,
            sure: 0.8,
            quality: Some(Quality {
                sharp: 0.6,
                light: 0.7,
            }),
        };
        assert!(score(&alone_ok) > score(&good));
        let alone_awful = Parts {
            alone: 1.0,
            facing: 0.0,
            upright: 0.0,
            size: 0.1,
            sure: 0.0,
            quality: Some(Quality {
                sharp: 0.0,
                light: 0.0,
            }),
        };
        assert!(score(&alone_awful) < score(&good));
    }

    #[test]
    fn a_sharp_face_is_sharper_than_a_flat_one() {
        let flat = RgbImage::from_pixel(112, 112, image::Rgb([120, 120, 120]));
        let mut edges = flat.clone();
        for y in 0..112 {
            for x in 0..112 {
                if (x / 4 + y / 4) % 2 == 0 {
                    edges.put_pixel(x, y, image::Rgb([230, 230, 230]));
                }
            }
        }
        let (a, b) = (quality(&flat), quality(&edges));
        assert!(a.sharp < 0.01 && b.sharp > 0.5, "{a:?} {b:?}");
        assert!(a.light > 0.9, "{a:?}");
        let dark = quality(&RgbImage::new(112, 112));
        assert!(dark.light < 0.01, "{dark:?}");
    }

    fn unit(v: &[f32]) -> Embedding {
        Embedding::new(v.to_vec()).unwrap()
    }

    #[test]
    fn undated_faces_are_chained_back_from_the_earliest_dated() {
        // A face drifting from (1, 0) towards (0, 1) as it gets older:
        // the reference is the youngest dated face, at (1, 0).
        let at = |t: f32| unit(&[(t * 1.5).cos(), (t * 1.5).sin(), 0.0]);
        let reference = vec![at(0.0)];
        // Given out of order: t = 0.6, 0.2, 1.0, 0.4; and one with no
        // description.
        let faces = vec![
            Some(at(0.6)),
            Some(at(0.2)),
            None,
            Some(at(1.0)),
            Some(at(0.4)),
        ];
        assert_eq!(guess_order(&reference, &faces), vec![2, 3, 0, 4, 1]);
        // No reference: still a chain, from the first face.
        let o = guess_order(&[], &[Some(at(0.0)), Some(at(1.0)), Some(at(0.5))]);
        assert_eq!(o, vec![1, 2, 0]);
        assert!(guess_order(&reference, &[]).is_empty());
    }

    #[test]
    fn the_users_order_wins_and_new_photos_keep_their_guessed_place() {
        let a: Vec<AssetId> = (0..5).map(|_| AssetId::new_random()).collect();
        let guessed = vec![a[0], a[1], a[2], a[3]];
        // The user swapped 1 and 3 earlier; a[4] has gone since.
        let saved = vec![a[3], a[4], a[1]];
        assert_eq!(apply_saved(&guessed, &saved), vec![a[0], a[3], a[2], a[1]]);
        assert_eq!(apply_saved(&guessed, &[]), guessed);
    }

    #[test]
    fn seconds_stay_in_range() {
        let mut p = Picks::default();
        assert_eq!(p.seconds(), DEFAULT_SECONDS);
        p.seconds_per_day = Some(9.0);
        assert_eq!(p.seconds(), MAX_SECONDS);
        p.seconds_per_day = Some(f32::NAN);
        assert_eq!(p.seconds(), DEFAULT_SECONDS);
    }

    #[test]
    fn ages_put_the_youngest_face_first() {
        let chain = [3, 0, 2, 1, 4];
        let ages = [Some(30.0), Some(5.0), None, Some(5.0), Some(12.0)];
        // No age first (chain order), then by age, the chain between equals.
        assert_eq!(by_age(&chain, &ages), vec![2, 3, 1, 4, 0]);
    }
}
