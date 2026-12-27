//! The line under each picture of an aircraft video: which aircraft it is,
//! and when (ADR-090).
//!
//! FFmpeg writes them, as a subtitle file of one line a second over black:
//! red where the letters are, green where their dark edge is. They are kept
//! as that and drawn on the pictures, so that they fade with them.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};

use image::RgbImage;

use crate::catalog::AircraftPhoto;
use crate::face_video::FaceVideoError as Error;

/// How high the strip the line is in is, and how far from the left edge, as
/// shares of the frame.
const STRIP: f32 = 0.09;
const LEFT: f32 = 0.022;
const LETTERS: f32 = 0.042;

/// `C-FTJP · Air Canada · Boeing 777-300ER · 6 May 2019`.
pub fn text(p: &AircraftPhoto) -> String {
    let day = chrono::NaiveDate::parse_from_str(&p.day, "%Y-%m-%d")
        .map_or_else(|_| p.day.clone(), |d| d.format("%-d %B %Y").to_string());
    [
        Some(p.registration.clone()),
        p.airline.clone(),
        p.aircraft_type.clone(),
        Some(day),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" · ")
}

/// A line ready to draw: how much of each pixel is letter and dark edge.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Line {
    w: u32,
    h: u32,
    px: Vec<[u8; 2]>,
}

impl Line {
    /// From a red and green strip, as wide as its letters go.
    fn of(strip: &[u8], w: u32) -> Self {
        let wide = w.max(1) as usize;
        let used = strip
            .chunks(3)
            .enumerate()
            .filter(|(_, p)| p.iter().any(|v| *v > 8))
            .map(|(i, _)| i % wide + 1)
            .max()
            .unwrap_or(0);
        let px: Vec<[u8; 2]> = strip
            .chunks(wide * 3)
            .flat_map(|row| row.chunks(3).take(used))
            .map(|p| match p {
                [r, g, ..] => [*r, *g],
                _ => [0, 0],
            })
            .collect();
        Self {
            w: used as u32,
            h: (strip.len() / 3 / wide) as u32,
            px,
        }
    }

    /// Draw it at the bottom left of `img`.
    pub fn draw(&self, img: &mut RgbImage) {
        let Some(top) = img.height().checked_sub(self.h) else {
            return;
        };
        for (i, [letter, edge]) in self.px.iter().enumerate() {
            let (x, y) = (i as u32 % self.w, top + i as u32 / self.w);
            if (*letter == 0 && *edge == 0) || x >= img.width() || y >= img.height() {
                continue;
            }
            let l = f32::from(*letter) / 255.0;
            // The edge lets a little of the picture through.
            let left = (1.0 - l - f32::from(*edge) / 255.0 * 0.75).max(0.0);
            for v in &mut img.get_pixel_mut(x, y).0 {
                *v = (f32::from(*v) * left + 255.0 * l).round().min(255.0) as u8;
            }
        }
    }
}

/// The subtitle file: line `k` in second `k`.
fn subtitles(lines: &[String], frame: (u32, u32), strip: u32) -> String {
    let high = frame.1 as f32;
    let font = if cfg!(target_os = "macos") {
        "Helvetica Neue"
    } else {
        "Segoe UI"
    };
    let mut s = format!(
        "[Script Info]\nScriptType: v4.00+\nPlayResX: {}\nPlayResY: {strip}\n\
         WrapStyle: 2\nScaledBorderAndShadow: yes\nYCbCr Matrix: None\n\n\
         [V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, \
         OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, \
         Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, \
         Encoding\nStyle: L,{font},{:.1},&H000000FF,&H000000FF,&H0000FF00,&H00000000,\
         -1,0,0,0,100,100,0,0,1,{:.1},0,1,{},0,{},1\n\n\
         [Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, \
         Text\n",
        frame.0,
        high * LETTERS,
        high * 0.0032,
        (frame.0 as f32 * LEFT).round(),
        (high * 0.022).round(),
    );
    let at = |t: usize| format!("{}:{:02}:{:02}.00", t / 3600, t / 60 % 60, t % 60);
    for (k, l) in lines.iter().enumerate() {
        // Braces and backslashes are orders in a subtitle, not text.
        let plain: String = l
            .chars()
            .map(|c| match c {
                '{' => '(',
                '}' => ')',
                '\\' => '/',
                c if c.is_control() => ' ',
                c => c,
            })
            .collect();
        s.push_str(&format!(
            "Dialogue: 0,{},{},L,,0,0,0,,{plain}\n",
            at(k),
            at(k + 1)
        ));
    }
    s
}

