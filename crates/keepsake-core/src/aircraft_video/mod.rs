//! Aircraft videos (ADR-090): one aircraft over the years, or every
//! aircraft of an airline, of a type, or of a type in an airline.
//!
//! - [`AircraftReportRepo::photos_of`](crate::catalog::AircraftReportRepo)
//!   reads the photos, by their keywords.
//! - [`groups`] puts them together: one picture of each aircraft, of each
//!   aircraft each year, or each day ([`Per`]).
//! - [`candidates`] of each are looked at ([`look`]): where the aircraft is
//!   (the aircraft finder that Read aircraft installs), whether it is whole
//!   and seen from the side, sharp, big, well lit and alone. The best
//!   [`score`] is its picture until the user chooses another ([`Picks`],
//!   saved in the library's recipes folder).
//! - [`render`] makes the video; [`captions`] writes under each picture
//!   which aircraft it is and when.
//!
//! Only thumbnails are read to choose. Originals are never changed; the
//! video is a new file.

pub mod captions;
#[cfg(target_os = "macos")]
mod core_text;
pub mod render;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use image::{DynamicImage, RgbImage};
use serde::{Deserialize, Serialize};

use crate::ai::aircraft::install::PLANES;
use crate::ai::aircraft::ocr::resize;
use crate::ai::aircraft::planes::{Plane, PlaneFinder};
use crate::ai::analyze::thumbnail;
use crate::ai::model::installed_runtime;
use crate::ai::AiError;
use crate::catalog::{AircraftOf, AircraftPhoto, AssetId, Catalog};
use crate::face_video::{self, FaceVideoError as Error};
use crate::library::Library;
use crate::render::Cache;

/// How long each picture shows at first, in seconds.
pub const DEFAULT_SECONDS: f32 = 1.5;
/// The shortest and longest a picture can show.
pub const MIN_SECONDS: f32 = 0.2;
pub const MAX_SECONDS: f32 = 5.0;
/// This many photos of a group are looked at to find the best.
pub const LOOKED_AT: usize = 6;

/// What there is one picture of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Per {
    Aircraft,
    Year,
    Day,
}

impl Per {
    pub fn key(self) -> &'static str {
        match self {
            Per::Aircraft => "aircraft",
            Per::Year => "year",
            Per::Day => "day",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        [Per::Aircraft, Per::Year, Per::Day]
            .into_iter()
            .find(|p| p.key() == key)
    }
}

/// How sharp and well lit the aircraft is, and where it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// The aircraft's box, 0–1 of the picture: left, top, width, height.
    /// `None`: none was found.
    pub plane: Option<[f32; 4]>,
    /// The picture's width over its height.
    pub shape: f32,
    /// How sure the finder was.
    pub sure: f32,
    /// No other aircraft nearly as big.
    pub alone: bool,
    /// 0–1 each.
    pub sharp: f32,
    pub light: f32,
}

/// Finds the aircraft in a picture, surest first.
pub type Finder<'a> = dyn FnMut(&DynamicImage) -> Result<Vec<Plane>, AiError> + 'a;

/// The aircraft finder is on this computer (Read aircraft downloads it).
pub fn finder_installed() -> bool {
    PLANES.find().is_some()
}

/// That finder, loaded when first used; `gpu`: on the graphics card if it
/// works.
pub fn installed_finder(gpu: bool) -> Box<Finder<'static>> {
    let mut loaded: Option<PlaneFinder> = None;
    Box::new(move |img| {
        if loaded.is_none() {
            let model = PLANES.require()?;
            loaded = Some(PlaneFinder::load(&model, &installed_runtime()?, gpu)?);
        }
        match loaded.as_mut() {
            Some(f) => f.find(img),
            None => Ok(Vec::new()),
        }
    })
}

