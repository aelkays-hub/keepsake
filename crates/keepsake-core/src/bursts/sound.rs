//! A sound under a burst's video (ADR-087): a built-in recording of a plane
//! passing, or one of the user's own, from a sound file or a video.
//!
//! Every burst of the video has a pass of its own: the loudest moment of the
//! sound is in the middle of it, and it fades in and out at its ends. The
//! sound runs forwards at its own speed whatever the video does. The user's
//! file is only read.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::face_video::render::FPS;
use crate::face_video::FaceVideoError as Error;
use crate::probe::exiftool::path_arg;

/// Samples a second, of each of the two channels.
pub const RATE: usize = 48_000;
const PER_FRAME: usize = RATE / FPS as usize;
/// This much of a file of the user's is read, from its start (seconds).
pub const LONGEST_S: usize = 180;
/// How loud a sound is judged over (samples).
const WINDOW: usize = RATE / 2;

/// A recording that comes with Keepsake: 24 seconds around its loudest
/// moment. All are CC0; `docs/DECISIONS.md` (ADR-087) says where they are
/// from.
#[derive(Debug, PartialEq, Eq)]
pub struct BuiltIn {
    pub key: &'static str,
    mp3: &'static [u8],
}

pub static BUILT_IN: [BuiltIn; 5] = [
    BuiltIn {
        key: "airliner",
        mp3: include_bytes!("sounds/airliner.mp3"),
    },
    BuiltIn {
        key: "landing",
        mp3: include_bytes!("sounds/landing.mp3"),
    },
    BuiltIn {
        key: "airshow",
        mp3: include_bytes!("sounds/airshow.mp3"),
    },
    BuiltIn {
        key: "turboprop",
        mp3: include_bytes!("sounds/turboprop.mp3"),
    },
    BuiltIn {
        key: "propeller",
        mp3: include_bytes!("sounds/propeller.mp3"),
    },
];

/// Where a sound is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    BuiltIn(&'static BuiltIn),
    /// A sound file, or a video with sound.
    File(PathBuf),
}

impl Source {
    /// The built-in recording `key`.
    pub fn built_in(key: &str) -> Option<Self> {
        BUILT_IN.iter().find(|b| b.key == key).map(Self::BuiltIn)
    }

    fn name(&self) -> String {
        match self {
            Self::BuiltIn(b) => b.key.to_owned(),
            Self::File(p) => p
                .file_name()
                .unwrap_or(p.as_os_str())
                .to_string_lossy()
                .into_owned(),
        }
    }
}

/// The sound chosen for a video, and how loud (0 to 1).
#[derive(Debug, Clone, PartialEq)]
pub struct Sound {
    pub source: Source,
    pub volume: f32,
}

/// A sound that was read: its samples, left and right.
pub struct Track {
    samples: Vec<[f32; 2]>,
    /// A plane passing: it comes nearer and goes away again.
    passes: bool,
    volume: f32,
}

fn failed(e: impl ToString) -> Error {
    Error::Ffmpeg(e.to_string())
}

/// Run `cmd` with `input` on its standard input, and give what it wrote.
fn run(mut cmd: Command, input: &[u8]) -> Result<Vec<u8>, Error> {
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::probe::process::hide_window(&mut cmd);
    let mut child = cmd.spawn()?;
    let stdin = child.stdin.take();
    // Written beside the reading, or both would wait for one another. What
    // goes wrong with it shows in how ffmpeg ends.
    let out = std::thread::scope(|s| {
        s.spawn(move || stdin.map(|mut i| i.write_all(input)));
        child.wait_with_output()
    })?;
    if !out.status.success() {
        return Err(failed(String::from_utf8_lossy(&out.stderr).trim()));
    }
    Ok(out.stdout)
}

