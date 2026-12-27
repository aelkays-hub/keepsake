//! What the videos Keepsake makes of photos have in common (ADR-089): how
//! big they are, how pixels are read out of a photo, which picture of a
//! photo is big enough, and an encoder set for finished videos (the one of
//! [`super::video`] is for quick previews).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use image::RgbImage;

use super::recipe::Variant;
use super::source::{is_raw, locate, Source};
use super::video::{candidates, Encoder};
use super::{full, still, Cache, RenderError, RenderTools};
use crate::catalog::{AssetId, Catalog, MediaKind};
use crate::library::Library;
use crate::probe::exiftool::ExifTool;

/// How big a video is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Quality {
    /// 1080 square, or 1,920 on the long side.
    #[default]
    Hd,
    /// 2160 square, or as big as fits 3,840 × 2,160 (or that upright).
    FourK,
}

impl Quality {
    pub fn key(self) -> &'static str {
        match self {
            Self::Hd => "hd",
            Self::FourK => "4k",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        [Self::Hd, Self::FourK].into_iter().find(|q| q.key() == key)
    }

    /// The side of a square video.
    pub fn square(self) -> u32 {
        match self {
            Self::Hd => 1080,
            Self::FourK => 2160,
        }
    }

    /// The most a video that is not square has on its long and short side.
    pub fn within(self) -> (u32, u32) {
        match self {
            Self::Hd => (1920, 1920),
            Self::FourK => (3840, 2160),
        }
    }
}

/// `img` at (`x`, `y`) in pixels (pixel `i` is at `i`) from the sixteen
/// nearest, its edge going on beyond it: sharper than from four, which
/// loses a third of the fine detail each time.
pub(crate) fn sharp(img: &RgbImage, x: f32, y: f32) -> [f32; 3] {
    let (w, h) = (img.width() as isize, img.height() as isize);
    let (x0, y0) = (x.floor(), y.floor());
    let k = |t: f32| {
        let (t2, t3) = (t * t, t * t * t);
        [
            (-t3 + 2.0 * t2 - t) / 2.0,
            (3.0 * t3 - 5.0 * t2 + 2.0) / 2.0,
            (-3.0 * t3 + 4.0 * t2 + t) / 2.0,
            (t3 - t2) / 2.0,
        ]
    };
    let (kx, ky) = (k(x - x0), k(y - y0));
    let raw = img.as_raw();
    let mut out = [0.0f32; 3];
    let (left, top) = (x0 as isize - 1, y0 as isize - 1);
    if left >= 0 && top >= 0 && left + 4 <= w && top + 4 <= h {
        // Nearly every pixel: no edge to look out for.
        for (j, ky) in ky.iter().enumerate() {
            let at = ((top as usize + j) * w as usize + left as usize) * 3;
            let mut line = [0.0f32; 3];
            for (p, kx) in raw[at..at + 12].as_chunks::<3>().0.iter().zip(&kx) {
                (0..3).for_each(|c| line[c] += f32::from(p[c]) * kx);
            }
            (0..3).for_each(|c| out[c] += line[c] * ky);
        }
        return out.map(|v| v.clamp(0.0, 255.0));
    }
    for (j, ky) in ky.iter().enumerate() {
        let row = (y0 as isize + j as isize - 1).clamp(0, h - 1) * w;
        for (i, kx) in kx.iter().enumerate() {
            let at = ((row + (x0 as isize + i as isize - 1).clamp(0, w - 1)) * 3) as usize;
            (0..3).for_each(|c| out[c] += f32::from(raw[at + c]) * kx * ky);
        }
    }
    out.map(|v| v.clamp(0.0, 255.0))
}

/// How often each brightness is in each colour, added up, as shares.
fn shares(img: &RgbImage) -> [[f32; 256]; 3] {
    let mut n = [[0u32; 256]; 3];
    let step = (img.pixels().len() / 400_000).max(1);
    for p in img.pixels().step_by(step) {
        for (n, v) in n.iter_mut().zip(p.0) {
            n[usize::from(v)] += 1;
        }
    }
    n.map(|n| {
        let all = n.iter().sum::<u32>().max(1) as f32;
        let mut sum = 0;
        n.map(|v| {
            sum += v;
            sum as f32 / all
        })
    })
}

