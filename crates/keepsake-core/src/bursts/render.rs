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

use super::motion::{between, field, moved, Field, Picture, Small};
use super::steady::{views, View};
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

/// A photo of the burst, and when it was taken after the first (ms).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Input {
    pub asset: AssetId,
    pub at_ms: i64,
}

/// The frame each photo is at, for photos taken at `at_ms`: in order, at
/// least one further on each time.
pub fn frames(at_ms: &[i64], speed: f32) -> Vec<u32> {
    let speed = if speed > 0.0 { speed } else { 1.0 };
    let first = at_ms.first().copied().unwrap_or(0);
    let mut out: Vec<u32> = Vec::with_capacity(at_ms.len());
    for t in at_ms {
        let at = ((t - first) as f32 / 1000.0 / speed * FPS as f32).round() as u32;
        let next = out.last().map_or(0, |f| f + 1);
        out.push(at.max(next));
    }
    out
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
struct Source {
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
) -> Result<Source, Error> {
    let open = |p: &Path| -> Result<RgbImage, Error> {
        Ok(still::decode(&std::fs::read(p)?, None)?.to_rgb8())
    };
    if let Some(p) = cache.lookup(cat, asset, Variant::Preview2560)? {
        if let Ok(img) = open(&p) {
            return Ok(Source { img, small: false });
        }
    }
    let original = source::locate(cat, lib, asset).and_then(|src| {
        let scratch = cache.temp_path("frame")?;
        still::picture(&src, tools, exif, &scratch)
    });
    match original {
        Ok(img) => Ok(Source {
            img: img.to_rgb8(),
            small: false,
        }),
        Err(e) => match cache.lookup(cat, asset, Variant::Thumb1024)? {
            Some(p) => Ok(Source {
                img: open(&p)?,
                small: true,
            }),
            None => Err(e.into()),
        },
    }
}

/// How the photos follow one another: found with all of them, before the
/// first frame can be placed.
#[derive(Default)]
pub struct Plan {
    at_ms: Vec<i64>,
    /// From each photo to the next.
    ways: Vec<Field>,
    moves: Vec<(f32, f32)>,
    last: Option<Small>,
}

impl Plan {
    /// The next photo, as it will be in the video.
    pub fn add(&mut self, at_ms: i64, img: &RgbImage) {
        let small = Small::of(img);
        if let Some(before) = &self.last {
            let way = field(before, &small);
            self.moves.push(moved(before, &small, &way));
            self.ways.push(way);
        }
        self.at_ms.push(at_ms);
        self.last = Some(small);
    }

    /// Where each photo is in the frame.
    fn views(&self, steady: bool) -> Vec<View> {
        if !steady {
            return vec![View::WHOLE; self.at_ms.len()];
        }
        // From the first photo: a time of day in full is too long for an f32.
        let first = self.at_ms.first().copied().unwrap_or(0);
        let times: Vec<f32> = (self.at_ms.iter())
            .map(|t| (t - first) as f32 / 1000.0)
            .collect();
        views(&self.moves, &times)
    }
}

/// Send the frames of `photos`, those of `plan`, to `sink`: every photo
/// whole, and the way from each to the next. Returns how many frames.
pub fn write_frames(
    photos: impl IntoIterator<Item = Result<RgbImage, Error>>,
    plan: &Plan,
    speed: f32,
    steady: bool,
    cancel: &AtomicBool,
    sink: &mut dyn FrameSink,
) -> Result<u32, Error> {
    let (frames, views) = (frames(&plan.at_ms, speed), plan.views(steady));
    let mut before: Option<Picture> = None;
    let mut written = 0;
    for (k, p) in photos.into_iter().enumerate() {
        let pic = Picture::new(p?);
        if let Some(a) = &before {
            let (from, to) = (frames[k - 1], frames[k]);
            // The photo itself is the last of them.
            for i in 1..=to - from {
                if cancel.load(Ordering::Relaxed) {
                    return Err(Error::Cancelled);
                }
                let t = i as f32 / (to - from) as f32;
                let view = views[k - 1].towards(views[k], t);
                sink.push(&between(a, &pic, &plan.ways[k - 1], t, view))?;
                written += 1;
            }
        } else if let Some(way) = plan.ways.first() {
            sink.push(&between(&pic, &pic, way, 0.0, views[k]))?;
            written += 1;
        } else {
            sink.push(&pic.img)?;
            written += 1;
        }
        before = Some(pic);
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

/// Make the video of `inputs` at `out`, the subject held steady if `steady`.
/// Each photo is counted twice in `progress(done, total)`: read, then put in
/// the video. `cancel` stops it and removes the unfinished file.
#[allow(clippy::too_many_arguments)]
pub fn make(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    inputs: &[Input],
    speed: f32,
    steady: bool,
    out: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Made, Error> {
    let exif = ExifTool::start(&tools.exiftool, Duration::from_secs(30)).ok();
    let total = inputs.len() as u64;
    let (mut skipped, mut small) = (0u64, 0u64);
    // The first photo sets the size.
    let mut size = None;
    let mut plan = Plan::default();
    // Kept packed: a long burst would fill the memory.
    let mut kept: Vec<Vec<u8>> = Vec::new();
    for (i, input) in inputs.iter().enumerate() {
        progress(i as u64, total * 2);
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        match read(cat, lib, cache, tools, exif.as_ref(), input.asset) {
            Ok(p) => {
                small += u64::from(p.small);
                let size = *size.get_or_insert_with(|| size_for(p.img.width(), p.img.height()));
                let img = whole(&p.img, size)?;
                plan.add(input.at_ms, &img);
                kept.push(pack(&img)?);
            }
            Err(Error::Catalog(e)) => return Err(e.into()),
            Err(e) => {
                tracing::warn!(asset = %input.asset.0, "burst video: photo left out: {e}");
                skipped += 1;
            }
        }
    }
    let photos = total - skipped;
    let size = size.filter(|_| photos >= 2).ok_or(Error::Nothing)?;
    let mut enc = Ffmpeg::start(&tools.ffmpeg, &detect(&tools.ffmpeg, None)?, size, out)?;
    let mut done = total + skipped;
    let again = kept.iter().map(|jpeg| {
        progress(done, total * 2);
        done += 1;
        Ok(still::decode(jpeg, None)?.to_rgb8())
    });
    match write_frames(again, &plan, speed, steady, cancel, &mut enc) {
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

/// A photo as a JPEG of high quality.
fn pack(img: &RgbImage) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 96)
        .encode_image(img)
        .map_err(|e| Error::Io(std::io::Error::other(e)))?;
    Ok(out)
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
        // 3 a second: 10 frames each step, 20 over the photo left out.
        let at = [0, 333, 667, 1333];
        assert_eq!(frames(&at, 1.0), [0, 10, 20, 40]);
        assert_eq!(frames(&at, 0.5), [0, 20, 40, 80]);
        assert_eq!(frames(&[5, 6, 7], 1.0), [0, 1, 2]);
        assert!(frames(&[], 1.0).is_empty());
    }

    fn run(all: &[RgbImage], steady: bool) -> Vec<RgbImage> {
        let mut plan = Plan::default();
        for (i, p) in all.iter().enumerate() {
            plan.add(1_782_579_737_014 + i as i64 * 200, p);
        }
        let mut out: Vec<RgbImage> = Vec::new();
        let photos = all.iter().map(|p| Ok(p.clone()));
        let n = write_frames(
            photos,
            &plan,
            1.0,
            steady,
            &AtomicBool::new(false),
            &mut out,
        );
        assert_eq!(n.unwrap() as usize, out.len());
        out
    }

    #[test]
    fn every_photo_is_in_the_video_as_it_is() {
        let pic = |v: u8| RgbImage::from_fn(96, 64, |x, y| Rgb([v, (x * 2) as u8, (y * 3) as u8]));
        let all = [pic(10), pic(60), pic(110)];
        let out = run(&all, false);
        assert_eq!(out.len(), 13);
        assert_eq!((&out[0], &out[6], &out[12]), (&all[0], &all[1], &all[2]));
    }

    /// The whole of it: a plane that jumps about in the photos runs smoothly
    /// in the video.
    #[test]
    fn a_plane_that_jumps_about_runs_smoothly() {
        let all: Vec<RgbImage> = [200, 240, 190, 250, 210, 170, 230, 200]
            .iter()
            .map(|&at: &u32| {
                RgbImage::from_fn(600, 400, |x, y| {
                    let on = (at..at + 180).contains(&x) && (180..220).contains(&y);
                    Rgb(if on { [30, 30, 30] } else { [130, 170, 210] })
                })
            })
            .collect();
        let jolt = |frames: &[RgbImage]| -> f32 {
            let at: Vec<f32> = frames
                .iter()
                .map(|f| {
                    let dark = f.enumerate_pixels().filter(|p| p.2 .0[0] < 80);
                    let (n, sum) = dark.fold((0.0, 0.0), |(n, s), p| (n + 1.0, s + p.0 as f32));
                    sum / f32::max(n, 1.0)
                })
                .collect();
            let steps: Vec<f32> = at.windows(2).map(|w| w[1] - w[0]).collect();
            steps
                .windows(2)
                .map(|w| (w[1] - w[0]).abs())
                .fold(0.0, f32::max)
        };
        let (plain, held) = (jolt(&run(&all, false)), jolt(&run(&all, true)));
        assert!(held * 4.0 < plain, "held {held}, plain {plain}");
    }
}
