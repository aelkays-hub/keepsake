//! Match faces (ADR-096): every face with no name, compared with everyone
//! already named, so that new photos of known people need no Name and find
//! one person (or one photo) at a time.
//!
//! - [`matches`] looks, and stores nothing: each face goes to the person it
//!   is most like (their average face from around the same years, as Name
//!   and find does), if it is at least the cut-off alike and [`LEAD`] more
//!   like them than like anyone else. A person is in a photo once.
//! - [`answer`] stores what the user said: these are them, these are not.
//!   Nothing is named without that.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::people::{big_enough, clamp_match, sync, Matcher, DEFAULT_MATCH};
use super::MODEL_ID;
use crate::ai::AiError;
use crate::catalog::{AssetId, Catalog, CatalogError, FaceRow, FaceState, Person};
use crate::library::Library;

/// How much more like the person than like the next one a face must be.
/// On the product owner's library this took the share of right matches
/// among older photos from 96% to 98%.
pub const LEAD: f32 = 0.05;

/// The faces that look like one person.
#[derive(Debug, Clone)]
pub struct KnownPerson {
    pub person: Person,
    /// Their confirmed faces so far.
    pub confirmed: u64,
    /// Most alike first, each with its likeness.
    pub faces: Vec<FaceRow>,
}

#[derive(Debug, Clone, Default)]
pub struct KnownFaces {
    /// The most faces first.
    pub people: Vec<KnownPerson>,
    /// Faces with no name, in all.
    pub unnamed: u64,
    /// Of those, the ones too small to compare.
    pub small: u64,
}

/// The cut-off used: Name and find's, but never looser than its default,
/// as here a face is compared with everyone.
pub fn known_match(cut: f32) -> f32 {
    clamp_match(cut).max(DEFAULT_MATCH)
}

/// The faces with no name that look like someone named. Read-only.
pub fn matches(cat: &Catalog, cut: f32) -> Result<KnownFaces, AiError> {
    let cut = known_match(cut);
    let unnamed = cat.read(|tx| tx.faces().unnamed())?;
    Ok(KnownFaces {
        unnamed: unnamed.len() as u64,
        small: unnamed.iter().filter(|f| !big_enough(f)).count() as u64,
        people: match_to_people(cat, unnamed, None, cut)?,
    })
}

/// Each of `faces` with the person named it is most like, by the rules of
/// [`matches`]; `except` is not compared with. The most faces first.
pub(super) fn match_to_people(
    cat: &Catalog,
    faces: Vec<FaceRow>,
    except: Option<i64>,
    cut: f32,
) -> Result<Vec<KnownPerson>, AiError> {
    let mut out: Vec<KnownPerson> = Vec::new();
    let faces: Vec<FaceRow> = faces
        .into_iter()
        .filter(|f| f.model == MODEL_ID && big_enough(f))
        .collect();
    if faces.is_empty() {
        return Ok(out);
    }
    let photos: HashSet<AssetId> = faces.iter().map(|f| f.asset_id).collect();
    // Each face's best person and how alike, and the next best's likeness.
    let mut best: Vec<Option<(usize, f32)>> = vec![None; faces.len()];
    let mut next: Vec<f32> = vec![f32::MIN; faces.len()];
    let mut people = cat.read(|tx| tx.faces().people())?;
    people.retain(|p| Some(p.id) != except);
    let mut confirmed_n = vec![0u64; people.len()];
    let mut named_in: HashSet<(usize, AssetId)> = HashSet::new();
    for (i, p) in people.iter().enumerate() {
        let (confirmed, rejected) = cat.read(|tx| {
            Ok::<_, CatalogError>((
                tx.faces().of_person(p.id, FaceState::Confirmed)?,
                tx.faces().rejected_faces(p.id)?,
            ))
        })?;
        confirmed_n[i] = confirmed.len() as u64;
        for f in &confirmed {
            if photos.contains(&f.asset_id) {
                named_in.insert((i, f.asset_id));
            }
        }
        let Some(m) = Matcher::new(&confirmed, &rejected) else {
            continue;
        };
        let not_them: HashSet<i64> = rejected.iter().map(|f| f.id).collect();
        for (k, f) in faces.iter().enumerate() {
            if not_them.contains(&f.id) {
                continue;
            }
            let Some(like) = m.score(f, cut) else {
                continue;
            };
            match best[k] {
                Some((_, b)) if like <= b => next[k] = next[k].max(like),
                was => {
                    if let Some((_, b)) = was {
                        next[k] = b;
                    }
                    best[k] = Some((i, like));
                }
            }
        }
    }
    // A person is in a photo once: their best face there, and none where
    // they are named already.
    let mut once: HashMap<(usize, AssetId), (usize, f32)> = HashMap::new();
    for (k, f) in faces.iter().enumerate() {
        let Some((i, like)) = best[k] else { continue };
        if like < cut || like - next[k] < LEAD || named_in.contains(&(i, f.asset_id)) {
            continue;
        }
        let slot = once.entry((i, f.asset_id)).or_insert((k, like));
        if like > slot.1 {
            *slot = (k, like);
        }
    }
    let mut by_person: BTreeMap<usize, Vec<FaceRow>> = BTreeMap::new();
    for ((i, _), (k, like)) in once {
        let mut f = faces[k].clone();
        f.likeness = Some(like);
        by_person.entry(i).or_default().push(f);
    }
    for (i, mut faces) in by_person {
        faces.sort_by(|a, b| {
            b.likeness
                .unwrap_or(0.0)
                .total_cmp(&a.likeness.unwrap_or(0.0))
                .then(a.id.cmp(&b.id))
        });
        out.push(KnownPerson {
            person: people[i].clone(),
            confirmed: confirmed_n[i],
            faces,
        });
    }
    out.sort_by(|a, b| {
        b.faces
            .len()
            .cmp(&a.faces.len())
            .then_with(|| a.person.name.cmp(&b.person.name))
    });
    Ok(out)
}

/// The user's answers for `person`: `confirm` are their faces, `reject` are
/// not (and are not offered as theirs again). A face named or hidden since
/// it was offered is left alone, and so is one in a photo they are named in
/// already. The photos' sidecars and keywords follow. Returns how many
/// faces were named.
pub fn answer(
    lib: &Library,
    cat: &mut Catalog,
    person: i64,
    confirm: &[i64],
    reject: &[i64],
) -> Result<u64, AiError> {
    let (named, mut photos) = cat.write(|tx| {
        let faces = tx.faces();
        let open = |id: i64| -> Result<Option<FaceRow>, CatalogError> {
            Ok(faces
                .get(id)?
                .filter(|f| matches!(f.state, FaceState::Unknown | FaceState::Suggested)))
        };
        let mut named = 0u64;
        let mut photos: Vec<AssetId> = Vec::new();
        for id in confirm {
            let Some(f) = open(*id)? else { continue };
            let there = faces
                .for_asset(f.asset_id)?
                .iter()
                .any(|o| o.person == Some(person) && o.state == FaceState::Confirmed);
            if there {
                continue;
            }
            faces.unreject(f.id, person)?;
            faces.set_person(f.id, Some((person, FaceState::Confirmed)))?;
            named += 1;
            photos.push(f.asset_id);
        }
        for id in reject {
            let Some(f) = open(*id)? else { continue };
            faces.reject(f.id, person)?;
            photos.push(f.asset_id);
        }
        Ok::<_, CatalogError>((named, photos))
    })?;
    photos.sort();
    photos.dedup();
    sync(lib, cat, &photos)?;
    Ok(named)
}