/// Give `img` the light and colours of `look`, the same photo as the camera
/// made it: a developed RAW is lit by its own rule, each a little
/// differently, which would flicker in a video. Fine detail stays.
pub fn like(img: &mut RgbImage, look: &RgbImage) {
    let (from, to) = (shares(img), shares(look));
    let curve = [0, 1, 2].map(|c| {
        let mut j = 0;
        let mut v: Vec<f32> = (0..256)
            .map(|i| {
                // Half of its own share counts, so that a plain colour
                // goes to the middle of what it is there.
                let before = if i > 0 { from[c][i - 1] } else { 0.0 };
                let want = (before + from[c][i]) / 2.0;
                while j < 255 && to[c][j] < want {
                    j += 1;
                }
                j as f32
            })
            .collect();
        // Even steps: a jump would show as an edge in a sky.
        for _ in 0..2 {
            v = (0..256usize)
                .map(|i| {
                    let r = 6.min(i).min(255 - i);
                    let part = &v[i - r..=i + r];
                    part.iter().sum::<f32>() / part.len() as f32
                })
                .collect();
        }
        v
    });
    for p in img.pixels_mut() {
        for (v, curve) in p.0.iter_mut().zip(&curve) {
            *v = curve[usize::from(*v)].round().clamp(0.0, 255.0) as u8;
        }
    }
}

/// Where a photo's picture can be read from, found before reading: that
/// takes the catalog, reading takes time and can be done side by side.
pub struct Found {
    preview: Option<PathBuf>,
    /// The developed RAW, when the viewer made one.
    developed: Option<PathBuf>,
    thumb: Option<PathBuf>,
    source: Result<Source, RenderError>,
    scratch: PathBuf,
}

/// A photo's picture. `small`: only its thumbnail could be read.
pub struct Taken {
    pub img: RgbImage,
    pub small: bool,
}

fn open(path: &Path) -> Result<RgbImage, RenderError> {
    Ok(still::decode(&std::fs::read(path)?, None)?.to_rgb8())
}

fn long(img: &RgbImage) -> u32 {
    img.width().max(img.height())
}

pub fn find(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    asset: AssetId,
) -> Result<Found, RenderError> {
    Ok(Found {
        preview: cache.lookup(cat, asset, Variant::Preview2560)?,
        developed: cache.lookup(cat, asset, Variant::FullRaw)?,
        thumb: cache.lookup(cat, asset, Variant::Thumb1024)?,
        source: locate(cat, lib, asset),
        scratch: cache.temp_path("frame")?,
    })
}

impl Found {
    /// The picture: the preview when `enough` of it (the whole picture is
    /// given), else the photo itself: of a RAW the camera's own picture in
    /// it, or when that is small the RAW developed, with its colours; the preview again when the photo cannot be read (its drive
    /// is unplugged), and at last the thumbnail.
    pub fn read(
        &self,
        tools: &RenderTools,
        exif: Option<&ExifTool>,
        enough: &dyn Fn(&RgbImage) -> bool,
    ) -> Result<Taken, RenderError> {
        let preview = self.preview.as_ref().and_then(|p| open(p).ok());
        if let Some(img) = preview {
            if enough(&img) {
                return Ok(Taken { img, small: false });
            }
            let full = self.full(tools, exif, Some(&img), enough);
            let img = match full {
                Ok(f) if long(&f) > long(&img) => f,
                _ => img,
            };
            return Ok(Taken { img, small: false });
        }
        match self.full(tools, exif, None, enough) {
            Ok(img) => Ok(Taken { img, small: false }),
            Err(e) => match &self.thumb {
                Some(p) => Ok(Taken {
                    img: open(p)?,
                    small: true,
                }),
                None => Err(e),
            },
        }
    }

