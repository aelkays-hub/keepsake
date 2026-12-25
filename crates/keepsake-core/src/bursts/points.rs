//! Finding the same points in two photos of a burst, and which of them move
//! together (ADR-085): those of what is behind, and those of the subject.
//!
//! Corners stand out and can be told from one another (a window's corner,
//! lettering, a sign); grass and sky can not, and drop out by themselves.

use image::imageops::{self, FilterType};
use image::RgbImage;

/// Points are looked for on copies with this long edge (pixels).
const WORK_EDGE: u32 = 960;
const MOST_POINTS: usize = 2500;
/// At most this many in a square of `CELL` pixels, so that they are spread.
const MOST_IN_CELL: usize = 30;
const CELL: usize = 64;
/// Half the side of the patch that describes a point (every other pixel).
const PATCH: isize = 12;
const PATCH_LEN: usize = 169;
/// How far a point is looked for: shares of the width and the height.
const REACH: (f32, f32) = (0.4, 0.2);
/// Alike enough, and clearly more so than the next best elsewhere.
const ALIKE: f32 = 0.8;
const CLEARER: f32 = 0.7;
/// Points this near where a movement puts them go along with it (pixels).
const NEAR: f32 = 3.5;
/// Fewer points are no movement.
pub const FEWEST: usize = 8;

/// A move, turn and zoom. Places are in widths of the picture from its
/// middle, so that they hold for any size of copy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sim {
    pub a: f32,
    pub b: f32,
    pub x: f32,
    pub y: f32,
}

impl Sim {
    pub const STILL: Sim = Sim {
        a: 1.0,
        b: 0.0,
        x: 0.0,
        y: 0.0,
    };

    pub fn at(self, x: f32, y: f32) -> (f32, f32) {
        (
            self.a * x - self.b * y + self.x,
            self.b * x + self.a * y + self.y,
        )
    }

    /// This one, then `next`.
    pub fn then(self, next: Sim) -> Sim {
        let (x, y) = next.at(self.x, self.y);
        Sim {
            a: next.a * self.a - next.b * self.b,
            b: next.b * self.a + next.a * self.b,
            x,
            y,
        }
    }

    pub fn back(self) -> Sim {
        let n = (self.a * self.a + self.b * self.b).max(1e-9);
        let (a, b) = (self.a / n, -self.b / n);
        Sim {
            a,
            b,
            x: -(a * self.x - b * self.y),
            y: -(b * self.x + a * self.y),
        }
    }

    pub fn zoom(self) -> f32 {
        self.a.hypot(self.b)
    }

    /// The part `t` (0–1) of the way.
    pub fn part(self, t: f32) -> Sim {
        let (size, turn) = (self.zoom().powf(t), self.b.atan2(self.a) * t);
        Sim {
            a: size * turn.cos(),
            b: size * turn.sin(),
            x: self.x * t,
            y: self.y * t,
        }
    }
}

/// The points of a photo.
#[derive(Debug, Clone)]
pub struct Points {
    /// Pixels to a width.
    width: f32,
    aspect: f32,
    at: Vec<(f32, f32)>,
    looks: Vec<[f32; PATCH_LEN]>,
}

/// `v` blurred by a bell of this deviation.
pub(super) fn blur(v: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    let r = (sigma * 3.0).ceil() as usize;
    let mut k: Vec<f32> = (0..=r)
        .map(|i| (-(i as f32 / sigma).powi(2) / 2.0).exp())
        .collect();
    let sum = k[0] + 2.0 * k[1..].iter().sum::<f32>();
    k.iter_mut().for_each(|x| *x /= sum);
    let mut across = vec![0.0; w * h];
    for y in 0..h {
        let row = &v[y * w..(y + 1) * w];
        for x in 0..w {
            across[y * w + x] = (1..=r).fold(row[x] * k[0], |s, i| {
                s + k[i] * (row[x.saturating_sub(i)] + row[(x + i).min(w - 1)])
            });
        }
    }
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for (i, k) in k.iter().enumerate() {
            let (up, down) = (y.saturating_sub(i), (y + i).min(h - 1));
            for x in 0..w {
                let s = across[up * w + x] + across[down * w + x];
                out[y * w + x] += k * if i == 0 { s / 2.0 } else { s };
            }
        }
    }
    out
}

/// How much of a corner each pixel is.
fn corners(g: &[f32], w: usize, h: usize) -> Vec<f32> {
    let s = blur(g, w, h, 1.0);
    let (mut xx, mut xy, mut yy) = (vec![0.0; w * h], vec![0.0; w * h], vec![0.0; w * h]);
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            let i = y * w + x;
            let (gx, gy) = ((s[i + 1] - s[i - 1]) / 2.0, (s[i + w] - s[i - w]) / 2.0);
            (xx[i], xy[i], yy[i]) = (gx * gx, gx * gy, gy * gy);
        }
    }
    let (xx, xy, yy) = (
        blur(&xx, w, h, 2.0),
        blur(&xy, w, h, 2.0),
        blur(&yy, w, h, 2.0),
    );
    (0..w * h)
        .map(|i| xx[i] * yy[i] - xy[i] * xy[i] - 0.05 * (xx[i] + yy[i]).powi(2))
        .collect()
}

