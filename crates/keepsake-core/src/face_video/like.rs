//! Like poses next to each other (ADR-093). The best photo of each day on
//! its own makes the head jump from side to side in the video. Of each
//! day's photos that are nearly as good as its best, this takes the ones
//! that make the least change from picture to picture, over the whole
//! video at once. What the user chose is never changed.

use super::{landmarks_px, Day, Scored};

/// How the head is held and what the face does, from its landmarks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    /// Turned to a side: 0 is straight on, the sign is the side.
    pub turn: f32,
    /// Up or down: how far the nose is from the eyes to the mouth.
    pub nod: f32,
    /// How wide the mouth is, in eye distances: a smile is wider.
    pub smile: f32,
}

/// The change that counts as one step, for each part.
const TURN: f32 = 0.25;
const NOD: f32 = 0.25;
const SMILE: f32 = 0.35;
/// No change counts as more than this many steps.
const MOST: f32 = 1.5;
/// A step between two pictures costs this much of a score (of 8).
const WEIGHT: f32 = 1.5;
/// Only photos scored this close to the day's best are taken for it: so
/// never one with others in place of one alone (that is 3).
const NEARLY: f32 = 1.0;
/// Of a day's photos, the best few are tried.
const TRIED: usize = 8;

pub fn pose(lm: &[[f32; 2]; 5]) -> Option<Pose> {
    let [r, l, n, mr, ml] = *lm;
    let (dx, dy) = (l[0] - r[0], l[1] - r[1]);
    let d2 = dx * dx + dy * dy;
    if d2 <= f32::EPSILON {
        return None;
    }
    let along = |p: [f32; 2]| ((p[0] - r[0]) * dx + (p[1] - r[1]) * dy) / d2;
    let down = |p: [f32; 2]| ((p[1] - r[1]) * dx - (p[0] - r[0]) * dy) / d2;
    let mouth = (down(mr) + down(ml)) / 2.0;
    Some(Pose {
        turn: along(n) - 0.5,
        nod: if mouth > 0.05 { down(n) / mouth } else { 0.5 },
        smile: along(ml) - along(mr),
    })
}

/// How big the change from one pose to another is, 0 to [`MOST`].
pub fn change(a: Pose, b: Pose) -> f32 {
    let d = [
        (a.turn - b.turn) / TURN,
        (a.nod - b.nod) / NOD,
        (a.smile - b.smile) / SMILE,
    ];
    d.iter().map(|v| v * v).sum::<f32>().sqrt().min(MOST)
}

fn of(s: &Scored) -> Option<Pose> {
    pose(&landmarks_px(&s.photo)?)
}

/// The change between two photos; none known counts as none.
fn between(a: Option<Pose>, b: Option<Pose>) -> f32 {
    match (a, b) {
        (Some(a), Some(b)) => change(a, b),
        _ => 0.0,
    }
}

/// The photos of `d` that may be used, by index: only the one in use when
/// the user chose it or placed it.
fn may_use(d: &Day) -> Vec<usize> {
    if d.chosen_by_user || d.undated {
        return vec![d.chosen];
    }
    let Some(best) = d.photos.first() else {
        return Vec::new();
    };
    (0..d.photos.len().min(d.eligible).clamp(1, TRIED))
        .filter(|&i| i == 0 || d.photos[i].score >= best.score - NEARLY)
        .collect()
}

/// Choose each included day's photo so that the pose changes little from
/// one to the next, `days` being in the video's order.
pub fn match_poses(days: &mut [Day]) {
    let shown: Vec<usize> = (0..days.len())
        .filter(|&i| days[i].included && !days[i].photos.is_empty())
        .collect();
    if shown.len() < 2 {
        return;
    }
    let tried: Vec<Vec<(usize, f32, Option<Pose>)>> = shown
        .iter()
        .map(|&d| {
            may_use(&days[d])
                .into_iter()
                .map(|i| (i, days[d].photos[i].score, of(&days[d].photos[i])))
                .collect()
        })
        .collect();
    // The best total up to each photo of a day, and which photo of the day
    // before it came from. Of two as good, the better photo of its day.
    let mut total: Vec<f32> = tried[0].iter().map(|t| t.1).collect();
    let mut from: Vec<Vec<usize>> = Vec::new();
    for w in tried.windows(2) {
        let mut next = Vec::with_capacity(w[1].len());
        let mut back = Vec::with_capacity(w[1].len());
        for &(_, score, pose) in &w[1] {
            let mut best = (0, f32::MIN);
            for (k, (t, before)) in total.iter().zip(&w[0]).enumerate() {
                let v = t - WEIGHT * between(before.2, pose);
                if v > best.1 {
                    best = (k, v);
                }
            }
            next.push(best.1 + score);
            back.push(best.0);
        }
        total = next;
        from.push(back);
    }
    let mut k = 0;
    for (i, t) in total.iter().enumerate() {
        if *t > total[k] {
            k = i;
        }
    }
    for i in (0..shown.len()).rev() {
        days[shown[i]].chosen = tried[i][k].0;
        if i > 0 {
            k = from[i - 1][k];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::faces::align::TEMPLATE;

    fn turned(by: f32) -> [[f32; 2]; 5] {
        let mut lm = TEMPLATE;
        lm[2][0] += by * 35.0;
        lm
    }

    #[test]
    fn a_pose_does_not_depend_on_size_place_or_tilt() {
        let a = pose(&turned(0.1)).unwrap();
        // Three times as big, elsewhere, a quarter turned over.
        let b = pose(&turned(0.1).map(|[x, y]| [900.0 - 3.0 * y, 50.0 + 3.0 * x])).unwrap();
        assert!(change(a, b) < 0.01, "{a:?} {b:?}");
        assert!(pose(&[[1.0, 1.0]; 5]).is_none());
    }

    #[test]
    fn turning_to_the_other_side_is_a_bigger_change() {
        let at = |v| pose(&turned(v)).unwrap();
        assert!(change(at(0.2), at(-0.2)) > change(at(0.2), at(0.1)) * 2.0);
        assert!(change(at(5.0), at(-5.0)) <= MOST);
        let mut wide = TEMPLATE;
        wide[3][0] -= 8.0;
        wide[4][0] += 8.0;
        assert!(change(pose(&wide).unwrap(), at(0.0)) > 0.3);
    }
}
