//! What a burst is of and what is behind it, moved apart (ADR-085).
//!
//! A camera that follows a plane sees two movements: the plane's, hardly
//! any, and the scenery's, a fifth of the picture from photo to photo. One
//! sheet bent to suit both bends the plane. Here each is moved as the stiff
//! thing it is: the scenery first, then the plane, cut out, over it. What
//! the plane hides, or a photo does not reach, is taken from the others.
//!
//! [`Layers::find`] says no when a burst is not like that (a plane in a
//! plain sky, people walking); [`super::motion`] does those better.

use image::imageops::{self, FilterType};
use image::RgbImage;

use super::points::{blur, fit, groups, Pair, Sim};
use super::steady::even;

/// The width of the copies the plane is cut out on.
const WORK_W: u32 = 480;
/// What is behind has moved at least this much more than the subject.
const APART: f32 = 0.03;
/// Movements this alike are parts of the same thing.
const ALIKE: f32 = 0.015;
/// Room left around the subject's points for the rest of it.
const ROOM: f32 = 0.09;
/// What is behind goes on where its colour changes less than this.
const SPREAD: f32 = 0.03;
/// Photos this far off show what the subject hides.
const FAR: usize = 6;
/// How often the subject is cut out, each time knowing more of its shape.
const LOOKS: usize = 3;
/// Colours this near are the same thing in two photos.
const STAYS: f32 = 0.06;
/// Photos this far off still help to fill what is missing.
const NEARBY: usize = 3;
/// The frame shows no less than this share of a photo's width.
const CLOSEST: f32 = 0.7;
/// A photo fades out over this share of the width at its edges.
const FADE: f32 = 0.12;
/// At most this share of the picture may be where the layers did not put it.
/// Real bursts: up to 0.02 when they were right, from 0.07 when not.
const MISFIT: f32 = 0.03;

pub(super) fn grey(p: &[u8; 3]) -> f32 {
    (0.299 * f32::from(p[0]) + 0.587 * f32::from(p[1]) + 0.114 * f32::from(p[2])) / 255.0
}

/// The copy [`Layers::find`] works on.
pub fn small(img: &RgbImage) -> RgbImage {
    let h = (img.height() * WORK_W / img.width().max(1)).max(1);
    imageops::resize(img, WORK_W, h, FilterType::Triangle)
}

/// What is left when a stiff movement is taken off: a plane turning a
/// little, a street sign nearer than the houses. Smooth, and small.
#[derive(Debug, Clone, Copy, Default)]
struct Rest([[f32; 5]; 2]);

impl Rest {
    const MOST: f32 = 0.012;

    fn terms(x: f32, y: f32) -> [f32; 5] {
        [1.0, x, y, x * x, y * y]
    }

    fn of(way: Sim, pairs: &[Pair]) -> Self {
        let mut out = [[0.0; 5]; 2];
        for (axis, coef) in out.iter_mut().enumerate() {
            let mut a = vec![vec![0.0f64; 5]; 5];
            let mut b = vec![0.0f64; 5];
            for (p, q) in pairs {
                let s = way.at(p.0, p.1);
                let r = if axis == 0 { q.0 - s.0 } else { q.1 - s.1 };
                let t = Self::terms(p.0, p.1).map(f64::from);
                for i in 0..5 {
                    b[i] += t[i] * f64::from(r);
                    for j in 0..5 {
                        a[i][j] += t[i] * t[j];
                    }
                }
            }
            // Only what many points agree on.
            for (i, k) in [0.5, 0.2, 0.2, 0.1, 0.1].into_iter().enumerate() {
                a[i][i] += k;
            }
            for (c, v) in coef.iter_mut().zip(solve(a, b)) {
                *c = v as f32;
            }
        }
        Self(out)
    }

    fn at(&self, x: f32, y: f32) -> (f32, f32) {
        let t = Self::terms(x, y);
        let sum = |c: &[f32; 5]| -> f32 {
            let s: f32 = c.iter().zip(t).map(|(c, t)| c * t).sum();
            s.clamp(-Self::MOST, Self::MOST)
        };
        (sum(&self.0[0]), sum(&self.0[1]))
    }
}

/// `a · x = b`, by elimination.
fn solve(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    for i in 0..n {
        let top = (i..n)
            .max_by(|&p, &q| a[p][i].abs().total_cmp(&a[q][i].abs()))
            .unwrap_or(i);
        a.swap(i, top);
        b.swap(i, top);
        if a[i][i].abs() < 1e-12 {
            continue;
        }
        let row = a[i].clone();
        for j in 0..n {
            if j != i {
                let k = a[j][i] / row[i];
                for (v, r) in a[j].iter_mut().zip(&row) {
                    *v -= k * r;
                }
                b[j] -= k * b[i];
            }
        }
    }
    (0..n)
        .map(|i| {
            if a[i][i].abs() < 1e-12 {
                0.0
            } else {
                b[i] / a[i][i]
            }
        })
        .collect()
}

/// A picture of numbers, 0–1 or a share; places in widths from the middle.
#[derive(Debug, Clone)]
struct Sheet {
    w: usize,
    h: usize,
    v: Vec<f32>,
}

impl Sheet {
    /// The place of a pixel.
    fn place(&self, i: usize) -> (f32, f32) {
        let w = self.w as f32;
        (
            ((i % self.w) as f32 + 0.5) / w - 0.5,
            ((i / self.w) as f32 + 0.5 - self.h as f32 / 2.0) / w,
        )
    }

    /// Nought outside.
    fn at(&self, x: f32, y: f32) -> f32 {
        let w = self.w as f32;
        let (x, y) = ((x + 0.5) * w - 0.5, y * w + self.h as f32 / 2.0 - 0.5);
        if x <= -1.0 || y <= -1.0 || x >= w || y >= self.h as f32 {
            return 0.0;
        }
        let (x0, y0) = (x.floor(), y.floor());
        let (fx, fy) = (x - x0, y - y0);
        let get = |x: f32, y: f32| {
            if x < 0.0 || y < 0.0 || x as usize >= self.w || y as usize >= self.h {
                0.0
            } else {
                self.v[y as usize * self.w + x as usize]
            }
        };
        (get(x0, y0) * (1.0 - fx) + get(x0 + 1.0, y0) * fx) * (1.0 - fy)
            + (get(x0, y0 + 1.0) * (1.0 - fx) + get(x0 + 1.0, y0 + 1.0) * fx) * fy
    }
}

