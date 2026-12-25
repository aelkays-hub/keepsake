//! Making a burst's video (ADR-082): every photo whole, at its own time,
//! and [`super::motion`]'s pictures in between, to [`FPS`] a second.
//!
//! The photos are only read: their 2560 px preview, else the picture in the
//! file, else (its drive unplugged) the thumbnail. The video is a new file,
//! written by the face video's encoder ([`Ffmpeg`]).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use image::{imageops, DynamicImage, RgbImage};

use super::motion::{between, field, Small};
use crate::catalog::{AssetId, Catalog};
use crate::face_video::render::{Ffmpeg, FrameSink, FPS};
use crate::face_video::FaceVideoError as Error;
use crate::library::Library;
use crate::probe::exiftool::ExifTool;
use crate::render::video::detect;
use crate::render::{source, still, Cache, RenderTools, Variant};

/// The video's long edge, at most (pixels). Its shape is the photos'.
pub const LONG_EDGE: u32 = 1920;
/// As fast as it was, half and a quarter of that.
pub const SPEEDS: [f32; 3] = [1.0, 0.5, 0.25];

/// A photo of the burst, and its place in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    pub asset: AssetId,
    pub place: u32,
}

/// Frames from one photo to the next, `places` further on.
pub fn frames_between(places: u32, interval_s: f32, speed: f32) -> u32 {
    let speed = if speed > 0.0 { speed } else { 1.0 };
    ((places as f32 * interval_s / speed * FPS as f32).round() as u32).max(1)
}

/// The video's frames: each photo once, and those in between.
pub fn frames(inputs: &[Input], interval_s: f32, speed: f32) -> u32 {
    let steps = inputs
        .windows(2)
        .map(|w| frames_between(w[1].place - w[0].place, interval_s, speed));
    steps.sum::<u32>() + u32::from(!inputs.is_empty())
}

/// The video's size for photos of `w` × `h`: the same shape, even sides (as
/// H.264 needs), never bigger than the photo.
pub fn size_for(w: u32, h: u32) -> (u32, u32) {
    let k = (f64::from(LONG_EDGE) / f64::from(w.max(h).max(1))).min(1.0);
    let side = |n: u32| (((f64::from(n) * k / 2.0).round() as u32) * 2).max(2);
    (side(w), side(h))
}

/// `img` whole in a frame of `size`: to its edges when the shape is the
/// same, else as big as fits, black around it.
pub fn whole(img: &RgbImage, size: (u32, u32)) -> Result<RgbImage, Error> {
    let (w, h) = size;
    if img.dimensions() == size {
        return Ok(img.clone());
    }
    let (iw, ih) = (img.width().max(1), img.height().max(1));
    let k = (f64::from(w) / f64::from(iw)).min(f64::from(h) / f64::from(ih));
    let side = |n: u32, most: u32| {
        let s = (f64::from(n) * k).round() as u32;
        // A pixel or two is rounding, not another shape.
        if s + 2 >= most {
            most
        } else {
            s.max(1)
        }
    };
    let (nw, nh) = (side(iw, w), side(ih, h));
    // Down with a good filter first, then to the exact size.
    let near = still::fit(&DynamicImage::ImageRgb8(img.clone()), nw.max(nh))?.to_rgb8();
    let fitted = if near.dimensions() == (nw, nh) {
        near
    } else {
        imageops::resize(&near, nw, nh, imageops::FilterType::Triangle)
    };
    if (nw, nh) == size {
        return Ok(fitted);
    }
    let mut out = RgbImage::new(w, h);
    let (x, y) = ((w - nw) / 2, (h - nh) / 2);
    imageops::replace(&mut out, &fitted, i64::from(x), i64::from(y));
    Ok(out)
}

/// Where a photo's picture came from.
struct Picture {
    img: RgbImage,
    small: bool,
}

fn read(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    exif: Option<&ExifTool>,
    asset: AssetId,
) -> Result<Picture, Error> {
    let open = |p: &Path| -> Result<RgbImage, Error> {
        Ok(still::decode(&std::fs::read(p)?, None)?.to_rgb8())
    };
    if let Some(p) = cache.lookup(cat, asset, Variant::Preview2560)? {
        if let Ok(img) = open(&p) {
            return Ok(Picture { img, small: false });
        }
    }
    let original = source::locate(cat, lib, asset).and_then(|src| {
        let scratch = cache.temp_path("frame")?;
        still::picture(&src, tools, exif, &scratch)
    });
    match original {
        Ok(img) => Ok(Picture {
            img: img.to_rgb8(),
            small: false,
        }),
        Err(e) => match cache.lookup(cat, asset, Variant::Thumb1024)? {
            Some(p) => Ok(Picture {
                img: open(&p)?,
                small: true,
            }),
            None => Err(e.into()),
        },
    }
}

/// Send the frames of `photos` (each with its place) to `sink`: every photo
/// whole, and the way from each to the next. Returns how many frames.
pub fn write_frames(
    photos: impl IntoIterator<Item = Result<(u32, RgbImage), Error>>,
    interval_s: f32,
    speed: f32,
    cancel: &AtomicBool,
    sink: &mut dyn FrameSink,
) -> Result<u32, Error> {
    let mut before: Option<(u32, RgbImage, Small)> = None;
    let mut written = 0;
    for p in photos {
        let (place, img) = p?;
        let small = Small::of(&img);
        if let Some((from, a, a_small)) = &before {
            let n = frames_between(place - from, interval_s, speed);
            if n > 1 {
                let way = field(a_small, &small);
                for i in 1..n {
                    if cancel.load(Ordering::Relaxed) {
                        return Err(Error::Cancelled);
                    }
                    sink.push(&between(a, &img, &way, i as f32 / n as f32))?;
                }
                written += n - 1;
            }
        }
        sink.push(&img)?;
        written += 1;
        before = Some((place, img, small));
    }
    Ok(written)
}

