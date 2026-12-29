//! Making the face video (ADR-077): each day's photo is read (the 2560 px
//! preview when it is big enough for the face, else the photo itself,
//! ADR-089), turned, scaled and cropped so the eyes land in the same place
//! ([`line_up`]), and the days follow one another with a short blend
//! ([`write_frames`]). Frames go straight to ffmpeg's H.264 encoder (the
//! graphics card's where it works, [`film::encoder`]), into a
//! temporary file that becomes the video only when it is complete.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use image::{DynamicImage, RgbImage};

use super::{light, small, FaceVideoError};
use crate::ai::faces::align::{similarity, Similarity, TEMPLATE};
use crate::catalog::{AssetId, Catalog};
use crate::library::Library;
use crate::probe::exiftool::{path_arg, ExifTool};
use crate::render::film::{self, Quality};
use crate::render::video::Encoder;
use crate::render::{still, Cache, RenderTools};

/// Frames per second.
pub const FPS: u32 = 30;
/// The distance between the eyes, as a share of the width.
pub const EYE_SHARE: f32 = 0.18;
/// How far down the eyes are, as a share of the height.
pub const EYE_LINE: f32 = 0.42;
/// The share of a day's frames spent blending into it from the day before.
pub const BLEND_SHARE: f32 = 0.35;

/// Frames for one day: at least two, so a blend fits.
pub fn frames_per_day(seconds: f32, fps: u32) -> u32 {
    ((seconds * fps as f32).round() as u32).max(2)
}

/// Of a day's `n` frames, how many blend in from the day before.
pub fn blend_frames(n: u32) -> u32 {
    if n < 2 {
        return 0;
    }
    ((n as f32 * BLEND_SHARE).round() as u32).clamp(1, n - 1)
}

/// The video's length in seconds for `days` days.
pub fn length_s(days: usize, seconds: f32) -> f32 {
    days as f32 * frames_per_day(seconds, FPS) as f32 / FPS as f32
}

/// Where the 5 landmarks go in a `size` × `size` frame: the recogniser's
/// template, scaled so the eyes are [`EYE_SHARE`] of the width apart, its
/// eyes centred across and [`EYE_LINE`] down.
pub fn target(size: u32) -> [[f32; 2]; 5] {
    let s = size as f32;
    let [r, l] = [TEMPLATE[0], TEMPLATE[1]];
    let eye_gap = ((l[0] - r[0]).powi(2) + (l[1] - r[1]).powi(2)).sqrt();
    let k = s * EYE_SHARE / eye_gap;
    let mid = [(r[0] + l[0]) / 2.0, (r[1] + l[1]) / 2.0];
    TEMPLATE.map(|[x, y]| [s / 2.0 + (x - mid[0]) * k, s * EYE_LINE + (y - mid[1]) * k])
}

/// How much `landmarks` (in `img`'s pixels) must be enlarged to fit
/// [`target`]: above 1 the face is smaller than it will show.
pub fn enlargement(landmarks: &[[f32; 2]; 5], size: u32) -> Option<f32> {
    Some(similarity(landmarks, &target(size))?.scale())
}

/// The frame: `img` turned, scaled and cropped so the face's landmarks (in
/// `img`'s pixels) land on [`target`]; black outside the picture. A big
/// picture is first made smaller with a good filter, so the frame is not
/// grainy. `None` if the landmarks are all in one place.
pub fn line_up(img: &RgbImage, landmarks: &[[f32; 2]; 5], size: u32) -> Option<RgbImage> {
    straightened(img, landmarks, &target(size), size)
}

