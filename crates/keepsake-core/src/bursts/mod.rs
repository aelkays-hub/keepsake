//! Bursts, and a smooth video of one (ADR-082).
//!
//! - [`find`] finds them by capture time: photos of one camera, each at
//!   most [`GAP_MS`] after the one before. The runs flagged on import
//!   ([`crate::grouping::sequences`]) are per folder and miss many, so they
//!   are not used. A shot kept as RAW and JPEG, or copied, is one photo.
//! - One press of the shutter saved several times (white balance or DRO
//!   bracketing) is one photo too: their times are the same to the
//!   thousandth of a second, or, with whole seconds only, their pictures
//!   are ([`presses`], ADR-102).
//! - [`render`] makes the video. Held steady, [`layers`] moves the subject
//!   and what is behind it apart (by the [`points`] found in both photos),
//!   or [`motion`] bends one photo into the next where that can not be told
//!   and [`steady`] holds it. Otherwise every photo is shown whole.
//!
//! It only reads the catalog. What Duplicates marked as not kept is not
//! looked at: a burst is every photo of it, whatever is hidden from the
//! library, and making a video changes no such choice.

pub mod layers;
pub mod motion;
pub mod points;
pub mod render;
pub mod sound;
pub mod steady;

use std::collections::HashSet;

use crate::ai::embedding::Embedding;
use crate::catalog::{AiAnalysis, AssetId, Catalog, CatalogError, Shot};

/// The most time between two photos of a burst. Many cameras record whole
/// seconds only.
pub const GAP_MS: i64 = 1000;
/// Fewer photos do not make a video.
pub const MIN_PHOTOS: usize = 5;
/// Slower than this is not a burst but one photo after another.
pub const MIN_RATE: f32 = 2.0;
/// No camera takes more photos a second than this in a burst here; more is
/// a sign of wrong times.
const MAX_RATE: f32 = 30.0;

/// Bracketing of white balance or DRO saves a press this many times.
const COPIES: usize = 3;
/// Copies of one press are at least this alike. Measured on 15 such runs of
/// the product owner: 0.9939 at the least.
const COPY_ALIKE: f32 = 0.993;
/// The next press is this many times further off than the copies are from one
/// another (measured: 3 times at the least). In a burst of something that
/// hardly moves, every photo is as alike as the next.
const PRESS_APART: f32 = 2.5;

/// What a burst is mostly of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Aircraft,
    People,
    Other,
}

impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Kind::Aircraft => "aircraft",
            Kind::People => "people",
            Kind::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Burst {
    /// Its photos, in order. The first names the burst.
    pub photos: Vec<Shot>,
    pub kind: Kind,
    /// Photos a second.
    pub rate: f32,
}

impl Burst {
    pub fn id(&self) -> AssetId {
        self.photos[0].id
    }

    /// From one photo to the next, in seconds.
    pub fn interval_s(&self) -> f32 {
        1.0 / self.rate
    }

    /// How long it took, in seconds.
    pub fn seconds(&self) -> f32 {
        (self.photos.len() - 1) as f32 * self.interval_s()
    }
}

/// The bursts of the library, newest first.
pub fn find(cat: &Catalog) -> Result<Vec<Burst>, CatalogError> {
    let mut out = Vec::new();
    for b in group(cat.read(|tx| tx.sequences().shots())?) {
        if !in_threes(&b.photos) {
            out.push(b);
            continue;
        }
        let looks = cat.read(|tx| {
            (b.photos.iter())
                .map(|s| Ok(tx.ai().analysis(s.id)?.and_then(|a| look(&a))))
                .collect::<Result<Vec<_>, CatalogError>>()
        })?;
        if presses(&looks) {
            // The first of each press; often too few a second for a burst.
            let once: Vec<Shot> = b.photos.into_iter().step_by(COPIES).collect();
            out.extend(burst(&once));
        } else {
            out.push(b);
        }
    }
    Ok(out)
}

fn look(a: &AiAnalysis) -> Option<Embedding> {
    Embedding::from_quantized(&a.embedding, a.emb_scale).ok()
}

/// Whole seconds only, and in every one of them three photos, or six…: it
/// may be every press saved three times.
fn in_threes(photos: &[Shot]) -> bool {
    !photos.iter().any(has_ms)
        && photos
            .chunk_by(|a, b| a.time_ms == b.time_ms)
            .all(|s| s.len() % COPIES == 0)
}

