//! How old a face looks (ADR-081), in broad bands: only for sorting the
//! photos with no date, younger to older.
//!
//! The image model Keepsake already has looks at the face cut out of the
//! thumbnail, and scores it against phrases for 12 ages (`ages.tsv`). On
//! 616 dated faces of 22 of the product owner's people, of two photos of a
//! person in different bands the later photo was in the later band about
//! three times in four; within a band the order means little. The user can
//! put a photo in another band.
//!
//! Results and the user's corrections are in the library's
//! `recipes/face-ages.json`, by photo; nothing is written to a photo, its
//! sidecar or the catalog.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;

use image::{imageops, DynamicImage, RgbImage};
use serde::{Deserialize, Serialize};

use super::primary::{FaceBox, SAME_BOX};
use crate::ai::labels::{LabelSet, LOGIT_SCALE};
use crate::ai::{AiError, Embedding};
use crate::catalog::{AssetId, NewFace};
use crate::library::Library;

const TSV: &str = include_str!("ages.tsv");
const VECTORS: &[u8] = include_bytes!("ages-siglip2-b16-224.bin");

/// The square cut out, as a share of the face box's longer side.
const CROP: f32 = 1.6;

static SAVING: Mutex<()> = Mutex::new(());

/// The bands, youngest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Band {
    Baby,
    Child,
    Teenager,
    YoungAdult,
    Adult,
    OlderAdult,
}

impl Band {
    pub const ALL: [Band; 6] = [
        Band::Baby,
        Band::Child,
        Band::Teenager,
        Band::YoungAdult,
        Band::Adult,
        Band::OlderAdult,
    ];

    /// The band an estimate in years is in.
    pub fn of(years: f32) -> Self {
        match years {
            y if y < 3.0 => Band::Baby,
            y if y < 12.0 => Band::Child,
            y if y < 20.0 => Band::Teenager,
            y if y < 35.0 => Band::YoungAdult,
            y if y < 55.0 => Band::Adult,
            _ => Band::OlderAdult,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Band::Baby => "baby",
            Band::Child => "child",
            Band::Teenager => "teenager",
            Band::YoungAdult => "youngAdult",
            Band::Adult => "adult",
            Band::OlderAdult => "olderAdult",
        }
    }

    pub fn parse(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.key() == key)
    }

    pub fn label(self) -> &'static str {
        match self {
            Band::Baby => "Baby or toddler",
            Band::Child => "Child",
            Band::Teenager => "Teenager",
            Band::YoungAdult => "Young adult",
            Band::Adult => "Adult",
            Band::OlderAdult => "Older adult",
        }
    }
}

/// Estimates an age from a face's image embedding.
pub struct AgeScale {
    ages: Vec<(f32, Embedding)>,
}

impl AgeScale {
    pub fn new() -> Result<Self, AiError> {
        let set = LabelSet::from_parts(TSV, VECTORS)?;
        let mut ages = Vec::new();
        for l in set.labels() {
            let years = l
                .name
                .parse()
                .map_err(|_| AiError::Labels(format!("{}: not an age", l.name)))?;
            let mut sum = vec![0f32; l.vector().len()];
            for v in &l.vectors {
                for (s, x) in sum.iter_mut().zip(v.values()) {
                    *s += x;
                }
            }
            ages.push((years, Embedding::new(sum)?));
        }
        Ok(Self { ages })
    }

    /// The age in years: the 12 ages weighted by how well each fits.
    pub fn years(&self, face: &Embedding) -> f32 {
        let fit: Vec<f32> = self
            .ages
            .iter()
            .map(|(_, v)| LOGIT_SCALE * face.cosine(v))
            .collect();
        let max = fit.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let (mut sum, mut years) = (0.0, 0.0);
        for (f, (y, _)) in fit.iter().zip(&self.ages) {
            let w = (f - max).exp();
            sum += w;
            years += w * y;
        }
        years / sum
    }

    /// An age's own vector (tests).
    pub fn example(&self, years: f32) -> Option<&Embedding> {
        self.ages.iter().find(|a| a.0 == years).map(|a| &a.1)
    }
}

