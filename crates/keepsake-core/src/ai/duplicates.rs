//! Duplicates: photos taken at the same moment that show the same.
//!
//! Found on demand, one calendar day (capture local date) at a time, from
//! the stored analyses; nothing about the groups is stored.
//!
//! **RAW photos only** ([`Scope::Raw`], what the app and CLI use): a JPEG
//! that has the same name as a RAW file is an edited copy, not a duplicate,
//! so JPEG-only photos (and videos) are never put in a group. A RAW + JPEG
//! pair is one item and takes part as a RAW. Two items of the same kind
//! (photo with photo, video with video) are the same shot (ADR-083) when
//! - they were taken within [`WITHIN_MS`] of each other (or what the user set), and
//! - their embeddings' cosine is at least [`SAME_SHOT`], and
//! - they are not known to be of two aircraft (registration keywords).
//!
//! Every member of a group is the same shot as **every** other: a chain of
//! look-alikes (A like B, B like C) is not a group. So photos of an
//! afternoon's aircraft, much alike to the model, stay apart.
//! An item the user marked "not a duplicate" is in no group.
//!
//! These are suggestions: the user keeps one or more of a group. A photo
//! left "not kept" with no kept one like it, as after the rule changed, is
//! given in a [`DuplicateGroup::stale`] group, so that the mark can be
//! taken back.

use serde::Serialize;

use super::dhash;
use super::{AiError, MODEL_ID};
use crate::catalog::{AssetId, Catalog, DayItem, DuplicateChoice, MediaKind};

/// Which items are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    /// Items with a RAW file (product owner: edited JPEGs are not duplicates).
    Raw,
    /// Every analysed photo and video.
    All,
}

/// Cosine at or above which two photos of one moment are the same shot.
/// Photos of different aircraft reach 0.97 and more, minutes apart.
pub const SAME_SHOT: f32 = 0.98;
/// "The same moment", unless the user sets another (a slider). Many cameras
/// record whole seconds only.
pub const WITHIN_MS: i64 = 3_000;
/// The most the user can set.
pub const MAX_WITHIN_MS: i64 = 60_000;

/// One item of a group.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DuplicateMember {
    pub asset_id: AssetId,
    pub media_kind: MediaKind,
    pub capture_ms: Option<i64>,
    pub rating: i64,
    pub choice: Option<DuplicateChoice>,
    /// Cosine to the suggested keeper (1 for the keeper itself).
    pub similarity: f32,
    /// Same picture by difference hash as the suggested keeper.
    pub exact: bool,
}

/// A group of near-identical items, in capture order.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DuplicateGroup {
    /// `YYYY-MM-DD`.
    pub date: String,
    pub members: Vec<DuplicateMember>,
    /// The user's keeper if chosen (the first, of several), else the suggestion: best rated, then
    /// the earliest.
    pub keeper: AssetId,
    /// The user has picked what to keep.
    pub decided: bool,
    /// Not duplicates: photos still marked not kept though no photo like
    /// them is kept.
    pub stale: bool,
}

/// One day that has groups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DuplicateDay {
    pub date: String,
    pub groups: u64,
    /// Items in those groups.
    pub items: u64,
    /// Groups still waiting for a decision.
    pub undecided: u64,
    /// Photos with a mark left over ([`DuplicateGroup::stale`]).
    pub stale: u64,
}

/// Every day with groups, newest first.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize)]
pub struct DuplicateSummary {
    pub days: Vec<DuplicateDay>,
    pub groups: u64,
    pub items: u64,
    pub undecided: u64,
}

/// Cosine of two stored (int8) embeddings.
fn cosine(a: &DayItem, b: &DayItem) -> f32 {
    let (x, y) = (&a.analysis, &b.analysis);
    if x.embedding.len() != y.embedding.len() {
        return 0.0;
    }
    let dot: i32 = x
        .embedding
        .iter()
        .zip(&y.embedding)
        .map(|(&p, &q)| i32::from(p) * i32::from(q))
        .sum();
    dot as f32 * x.emb_scale * y.emb_scale
}

