//! How old a face looks, on this computer (ADR-077): tinylens
//! `age-classifier-base` (Apache-2.0; trained on FairFace, CC BY 4.0, and
//! Open Images faces, CC BY 2.0). It gives the odds of 9 age bands; the
//! estimate is their weighted middle ([`expected_age`]), used only to put
//! a person's photos with no date in order, youngest face first.

use std::path::Path;

use image::{imageops, RgbImage};
use ort::session::Session;
use ort::value::Tensor;

use super::install;
use crate::ai::model::{installed_runtime, open_session, ort_err};
use crate::ai::AiError;

/// The model's input side, in pixels.
pub const INPUT: u32 = 224;

/// The square crop's side, as a share of the face box's longer side (as
/// the model's own demo crops).
pub const CROP: f32 = 1.6;

/// The middle of each band, in years: 0–2, 3–9, 10–19, … 60–69, 70+.
pub const BAND_MIDDLES: [f32; 9] = [1.0, 6.0, 15.0, 25.0, 35.0, 45.0, 55.0, 65.0, 75.0];

const MEAN: [f32; 3] = [0.485, 0.456, 0.406];
const STD: [f32; 3] = [0.229, 0.224, 0.225];

/// The loaded age model.
pub struct AgeModel {
    session: Session,
}

impl std::fmt::Debug for AgeModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgeModel").finish()
    }
}

impl AgeModel {
    /// Load the model at `model` with ONNX Runtime from `runtime`, on the
    /// CPU (a few faces at a time; not worth the graphics card).
    pub fn load(model: &Path, runtime: &Path) -> Result<Self, AiError> {
        let (session, _) = open_session(model, runtime, false)?;
        Ok(Self { session })
    }

    /// Load the installed model ([`install::AGE`]) and runtime.
    pub fn load_installed() -> Result<Self, AiError> {
        Self::load(&install::AGE.require()?, &installed_runtime()?)
    }

    /// The face's estimated age in years. `face` is its box in `img`'s
    /// pixels: `[x, y, w, h]`.
    pub fn estimate(&mut self, img: &RgbImage, face: [f32; 4]) -> Result<f32, AiError> {
        let crop = crop(img, face);
        let s = INPUT as usize;
        let input = Tensor::from_array(([1usize, 3, s, s], preprocess(&crop))).map_err(ort_err)?;
        let outputs = self
            .session
            .run(ort::inputs!["pixel_values" => input])
            .map_err(ort_err)?;
        let out = outputs
            .get("logits")
            .ok_or_else(|| AiError::Inference("the age model has no logits".into()))?;
        let (_, logits) = out.try_extract_tensor::<f32>().map_err(ort_err)?;
        expected_age(logits)
            .ok_or_else(|| AiError::Inference("the age model gave no answer".into()))
    }
}

/// The square around the face, [`CROP`] times its longer side, black
/// outside the picture, at [`INPUT`] pixels.
pub fn crop(img: &RgbImage, [x, y, w, h]: [f32; 4]) -> RgbImage {
    let side = (w.max(h) * CROP).max(1.0);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let (left, top) = (
        (cx - side / 2.0).round() as i64,
        (cy - side / 2.0).round() as i64,
    );
    let n = side.round().max(1.0) as u32;
    let mut sq = RgbImage::new(n, n);
    let (iw, ih) = (i64::from(img.width()), i64::from(img.height()));
    for sy in 0..n {
        let py = top + i64::from(sy);
        if py < 0 || py >= ih {
            continue;
        }
        for sx in 0..n {
            let px = left + i64::from(sx);
            if px < 0 || px >= iw {
                continue;
            }
            sq.put_pixel(sx, sy, *img.get_pixel(px as u32, py as u32));
        }
    }
    imageops::resize(&sq, INPUT, INPUT, imageops::FilterType::CatmullRom)
}

/// The model's input: CHW floats, 3 × 224 × 224, ImageNet normalised.
pub fn preprocess(img: &RgbImage) -> Vec<f32> {
    let (w, h) = img.dimensions();
    let plane = (w * h) as usize;
    let mut out = vec![0f32; plane * 3];
    for (i, p) in img.pixels().enumerate() {
        for c in 0..3 {
            out[c * plane + i] = (f32::from(p.0[c]) / 255.0 - MEAN[c]) / STD[c];
        }
    }
    out
}

/// The age the band odds point to: each band's middle weighted by its
/// softmax share. `None` unless there are 9 finite logits.
pub fn expected_age(logits: &[f32]) -> Option<f32> {
    if logits.len() != BAND_MIDDLES.len() || logits.iter().any(|l| !l.is_finite()) {
        return None;
    }
    let max = logits.iter().copied().fold(f32::MIN, f32::max);
    let e: Vec<f32> = logits.iter().map(|l| (l - max).exp()).collect();
    let sum: f32 = e.iter().sum();
    Some(e.iter().zip(BAND_MIDDLES).map(|(p, m)| p / sum * m).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_age_is_the_bands_weighted_middle() {
        let mut l = [-20.0f32; 9];
        l[1] = 10.0;
        assert!((expected_age(&l).unwrap() - 6.0).abs() < 0.01, "sure: 3–9");
        let even = expected_age(&[0.0; 9]).unwrap();
        assert!((even - 35.778).abs() < 0.01, "{even}");
        let mut l = [-20.0f32; 9];
        l[0] = 0.0;
        l[2] = 0.0;
        assert!(
            (expected_age(&l).unwrap() - 8.0).abs() < 0.01,
            "half 0–2, half 10–19"
        );
        assert_eq!(expected_age(&[0.0; 8]), None);
        assert_eq!(expected_age(&[f32::NAN; 9]), None);
    }

    #[test]
    fn the_crop_is_square_around_the_face_and_black_outside() {
        let mut img = RgbImage::from_pixel(400, 300, image::Rgb([200, 200, 200]));
        img.put_pixel(0, 0, image::Rgb([0, 0, 0]));
        // A face at the left edge: the crop runs off the picture.
        let c = crop(&img, [0.0, 100.0, 100.0, 100.0]);
        assert_eq!(c.dimensions(), (INPUT, INPUT));
        assert_eq!(c.get_pixel(2, INPUT / 2).0, [0, 0, 0], "outside: black");
        assert!(
            c.get_pixel(INPUT - 3, INPUT / 2).0[0] > 150,
            "inside: the picture"
        );
        let v = preprocess(&c);
        assert_eq!(v.len(), 3 * 224 * 224);
        assert!((v[0] - (-MEAN[0] / STD[0])).abs() < 1e-4);
    }

    /// With the real model (in `vendor/models/` or the user's cache):
    /// a run gives an age in range. Skipped if it is not installed.
    #[test]
    fn the_installed_model_gives_an_age() {
        let (Some(model), Ok(runtime)) = (install::AGE.find(), installed_runtime()) else {
            eprintln!("age model or ONNX Runtime not installed: skipped");
            return;
        };
        let mut m = AgeModel::load(&model, &runtime).unwrap();
        let img = RgbImage::from_pixel(300, 300, image::Rgb([180, 140, 120]));
        let a = m.estimate(&img, [100.0, 100.0, 100.0, 120.0]).unwrap();
        assert!((1.0..=75.0).contains(&a), "{a}");
    }
}