/// [`line_up`] with the landmarks landing on `to`.
pub(super) fn straightened(
    img: &RgbImage,
    landmarks: &[[f32; 2]; 5],
    to: &[[f32; 2]; 5],
    size: u32,
) -> Option<RgbImage> {
    let t = similarity(landmarks, to)?;
    let scale = t.scale();
    if scale < 0.8 {
        // Only the part that shows, and a little around it, is made smaller.
        let s = size as f32;
        let mut corners = [[0.0f32; 2]; 4];
        for (c, at) in corners
            .iter_mut()
            .zip([[0.0, 0.0], [s, 0.0], [0.0, s], [s, s]])
        {
            *c = t.invert(at)?;
        }
        let around = 8.0 / scale.max(0.01);
        let span = |axis: usize, end: u32| {
            let lo = corners.iter().map(|c| c[axis]).fold(f32::MAX, f32::min) - around;
            let hi = corners.iter().map(|c| c[axis]).fold(f32::MIN, f32::max) + around;
            let lo = (lo.max(0.0) as u32).min(end.saturating_sub(1));
            let hi = (hi.max(0.0).ceil() as u32).clamp(lo + 1, end.max(lo + 1));
            (lo, hi - lo)
        };
        let (x0, w) = span(0, img.width());
        let (y0, h) = span(1, img.height());
        let part = image::imageops::crop_imm(img, x0, y0, w, h).to_image();
        let long = ((w.max(h) as f32 * scale * 1.25).ceil() as u32).max(1);
        if let Ok(small) = still::fit(&DynamicImage::ImageRgb8(part), long) {
            let small = small.to_rgb8();
            let kx = small.width() as f32 / w as f32;
            let ky = small.height() as f32 / h as f32;
            let lm = landmarks.map(|[x, y]| [(x - x0 as f32) * kx, (y - y0 as f32) * ky]);
            return placed(&small, &similarity(&lm, to)?, size);
        }
    }
    placed(img, &t, size)
}

/// The `size` × `size` picture `t` makes of `img`, sharp; black outside it.
fn placed(img: &RgbImage, t: &Similarity, size: u32) -> Option<RgbImage> {
    let (w, h) = (img.width() as f32, img.height() as f32);
    let mut out = RgbImage::new(size, size);
    for (u, v, px) in out.enumerate_pixels_mut() {
        let [x, y] = t.invert([u as f32, v as f32])?;
        if x > -0.5 && y > -0.5 && x < w - 0.5 && y < h - 0.5 {
            px.0 = film::sharp(img, x, y).map(|c| c.round() as u8);
        }
    }
    Some(out)
}

/// `a` with `alpha` of `b` over it (0: all `a`; 1: all `b`).
pub fn blend(a: &RgbImage, b: &RgbImage, alpha: f32) -> RgbImage {
    let al = alpha.clamp(0.0, 1.0);
    let mut out = a.clone();
    for (o, q) in out.pixels_mut().zip(b.pixels()) {
        for c in 0..3 {
            let v = f32::from(o.0[c]) * (1.0 - al) + f32::from(q.0[c]) * al;
            o.0[c] = v.round().clamp(0.0, 255.0) as u8;
        }
    }
    out
}

/// Where frames go: the encoder, or a list in tests.
pub trait FrameSink {
    fn push(&mut self, frame: &RgbImage) -> Result<(), FaceVideoError>;
}

impl FrameSink for Vec<RgbImage> {
    fn push(&mut self, frame: &RgbImage) -> Result<(), FaceVideoError> {
        self.push(frame.clone());
        Ok(())
    }
}

/// Write the days' frames: each day `n` frames, the first [`blend_frames`]
/// of them (not the first day's) blending in from the day before. `pics`
/// gives each day's lined-up frame, or `None` for a day that could not be
/// read (skipped). Returns how many days were written.
pub fn write_frames(
    pics: impl IntoIterator<Item = Option<RgbImage>>,
    seconds: f32,
    sink: &mut dyn FrameSink,
) -> Result<u64, FaceVideoError> {
    let n = frames_per_day(seconds, FPS);
    let b = blend_frames(n);
    let mut prev: Option<RgbImage> = None;
    let mut written = 0;
    for cur in pics.into_iter().flatten() {
        let mut hold = n;
        if let Some(p) = &prev {
            for j in 0..b {
                sink.push(&blend(p, &cur, (j + 1) as f32 / (b + 1) as f32))?;
            }
            hold = n - b;
        }
        for _ in 0..hold {
            sink.push(&cur)?;
        }
        written += 1;
        prev = Some(cur);
    }
    Ok(written)
}

/// One day of the video: the photo and its face's landmarks (0–1 of the
/// picture).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Input {
    pub asset: AssetId,
    pub landmarks: [[f32; 2]; 5],
}

/// The day's frame, `size` square: from the preview when the face is as big
/// in it as in the frame, else from the photo itself.
#[allow(clippy::too_many_arguments)]
pub fn frame_of(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    exif: Option<&ExifTool>,
    input: &Input,
    size: u32,
) -> Result<RgbImage, FaceVideoError> {
    frame_at(cat, lib, cache, tools, exif, input, size).map(|(f, _)| f)
}

