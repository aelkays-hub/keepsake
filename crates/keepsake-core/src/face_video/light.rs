//! Even light from picture to picture (ADR-093). One day is dark, the next
//! is by a yellow lamp: the video flickers. Each frame is moved part of the
//! way to what is usual for this person's face in this video (the middle of
//! all its photos), so nobody is made lighter or darker than their own
//! photos show them. Black and white stay as they are, and a photo with no
//! colour gets none.

use image::RgbImage;

use super::render::target;
use crate::ai::faces::align::TEMPLATE;

/// The light on a face: its brightness, and its colour as blue and red
/// difference; no colour in a black-and-white photo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub y: f32,
    pub colour: Option<(f32, f32)>,
}

/// Fewer photos than this have no "usual" light.
const FEW: usize = 3;
/// How much of the way to the usual a frame goes.
const BRIGHT_SHARE: f32 = 0.75;
const COLOUR_SHARE: f32 = 0.6;
/// The most it moves, of 255.
const BRIGHT_MOST: f32 = 45.0;
const COLOUR_MOST: f32 = 10.0;
/// Colour differences below this everywhere: black and white.
const GREY: f32 = 3.0;

fn ycc([r, g, b]: [u8; 3]) -> (f32, f32, f32) {
    let (r, g, b) = (f32::from(r), f32::from(g), f32::from(b));
    let y = 0.299 * r + 0.587 * g + 0.114 * b;
    (y, (b - y) / 1.772, (r - y) / 1.402)
}

/// The light on the face in `img`, whose landmarks are at `lm`: from the
/// brow to the mouth, inside the cheeks.
pub fn of(img: &RgbImage, lm: &[[f32; 2]; 5]) -> Option<Light> {
    let gap = ((lm[1][0] - lm[0][0]).powi(2) + (lm[1][1] - lm[0][1]).powi(2)).sqrt();
    let k = gap / (TEMPLATE[1][0] - TEMPLATE[0][0]);
    let (cx, cy) = (lm[2][0], lm[2][1]);
    let (rx, ry) = (24.0 * k, 32.0 * k);
    if rx < 3.0 {
        return None;
    }
    let range = |c: f32, r: f32, end: u32| {
        let lo = (c - r).max(0.0) as u32;
        lo..((c + r).max(0.0) as u32 + 1).min(end)
    };
    let step = ((rx / 30.0) as usize).max(1);
    let (mut n, mut y, mut cb, mut cr, mut spread) = (0.0f32, 0.0, 0.0, 0.0, 0.0);
    for v in range(cy, ry, img.height()).step_by(step) {
        for u in range(cx, rx, img.width()).step_by(step) {
            let (dx, dy) = ((u as f32 - cx) / rx, (v as f32 - cy) / ry);
            if dx * dx + dy * dy > 1.0 {
                continue;
            }
            let (py, pb, pr) = ycc(img.get_pixel(u, v).0);
            n += 1.0;
            y += py;
            cb += pb;
            cr += pr;
            spread += pb.abs() + pr.abs();
        }
    }
    if n < 20.0 {
        return None;
    }
    Some(Light {
        y: y / n,
        colour: (spread / n > GREY).then_some((cb / n, cr / n)),
    })
}

fn middle(mut v: Vec<f32>) -> Option<f32> {
    v.sort_by(f32::total_cmp);
    v.get(v.len() / 2).copied()
}

/// What is usual in these photos; `None` with too few of them.
pub fn usual(seen: &[Light]) -> Option<Light> {
    if seen.len() < FEW {
        return None;
    }
    let colours: Vec<(f32, f32)> = seen.iter().filter_map(|l| l.colour).collect();
    let colour = if colours.len() < FEW {
        None
    } else {
        middle(colours.iter().map(|c| c.0).collect())
            .zip(middle(colours.iter().map(|c| c.1).collect()))
    };
    Some(Light {
        y: middle(seen.iter().map(|l| l.y).collect())?,
        colour,
    })
}

/// Move a lined-up `frame` ([`super::render::line_up`]) towards the `usual`
/// light.
pub fn even(frame: &mut RgbImage, usual: &Light) {
    let Some(now) = of(frame, &target(frame.width())) else {
        return;
    };
    let toward = |now: f32, to: f32, share: f32, most: f32| ((to - now) * share).clamp(-most, most);
    // A curve through black and white: they stay.
    let from = now.y.clamp(8.0, 247.0) / 255.0;
    let to = (now.y + toward(now.y, usual.y, BRIGHT_SHARE, BRIGHT_MOST)).clamp(8.0, 247.0) / 255.0;
    let power = to.ln() / from.ln();
    let curve: Vec<f32> = (0..256)
        .map(|i| (i as f32 / 255.0).powf(power) * 255.0)
        .collect();
    let (db, dr) = match (now.colour, usual.colour) {
        (Some(n), Some(u)) => (
            toward(n.0, u.0, COLOUR_SHARE, COLOUR_MOST),
            toward(n.1, u.1, COLOUR_SHARE, COLOUR_MOST),
        ),
        _ => (0.0, 0.0),
    };
    let add = [1.402 * dr, -0.344 * db - 0.714 * dr, 1.772 * db];
    for p in frame.pixels_mut() {
        let c = p.0.map(|v| curve[usize::from(v)]);
        let y = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
        // Less near black and white, none at them.
        let much = (y.min(255.0 - y) / 64.0).clamp(0.0, 1.0);
        for (i, v) in p.0.iter_mut().enumerate() {
            *v = (c[i] + add[i] * much).round().clamp(0.0, 255.0) as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    /// A frame of one colour, with a black band (outside the photo).
    fn frame(c: [u8; 3]) -> RgbImage {
        RgbImage::from_fn(200, 200, |_, y| Rgb(if y < 20 { [0; 3] } else { c }))
    }

    fn light(c: [u8; 3]) -> Light {
        of(&frame(c), &target(200)).unwrap()
    }

    #[test]
    fn a_dark_yellow_day_comes_closer_to_the_usual_and_black_stays() {
        let usual = usual(&[
            light([190, 150, 130]),
            light([186, 148, 130]),
            light([70, 50, 20]),
        ])
        .unwrap();
        assert!((usual.y - light([186, 148, 130]).y).abs() < 0.1);
        let mut f = frame([110, 80, 30]);
        let was = of(&f, &target(200)).unwrap();
        even(&mut f, &usual);
        let now = of(&f, &target(200)).unwrap();
        assert!((usual.y - now.y).abs() < (usual.y - was.y).abs() * 0.6);
        let off = |l: Light| (l.colour.unwrap().0 - usual.colour.unwrap().0).abs();
        assert!(off(now) < off(was), "{was:?} {now:?}");
        assert_eq!(f.get_pixel(100, 5).0, [0; 3]);
    }

    #[test]
    fn a_photo_in_the_usual_light_does_not_change() {
        let c = [186, 148, 130];
        let mut f = frame(c);
        even(&mut f, &light(c));
        assert_eq!(f.get_pixel(100, 100).0, c);
    }

    #[test]
    fn black_and_white_gets_no_colour() {
        assert_eq!(light([90; 3]).colour, None);
        let mut f = frame([90; 3]);
        even(&mut f, &light([186, 148, 130]));
        let [r, g, b] = f.get_pixel(100, 100).0;
        assert!(r == g && g == b && r > 90, "{r} {g} {b}");
    }

    #[test]
    fn two_photos_have_no_usual_light() {
        assert_eq!(usual(&[light([90; 3]), light([190; 3])]), None);
    }
}
