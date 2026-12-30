//! Making a burst's video (ADR-082): every photo at its own time, and
//! pictures made in between, to [`FPS`] a second. Held steady, the frame is
//! a little closer than the photos (ADR-085); else every photo is whole.
//! Several bursts can follow one another in one video (ADR-086).
//!
//! The photos are only read: their 2560 px preview when it is big enough,
//! else the photo itself, a RAW developed (ADR-089), else (its drive
//! unplugged) what there is of it. The video is a new file,
//! written by the face video's encoder ([`Ffmpeg`]).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use image::{imageops, DynamicImage, RgbImage};

use super::layers::{small, Layers, Photo};
use super::motion::{between, field, moved, Field, Picture, Small};
use super::points::{same, Pair, Points};
use super::sound::{Sound, Track};
use super::steady::{views, View};
use crate::catalog::{AssetId, Catalog};
use crate::face_video::render::{Ffmpeg, FrameSink};
use crate::face_video::FaceVideoError as Error;
use crate::library::Library;
use crate::probe::exiftool::ExifTool;
use crate::render::film::{self, Found, Quality, Taken};
use crate::render::{still, Cache, RenderTools};

/// Frames per second: movement is smoother than at the face video's 30.
pub const FPS: u32 = 60;
/// This many photos are read side by side.
const AT_ONCE: usize = 4;
/// The photos are kept this much bigger than the frame: it is closer than
/// they are, and reading between their pixels costs less detail.
const KEPT: f64 = 1.2;
/// Twice and one and a half times as fast as it was, as fast, half and a
/// quarter of that.
pub const SPEEDS: [f32; 5] = [2.0, 1.5, 1.0, 0.5, 0.25];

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

/// Where each photo is among the frames, for a video held steady: at its own
/// time, mostly between two frames. Moved to the nearest frame, the steps of 9
/// photos a second last 7, 7 and 6 frames, and the picture runs in jerks. Only
/// photos closer together than the frames are put on one each ([`frames`]).
fn places(at_ms: &[i64], speed: f32) -> Vec<f64> {
    let speed = if speed > 0.0 { f64::from(speed) } else { 1.0 };
    let first = at_ms.first().copied().unwrap_or(0);
    let own: Vec<f64> = (at_ms.iter())
        .map(|t| (t - first) as f64 * f64::from(FPS) / 1000.0 / speed)
        .collect();
    if own.windows(2).all(|w| w[1] - w[0] >= 1.0) {
        return own;
    }
    on_frames(at_ms, speed as f32)
}

/// Each photo on a frame of its own.
fn on_frames(at_ms: &[i64], speed: f32) -> Vec<f64> {
    frames(at_ms, speed).into_iter().map(f64::from).collect()
}

/// The photos the video has a frame for: played faster, a quick burst has more
/// photos than there are frames, and with all of them in it the video would
/// run slower than asked. Never fewer than two.
fn with_a_frame(inputs: &[Input], speed: f32) -> Vec<Input> {
    let speed = if speed > 0.0 { speed } else { 1.0 };
    let first = inputs.first().map_or(0, |i| i.at_ms);
    let mut last = None;
    let out: Vec<Input> = (inputs.iter())
        .filter(|i| {
            let at = ((i.at_ms - first) as f32 / 1000.0 / speed * FPS as f32).round() as i64;
            let new = last.is_none_or(|l| at > l);
            if new {
                last = Some(at);
            }
            new
        })
        .copied()
        .collect();
    if out.len() < 2 {
        return inputs.to_vec();
    }
    out
}

/// The video's size for photos of `w` × `h`: the same shape, even sides (as
/// H.264 needs), never bigger than the photo.
pub fn size_for(w: u32, h: u32, quality: Quality) -> (u32, u32) {
    let (long, short) = quality.within();
    let edge = f64::from(short) * f64::from(w.max(h)) / f64::from(w.min(h).max(1));
    fitted(w, h, long.min(edge.round() as u32))
}