/// Are these pictures, one after another, every press three times? `looks`
/// is what On-device AI keeps of each; without it no one can tell.
fn presses(looks: &[Option<Embedding>]) -> bool {
    let (mut within, mut across) = (0.0f32, f32::MAX);
    for (i, w) in looks.windows(2).enumerate() {
        let [Some(a), Some(b)] = w else { return false };
        let off = 1.0 - a.cosine(b);
        if i % COPIES == COPIES - 1 {
            across = across.min(off);
        } else {
            within = within.max(off);
        }
    }
    within <= 1.0 - COPY_ALIKE && across >= within * PRESS_APART && across > 0.0
}

/// The bursts among `shots`, which are in order by camera, time and name.
pub fn group(shots: Vec<Shot>) -> Vec<Burst> {
    let mut out: Vec<Burst> = shots
        .chunk_by(|a, b| a.camera == b.camera && b.time_ms - a.time_ms <= GAP_MS)
        .filter_map(burst)
        .collect();
    out.sort_by_key(|b| std::cmp::Reverse(b.photos[0].time_ms));
    out
}

fn burst(run: &[Shot]) -> Option<Burst> {
    let mut photos = once_each(run);
    photos.dedup_by(|b, a| has_ms(a) && a.time_ms == b.time_ms);
    if photos.len() < MIN_PHOTOS {
        return None;
    }
    let rate = rate(&photos);
    if !(MIN_RATE..=MAX_RATE).contains(&rate) {
        return None;
    }
    let share = |f: fn(&Shot) -> bool| photos.iter().filter(|s| f(s)).count();
    let kind = if share(|s| s.aircraft) * 2 >= photos.len() {
        Kind::Aircraft
    } else if share(|s| s.faces) * 3 >= photos.len() {
        Kind::People
    } else {
        Kind::Other
    };
    Some(Burst { photos, kind, rate })
}

/// The camera wrote the time finer than whole seconds.
fn has_ms(s: &Shot) -> bool {
    s.time_ms % 1000 != 0
}

/// Photos a second. With whole seconds only, the last one is counted whole.
fn rate(photos: &[Shot]) -> f32 {
    let span = (photos[photos.len() - 1].time_ms - photos[0].time_ms) as f32 / 1000.0;
    if photos.iter().any(has_ms) {
        (photos.len() - 1) as f32 / span.max(0.001)
    } else {
        photos.len() as f32 / (span + 1.0)
    }
}

/// The file name without its extension, in small letters.
fn stem(s: &Shot) -> String {
    let n = s.name.to_lowercase();
    n.rsplit_once('.').map_or(n.clone(), |(a, _)| a.to_owned())
}

