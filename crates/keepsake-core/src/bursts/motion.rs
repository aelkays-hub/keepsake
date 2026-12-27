//! How a picture moved into the next one, and the pictures in between
//! (ADR-082). A burst has 2 to 10 photos a second; a smooth video needs 30.
//! Fading one photo into the next would show the subject twice, so what is
//! in the picture is moved along its way instead.
//!
//! [`field`] finds the movement on small grey copies, coarse to fine: the
//! whole picture's shift first (a plane may cross a third of the frame
//! between two photos), then each part's, by matching brightness slopes.
//! Plain sky has nothing to match and goes along with what is near it.
//! [`between`] moves both photos to the time asked for and mixes them.
//!
//! Nothing is cropped: every picture made covers the whole frame, and at
//! the time of a photo it is that photo.

use image::imageops::{self, FilterType};
use image::RgbImage;

use super::steady::View;

/// The movement is looked for on copies with this long edge (pixels).
const WORK_EDGE: u32 = 480;
/// The coarsest copy's long edge is at most this.
const COARSE_EDGE: usize = 64;
/// How far the whole picture is looked for, as a share of its size.
const REACH: f32 = 0.45;
/// Half the side of the square of pixels matched together.
const WINDOW: usize = 4;
/// Half the side of the square the movement is evened out over.
const EVEN: usize = 6;
/// Keeps parts with little to match from running off.
const DAMP: f32 = 6e-4;
/// Slopes this strong or stronger lead their neighbours.
const TRUST: f32 = 1e-3;
/// Slopes (across and down together) that show something clearly.
const CLEAR: f32 = 0.04;
/// Beside a photo its edge is quite soft from here on (share of the width).
const SOFT: f32 = 0.05;

/// A grey picture, brightness 0–1.
#[derive(Debug, Clone)]
struct Grey {
    w: usize,
    h: usize,
    v: Vec<f32>,
}

impl Grey {
    fn at(&self, x: f32, y: f32) -> f32 {
        let x = x.clamp(0.0, (self.w - 1) as f32);
        let y = y.clamp(0.0, (self.h - 1) as f32);
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let p = |x: usize, y: usize| self.v[y * self.w + x];
        (p(x0, y0) * (1.0 - fx) + p(x1, y0) * fx) * (1.0 - fy)
            + (p(x0, y1) * (1.0 - fx) + p(x1, y1) * fx) * fy
    }

    /// Half as big, each pixel the average of four.
    fn half(&self) -> Self {
        let (w, h) = ((self.w / 2).max(1), (self.h / 2).max(1));
        let mut v = Vec::with_capacity(w * h);
        for y in 0..h {
            for x in 0..w {
                let (x1, y1) = ((2 * x + 1).min(self.w - 1), (2 * y + 1).min(self.h - 1));
                let p = |x: usize, y: usize| self.v[y * self.w + x];
                v.push((p(2 * x, 2 * y) + p(x1, 2 * y) + p(2 * x, y1) + p(x1, y1)) / 4.0);
            }
        }
        Self { w, h, v }
    }

    /// Slopes across and down.
    fn slopes(&self) -> (Self, Self) {
        let mut gx = self.clone();
        let mut gy = self.clone();
        for y in 0..self.h {
            for x in 0..self.w {
                let p = |x: usize, y: usize| self.v[y * self.w + x];
                let i = y * self.w + x;
                gx.v[i] = (p((x + 1).min(self.w - 1), y) - p(x.saturating_sub(1), y)) / 2.0;
                gy.v[i] = (p(x, (y + 1).min(self.h - 1)) - p(x, y.saturating_sub(1))) / 2.0;
            }
        }
        (gx, gy)
    }
}

/// A small grey copy of a photo, to find movement on. The brightness is
/// evened out, so a change of exposure within the burst is not movement.
#[derive(Debug, Clone)]
pub struct Small(Vec<Grey>);