    fn full(
        &self,
        tools: &RenderTools,
        exif: Option<&ExifTool>,
        look: Option<&RgbImage>,
        enough: &dyn Fn(&RgbImage) -> bool,
    ) -> Result<RgbImage, RenderError> {
        let src = match &self.source {
            Ok(s) => s,
            Err(e) => return Err(RenderError::Failed(e.to_string())),
        };
        if src.media_kind == MediaKind::Video || !is_raw(&src.still) {
            return Ok(still::picture(src, tools, exif, &self.scratch)?.to_rgb8());
        }
        // Some cameras put their own full-size picture in the RAW, others
        // (the A7 III) one of 1,616 pixels.
        let camera = still::picture(src, tools, exif, &self.scratch)
            .ok()
            .map(|i| i.to_rgb8());
        match camera {
            Some(c) if enough(&c) => return Ok(c),
            _ => {}
        }
        let look = look.or(camera.as_ref());
        let made = self.developed.as_ref().and_then(|p| open(p).ok());
        let raw = match made {
            Some(i) => Ok(i),
            None => full::decode_raw(&tools.dcraw, &src.still).map(|i| i.to_rgb8()),
        };
        match (raw, look) {
            (Ok(mut img), Some(look)) => {
                let wide = |i: &RgbImage| i.width() >= i.height();
                if wide(&img) != wide(look) {
                    // Turned by another rule: the camera's is right.
                    return Ok(look.clone());
                }
                like(&mut img, look);
                Ok(img)
            }
            (Ok(img), None) => Ok(img),
            (Err(_), Some(look)) => Ok(look.clone()),
            (Err(e), None) => Err(e),
        }
    }
}

/// Megabits a second for `size` at `fps`: enough that a photo stays as
/// sharp as it is.
fn mbps(size: (u32, u32), fps: u32) -> u32 {
    let px = f64::from(size.0) * f64::from(size.1) * f64::from(fps);
    ((px * 0.2 / 1e6).round() as u32).clamp(12, 60)
}

/// The same encoder with the settings of a finished video.
fn finished(e: &Encoder, size: (u32, u32), fps: u32) -> Encoder {
    let m = mbps(size, fps);
    let mut args: Vec<String> = match e.name.as_str() {
        "h264_nvenc" => vec!["-preset", "p6", "-rc", "vbr"],
        "h264_amf" => vec!["-quality", "quality", "-rc", "vbr_peak"],
        "h264_qsv" => vec!["-preset", "slow"],
        _ => vec![],
    }
    .into_iter()
    .map(str::to_owned)
    .collect();
    if e.name != "libopenh264" && e.name != "h264_mf" {
        args.extend(["-profile:v".into(), "high".into()]);
        args.extend(["-maxrate".into(), format!("{}M", m * 3 / 2)]);
        args.extend(["-bufsize".into(), format!("{}M", m * 2)]);
    }
    args.extend(["-b:v".into(), format!("{m}M")]);
    Encoder {
        name: e.name.clone(),
        args,
        pix_fmt: e.pix_fmt.clone(),
    }
}

/// From full-range RGB to what an HD player expects, and saying so: without
/// it, players guess, and reds and skin come out wrong.
pub fn colours(pix_fmt: &str) -> String {
    format!(
        "scale=out_color_matrix=bt709:out_range=tv,format={pix_fmt},\
         setparams=colorspace=bt709:color_primaries=bt709:color_trc=bt709:range=tv"
    )
}

fn works(ffmpeg: &Path, e: &Encoder, size: (u32, u32), fps: u32) -> bool {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-v", "error", "-nostdin", "-f", "lavfi"]);
    cmd.args(["-i", &format!("color=s={}x{}:r={fps}", size.0, size.1)]);
    cmd.args(["-frames:v", "5", "-vf", &colours(&e.pix_fmt)]);
    cmd.args(["-c:v", &e.name]).args(&e.args);
    cmd.args(["-f", "null", "-"]);
    crate::probe::process::run("ffmpeg", cmd, Duration::from_secs(20)).is_ok_and(|o| o.success)
}

