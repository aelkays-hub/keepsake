//! The face video (ADR-077): one photo of a person for each day they were
//! photographed, oldest to newest, lined up on their eyes, as a video of
//! how they changed.
//!
//! - [`photos`] reads the person's confirmed faces and scores each photo
//!   ([`score`]): alone in the picture first, then facing the camera,
//!   sharp and well lit, and big. Sharpness and light are read from the
//!   thumbnail ([`look`]), only where a day has a choice.
//! - [`days`] groups the scored photos by capture day and applies the
//!   user's [`Picks`]: days removed, another photo chosen, a date range.
//!   Photos with no date are offered apart (copies of one picture once):
//!   only those the user drags into the film strip go in the video, in
//!   the strip's order, before the first dated day.
//! - [`plan`] offers two other videos of the person: one photo a year, or
//!   the days of one year. There a date the user typed for a photo counts.
//!   In each, photos nearly as good as the best are used where the pose is
//!   closer to that of the pictures beside them ([`like`]).
//! - [`Picks`] are saved per person in the library's recipes folder, so
//!   they are there next time. They hold only the user's changes: new
//!   photos of the person appear by themselves.
//! - [`render`] makes the video, each picture's light evened out
//!   ([`light`]).
//!
//! Originals are never read for scoring (thumbnails only) and never
//! changed; the video is a new file.

pub mod light;
pub mod like;
pub mod look;
pub mod plan;
pub mod render;
pub mod small;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use image::{GrayImage, RgbImage};
use serde::{Deserialize, Serialize};

use crate::ai::dhash;
use crate::ai::faces::strangers::Strangers;
use crate::catalog::{AssetId, Catalog, CatalogError, PersonPhoto, OTHER_FACE_SHARE};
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
    #[error("no sound could be read from {0}")]
    NoSound(String),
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
pub const QUALITY_TOP: usize = 6;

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
    /// How much the face must be enlarged for an HD video, about, when known:
    /// above [`look::SOFT`] it looks soft there.
    pub enlarge: Option<f32>,
}

impl Parts {
    /// The face is so small in the photo that it looks soft in the video.
    pub fn soft(&self) -> bool {
        self.enlarge.is_some_and(|e| e > look::SOFT)
    }
}

/// A photo of the person, scored.
#[derive(Debug, Clone, PartialEq)]
pub struct Scored {
    pub photo: PersonPhoto,
    pub parts: Parts,
    pub score: f32,
    /// What the whole picture looks like, for photos with no date, to
    /// find copies of one picture ([`same_picture`]).
    pub look: Option<Look>,
}

/// What a whole picture looks like: its difference hash (stored by the
/// AI analysis, or made from the thumbnail) and, if analysed, its image
/// embedding.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    pub dhash: Option<u64>,
    pub image: Option<(Vec<i8>, f32)>,
}

/// Image embeddings of copies of one photo with no date: this alike.
const COPY_COSINE: f32 = 0.93;

/// Two photos are copies of one picture: the same at a glance (difference
/// hashes [`dhash::NEAR`] bits apart or closer: copies, resized or
/// re-saved), or, when both were analysed, image embeddings at least
/// [`COPY_COSINE`] alike (cropped or edited copies).
pub fn same_picture(a: &Look, b: &Look) -> bool {
    if let (Some(x), Some(y)) = (a.dhash, b.dhash) {
        if dhash::distance(x, y) <= dhash::NEAR {
            return true;
        }
    }
    match (&a.image, &b.image) {
        (Some((x, xs)), Some((y, ys))) if x.len() == y.len() && !x.is_empty() => {
            let dot: i32 = x
                .iter()
                .zip(y)
                .map(|(&p, &q)| i32::from(p) * i32::from(q))
                .sum();
            dot as f32 * xs * ys >= COPY_COSINE
        }
        _ => false,
    }
}

/// The look of `asset`: from its AI analysis if it has one, else the
/// difference hash of its thumbnail; empty if neither can be read.
fn read_look(cat: &mut Catalog, cache: &Cache, asset: AssetId) -> Look {
    if let Ok(Some(a)) = cat.read(|tx| tx.ai().analysis(asset)) {
        return Look {
            dhash: Some(a.dhash),
            image: Some((a.embedding, a.emb_scale)),
        };
    }
    let dhash = crate::ai::analyze::thumbnail(cat, cache, asset)
        .ok()
        .and_then(|img| dhash::dhash(&img).ok());
    Look { dhash, image: None }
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
/// What a face enlarged three times or more loses.
const W_SOFT: f32 = 1.0;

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
        enlarge: None,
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
        - W_SOFT
            * p.enlarge
                .map_or(0.0, |e| ((e - look::SOFT) / look::SOFT).clamp(0.0, 1.0))
}