impl Small {
    pub fn of(img: &RgbImage) -> Self {
        let long = img.width().max(img.height()).max(1);
        let k = (WORK_EDGE as f32 / long as f32).min(1.0);
        let side = |n: u32| ((n as f32 * k).round() as u32).max(1);
        let small = imageops::resize(
            img,
            side(img.width()),
            side(img.height()),
            FilterType::Triangle,
        );
        let mut v: Vec<f32> = small
            .pixels()
            .map(|p| {
                (0.299 * f32::from(p.0[0]) + 0.587 * f32::from(p.0[1]) + 0.114 * f32::from(p.0[2]))
                    / 255.0
            })
            .collect();
        let mean = v.iter().sum::<f32>() / v.len() as f32;
        v.iter_mut().for_each(|x| *x -= mean);
        let mut levels = vec![Grey {
            w: small.width() as usize,
            h: small.height() as usize,
            v,
        }];
        while let Some(last) = levels.last() {
            if last.w.max(last.h) <= COARSE_EDGE || last.w.min(last.h) < 16 {
                break;
            }
            let next = last.half();
            levels.push(next);
        }
        Self(levels)
    }
}

/// Where each part of a picture goes in the next one, in shares of the
/// picture's width and height. It belongs to the moment half-way: a part at
/// `x` there was at `x − d/2` and will be at `x + d/2`.
#[derive(Debug, Clone)]
pub struct Field {
    w: usize,
    h: usize,
    dx: Vec<f32>,
    dy: Vec<f32>,
}

/// The mean over the square around each pixel (`r` to each side).
fn mean_around(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut across = vec![0.0; w * h];
    for y in 0..h {
        let row = &v[y * w..(y + 1) * w];
        let mut sum: f32 = row[..(r + 1).min(w)].iter().sum();
        for x in 0..w {
            let (lo, hi) = (x.saturating_sub(r), (x + r).min(w - 1));
            across[y * w + x] = sum / (hi - lo + 1) as f32;
            if x + r + 1 < w {
                sum += row[x + r + 1];
            }
            if x >= r {
                sum -= row[x - r];
            }
        }
    }
    let mut out = vec![0.0; w * h];
    let mut sum = vec![0.0f32; w];
    for y in 0..(r + 1).min(h) {
        for x in 0..w {
            sum[x] += across[y * w + x];
        }
    }
    for y in 0..h {
        let (lo, hi) = (y.saturating_sub(r), (y + r).min(h - 1));
        for x in 0..w {
            out[y * w + x] = sum[x] / (hi - lo + 1) as f32;
            if y + r + 1 < h {
                sum[x] += across[(y + r + 1) * w + x];
            }
            if y >= r {
                sum[x] -= across[(y - r) * w + x];
            }
        }
    }
    out
}

/// The whole picture's shift from `a` to `b`, in pixels: where the two are
/// most alike (correlation over what they share, so plain sky alone does
/// not win).
fn shift(a: &Grey, b: &Grey) -> (f32, f32) {
    let (w, h) = (a.w as i32, a.h as i32);
    let reach = |n: i32| (n as f32 * REACH) as i32;
    let mut best = (f32::MIN, 0, 0);
    for sy in -reach(h)..=reach(h) {
        for sx in -reach(w)..=reach(w) {
            let (mut n, mut sa, mut sb) = (0.0f32, 0.0f32, 0.0f32);
            let (mut aa, mut bb, mut ab) = (0.0f32, 0.0f32, 0.0f32);
            for y in 0.max(-sy)..h.min(h - sy) {
                for x in 0.max(-sx)..w.min(w - sx) {
                    let p = a.v[(y * w + x) as usize];
                    let q = b.v[((y + sy) * w + x + sx) as usize];
                    n += 1.0;
                    sa += p;
                    sb += q;
                    aa += p * p;
                    bb += q * q;
                    ab += p * q;
                }
            }
            let (va, vb) = (aa - sa * sa / n, bb - sb * sb / n);
            let alike = (ab - sa * sb / n) / (va * vb).sqrt().max(1e-3);
            // Of two as alike, the one that shares more of the picture.
            let score = alike * (n / (w * h) as f32).sqrt();
            if score > best.0 {
                best = (score, sx, sy);
            }
        }
    }
    (best.1 as f32, best.2 as f32)
}