/// The biggest value within `r` pixels each way.
fn most(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let mut across = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let row = &v[y * w + x.saturating_sub(r)..=y * w + (x + r).min(w - 1)];
            across[y * w + x] = row.iter().fold(f32::MIN, |m, v| m.max(*v));
        }
    }
    let mut out = vec![f32::MIN; w * h];
    for y in 0..h {
        for j in y.saturating_sub(r)..=(y + r).min(h - 1) {
            for x in 0..w {
                out[y * w + x] = out[y * w + x].max(across[j * w + x]);
            }
        }
    }
    out
}

fn least(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    let neg: Vec<f32> = v.iter().map(|v| -v).collect();
    most(&neg, w, h, r).into_iter().map(|v| -v).collect()
}

/// Gaps up to 2`r` wide closed.
fn closed(v: &[f32], w: usize, h: usize, r: usize) -> Vec<f32> {
    least(&most(v, w, h, r), w, h, r)
}

/// The parts of `on` that hang together, as lists of pixels.
fn pieces(on: &[bool], w: usize, h: usize) -> Vec<Vec<usize>> {
    let mut seen = vec![false; w * h];
    let mut out = Vec::new();
    for start in 0..w * h {
        if !on[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        let (mut piece, mut next) = (vec![start], 0);
        while let Some(&i) = piece.get(next) {
            next += 1;
            let (x, y) = (i % w, i / w);
            let around = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ];
            for j in around.into_iter().flatten() {
                if on[j] && !seen[j] {
                    seen[j] = true;
                    piece.push(j);
                }
            }
        }
        out.push(piece);
    }
    out
}

/// The holes in `v` filled, and only its big pieces kept.
fn tidy(v: &[f32], w: usize, h: usize) -> Vec<f32> {
    let mut on: Vec<bool> = v.iter().map(|v| *v > 0.5).collect();
    let off: Vec<bool> = on.iter().map(|v| !v).collect();
    for hole in pieces(&off, w, h) {
        let edge =
            |i: &usize| i.is_multiple_of(w) || i % w == w - 1 || i / w == 0 || i / w == h - 1;
        if !hole.iter().any(edge) {
            hole.iter().for_each(|&i| on[i] = true);
        }
    }
    let all = pieces(&on, w, h);
    let big = all.iter().map(Vec::len).max().unwrap_or(0);
    let mut out = vec![0.0; w * h];
    for p in all.iter().filter(|p| p.len() * 12 > big) {
        p.iter().for_each(|&i| out[i] = 1.0);
    }
    out
}

/// Where what is behind goes on into places of which nothing is known (a
/// half in `raw`): from beside them, as far as the colour is the same.
fn spread(lit: &[Sheet; 3], raw: &[f32]) -> Vec<f32> {
    let (w, h) = (lit[0].w, lit[0].h);
    let soft = [0, 1, 2].map(|c| blur(&lit[c].v, w, h, 0.8));
    let mut out = vec![0.0; w * h];
    let mut next: Vec<(usize, usize)> = (0..w * h)
        .filter(|&i| raw[i] < 0.1)
        .map(|i| (i, i))
        .collect();
    let mut at = 0;
    while let Some(&(i, start)) = next.get(at) {
        at += 1;
        let (x, y) = (i % w, i / w);
        let around = [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ];
        for j in around.into_iter().flatten() {
            let same = (0..3).all(|c| (soft[c][j] - soft[c][start]).abs() < SPREAD);
            if (raw[j] - 0.5).abs() < 0.1 && out[j] == 0.0 && same {
                out[j] = 1.0;
                next.push((j, start));
            }
        }
    }
    out
}

/// A box in a photo: left, top, right, bottom.
type Area = [f32; 4];

fn within(a: &Area, room: f32, x: f32, y: f32) -> bool {
    x > a[0] - room && x < a[2] + room && y > a[1] - room && y < a[3] + room
}

/// What was found out about two photos in a row.
struct Step {
    behind: Option<(Sim, Vec<Pair>)>,
    subject: Option<(Sim, Vec<Pair>)>,
}

fn step(pairs: &[Pair], aspect: f32) -> Step {
    let g = groups(pairs.to_vec());
    // What is behind reaches the sides of the picture.
    let side = |p: &Pair| p.0 .0.abs() > 0.3 || p.0 .1.abs() > 0.37 * aspect;
    let sides = |g: &super::points::Group| g.pairs.iter().filter(|p| side(p)).count();
    let gap = |a: Sim, b: Sim, pairs: &[Pair]| {
        let mut d: Vec<f32> = (pairs.iter())
            .map(|p| {
                let (p, q) = (a.at(p.0 .0, p.0 .1), b.at(p.0 .0, p.0 .1));
                (p.0 - q.0).hypot(p.1 - q.1)
            })
            .collect();
        d.sort_by(f32::total_cmp);
        d.get(d.len() / 2).copied().unwrap_or(0.0)
    };
    let mut out = Step {
        behind: None,
        subject: None,
    };
    let Some(first) = g.first() else {
        return out;
    };
    let back = (g.iter().take(2)).max_by_key(|g| sides(g)).unwrap_or(first);
    let apart: Vec<_> = (g.iter())
        .filter(|o| gap(o.way, back.way, &o.pairs) > APART)
        .collect();
    let Some(front) = apart.first() else {
        // One movement: whose is told by the photos around.
        out.subject = Some((first.way, first.pairs.clone()));
        return out;
    };
    let pairs: Vec<Pair> = (apart.iter())
        .filter(|o| gap(o.way, front.way, &o.pairs) < ALIKE)
        .flat_map(|o| o.pairs.iter().copied())
        .collect();
    out.behind = Some((back.way, back.pairs.clone()));
    out.subject = Some((fit(&pairs), pairs));
    out
}

/// From a photo to the next.
#[derive(Debug, Clone, Copy)]
struct Way {
    way: Sim,
    rest: Rest,
}

/// The way from photo `i` to photo `j`.
fn chain(ways: &[Way], i: usize, j: usize) -> Sim {
    if i <= j {
        ways[i..j].iter().fold(Sim::STILL, |m, w| m.then(w.way))
    } else {
        (ways[j..i].iter().rev()).fold(Sim::STILL, |m, w| m.then(w.way.back()))
    }
}

/// Where a photo is in the frame.
#[derive(Debug, Clone, Copy)]
struct Place {
    /// The subject's middle in the photo, and where the frame has it.
    from: (f32, f32),
    to: (f32, f32),
    /// The photo's zoom, against the evened one (its logarithm).
    zoom: f32,
}

#[derive(Debug, Clone, Copy)]
struct Crop {
    scale: f32,
    x: f32,
    y: f32,
}

/// How light a photo is against the others, and how much darker its corners.
#[derive(Debug, Clone, Copy, Default)]
struct Light {
    whole: f32,
    corners: (f32, f32),
}

