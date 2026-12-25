//! Bursts, and a smooth video of one (ADR-082).
//!
//! - [`find`] finds them by capture time: photos of one camera, each at
//!   most [`GAP_MS`] after the one before. The runs flagged on import
//!   ([`crate::grouping::sequences`]) are per folder and miss many, so they
//!   are not used. A shot kept as RAW and JPEG, or copied, is one photo.
//! - [`motion`] makes the pictures in between; [`render`] the video, whole
//!   photos, nothing cropped.
//!
//! It only reads the catalog. What Duplicates marked as not kept is not
//! looked at: a burst is every photo of it, whatever is hidden from the
//! library, and making a video changes no such choice.

pub mod motion;
pub mod render;

use std::collections::HashSet;

use crate::catalog::{AssetId, Catalog, CatalogError, Shot};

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
    Ok(group(cat.read(|tx| tx.sequences().shots())?))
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
    let photos = once_each(run);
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

/// Photos a second. With whole seconds only, the last one is counted whole.
fn rate(photos: &[Shot]) -> f32 {
    let span = (photos[photos.len() - 1].time_ms - photos[0].time_ms) as f32 / 1000.0;
    let exact = photos.iter().any(|s| s.time_ms % 1000 != 0);
    if exact {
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

/// The photos of `b` for its video, without those `left_out`; each with its
/// place in the burst, so that time runs on over a gap.
pub fn inputs(b: &Burst, left_out: &HashSet<AssetId>) -> Vec<render::Input> {
    b.photos
        .iter()
        .enumerate()
        .filter(|(_, s)| !left_out.contains(&s.id))
        .map(|(place, s)| render::Input {
            asset: s.id,
            place: place as u32,
        })
        .collect()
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
        let places: Vec<u32> = inputs(b, &out).iter().map(|i| i.place).collect();
        assert_eq!(places, [0, 1, 3, 4, 5]);
    }
}