/// Are these names of one shot: the same (RAW and JPEG, a copy in another
/// folder), or one with something added (`DSC01234-2`, `DSC01234_edit`)?
fn same_shot(a: &str, b: &str) -> bool {
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    !short.is_empty()
        && long
            .strip_prefix(short)
            .is_some_and(|rest| !rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// Each shot once, in order. Of a shot's files the RAW is taken: its JPEG
/// is often an edited copy, cropped or in other colours, which would jump
/// in the video. Else the one with the plainest name.
fn once_each(run: &[Shot]) -> Vec<Shot> {
    let mut out: Vec<Shot> = Vec::new();
    for s in run {
        let name = stem(s);
        let twin = out
            .iter_mut()
            .rev()
            .take_while(|o| s.time_ms - o.time_ms < GAP_MS)
            .find(|o| s.time_ms / 1000 == o.time_ms / 1000 && same_shot(&stem(o), &name));
        match twin {
            Some(o) => {
                if (s.raw, std::cmp::Reverse(name.len()))
                    > (o.raw, std::cmp::Reverse(stem(o).len()))
                {
                    // It keeps the time by which it is in order.
                    let time_ms = o.time_ms;
                    *o = Shot {
                        time_ms,
                        ..s.clone()
                    };
                }
            }
            None => out.push(s.clone()),
        }
    }
    out
}

/// The photos of `b` for its video, without those `left_out`; each at its
/// own time, or, with whole seconds only, evenly spaced. Time runs on over
/// a gap.
pub fn inputs(b: &Burst, left_out: &HashSet<AssetId>) -> Vec<render::Input> {
    let exact = b.photos.iter().any(has_ms);
    b.photos
        .iter()
        .enumerate()
        .filter(|(_, s)| !left_out.contains(&s.id))
        .map(|(place, s)| render::Input {
            asset: s.id,
            at_ms: if exact {
                s.time_ms - b.photos[0].time_ms
            } else {
                (place as f32 * b.interval_s() * 1000.0).round() as i64
            },
        })
        .collect()
}

/// The same photos the other way round, for a video in reverse: the last one
/// first, the time between them as it was.
pub fn reversed(inputs: &[render::Input]) -> Vec<render::Input> {
    let end = inputs.last().map_or(0, |i| i.at_ms);
    (inputs.iter().rev())
        .map(|i| render::Input {
            at_ms: end - i.at_ms,
            ..*i
        })
        .collect()
}

/// Several bursts for one video in reverse: the whole of it the other way
/// round, the last burst first and each from its last photo to its first.
pub fn all_reversed(bursts: &[Vec<render::Input>]) -> Vec<Vec<render::Input>> {
    bursts.iter().rev().map(|b| reversed(b)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot(name: &str, time_ms: i64) -> Shot {
        Shot {
            id: AssetId::new_random(),
            time_ms,
            date: None,
            camera: Some("ILCE-7M4".into()),
            name: name.into(),
            raw: name.ends_with("ARW"),
            aircraft: false,
            faces: false,
        }
    }

    fn names(b: &Burst) -> Vec<&str> {
        b.photos.iter().map(|s| s.name.as_str()).collect()
    }

    /// `n` photos, `per` a second, whole seconds only.
    fn run(from: usize, n: usize, per: usize, start_s: i64) -> Vec<Shot> {
        (0..n)
            .map(|i| {
                shot(
                    &format!("DSC{:05}.ARW", from + i),
                    (start_s + (i / per) as i64) * 1000,
                )
            })
            .collect()
    }

    #[test]
    fn photos_close_in_time_are_a_burst_and_a_pause_ends_it() {
        let mut all = run(1, 9, 3, 100);
        all.extend(run(10, 8, 4, 110));
        // One a second is not a burst; four photos are too few.
        all.extend(run(20, 9, 1, 200));
        all.extend(run(40, 4, 4, 300));
        let b = group(all);
        assert_eq!(b.len(), 2, "{b:?}");
        assert_eq!(b[0].photos.len(), 8, "the newest first");
        assert_eq!(b[1].photos.len(), 9);
        assert!((b[1].rate - 3.0).abs() < 0.01, "{}", b[1].rate);
        assert!((b[1].seconds() - 8.0 / 3.0).abs() < 0.01);
    }

    #[test]
    fn exact_times_give_the_exact_rate() {
        let all: Vec<Shot> = (0..11)
            .map(|i| shot(&format!("A{i:04}.JPG"), 100 * i + 7))
            .collect();
        assert!((group(all)[0].rate - 10.0).abs() < 0.01);
    }

    #[test]
    fn a_shot_kept_as_raw_and_jpeg_or_copied_is_one_photo() {
        let mut all = Vec::new();
        for i in 0..6 {
            let t = 1000 * (i / 3);
            for ext in [".ARW", ".JPG", "-2.jpg", ".ARW"] {
                all.push(shot(&format!("DSC0{i}{ext}"), t));
            }
        }
        all.sort_by(|a, b| (a.time_ms, &a.name).cmp(&(b.time_ms, &b.name)));
        let b = group(all);
        assert_eq!(b.len(), 1);
        assert_eq!(
            names(&b[0]),
            [
                "DSC00.ARW",
                "DSC01.ARW",
                "DSC02.ARW",
                "DSC03.ARW",
                "DSC04.ARW",
                "DSC05.ARW"
            ]
        );
        // Numbers that start alike are two shots.
        assert!(!same_shot("dsc1", "dsc10"));
        assert!(same_shot("dsc1", "dsc1_edit"));
    }

    /// The owner's A7402874–A7402888: DRO bracketing, three files a press,
    /// a press about every second.
    #[test]
    fn one_press_saved_three_times_is_one_photo() {
        let files = |gap_ms: i64| -> Vec<Shot> {
            (0..18i64)
                .map(|i| shot(&format!("A740{:04}.ARW", 2874 + i), 14 + i / 3 * gap_ms))
                .collect()
        };
        assert!(group(files(917)).is_empty(), "a photo a second is no burst");
        let b = group(files(370));
        assert_eq!(b[0].photos.len(), 6);
        assert!((b[0].rate - 2.7).abs() < 0.01, "{}", b[0].rate);
        assert_eq!(names(&b[0])[1], "A7402877.ARW");
    }

    /// A picture `off` (1 − cosine) from the one along the first axis.
    fn seen(off: f32) -> Option<Embedding> {
        let c = 1.0 - off;
        Some(Embedding::new(vec![c, (1.0 - c * c).max(0.0).sqrt()]).unwrap())
    }

    /// The owner's A7_08743 (DRO bracketing, whole seconds): the video stood
    /// still, then jumped.
    #[test]
    fn copies_of_a_press_are_told_by_their_pictures() {
        let looks = |off: &[f32]| off.iter().map(|o| seen(*o)).collect::<Vec<_>>();
        let copies = [0.0, 0.0, 0.0, 0.02, 0.02, 0.02, 0.1, 0.1, 0.1];
        assert!(presses(&looks(&copies)));
        // A plane that moves from photo to photo.
        assert!(!presses(&looks(&[0.0, 0.01, 0.03, 0.06, 0.1, 0.15])));
        // Something that hardly moves: every photo as alike as the next.
        assert!(!presses(&looks(&[0.0, 1e-4, 4e-4, 9e-4, 16e-4, 25e-4])));
        assert!(!presses(&looks(&[0.0; 6])));
        // One not looked at yet.
        let mut some = looks(&copies);
        some[4] = None;
        assert!(!presses(&some));

        assert!(in_threes(&run(1, 12, 3, 100)) && in_threes(&run(1, 12, 6, 100)));
        assert!(!in_threes(&run(1, 12, 4, 100)) && !in_threes(&run(1, 11, 3, 100)));
        let mut exact = run(1, 12, 3, 100);
        exact[2].time_ms += 14;
        assert!(!in_threes(&exact));
    }

    #[test]
    fn two_cameras_at_once_are_two_bursts() {
        let mut all = run(1, 6, 3, 100);
        let mut other = run(50, 6, 3, 100);
        other.iter_mut().for_each(|s| s.camera = Some("LG".into()));
        all.extend(other);
        assert_eq!(group(all).len(), 2);
    }

    #[test]
    fn a_burst_is_of_what_most_of_it_shows() {
        let kind = |aircraft: usize, faces: usize| {
            let mut v = run(1, 6, 3, 100);
            v.iter_mut().take(aircraft).for_each(|s| s.aircraft = true);
            v.iter_mut().take(faces).for_each(|s| s.faces = true);
            group(v)[0].kind
        };
        assert_eq!(kind(3, 2), Kind::Aircraft);
        assert_eq!(kind(2, 2), Kind::People);
        assert_eq!(kind(0, 1), Kind::Other);
    }

    #[test]
    fn photos_left_out_keep_the_time_of_the_rest() {
        let b = &group(run(1, 6, 3, 100))[0];
        let out = HashSet::from([b.photos[2].id]);
        let at: Vec<i64> = inputs(b, &out).iter().map(|i| i.at_ms).collect();
        assert_eq!(at, [0, 333, 1000, 1333, 1667]);
        // In reverse the last is first, and the gap is where it was.
        let back = reversed(&inputs(b, &out));
        let at: Vec<i64> = back.iter().map(|i| i.at_ms).collect();
        assert_eq!(at, [0, 334, 667, 1334, 1667]);
        assert_eq!(back[0].asset, b.photos[5].id);
        assert_eq!(reversed(&back), inputs(b, &out));
        // Several in one video: the last burst comes first, reversed too.
        let two = [inputs(b, &out), inputs(b, &HashSet::new())[..3].to_vec()];
        let all = all_reversed(&two);
        assert_eq!(all, [reversed(&two[1]), reversed(&two[0])]);
        assert_eq!(all[0][0].asset, b.photos[2].id);
        assert_eq!(all_reversed(&all), two);
        // Exact times are used as they are.
        let all: Vec<Shot> = [7, 207, 407, 1007, 1207, 1407]
            .iter()
            .enumerate()
            .map(|(i, t)| shot(&format!("A{i}.JPG"), *t))
            .collect();
        let at: Vec<i64> = inputs(&group(all)[0], &HashSet::new())
            .iter()
            .map(|i| i.at_ms)
            .collect();
        assert_eq!(at, [0, 200, 400, 1000, 1200, 1400]);
    }
}
