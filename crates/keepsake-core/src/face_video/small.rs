//! A photo in which the face is small, shown smaller (ADR-093): filling the
//! frame it would be enlarged so much that it is only a blur beside the
//! others. No detail is made up; less is asked of what there is.

use image::{imageops, RgbImage};

use super::look::SOFT;
use super::render::EYE_LINE;

/// But never smaller than this share of the frame.
const LEAST_SHARE: f32 = 0.45;
/// How dark it is around the picture, of the picture's own light.
const AROUND: f32 = 0.55;

/// `frame` ([`super::render::line_up`]), whose photo was enlarged `scale`
/// times for it: when that is too much, the picture smaller, around the
/// same point between the eyes, over a blurred and darker copy of itself.
pub fn smaller(frame: RgbImage, scale: f32) -> RgbImage {
    let share = (SOFT / scale.max(0.01)).clamp(LEAST_SHARE, 1.0);
    if share > 0.97 {
        return frame;
    }
    let size = frame.width();
    // Blurred small, then enlarged: looks the same, and is quick.
    let low = (size / 8).max(1);
    let low = imageops::resize(&frame, low, low, imageops::FilterType::Triangle);
    let low = imageops::blur(&low, 5.0);
    let mut out = imageops::resize(&low, size, size, imageops::FilterType::Triangle);
    for p in out.pixels_mut() {
        p.0 = p.0.map(|v| (f32::from(v) * AROUND) as u8);
    }
    let side = ((size as f32 * share) as u32).max(1);
    let small = imageops::resize(&frame, side, side, imageops::FilterType::Lanczos3);
    let left = (size - side) / 2;
    let top = ((size - side) as f32 * EYE_LINE) as u32;
    imageops::replace(&mut out, &small, i64::from(left), i64::from(top));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    /// Grey, with a light dot between the eyes.
    fn frame() -> RgbImage {
        let (x, y) = (200, (400.0 * EYE_LINE) as u32);
        RgbImage::from_fn(400, 400, |u, v| {
            let dot = u.abs_diff(x) < 12 && v.abs_diff(y) < 12;
            Rgb([if dot { 250 } else { 120 }; 3])
        })
    }

    #[test]
    fn a_big_enough_face_fills_the_frame() {
        assert_eq!(smaller(frame(), 0.4), frame());
        assert_eq!(smaller(frame(), SOFT), frame());
    }

    #[test]
    fn a_small_one_is_smaller_and_the_eyes_stay_in_place() {
        for scale in [2.5, 10.0] {
            let s = smaller(frame(), scale);
            assert_eq!(s.dimensions(), (400, 400));
            assert!(s.get_pixel(200, 168).0[0] > 230, "x{scale}");
            assert!((60..75).contains(&s.get_pixel(4, 4).0[0]), "x{scale}");
        }
        // Not less than the least share: 180 of 400, so 110 to 290.
        let s = smaller(frame(), 10.0);
        assert!(s.get_pixel(120, 200).0[0] > 110);
        assert!(s.get_pixel(100, 200).0[0] < 80);
    }
}
