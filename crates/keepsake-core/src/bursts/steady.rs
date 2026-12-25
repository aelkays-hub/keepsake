//! Holding what a burst is of steady (ADR-084). By hand, a camera never
//! follows a plane exactly: from one photo to the next it jumps in the
//! frame, up to a sixth of the width, back and forth. A video shows every
//! jump, however good the pictures in between are.
//!
//! [`views`] evens out the subject's way through the frame and moves each
//! photo by the difference. Nothing is cropped: the photos are made a
//! little smaller, so that each stays whole in the frame wherever it is
//! moved to.

/// How far to each side the way is evened out (seconds, one deviation).
const EVEN_S: f32 = 1.2;
/// The photos are moved over at most this share of the frame, in all.
const MOST: f32 = 0.3;

/// Which part of a photo's plane the frame shows: the point `x` of the
/// frame (0–1) is `x · scale + dx` of the photo. Beyond 0–1 is beside it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub scale: f32,
    pub dx: f32,
    pub dy: f32,
}

impl View {
    /// The photo, from edge to edge.
    pub const WHOLE: View = View {
        scale: 1.0,
        dx: 0.0,
        dy: 0.0,
    };

    /// On the way from one to the other.
    pub fn towards(self, to: View, t: f32) -> View {
        let mix = |a: f32, b: f32| a + (b - a) * t;
        View {
            scale: mix(self.scale, to.scale),
            dx: mix(self.dx, to.dx),
            dy: mix(self.dy, to.dy),
        }
    }
}

/// `at` evened out over `times` (seconds): at each time the line that fits
/// what is near it best, so that a steady move stays as it is.
fn even(at: &[f32], times: &[f32]) -> Vec<f32> {
    times
        .iter()
        .map(|&t0| {
            let (mut n, mut st, mut sx, mut tt, mut tx) = (0.0f32, 0.0f32, 0.0f32, 0.0f32, 0.0f32);
            for (&x, &t) in at.iter().zip(times) {
                let d = t - t0;
                let k = (-(d / EVEN_S).powi(2) / 2.0).exp();
                n += k;
                st += k * d;
                sx += k * x;
                tt += k * d * d;
                tx += k * d * x;
            }
            let det = n * tt - st * st;
            if det > 1e-6 {
                (tt * sx - st * tx) / det
            } else {
                sx / n
            }
        })
        .collect()
}

/// The view of each photo. `moves` is how the subject moved from each photo
/// to the next, in shares of the frame; `times` when each was taken (s).
pub fn views(moves: &[(f32, f32)], times: &[f32]) -> Vec<View> {
    let way = |f: fn(&(f32, f32)) -> f32| -> Vec<f32> {
        let mut at = vec![0.0];
        let mut sum = 0.0;
        for m in moves {
            sum += f(m);
            at.push(sum);
        }
        // By how much each photo is moved.
        let smooth = even(&at, times);
        smooth.iter().zip(&at).map(|(s, a)| s - a).collect()
    };
    let (mut x, mut y) = (way(|m| m.0), way(|m| m.1));
    let ends = |v: &[f32]| {
        v.iter()
            .fold((f32::MAX, f32::MIN), |(l, h), &a| (l.min(a), h.max(a)))
    };
    let span = |v: &[f32]| {
        let (l, h) = ends(v);
        h - l
    };
    let most = span(&x).max(span(&y));
    if most > MOST {
        let k = MOST / most;
        x.iter_mut().chain(&mut y).for_each(|v| *v *= k);
    }
    let scale = 1.0 + span(&x).max(span(&y));
    // The frame's middle is the middle of where the photos go.
    let from = |v: &[f32]| {
        let (l, h) = ends(v);
        (l + h) / 2.0 + 0.5 - scale / 2.0
    };
    let (fx, fy) = (from(&x), from(&y));
    x.iter()
        .zip(&y)
        .map(|(ox, oy)| View {
            scale,
            dx: fx - ox,
            dy: fy - oy,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(n: usize) -> Vec<f32> {
        (0..n).map(|i| i as f32 / 2.7).collect()
    }

    /// Where the subject is in the frame, its place in the first photo being
    /// the middle.
    fn shown(moves: &[(f32, f32)], views: &[View]) -> Vec<f32> {
        let mut at = 0.5;
        let mut out = Vec::new();
        for (i, v) in views.iter().enumerate() {
            out.push((at - v.dx) / v.scale);
            at += moves.get(i).map_or(0.0, |m| m.0);
        }
        out
    }

    /// The biggest change of speed from one step to the next.
    fn jolt(at: &[f32]) -> f32 {
        at.windows(3)
            .map(|w| (w[2] - 2.0 * w[1] + w[0]).abs())
            .fold(0.0, f32::max)
    }

    #[test]
    fn a_wobbling_plane_is_held_and_every_photo_is_whole() {
        // As measured on a real burst, in 480ths of the width.
        let px = [
            28.9, -4.5, -8.2, -25.1, -10.6, 13.9, 39.6, -29.9, 7.6, -61.9, 10.5, 82.5, -54.2,
        ];
        let moves: Vec<(f32, f32)> = px.iter().map(|x| (x / 480.0, x / 1600.0)).collect();
        let v = views(&moves, &times(14));
        let plain = shown(&moves, &[View::WHOLE; 14]);
        let held = shown(&moves, &v);
        assert!(jolt(&held) * 6.0 < jolt(&plain), "{held:?}");
        for v in &v {
            // The photo's edges, in the frame.
            for d in [v.dx, v.dy] {
                let (l, r) = ((0.0 - d) / v.scale, (1.0 - d) / v.scale);
                assert!(l >= -1e-4 && r <= 1.0 + 1e-4, "{l} {r}");
            }
            assert!(v.scale <= 1.0 + MOST + 1e-4);
        }
    }

    #[test]
    fn a_plane_crossing_steadily_is_left_alone() {
        let v = views(&[(0.06, -0.01); 9], &times(10));
        for v in v {
            assert!((v.scale - 1.0).abs() < 1e-3 && v.dx.abs() < 1e-3, "{v:?}");
        }
    }
}