/// What was made.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub path: PathBuf,
    pub photos: u64,
    /// Photos that could not be read (left out).
    pub skipped: u64,
    /// Photos taken from their thumbnail (their drive is unplugged).
    pub small: u64,
    pub seconds: f32,
}

/// Make the video of `inputs` at `out`. `progress(done, total)` after each
/// photo; `cancel` stops it and removes the unfinished file.
#[allow(clippy::too_many_arguments)]
pub fn make(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    inputs: &[Input],
    interval_s: f32,
    speed: f32,
    out: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Made, Error> {
    let exif = ExifTool::start(&tools.exiftool, Duration::from_secs(30)).ok();
    let (total, mut done) = (inputs.len() as u64, 0u64);
    let (mut skipped, mut small) = (0u64, 0u64);
    let mut left = inputs.iter();
    let mut next = || -> Option<Result<(u32, RgbImage), Error>> {
        loop {
            progress(done, total);
            let input = left.next()?;
            if cancel.load(Ordering::Relaxed) {
                return Some(Err(Error::Cancelled));
            }
            done += 1;
            match read(cat, lib, cache, tools, exif.as_ref(), input.asset) {
                Ok(p) => {
                    small += u64::from(p.small);
                    return Some(Ok((input.place, p.img)));
                }
                Err(Error::Catalog(e)) => return Some(Err(e.into())),
                Err(e) => {
                    tracing::warn!(asset = %input.asset.0, "burst video: photo left out: {e}");
                    skipped += 1;
                }
            }
        }
    };
    // The first photo sets the size.
    let (place, first) = next().ok_or(Error::Nothing)??;
    let size = size_for(first.width(), first.height());
    let first = whole(&first, size)?;
    let mut enc = Ffmpeg::start(&tools.ffmpeg, &detect(&tools.ffmpeg, None)?, size, out)?;
    let rest = std::iter::from_fn(&mut next)
        .map(|p| p.and_then(|(place, img)| Ok((place, whole(&img, size)?))));
    let photos = std::iter::once(Ok((place, first))).chain(rest);
    let written = write_frames(photos, interval_s, speed, cancel, &mut enc);
    let photos = total - skipped;
    match written {
        Ok(_) if photos < 2 => {
            enc.abandon();
            Err(Error::Nothing)
        }
        Ok(n) => {
            enc.finish(out)?;
            Ok(Made {
                path: out.to_path_buf(),
                photos,
                skipped,
                small,
                seconds: n as f32 / FPS as f32,
            })
        }
        Err(e) => {
            enc.abandon();
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn the_video_has_the_photos_shape_and_even_sides() {
        assert_eq!(size_for(6000, 4000), (1920, 1280));
        assert_eq!(size_for(4000, 6000), (1280, 1920));
        assert_eq!(size_for(1616, 1080), (1616, 1080));
        assert_eq!(size_for(801, 533), (802, 534));
    }

    #[test]
    fn a_photo_is_whole_in_its_frame() {
        // A red edge all round is still there: nothing was cut off.
        let framed = |w: u32, h: u32| {
            RgbImage::from_fn(w, h, |x, y| {
                let edge = x < 12 || y < 12 || x >= w - 12 || y >= h - 12;
                Rgb(if edge { [220, 0, 0] } else { [0, 90, 0] })
            })
        };
        let red = |p: &Rgb<u8>| p.0[0] > 150 && p.0[1] < 60;
        let f = whole(&framed(1200, 800), (600, 400)).unwrap();
        for (x, y) in [(1, 200), (598, 200), (300, 1), (300, 398)] {
            assert!(red(f.get_pixel(x, y)), "({x}, {y})");
        }
        // Upright among wide ones: whole too, black beside it.
        let f = whole(&framed(800, 1200), (600, 400)).unwrap();
        assert_eq!(f.get_pixel(10, 200).0, [0, 0, 0]);
        assert!(red(f.get_pixel(300, 1)) && red(f.get_pixel(300, 398)));
    }

    #[test]
    fn it_lasts_as_long_as_the_burst_did_or_longer_when_slowed() {
        let v: Vec<Input> = [0, 1, 2, 4]
            .map(|place| Input {
                asset: AssetId::new_random(),
                place,
            })
            .to_vec();
        // 3 a second: 10 frames each step, 20 over the photo left out.
        assert_eq!(frames(&v, 1.0 / 3.0, 1.0), 41);
        assert_eq!(frames(&v, 1.0 / 3.0, 0.5), 81);
        assert_eq!(frames(&[], 1.0, 1.0), 0);
    }

    #[test]
    fn every_photo_is_in_the_video_as_it_is() {
        let pic = |v: u8| RgbImage::from_fn(96, 64, |x, y| Rgb([v, (x * 2) as u8, (y * 3) as u8]));
        let all = [pic(10), pic(60), pic(110)];
        let photos = all
            .iter()
            .enumerate()
            .map(|(i, p)| Ok((i as u32, p.clone())));
        let mut out: Vec<RgbImage> = Vec::new();
        let n = write_frames(photos, 0.2, 1.0, &AtomicBool::new(false), &mut out).unwrap();
        assert_eq!((n, out.len()), (13, 13));
        assert_eq!((&out[0], &out[6], &out[12]), (&all[0], &all[1], &all[2]));
    }
}