/// The aircraft is measured this wide, so that a big sharp one is told from
/// a big soft one.
const MEASURED: u32 = 400;
/// Another aircraft this big, of the main one, is in the way.
const OTHER: f32 = 0.25;
/// This near the edge of the picture (0–1), the aircraft is cut off.
const EDGE: f32 = 0.006;

/// Look at a picture: its aircraft is the biggest one that is sure.
pub fn look(img: &DynamicImage, find: &mut Finder) -> Result<Look, AiError> {
    let rgb = img.to_rgb8();
    let (w, h) = (rgb.width().max(1), rgb.height().max(1));
    let planes = find(img)?;
    let area = |p: &Plane| p.w * p.h;
    let main = planes
        .iter()
        .max_by(|a, b| (area(a) * a.score).total_cmp(&(area(b) * b.score)));
    let shape = w as f32 / h as f32;
    let Some(p) = main else {
        let (sharp, light) = measured(&rgb)?;
        return Ok(Look {
            plane: None,
            shape,
            sure: 0.0,
            alone: false,
            sharp,
            light,
        });
    };
    let alone = !planes.iter().any(|o| o != p && area(o) > area(p) * OTHER);
    let [x, y, bw, bh] = p.grown(0.0, w, h);
    let cut = image::imageops::crop_imm(&rgb, x, y, bw.max(1), bh.max(1)).to_image();
    let (sharp, light) = measured(&cut)?;
    let (fw, fh) = (w as f32, h as f32);
    Ok(Look {
        plane: Some([x as f32 / fw, y as f32 / fh, bw as f32 / fw, bh as f32 / fh]),
        shape,
        sure: p.score,
        alone,
        sharp,
        light,
    })
}

/// How sharp (the spread of its edges) and well lit `img` is, 0–1 each.
fn measured(img: &RgbImage) -> Result<(f32, f32), AiError> {
    let small;
    let img = if img.width() > MEASURED {
        let h = (u64::from(img.height()) * u64::from(MEASURED) / u64::from(img.width())).max(1);
        small = resize(img, MEASURED, h as u32)?;
        &small
    } else {
        img
    };
    let g = image::imageops::grayscale(img);
    let (w, h) = g.dimensions();
    if w < 3 || h < 3 {
        return Ok((0.0, 0.0));
    }
    let px = |x: u32, y: u32| f64::from(g.get_pixel(x, y).0[0]);
    let (mut sum, mut sum2, mut light, mut n) = (0.0, 0.0, 0.0, 0.0);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let l = 4.0 * px(x, y) - px(x - 1, y) - px(x + 1, y) - px(x, y - 1) - px(x, y + 1);
            sum += l;
            sum2 += l * l;
            light += px(x, y);
            n += 1.0;
        }
    }
    let spread = (sum2 / n - (sum / n) * (sum / n)).max(0.0);
    // Aircraft are mostly pale, so the middle is a little above half.
    let light = 1.0 - ((light / n - 140.0).abs() / 140.0).min(1.0);
    Ok(((spread / (spread + 600.0)) as f32, light as f32))
}

/// How good a picture of the aircraft it is; higher is better. The user's
/// stars count more than anything but an aircraft cut off.
pub fn score(l: &Look, rating: u8) -> f32 {
    let stars = f32::from(rating.min(5)) / 5.0 * 3.0;
    let Some([x, y, w, h]) = l.plane else {
        return stars + 0.5 * l.sharp + 0.25 * l.light;
    };
    let whole = x > EDGE && y > EDGE && x + w < 1.0 - EDGE && y + h < 1.0 - EDGE;
    // From the side an airliner is three or four times as long as high,
    // from the front about as high as wide.
    let long = w * l.shape / h.max(f32::EPSILON);
    let side = ((long - 1.2) / 1.8).clamp(0.0, 1.0);
    let size = (w / 0.6).max(h / 0.6).clamp(0.0, 1.0);
    let yes = |b: bool| if b { 1.0 } else { 0.0 };
    stars
        + 3.0 * yes(whole)
        + 1.5 * side
        + 1.5 * l.sharp
        + 1.0 * yes(l.alone)
        + 1.0 * size
        + 0.75 * l.light
        + 0.5 * l.sure
}