/// The square around a face, black outside the picture.
pub fn crop(img: &DynamicImage, f: &NewFace) -> DynamicImage {
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let (w, h) = (f.w * iw, f.h * ih);
    let side = (w.max(h) * CROP).max(1.0);
    let left = (f.x * iw + w / 2.0 - side / 2.0).round() as i64;
    let top = (f.y * ih + h / 2.0 - side / 2.0).round() as i64;
    let n = side.round().max(1.0) as u32;
    let (x0, y0) = (left.max(0), top.max(0));
    let x1 = (left + i64::from(n)).min(i64::from(img.width()));
    let y1 = (top + i64::from(n)).min(i64::from(img.height()));
    let mut out = RgbImage::new(n, n);
    if x1 > x0 && y1 > y0 {
        let part = img
            .crop_imm(x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32)
            .to_rgb8();
        imageops::replace(&mut out, &part, x0 - left, y0 - top);
    }
    DynamicImage::ImageRgb8(out)
}

/// What is known of the primary face's age in a photo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Looks {
    /// The face it is of.
    pub face: FaceBox,
    /// The estimate, in years.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years: Option<f32>,
    /// The band the user put it in, which wins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moved: Option<Band>,
}

/// The ages known, by photo id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Ages {
    #[serde(default)]
    pub photos: BTreeMap<String, Looks>,
}

fn file_err(e: impl std::fmt::Display) -> AiError {
    AiError::Image(format!("face-ages.json: {e}"))
}

impl Ages {
    fn path(lib: &Library) -> PathBuf {
        lib.recipes_dir().join("face-ages.json")
    }

    /// The saved ages, or none yet.
    pub fn load(lib: &Library) -> Result<Self, AiError> {
        match std::fs::read(Self::path(lib)) {
            Ok(b) => serde_json::from_slice(&b).map_err(file_err),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(file_err(e)),
        }
    }

    /// Change the saved ages, one change at a time (the search and the
    /// user can both be at it), through a temporary file.
    pub fn change(lib: &Library, f: impl FnOnce(&mut Self)) -> Result<(), AiError> {
        let _one = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        let mut all = Self::load(lib)?;
        f(&mut all);
        let path = Self::path(lib);
        std::fs::create_dir_all(lib.recipes_dir()).map_err(file_err)?;
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_vec_pretty(&all).map_err(file_err)?;
        std::fs::write(&tmp, json).map_err(file_err)?;
        std::fs::rename(&tmp, &path).map_err(file_err)
    }

    /// Forget them all (Delete all face data).
    pub fn delete(lib: &Library) -> Result<(), AiError> {
        let _one = SAVING.lock().unwrap_or_else(|e| e.into_inner());
        match std::fs::remove_file(Self::path(lib)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(file_err(e)),
            _ => Ok(()),
        }
    }

    /// What is known of `face`'s age in `photo`: nothing when it was of
    /// another face.
    pub fn of(&self, photo: AssetId, face: &NewFace) -> Option<&Looks> {
        self.photos
            .get(&photo.to_string())
            .filter(|l| l.face.overlap(face) >= SAME_BOX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phrases_match_their_vectors_and_order_the_ages() {
        let s = AgeScale::new().unwrap();
        assert_eq!(s.ages.len(), 12);
        let at = |y: f32| s.years(s.example(y).unwrap());
        assert!(at(1.0) < at(16.0) && at(16.0) < at(40.0) && at(40.0) < at(80.0));
        assert_eq!(Band::of(at(1.0)), Band::Baby);
        assert_eq!(Band::of(at(80.0)), Band::OlderAdult);
    }

    #[test]
    fn a_band_is_found_by_its_key() {
        for b in Band::ALL {
            assert_eq!(Band::parse(b.key()), Some(b));
            assert_eq!(serde_json::to_value(b).unwrap(), b.key());
        }
        assert_eq!(Band::parse("old"), None);
    }

    #[test]
    fn the_cut_is_square_and_black_outside_the_picture() {
        let img =
            DynamicImage::ImageRgb8(RgbImage::from_pixel(400, 200, image::Rgb([200, 200, 200])));
        let f = NewFace {
            x: 0.0,
            y: 0.25,
            w: 0.25,
            h: 0.5,
            landmarks: [[0.1, 0.5]; 5],
            score: 0.9,
            embedding: vec![1],
            emb_scale: 1.0,
        };
        let c = crop(&img, &f).to_rgb8();
        assert_eq!(c.dimensions(), (160, 160));
        assert_eq!(c.get_pixel(5, 80).0, [0; 3]);
        assert_eq!(c.get_pixel(80, 80).0, [200; 3]);
    }
}
