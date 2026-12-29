//! The other videos of a person (ADR-082): one photo a year, or the days of
//! one year. A photo's date is the one the user typed for it (Report → No
//! date, Pictures of pictures), else its capture day.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use super::{copies, like, undated_key, Day, Picks, Scored};
use crate::ai::prints::Answers;

/// Which video.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    /// The best photo of every day ([`super::days`]).
    #[default]
    Days,
    /// The best photo of every year, from the same time of year when there
    /// is one.
    Years,
    /// The best photo of every day of one year.
    Year,
}

/// The key of a year in [`Mode::Years`]: `year-2014`.
pub const YEAR_PREFIX: &str = "year-";

/// The same time of year: this many months to either side.
const NEAR_MONTHS: u32 = 1;
/// Of a year's photos, this many are offered.
const OFFERED: usize = 30;

/// The photos of the video in this mode.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Plan {
    pub days: Vec<Day>,
    /// The years there are photos of, oldest first.
    pub years: Vec<i32>,
    /// The year shown ([`Mode::Year`]).
    pub year: Option<i32>,
    /// The time of year looked in first ([`Mode::Years`]).
    pub month: Option<u32>,
    /// Pictures with no date, not even a typed one: they cannot be used.
    pub no_date: usize,
}

/// A photo with its date: `2014`, `2014-06` or `2014-06-12`.
struct Dated {
    date: String,
    photo: Scored,
}

impl Dated {
    fn year(&self) -> Option<i32> {
        self.date.get(..4)?.parse().ok()
    }

    fn month(&self) -> Option<u32> {
        self.date.get(5..7)?.parse().ok()
    }
}

/// The date of `s`: the one typed by the user, else its capture day.
pub fn date_of(s: &Scored, typed: &Answers) -> Option<String> {
    typed
        .of(s.asset())
        .and_then(|a| a.taken.clone())
        .or_else(|| s.photo.local_date.clone())
}

/// The days of [`Mode::Days`] with the date typed for each photo with no
/// date as its label (that of the photo used, else of a copy of it). Those
/// not in the video go by that date, oldest first, then the ones with none;
/// the film strip and the dated days keep the user's order.
fn with_typed(mut days: Vec<Day>, typed: &Answers) -> Vec<Day> {
    let of = |s: &Scored| typed.of(s.asset()).and_then(|a| a.taken.clone());
    for d in days.iter_mut().filter(|d| d.undated) {
        d.label = of(d.photo()).or_else(|| d.photos.iter().find_map(of));
    }
    let waiting = |d: &Day| d.undated && !d.placed && !d.between;
    if let Some(start) = days.iter().position(waiting) {
        let n = days[start..].iter().take_while(|d| waiting(d)).count();
        // Stable: the same date stays in file-name order.
        days[start..start + n]
            .sort_by(|a, b| (a.label.is_none(), &a.label).cmp(&(b.label.is_none(), &b.label)));
    }
    days
}

/// The plan for `picks.mode` ([`Mode::Days`] is [`super::days`]).
pub fn plan(scored: Vec<Scored>, picks: &Picks, typed: &Answers) -> Plan {
    let mut out = best(scored, picks, typed);
    like::match_poses(&mut out.days);
    out
}

/// The plan with the best photo of each.
fn best(scored: Vec<Scored>, picks: &Picks, typed: &Answers) -> Plan {
    if picks.mode == Mode::Days {
        return Plan {
            days: with_typed(super::days(scored, picks), typed),
            ..Plan::default()
        };
    }
    let mut dated = Vec::new();
    let mut undated = Vec::new();
    for photo in scored {
        match date_of(&photo, typed) {
            Some(date) => dated.push(Dated { date, photo }),
            None => undated.push(photo),
        }
    }
    let years: BTreeSet<i32> = dated.iter().filter_map(Dated::year).collect();
    let no_date = copies(&undated).len();
    let mut out = Plan {
        years: years.iter().copied().collect(),
        no_date,
        ..Plan::default()
    };
    if picks.mode == Mode::Years {
        out.month = picks
            .month
            .filter(|m| (1..=12).contains(m))
            .or_else(|| best_month(&dated));
        out.days = one_a_year(dated, out.month, picks);
    } else {
        out.year = picks
            .year
            .filter(|y| years.contains(y))
            .or_else(|| years.last().copied());
        dated.retain(|d| d.year() == out.year);
        out.days = one_year(dated, picks);
    }
    out
}

fn near(month: Option<u32>, to: Option<u32>) -> bool {
    matches!((month, to), (Some(a), Some(b)) if a.abs_diff(b) <= NEAR_MONTHS)
}