impl Track {
    /// Read `sound`. An error says so when there is none in the file.
    pub fn read(ffmpeg: &Path, sound: &Sound) -> Result<Self, Error> {
        let none = || Error::NoSound(sound.source.name());
        let (from, input) = match &sound.source {
            Source::BuiltIn(b) => ("-".to_owned(), b.mp3),
            Source::File(p) if !p.is_file() => return Err(none()),
            Source::File(p) => (path_arg(p).map_err(failed)?, &[][..]),
        };
        let mut cmd = Command::new(ffmpeg);
        cmd.args(["-hide_banner", "-v", "error", "-i", &from]);
        cmd.args(["-map", "0:a:0", "-t", &LONGEST_S.to_string()]);
        cmd.args(["-f", "f32le", "-ac", "2", "-ar", &RATE.to_string(), "-"]);
        let raw = run(cmd, input).map_err(|e| {
            tracing::warn!("burst video: no sound read: {e}");
            none()
        })?;
        let value = |b: &[u8]| {
            let v = f32::from_le_bytes([b[0], b[1], b[2], b[3]]);
            if v.is_finite() {
                v
            } else {
                0.0
            }
        };
        let samples: Vec<[f32; 2]> = raw
            .chunks(8)
            .filter(|b| b.len() == 8)
            .map(|b| [value(&b[..4]), value(&b[4..])])
            .collect();
        if samples.iter().all(|s| s[0].abs().max(s[1].abs()) < 1e-4) {
            return Err(none());
        }
        Ok(Self {
            samples,
            passes: matches!(sound.source, Source::BuiltIn(_)),
            volume: sound.volume.clamp(0.0, 1.0),
        })
    }

    /// The middle of the loudest half second.
    fn loudest(&self) -> usize {
        let n = self.samples.len();
        let w = WINDOW.min(n);
        let power = |s: &[f32; 2]| f64::from(s[0] * s[0] + s[1] * s[1]);
        let mut now: f64 = self.samples[..w].iter().map(power).sum();
        let (mut most, mut at) = (now, 0);
        for i in w..n {
            now += power(&self.samples[i]) - power(&self.samples[i - w]);
            if now > most {
                (most, at) = (now, i + 1 - w);
            }
        }
        at + w / 2
    }

    /// `len` samples with the loudest moment in the middle, or as near to it
    /// as the sound allows; one shorter than that goes round, blended into
    /// itself.
    fn around(&self, loudest: usize, len: usize) -> Vec<[f32; 2]> {
        let n = self.samples.len();
        if n >= len {
            let from = loudest.saturating_sub(len / 2).min(n - len);
            return self.samples[from..from + len].to_vec();
        }
        let blend = (RATE / 2).min(n / 4);
        let round = n - blend;
        let first = (loudest % round + round - (len / 2) % round) % round;
        (0..len)
            .map(|i| {
                let p = (first + i) % round;
                let s = self.samples[p];
                if p >= blend {
                    return s;
                }
                let w = p as f32 / blend as f32;
                let end = self.samples[p + round];
                [0, 1].map(|c| s[c] * w + end[c] * (1.0 - w))
            })
            .collect()
    }

    /// The sound of a video of bursts of so many `frames`, left and right in
    /// turn: as long as the video to the sample.
    pub fn fit(&self, frames: &[u32]) -> Vec<f32> {
        let loudest = self.loudest();
        let mut out = Vec::new();
        for f in frames {
            let len = *f as usize * PER_FRAME;
            let part = self.around(loudest, len);
            let top = (part.iter().flatten()).fold(0.0f32, |m, v| m.max(v.abs()));
            let level = if top > 0.0 {
                0.9 * self.volume / top
            } else {
                0.0
            };
            let fade = (RATE / 4).min(len / 4).max(1);
            for (i, s) in part.iter().enumerate() {
                let end = (i.min(len - 1 - i) as f32 / fade as f32).min(1.0);
                let near = if self.passes {
                    // From 0.4 at the ends to 1 in the middle.
                    let at = i as f32 / len as f32;
                    0.4 + 0.6 * (std::f32::consts::PI * at).sin()
                } else {
                    1.0
                };
                out.extend(s.map(|v| v * level * end * near));
            }
        }
        out
    }
}