impl Light {
    /// By what a pixel there is to be multiplied.
    fn at(&self, x: f32, y: f32, corner: f32) -> f32 {
        let r = (x * x + y * y) / corner;
        (-(self.whole + self.corners.0 * r + self.corners.1 * r * r)).exp()
    }
}

/// How a burst's photos lie over one another.
#[derive(Debug)]
pub struct Layers {
    aspect: f32,
    behind: Vec<Way>,
    subject: Vec<Way>,
    /// The subject, cut out, in each photo; and with some room around it.
    masks: Vec<Sheet>,
    wide: Vec<Sheet>,
    lights: Vec<Light>,
    places: Vec<Place>,
    crop: Crop,
}

/// The photos a frame is made of.
pub struct Photo {
    img: RgbImage,
    /// Very soft and without the subject, for what no photo shows.
    soft: Vec<[f32; 3]>,
    soft_w: usize,
}

/// `f(i)` for each of `n`, on several threads.
fn each<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let part = n.div_ceil(threads).max(1);
    let mut out: Vec<Option<T>> = (0..n).map(|_| None).collect();
    std::thread::scope(|s| {
        for (t, chunk) in out.chunks_mut(part).enumerate() {
            let f = &f;
            s.spawn(move || {
                for (i, o) in chunk.iter_mut().enumerate() {
                    *o = Some(f(t * part + i));
                }
            });
        }
    });
    out.into_iter().flatten().collect()
}

impl Layers {
    /// `photos` are [`small`] copies, `pairs` the points in each and the
    /// next, `times` when they were taken (seconds).
    pub fn find(photos: &[RgbImage], pairs: &[Vec<Pair>], times: &[f32]) -> Option<Self> {
        let n = photos.len();
        let (w, h) = photos.first()?.dimensions();
        if n < 2 || pairs.len() + 1 != n || times.len() != n {
            return None;
        }
        if photos.iter().any(|p| p.dimensions() != (w, h)) {
            return None;
        }
        let aspect = h as f32 / w.max(1) as f32;
        let steps = each(n - 1, |k| step(&pairs[k], aspect));
        let both = steps.iter().filter(|s| s.behind.is_some()).count();
        if both * 3 < (n - 1) * 2 {
            return None;
        }
        let (behind, subject, seen) = two_ways(&steps, times)?;
        let areas = areas(&subject, &seen)?;
        let mut out = Self {
            aspect,
            behind,
            subject,
            masks: Vec::new(),
            wide: Vec::new(),
            lights: vec![Light::default(); n],
            places: Vec::new(),
            crop: Crop {
                scale: 1.0,
                x: 0.0,
                y: 0.0,
            },
        };
        out.lights = out.even_light(photos, &areas);
        let lit = each(n, |k| out.lit(k, &photos[k]));
        out.cut_out(&lit, &areas);
        // Hardly a subject, or nearly everything: not what it seemed.
        let share = |m: &Sheet| m.v.iter().sum::<f32>() / m.v.len() as f32;
        let fine = out.masks.iter().all(|m| (0.002..0.6).contains(&share(m)));
        if !fine || out.misfit(&lit) > MISFIT {
            return None;
        }
        out.place(&areas, times);
        Some(out)
    }

    /// The share of a photo's width that the frame shows.
    pub fn shows(&self) -> f32 {
        self.crop.scale
    }

    fn corner(&self) -> f32 {
        0.25 * (1.0 + self.aspect * self.aspect)
    }

    fn half(&self) -> f32 {
        self.aspect / 2.0
    }

    fn lit(&self, k: usize, img: &RgbImage) -> [Sheet; 3] {
        let (w, h) = (img.width() as usize, img.height() as usize);
        [0, 1, 2].map(|c| {
            let mut s = Sheet {
                w,
                h,
                v: vec![0.0; w * h],
            };
            for (i, p) in img.pixels().enumerate() {
                let (x, y) = s.place(i);
                let l = self.lights[k].at(x, y, self.corner());
                s.v[i] = (f32::from(p.0[c]) / 255.0 * l).min(1.0);
            }
            s
        })
    }

    fn inside(&self, x: f32, y: f32) -> bool {
        x.abs() < 0.497 && y.abs() < self.half() - 0.003
    }

    /// Each photo's light, from what is behind and in two of them.
    fn even_light(&self, photos: &[RgbImage], areas: &[Area]) -> Vec<Light> {
        let n = photos.len();
        let green: Vec<Sheet> = (photos.iter())
            .map(|p| Sheet {
                w: p.width() as usize,
                h: p.height() as usize,
                v: p.pixels().map(|p| f32::from(p.0[1]) / 255.0).collect(),
            })
            .collect();
        let m = n + 2;
        let (mut a, mut b) = (vec![vec![0.0f64; m]; m], vec![0.0f64; m]);
        (0..m).for_each(|i| a[i][i] = 1.0);
        for k in 0..n - 1 {
            let mut seen: Vec<(f32, f32, f32)> = Vec::new();
            for i in (0..green[k].v.len()).step_by(7) {
                let (x, y) = green[k].place(i);
                let (u, v) = self.behind[k].way.at(x, y);
                let busy = within(&areas[k], 0.05, x, y) || within(&areas[k + 1], 0.05, u, v);
                if busy || !self.inside(u, v) {
                    continue;
                }
                let d = ((green[k + 1].at(u, v) + 0.02) / (green[k].v[i] + 0.02)).ln();
                let r = |x: f32, y: f32| (x * x + y * y) / self.corner();
                seen.push((d, r(x, y), r(u, v)));
            }
            let mut d: Vec<f32> = seen.iter().map(|s| s.0).collect();
            d.sort_by(f32::total_cmp);
            let mid = d.get(d.len() / 2).copied().unwrap_or(0.0);
            for (d, r0, r1) in seen.into_iter().filter(|s| (s.0 - mid).abs() < 0.12) {
                let row = [
                    (k, -1.0),
                    (k + 1, 1.0),
                    (n, f64::from(r1 - r0)),
                    (n + 1, f64::from(r1 * r1 - r0 * r0)),
                ];
                for (i, p) in row {
                    b[i] += p * f64::from(d);
                    for (j, q) in row {
                        a[i][j] += p * q;
                    }
                }
            }
        }
        let g = solve(a, b);
        let at = |i: usize| (g[i] as f32).clamp(-0.3, 0.3);
        (0..n)
            .map(|k| Light {
                whole: at(k),
                corners: (at(n), at(n + 1)),
            })
            .collect()
    }