fn fitted(w: u32, h: u32, edge: u32) -> (u32, u32) {
    let k = (f64::from(edge) / f64::from(w.max(h).max(1))).min(1.0);
    let side = |n: u32| (((f64::from(n) * k / 2.0).round() as u32) * 2).max(2);
    (side(w), side(h))
}

/// How big a picture of `w` × `h` is when it is whole in a frame of `size`
/// and as big as fits.
fn inside((w, h): (u32, u32), size: (u32, u32)) -> (u32, u32) {
    let (w, h) = (w.max(1), h.max(1));
    let k = (f64::from(size.0) / f64::from(w)).min(f64::from(size.1) / f64::from(h));
    let side = |n: u32, most: u32| {
        let s = (f64::from(n) * k).round() as u32;
        // A pixel or two is rounding, not another shape.
        if s + 2 >= most {
            most
        } else {
            s.max(1)
        }
    };
    (side(w, size.0), side(h, size.1))
}

/// `img` whole in a frame of `size`: to its edges when the shape is the
/// same, else as big as fits, black around it.
pub fn whole(img: &RgbImage, size: (u32, u32)) -> Result<RgbImage, Error> {
    let (w, h) = size;
    if img.dimensions() == size {
        return Ok(img.clone());
    }
    let (nw, nh) = inside(img.dimensions(), size);
    // Down with a good filter first, then to the exact size.
    let fitted = if img.dimensions() == (nw, nh) {
        img.clone()
    } else {
        let near = still::fit(&DynamicImage::ImageRgb8(img.clone()), nw.max(nh))?.to_rgb8();
        if near.dimensions() == (nw, nh) {
            near
        } else {
            imageops::resize(&near, nw, nh, imageops::FilterType::Triangle)
        }
    };
    if (nw, nh) == size {
        return Ok(fitted);
    }
    let mut out = RgbImage::new(w, h);
    let (x, y) = ((w - nw) / 2, (h - nh) / 2);
    imageops::replace(&mut out, &fitted, i64::from(x), i64::from(y));
    Ok(out)
}

/// What is known of the photos before the first frame can be placed.
#[derive(Default)]
pub struct Plan {
    at_ms: Vec<i64>,
    photos: Vec<Small>,
    colours: Vec<RgbImage>,
    /// The points of each photo and the next.
    pairs: Vec<Vec<Pair>>,
    last: Option<Points>,
}

impl Plan {
    /// The next photo.
    pub fn add(&mut self, at_ms: i64, img: &RgbImage) {
        let points = Points::of(img);
        if let Some(before) = &self.last {
            self.pairs.push(same(before, &points));
        }
        self.last = Some(points);
        self.at_ms.push(at_ms);
        self.photos.push(Small::of(img));
        self.colours.push(small(img));
    }

    /// When each was taken (seconds), from the first photo: a time of day in
    /// full is too long for an f32.
    fn times(&self) -> Vec<f32> {
        let first = self.at_ms.first().copied().unwrap_or(0);
        (self.at_ms.iter())
            .map(|t| (t - first) as f32 / 1000.0)
            .collect()
    }

    /// How the subject and what is behind it lie, when that can be told.
    pub fn layers(&self) -> Option<Layers> {
        Layers::find(&self.colours, &self.pairs, &self.times())
    }
}

