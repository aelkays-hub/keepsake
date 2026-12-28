//! Making an aircraft video (ADR-090): each picture is read as sharp as the
//! video needs ([`film`]), cut to a wide frame with the aircraft in the same
//! place and as big in each as the photo allows ([`view`]), with its line of
//! text, and blended into the next. Frames go to the face video's encoder.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use fast_image_resize::images::{Image as FirImage, ImageRef};
use fast_image_resize::{PixelType, ResizeOptions, Resizer};
use image::{imageops, RgbImage};

use super::captions::{self, Line};
use crate::catalog::{AssetId, Catalog};
use crate::face_video::render::{length_s, write_frames, Ffmpeg, FPS};
use crate::face_video::FaceVideoError as Error;
use crate::library::Library;
use crate::probe::exiftool::ExifTool;
use crate::render::film::{self, Found, Quality, Taken};
use crate::render::{Cache, RenderError, RenderTools};

/// How much of the frame the aircraft fills, across or down.
const WIDE: f32 = 0.74;
const HIGH: f32 = 0.62;
/// A photo is not enlarged more than this for an aircraft far away.
const ENLARGED: f32 = 1.6;
/// Photos read side by side.
const AT_ONCE: usize = 4;

/// The size of the video.
pub fn size(quality: Quality) -> (u32, u32) {
    match quality {
        Quality::Hd => (1920, 1080),
        Quality::FourK => (3840, 2160),
    }
}

/// The part of a picture that is shown, in its pixels: left, top, width,
/// height. It can go past the picture, where the frame is black.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

/// What to show of a `w` × `h` picture with its aircraft at `plane` (0–1),
/// in a `frame`: the aircraft in the middle and as big as in the others, as
/// far as the photo goes. The aircraft is never cut; a photo too narrow for
/// that (an upright one) has black beside it.
pub fn view((w, h): (u32, u32), plane: Option<[f32; 4]>, frame: (u32, u32)) -> View {
    let (w, h) = (w.max(1) as f32, h.max(1) as f32);
    let shape = frame.0 as f32 / frame.1.max(1) as f32;
    // The widest view with no black.
    let full = w.min(h * shape);
    let [px, py, pw, ph] = plane.unwrap_or([0.0, 0.0, 1.0, 1.0]);
    let (pw, ph) = (pw * w, ph * h);
    let wide = if plane.is_none() {
        full
    } else {
        let want = (pw / WIDE)
            .max(ph / HIGH * shape)
            .max(frame.0 as f32 / ENLARGED);
        // As close as it can be with the aircraft whole.
        let least = (pw / 0.97).max(ph / 0.97 * shape);
        if want <= full {
            want
        } else if least <= full {
            full
        } else {
            least
        }
    };
    let high = wide / shape;
    let (cx, cy) = match plane {
        Some(_) => (px * w + pw / 2.0, py * h + ph / 2.0),
        None => (w / 2.0, h / 2.0),
    };
    // Inside the picture where it fits, else the picture in the middle.
    let start = |c: f32, len: f32, all: f32| {
        if len >= all {
            (all - len) / 2.0
        } else {
            (c - len / 2.0).clamp(0.0, all - len)
        }
    };
    View {
        x: start(cx, wide, w),
        y: start(cy, high, h),
        w: wide,
        h: high,
    }
}

/// `v` of `img` as a picture of `frame`, black where there is no photo.
pub fn framed(img: &RgbImage, v: View, frame: (u32, u32)) -> Result<RgbImage, Error> {
    let bad = |e: &dyn std::fmt::Display| Error::Render(RenderError::Image(e.to_string()));
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let (x0, y0) = (v.x.max(0.0), v.y.max(0.0));
    let (x1, y1) = ((v.x + v.w).min(iw), (v.y + v.h).min(ih));
    let k = frame.0 as f32 / v.w.max(1.0);
    // Where that goes in the frame, in whole pixels.
    let at = |a: f32, most: u32| (a * k).round().clamp(0.0, most as f32) as u32;
    let (l, t) = (at(x0 - v.x, frame.0), at(y0 - v.y, frame.1));
    let (r, b) = (at(x1 - v.x, frame.0), at(y1 - v.y, frame.1));
    if r <= l || b <= t {
        return Err(bad(&"nothing of the photo is in the frame"));
    }
    let src = ImageRef::new(img.width(), img.height(), img.as_raw(), PixelType::U8x3)
        .map_err(|e| bad(&e))?;
    let mut dst = FirImage::new(r - l, b - t, PixelType::U8x3);
    let cut = ResizeOptions::new().crop(
        f64::from(x0),
        f64::from(y0),
        f64::from(x1 - x0),
        f64::from(y1 - y0),
    );
    Resizer::new()
        .resize(&src, &mut dst, &cut)
        .map_err(|e| bad(&e))?;
    let part =
        RgbImage::from_raw(r - l, b - t, dst.into_vec()).ok_or_else(|| bad(&"resize failed"))?;
    if part.dimensions() == frame {
        return Ok(part);
    }
    let mut out = RgbImage::new(frame.0, frame.1);
    imageops::replace(&mut out, &part, i64::from(l), i64::from(t));
    Ok(out)
}