    /// The share of the picture that is not where the layers say it went to,
    /// from each photo to the next; the middle one of them all.
    fn misfit(&self, lit: &[[Sheet; 3]]) -> f32 {
        let mut all = each(self.behind.len(), |k| {
            let (a, b) = (&lit[k][1], &lit[k + 1][1]);
            let (mut bad, mut n) = (0usize, 1usize);
            for i in 0..a.v.len() {
                let (x, y) = a.place(i);
                let mine = self.masks[k].v[i];
                let ways = if mine > 0.5 {
                    &self.subject
                } else {
                    &self.behind
                };
                let (u, v) = ways[k].way.at(x, y);
                let hid = self.wide[k + 1].at(u, v);
                // Its edge, and what the subject hides now, can not tell.
                let edge = self.wide[k].v[i] > 0.1 && mine <= 0.99;
                if !self.inside(u, v) || edge || (mine <= 0.5 && hid > 0.1) {
                    continue;
                }
                n += 1;
                // Half a pixel off is no fault.
                let d = (a.v[i] - b.at(u, v)).abs();
                if d > 0.12 {
                    let step = 1.0 / a.w as f32;
                    let near = [(-step, 0.0), (step, 0.0), (0.0, -step), (0.0, step)];
                    let least = near.iter().fold(d, |m, (dx, dy)| {
                        m.min((a.v[i] - b.at(u + dx, v + dy)).abs())
                    });
                    bad += usize::from(least > 0.12);
                }
            }
            bad as f32 / n as f32
        });
        all.sort_by(f32::total_cmp);
        all[all.len() / 2]
    }

    /// Cut the subject out of each photo: what is not as the other photos
    /// have the same place, once the subject is out of the way there.
    fn cut_out(&mut self, lit: &[[Sheet; 3]], areas: &[Area]) {
        let n = lit.len();
        let (w, h) = (lit[0][0].w, lit[0][0].h);
        let sheet = |v: Vec<f32>| Sheet { w, h, v };
        let stays: Vec<Sheet> = each(n, |k| sheet(self.stays(lit, &areas[k], k)));
        // 0 or 1; a half where no other photo shows what is behind.
        let mut raw = vec![sheet(vec![0.5; w * h]); n];
        // At first all around the subject is taken to be hidden by it. Its
        // shape, once known, leaves more to be seen: next to a plane that
        // flies along, much is only seen close to it.
        for look in 0..LOOKS {
            raw = each(n, |k| {
                sheet(self.differs(lit, areas, k, &raw[k].v, look == 0))
            });
            let open = each(n, |k| sheet(spread(&lit[k], &raw[k].v)));
            self.masks = each(n, |k| {
                sheet(self.agreed(&raw, &open, &stays[k], &areas[k], k))
            });
            self.wide = each(n, |k| {
                sheet(blur(&most(&self.masks[k].v, w, h, 4), w, h, 1.0))
            });
        }
    }

    /// Where photo `k` is not as the others have it; `known` where that has
    /// been told before.
    fn differs(
        &self,
        lit: &[[Sheet; 3]],
        areas: &[Area],
        k: usize,
        known: &[f32],
        first: bool,
    ) -> Vec<f32> {
        let (w, h) = (lit[k][0].w, lit[k][0].h);
        // Where nothing is seen of it, the photo itself: no difference.
        let mut plate = [0, 1, 2].map(|c| lit[k][c].v.clone());
        let mut seen = vec![false; w * h];
        let near = k.saturating_sub(FAR)..(k + FAR + 1).min(lit.len());
        let to: Vec<(usize, Sim)> = near
            .filter(|q| *q != k)
            .map(|q| (q, chain(&self.behind, k, q)))
            .collect();
        for i in 0..w * h {
            let (x, y) = lit[k][0].place(i);
            if !within(&areas[k], ROOM + 0.02, x, y) {
                continue;
            }
            let mut v: [Vec<f32>; 3] = Default::default();
            for (q, m) in &to {
                let (a, b) = m.at(x, y);
                let hid = match first {
                    true => within(&areas[*q], ROOM, a, b),
                    false => self.wide[*q].at(a, b) > 0.01,
                };
                if self.inside(a, b) && !hid {
                    (0..3).for_each(|c| v[c].push(lit[*q][c].at(a, b)));
                }
            }
            seen[i] = !v[0].is_empty();
            for c in 0..3 {
                v[c].sort_by(f32::total_cmp);
                if let Some(v) = v[c].get(v[c].len() / 2) {
                    plate[c][i] = *v;
                }
            }
        }
        let mut on = vec![0.0f32; w * h];
        for c in 0..3 {
            let (lo, hi) = (least(&plate[c], w, h, 2), most(&plate[c], w, h, 2));
            let (own, other) = (blur(&lit[k][c].v, w, h, 0.8), blur(&plate[c], w, h, 0.8));
            for i in 0..w * h {
                let v = lit[k][c].v[i];
                if v - hi[i] > 0.035 || lo[i] - v > 0.035 || (own[i] - other[i]).abs() > 0.09 {
                    on[i] = 1.0;
                }
            }
        }
        let on = closed(&on, w, h, 2);
        let on = most(&least(&on, w, h, 1), w, h, 1);
        (0..w * h)
            .map(|i| {
                let (x, y) = lit[k][0].place(i);
                match within(&areas[k], ROOM, x, y) {
                    false => 0.0,
                    true if known[i] != 0.5 => known[i],
                    true if seen[i] => on[i],
                    true => 0.5,
                }
            })
            .collect()
    }

    /// The share of the other photos in which a place on the subject looks
    /// as in photo `k`: all of them on it, few where what is behind moves on.
    fn stays(&self, lit: &[[Sheet; 3]], area: &Area, k: usize) -> Vec<f32> {
        let to: Vec<(usize, Sim)> = (k.saturating_sub(FAR)..(k + FAR + 1).min(lit.len()))
            .filter(|q| *q != k)
            .map(|q| (q, chain(&self.subject, k, q)))
            .collect();
        let own = &lit[k];
        let step = 1.0 / own[0].w as f32;
        (0..own[0].v.len())
            .map(|i| {
                let (x, y) = own[0].place(i);
                if !within(area, ROOM, x, y) {
                    return 0.0;
                }
                let (mut same, mut count) = (0.0f32, 0.0f32);
                for (q, m) in &to {
                    let (a, b) = m.at(x, y);
                    if !self.inside(a, b) {
                        continue;
                    }
                    // A pixel off is no difference.
                    let alike = (0..9).any(|j| {
                        let (dx, dy) = ((j % 3) as f32 - 1.0, (j / 3) as f32 - 1.0);
                        (0..3).all(|c| {
                            let v = lit[*q][c].at(a + dx * step, b + dy * step);
                            (own[c].v[i] - v).abs() < STAYS
                        })
                    });
                    count += 1.0;
                    same += f32::from(alike);
                }
                same / f32::max(count, 1.0)
            })
            .collect()
    }