/// The lines, drawn for a video of `frame`. `ass` is the path of the
/// temporary subtitle file, which is removed again.
pub fn draw(
    ffmpeg: &Path,
    lines: &[String],
    frame: (u32, u32),
    ass: &Path,
) -> Result<Vec<Line>, Error> {
    if lines.is_empty() {
        return Ok(Vec::new());
    }
    let strip = ((frame.1 as f32 * STRIP / 2.0).round() as u32 * 2).max(2);
    std::fs::write(ass, subtitles(lines, frame, strip))?;
    let drawn = run(ffmpeg, lines.len(), (frame.0, strip), ass);
    let _ = std::fs::remove_file(ass);
    drawn
}

fn run(ffmpeg: &Path, n: usize, (w, h): (u32, u32), ass: &Path) -> Result<Vec<Line>, Error> {
    let bad = |what: &str| Error::Ffmpeg(format!("the captions: {what}"));
    // By its name alone, from its folder: a path would need escaping.
    let (Some(dir), Some(name)) = (ass.parent(), ass.file_name().and_then(|n| n.to_str())) else {
        return Err(bad("no temporary folder"));
    };
    let mut cmd = Command::new(std::path::absolute(ffmpeg)?);
    cmd.current_dir(dir)
        .args([
            "-hide_banner",
            "-v",
            "error",
            "-nostdin",
            "-f",
            "lavfi",
            "-i",
        ])
        .arg(format!("color=c=black:s={w}x{h}:r=1:d={n}"))
        .args(["-vf", &format!("format=rgb24,ass={name}")])
        .args(["-frames:v", &n.to_string()])
        .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    crate::probe::process::hide_window(&mut cmd);
    let mut child = cmd.spawn()?;
    let mut out = Vec::with_capacity(n);
    if let Some(mut from) = child.stdout.take() {
        let mut strip = vec![0; (w * h * 3) as usize];
        while out.len() < n && from.read_exact(&mut strip).is_ok() {
            out.push(Line::of(&strip, w));
        }
    }
    let status = child.wait()?;
    if !status.success() || out.len() < n {
        return Err(bad("FFmpeg could not write them"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::AssetId;
    use image::Rgb;

    #[test]
    fn a_line_says_which_aircraft_and_when() {
        let mut p = AircraftPhoto {
            asset: AssetId::new_random(),
            registration: "C-FTJP".into(),
            airline: Some("Air Canada".into()),
            aircraft_type: None,
            day: "2019-05-06".into(),
            time_ms: 0,
            name: String::new(),
            rating: 0,
        };
        assert_eq!(text(&p), "C-FTJP · Air Canada · 6 May 2019");
        p.day = "?".into();
        assert!(text(&p).ends_with(" · ?"));
    }

    #[test]
    fn each_line_has_its_second_and_no_orders() {
        let s = subtitles(&["a".into(), "{\\b1}x".into()], (1920, 1080), 98);
        assert!(s.contains("Dialogue: 0,0:00:00.00,0:00:01.00,L,,0,0,0,,a\n"));
        assert!(s.contains("0:00:01.00,0:00:02.00,L,,0,0,0,,(/b1)x\n"));
    }

    #[test]
    fn letters_are_white_with_a_dark_edge() {
        // Three pixels: letter, edge, nothing; two rows.
        let row = [255, 0, 0, 0, 255, 0, 0, 0, 0];
        let l = Line::of(&[row, row].concat(), 3);
        assert_eq!((l.w, l.h), (2, 2));
        let mut img = RgbImage::from_pixel(4, 4, Rgb([100; 3]));
        l.draw(&mut img);
        assert_eq!(img.get_pixel(0, 3).0, [255; 3]);
        assert_eq!(img.get_pixel(1, 2).0, [25; 3]);
        assert_eq!(img.get_pixel(2, 3).0, [100; 3]);
        assert_eq!(img.get_pixel(0, 1).0, [100; 3]);
        // Taller than the picture: nothing.
        l.draw(&mut RgbImage::new(4, 1));
    }
}