impl Points {
    pub fn of(img: &RgbImage) -> Self {
        let long = img.width().max(img.height()).max(1);
        let k = (WORK_EDGE as f32 / long as f32).min(1.0);
        let side = |n: u32| ((n as f32 * k).round() as u32).max(1);
        let (w, h) = (side(img.width()), side(img.height()));
        let small = imageops::resize(img, w, h, FilterType::Triangle);
        let g: Vec<f32> = small.pixels().map(|p| super::layers::grey(&p.0)).collect();
        let (w, h) = (w as usize, h as usize);
        let mut out = Self {
            width: w as f32,
            aspect: h as f32 / w as f32,
            at: Vec::new(),
            looks: Vec::new(),
        };
        let edge = PATCH as usize + 2;
        if w <= 2 * edge || h <= 2 * edge {
            return out;
        }
        let c = corners(&g, w, h);
        let mut found: Vec<(f32, usize, usize)> = Vec::new();
        for y in edge..h - edge {
            for x in edge..w - edge {
                let v = c[y * w + x];
                let top = || {
                    (y - 4..=y + 4)
                        .all(|j| c[j * w + x - 4..=j * w + x + 4].iter().all(|n| *n <= v))
                };
                if v > 1e-9 && top() {
                    found.push((v, x, y));
                }
            }
        }
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut cells = vec![0usize; (w / CELL + 1) * (h / CELL + 1)];
        let soft = blur(&g, w, h, 1.2);
        for (_, x, y) in found {
            let cell = &mut cells[y / CELL * (w / CELL + 1) + x / CELL];
            *cell += 1;
            if *cell > MOST_IN_CELL || out.at.len() >= MOST_POINTS {
                continue;
            }
            let mut look = [0.0f32; PATCH_LEN];
            let mut n = 0;
            for dy in (-PATCH..=PATCH).step_by(2) {
                for dx in (-PATCH..=PATCH).step_by(2) {
                    let (px, py) = (x as isize + dx, y as isize + dy);
                    look[n] = soft[py as usize * w + px as usize];
                    n += 1;
                }
            }
            let mean = look.iter().sum::<f32>() / PATCH_LEN as f32;
            look.iter_mut().for_each(|v| *v -= mean);
            let size = look.iter().map(|v| v * v).sum::<f32>().sqrt() + 1e-4;
            look.iter_mut().for_each(|v| *v /= size);
            out.at.push((
                (x as f32 + 0.5) / w as f32 - 0.5,
                ((y as f32 + 0.5) / h as f32 - 0.5) * out.aspect,
            ));
            out.looks.push(look);
        }
        out
    }
}

/// A point in one photo and the same one in the next.
pub type Pair = ((f32, f32), (f32, f32));

/// The points found in both, each the other's best.
pub fn same(p: &Points, q: &Points) -> Vec<Pair> {
    if p.at.is_empty() || q.at.is_empty() {
        return Vec::new();
    }
    let n = q.at.len();
    let near = 6.0 / q.width;
    let (rx, ry) = (REACH.0, REACH.1 * p.aspect);
    let mut alike = vec![-1.0f32; p.at.len() * n];
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let part = p.at.len().div_ceil(threads);
    std::thread::scope(|s| {
        for (t, chunk) in alike.chunks_mut(part * n).enumerate() {
            s.spawn(move || {
                for (i, row) in chunk.chunks_mut(n).enumerate() {
                    let i = t * part + i;
                    for (j, v) in row.iter_mut().enumerate() {
                        let (dx, dy) = (q.at[j].0 - p.at[i].0, q.at[j].1 - p.at[i].1);
                        if dx.abs() <= rx && dy.abs() <= ry {
                            *v = (p.looks[i].iter())
                                .zip(&q.looks[j])
                                .map(|(a, b)| a * b)
                                .sum();
                        }
                    }
                }
            });
        }
    });
    let mut back = vec![(-1.0f32, usize::MAX); n];
    for (i, row) in alike.chunks(n).enumerate() {
        for (j, v) in row.iter().enumerate() {
            if *v > back[j].0 {
                back[j] = (*v, i);
            }
        }
    }
    let mut out = Vec::new();
    for (i, row) in alike.chunks(n).enumerate() {
        let (mut best, mut j) = (-1.0, 0);
        for (k, v) in row.iter().enumerate() {
            if *v > best {
                (best, j) = (*v, k);
            }
        }
        if best < ALIKE || back[j].1 != i {
            continue;
        }
        let next = (row.iter().enumerate())
            .filter(|(k, _)| {
                let (dx, dy) = (q.at[*k].0 - q.at[j].0, q.at[*k].1 - q.at[j].1);
                dx.abs() >= near || dy.abs() >= near
            })
            .fold(-1.0f32, |m, (_, v)| m.max(*v));
        if 1.0 - best < CLEARER * (1.0 - next) {
            out.push((p.at[i], q.at[j]));
        }
    }
    out
}