/// How sharp and well lit a straightened face (from [`look::close_up`]) is:
/// sharpness from the spread of its edges (variance of the Laplacian, of
/// the picture made a little softer, so that the grain of a dark photo is
/// not taken for detail), light from how far its brightness is from the
/// middle.
pub fn quality(face: &RgbImage) -> Quality {
    let g: GrayImage = image::imageops::grayscale(face);
    let (w, h) = g.dimensions();
    if w < 3 || h < 3 {
        return Quality {
            sharp: 0.0,
            light: 0.0,
        };
    }
    let g = image::imageops::blur(&g, GRAIN);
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
        sharp: (var / SHARP).sqrt().min(1.0) as f32,
        light: (1.0 - ((mean - 125.0).abs() / 125.0)).clamp(0.0, 1.0) as f32,
    }
}

/// How much softer the face is made before its edges are measured.
const GRAIN: f32 = 1.0;
/// The spread of the edges of a sharp face.
const SHARP: f64 = 60.0;

/// The person's photos, scored, oldest first (photos with no capture day
/// too). Days with a choice have their best few photos' thumbnails
/// read for sharpness and light (`known` keeps what was read, by face id,
/// so asking again is quick). `strangers`: hidden faces that are people.
/// `progress(done, total)` counts those reads.
pub fn photos(
    cat: &mut Catalog,
    cache: &Cache,
    person: i64,
    strangers: &Strangers,
    known: &mut HashMap<i64, Quality>,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Vec<Scored>, FaceVideoError> {
    let mut rows = cat.read(|tx| tx.faces().person_photos(person))?;
    // Someone the user does not know is still beside the person.
    for p in &mut rows {
        let photo = p.face.asset_id;
        if strangers.photos.contains_key(&photo.to_string()) {
            let least = p.face.face.w * OTHER_FACE_SHARE as f32;
            let faces = cat.read(|tx| tx.faces().for_asset(photo))?;
            p.others += faces
                .iter()
                .filter(|f| strangers.is(f) && f.face.w >= least)
                .count() as u32;
        }
    }
    let mut scored: Vec<Scored> = rows
        .into_iter()
        .map(|photo| {
            let parts = parts(&photo);
            let score = score(&parts);
            Scored {
                photo,
                parts,
                score,
                look: None,
            }
        })
        .collect();
    // Photos with no date: what each looks like, to show copies once.
    for s in scored.iter_mut().filter(|s| s.photo.local_date.is_none()) {
        if cancel.load(Ordering::Relaxed) {
            return Err(FaceVideoError::Cancelled);
        }
        s.look = Some(read_look(cat, cache, s.asset()));
    }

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
    // For a photo a year, the best of each month too.
    let mut by_month: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, s) in scored.iter().enumerate() {
        if let Some(m) = s.photo.local_date.as_deref().and_then(|d| d.get(..7)) {
            by_month.entry(m).or_default().push(i);
        }
    }
    for mut idx in by_month.into_values().filter(|v| v.len() > 1) {
        idx.sort_by(|a, b| scored[*b].score.total_cmp(&scored[*a].score));
        look.extend(idx.into_iter().take(QUALITY_TOP));
    }
    look.sort_unstable();
    look.dedup();
    // A day's only photo: is the face big enough?
    let alone: Vec<usize> = by_day
        .values()
        .filter(|v| v.len() == 1)
        .flatten()
        .copied()
        .chain((0..scored.len()).filter(|&i| scored[i].photo.local_date.is_none()))
        .filter(|i| look.binary_search(i).is_err())
        .collect();
    let seen = look::look(cat, cache, &scored, &look, &alone, known, progress, cancel)?;
    if cancel.load(Ordering::Relaxed) {
        return Err(FaceVideoError::Cancelled);
    }
    for (i, seen) in seen {
        let s = &mut scored[i];
        s.parts.quality = seen.quality;
        s.parts.enlarge = seen.enlarge;
        s.score = score(&s.parts);
    }
    Ok(scored)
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
    /// The film strip: the photos with no date the user put in the
    /// video, in their order (oldest first). The others are left out.
    pub undated_order: Vec<AssetId>,
    /// The dated days in the user's order, once they dragged one (empty:
    /// date order). A day not in it (new since) goes in by its date. A
    /// photo with no date they put in between is there by its
    /// [`undated_key`].
    pub day_order: Vec<String>,
    /// Use every photo of the person, not only those in which they are
    /// the primary face (ADR-078), which is the default.
    pub all_photos: bool,
    /// Which video: a photo a day, a photo a year, or one year's days.
    pub mode: plan::Mode,
    /// The year of [`plan::Mode::Year`] (none, or one with no photos: the
    /// last one there is).
    pub year: Option<i32>,
    /// The time of year (month 1–12) [`plan::Mode::Years`] looks in first
    /// (none: the one most years have).
    pub month: Option<u32>,
    /// Each photo in its own light, not evened out ([`light`]).
    pub own_light: bool,
    /// Every photo fills the frame, also one enlarged so much that it is a
    /// blur ([`small`]).
    pub fill: bool,
}