/// Are these two the same shot?
pub fn linked(a: &DayItem, b: &DayItem, within_ms: i64) -> bool {
    if a.media_kind != b.media_kind {
        return false;
    }
    if a.choice == Some(DuplicateChoice::NotDuplicate)
        || b.choice == Some(DuplicateChoice::NotDuplicate)
    {
        return false;
    }
    let (Some(x), Some(y)) = (a.capture_ms, b.capture_ms) else {
        return false;
    };
    if (x - y).abs() > within_ms {
        return false;
    }
    let two_aircraft = !a.registrations.is_empty()
        && !b.registrations.is_empty()
        && !a.registrations.iter().any(|r| b.registrations.contains(r));
    !two_aircraft && cosine(a, b) >= SAME_SHOT
}

/// Groups of two or more among one day's items (indexes into `items`, in
/// order), each member the same shot as every other. `items` must be in
/// capture order.
pub fn group_indexes(items: &[DayItem], within_ms: i64) -> Vec<Vec<usize>> {
    let mut groups: Vec<Vec<usize>> = Vec::new();
    // Groups before this one began too long ago for the item at hand.
    let mut from = 0;
    for (i, item) in items.iter().enumerate() {
        while groups
            .get(from)
            .is_some_and(|g| match (items[g[0]].capture_ms, item.capture_ms) {
                (Some(a), Some(b)) => b - a > within_ms,
                _ => false,
            })
        {
            from += 1;
        }
        let same = groups[from..]
            .iter_mut()
            .rev()
            .find(|g| g.iter().all(|&j| linked(&items[j], item, within_ms)));
        match same {
            Some(g) => g.push(i),
            None => groups.push(vec![i]),
        }
    }
    groups.retain(|g| g.len() >= 2);
    groups
}

/// The items marked "not kept" with no kept one of the same shot, however
/// far apart the user lets photos be ([`MAX_WITHIN_MS`]).
fn stale_indexes(items: &[DayItem]) -> Vec<usize> {
    let marked = |c| (0..items.len()).filter(move |&i| items[i].choice == Some(c));
    marked(DuplicateChoice::NotKept)
        .filter(|&i| {
            !marked(DuplicateChoice::Keeper).any(|k| linked(&items[k], &items[i], MAX_WITHIN_MS))
        })
        .collect()
}

fn make_group(date: &str, items: &[DayItem], idx: &[usize]) -> Option<DuplicateGroup> {
    let chosen = idx
        .iter()
        .copied()
        .find(|&i| items[i].choice == Some(DuplicateChoice::Keeper));
    let best = chosen.or_else(|| {
        idx.iter().copied().max_by(|&a, &b| {
            items[a]
                .rating
                .cmp(&items[b].rating)
                // Earlier wins a tie: reverse the index order.
                .then_with(|| b.cmp(&a))
        })
    })?;
    let k = &items[best];
    let members = idx
        .iter()
        .map(|&i| {
            let it = &items[i];
            DuplicateMember {
                asset_id: it.analysis.asset_id,
                media_kind: it.media_kind,
                capture_ms: it.capture_ms,
                rating: it.rating,
                choice: it.choice,
                similarity: if i == best { 1.0 } else { cosine(k, it) },
                exact: dhash::distance(k.analysis.dhash, it.analysis.dhash) <= dhash::NEAR,
            }
        })
        .collect();
    Some(DuplicateGroup {
        date: date.to_owned(),
        members,
        keeper: k.analysis.asset_id,
        decided: chosen.is_some(),
        stale: false,
    })
}

/// The groups of one day, and last the marks left over, if any.
pub fn day_groups(cat: &Catalog, date: &str) -> Result<Vec<DuplicateGroup>, AiError> {
    day_groups_of(cat, date, Scope::Raw, WITHIN_MS)
}

/// The groups of one day among the items of `scope`.
pub fn day_groups_of(
    cat: &Catalog,
    date: &str,
    scope: Scope,
    within_ms: i64,
) -> Result<Vec<DuplicateGroup>, AiError> {
    let raw = scope == Scope::Raw;
    let items = cat.read(|tx| tx.ai().day_items(date, MODEL_ID, raw))?;
    let groups = group_indexes(&items, within_ms);
    let stale = stale_indexes(&items);
    let mut out: Vec<DuplicateGroup> = groups
        .iter()
        .filter_map(|g| make_group(date, &items, g))
        .collect();
    out.extend(make_group(date, &items, &stale).map(|g| DuplicateGroup { stale: true, ..g }));
    Ok(out)
}