/// A few `seconds` of `sound` as it is in a video, as a WAV file, to listen
/// to before choosing it.
pub fn sample(ffmpeg: &Path, sound: &Sound, seconds: u32) -> Result<Vec<u8>, Error> {
    let fit = Track::read(ffmpeg, sound)?.fit(&[seconds * FPS]);
    let bytes = (fit.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + fit.len() * 2);
    out.extend(b"RIFF");
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt ");
    out.extend(16u32.to_le_bytes());
    // Whole numbers, two channels.
    out.extend(1u16.to_le_bytes());
    out.extend(2u16.to_le_bytes());
    out.extend((RATE as u32).to_le_bytes());
    out.extend((RATE as u32 * 4).to_le_bytes());
    out.extend(4u16.to_le_bytes());
    out.extend(16u16.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    for v in fit {
        out.extend(((v.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    Ok(out)
}

/// Write `video` with the sound `samples` (as [`Track::fit`] gives them) to
/// `out`, its pictures as they are.
pub fn join(ffmpeg: &Path, video: &Path, samples: &[f32], out: &Path) -> Result<(), Error> {
    let raw: Vec<u8> = samples.iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut cmd = Command::new(ffmpeg);
    cmd.args(["-hide_banner", "-v", "error", "-i"]);
    cmd.arg(path_arg(video).map_err(failed)?);
    cmd.args(["-f", "f32le", "-ar", &RATE.to_string(), "-ac", "2"]);
    cmd.args(["-i", "-", "-map", "0:v:0", "-map", "1:a:0"]);
    cmd.args(["-c:v", "copy", "-c:a", "aac", "-b:a", "192k"]);
    cmd.args(["-movflags", "+faststart", "-f", "mp4", "-y"]);
    cmd.arg(path_arg(out).map_err(failed)?);
    run(cmd, &raw).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `seconds` of a quiet hum, loud for a second around `loud`.
    fn track(seconds: f32, loud: f32, passes: bool) -> Track {
        let n = (seconds * RATE as f32) as usize;
        let samples = (0..n)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                let v = (t * 200.0 * std::f32::consts::TAU).sin();
                [v * if (t - loud).abs() < 0.5 { 0.5 } else { 0.05 }; 2]
            })
            .collect();
        Track {
            samples,
            passes,
            volume: 1.0,
        }
    }

    fn top(s: &[f32]) -> f32 {
        s.iter().fold(0.0, |m, v| m.max(v.abs()))
    }

    #[test]
    fn the_loudest_moment_is_in_the_middle_and_the_ends_are_silent() {
        let t = track(10.0, 7.0, false);
        assert!((t.loudest() as f32 / RATE as f32 - 7.0).abs() < 0.3);
        // Two bursts of 3 and 2 seconds: a pass for each.
        let out = t.fit(&[90, 60]);
        assert_eq!(out.len(), 5 * RATE * 2);
        let at = |from: f32, to: f32| {
            let i = |s: f32| (s * RATE as f32) as usize * 2;
            top(&out[i(from)..i(to)])
        };
        for middle in [1.5, 4.0] {
            assert!((at(middle - 0.2, middle + 0.2) - 0.9).abs() < 0.02);
        }
        for quiet in [(0.0, 0.01), (0.3, 0.6), (2.98, 3.02), (4.99, 5.0)] {
            assert!(at(quiet.0, quiet.1) < 0.12, "{quiet:?}");
        }
    }

    #[test]
    fn a_plane_comes_nearer_and_goes_away_and_volume_counts() {
        let mut t = track(10.0, 5.0, true);
        t.samples.iter_mut().for_each(|s| *s = [0.5; 2]);
        t.volume = 0.5;
        let out = t.fit(&[120]);
        let at = |s: f32| out[(s * RATE as f32) as usize * 2];
        assert!((at(2.0) - 0.45).abs() < 0.01);
        assert!(at(0.4) < at(1.0) && at(1.0) < at(2.0));
        assert!(at(3.6) < at(3.0) && at(3.0) < at(2.0));
    }

    #[test]
    fn a_short_sound_goes_round_without_a_jump() {
        let t = track(2.0, 1.0, false);
        let out = t.fit(&[300]);
        assert_eq!(out.len(), 10 * RATE * 2);
        let left: Vec<f32> = out.iter().step_by(2).copied().collect();
        // A hum of 200 a second moves at most this much from one to the next.
        let most = left
            .windows(2)
            .fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
        assert!(most < 0.05, "{most}");
        // Loud in the middle and again a round before.
        let near = |s: f32| top(&left[((s - 0.2) * 48e3) as usize..((s + 0.2) * 48e3) as usize]);
        assert!(near(5.0) > 0.85 && near(3.5) > 0.85, "{}", near(3.5));
        assert!(t.fit(&[]).is_empty());
    }
}