/// Send the frames of the burst in `plan` to `sink`, `size` big: the photos
/// and the way from each to the next. `photo` gives one of them, asked for in
/// order. Returns how many frames.
pub fn write_frames(
    photo: &mut dyn FnMut(usize) -> Result<RgbImage, Error>,
    plan: &Plan,
    size: (u32, u32),
    speed: f32,
    steady: bool,
    cancel: &AtomicBool,
    sink: &mut dyn FrameSink,
) -> Result<u32, Error> {
    // Not held steady, every photo is in the video as it is.
    let places = if steady {
        places(&plan.at_ms, speed)
    } else {
        on_frames(&plan.at_ms, speed)
    };
    let n = places.len();
    let last = places.last().map_or(0, |p| p.round() as u32);
    let mut written = 0;
    let mut push = |f: &RgbImage| -> Result<(), Error> {
        if cancel.load(Ordering::Relaxed) {
            return Err(Error::Cancelled);
        }
        written += 1;
        sink.push(f)
    };
    if let Some(l) = steady.then(|| plan.layers()).flatten() {
        // Only the photos around are kept unpacked.
        let mut open: Vec<Option<Photo>> = places.iter().map(|_| None).collect();
        let (mut next, mut k) = (0, 0);
        for i in 0..=last {
            let i = f64::from(i);
            while k + 1 < n && places[k + 1] <= i {
                k += 1;
            }
            let needs = l.needs(k);
            open[..needs.start].iter_mut().for_each(|p| *p = None);
            while next < needs.end {
                open[next] = Some(l.photo(next, photo(next)?));
                next += 1;
            }
            let t = (places.get(k + 1)).map_or(0.0, |to| (i - places[k]) / (to - places[k]));
            push(&l.frame(k, t as f32, size, &|q| open.get(q).and_then(Option::as_ref)))?;
        }
        return Ok(written);
    }
    let way = |k: usize| -> Field { field(&plan.photos[k], &plan.photos[k + 1]) };
    let mut ways: Vec<Option<Field>> = vec![None; n.saturating_sub(1)];
    let views = if steady {
        let moves: Vec<(f32, f32)> = (ways.iter_mut().enumerate())
            .map(|(k, w)| {
                let f = w.insert(way(k));
                moved(&plan.photos[k], &plan.photos[k + 1], f)
            })
            .collect();
        views(&moves, &plan.times())
    } else {
        vec![View::WHOLE; n]
    };
    let mut before: Option<Picture> = None;
    let mut i = 1;
    for k in 0..n {
        let pic = Picture::new(photo(k)?);
        if let Some(a) = &before {
            let (from, to) = (places[k - 1], places[k]);
            let f = ways[k - 1].take().unwrap_or_else(|| way(k - 1));
            // Up to the photo itself; the last one may be just before a frame.
            while f64::from(i) <= to || (k + 1 == n && i <= last) {
                let t = ((f64::from(i) - from) / (to - from)).min(1.0) as f32;
                i += 1;
                let view = views[k - 1].towards(views[k], t);
                push(&between(a, &pic, &f, t, view, size))?;
            }
        } else if let Some(w) = ways.first_mut() {
            let f = w.get_or_insert_with(|| way(0));
            push(&between(&pic, &pic, f, 0.0, views[k], size))?;
        } else {
            push(&whole(&pic.img, size)?)?;
        }
        before = Some(pic);
    }
    Ok(written)
}

/// The size of the video of bursts whose first photos would each give one of
/// `sizes`: the one most of them have, so that few have black beside them;
/// of two as common the bigger, then the first.
fn frame_of(sizes: &[(u32, u32)]) -> Option<(u32, u32)> {
    let rank = |s: &(u32, u32)| (sizes.iter().filter(|o| *o == s).count(), s.0 * s.1);
    sizes.iter().rev().max_by_key(|s| rank(s)).copied()
}

/// Puts the pictures of a burst of another shape whole in the video's frame.
struct Framed<'a> {
    size: (u32, u32),
    sink: &'a mut dyn FrameSink,
}

impl FrameSink for Framed<'_> {
    fn push(&mut self, frame: &RgbImage) -> Result<(), Error> {
        if frame.dimensions() == self.size {
            self.sink.push(frame)
        } else {
            self.sink.push(&whole(frame, self.size)?)
        }
    }
}

/// What was made.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub path: PathBuf,
    /// The bursts and photos in the video.
    pub bursts: u64,
    pub photos: u64,
    /// Photos that could not be read (left out), and those of a burst of
    /// which fewer than two could.
    pub skipped: u64,
    /// Photos taken from their thumbnail (their drive is unplugged).
    pub small: u64,
    pub seconds: f32,
}