/// The photos of one picture of the video.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    /// `C-FTJP`, `C-FTJP 2019` or `C-FTJP 2019-05-06`.
    pub key: String,
    /// In the order they were taken; a shot kept as RAW and JPEG, or in two
    /// folders, is there once.
    pub photos: Vec<AircraftPhoto>,
}

/// The photos put together, `per` aircraft, year or day.
pub fn groups(photos: &[AircraftPhoto], per: Per) -> Vec<Group> {
    let mut by: BTreeMap<String, Group> = BTreeMap::new();
    let mut seen: HashSet<(String, i64)> = HashSet::new();
    for p in photos {
        let stem = p.name.rsplit_once('.').map_or(p.name.as_str(), |n| n.0);
        if !p.name.is_empty() && !seen.insert((stem.to_uppercase(), p.time_ms)) {
            continue;
        }
        let when = match per {
            Per::Aircraft => "",
            Per::Year => p.day.get(..4).unwrap_or(&p.day),
            Per::Day => &p.day,
        };
        let key = format!("{} {when}", p.registration).trim().to_owned();
        by.entry(key.clone())
            .or_insert_with(|| Group {
                key,
                photos: Vec::new(),
            })
            .photos
            .push(p.clone());
    }
    by.into_values().collect()
}

/// The photos of a group worth a look: those with the most stars if any has
/// some, spread evenly over the time they were taken in, as photos seconds
/// apart are much alike.
pub fn candidates(g: &Group) -> Vec<&AircraftPhoto> {
    let most = g.photos.iter().map(|p| p.rating).max().unwrap_or(0);
    let of: Vec<&AircraftPhoto> = g.photos.iter().filter(|p| p.rating == most).collect();
    if of.len() <= LOOKED_AT {
        return of;
    }
    (0..LOOKED_AT)
        .filter_map(|i| of.get(i * (of.len() - 1) / (LOOKED_AT - 1)).copied())
        .collect()
}

/// What was seen in photos, kept while the app is open.
pub type Looks = HashMap<AssetId, Look>;

/// Look at `photos` not in `known` yet, from their thumbnails. One without
/// a thumbnail is passed over. `progress(done, total)` after each.
pub fn look_at(
    cat: &mut Catalog,
    cache: &Cache,
    photos: &[AssetId],
    find: &mut Finder,
    known: &mut Looks,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<(), Error> {
    let new: Vec<AssetId> = photos
        .iter()
        .filter(|a| !known.contains_key(a))
        .copied()
        .collect();
    let total = new.len() as u64;
    for (i, asset) in new.into_iter().enumerate() {
        progress(i as u64, total);
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        match thumbnail(cat, cache, asset).and_then(|img| look(&img, find)) {
            Ok(l) => {
                known.insert(asset, l);
            }
            Err(e) => tracing::debug!(asset = %asset.0, "aircraft video: not looked at: {e}"),
        }
    }
    progress(total, total);
    Ok(())
}

/// What the user changed for one video.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Picks {
    pub of: AircraftOf,
    /// `None`: one a day of one aircraft, else one of each aircraft.
    pub per: Option<Per>,
    /// By registration, instead of by date.
    pub by_registration: bool,
    /// The groups in the user's order, once they dragged one.
    pub order: Vec<String>,
    /// Groups left out.
    pub removed: BTreeSet<String>,
    /// Photos chosen by the user, by group.
    pub chosen: BTreeMap<String, AssetId>,
    pub seconds: Option<f32>,
    /// Without the line saying which aircraft it is.
    pub no_captions: bool,
}

impl Picks {
    pub fn per(&self) -> Per {
        self.per.unwrap_or(if self.of.registration.is_some() {
            Per::Day
        } else {
            Per::Aircraft
        })
    }