    /// The subject's shape in photo `k`, on which the photos around agree.
    fn agreed(
        &self,
        raw: &[Sheet],
        open: &[Sheet],
        stays: &Sheet,
        area: &Area,
        k: usize,
    ) -> Vec<f32> {
        let (w, h) = (raw[k].w, raw[k].h);
        let to: Vec<(usize, Sim)> = (k.saturating_sub(3)..(k + 4).min(raw.len()))
            .map(|q| (q, chain(&self.subject, k, q)))
            .collect();
        let on: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = raw[k].place(i);
                if !within(area, ROOM, x, y) {
                    return 0.0;
                }
                let (mut sum, mut count) = (0.0, 0.0);
                let (mut clear, mut all) = (0.0, 0.0f32);
                for (q, m) in &to {
                    let (a, b) = m.at(x, y);
                    if !self.inside(a, b) {
                        continue;
                    }
                    let v = raw[*q].at(a, b);
                    // A half says nothing.
                    if (v - 0.5).abs() > 0.1 {
                        sum += v;
                        count += 1.0;
                    }
                    clear += open[*q].at(a, b);
                    all += 1.0;
                }
                f32::from(match count > 0.0 {
                    true => sum / count * 0.7 + raw[k].v[i] * 0.3 > 0.5,
                    // Never seen without it in any photo.
                    false => stays.v[i] > 0.5 && clear < 0.5 * all.max(1.0),
                })
            })
            .collect();
        let on = tidy(&closed(&on, w, h, 2), w, h);
        (blur(&on, w, h, 1.0).iter())
            .map(|v| (v * 1.6 - 0.2).clamp(0.0, 1.0))
            .collect()
    }

    /// Put the photos in the frame: the subject's way and size evened out,
    /// and as close as it takes to show only what was photographed.
    fn place(&mut self, areas: &[Area], times: &[f32]) {
        let n = areas.len();
        let mid = (
            (areas[0][0] + areas[0][2]) / 2.0,
            (areas[0][1] + areas[0][3]) / 2.0,
        );
        let to: Vec<Sim> = (0..n).map(|k| chain(&self.subject, 0, k)).collect();
        let at: Vec<(f32, f32)> = to.iter().map(|m| m.at(mid.0, mid.1)).collect();
        let size: Vec<f32> = to.iter().map(|m| m.zoom().ln()).collect();
        let one = |f: fn(&(f32, f32)) -> f32| even(&at.iter().map(f).collect::<Vec<_>>(), times);
        let (x, y, s) = (one(|p| p.0), one(|p| p.1), even(&size, times));
        self.places = (0..n)
            .map(|k| Place {
                from: at[k],
                to: (x[k], y[k]),
                zoom: size[k] - s[k],
            })
            .collect();
        let (mut best, mut cost) = (self.crop, f32::MAX);
        let steps = ((1.0 - CLOSEST) / 0.02) as i32;
        for c in 0..=steps {
            let scale = 1.0 - c as f32 * 0.02;
            let tries: Vec<Crop> = (-6..=6)
                .flat_map(|i| (-4..=4).map(move |j| (i, j)))
                .map(|(i, j)| Crop {
                    scale,
                    x: i as f32 * 0.02,
                    y: j as f32 * 0.02,
                })
                .collect();
            let costs = each(tries.len(), |i| self.missing(tries[i], areas));
            for (t, v) in tries.into_iter().zip(costs) {
                // The middle, when it is all the same.
                let v = v + (t.x.abs() + t.y.abs()) * 1e-3;
                if v < cost - 5e-4 || (v < cost && t.scale == best.scale) {
                    (best, cost) = (t, v);
                }
            }
        }
        self.crop = best;
    }

    /// How bad a crop is: the share of it that was never photographed, and
    /// more so what it cuts off the subject.
    fn missing(&self, crop: Crop, areas: &[Area]) -> f32 {
        let n = areas.len();
        let (mut bad, mut all) = (0.0f32, 0.0f32);
        let mut cut = 0.0f32;
        for (k, area) in areas.iter().enumerate() {
            let parts: &[f32] = if k + 1 < n { &[0.0, 0.3, 0.7] } else { &[0.0] };
            for &t in parts {
                let back = self.back(k, t);
                let to: Vec<(usize, Sim)> = (k.saturating_sub(NEARBY)..(k + NEARBY + 1).min(n))
                    .map(|q| (q, back.then(chain(&self.behind, k, q))))
                    .collect();
                for i in 0..13 {
                    for j in 0..9 {
                        let (x, y) = (i as f32 / 12.0 - 0.5, (j as f32 / 8.0 - 0.5) * self.aspect);
                        let (x, y) = self.shown(k, t, crop, x, y);
                        // Reached by a photo, and not only behind the subject.
                        let (mut seen, mut clear) = (false, false);
                        for (q, m) in &to {
                            let (u, v) = m.at(x, y);
                            if self.inside(u * 1.015, v * 1.015) {
                                seen = true;
                                clear |= self.wide[*q].at(u, v) < 0.5;
                            }
                        }
                        let over = || self.masks[k].at(x, y) > 0.5;
                        all += 1.0;
                        bad += match (seen, clear || over()) {
                            (false, _) => 1.0,
                            (true, false) => 0.3,
                            _ => 0.0,
                        };
                    }
                }
            }
            // The frame's corners in the photo, against the subject's.
            let (l, t) = self.shown(k, 0.0, crop, -0.5, -self.half());
            let (r, b) = self.shown(k, 0.0, crop, 0.5, self.half());
            let a = [
                area[0].max(-0.5),
                area[1].max(-self.half()),
                area[2].min(0.5),
                area[3].min(self.half()),
            ];
            let over = |v: f32| v.max(0.0);
            cut += over(l - a[0]) + over(t - a[1]) + over(a[2] - r) + over(a[3] - b);
        }
        bad / all.max(1.0) + 5.0 * cut / n as f32
    }

    /// From what is behind at `t` on the way to the next, back to photo `k`.
    fn back(&self, k: usize, t: f32) -> Sim {
        match self.behind.get(k) {
            Some(w) if t > 0.0 => w.way.part(t).back(),
            _ => Sim::STILL,
        }
    }

    /// The place in photo `k` (or `t` on the way to the next) that the frame
    /// has at (`x`, `y`).
    fn shown(&self, k: usize, t: f32, crop: Crop, x: f32, y: f32) -> (f32, f32) {
        let a = self.places[k];
        let b = self.places.get(k + 1).copied().unwrap_or(a);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        let zoom = mix(a.zoom, b.zoom).exp();
        (
            (x * crop.scale + crop.x - mix(a.to.0, b.to.0)) * zoom + mix(a.from.0, b.from.0),
            (y * crop.scale + crop.y - mix(a.to.1, b.to.1)) * zoom + mix(a.from.1, b.from.1),
        )
    }

    /// Photo `k`, ready for [`Layers::frame`].
    pub fn photo(&self, k: usize, img: RgbImage) -> Photo {
        let (w, h) = (48usize, ((48.0 * self.aspect).round() as usize).max(1));
        let tiny = imageops::resize(&img, w as u32, h as u32, FilterType::Triangle);
        let at = Sheet {
            w,
            h,
            v: Vec::new(),
        };
        let clear: Vec<f32> = (0..w * h)
            .map(|i| {
                let (x, y) = at.place(i);
                1.0 - self.wide[k].at(x, y).min(1.0) + 1e-3
            })
            .collect();
        let n = blur(&clear, w, h, 2.0);
        let c = [0, 1, 2].map(|c| {
            let v: Vec<f32> = (tiny.pixels().zip(&clear))
                .map(|(p, k)| f32::from(p.0[c]) * k)
                .collect();
            blur(&v, w, h, 2.0)
        });
        Photo {
            img,
            soft: (0..w * h)
                .map(|i| [0, 1, 2].map(|j| c[j][i] / n[i].max(1e-6)))
                .collect(),
            soft_w: w,
        }
    }

    /// The frame `t` (0–1) of the way from photo `k` to the next. `photos`
    /// gives those from [`Layers::needs`].
    pub fn frame<'a>(
        &self,
        k: usize,
        t: f32,
        size: (u32, u32),
        photos: &(dyn Fn(usize) -> Option<&'a Photo> + Sync),
    ) -> RgbImage {
        let n = self.places.len();
        let j = (k + 1).min(n - 1);
        // Mostly one photo: two at once are never quite as sharp.
        let m = ((t - 0.3) / 0.4).clamp(0.0, 1.0);
        let mix = m * m * (3.0 - 2.0 * m);
        let back = self.back(k, t);
        // The photos by how near they are, and how much each counts.
        let mut from: Vec<(usize, Sim, f32)> = self
            .needs(k)
            .map(|q| {
                let much = match q {
                    _ if q == k => 1.0 - mix,
                    _ if q == j => mix,
                    _ => 5e-3 * 0.01f32.powf((q as f32 - k as f32 - t).abs() - 1.0),
                };
                (q, back.then(chain(&self.behind, k, q)), much.max(1e-5))
            })
            .collect();
        from.sort_by(|a, b| b.2.total_cmp(&a.2));
        let last = if t < 0.5 { k } else { j };
        let still = Way {
            way: Sim::STILL,
            rest: Rest::default(),
        };
        let front = self.subject.get(k).copied().unwrap_or(still);
        let front_back = front.way.part(t).back();
        let rest = self.behind.get(k).map_or(Rest::default(), |w| w.rest);
        let mut out = RgbImage::new(size.0, size.1);
        let row = size.0 as usize * 3;
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
        let rows = (size.1 as usize).div_ceil(threads).max(1);
        let from = &from;
        std::thread::scope(|s| {
            for (part, chunk) in out.chunks_mut(row * rows).enumerate() {
                s.spawn(move || {
                    for (r, line) in chunk.chunks_mut(row).enumerate() {
                        let oy =
                            ((part * rows + r) as f32 + 0.5 - size.1 as f32 / 2.0) / size.0 as f32;
                        for (i, px) in line.chunks_mut(3).enumerate() {
                            let ox = (i as f32 + 0.5) / size.0 as f32 - 0.5;
                            let (x, y) = self.shown(k, t, self.crop, ox, oy);
                            let mut sum = [0.0f32; 3];
                            let mut all = 0.0f32;
                            let a = back.at(x, y);
                            let d = rest.at(a.0, a.1);
                            for (q, way, much) in from {
                                if all > 0.5 {
                                    break;
                                }
                                let (mut u, mut v) = way.at(x, y);
                                // Both ends meet where the points did.
                                let bend = if *q == k { -t } else { 1.0 - t };
                                if *q == k || *q == j {
                                    (u, v) = (u + d.0 * bend, v + d.1 * bend);
                                }
                                let edge = (0.5 - u.abs()).min(self.half() - v.abs()) / FADE;
                                if edge <= 0.0 {
                                    continue;
                                }
                                let hid = self.wide[*q].at(u, v);
                                // Not a trace of the subject: it would show where
                                // there is nothing else.
                                let mut clear = (1.0 - hid * 1.03).max(0.0);
                                if clear < 1e-4 && self.masks[*q].at(u, v) < 0.02 {
                                    // Close to it: only for want of better.
                                    clear = 1e-4;
                                }
                                let w = edge.min(1.0).powi(2) * clear * much;
                                if w > 1e-8 {
                                    if let Some(p) = photos(*q) {
                                        let c = self.colour(*q, p, u, v, *much > 0.1);
                                        (0..3).for_each(|i| sum[i] += c[i] * w);
                                        all += w;
                                    }
                                }
                            }
                            if all < 1e-5 {
                                if let Some(p) = photos(last) {
                                    let (u, v) = back.then(chain(&self.behind, k, last)).at(x, y);
                                    let c = p.beside(u, v, self.half());
                                    (0..3).for_each(|i| sum[i] += c[i] * 1e-7);
                                    all += 1e-7;
                                }
                            }
                            let all = all.max(1e-9);
                            let mut c = sum.map(|v| v / all);
                            let a = front_back.at(x, y);
                            let d = front.rest.at(a.0, a.1);
                            let a = (a.0 - t * d.0, a.1 - t * d.1);
                            let b = front.way.at(a.0, a.1);
                            let b = (b.0 + d.0, b.1 + d.1);
                            let (mut over, mut much) = ([0.0f32; 3], 0.0f32);
                            for (q, (u, v), w) in [(k, a, 1.0 - mix), (j, b, mix)] {
                                let w = w * self.masks[q].at(u, v);
                                if w > 1e-3 {
                                    if let Some(p) = photos(q) {
                                        let c = self.colour(q, p, u, v, true);
                                        (0..3).for_each(|i| over[i] += c[i] * w);
                                        much += w;
                                    }
                                }
                            }
                            (0..3).for_each(|i| c[i] = c[i] * (1.0 - much) + over[i]);
                            for (p, v) in px.iter_mut().zip(c) {
                                *p = v.round().clamp(0.0, 255.0) as u8;
                            }
                        }
                    }
                });
            }
        });
        out
    }

    /// The photos that frames from `k` to the next are made of.
    pub fn needs(&self, k: usize) -> std::ops::Range<usize> {
        k.saturating_sub(NEARBY)..(k + NEARBY + 2).min(self.places.len())
    }

    fn colour(&self, k: usize, p: &Photo, x: f32, y: f32, fine: bool) -> [f32; 3] {
        let l = self.lights[k].at(x, y, self.corner());
        let w = p.img.width() as f32;
        let (x, y) = (
            (x + 0.5) * w - 0.5,
            y * w + p.img.height() as f32 / 2.0 - 0.5,
        );
        if fine {
            sharp(&p.img, x, y).map(|v| v * l)
        } else {
            super::motion::pixel(&p.img, x, y).map(|v| v * l)
        }
    }
}

