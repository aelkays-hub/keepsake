//! "Don't know them" (ADR-079): real faces of people the user does not
//! know, taken off the faces with no name.
//!
//! In the catalog such a face is hidden, as "not a face" is: it is not
//! listed, grouped, suggested or found again, in older versions too. Which
//! hidden faces are people is in the library's `recipes/strangers.json`, by
//! photo and the face's box, so the catalog's format does not change. They
//! still count as faces of their photo: the viewer shows them (and can put
//! them back), and the primary face and the face video take them into
//! account.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::people;
use super::primary::{FaceBox, SAME_BOX};
use crate::ai::AiError;
use crate::catalog::{AssetId, Catalog, FaceRow, FaceState, NewFace};
use crate::library::Library;

/// The faces the user does not know, by photo id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Strangers {
    #[serde(default)]
    pub photos: BTreeMap<String, Vec<FaceBox>>,
}

impl Strangers {
    fn path(lib: &Library) -> PathBuf {
        lib.recipes_dir().join("strangers.json")
    }

    /// The saved ones, or none yet.
    pub fn load(lib: &Library) -> Result<Self, AiError> {
        match std::fs::read(Self::path(lib)) {
            Ok(b) => serde_json::from_slice(&b).map_err(file_err),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(file_err(e)),
        }
    }

    /// Save them (a temporary file, then renamed over).
    pub fn save(&self, lib: &Library) -> Result<(), AiError> {
        let path = Self::path(lib);
        std::fs::create_dir_all(lib.recipes_dir()).map_err(file_err)?;
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_vec_pretty(self).map_err(file_err)?;
        std::fs::write(&tmp, json).map_err(file_err)?;
        std::fs::rename(&tmp, &path).map_err(file_err)
    }

    /// Forget them all (Delete all face data).
    pub fn delete(lib: &Library) -> Result<(), AiError> {
        match std::fs::remove_file(Self::path(lib)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(file_err(e)),
            _ => Ok(()),
        }
    }

    fn holds(&self, photo: AssetId, f: &NewFace) -> bool {
        self.photos
            .get(&photo.to_string())
            .is_some_and(|v| v.iter().any(|b| b.overlap(f) >= SAME_BOX))
    }

    /// Is this face someone the user does not know?
    pub fn is(&self, f: &FaceRow) -> bool {
        f.state == FaceState::Hidden && self.holds(f.asset_id, &f.face)
    }

    /// `faces` without those that are "not a face"; the people the user
    /// does not know are faces with no name again.
    pub fn reveal(&self, mut faces: Vec<FaceRow>) -> Vec<FaceRow> {
        faces.retain_mut(|f| {
            if self.is(f) {
                f.state = FaceState::Unknown;
            }
            f.state != FaceState::Hidden
        });
        faces
    }

    fn add(&mut self, f: &FaceRow) {
        if !self.holds(f.asset_id, &f.face) {
            self.photos
                .entry(f.asset_id.to_string())
                .or_default()
                .push(FaceBox::of(&f.face));
        }
    }

    /// Returns whether it was there.
    fn remove(&mut self, f: &FaceRow) -> bool {
        let key = f.asset_id.to_string();
        let Some(v) = self.photos.get_mut(&key) else {
            return false;
        };
        let before = v.len();
        v.retain(|b| b.overlap(&f.face) < SAME_BOX);
        let found = v.len() < before;
        if v.is_empty() {
            self.photos.remove(&key);
        }
        found
    }
}

fn file_err(e: impl std::fmt::Display) -> AiError {
    AiError::Image(format!("strangers.json: {e}"))
}

fn rows(cat: &Catalog, faces: &[i64]) -> Result<Vec<FaceRow>, AiError> {
    let mut out = Vec::with_capacity(faces.len());
    for id in faces {
        out.extend(cat.read(|tx| tx.faces().get(*id))?);
    }
    Ok(out)
}

/// "Don't know them" on these faces: off the faces with no name, and any
/// name they had with it. Returns how many. Faces already hidden are left
/// alone.
pub fn dont_know(lib: &Library, cat: &mut Catalog, faces: &[i64]) -> Result<u64, AiError> {
    let mut all = Strangers::load(lib)?;
    let mut any = false;
    for f in rows(cat, faces)? {
        if f.state != FaceState::Hidden {
            all.add(&f);
            any = true;
        }
    }
    if !any {
        return Ok(0);
    }
    // The file first: if hiding fails, a face in it that is not hidden is
    // still a face with no name, not one lost as "not a face".
    all.save(lib)?;
    people::hide_faces(lib, cat, faces)
}

/// Put a face marked "Don't know them" back with the faces with no name.
/// Returns false when it was not one.
pub fn put_back(lib: &Library, cat: &mut Catalog, face: i64) -> Result<bool, AiError> {
    let mut all = Strangers::load(lib)?;
    let Some(f) = cat.read(|tx| tx.faces().get(face))? else {
        return Ok(false);
    };
    if !all.is(&f) {
        return Ok(false);
    }
    cat.write(|tx| tx.faces().set_person(face, None))?;
    all.remove(&f);
    all.save(lib)?;
    Ok(true)
}

/// These faces are not people the user does not know after all ("Not a
/// face" on them).
pub(super) fn forget(lib: &Library, cat: &Catalog, faces: &[i64]) -> Result<(), AiError> {
    let mut all = Strangers::load(lib)?;
    if all.photos.is_empty() {
        return Ok(());
    }
    let mut any = false;
    for f in rows(cat, faces)? {
        any |= all.remove(&f);
    }
    if any {
        all.save(lib)?;
    }
    Ok(())
}