/// One step closer: each part's movement corrected by matching the slopes
/// around it, then evened out, parts with clear slopes leading.
fn closer(a: &Grey, b: &Grey, sa: &(Grey, Grey), sb: &(Grey, Grey), f: &mut Field) {
    let (w, h) = (a.w, a.h);
    let n = w * h;
    let (mut xx, mut xy, mut yy) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    let (mut xd, mut yd) = (vec![0.0; n], vec![0.0; n]);
    let limit = |x: f32, n: usize| x >= 0.0 && x <= (n - 1) as f32;
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let (hx, hy) = (f.dx[i] / 2.0, f.dy[i] / 2.0);
            let (ax, ay) = (x as f32 - hx, y as f32 - hy);
            let (bx, by) = (x as f32 + hx, y as f32 + hy);
            // Seen in one photo only: nothing to match.
            if !(limit(ax, w) && limit(ay, h) && limit(bx, w) && limit(by, h)) {
                continue;
            }
            let d = b.at(bx, by) - a.at(ax, ay);
            let gx = (sa.0.at(ax, ay) + sb.0.at(bx, by)) / 2.0;
            let gy = (sa.1.at(ax, ay) + sb.1.at(bx, by)) / 2.0;
            // A pixel that does not match at all counts for less.
            let k = 1.0 / (1.0 + (d / 0.1).powi(2));
            xx[i] = k * gx * gx;
            xy[i] = k * gx * gy;
            yy[i] = k * gy * gy;
            xd[i] = k * gx * d;
            yd[i] = k * gy * d;
        }
    }
    let m = |v: &[f32]| mean_around(v, w, h, WINDOW);
    let (xx, xy, yy, xd, yd) = (m(&xx), m(&xy), m(&yy), m(&xd), m(&yd));
    let mut trust = vec![0.0; n];
    for i in 0..n {
        let (p, q) = (xx[i] + DAMP, yy[i] + DAMP);
        let det = p * q - xy[i] * xy[i];
        let ux = -(q * xd[i] - xy[i] * yd[i]) / det;
        let uy = -(p * yd[i] - xy[i] * xd[i]) / det;
        trust[i] = 1e-4 + ((xx[i] + yy[i]) / TRUST).min(1.0);
        f.dx[i] = (f.dx[i] + ux.clamp(-1.0, 1.0)) * trust[i];
        f.dy[i] = (f.dy[i] + uy.clamp(-1.0, 1.0)) * trust[i];
    }
    let t = mean_around(&trust, w, h, EVEN);
    let e = |v: &[f32]| -> Vec<f32> {
        let mut v = mean_around(v, w, h, EVEN);
        v.iter_mut().zip(&t).for_each(|(x, t)| *x /= t);
        v
    };
    f.dx = e(&f.dx);
    f.dy = e(&f.dy);
}

/// How `a` moved into `b` (small copies of two photos of one size).
pub fn field(a: &Small, b: &Small) -> Field {
    let levels = a.0.len().min(b.0.len());
    let (top_a, top_b) = (&a.0[levels - 1], &b.0[levels - 1]);
    let (sx, sy) = shift(top_a, top_b);
    let n = top_a.v.len();
    let mut f = Field {
        w: top_a.w,
        h: top_a.h,
        dx: vec![sx; n],
        dy: vec![sy; n],
    };
    for level in (0..levels).rev() {
        let (ga, gb) = (&a.0[level], &b.0[level]);
        if (f.w, f.h) != (ga.w, ga.h) {
            f = f.resized(ga.w, ga.h);
        }
        let (sa, sb) = (ga.slopes(), gb.slopes());
        for _ in 0..if level == 0 { 4 } else { 8 } {
            closer(ga, gb, &sa, &sb, &mut f);
        }
    }
    let (w, h) = (f.w as f32, f.h as f32);
    f.dx.iter_mut().for_each(|x| *x /= w);
    f.dy.iter_mut().for_each(|y| *y /= h);
    f
}