impl Photo {
    /// Beside the photo: its edge goes on, very soft.
    fn beside(&self, x: f32, y: f32, half: f32) -> [f32; 3] {
        let w = self.soft_w as f32;
        let h = (self.soft.len() / self.soft_w) as f32;
        let x = ((x.clamp(-0.5, 0.5) + 0.5) * w - 0.5).clamp(0.0, w - 1.0);
        let y = ((y.clamp(-half, half) / (2.0 * half) + 0.5) * h - 0.5).clamp(0.0, h - 1.0);
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(w as usize - 1), (y0 + 1).min(h as usize - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |x: usize, y: usize| self.soft[y * self.soft_w + x];
        let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
        [0, 1, 2].map(|i| {
            (a[i] * (1.0 - fx) + b[i] * fx) * (1.0 - fy) + (c[i] * (1.0 - fx) + d[i] * fx) * fy
        })
    }
}

/// `img` at (`x`, `y`) in pixels from the sixteen nearest: sharper than
/// four, so that a frame in between looks like the photos.
fn sharp(img: &RgbImage, x: f32, y: f32) -> [f32; 3] {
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
    for (j, ky) in ky.iter().enumerate() {
        let row = (y0 as isize + j as isize - 1).clamp(0, h - 1) * w;
        for (i, kx) in kx.iter().enumerate() {
            let at = ((row + (x0 as isize + i as isize - 1).clamp(0, w - 1)) * 3) as usize;
            (0..3).for_each(|c| out[c] += f32::from(raw[at + c]) * kx * ky);
        }
    }
    out.map(|v| v.clamp(0.0, 255.0))
}

/// The points of the subject in each photo.
type Seen = Vec<Vec<(f32, f32)>>;
type Found = (Vec<Way>, Vec<Way>, Seen);

fn seen(n: usize, steps: impl Iterator<Item = (usize, Vec<Pair>)>) -> Seen {
    let mut out: Seen = vec![Vec::new(); n];
    for (k, pairs) in steps {
        out[k].extend(pairs.iter().map(|p| p.0));
        out[k + 1].extend(pairs.iter().map(|p| p.1));
    }
    out
}

/// Both ways for each photo to the next. Where only one was found the other
/// follows from it: the two drift apart steadily.
fn two_ways(steps: &[Step], times: &[f32]) -> Option<Found> {
    let mut drift: Vec<(f32, f32)> = Vec::new();
    for (k, s) in steps.iter().enumerate() {
        if let (Some((b, _)), Some((f, pairs))) = (&s.behind, &s.subject) {
            let n = pairs.len().max(1) as f32;
            let c = (pairs.iter()).fold((0.0, 0.0), |c, p| (c.0 + p.0 .0 / n, c.1 + p.0 .1 / n));
            let (p, q) = (b.at(c.0, c.1), f.at(c.0, c.1));
            let dt = (times[k + 1] - times[k]).max(1e-3);
            drift.push(((p.0 - q.0) / dt, (p.1 - q.1) / dt));
        }
    }
    let middle = |f: fn(&(f32, f32)) -> f32| {
        let mut v: Vec<f32> = drift.iter().map(f).collect();
        v.sort_by(f32::total_cmp);
        v.get(v.len() / 2).copied()
    };
    let (vx, vy) = (middle(|d| d.0)?, middle(|d| d.1)?);
    let (mut behind, mut front, mut points) = (Vec::new(), Vec::new(), Vec::new());
    for (k, s) in steps.iter().enumerate() {
        let dt = times[k + 1] - times[k];
        let way = |way: Sim, pairs: &[Pair]| Way {
            way,
            rest: Rest::of(way, pairs),
        };
        let moved = |m: Sim, by: f32| Way {
            way: Sim {
                x: m.x + vx * dt * by,
                y: m.y + vy * dt * by,
                ..m
            },
            rest: Rest::default(),
        };
        match (&s.behind, &s.subject) {
            (Some((b, bp)), Some((f, fp))) => {
                behind.push(way(*b, bp));
                front.push(way(*f, fp));
                points.push((k, fp.clone()));
            }
            // One movement was seen: at the sides it is what is behind.
            (_, Some((m, p))) => {
                let sides = p.iter().filter(|p| p.0 .0.abs() > 0.3).count();
                if sides * 4 > p.len() {
                    behind.push(way(*m, p));
                    front.push(moved(*m, -1.0));
                } else {
                    front.push(way(*m, p));
                    behind.push(moved(*m, 1.0));
                    points.push((k, p.clone()));
                }
            }
            _ => return None,
        }
    }
    Some((behind, front, seen(steps.len() + 1, points.into_iter())))
}

/// The subject's box in each photo: one for all, carried along with it.
fn areas(ways: &[Way], seen: &Seen) -> Option<Vec<Area>> {
    let mut at: Vec<(f32, f32)> = Vec::new();
    for (k, points) in seen.iter().enumerate() {
        let m = chain(ways, k, 0);
        at.extend(points.iter().map(|p| m.at(p.0, p.1)));
    }
    if at.is_empty() {
        return None;
    }
    let ends = |f: fn(&(f32, f32)) -> f32| {
        let mut v: Vec<f32> = at.iter().map(f).collect();
        v.sort_by(f32::total_cmp);
        let n = v.len() - 1;
        (v[n / 50], v[n - n / 50])
    };
    let ((l, r), (t, b)) = (ends(|p| p.0), ends(|p| p.1));
    Some(
        (0..seen.len())
            .map(|k| {
                let m = chain(ways, 0, k);
                let c = [m.at(l, t), m.at(r, t), m.at(l, b), m.at(r, b)];
                let end = |f: fn(&(f32, f32)) -> f32, g: fn(f32, f32) -> f32| {
                    c.iter().map(f).reduce(g).unwrap_or(0.0)
                };
                [
                    end(|p| p.0, f32::min),
                    end(|p| p.1, f32::min),
                    end(|p| p.0, f32::max),
                    end(|p| p.1, f32::max),
                ]
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::super::points::{same, Points};
    use super::*;
    use image::Rgb;

    /// Something to go by everywhere: blocks of different greys and sizes.
    fn town(x: f32, y: f32) -> [u8; 3] {
        let cell = |n: f32, k: u32| {
            let (i, j) = ((x / n).floor() as i32 as u32, (y / n).floor() as i32 as u32);
            let v = (i.wrapping_mul(73_856_093) ^ j.wrapping_mul(19_349_663) ^ k)
                .wrapping_mul(2_654_435_761);
            (v >> 25) as u8
        };
        let v = 50 + cell(23.0, 1) / 2 + cell(9.0, 7) / 3;
        [v, v, v.saturating_add(20)]
    }

    const PLANE: (f32, f32, f32, f32) = (250.0, 170.0, 210.0, 60.0);

    /// A red plane, always about there, before a town that moves by `on`.
    fn photo(on: f32, wobble: f32) -> RgbImage {
        RgbImage::from_fn(720, 480, |x, y| {
            let (x, y) = (x as f32, y as f32);
            let (u, v) = (x - PLANE.0 - wobble, y - PLANE.1);
            if (0.0..PLANE.2).contains(&u) && (0.0..PLANE.3).contains(&v) {
                let dark = town(u + 5000.0, v)[0] > 95;
                return Rgb(if dark { [120, 10, 10] } else { [240, 60, 60] });
            }
            Rgb(town(x - on + 9000.0, y))
        })
    }

    fn find(all: &[RgbImage]) -> Option<Layers> {
        let points: Vec<Points> = all.iter().map(Points::of).collect();
        let pairs: Vec<_> = points.windows(2).map(|w| same(&w[0], &w[1])).collect();
        let times: Vec<f32> = (0..all.len()).map(|i| i as f32 / 3.0).collect();
        let copies: Vec<RgbImage> = all.iter().map(small).collect();
        Layers::find(&copies, &pairs, &times)
    }

    #[test]
    fn a_plane_before_a_town_is_one_stiff_plane() {
        let wobble = [0.0, 14.0, -9.0, 11.0, -4.0, 6.0];
        let all: Vec<RgbImage> = (wobble.iter().enumerate())
            .map(|(i, w)| photo(i as f32 * 130.0, *w))
            .collect();
        let l = find(&all).expect("two movements");
        assert!((CLOSEST..=1.0).contains(&l.shows()), "{}", l.shows());
        let ready: Vec<Photo> = (all.iter().enumerate())
            .map(|(k, p)| l.photo(k, p.clone()))
            .collect();
        let mut at = Vec::new();
        for (k, t) in [(1, 0.0), (1, 0.5), (2, 0.0), (2, 0.5), (3, 0.0), (3, 0.5)] {
            let f = l.frame(k, t, (720, 480), &|q| ready.get(q));
            let red: Vec<(u32, u32)> = (f.enumerate_pixels())
                .filter(|(_, _, p)| i32::from(p.0[0]) - i32::from(p.0[1]) > 60)
                .map(|(x, y, _)| (x, y))
                .collect();
            let ends = |v: Vec<u32>| (*v.iter().min().unwrap(), *v.iter().max().unwrap());
            let (l0, r0) = ends(red.iter().map(|p| p.0).collect());
            let (t0, b0) = ends(red.iter().map(|p| p.1).collect());
            let (w, h) = ((r0 - l0 + 1) as f32, (b0 - t0 + 1) as f32);
            // Not bent, not twice: a full box of the plane's shape.
            let wide = PLANE.2 / l.shows();
            assert!((w - wide).abs() < 8.0, "{k} {t}: {w} wide, not {wide}");
            assert!(
                (w / h - PLANE.2 / PLANE.3).abs() < 0.3,
                "{k} {t}: {w} x {h}"
            );
            assert!(red.len() as f32 > 0.93 * w * h, "{k} {t}: with holes");
            at.push(l0 as f32);
        }
        // Its wobble is gone.
        let jolt = (at.windows(3)).fold(0.0f32, |m, w| m.max((w[2] - 2.0 * w[1] + w[0]).abs()));
        assert!(jolt < 4.0, "{at:?}");
    }

    /// A smooth white nose has no corners to be found by, and the plane
    /// itself hides what is behind it in the other photos.
    #[test]
    fn the_smooth_nose_belongs_to_the_plane() {
        const NOSE: f32 = 50.0;
        let all: Vec<RgbImage> = (0..5)
            .map(|i| {
                let mut p = photo(i as f32 * 260.0, 0.0);
                for (x, y, c) in p.enumerate_pixels_mut() {
                    let (u, v) = (PLANE.0 - x as f32, y as f32 - PLANE.1);
                    // Round at its end.
                    let end = NOSE * (1.0 - (v / PLANE.3 * 2.0 - 1.0).powi(2)).max(0.0).sqrt();
                    if (0.0..PLANE.3).contains(&v) && u > 0.0 && u < end {
                        *c = Rgb([250, 250, 250]);
                    }
                }
                p
            })
            .collect();
        let l = find(&all).expect("two movements");
        for (k, m) in l.masks.iter().enumerate() {
            let at = |x: f32, y: f32| m.at(x / 720.0 - 0.5, (y - 240.0) / 720.0);
            let mid = PLANE.1 + PLANE.3 / 2.0;
            for x in [5.0, 20.0, 35.0, 44.0] {
                assert!(at(PLANE.0 - x, mid) > 0.9, "photo {k}, {x} px of the nose");
            }
            for (x, y) in [
                (NOSE + 12.0, mid),
                (45.0, PLANE.1 - 6.0),
                (-60.0, PLANE.1 - 12.0),
            ] {
                assert!(at(PLANE.0 - x, y) < 0.1, "photo {k}: the town at {x}, {y}");
            }
        }
    }

    #[test]
    fn what_moves_as_one_is_not_taken_apart() {
        let all: Vec<RgbImage> = (0..5)
            .map(|i| {
                RgbImage::from_fn(720, 480, |x, y| {
                    Rgb(town(x as f32 - i as f32 * 20.0 + 9000.0, y as f32))
                })
            })
            .collect();
        assert!(find(&all).is_none());
        // Nor what has nothing to go by.
        let plain = vec![RgbImage::from_pixel(720, 480, Rgb([120, 160, 200])); 5];
        assert!(find(&plain).is_none());
    }

    #[test]
    fn a_photo_lighter_than_the_others_is_evened() {
        let mut all: Vec<RgbImage> = (0..5).map(|i| photo(i as f32 * 130.0, 0.0)).collect();
        for p in all[2].pixels_mut() {
            p.0 = p.0.map(|v| (f32::from(v) * 1.1).round().min(255.0) as u8);
        }
        let l = find(&all).expect("two movements");
        let d = l.lights[2].whole - (l.lights[1].whole + l.lights[3].whole) / 2.0;
        assert!((d - 1.1f32.ln()).abs() < 0.03, "{d}");
    }
}
