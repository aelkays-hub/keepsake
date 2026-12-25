//! The primary face of a photo (ADR-078): the one person it is mostly of.
//! Every other face in it is secondary.
//!
//! Worked out from what is stored for each face (its size, where it is and
//! whether it looks at the camera), never stored: a photo whose two most
//! prominent faces are too close to call has no primary face, as a posed
//! group has none. The user's own choices win; they are in the library's
//! `recipes/primary-faces.json`, by photo and the face's box (a face's id
//! changes when its photo is searched again), so the catalog's format does
//! not change and a rebuild keeps them.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::strangers::Strangers;
use crate::ai::AiError;
use crate::catalog::{box_iou, name_key, AssetId, Catalog, FaceRow, FaceState, NewFace};
use crate::library::Library;

/// The most prominent face must be this many times as prominent as the
/// next to be the primary one.
pub const LEAD: f32 = 1.2;
/// A face at the edge of the picture counts for this much less than one in
/// the middle.
const EDGE_LOSS: f32 = 0.35;
/// The share of a face's prominence it keeps in full profile.
const PROFILE_SHARE: f32 = 0.8;
/// A saved choice is of the face overlapping its box by at least this.
pub(super) const SAME_BOX: f32 = 0.5;

/// How prominent a face is: its height in the picture, less towards the
/// edges and when turned away.
pub fn prominence(f: &NewFace) -> f32 {
    let (cx, cy) = (f.x + f.w / 2.0, f.y + f.h / 2.0);
    // Heads are above the middle, and up or down matters less than a side.
    let (dx, dy) = (cx - 0.5, (cy - 0.45) * 0.6);
    let off = (dx.hypot(dy) / 0.5).min(1.0);
    let (facing, _) = crate::face_video::pose(&f.landmarks);
    f.h * (1.0 - EDGE_LOSS * off) * (PROFILE_SHARE + (1.0 - PROFILE_SHARE) * facing)
}

/// A face's box, in 0–1 units of the picture.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct FaceBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl FaceBox {
    pub(crate) fn of(f: &NewFace) -> Self {
        Self {
            x: f.x,
            y: f.y,
            w: f.w,
            h: f.h,
        }
    }

    pub(super) fn overlap(&self, f: &NewFace) -> f32 {
        let me = NewFace {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
            ..f.clone()
        };
        box_iou(&me, f)
    }
}

/// What the user chose for a photo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Choice {
    /// This face is the primary one.
    Face(FaceBox),
    /// No face is.
    Nobody,
}

/// The user's choices, by photo id.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Choices {
    #[serde(default)]
    pub photos: BTreeMap<String, Choice>,
}

impl Choices {
    fn path(lib: &Library) -> PathBuf {
        lib.recipes_dir().join("primary-faces.json")
    }

    /// The saved choices, or none yet.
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

    pub fn of(&self, photo: AssetId) -> Option<Choice> {
        self.photos.get(&photo.to_string()).copied()
    }
}

fn file_err(e: impl std::fmt::Display) -> AiError {
    AiError::Image(format!("primary-faces.json: {e}"))
}

/// The primary face among a photo's `faces` ("not a face" left out), if it
/// has one. A chosen face that is no longer there is worked out again.
pub fn primary(faces: &[FaceRow], choice: Option<Choice>) -> Option<i64> {
    let mut shown: Vec<&FaceRow> = faces
        .iter()
        .filter(|f| f.state != FaceState::Hidden)
        .collect();
    match choice {
        Some(Choice::Nobody) => return None,
        Some(Choice::Face(b)) => {
            let best = shown
                .iter()
                .map(|f| (b.overlap(&f.face), f.id))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((o, id)) = best {
                if o >= SAME_BOX {
                    return Some(id);
                }
            }
        }
        None => {}
    }
    shown.sort_by(|a, b| prominence(&b.face).total_cmp(&prominence(&a.face)));
    match shown.as_slice() {
        [] => None,
        [one] => Some(one.id),
        [first, second, ..] => {
            (prominence(&first.face) >= LEAD * prominence(&second.face)).then_some(first.id)
        }
    }
}

