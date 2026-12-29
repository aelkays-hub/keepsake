//! Names (ADR-097): correct a person's name everywhere at once.
//!
//! A name is kept in three places: the person their faces belong to, the
//! `People|<name>` keyword of each photo, and each photo's sidecar (the
//! keyword, and the names of the face boxes). [`rename`] changes all three.
//! Given a name someone else has, the two become one person ([`rename`] with
//! `join`): two spellings of the same person.
//!
//! The person changes first, then the photos, a few at a time. What is being
//! changed is kept in the library's `recipes/name-changes.json` until every
//! photo is done, so a change cut short (Keepsake closed, a drive gone) is
//! finished by [`finish`]: doing it again changes nothing twice.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::ai::AiError;
use crate::catalog::{name_key, AssetId, Catalog, CatalogError, TagPath};
use crate::library::Library;
use crate::metadata::{Change, MetadataService, PEOPLE_TAG};

/// Photos changed between two reports of progress.
const STEP: usize = 64;

/// Someone named.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub name: String,
    /// Photos with their keyword (as the sidebar's face tree counts them).
    pub photos: u64,
    /// Their confirmed faces.
    pub faces: u64,
}

/// Everyone named, A to Z: in a photo's keywords, or a person whose photos
/// are all gone but whose name is still offered while naming.
pub fn names(cat: &Catalog) -> Result<Vec<Name>, AiError> {
    let mut all: BTreeMap<String, Name> = super::report::report(cat)?
        .people
        .into_iter()
        .map(|p| {
            (
                name_key(&p.name),
                Name {
                    name: p.name,
                    photos: p.photos,
                    faces: p.faces,
                },
            )
        })
        .collect();
    for p in cat.read(|tx| tx.faces().people())? {
        all.entry(name_key(&p.name)).or_insert(Name {
            name: p.name,
            photos: 0,
            faces: 0,
        });
    }
    Ok(all.into_values().collect())
}

/// A change of name, and the photos it is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NameChange {
    pub from: String,
    pub to: String,
    pub photos: Vec<AssetId>,
}

/// What [`rename`] did.
#[derive(Debug, Clone, Default)]
pub struct RenameOutcome {
    pub photos: u64,
    /// Photos not changed, with why. [`finish`] tries them again.
    pub failed: Vec<(AssetId, String)>,
}

fn path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("name-changes.json")
}

fn file_err(e: impl std::fmt::Display) -> AiError {
    AiError::Image(format!("name-changes.json: {e}"))
}

/// The changes of name not finished yet.
pub fn unfinished(lib: &Library) -> Result<Vec<NameChange>, AiError> {
    match std::fs::read(path(lib)) {
        Ok(b) => serde_json::from_slice(&b).map_err(file_err),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(file_err(e)),
    }
}

/// Keep the unfinished changes (a temporary file, then renamed over); the
/// file goes when there are none.
fn save_unfinished(lib: &Library, all: &[NameChange]) -> Result<(), AiError> {
    let path = path(lib);
    if all.is_empty() {
        return match std::fs::remove_file(&path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(file_err(e)),
            _ => Ok(()),
        };
    }
    std::fs::create_dir_all(lib.recipes_dir()).map_err(file_err)?;
    let tmp = path.with_extension("json.tmp");
    let json = serde_json::to_vec(all).map_err(file_err)?;
    std::fs::write(&tmp, json).map_err(file_err)?;
    std::fs::rename(&tmp, &path).map_err(file_err)
}

fn is_named(p: &TagPath, key: &str) -> bool {
    let s = p.segments();
    s.len() >= 2 && name_key(&s[0]) == name_key(PEOPLE_TAG) && name_key(&s[1]) == key
}

/// The photos with a `People|<name>` keyword (or one below it).
fn tagged(cat: &Catalog, name: &str) -> Result<BTreeSet<AssetId>, AiError> {
    let key = name_key(name);
    Ok(cat.read(|tx| {
        let mut out = BTreeSet::new();
        for p in tx.tags().all_paths()? {
            if is_named(&p, &key) {
                out.extend(tx.tags().assets_with(&p)?);
            }
        }
        Ok::<_, CatalogError>(out)
    })?)
}

/// `to` as it will be kept; an error when it cannot be a name.
fn checked(to: &str) -> Result<String, AiError> {
    let p = TagPath::new([PEOPLE_TAG, to])
        .map_err(|_| AiError::Inference("a name cannot be empty or contain | or /".into()))?;
    Ok(p.leaf().to_owned())
}