/// Where the photos come from.
struct Reader<'a> {
    cat: &'a mut Catalog,
    lib: &'a Library,
    cache: &'a Cache,
    tools: &'a RenderTools,
    exif: Option<ExifTool>,
    quality: Quality,
}

impl Reader<'_> {
    /// The pictures of `photos`, in order, read side by side.
    fn read(&mut self, photos: &[Input]) -> Vec<Result<Taken, Error>> {
        let found: Vec<Result<Found, _>> = (photos.iter())
            .map(|i| film::find(self.cat, self.lib, self.cache, i.asset))
            .collect();
        let (tools, exif) = (self.tools, self.exif.as_ref());
        let enough = |img: &RgbImage| {
            let (w, h) = size_for(img.width(), img.height(), self.quality);
            let long = img.width().max(img.height());
            // A preview as big as its frame may be of a bigger photo.
            f64::from(long) >= f64::from(w.max(h)) * KEPT
        };
        std::thread::scope(|s| {
            let all: Vec<_> = (found.into_iter())
                .map(|f| s.spawn(move || Ok(f?.read(tools, exif, &enough)?)))
                .collect();
            (all.into_iter())
                .map(|t| t.join().unwrap_or(Err(Error::Nothing)))
                .collect()
        })
    }

    /// The frame for a video of all of `bursts`.
    fn frame(&mut self, bursts: &[Vec<Input>]) -> Option<(u32, u32)> {
        let quality = self.quality;
        let sizes: Vec<(u32, u32)> = (bursts.iter())
            .filter_map(|b| (b.iter()).find_map(|i| self.read(&[*i]).pop()?.ok()))
            .map(|p| size_for(p.img.width(), p.img.height(), quality))
            .collect();
        frame_of(&sizes)
    }
}