/// The movement that suits all these pairs best (least squares).
pub fn fit(pairs: &[Pair]) -> Sim {
    let n = pairs.len().max(1) as f32;
    let mean = |f: fn(&Pair) -> f32| pairs.iter().map(f).sum::<f32>() / n;
    let (ax, ay) = (mean(|p| p.0 .0), mean(|p| p.0 .1));
    let (bx, by) = (mean(|p| p.1 .0), mean(|p| p.1 .1));
    let (mut c, mut s, mut d) = (0.0f32, 0.0f32, 0.0f32);
    for ((px, py), (qx, qy)) in pairs {
        let (px, py, qx, qy) = (px - ax, py - ay, qx - bx, qy - by);
        c += px * qx + py * qy;
        s += px * qy - py * qx;
        d += px * px + py * py;
    }
    let (a, b) = if d > 1e-9 { (c / d, s / d) } else { (1.0, 0.0) };
    Sim {
        a,
        b,
        x: bx - (a * ax - b * ay),
        y: by - (b * ax + a * ay),
    }
}

/// Points that move together, and how.
#[derive(Debug, Clone)]
pub struct Group {
    pub way: Sim,
    pub pairs: Vec<Pair>,
}

/// The pairs in groups that move together, the biggest first (at most four).
pub fn groups(mut left: Vec<Pair>) -> Vec<Group> {
    let near = NEAR / WORK_EDGE as f32;
    let off = |m: Sim, p: &Pair| {
        let (x, y) = m.at(p.0 .0, p.0 .1);
        (x - p.1 .0).hypot(y - p.1 .1)
    };
    // Always the same numbers, so that a video comes out the same again.
    let mut seed = 0x9E37_79B9_7F4A_7C15u64;
    let mut pick = move |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % n.max(1) as u64) as usize
    };
    let mut out = Vec::new();
    while left.len() >= FEWEST && out.len() < 4 {
        let (mut best, mut most) = (Sim::STILL, 0);
        for _ in 0..1500 {
            let (p, q) = (left[pick(left.len())], left[pick(left.len())]);
            if (p.0 .0 - q.0 .0).hypot(p.0 .1 - q.0 .1) < 0.026 {
                continue;
            }
            let m = fit(&[p, q]);
            if !(0.75..1.33).contains(&m.zoom()) || (m.b / m.a).abs() > 0.12 {
                continue;
            }
            let n = left.iter().filter(|p| off(m, p) < near).count();
            if n > most {
                (best, most) = (m, n);
            }
        }
        for _ in 0..4 {
            let with: Vec<Pair> = (left.iter().copied())
                .filter(|p| off(best, p) < near)
                .collect();
            if with.len() < 3 {
                break;
            }
            best = fit(&with);
        }
        let (with, rest): (Vec<Pair>, Vec<Pair>) =
            left.into_iter().partition(|p| off(best, p) < near);
        left = rest;
        if with.len() < 6 {
            break;
        }
        out.push(Group {
            way: best,
            pairs: with,
        });
    }
    out.sort_by_key(|g| std::cmp::Reverse(g.pairs.len()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: (f32, f32), b: (f32, f32)) -> bool {
        (a.0 - b.0).hypot(a.1 - b.1) < 1e-4
    }

    #[test]
    fn movements_add_up_and_go_back() {
        let m = Sim {
            a: 1.1,
            b: 0.05,
            x: 0.2,
            y: -0.03,
        };
        let k = Sim {
            a: 0.9,
            b: -0.02,
            x: -0.1,
            y: 0.01,
        };
        let p = (0.31, -0.2);
        let on = m.at(p.0, p.1);
        assert!(close(m.back().at(on.0, on.1), p));
        assert!(close(m.then(k).at(p.0, p.1), k.at(on.0, on.1)));
        assert!(close(m.part(0.0).at(p.0, p.1), p));
        assert!(close(m.part(1.0).at(p.0, p.1), on));
    }

    #[test]
    fn two_movements_are_told_apart() {
        let behind = Sim {
            a: 1.05,
            b: 0.0,
            x: 0.2,
            y: -0.02,
        };
        let plane = Sim {
            a: 0.98,
            b: 0.01,
            x: -0.01,
            y: 0.01,
        };
        let mut all = Vec::new();
        for i in 0..200 {
            let p = ((i % 20) as f32 / 20.0 - 0.5, (i / 20) as f32 / 16.0 - 0.3);
            all.push((p, behind.at(p.0, p.1)));
            if i < 40 {
                let p = (p.0 / 3.0, p.1 / 8.0);
                all.push((p, plane.at(p.0, p.1)));
            }
            if i % 10 == 0 {
                all.push((p, (p.1, p.0 * 0.3)));
            }
        }
        let g = groups(all);
        assert_eq!((g[0].pairs.len(), g[1].pairs.len()), (200, 40));
        assert!((g[0].way.zoom() - 1.05).abs() < 1e-3 && (g[1].way.x + 0.01).abs() < 1e-3);
    }
}