/// The name someone else has already that `to` is (any case), as they spell
/// it.
fn taken(cat: &Catalog, from: &str, to: &str) -> Result<Option<String>, AiError> {
    let key = name_key(to);
    if key == name_key(from) {
        return Ok(None);
    }
    Ok(names(cat)?
        .into_iter()
        .find(|n| name_key(&n.name) == key)
        .map(|n| n.name))
}

/// How many photos both are in: two names on one photo are most likely two
/// people.
pub fn together(cat: &Catalog, a: &str, b: &str) -> Result<u64, AiError> {
    let b = tagged(cat, b)?;
    Ok(tagged(cat, a)?.iter().filter(|p| b.contains(p)).count() as u64)
}

/// `from` is called `to` from now on, in every photo. When someone else is
/// called that already, nothing is changed unless `join`: then both are one
/// person, under the name as the other one is spelled. `progress` gets the
/// photos done and how many there are.
pub fn rename(
    lib: &Library,
    cat: &mut Catalog,
    from: &str,
    to: &str,
    join: bool,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<RenameOutcome, AiError> {
    let mut to = checked(to)?;
    if to == from.trim() {
        return Ok(RenameOutcome::default());
    }
    if let Some(theirs) = taken(cat, from, &to)? {
        if !join {
            return Err(AiError::Inference(format!(
                "someone else is called {theirs} already"
            )));
        }
        to = theirs;
    }
    let mut photos = tagged(cat, from)?;
    photos.extend(cat.read(|tx| tx.faces().photos_naming(from))?);
    let change = NameChange {
        from: from.trim().to_owned(),
        to,
        photos: photos.into_iter().collect(),
    };
    let mut all = unfinished(lib)?;
    all.push(change.clone());
    save_unfinished(lib, &all)?;
    apply(lib, cat, &change, progress)
}

/// Finish the changes that were cut short.
pub fn finish(
    lib: &Library,
    cat: &mut Catalog,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<RenameOutcome, AiError> {
    let all = unfinished(lib)?;
    let total: u64 = all.iter().map(|c| c.photos.len() as u64).sum();
    let mut out = RenameOutcome::default();
    let mut before = 0;
    for c in &all {
        let one = apply(lib, cat, c, &mut |done, _| progress(before + done, total))?;
        before += c.photos.len() as u64;
        out.photos += one.photos;
        out.failed.extend(one.failed);
    }
    Ok(out)
}

fn apply(
    lib: &Library,
    cat: &mut Catalog,
    c: &NameChange,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<RenameOutcome, AiError> {
    cat.write(|tx| {
        tx.faces().rename_person(&c.from, &c.to)?;
        // The same name in another case: one keyword, spelled anew.
        if name_key(&c.from) == name_key(&c.to) {
            tx.tags()
                .respell(&TagPath::new([PEOPLE_TAG, c.to.as_str()])?)?;
        }
        Ok::<_, CatalogError>(())
    })?;
    let change = Change::RenamePerson {
        from: c.from.clone(),
        to: c.to.clone(),
    };
    // Photos taken out of the library since are done with.
    let photos: Vec<AssetId> = cat.read(|tx| {
        let mut v = Vec::new();
        for id in &c.photos {
            if tx.assets().get(*id)?.is_some() {
                v.push(*id);
            }
        }
        Ok::<_, CatalogError>(v)
    })?;
    let total = photos.len() as u64;
    let mut out = RenameOutcome::default();
    progress(0, total);
    for part in photos.chunks(STEP) {
        let failed = MetadataService::new(lib, cat).edit_many(part, &change);
        out.photos += (part.len() - failed.len()) as u64;
        out.failed
            .extend(failed.into_iter().map(|(id, e)| (id, e.to_string())));
        progress(out.photos + out.failed.len() as u64, total);
    }
    // Their face video as they left it goes with them.
    if name_key(&c.from) != name_key(&c.to) {
        if let Err(e) = crate::face_video::move_picks(lib, &c.from, &c.to) {
            tracing::warn!("the face video's choices were not moved: {e}");
        }
    }
    let mut all = unfinished(lib)?;
    all.retain(|x| x != c);
    if !out.failed.is_empty() {
        all.push(NameChange {
            photos: out.failed.iter().map(|(id, _)| *id).collect(),
            ..c.clone()
        });
    }
    save_unfinished(lib, &all)?;
    Ok(out)
}