    pub fn seconds(&self) -> f32 {
        match self.seconds {
            Some(s) if s.is_finite() => s.clamp(MIN_SECONDS, MAX_SECONDS),
            _ => DEFAULT_SECONDS,
        }
    }
}

/// `Air Canada Boeing 777-300ER`, or `C-FTJP`: for headings, the file name
/// and where the picks are saved.
pub fn title(of: &AircraftOf) -> String {
    [&of.registration, &of.airline, &of.aircraft_type]
        .into_iter()
        .flatten()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(" ")
}

/// `recipes/aircraft-videos/<name>-<hash>.json`.
pub fn picks_path(lib: &Library, of: &AircraftOf) -> PathBuf {
    let safe: String = title(of)
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .take(40)
        .collect();
    let all = format!(
        "{:?}|{:?}|{:?}",
        of.registration, of.airline, of.aircraft_type
    );
    let hash = blake3::hash(all.as_bytes()).to_hex();
    lib.recipes_dir()
        .join("aircraft-videos")
        .join(format!("{safe}-{}.json", &hash[..8]))
}

/// The saved picks, or none yet.
pub fn load_picks(lib: &Library, of: &AircraftOf) -> Result<Picks, Error> {
    match std::fs::read(picks_path(lib, of)) {
        Ok(b) => Ok(Picks {
            of: of.clone(),
            ..serde_json::from_slice(&b)?
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Picks {
            of: of.clone(),
            ..Picks::default()
        }),
        Err(e) => Err(e.into()),
    }
}

/// Save the picks (a temporary file, then renamed over).
pub fn save_picks(lib: &Library, picks: &Picks) -> Result<(), Error> {
    let path = picks_path(lib, &picks.of);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(picks)?)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

/// One picture of the video.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown {
    pub key: String,
    pub photo: AircraftPhoto,
    pub look: Option<Look>,
    /// How many photos there are to choose from.
    pub photos: usize,
    pub by_user: bool,
    pub removed: bool,
}

/// The best photo of a group: by [`score`]; the first of them while none
/// was looked at.
fn best_of<'a>(g: &'a Group, known: &Looks) -> Option<&'a AircraftPhoto> {
    g.photos
        .iter()
        .filter_map(|p| Some((score(known.get(&p.asset)?, p.rating), p)))
        // The first of equals, so that it does not change by itself.
        .reduce(|a, b| if b.0 > a.0 { b } else { a })
        .map(|(_, p)| p)
        .or_else(|| candidates(g).first().copied())
}

/// The pictures in the video's order, those left out among them.
pub fn shown(groups: &[Group], picks: &Picks, known: &Looks) -> Vec<Shown> {
    let mut out: Vec<Shown> = groups
        .iter()
        .filter_map(|g| {
            let chosen = picks
                .chosen
                .get(&g.key)
                .and_then(|a| g.photos.iter().find(|p| p.asset == *a));
            let photo = chosen.or_else(|| best_of(g, known))?;
            Some(Shown {
                key: g.key.clone(),
                photo: photo.clone(),
                look: known.get(&photo.asset).copied(),
                photos: g.photos.len(),
                by_user: chosen.is_some(),
                removed: picks.removed.contains(&g.key),
            })
        })
        .collect();
    if picks.by_registration {
        // Aircraft of one type together.
        out.sort_by(|a, b| {
            let k = |s: &Shown| {
                let p = &s.photo;
                (
                    p.aircraft_type.is_none(),
                    p.aircraft_type.clone(),
                    p.registration.clone(),
                    p.time_ms,
                )
            };
            k(a).cmp(&k(b))
        });
    } else {
        out.sort_by(|a, b| (a.photo.time_ms, &a.key).cmp(&(b.photo.time_ms, &b.key)));
    }
    in_order(out, &picks.order)
}