/// Make the video of `bursts` at `out`, one after the other in this order,
/// the subject held steady if `steady`, with `sound` under it. Each photo is counted twice in
/// `progress(done, total)`: read, then put in the video. `cancel` stops it
/// and removes the unfinished file.
#[allow(clippy::too_many_arguments)]
pub fn make(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    bursts: &[Vec<Input>],
    speed: f32,
    steady: bool,
    sound: Option<&Sound>,
    quality: Quality,
    out: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Made, Error> {
    // First, so that a file without sound is told at once.
    let track = sound.map(|s| Track::read(&tools.ffmpeg, s)).transpose()?;
    let mut from = Reader {
        cat,
        lib,
        cache,
        tools,
        exif: ExifTool::start(&tools.exiftool, Duration::from_secs(30)).ok(),
        quality,
    };
    let mut enc = None;
    let made = all(
        &mut from, bursts, speed, steady, out, progress, cancel, &mut enc,
    );
    match (made, enc) {
        (Ok((m, frames)), Some(e)) => {
            match track {
                Some(t) => e.finish_with_sound(&tools.ffmpeg, &t.fit(&frames), out)?,
                None => e.finish(out)?,
            }
            Ok(m)
        }
        (Ok(_), None) => Err(Error::Nothing),
        (Err(e), enc) => {
            if let Some(enc) = enc {
                enc.abandon();
            }
            Err(e)
        }
    }
}

/// The bursts of [`make`], into `enc`, started with the first of them. Also
/// how many frames each has.
#[allow(clippy::too_many_arguments)]
fn all(
    from: &mut Reader,
    bursts: &[Vec<Input>],
    speed: f32,
    steady: bool,
    out: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
    enc: &mut Option<Ffmpeg>,
) -> Result<(Made, Vec<u32>), Error> {
    let bursts: Vec<Vec<Input>> = bursts.iter().map(|b| with_a_frame(b, speed)).collect();
    let total = bursts.iter().map(|b| b.len() as u64 * 2).sum();
    let mut made = Made {
        path: out.to_path_buf(),
        bursts: 0,
        photos: 0,
        skipped: 0,
        small: 0,
        seconds: 0.0,
    };
    // One burst alone has its own shape.
    let mut frame = match bursts.as_slice() {
        [_] => None,
        _ => from.frame(&bursts),
    };
    let (mut before, mut frames) = (0, Vec::new());
    for inputs in &bursts {
        let count = inputs.len() as u64;
        // The first photo sets the size.
        let mut size = None;
        let mut plan = Plan::default();
        // Kept packed: a long burst would fill the memory.
        let mut kept: Vec<Vec<u8>> = Vec::new();
        let mut small = 0;
        let mut ahead = VecDeque::new();
        for (i, input) in inputs.iter().enumerate() {
            progress(before + i as u64, total);
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
            if ahead.is_empty() {
                let next = &inputs[i..(i + AT_ONCE).min(inputs.len())];
                ahead.extend(from.read(next));
            }
            let Some(read) = ahead.pop_front() else {
                break;
            };
            match read {
                Ok(p) => {
                    small += u64::from(p.small);
                    let (w, h) = p.img.dimensions();
                    let (_, keep) = *size.get_or_insert_with(|| {
                        let out =
                            inside((w, h), *frame.get_or_insert(size_for(w, h, from.quality)));
                        // Closer than the photos, so from bigger ones; the
                        // shape stays exactly the frame's.
                        let (long, has) = (out.0.max(out.1), w.max(h));
                        let edge = ((f64::from(long) * KEPT) as u32).min(has);
                        let kept = fitted(out.0 * 2, out.1 * 2, edge);
                        (out, if has > long { kept } else { out })
                    });
                    let img = whole(&p.img, keep)?;
                    plan.add(input.at_ms, &img);
                    kept.push(pack(&img)?);
                }
                Err(Error::Catalog(e)) => return Err(e.into()),
                Err(e) => {
                    tracing::warn!(asset = %input.asset.0, "burst video: photo left out: {e}");
                }
            }
        }
        let used = kept.len() as u64;
        let mut done = before + count + (count - used);
        before += count * 2;
        let (Some((size, _)), Some(frame), true) = (size, frame, used >= 2) else {
            made.skipped += count;
            continue;
        };
        made.bursts += 1;
        made.photos += used;
        made.skipped += count - used;
        made.small += small;
        let sink: &mut Ffmpeg = match enc {
            Some(e) => e,
            None => enc.insert(Ffmpeg::start(&from.tools.ffmpeg, frame, FPS, out)?),
        };
        let mut sink = Framed { size: frame, sink };
        let mut again = |k: usize| {
            progress(done, total);
            done += 1;
            let jpeg = kept.get(k).ok_or(Error::Nothing)?;
            Ok(still::decode(jpeg, None)?.to_rgb8())
        };
        frames.push(write_frames(
            &mut again, &plan, size, speed, steady, cancel, &mut sink,
        )?);
    }
    made.seconds = frames.iter().sum::<u32>() as f32 / FPS as f32;
    Ok((made, frames))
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
        assert_eq!(size_for(6000, 4000, Quality::Hd), (1920, 1280));
        assert_eq!(size_for(4000, 6000, Quality::Hd), (1280, 1920));
        assert_eq!(size_for(1616, 1080, Quality::Hd), (1616, 1080));
        assert_eq!(size_for(801, 533, Quality::Hd), (802, 534));
        assert_eq!(size_for(6000, 4000, Quality::FourK), (3240, 2160));
        assert_eq!(size_for(4000, 6000, Quality::FourK), (2160, 3240));
        assert_eq!(size_for(6000, 3376, Quality::FourK), (3840, 2160));
        assert_eq!(size_for(2560, 1707, Quality::FourK), (2560, 1708));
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
    fn bursts_of_several_shapes_have_the_most_common_one() {
        let (wide, tall, small) = ((1920, 1280), (1280, 1920), (640, 426));
        assert_eq!(frame_of(&[tall, wide, wide]), Some(wide));
        assert_eq!(frame_of(&[tall, wide]), Some(tall), "the first of two");
        assert_eq!(frame_of(&[small, wide]), Some(wide), "the bigger of two");
        assert_eq!(frame_of(&[]), None);
        // An upright burst among wide ones: whole, black beside it.
        assert_eq!(inside((4000, 6000), wide), (853, 1280));
        assert_eq!(inside((6000, 4000), wide), wide);
        let mut out: Vec<RgbImage> = Vec::new();
        let mut sink = Framed {
            size: (600, 400),
            sink: &mut out,
        };
        let red = RgbImage::from_pixel(267, 400, Rgb([200, 0, 0]));
        sink.push(&red).unwrap();
        assert_eq!(out[0].dimensions(), (600, 400));
        assert_eq!(out[0].get_pixel(20, 200).0, [0, 0, 0]);
        assert_eq!(out[0].get_pixel(300, 0).0, [200, 0, 0]);
    }

    #[test]
    fn it_lasts_as_long_as_the_burst_did_or_longer_when_slowed() {
        // 3 a second: 20 frames each step, 40 over the photo left out.
        let at = [0, 333, 667, 1333];
        assert_eq!(frames(&at, 1.0), [0, 20, 40, 80]);
        assert_eq!(frames(&at, 0.5), [0, 40, 80, 160]);
        assert_eq!(frames(&[5, 6, 7], 1.0), [0, 1, 2]);
        assert!(frames(&[], 1.0).is_empty());
    }

    /// Seen as jitter: at 9 photos a second every third step was a frame
    /// shorter than the others.
    #[test]
    fn a_steady_pace_stays_steady_whatever_the_rate() {
        let at: Vec<i64> = (0..18).map(|k| k * 1000 / 9).collect();
        let steps = |p: Vec<f64>| -> Vec<f64> { p.windows(2).map(|w| w[1] - w[0]).collect() };
        let uneven = |s: Vec<f64>| {
            let (l, h) = s
                .iter()
                .fold((f64::MAX, 0.0f64), |(l, h), &v| (l.min(v), h.max(v)));
            h / l
        };
        assert!(uneven(steps(on_frames(&at, 1.0))) > 1.16);
        assert!(uneven(steps(places(&at, 1.0))) < 1.02);
        // It lasts as long as before.
        assert_eq!(places(&at, 1.0)[17].round() as u32, frames(&at, 1.0)[17]);
        // Closer together than the frames: one each.
        assert_eq!(places(&[5, 6, 7], 1.0), [0.0, 1.0, 2.0]);
        assert!(places(&[], 1.0).is_empty());
    }

    #[test]
    fn it_is_as_fast_as_asked_for_a_quick_burst_too() {
        assert_eq!(frames(&[0, 333, 667, 1333], 2.0), [0, 10, 20, 40]);
        // 40 a second for 1 second.
        let burst: Vec<Input> = (0..=40)
            .map(|k| Input {
                asset: AssetId(uuid::Uuid::new_v4()),
                at_ms: k * 25,
            })
            .collect();
        for (speed, last) in [(1.0, 60), (1.5, 40), (2.0, 30)] {
            let used = with_a_frame(&burst, speed);
            let at: Vec<i64> = used.iter().map(|i| i.at_ms).collect();
            assert_eq!(frames(&at, speed).last(), Some(&last), "{speed}");
        }
        assert_eq!(with_a_frame(&burst, 1.0), burst);
        // Two photos of one moment are still a video.
        let two = [
            burst[0],
            Input {
                at_ms: 1,
                ..burst[1]
            },
        ];
        assert_eq!(with_a_frame(&two, 2.0), two);
        assert!(with_a_frame(&[], 2.0).is_empty());
    }

    fn run(all: &[RgbImage], steady: bool) -> Vec<RgbImage> {
        let mut plan = Plan::default();
        for (i, p) in all.iter().enumerate() {
            plan.add(1_782_579_737_014 + i as i64 * 200, p);
        }
        let mut out: Vec<RgbImage> = Vec::new();
        let n = write_frames(
            &mut |k| Ok(all[k].clone()),
            &plan,
            all[0].dimensions(),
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
        assert_eq!(out.len(), 25);
        assert_eq!((&out[0], &out[12], &out[24]), (&all[0], &all[1], &all[2]));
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