impl Picks {
    /// The time per day, within the allowed range.
    pub fn seconds(&self) -> f32 {
        match self.seconds_per_day {
            Some(s) if s.is_finite() => s.clamp(MIN_SECONDS, MAX_SECONDS),
            _ => DEFAULT_SECONDS,
        }
    }

    /// The photos with no date put in between the dated days, in order.
    pub fn between(&self) -> impl Iterator<Item = AssetId> + '_ {
        self.day_order.iter().filter_map(|k| undated_asset(k))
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

/// The person is called `to` now (ADR-097): their saved picks go with them,
/// unless `to` has some already.
pub fn move_picks(lib: &Library, from: &str, to: &str) -> Result<(), FaceVideoError> {
    let old = picks_path(lib, from);
    if !old.exists() || picks_path(lib, to).exists() {
        return Ok(());
    }
    let mut picks = read_picks(&old, from)?;
    picks.person = to.to_owned();
    save_picks(lib, &picks)?;
    std::fs::remove_file(&old)?;
    Ok(())
}

/// A photo with no date is a "day" of its own, keyed `undated-<asset>`.
pub const UNDATED_PREFIX: &str = "undated-";

/// The key of the "day" of a photo with no date.
pub fn undated_key(asset: AssetId) -> String {
    format!("{UNDATED_PREFIX}{asset}")
}

/// The photo an [`undated_key`] is of.
fn undated_asset(key: &str) -> Option<AssetId> {
    key.strip_prefix(UNDATED_PREFIX)?.parse().ok()
}

/// Copies of one picture among `photos` (in file-name order): groups of
/// indexes, each in order, the groups in the order of their first.
pub fn copies(photos: &[Scored]) -> Vec<Vec<usize>> {
    let n = photos.len();
    let mut root: Vec<usize> = (0..n).collect();
    fn find(root: &mut [usize], mut i: usize) -> usize {
        while root[i] != i {
            root[i] = root[root[i]];
            i = root[i];
        }
        i
    }
    for i in 0..n {
        for j in (i + 1)..n {
            let (Some(a), Some(b)) = (&photos[i].look, &photos[j].look) else {
                continue;
            };
            if same_picture(a, b) {
                let (ri, rj) = (find(&mut root, i), find(&mut root, j));
                if ri != rj {
                    root[ri.max(rj)] = ri.min(rj);
                }
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..n {
        let r = find(&mut root, i);
        groups.entry(r).or_default().push(i);
    }
    groups.into_values().collect()
}

/// One day of the video.
#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// `YYYY-MM-DD`, or [`undated_key`] for a photo with no date.
    pub date: String,
    /// A photo with no date (one picture, its copies as its photos).
    pub undated: bool,
    /// A photo with no date the user put in the film strip: only those
    /// go in the video, in the strip's order, before the dated days.
    pub placed: bool,
    /// A photo with no date the user put in between the dated days
    /// ([`Picks::day_order`]): in the video there.
    pub between: bool,
    /// What to call it, when not by its date (a year, a typed month, or the
    /// date typed for a photo with no date).
    pub label: Option<String>,
    /// Its photos, best first.
    pub photos: Vec<Scored>,
    /// The photo used: the user's choice, else the best, or one nearly as
    /// good whose pose is more like the pictures beside it ([`like`]).
    pub chosen: usize,
    /// Only the first this many may be used without the user: for a photo a
    /// year, those of the same time of year.
    pub eligible: usize,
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

/// The photos the video may use: those in which the person is the primary
/// face (`primary`), unless the picks ask for all of them. What the user
/// picked by hand stays: a photo chosen for its day, or one with no date
/// put in the film strip or between the days. Also returns how many dated days that leaves without a photo.
pub fn usable(
    scored: Vec<Scored>,
    primary: &HashSet<AssetId>,
    picks: &Picks,
) -> (Vec<Scored>, usize) {
    if picks.all_photos {
        return (scored, 0);
    }
    let dates = |v: &[Scored]| -> usize {
        v.iter()
            .filter_map(|s| s.photo.local_date.as_deref())
            .collect::<HashSet<_>>()
            .len()
    };
    let all = dates(&scored);
    let kept: Vec<Scored> = scored
        .into_iter()
        .filter(|s| {
            let a = s.asset();
            if picks.mode != plan::Mode::Days {
                return primary.contains(&a) || picks.chosen.values().any(|c| *c == a);
            }
            primary.contains(&a)
                || match &s.photo.local_date {
                    Some(d) => picks.chosen.get(d) == Some(&a),
                    None => picks.undated_order.contains(&a) || picks.between().any(|b| b == a),
                }
        })
        .collect();
    let left = if picks.mode == plan::Mode::Days {
        all - dates(&kept)
    } else {
        0
    };
    (kept, left)
}

/// The days, oldest first, with the picks applied: first the photos with
/// no date: those in the film strip in its order (included unless a From
/// date is set: they are older than any date), then the others by file
/// name (not included); then the dated days, with the photos with no date
/// the user put in between them. A chosen photo that is no longer the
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
    // One "day" per picture with no date (its best face of the person);
    // copies of one picture are one "day", keyed by the copy first by file
    // name, with the copies as its photos, best first.
    undated.sort_by(|a, b| {
        a.photo
            .name
            .cmp(&b.photo.name)
            .then(b.score.total_cmp(&a.score))
    });
    let mut seen = BTreeSet::new();
    undated.retain(|s| seen.insert(s.asset()));
    let groups = copies(&undated);
    // By file name until the user drags them into order (the owner orders
    // them: no guess). A saved photo may be any copy of its picture.
    let key_of: HashMap<AssetId, AssetId> = groups
        .iter()
        .flat_map(|g| {
            g.iter()
                .map(|&i| (undated[i].asset(), undated[g[0]].asset()))
        })
        .collect();
    // The film strip (the user's order; a photo may be named by any copy),
    // then the rest by file name, not in the video.
    let by_name: Vec<AssetId> = groups.iter().map(|g| undated[g[0]].asset()).collect();
    let mut strip: Vec<AssetId> = Vec::new();
    for a in picks.undated_order.iter().filter_map(|a| key_of.get(a)) {
        if !strip.contains(a) {
            strip.push(*a);
        }
    }
    let placed: BTreeSet<AssetId> = strip.iter().copied().collect();
    let order: Vec<AssetId> = strip
        .iter()
        .copied()
        .chain(by_name.into_iter().filter(|a| !placed.contains(a)))
        .collect();
    let mut slots: Vec<Option<Scored>> = undated.into_iter().map(Some).collect();
    let mut by_key: HashMap<AssetId, Vec<Scored>> = groups
        .iter()
        .map(|g| {
            let mut photos: Vec<Scored> = g.iter().filter_map(|&i| slots[i].take()).collect();
            photos.sort_by(|a, b| {
                b.score
                    .total_cmp(&a.score)
                    .then(a.photo.name.cmp(&b.photo.name))
            });
            let key = key_of
                .get(&photos[0].asset())
                .copied()
                .unwrap_or(photos[0].asset());
            (key, photos)
        })
        .collect();
    let mut out: Vec<Day> = order
        .into_iter()
        .filter_map(|a| by_key.remove(&a).map(|p| (a, p)))
        .map(|(key, photos)| {
            let date = undated_key(key);
            let user = picks
                .chosen
                .get(&date)
                .and_then(|a| photos.iter().position(|p| p.asset() == *a));
            let in_strip = placed.contains(&key);
            Day {
                included: in_strip && picks.from.is_none(),
                removed: false,
                chosen: user.unwrap_or(0),
                chosen_by_user: user.is_some(),
                undated: true,
                placed: in_strip,
                between: false,
                label: None,
                eligible: photos.len(),
                date,
                photos,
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
            placed: false,
            between: false,
            label: None,
            eligible: photos.len(),
            date,
            photos,
        }
    });
    let mut dated: Vec<Day> = dated.collect();
    // Photos with no date put in between the days (any copy may be named);
    // one in the film strip stays there.
    let order: Vec<String> = picks
        .day_order
        .iter()
        .map(|k| {
            undated_asset(k)
                .and_then(|a| key_of.get(&a))
                .map_or_else(|| k.clone(), |a| undated_key(*a))
        })
        .collect();
    if !dated.is_empty() {
        let named: HashSet<&str> = order.iter().map(String::as_str).collect();
        let (between, rest): (Vec<Day>, Vec<Day>) = out
            .into_iter()
            .partition(|d| !d.placed && named.contains(d.date.as_str()));
        out = rest;
        dated.extend(between.into_iter().map(|d| Day { between: true, ..d }));
    }
    let mut dated = in_user_order(dated, &order);
    // Such a photo is in the video when the dated day before it (the first
    // one, for those before it) is inside the range.
    let mut day = dated.iter().find(|d| !d.undated).map(|d| d.date.clone());
    for d in &mut dated {
        if d.undated {
            d.included = day.as_deref().is_some_and(|x| picks.in_range(x));
        } else {
            day = Some(d.date.clone());
        }
    }
    out.extend(dated);
    out
}

/// The dated `days` (in date order) in the user's `order`: the days it
/// names first, as it has them, each other day put in just after the last
/// of them that is earlier than it (else first).
fn in_user_order(days: Vec<Day>, order: &[String]) -> Vec<Day> {
    if order.is_empty() {
        return days;
    }
    let mut by_date: HashMap<String, Day> = HashMap::new();
    let mut rest: Vec<Day> = Vec::new();
    let named: BTreeSet<&str> = order.iter().map(String::as_str).collect();
    for d in days {
        if named.contains(d.date.as_str()) {
            by_date.insert(d.date.clone(), d);
        } else {
            rest.push(d);
        }
    }
    let mut out: Vec<Day> = order.iter().filter_map(|k| by_date.remove(k)).collect();
    for d in rest {
        let at = out
            .iter()
            .rposition(|o| o.date < d.date)
            .map_or(0, |i| i + 1);
        out.insert(at, d);
    }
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
            enlarge: None,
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
            enlarge: None,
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
            enlarge: None,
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
    fn copies_are_alike_at_a_glance_or_by_their_embeddings() {
        let at = |d: u64| Look {
            dhash: Some(d),
            image: None,
        };
        assert!(same_picture(&at(0b1111), &at(0b1111_0011)), "2 bits apart");
        assert!(!same_picture(&at(0), &at(u64::MAX)));
        assert!(
            !same_picture(&Look::default(), &Look::default()),
            "nothing to go by"
        );
        let img = |v: Vec<i8>| Look {
            dhash: Some(0),
            image: Some((v, 0.01)),
        };
        let mut far = img(vec![100, 0, 0]);
        far.dhash = Some(u64::MAX);
        let mut near = img(vec![99, 10, 0]);
        near.dhash = Some(u64::MAX >> 32);
        assert!(same_picture(&far, &near), "cropped: the embeddings agree");
        near.image = Some((vec![0, 100, 0], 0.01));
        assert!(!same_picture(&far, &near));
    }

    #[test]
    fn dated_days_keep_the_users_order_and_new_days_go_in_by_date() {
        let day = |d: &str| Day {
            date: d.to_string(),
            photos: Vec::new(),
            chosen: 0,
            chosen_by_user: false,
            included: true,
            removed: false,
            undated: false,
            placed: false,
            between: false,
            label: None,
            eligible: 1,
        };
        let dates = |v: Vec<Day>| v.into_iter().map(|d| d.date).collect::<Vec<_>>();
        let all = || {
            ["2020-01-01", "2020-02-01", "2020-03-01", "2020-04-01"]
                .map(day)
                .to_vec()
        };
        // No order: date order.
        assert_eq!(dates(in_user_order(all(), &[])), dates(all()));
        // The user's order; 2020-02-01 (not in it) goes before the first
        // later day; a day gone since is skipped.
        let order = ["2020-03-01", "2020-01-01", "2019-05-05", "2020-04-01"].map(String::from);
        assert_eq!(
            dates(in_user_order(all(), &order)),
            ["2020-03-01", "2020-01-01", "2020-02-01", "2020-04-01"]
        );
    }
}
