//! Split a name into people (ADR-100): the faces confirmed under one name
//! that are really several people ("the kids"), sorted so that each can be
//! given the right name.
//!
//! [`split`] looks, and stores nothing: the faces that look like someone
//! else already named are offered as them (by Match faces' rules, so
//! naming a few of one child finds more of that child), and the rest are
//! put in look-alike groups. Naming them is `people::name_faces`, which
//! moves only those faces: other people in the photos keep their names.

use super::known::{known_match, match_to_people, KnownPerson};
use super::report::{group_alike, FaceGroups};
use crate::ai::AiError;
use crate::catalog::{Catalog, CatalogError, FaceState, Person};

/// How alike a group's faces are at least, unless the user moves it.
/// Stricter than for the faces with no name: people filed under one name
/// are often brothers and sisters, who look alike. Of 1,415 faces of 12
/// people pooled together, 99% were grouped with their own person's.
pub const DEFAULT_ALIKE: f32 = 0.65;

/// What it can be set to.
pub const ALIKE_RANGE: (f32, f32) = (0.55, 0.90);

/// One name's faces, sorted.
#[derive(Debug, Clone)]
pub struct Split {
    pub person: Person,
    /// Their confirmed faces, in all.
    pub faces: u64,
    /// The photos with their keyword: with no face left, the ones named by
    /// the keyword only.
    pub photos: u64,
    /// Those that look like someone else already named.
    pub like: Vec<KnownPerson>,
    /// The others in look-alike groups.
    pub rest: FaceGroups,
    /// How alike a group's faces are at least.
    pub alike: f32,
}

/// `alike` within [`ALIKE_RANGE`].
pub fn clamp_alike(alike: f32) -> f32 {
    if alike.is_finite() {
        alike.clamp(ALIKE_RANGE.0, ALIKE_RANGE.1)
    } else {
        DEFAULT_ALIKE
    }
}

/// The faces confirmed as the person called `name`, sorted: `cut` is Name
/// and find's cut-off, `alike` how alike a group is. `None` when no one is
/// called that. Read-only.
pub fn split(cat: &Catalog, name: &str, cut: f32, alike: f32) -> Result<Option<Split>, AiError> {
    let alike = clamp_alike(alike);
    let key = crate::catalog::name_key(name);
    let found = cat.read(|tx| {
        let faces = tx.faces();
        let Some(p) = faces
            .people()?
            .into_iter()
            .find(|p| crate::catalog::name_key(&p.name) == key)
        else {
            return Ok::<_, CatalogError>(None);
        };
        let theirs = faces.of_person(p.id, FaceState::Confirmed)?;
        let photos = faces
            .tree()?
            .iter()
            .find(|n| {
                n.name
                    .as_deref()
                    .is_some_and(|x| crate::catalog::name_key(x) == key)
            })
            .map_or(0, |n| n.photos);
        Ok(Some((p, theirs, photos)))
    })?;
    let Some((person, theirs, photos)) = found else {
        return Ok(None);
    };
    let faces = theirs.len() as u64;
    let like = match_to_people(cat, theirs.clone(), Some(person.id), known_match(cut))?;
    let offered: std::collections::HashSet<i64> = like
        .iter()
        .flat_map(|p| p.faces.iter().map(|f| f.id))
        .collect();
    let rest = theirs
        .into_iter()
        .filter(|f| !offered.contains(&f.id))
        .collect();
    Ok(Some(Split {
        person,
        faces,
        photos,
        like,
        rest: group_alike(rest, alike),
        alike,
    }))
}