/// [`frame_of`], and how many times the photo was enlarged for it.
#[allow(clippy::too_many_arguments)]
fn frame_at(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    exif: Option<&ExifTool>,
    input: &Input,
    size: u32,
) -> Result<(RgbImage, f32), FaceVideoError> {
    let px = |img: &RgbImage| {
        let (w, h) = (img.width() as f32, img.height() as f32);
        input.landmarks.map(|[x, y]| [x * w, y * h])
    };
    let enough = |img: &RgbImage| enlargement(&px(img), size).is_some_and(|s| s <= 1.0);
    let img = film::find(cat, lib, cache, input.asset)?
        .read(tools, exif, &enough)?
        .img;
    let lm = px(&img);
    line_up(&img, &lm, size)
        .zip(enlargement(&lm, size))
        .ok_or_else(|| FaceVideoError::Ffmpeg("the face could not be lined up".into()))
}

/// The encoder, fed raw frames on its standard input.
pub struct Ffmpeg {
    child: Child,
    stdin: Option<ChildStdin>,
    errors: Option<std::thread::JoinHandle<String>>,
    part: PathBuf,
}

/// The ffmpeg arguments: raw RGB frames of `size` (width, height) in, H.264 MP4 out
/// (no sound yet), one keyframe a second, ready to play while loading.
pub fn ffmpeg_args(e: &Encoder, size: (u32, u32), fps: u32, out: &str) -> Vec<String> {
    let mut a: Vec<String> = [
        "-hide_banner",
        "-v",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        &format!("{}x{}", size.0, size.1),
        "-framerate",
        &fps.to_string(),
        "-i",
        "-",
        "-an",
        "-vf",
        &film::colours(&e.pix_fmt),
        "-c:v",
        &e.name,
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    a.extend(e.args.iter().cloned());
    a.extend(
        [
            "-g",
            &fps.to_string(),
            "-movflags",
            "+faststart",
            "-f",
            "mp4",
            "-y",
            out,
        ]
        .iter()
        .map(|s| s.to_string()),
    );
    a
}

/// The temporary file next to `out` that becomes it when complete.
pub fn part_path(out: &Path) -> PathBuf {
    let mut name = out.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    out.with_file_name(name)
}

impl Ffmpeg {
    /// Ready for frames of `size` (width, height; both even).
    pub fn start(
        ffmpeg: &Path,
        size: (u32, u32),
        fps: u32,
        out: &Path,
    ) -> Result<Self, FaceVideoError> {
        let e = film::encoder(ffmpeg, size, fps)?;
        let part = part_path(out);
        let mut cmd = Command::new(ffmpeg);
        cmd.args(ffmpeg_args(
            &e,
            size,
            fps,
            &path_arg(&part).map_err(|e| FaceVideoError::Ffmpeg(e.to_string()))?,
        ))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
        crate::probe::process::hide_window(&mut cmd);
        let mut child = cmd.spawn()?;
        let stdin = child.stdin.take();
        let errors = child.stderr.take().map(|mut s| {
            std::thread::spawn(move || {
                let mut t = String::new();
                let _ = s.read_to_string(&mut t);
                t
            })
        });
        Ok(Self {
            child,
            stdin,
            errors,
            part,
        })
    }

    fn error_text(&mut self) -> String {
        self.errors
            .take()
            .and_then(|h| h.join().ok())
            .unwrap_or_default()
            .trim()
            .to_owned()
    }

    /// Finish the video and move it to `out`.
    pub fn finish(self, out: &Path) -> Result<(), FaceVideoError> {
        let part = self.close()?;
        std::fs::rename(part, out)?;
        Ok(())
    }

    /// Finish the video, put the sound `samples` under it
    /// ([`crate::bursts::sound::join`]) and move it to `out`.
    pub fn finish_with_sound(
        self,
        ffmpeg: &Path,
        samples: &[f32],
        out: &Path,
    ) -> Result<(), FaceVideoError> {
        let silent = self.close()?;
        let part = part_path(&silent);
        let done = crate::bursts::sound::join(ffmpeg, &silent, samples, &part)
            .and_then(|()| Ok(std::fs::rename(&part, out)?));
        let _ = std::fs::remove_file(&silent);
        if done.is_err() {
            let _ = std::fs::remove_file(&part);
        }
        done
    }

    /// Finish the part file, which is left where it is.
    fn close(mut self) -> Result<PathBuf, FaceVideoError> {
        drop(self.stdin.take());
        let status = self.child.wait()?;
        let text = self.error_text();
        if !status.success() {
            let _ = std::fs::remove_file(&self.part);
            return Err(FaceVideoError::Ffmpeg(if text.is_empty() {
                format!("ffmpeg stopped ({status})")
            } else {
                text
            }));
        }
        Ok(self.part)
    }

    /// Stop and remove the unfinished file.
    pub fn abandon(mut self) {
        drop(self.stdin.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = self.error_text();
        let _ = std::fs::remove_file(&self.part);
    }
}

impl FrameSink for Ffmpeg {
    fn push(&mut self, frame: &RgbImage) -> Result<(), FaceVideoError> {
        let Some(stdin) = self.stdin.as_mut() else {
            return Err(FaceVideoError::Ffmpeg("the encoder is closed".into()));
        };
        if let Err(e) = stdin.write_all(frame.as_raw()) {
            let text = self.error_text();
            return Err(FaceVideoError::Ffmpeg(if text.is_empty() {
                e.to_string()
            } else {
                text
            }));
        }
        Ok(())
    }
}

/// What was made.
#[derive(Debug, Clone, PartialEq)]
pub struct Made {
    pub path: PathBuf,
    /// Days in the video.
    pub days: u64,
    /// Days whose photo could not be read (left out).
    pub skipped: u64,
    pub seconds: f32,
}

/// The usual light on the face in `inputs`, from their thumbnails.
fn usual_light(cat: &mut Catalog, cache: &Cache, inputs: &[Input]) -> Option<light::Light> {
    let seen: Vec<light::Light> = inputs
        .iter()
        .filter_map(|i| {
            let img = crate::ai::analyze::thumbnail(cat, cache, i.asset).ok()?;
            let img = img.into_rgb8();
            let (w, h) = (img.width() as f32, img.height() as f32);
            light::of(&img, &i.landmarks.map(|[x, y]| [x * w, y * h]))
        })
        .collect();
    light::usual(&seen)
}

/// Make the video of `inputs` (oldest first) at `out`; `even`: with the
/// light evened out between the pictures ([`light`]); `smaller`: photos
/// enlarged too much are shown smaller ([`small`]). `progress(done,
/// total)` after each day; `cancel` stops it and removes the unfinished
/// file. Photos that cannot be read are left out and counted.
#[allow(clippy::too_many_arguments)]
pub fn make(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    inputs: &[Input],
    seconds: f32,
    quality: Quality,
    even: bool,
    smaller: bool,
    out: &Path,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<Made, FaceVideoError> {
    if inputs.is_empty() {
        return Err(FaceVideoError::Nothing);
    }
    let size = quality.square();
    let mut enc = Ffmpeg::start(&tools.ffmpeg, (size, size), FPS, out)?;
    let exif = ExifTool::start(&tools.exiftool, Duration::from_secs(30)).ok();
    let usual = if even {
        usual_light(cat, cache, inputs)
    } else {
        None
    };
    let total = inputs.len() as u64;
    let mut skipped = 0u64;
    let mut stopped = false;
    let mut failed: Option<FaceVideoError> = None;
    {
        let pics = inputs.iter().enumerate().map_while(|(i, input)| {
            if cancel.load(Ordering::Relaxed) {
                stopped = true;
                return None;
            }
            progress(i as u64, total);
            match frame_at(cat, lib, cache, tools, exif.as_ref(), input, size) {
                Ok((mut f, scale)) => {
                    if let Some(u) = &usual {
                        light::even(&mut f, u);
                    }
                    if smaller {
                        f = small::smaller(f, scale);
                    }
                    Some(Some(f))
                }
                Err(FaceVideoError::Catalog(e)) => {
                    failed = Some(e.into());
                    None
                }
                Err(e) => {
                    tracing::warn!(asset = %input.asset.0, "face video: photo left out: {e}");
                    skipped += 1;
                    Some(None)
                }
            }
        });
        let written = write_frames(pics, seconds, &mut enc);
        match written {
            Ok(_) => {}
            Err(e) => {
                enc.abandon();
                return Err(e);
            }
        }
    }
    if stopped {
        enc.abandon();
        return Err(FaceVideoError::Cancelled);
    }
    if let Some(e) = failed {
        enc.abandon();
        return Err(e);
    }
    let days = total - skipped;
    if days == 0 {
        enc.abandon();
        return Err(FaceVideoError::Nothing);
    }
    enc.finish(out)?;
    progress(total, total);
    Ok(Made {
        path: out.to_path_buf(),
        days,
        skipped,
        seconds: length_s(days as usize, seconds),
    })
}

/// A plain picture with a white dot at each landmark, for tests.
#[cfg(test)]
fn dots(w: u32, h: u32, lm: &[[f32; 2]; 5]) -> RgbImage {
    use image::Rgb;
    let mut img = RgbImage::from_pixel(w, h, Rgb([40, 40, 40]));
    for [x, y] in lm {
        for dy in -15i32..=15 {
            for dx in -15i32..=15 {
                let (px, py) = (*x as i32 + dx, *y as i32 + dy);
                if px >= 0 && py >= 0 && (px as u32) < w && (py as u32) < h {
                    img.put_pixel(px as u32, py as u32, Rgb([255, 255, 255]));
                }
            }
        }
    }
    img
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    #[test]
    fn the_eyes_land_in_the_same_place() {
        let t = target(1080);
        let eye_y = (t[0][1] + t[1][1]) / 2.0;
        assert!((eye_y - 1080.0 * EYE_LINE).abs() < 0.5, "{t:?}");
        assert!(((t[1][0] - t[0][0]) - 1080.0 * EYE_SHARE).abs() < 1.0);
        assert!(((t[0][0] + t[1][0]) / 2.0 - 1080.0 / 2.0).abs() < 0.5);
    }

    #[test]
    fn a_tilted_face_in_a_big_photo_is_lined_up() {
        // The template turned 20°, 8 times as big, in a 4000 × 3000 photo.
        let (s, th) = (8.0f32, 20f32.to_radians());
        let lm = TEMPLATE.map(|[x, y]| {
            [
                s * (th.cos() * x - th.sin() * y) + 2000.0,
                s * (th.sin() * x + th.cos() * y) + 1000.0,
            ]
        });
        let img = dots(4000, 3000, &lm);
        let f = line_up(&img, &lm, 360).unwrap();
        assert_eq!(f.dimensions(), (360, 360));
        for [x, y] in target(360) {
            let p = f.get_pixel(x.round() as u32, y.round() as u32).0;
            assert!(p[0] > 150, "landmark at ({x}, {y}) is {p:?}");
        }
    }

    #[test]
    fn days_blend_into_one_another() {
        let a = RgbImage::from_pixel(4, 4, Rgb([0, 0, 0]));
        let b = RgbImage::from_pixel(4, 4, Rgb([200, 200, 200]));
        let mut out: Vec<RgbImage> = Vec::new();
        let n = write_frames([Some(a), None, Some(b)], 0.2, &mut out).unwrap();
        assert_eq!(n, 2);
        let per = frames_per_day(0.2, FPS) as usize;
        assert_eq!(per, 6);
        assert_eq!(out.len(), 2 * per, "a skipped day adds no frames");
        let v: Vec<u8> = out.iter().map(|f| f.get_pixel(0, 0).0[0]).collect();
        // Day one held, then a blend rising to day two, then day two held.
        assert_eq!(&v[..per], &[0; 6]);
        let bl = blend_frames(6) as usize;
        assert_eq!(bl, 2);
        assert!(
            v[per] > 0 && v[per] < v[per + 1] && v[per + 1] < 200,
            "{v:?}"
        );
        assert!(v[per + bl..].iter().all(|&x| x == 200), "{v:?}");
    }

    #[test]
    fn the_length_follows_the_time_per_day() {
        assert!((length_s(365, 0.2) - 73.0).abs() < 0.01);
        assert_eq!(frames_per_day(0.01, FPS), 2);
        assert_eq!(blend_frames(2), 1);
    }

    #[test]
    fn the_encoder_gets_raw_square_frames_and_writes_mp4() {
        let e = Encoder {
            name: "libopenh264".into(),
            args: vec!["-b:v".into(), "4M".into()],
            pix_fmt: "yuv420p".into(),
        };
        let a = ffmpeg_args(&e, (1080, 1080), 30, "out.mp4.part");
        let s = a.join(" ");
        assert!(s.contains("-f rawvideo -pix_fmt rgb24 -s 1080x1080 -framerate 30 -i -"));
        assert!(s.contains("-an"));
        assert!(s.contains("-c:v libopenh264 -b:v 4M -g 30"));
        assert!(s.ends_with("-f mp4 -y out.mp4.part"));
        assert_eq!(
            part_path(Path::new("C:/v/Sara.mp4")),
            Path::new("C:/v/Sara.mp4.part")
        );
    }
}