/// One picture of the video.
#[derive(Debug, Clone, PartialEq)]
pub struct Input {
    pub asset: AssetId,
    /// Where the aircraft is, 0–1 of the picture; `None`: all of it.
    pub plane: Option<[f32; 4]>,
    /// The line of text; empty for none.
    pub caption: String,
}

/// What was made.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub path: PathBuf,
    pub pictures: u64,
    /// Photos that could not be read (left out).
    pub skipped: u64,
    /// Photos taken from their thumbnail (their drive is unplugged).
    pub small: u64,
    pub seconds: f32,
    /// The lines of text were asked for but could not be drawn.
    pub no_text: bool,
}

/// Make the video of `inputs`, in this order, at `out`. `progress(done,
/// total)` as they are read; `cancel` stops it and removes the unfinished
/// file.
#[allow(clippy::too_many_arguments)]
pub fn make(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    inputs: &[Input],
    seconds: f32,
    quality: Quality,
    out: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Made, Error> {
    if inputs.is_empty() {
        return Err(Error::Nothing);
    }
    let frame = size(quality);
    let mut no_text = false;
    let lines = if inputs.iter().all(|i| i.caption.is_empty()) {
        vec![Line::default(); inputs.len()]
    } else {
        let text: Vec<String> = inputs.iter().map(|i| i.caption.clone()).collect();
        let drawn = captions::draw(&tools.ffmpeg, &text, frame, &cache.temp_path("ass")?);
        // Some builds of FFmpeg draw no text: the video is still made.
        drawn.unwrap_or_else(|e| {
            tracing::warn!("aircraft video: made without text: {e}");
            no_text = true;
            vec![Line::default(); inputs.len()]
        })
    };
    let exif = ExifTool::start(&tools.exiftool, Duration::from_secs(30)).ok();
    let mut enc = Ffmpeg::start(&tools.ffmpeg, frame, FPS, out)?;
    let total = inputs.len() as u64;
    let (mut skipped, mut small, mut failed) = (0, 0, None);
    let mut done = 0;
    let written = {
        let pics = inputs
            .chunks(AT_ONCE)
            .zip(lines.chunks(AT_ONCE))
            .map_while(|(some, lines)| {
                progress(done, total);
                done += some.len() as u64;
                if cancel.load(Ordering::Relaxed) {
                    failed = Some(Error::Cancelled);
                    return None;
                }
                let read = pictures(cat, lib, cache, tools, exif.as_ref(), some, lines, frame);
                let mut got = Vec::with_capacity(read.len());
                for (input, r) in some.iter().zip(read) {
                    match r {
                        Ok(t) => {
                            small += u64::from(t.small);
                            got.push(Some(t.img));
                        }
                        Err(Error::Catalog(e)) => {
                            failed = Some(e.into());
                            return None;
                        }
                        Err(e) => {
                            tracing::warn!(asset = %input.asset.0, "aircraft video: photo left out: {e}");
                            skipped += 1;
                            got.push(None);
                        }
                    }
                }
                Some(got)
            })
            .flatten();
        write_frames(pics, seconds, &mut enc)
    };
    let pictures = total - skipped;
    let failed = match written {
        Err(e) => Some(e),
        Ok(_) if failed.is_none() && pictures == 0 => Some(Error::Nothing),
        Ok(_) => failed,
    };
    if let Some(e) = failed {
        enc.abandon();
        return Err(e);
    }
    enc.finish(out)?;
    progress(total, total);
    Ok(Made {
        no_text,
        path: out.to_path_buf(),
        pictures,
        skipped,
        small,
        seconds: length_s(pictures as usize, seconds),
    })
}

/// The pictures of `inputs`, framed and with their lines, side by side.
#[allow(clippy::too_many_arguments)]
fn pictures(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    exif: Option<&ExifTool>,
    inputs: &[Input],
    lines: &[Line],
    frame: (u32, u32),
) -> Vec<Result<Taken, Error>> {
    let found: Vec<Result<Found, RenderError>> = inputs
        .iter()
        .map(|i| film::find(cat, lib, cache, i.asset))
        .collect();
    std::thread::scope(|s| {
        let all: Vec<_> = found
            .into_iter()
            .zip(inputs.iter().zip(lines))
            .map(|(f, (input, line))| {
                s.spawn(move || {
                    // Enough of it when nothing is enlarged.
                    let enough = |img: &RgbImage| {
                        view(img.dimensions(), input.plane, frame).w >= frame.0 as f32
                    };
                    let t = f?.read(tools, exif, &enough)?;
                    let v = view(t.img.dimensions(), input.plane, frame);
                    let mut img = framed(&t.img, v, frame)?;
                    line.draw(&mut img);
                    Ok(Taken {
                        img,
                        small: t.small,
                    })
                })
            })
            .collect();
        all.into_iter()
            .map(|t| t.join().unwrap_or(Err(Error::Nothing)))
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    const HD: (u32, u32) = (1920, 1080);

    fn inside(v: View, w: f32, h: f32) -> bool {
        v.x >= -0.01 && v.y >= -0.01 && v.x + v.w <= w + 0.01 && v.y + v.h <= h + 0.01
    }

    #[test]
    fn planes_near_and_far_are_as_big_in_the_middle() {
        for (x, w) in [(0.2, 0.6), (0.3, 0.4)] {
            let v = view((6000, 4000), Some([x, 0.4, w, 0.2]), HD);
            assert!((w * 6000.0 / v.w - WIDE).abs() < 0.001, "{v:?}");
            assert!((v.x + v.w / 2.0 - (x + w / 2.0) * 6000.0).abs() < 1.0);
            assert!(inside(v, 6000.0, 4000.0));
        }
        // Very far away: not enlarged for ever.
        let v = view((6000, 4000), Some([0.5, 0.5, 0.02, 0.01]), HD);
        assert!((v.w - 1920.0 / ENLARGED).abs() < 0.5, "{v:?}");
    }

    #[test]
    fn no_black_beside_a_wide_photo_and_no_plane_cut() {
        // Near a corner: the view stays in the photo, the plane in the view.
        let v = view((6000, 4000), Some([0.0, 0.0, 0.5, 0.2]), HD);
        assert!(inside(v, 6000.0, 4000.0) && v.x == 0.0 && v.y == 0.0);
        // From the edge to the edge.
        let v = view((6000, 4000), Some([0.01, 0.3, 0.98, 0.4]), HD);
        assert!(v.w >= 0.98 * 6000.0, "{v:?}");
        // As high as the photo: whole, with black beside it.
        let v = view((6000, 4000), Some([0.3, 0.0, 0.4, 1.0]), HD);
        assert!(v.h >= 4000.0 && v.x < 0.0 && v.x + v.w > 6000.0, "{v:?}");
        // No plane found: as much as fits.
        let v = view((6000, 4000), None, HD);
        assert!(v.w == 6000.0 && inside(v, 6000.0, 4000.0));
    }

    #[test]
    fn a_picture_fills_the_frame_or_has_black_beside_it() {
        let img = RgbImage::from_fn(600, 400, |x, _| Rgb([if x < 300 { 200 } else { 90 }; 3]));
        let f = framed(&img, view((600, 400), None, (192, 108)), (192, 108)).unwrap();
        assert_eq!(f.dimensions(), (192, 108));
        assert_eq!(
            (f.get_pixel(0, 0).0[0], f.get_pixel(191, 107).0[0]),
            (200, 90)
        );
        let up = RgbImage::from_pixel(400, 600, Rgb([150; 3]));
        let v = view((400, 600), Some([0.1, 0.05, 0.8, 0.9]), (192, 108));
        let f = framed(&up, v, (192, 108)).unwrap();
        assert_eq!(
            (f.get_pixel(0, 50).0[0], f.get_pixel(96, 50).0[0]),
            (0, 150)
        );
    }
}