/// Every day with groups, newest first.
pub fn summary(cat: &Catalog) -> Result<DuplicateSummary, AiError> {
    summary_in(cat, None, None)
}

/// The days from `from` to `to` (`YYYY-MM-DD`, inclusive; `None`: no
/// bound) that have groups, newest first.
pub fn summary_in(
    cat: &Catalog,
    from: Option<&str>,
    to: Option<&str>,
) -> Result<DuplicateSummary, AiError> {
    summary_of(cat, from, to, Scope::Raw, WITHIN_MS)
}

/// As [`summary_in`], among the items of `scope`.
pub fn summary_of(
    cat: &Catalog,
    from: Option<&str>,
    to: Option<&str>,
    scope: Scope,
    within_ms: i64,
) -> Result<DuplicateSummary, AiError> {
    let raw = scope == Scope::Raw;
    let dates = cat.read(|tx| tx.ai().days_with_pairs(MODEL_ID, from, to, raw))?;
    let mut out = DuplicateSummary::default();
    for date in dates {
        let (stale, groups): (Vec<_>, Vec<_>) = day_groups_of(cat, &date, scope, within_ms)?
            .into_iter()
            .partition(|g| g.stale);
        if groups.is_empty() && stale.is_empty() {
            continue;
        }
        let day = DuplicateDay {
            groups: groups.len() as u64,
            items: groups.iter().map(|g| g.members.len() as u64).sum(),
            undecided: groups.iter().filter(|g| !g.decided).count() as u64,
            stale: stale.iter().map(|g| g.members.len() as u64).sum(),
            date,
        };
        out.groups += day.groups;
        out.items += day.items;
        out.undecided += day.undecided;
        out.days.push(day);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::Embedding;
    use crate::catalog::AiAnalysis;

    /// A vector at cosine `cos` from basis direction `dir` (towards `dir + 1`).
    fn emb(dir: u32, cos: f32) -> (Vec<i8>, f32) {
        let mut v = vec![0.0f32; 64];
        v[dir as usize] = cos;
        v[dir as usize + 1] = (1.0 - cos * cos).max(0.0).sqrt();
        Embedding::new(v).unwrap().quantize()
    }

    fn item(n: u8, dir: u32, cos: f32, dhash: u64, at_s: i64) -> DayItem {
        let (embedding, emb_scale) = emb(dir, cos);
        DayItem {
            analysis: AiAnalysis {
                asset_id: AssetId(uuid::Uuid::from_bytes([n; 16])),
                model: MODEL_ID.into(),
                embedding,
                emb_scale,
                dhash,
                made_ms: 0,
                tag_list: 0,
            },
            media_kind: MediaKind::Photo,
            capture_ms: Some(at_s * 1000),
            rating: 0,
            registrations: Vec::new(),
            choice: None,
        }
    }

    #[test]
    fn the_same_shot_groups_and_look_alikes_later_do_not() {
        let items = vec![
            item(1, 0, 1.0, 7, 0),
            item(2, 0, 0.99, 7, 1), // the same moment, alike
            item(3, 20, 1.0, 7, 2), // the same moment and hash, not alike
            item(4, 0, 0.95, 7, 3), // the same moment, not alike enough
            item(5, 0, 1.0, 7, 60), // the same vector, a minute later
        ];
        assert_eq!(group_indexes(&items, WITHIN_MS), vec![vec![0, 1]]);
    }

    #[test]
    fn the_user_sets_how_far_apart_photos_may_be() {
        let items = vec![item(1, 0, 1.0, 7, 0), item(2, 0, 1.0, 7, 9)];
        assert!(group_indexes(&items, WITHIN_MS).is_empty());
        assert_eq!(group_indexes(&items, 10_000), vec![vec![0, 1]]);
    }

    /// The owner's 21 December: aircraft after aircraft for half an hour,
    /// each much like the one before.
    #[test]
    fn a_chain_of_look_alikes_is_not_one_group() {
        // Each photo a second and 8° after the last: neighbours are the
        // same shot (0.990), those two apart are not (0.961).
        let turned = |i: u8| {
            let mut it = item(i, 0, 1.0, 7, i64::from(i));
            let a = f32::from(i) * 8.0_f32.to_radians();
            let mut v = vec![0.0f32; 64];
            (v[0], v[1]) = (a.cos(), a.sin());
            (it.analysis.embedding, it.analysis.emb_scale) = Embedding::new(v).unwrap().quantize();
            it
        };
        let items: Vec<DayItem> = (0..9).map(turned).collect();
        assert!(
            linked(&items[0], &items[1], WITHIN_MS) && !linked(&items[0], &items[2], WITHIN_MS)
        );
        let groups = group_indexes(&items, WITHIN_MS);
        assert!(groups.iter().all(|g| g.len() == 2), "{groups:?}");
    }

    #[test]
    fn two_aircraft_are_never_the_same_shot() {
        let mut a = item(1, 0, 1.0, 7, 0);
        let mut b = item(2, 0, 1.0, 7, 0);
        a.registrations = vec!["C-FJZS".into()];
        assert!(linked(&a, &b, WITHIN_MS), "one not read");
        b.registrations = vec!["C-GITS".into()];
        assert!(!linked(&a, &b, WITHIN_MS));
        b.registrations.push("C-FJZS".into());
        assert!(linked(&a, &b, WITHIN_MS), "both in it");
    }

    #[test]
    fn marks_with_nothing_kept_beside_them_are_left_over() {
        let mark = |n: u8, at: i64, c: Option<DuplicateChoice>| {
            let mut i = item(n, 0, 1.0, 7, at);
            i.choice = c;
            i
        };
        let (keep, not) = (
            Some(DuplicateChoice::Keeper),
            Some(DuplicateChoice::NotKept),
        );
        let items = vec![
            mark(1, 0, keep), // a group with its kept one
            mark(2, 1, not),
            mark(3, 100, not), // alone
            mark(4, 200, not), // a group with none kept
            mark(5, 201, not),
            mark(6, 300, keep), // kept of a group found with 30 s
            mark(7, 330, not),
        ];
        let groups = group_indexes(&items, WITHIN_MS);
        assert_eq!(groups, vec![vec![0, 1], vec![3, 4]]);
        assert_eq!(stale_indexes(&items), [2, 3, 4]);
        let g = make_group("2026-12-21", &items, &groups[1]).unwrap();
        assert!(!g.decided, "none is kept");
    }

    #[test]
    fn photos_and_videos_never_mix() {
        let a = item(1, 0, 1.0, 7, 0);
        let mut b = item(2, 0, 1.0, 7, 1);
        b.media_kind = MediaKind::Video;
        assert!(!linked(&a, &b, WITHIN_MS));
    }

    #[test]
    fn not_a_duplicate_links_to_nothing() {
        let a = item(1, 0, 1.0, 7, 0);
        let mut b = item(2, 0, 1.0, 7, 1);
        assert!(linked(&a, &b, WITHIN_MS));
        b.choice = Some(DuplicateChoice::NotDuplicate);
        assert!(!linked(&a, &b, WITHIN_MS));
    }

    #[test]
    fn keeper_is_the_users_pick_else_best_rated_then_earliest() {
        let mut items = vec![
            item(1, 0, 1.0, 7, 0),
            item(2, 0, 1.0, 7, 1),
            item(3, 0, 1.0, 7, 2),
        ];
        let g = make_group("2026-11-07", &items, &[0, 1, 2]).unwrap();
        assert_eq!(g.keeper, items[0].analysis.asset_id);
        assert!(!g.decided);
        items[2].rating = 4;
        let g = make_group("2026-11-07", &items, &[0, 1, 2]).unwrap();
        assert_eq!(g.keeper, items[2].analysis.asset_id);
        items[1].choice = Some(DuplicateChoice::Keeper);
        let g = make_group("2026-11-07", &items, &[0, 1, 2]).unwrap();
        assert_eq!(g.keeper, items[1].analysis.asset_id);
        assert!(g.decided);
        assert_eq!(g.members[1].similarity, 1.0);
    }
}