impl Field {
    /// The same movement on a grid of another size (in its pixels).
    fn resized(&self, w: usize, h: usize) -> Self {
        let (kx, ky) = (w as f32 / self.w as f32, h as f32 / self.h as f32);
        let grid = |v: &[f32]| Grey {
            w: self.w,
            h: self.h,
            v: v.to_vec(),
        };
        let (gx, gy) = (grid(&self.dx), grid(&self.dy));
        let mut out = Self {
            w,
            h,
            dx: Vec::with_capacity(w * h),
            dy: Vec::with_capacity(w * h),
        };
        for y in 0..h {
            for x in 0..w {
                let (px, py) = ((x as f32 + 0.5) / kx - 0.5, (y as f32 + 0.5) / ky - 0.5);
                out.dx.push(gx.at(px, py) * kx);
                out.dy.push(gy.at(px, py) * ky);
            }
        }
        out
    }

    /// The movement at (`x`, `y`), 0–1 of the picture, in shares of it.
    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        let x = (x * self.w as f32 - 0.5).clamp(0.0, (self.w - 1) as f32);
        let y = (y * self.h as f32 - 0.5).clamp(0.0, (self.h - 1) as f32);
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.w - 1), (y0 + 1).min(self.h - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let i = [
            y0 * self.w + x0,
            y0 * self.w + x1,
            y1 * self.w + x0,
            y1 * self.w + x1,
        ];
        let k = [
            (1.0 - fx) * (1.0 - fy),
            fx * (1.0 - fy),
            (1.0 - fx) * fy,
            fx * fy,
        ];
        let sum = |v: &[f32]| (0..4).map(|j| v[i[j]] * k[j]).sum::<f32>();
        (sum(&self.dx), sum(&self.dy))
    }
}

/// `img` at (`x`, `y`) in pixels, mixed from the four nearest.
pub(crate) fn pixel(img: &RgbImage, x: f32, y: f32) -> [f32; 3] {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let x = x.clamp(0.0, (w - 1) as f32);
    let y = y.clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let raw = img.as_raw();
    let i = [
        (y0 * w + x0) * 3,
        (y0 * w + x1) * 3,
        (y1 * w + x0) * 3,
        (y1 * w + x1) * 3,
    ];
    let k = [
        (1.0 - fx) * (1.0 - fy),
        fx * (1.0 - fy),
        (1.0 - fx) * fy,
        fx * fy,
    ];
    [0, 1, 2].map(|c| (0..4).map(|j| f32::from(raw[i[j] + c]) * k[j]).sum())
}

/// How the picture moved as a whole from `a` to `b` by `f`, in shares of its
/// size: the middle one of all the parts that show something.
pub fn moved(a: &Small, b: &Small, f: &Field) -> (f32, f32) {
    let (Some(ga), Some(gb)) = (a.0.first(), b.0.first()) else {
        return (0.0, 0.0);
    };
    let ((ax, ay), (bx, by)) = (ga.slopes(), gb.slopes());
    let (w, h) = (f.w as f32, f.h as f32);
    let mut parts: Vec<(f32, usize)> = (0..f.dx.len())
        .map(|i| {
            let (x, y) = ((i % f.w) as f32, (i / f.w) as f32);
            let (hx, hy) = (f.dx[i] * w / 2.0, f.dy[i] * h / 2.0);
            let slope = |gx: &Grey, gy: &Grey, x, y| gx.at(x, y).abs() + gy.at(x, y).abs();
            // In both photos: an edge in one only did not move along.
            let s = slope(&ax, &ay, x - hx, y - hy).min(slope(&bx, &by, x + hx, y + hy));
            (s, i)
        })
        .collect();
    // The clearest hundredth of the picture at least, and all that is clear.
    parts.sort_by(|a, b| b.0.total_cmp(&a.0));
    let clear = parts.iter().take_while(|p| p.0 > CLEAR).count();
    parts.truncate(clear.max(parts.len() / 100).max(1));
    let middle = |v: &[f32]| {
        let mut m: Vec<f32> = parts.iter().filter_map(|p| v.get(p.1).copied()).collect();
        m.sort_by(f32::total_cmp);
        m.get(m.len() / 2).copied().unwrap_or(0.0)
    };
    (middle(&f.dx), middle(&f.dy))
}

/// A photo, and a very soft copy for what lies beside it.
#[derive(Debug, Clone)]
pub struct Picture {
    pub img: RgbImage,
    soft: RgbImage,
}