/// The photos in which a confirmed face of the person `name` is the
/// primary one.
pub fn photos_of(lib: &Library, cat: &Catalog, name: &str) -> Result<Vec<AssetId>, AiError> {
    let choices = Choices::load(lib)?;
    let strangers = Strangers::load(lib)?;
    let key = name_key(name);
    let people = cat.read(|tx| tx.faces().people())?;
    let Some(person) = people.iter().find(|p| name_key(&p.name) == key) else {
        return Ok(Vec::new());
    };
    let person = person.id;
    let rows = strangers.reveal(cat.read(|tx| tx.faces().in_photos_of(person))?);
    Ok(rows
        .chunk_by(|a, b| a.asset_id == b.asset_id)
        .filter(|faces| {
            primary(faces, choices.of(faces[0].asset_id)).is_some_and(|id| {
                faces.iter().any(|f| {
                    f.id == id && f.person == Some(person) && f.state == FaceState::Confirmed
                })
            })
        })
        .map(|faces| faces[0].asset_id)
        .collect())
}

/// Keep the user's choice for a photo: `Some(face)` is the primary one,
/// `None` nobody is.
pub fn choose(
    lib: &Library,
    cat: &Catalog,
    photo: AssetId,
    face: Option<i64>,
) -> Result<(), AiError> {
    let choice = match face {
        None => Choice::Nobody,
        Some(id) => {
            let f = cat
                .read(|tx| tx.faces().get(id))?
                .filter(|f| f.asset_id == photo)
                .ok_or_else(|| AiError::Image("that face is not in this photo any more".into()))?;
            Choice::Face(FaceBox::of(&f.face))
        }
    };
    let mut all = Choices::load(lib)?;
    all.photos.insert(photo.to_string(), choice);
    all.save(lib)
}

/// Forget the user's choice for a photo: worked out again.
pub fn automatic(lib: &Library, photo: AssetId) -> Result<(), AiError> {
    let mut all = Choices::load(lib)?;
    if all.photos.remove(&photo.to_string()).is_some() {
        all.save(lib)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face(id: i64, x: f32, y: f32, h: f32) -> FaceRow {
        let w = h * 0.7;
        let at = |fx: f32, fy: f32| [x + w * fx, y + h * fy];
        FaceRow {
            id,
            asset_id: AssetId::new_random(),
            face: NewFace {
                x,
                y,
                w,
                h,
                landmarks: [
                    at(0.3, 0.4),
                    at(0.7, 0.4),
                    at(0.5, 0.6),
                    at(0.35, 0.8),
                    at(0.65, 0.8),
                ],
                score: 0.95,
                embedding: vec![1],
                emb_scale: 1.0,
            },
            model: "m".into(),
            person: None,
            state: FaceState::Unknown,
            likeness: None,
            capture_ms: None,
            picture_width: None,
        }
    }

    #[test]
    fn a_face_alone_is_primary_and_no_face_is_nobody() {
        assert_eq!(primary(&[], None), None);
        assert_eq!(primary(&[face(1, 0.8, 0.1, 0.05)], None), Some(1));
    }

    #[test]
    fn the_clearly_bigger_face_is_primary() {
        let f = [face(1, 0.1, 0.3, 0.1), face(2, 0.4, 0.3, 0.3)];
        assert_eq!(primary(&f, None), Some(2));
    }

    #[test]
    fn two_faces_alike_in_size_leave_nobody_primary() {
        let f = [face(1, 0.25, 0.3, 0.3), face(2, 0.55, 0.3, 0.29)];
        assert_eq!(primary(&f, None), None);
    }

    #[test]
    fn of_two_faces_the_middle_one_leads_the_one_at_the_edge() {
        let f = [face(1, 0.0, 0.3, 0.2), face(2, 0.43, 0.35, 0.2)];
        assert_eq!(primary(&f, None), Some(2));
    }

    #[test]
    fn a_face_turned_away_counts_for_less() {
        let mut away = face(1, 0.4, 0.3, 0.2);
        away.face.landmarks[2][0] = away.face.landmarks[1][0];
        assert!(prominence(&away.face) < prominence(&face(2, 0.4, 0.3, 0.2).face));
    }

    #[test]
    fn not_a_face_is_left_out() {
        let mut poster = face(1, 0.3, 0.2, 0.5);
        poster.state = FaceState::Hidden;
        assert_eq!(primary(&[poster, face(2, 0.1, 0.3, 0.1)], None), Some(2));
    }

    #[test]
    fn the_users_choice_wins_until_that_face_is_gone() {
        let f = [face(1, 0.1, 0.3, 0.1), face(2, 0.4, 0.3, 0.3)];
        let one = Some(Choice::Face(FaceBox::of(&f[0].face)));
        assert_eq!(primary(&f, one), Some(1));
        assert_eq!(primary(&f, Some(Choice::Nobody)), None);
        assert_eq!(primary(&f[1..], one), Some(2), "worked out again");
    }
}