/// `all` with those the user put in order in that order. One not in it
/// (photographed since) goes after the one it follows by itself.
fn in_order(all: Vec<Shown>, order: &[String]) -> Vec<Shown> {
    if order.is_empty() {
        return all;
    }
    let natural: Vec<String> = all.iter().map(|s| s.key.clone()).collect();
    let mut by: HashMap<String, Shown> = all.into_iter().map(|s| (s.key.clone(), s)).collect();
    let mut keys: Vec<String> = Vec::with_capacity(natural.len());
    let mut placed: HashSet<&String> = HashSet::new();
    for k in order {
        if by.contains_key(k) && placed.insert(k) {
            keys.push(k.clone());
        }
    }
    for (i, k) in natural.iter().enumerate() {
        if placed.contains(k) {
            continue;
        }
        let at = i
            .checked_sub(1)
            .and_then(|b| keys.iter().position(|x| *x == natural[b]))
            .map_or(0, |b| b + 1);
        keys.insert(at, k.clone());
    }
    keys.iter().filter_map(|k| by.remove(k)).collect()
}

/// How long a video of `pictures` is, in seconds.
pub fn length_s(pictures: usize, seconds: f32) -> f32 {
    face_video::render::length_s(pictures, seconds)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    fn photo(reg: &str, day: &str, time: i64, name: &str) -> AircraftPhoto {
        AircraftPhoto {
            asset: AssetId::new_random(),
            registration: reg.into(),
            airline: Some("KLM".into()),
            aircraft_type: Some(if reg.ends_with('A') { "B" } else { "A" }.into()),
            day: day.into(),
            time_ms: time,
            name: name.into(),
            rating: 0,
        }
    }

    fn seen(plane: [f32; 4]) -> Look {
        Look {
            plane: Some(plane),
            shape: 1.5,
            sure: 0.9,
            alone: true,
            sharp: 0.5,
            light: 0.8,
        }
    }

    #[test]
    fn a_whole_plane_from_the_side_is_best() {
        let side = score(&seen([0.1, 0.4, 0.8, 0.3]), 0);
        assert!(side > score(&seen([0.0, 0.4, 0.8, 0.3]), 0), "cut off");
        assert!(
            side > score(&seen([0.3, 0.2, 0.4, 0.6]), 0),
            "from the front"
        );
        assert!(side > score(&seen([0.4, 0.4, 0.2, 0.075]), 0), "far away");
        let soft = Look {
            sharp: 0.1,
            ..seen([0.1, 0.4, 0.8, 0.3])
        };
        assert!(side > score(&soft, 0));
        assert!(score(&soft, 5) > side, "the user's stars count more");
        let none = Look {
            plane: None,
            ..seen([0.0; 4])
        };
        assert!(score(&none, 0) < score(&seen([0.0, 0.0, 1.0, 1.0]), 0));
    }

    #[test]
    fn the_biggest_plane_is_looked_at() {
        let img = RgbImage::from_fn(300, 200, |x, _| {
            Rgb(if x < 100 && x % 4 < 2 {
                [250; 3]
            } else {
                [120; 3]
            })
        });
        let plane = |x: f32, w: f32, score| Plane {
            x,
            y: 50.0,
            w,
            h: 60.0,
            score,
        };
        let mut two = |_: &DynamicImage| Ok(vec![plane(200.0, 60.0, 0.9), plane(3.0, 90.0, 0.8)]);
        let img = DynamicImage::ImageRgb8(img);
        let l = look(&img, &mut two).unwrap();
        assert_eq!(l.plane, Some([0.01, 0.25, 0.3, 0.3]));
        assert!(!l.alone && l.sharp > 0.5, "{l:?}");
        let mut plain = |_: &DynamicImage| Ok(vec![plane(200.0, 60.0, 0.9)]);
        let l = look(&img, &mut plain).unwrap();
        assert!(l.alone && l.sharp < 0.01, "{l:?}");
        let mut none = |_: &DynamicImage| Ok(vec![]);
        assert_eq!(look(&img, &mut none).unwrap().plane, None);
    }

    #[test]
    fn one_picture_per_aircraft_year_or_day() {
        let p = [
            photo("PH-BFA", "2019-05-06", 1, "a.ARW"),
            photo("PH-BFA", "2019-05-06", 1, "A.JPG"),
            photo("PH-BFA", "2019-08-01", 2, "b.ARW"),
            photo("PH-BFB", "2020-01-01", 3, "c.ARW"),
        ];
        let keys = |per| {
            groups(&p, per)
                .into_iter()
                .map(|g| (g.key, g.photos.len()))
                .collect::<Vec<_>>()
        };
        let k = |s: &str, n: usize| (s.to_owned(), n);
        assert_eq!(keys(Per::Aircraft), [k("PH-BFA", 2), k("PH-BFB", 1)]);
        assert_eq!(keys(Per::Year), [k("PH-BFA 2019", 2), k("PH-BFB 2020", 1)]);
        assert_eq!(keys(Per::Day).len(), 3);
    }

    #[test]
    fn photos_far_apart_are_looked_at_and_stars_first() {
        let mut g = Group {
            key: "x".into(),
            photos: (0..100)
                .map(|i| photo("x", "2019-05-06", i, &format!("{i}.ARW")))
                .collect(),
        };
        let times = |g: &Group| candidates(g).iter().map(|p| p.time_ms).collect::<Vec<_>>();
        assert_eq!(times(&g), [0, 19, 39, 59, 79, 99]);
        g.photos[7].rating = 4;
        assert_eq!(times(&g), [7]);
    }

    #[test]
    fn the_users_choices_and_order_are_kept() {
        let p = [
            photo("PH-BFC", "2019-05-06", 1, "a"),
            photo("PH-BFA", "2019-05-07", 2, "b"),
            photo("PH-BFA", "2019-05-07", 3, "c"),
            photo("PH-BFB", "2020-01-01", 4, "d"),
        ];
        let g = groups(&p, Per::Aircraft);
        let mut known = Looks::new();
        known.insert(p[1].asset, seen([0.0, 0.4, 0.8, 0.3]));
        known.insert(p[2].asset, seen([0.1, 0.4, 0.8, 0.3]));
        let mut picks = Picks::default();
        let keys = |picks: &Picks| {
            let v = shown(&g, picks, &known);
            v.into_iter().map(|s| s.key).collect::<Vec<_>>()
        };
        assert_eq!(keys(&picks), ["PH-BFC", "PH-BFA", "PH-BFB"]);
        assert_eq!(shown(&g, &picks, &known)[1].photo.name, "c", "the best");
        picks.by_registration = true;
        assert_eq!(keys(&picks), ["PH-BFB", "PH-BFC", "PH-BFA"], "by type");
        picks.by_registration = false;
        // Another photo; one left out; dragged, before PH-BFA was there.
        picks.chosen.insert("PH-BFA".into(), p[1].asset);
        picks.removed.insert("PH-BFB".into());
        picks.order = vec!["PH-BFB".into(), "gone".into(), "PH-BFC".into()];
        assert_eq!(keys(&picks), ["PH-BFB", "PH-BFC", "PH-BFA"]);
        let v = shown(&g, &picks, &known);
        assert!(v[0].removed && v[2].by_user && v[2].photo.name == "b");
    }

    #[test]
    fn one_aircraft_is_shown_by_day_and_others_once() {
        let mut p = Picks::default();
        assert_eq!(p.per(), Per::Aircraft);
        p.of.registration = Some("PH-BFA".into());
        assert_eq!(p.per(), Per::Day);
        p.seconds = Some(99.0);
        assert_eq!(p.seconds(), MAX_SECONDS);
        for per in [Per::Aircraft, Per::Year, Per::Day] {
            assert_eq!(Per::from_key(per.key()), Some(per));
        }
    }
}