/// The month around which the most years have a photo; of two, the one with
/// the better photos.
fn best_month(photos: &[Dated]) -> Option<u32> {
    let around = |m: u32| -> (usize, f32) {
        let mut best: BTreeMap<i32, f32> = BTreeMap::new();
        for d in photos.iter().filter(|d| near(d.month(), Some(m))) {
            if let Some(y) = d.year() {
                let b = best.entry(y).or_insert(f32::MIN);
                *b = b.max(d.photo.score);
            }
        }
        (best.len(), best.values().sum())
    };
    (1..=12)
        .map(|m| (m, around(m)))
        .filter(|(_, (years, _))| *years > 0)
        .max_by(|a, b| a.1 .0.cmp(&b.1 .0).then(a.1 .1.total_cmp(&b.1 .1)))
        .map(|(m, _)| m)
}

/// A "day" of the video from its photos, best first.
/// Only the first `eligible` may be used without the user.
fn entry(
    key: String,
    label: Option<String>,
    mut photos: Vec<Scored>,
    eligible: usize,
    picks: &Picks,
) -> Day {
    let user = picks
        .chosen
        .get(&key)
        .and_then(|a| photos.iter().position(|p| p.asset() == *a));
    let mut chosen = user.unwrap_or(0);
    if photos.len() > OFFERED {
        // The user's own choice stays among those offered.
        if chosen >= OFFERED {
            photos.swap(chosen, OFFERED - 1);
            chosen = OFFERED - 1;
        }
        photos.truncate(OFFERED);
    }
    let removed = picks.removed.contains(&key);
    Day {
        date: key,
        undated: false,
        placed: false,
        between: false,
        label,
        photos,
        eligible,
        chosen,
        chosen_by_user: user.is_some(),
        included: !removed,
        removed,
    }
}

fn best_first(a: &Scored, b: &Scored) -> std::cmp::Ordering {
    b.score
        .total_cmp(&a.score)
        .then(a.photo.face.capture_ms.cmp(&b.photo.face.capture_ms))
        .then(a.photo.face.id.cmp(&b.photo.face.id))
}

/// Where a photo goes among its year's, before how good it is: of the time
/// of year, then of another when the face is known to be big enough, and
/// only then those that will look soft.
fn rank(d: &Dated, month: Option<u32>) -> u8 {
    let parts = &d.photo.parts;
    match (near(d.month(), month), parts.soft()) {
        (true, false) => 0,
        (false, false) if parts.enlarge.is_some() => 1,
        (true, true) => 2,
        _ => 3,
    }
}

/// Every year's photos: those of the time of year first, then the others,
/// each best first; the soft ones after them ([`rank`]).
fn one_a_year(dated: Vec<Dated>, month: Option<u32>, picks: &Picks) -> Vec<Day> {
    let mut by_year: BTreeMap<i32, Vec<Dated>> = BTreeMap::new();
    for d in dated {
        if let Some(y) = d.year() {
            by_year.entry(y).or_default().push(d);
        }
    }
    by_year
        .into_iter()
        .map(|(y, mut v)| {
            v.sort_by(|a, b| {
                rank(a, month)
                    .cmp(&rank(b, month))
                    .then_with(|| best_first(&a.photo, &b.photo))
            });
            let first = v.first().map(|d| rank(d, month));
            let eligible = v.iter().filter(|d| Some(rank(d, month)) == first).count();
            let photos: Vec<Scored> = v.into_iter().map(|d| d.photo).collect();
            entry(
                format!("{YEAR_PREFIX}{y:04}"),
                Some(format!("{y:04}")),
                photos,
                eligible,
                picks,
            )
        })
        .collect()
}

/// The days of one year. A photo with only a year or a month typed is
/// before the days of that year or month, on its own (its copies with it).
fn one_year(dated: Vec<Dated>, picks: &Picks) -> Vec<Day> {
    let mut by_date: BTreeMap<String, Vec<Scored>> = BTreeMap::new();
    for d in dated {
        by_date.entry(d.date).or_default().push(d.photo);
    }
    let mut out = Vec::new();
    for (date, mut photos) in by_date {
        photos.sort_by(best_first);
        if date.len() == 10 {
            let n = photos.len();
            out.push(entry(date, None, photos, n, picks));
            continue;
        }
        photos.sort_by(|a, b| a.photo.name.cmp(&b.photo.name));
        let mut slots: Vec<Option<Scored>> = Vec::new();
        let groups = copies(&photos);
        slots.extend(photos.into_iter().map(Some));
        for g in groups {
            let mut same: Vec<Scored> = g.into_iter().filter_map(|i| slots[i].take()).collect();
            let Some(first) = same.first() else {
                continue;
            };
            let key = undated_key(first.asset());
            same.sort_by(best_first);
            let n = same.len();
            out.push(entry(key, Some(date.clone()), same, n, picks));
        }
    }
    out
}