impl Picture {
    pub fn new(img: RgbImage) -> Self {
        let soft = imageops::resize(&img, 24, 16, FilterType::Triangle);
        Self { img, soft }
    }

    /// At (`x`, `y`) in pixels; `beside` is how far that is outside the
    /// frame, 0–1: its edge goes on, softer with the distance.
    fn at(&self, x: f32, y: f32, beside: f32) -> [f32; 3] {
        let p = crate::render::film::sharp(&self.img, x, y);
        if beside <= 0.0 {
            return p;
        }
        let k = |n: u32, m: u32| n as f32 / m.max(1) as f32;
        let (sw, sh) = self.soft.dimensions();
        let (w, h) = self.img.dimensions();
        let q = pixel(
            &self.soft,
            (x + 0.5) * k(sw, w) - 0.5,
            (y + 0.5) * k(sh, h) - 0.5,
        );
        [0, 1, 2].map(|c| p[c] + (q[c] - p[c]) * beside)
    }
}

/// The picture at time `t` (0: `a`, 1: `b`; both one size), `f` being how
/// `a` moved into `b`. What only one of them shows, coming in or going out
/// at an edge, is taken from that one. `view` places it in the frame, `size`,
/// which the photo's edges, carried on, fill.
pub fn between(
    a: &Picture,
    b: &Picture,
    f: &Field,
    t: f32,
    view: View,
    size: (u32, u32),
) -> RgbImage {
    if view == View::WHOLE && t <= 0.0 && a.img.dimensions() == size {
        return a.img.clone();
    }
    if view == View::WHOLE && t >= 1.0 && b.img.dimensions() == size {
        return b.img.clone();
    }
    let (fw, fh) = (a.img.width() as f32, a.img.height() as f32);
    let (w, h) = size;
    let (ow, oh) = (w as f32, h as f32);
    // Mostly the nearer photo, so the mix is sharp for longer.
    let mix = t * t * (3.0 - 2.0 * t);
    let mut out = RgbImage::new(w, h);
    let row = w as usize * 3;
    if row == 0 || h == 0 {
        return out;
    }
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let rows = (h as usize).div_ceil(threads);
    // The nearest place in the photo, and how far that is.
    let onto = |x: f32, n: f32| {
        let on = x.clamp(0.0, n - 1.0);
        (on, (x - on).abs())
    };
    let inside = |x: f32, y: f32| x >= -0.5 && y >= -0.5 && x <= fw - 0.5 && y <= fh - 0.5;
    std::thread::scope(|s| {
        for (part, chunk) in out.chunks_mut(row * rows).enumerate() {
            s.spawn(move || {
                for (j, line) in chunk.chunks_mut(row).enumerate() {
                    let y = ((part * rows + j) as f32 + 0.5) / oh * view.scale + view.dy;
                    let (y, off_y) = onto(y * fh - 0.5, fh);
                    for (i, px) in line.chunks_mut(3).enumerate() {
                        let x = (i as f32 + 0.5) / ow * view.scale + view.dx;
                        let (x, off_x) = onto(x * fw - 0.5, fw);
                        let beside = ((off_x.max(off_y)) / (SOFT * fw)).min(1.0);
                        let (dx, dy) = f.at((x + 0.5) / fw, (y + 0.5) / fh);
                        let (dx, dy) = (dx * fw, dy * fh);
                        let (ax, ay) = (x - t * dx, y - t * dy);
                        let (bx, by) = (x + (1.0 - t) * dx, y + (1.0 - t) * dy);
                        let m = match (inside(ax, ay), inside(bx, by)) {
                            (true, false) => 0.0,
                            (false, true) => 1.0,
                            _ => mix,
                        };
                        let (p, q) = (a.at(ax, ay, beside), b.at(bx, by, beside));
                        for c in 0..3 {
                            px[c] = (p[c] * (1.0 - m) + q[c] * m).round() as u8;
                        }
                    }
                }
            });
        }
    });
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgb;

    /// A plain sky with a dark, windowed "plane" `w` wide at (`x`, `y`).
    fn sky(x: f32, y: f32, w: f32) -> RgbImage {
        RgbImage::from_fn(600, 400, |px, py| {
            let (u, v) = ((px as f32 - x) / w, (py as f32 - y) / (w * 0.2));
            if (0.0..1.0).contains(&u) && (0.0..1.0).contains(&v) {
                let window = (u * 12.0).fract() < 0.4 && (0.3..0.6).contains(&v);
                Rgb(if window { [30, 30, 40] } else { [200, 60, 60] })
            } else {
                Rgb([120, 160, 210 - (py / 8) as u8])
            }
        })
    }

    fn mid_way(a: &RgbImage, b: &RgbImage, f: &Field, t: f32) -> RgbImage {
        let pic = |i: &RgbImage| Picture::new(i.clone());
        between(&pic(a), &pic(b), f, t, View::WHOLE, a.dimensions())
    }

    #[test]
    fn the_whole_picture_s_movement_is_the_plane_s() {
        let (a, b) = (sky(80.0, 150.0, 240.0), sky(140.0, 130.0, 240.0));
        let (sa, sb) = (Small::of(&a), Small::of(&b));
        let (dx, dy) = moved(&sa, &sb, &field(&sa, &sb));
        assert!((dx - 0.1).abs() < 0.005, "{dx}");
        assert!((dy + 0.05).abs() < 0.005, "{dy}");
    }

    #[test]
    fn a_photo_moved_in_the_frame_is_whole_and_the_sky_goes_on() {
        let a = sky(80.0, 150.0, 240.0);
        let view = View {
            scale: 1.25,
            dx: -0.2,
            dy: -0.125,
        };
        let pic = Picture::new(a.clone());
        let f = field(&Small::of(&a), &Small::of(&a));
        let out = between(&pic, &pic, &f, 0.0, view, a.dimensions());
        // The plane's red, at its place: (0.2 + x) / 1.25 of the frame.
        let near = |p: &Rgb<u8>, q: [i16; 3]| (0..3).all(|c| (i16::from(p.0[c]) - q[c]).abs() < 25);
        let (x, y) = ((0.2 + 84.0 / 600.0) / 1.25, (0.125 + 152.0 / 400.0) / 1.25);
        let at = |x: f32, y: f32| out.get_pixel((x * 600.0) as u32, (y * 400.0) as u32);
        assert!(
            near(at(x + 0.02, y + 0.005), [200, 60, 60]),
            "{:?}",
            at(x + 0.02, y + 0.005)
        );
        // Beside the photo: sky, not black.
        for (x, y) in [(0.01, 0.1), (0.1, 0.01), (0.99, 0.99)] {
            assert!(near(at(x, y), [120, 160, 185]), "{:?}", at(x, y));
        }
    }

    fn error(a: &RgbImage, b: &RgbImage) -> f32 {
        let sum: f32 = a
            .as_raw()
            .iter()
            .zip(b.as_raw())
            .map(|(x, y)| (f32::from(*x) - f32::from(*y)).powi(2))
            .sum();
        (sum / a.as_raw().len() as f32).sqrt()
    }

    #[test]
    fn a_plane_moves_along_its_way_and_is_not_shown_twice() {
        // It crosses a quarter of the frame between two photos.
        let (a, b) = (sky(80.0, 150.0, 240.0), sky(230.0, 130.0, 250.0));
        let f = field(&Small::of(&a), &Small::of(&b));
        let mid = mid_way(&a, &b, &f, 0.5);
        let truth = sky(155.0, 140.0, 245.0);
        let fade = RgbImage::from_fn(600, 400, |x, y| {
            let (p, q) = (a.get_pixel(x, y).0, b.get_pixel(x, y).0);
            Rgb([0, 1, 2].map(|c| ((u16::from(p[c]) + u16::from(q[c])) / 2) as u8))
        });
        let (moved, faded) = (error(&mid, &truth), error(&fade, &truth));
        assert!(moved * 3.0 < faded, "moved {moved}, faded {faded}");
    }

    #[test]
    fn the_photos_themselves_are_in_the_video_whole() {
        let (a, b) = (sky(80.0, 150.0, 240.0), sky(120.0, 150.0, 240.0));
        let f = field(&Small::of(&a), &Small::of(&b));
        assert_eq!(mid_way(&a, &b, &f, 0.0), a);
        assert_eq!(mid_way(&a, &b, &f, 1.0), b);
        assert_eq!(mid_way(&a, &b, &f, 0.3).dimensions(), a.dimensions());
    }

    #[test]
    fn a_change_of_exposure_is_not_movement() {
        let a = sky(200.0, 150.0, 240.0);
        let mut b = a.clone();
        b.pixels_mut()
            .for_each(|p| p.0 = p.0.map(|v| v.saturating_add(12)));
        let f = field(&Small::of(&a), &Small::of(&b));
        let most = f.dx.iter().chain(&f.dy).fold(0f32, |m, v| m.max(v.abs()));
        assert!(most < 0.004, "{most}");
    }

    /// How far two photos next to each other disagree half-way, moved and
    /// not moved: what shows as a double image.
    fn doubling(a: &RgbImage, b: &RgbImage, f: &Field) -> (f32, f32) {
        let (w, h) = (a.width() as f32, a.height() as f32);
        let (mut moved, mut faded, mut n) = (0.0f64, 0.0f64, 0.0f64);
        for y in (0..a.height()).step_by(2) {
            for x in (0..a.width()).step_by(2) {
                let (x, y) = (x as f32, y as f32);
                let (dx, dy) = f.at((x + 0.5) / w, (y + 0.5) / h);
                let (hx, hy) = (dx * w / 2.0, dy * h / 2.0);
                let near = |x: f32, y: f32| x >= 0.0 && y >= 0.0 && x < w && y < h;
                if !(near(x - hx, y - hy) && near(x + hx, y + hy)) {
                    continue;
                }
                let d = |p: [f32; 3], q: [f32; 3]| -> f64 {
                    (0..3).map(|c| f64::from(p[c] - q[c]).powi(2)).sum()
                };
                moved += d(pixel(a, x - hx, y - hy), pixel(b, x + hx, y + hy));
                faded += d(pixel(a, x, y), pixel(b, x, y));
                n += 3.0;
            }
        }
        ((moved / n).sqrt() as f32, (faded / n).sqrt() as f32)
    }

    /// On real bursts: `KEEPSAKE_BURST_PAIRS` is a file of lines
    /// `kind<TAB>a<TAB>b` (pictures of photos next to each other).
    #[test]
    #[ignore = "corpus: needs real bursts"]
    fn corpus_real_bursts_are_not_doubled() {
        let Ok(list) = std::env::var("KEEPSAKE_BURST_PAIRS") else {
            return;
        };
        let list = std::fs::read_to_string(list).unwrap();
        let mut all: std::collections::BTreeMap<&str, Vec<[f32; 4]>> = Default::default();
        for line in list.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            let open = |p: &str| image::open(p).map(|i| i.to_rgb8());
            let (Ok(a), Ok(b)) = (open(p[1]), open(p[2])) else {
                continue;
            };
            if a.dimensions() != b.dimensions() {
                continue;
            }
            let t = std::time::Instant::now();
            let f = field(&Small::of(&a), &Small::of(&b));
            let ms = t.elapsed().as_secs_f32() * 1000.0;
            let far = f.dx.iter().chain(&f.dy).fold(0f32, |m, v| m.max(v.abs()));
            let (moved, faded) = doubling(&a, &b, &f);
            all.entry(p[0]).or_default().push([moved, faded, ms, far]);
        }
        for (kind, v) in all {
            let q = |g: &dyn Fn(&[f32; 4]) -> f32| {
                let mut x: Vec<f32> = v.iter().map(g).collect();
                x.sort_by(f32::total_cmp);
                [x[x.len() / 10], x[x.len() / 2], x[x.len() * 9 / 10]]
            };
            println!(
                "{kind}: {} pairs, 10/50/90%: moved {:.1?} faded {:.1?} share left {:.2?} worse {} ms {:.0?} far {:.2?}",
                v.len(),
                q(&|r| r[0]),
                q(&|r| r[1]),
                q(&|r| r[0] / r[1].max(0.1)),
                v.iter().filter(|r| r[0] > r[1]).count(),
                q(&|r| r[2]),
                q(&|r| r[3])
            );
        }
    }
}