/// The first encoder that makes a video of this size on this computer: a
/// graphics card can have one that does not go up to 4K.
pub fn encoder(ffmpeg: &Path, size: (u32, u32), fps: u32) -> Result<Encoder, RenderError> {
    let e = candidates()
        .iter()
        .map(|e| finished(e, size, fps))
        .find(|e| works(ffmpeg, e, size, fps))
        .ok_or_else(|| {
            RenderError::Failed(format!(
                "no video encoder on this computer makes {} × {}",
                size.0, size.1
            ))
        })?;
    tracing::info!(encoder = %e.name, ?size, fps, "video encoder");
    Ok(e)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    /// Fine stripes and dots.
    fn fine(w: u32, h: u32) -> RgbImage {
        RgbImage::from_fn(w, h, |x, y| {
            let v = 128.0 + 60.0 * (x as f32 * 1.3).sin() + 40.0 * (y as f32 * 1.1).cos();
            Rgb([v as u8; 3])
        })
    }

    fn spread(v: &[f32]) -> f32 {
        let m = v.iter().sum::<f32>() / v.len() as f32;
        v.iter().map(|x| (x - m).powi(2)).sum::<f32>() / v.len() as f32
    }

    #[test]
    fn a_picture_read_between_its_pixels_stays_sharp() {
        let img = fine(200, 200);
        assert_eq!(
            sharp(&img, 50.0, 60.0)[0],
            f32::from(img.get_pixel(50, 60).0[0])
        );
        let at: Vec<(f32, f32)> = (0..3600)
            .map(|i| (20.5 + (i % 60) as f32, 20.5 + (i / 60) as f32))
            .collect();
        let four = |x: f32, y: f32| crate::bursts::motion::pixel(&img, x, y)[0];
        let a: Vec<f32> = at.iter().map(|&(x, y)| sharp(&img, x, y)[0]).collect();
        let b: Vec<f32> = at.iter().map(|&(x, y)| four(x, y)).collect();
        assert!(spread(&a) > spread(&b) * 1.2);
    }

    #[test]
    fn a_developed_photo_gets_the_cameras_light_and_keeps_its_detail() {
        let scene = |x: u32, y: u32, n: u32| (40 + (x * 150 / n + y * 40 / n)) as f32;
        let look = RgbImage::from_fn(200, 200, |x, y| {
            let v = scene(x, y, 200);
            Rgb([v as u8, (v * 0.9) as u8, (v * 0.7) as u8])
        });
        let mut img = RgbImage::from_fn(600, 600, |x, y| {
            let v = scene(x, y, 600) * 0.6 + if x % 2 == 0 { 6.0 } else { 0.0 };
            Rgb([v as u8; 3])
        });
        like(&mut img, &look);
        let mean = |i: &RgbImage, c: usize| {
            i.pixels().map(|p| f64::from(p.0[c])).sum::<f64>() / i.pixels().len() as f64
        };
        for c in 0..3 {
            assert!((mean(&img, c) - mean(&look, c)).abs() < 3.0, "colour {c}");
        }
        let (a, b) = (img.get_pixel(300, 300).0[0], img.get_pixel(301, 300).0[0]);
        assert!(a > b + 5, "the stripes are still there: {a} {b}");
    }

    #[test]
    fn a_finished_video_gets_more_than_a_preview() {
        assert_eq!(mbps((1080, 1080), 30), 12);
        assert_eq!(mbps((1920, 1280), 60), 29);
        assert_eq!(mbps((3240, 2160), 60), 60);
        for e in candidates() {
            let f = finished(&e, (1920, 1280), 60);
            assert!(f.args.ends_with(&["-b:v".into(), "29M".into()]), "{f:?}");
        }
        for q in [Quality::Hd, Quality::FourK] {
            assert_eq!(Quality::from_key(q.key()), Some(q));
        }
        assert_eq!(Quality::from_key("8k"), None);
    }
}
