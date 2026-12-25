//! Pictures of pictures (ADR-080): scans, and prints, frames and album
//! pages photographed with a camera; and when the original was taken.
//!
//! Likely ones are found from what the catalog holds: the camera (a
//! scanner says so), and the image embedding every analysed photo has,
//! scored against phrases such as "an old photo with white borders"
//! (`prints.tsv`). No picture is read. The user says which are, and may
//! give the date of the original: a year, a month or a day.
//!
//! The answers are in the library's `recipes/pictures-of-pictures.json`,
//! by photo id. The photo, its sidecar and its own date are never changed.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::labels::{probability, LabelSet};
use super::{AiError, Embedding, MODEL_ID};
use crate::catalog::{AssetId, Catalog};
use crate::library::Library;

const TSV: &str = include_str!("prints.tsv");
const VECTORS: &[u8] = include_bytes!("prints-siglip2-b16-224.bin");

/// A photo from a camera is offered when it is at least this likely to be
/// a picture of a picture, and more like one than like anything else in
/// the list. On the product owner's library (124,190 analysed photos) that
/// is 115 photos not from a scanner.
pub const MIN_PROB: f32 = 0.01;

static SAVING: Mutex<()> = Mutex::new(());

/// The first year an original can be from (the oldest photograph's).
const FIRST_YEAR: i32 = 1826;

/// What the user said about a photo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// It is a picture of a picture; or it is not.
    pub print: bool,
    /// When the original was taken: `1987`, `1987-06` or `1987-06-12`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taken: Option<String>,
}

/// The user's answers, by photo id.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answers {
    #[serde(default)]
    pub photos: BTreeMap<String, Answer>,
}

impl Answers {
    fn path(lib: &Library) -> PathBuf {
        lib.recipes_dir().join("pictures-of-pictures.json")
    }

    /// The saved answers, or none yet.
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

    pub fn of(&self, photo: AssetId) -> Option<&Answer> {
        self.photos.get(&photo.to_string())
    }

    /// The photos that are pictures of pictures.
    pub fn prints(&self) -> Vec<AssetId> {
        self.photos
            .iter()
            .filter(|(_, a)| a.print)
            .filter_map(|(id, _)| id.parse().ok())
            .collect()
    }
}

fn file_err(e: impl std::fmt::Display) -> AiError {
    AiError::Image(format!("pictures-of-pictures.json: {e}"))
}

/// The date of an original as typed (`1987`, `1987-6`, `1987-06-12`), in
/// full; `None` when it is not a date, or is after `today`.
pub fn parse_date(typed: &str, today: chrono::NaiveDate) -> Option<String> {
    let parts: Vec<&str> = typed.trim().split('-').collect();
    let number = |s: &str, most: usize| -> Option<u32> {
        (!s.is_empty() && s.len() <= most && s.bytes().all(|b| b.is_ascii_digit()))
            .then(|| s.parse().ok())
            .flatten()
    };
    if parts[0].len() != 4 || parts.len() > 3 {
        return None;
    }
    let year = i32::try_from(number(parts[0], 4)?).ok()?;
    let month = match parts.get(1) {
        Some(m) => Some(number(m, 2)?),
        None => None,
    };
    let day = match parts.get(2) {
        Some(d) => Some(number(d, 2)?),
        None => None,
    };
    let first = chrono::NaiveDate::from_ymd_opt(year, month.unwrap_or(1), day.unwrap_or(1))?;
    if year < FIRST_YEAR || first > today {
        return None;
    }
    Some(match (month, day) {
        (Some(m), Some(d)) => format!("{year:04}-{m:02}-{d:02}"),
        (Some(m), None) => format!("{year:04}-{m:02}"),
        _ => format!("{year:04}"),
    })
}

/// What to do with the originals' date in [`answer`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Taken {
    /// Leave it as it is.
    Keep,
    /// Not known.
    Clear,
    /// As typed (see [`parse_date`]).
    Set(String),
}

/// The date to save, in full; an error when it is not one.
fn dated(taken: &Taken, today: chrono::NaiveDate) -> Result<Option<String>, AiError> {
    match taken {
        Taken::Set(t) => parse_date(t, today).map(Some).ok_or_else(|| {
            AiError::Image(format!(
                "\"{}\" is not a date: type a year (1987), a month (1987-06) or a day (1987-06-12)",
                t.trim()
            ))
        }),
        _ => Ok(None),
    }
}

/// Save the user's answer for `photos`: they are pictures of pictures, they
/// are not, or (`None`) no answer, so they may be offered again.
pub fn answer(
    lib: &Library,
    photos: &[AssetId],
    print: Option<bool>,
    taken: &Taken,
    today: chrono::NaiveDate,
) -> Result<(), AiError> {
    let date = dated(taken, today)?;
    // One at a time: two quick answers must not lose one.
    let _one = SAVING.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = Answers::load(lib)?;
    for p in photos {
        let key = p.to_string();
        match print {
            None => {
                all.photos.remove(&key);
            }
            Some(false) => {
                all.photos.insert(key, Answer::default());
            }
            Some(true) => {
                let a = all.photos.entry(key).or_default();
                a.print = true;
                match taken {
                    Taken::Keep => {}
                    Taken::Clear | Taken::Set(_) => a.taken.clone_from(&date),
                }
            }
        }
    }
    all.save(lib)
}

/// Save when `photos` were really taken, whether or not they are pictures
/// of pictures; empty for not known. What was said of that before stays;
/// for one not answered yet, a scan is one and another photo is not.
pub fn set_taken(
    lib: &Library,
    cat: &Catalog,
    photos: &[AssetId],
    typed: &str,
    today: chrono::NaiveDate,
) -> Result<(), AiError> {
    let taken = if typed.trim().is_empty() {
        Taken::Clear
    } else {
        Taken::Set(typed.to_owned())
    };
    let date = dated(&taken, today)?;
    let mut scans = HashSet::new();
    for p in photos {
        let camera = cat
            .read(|tx| tx.assets().get(*p))?
            .and_then(|a| a.camera_model);
        if camera.is_some_and(|c| is_scanner(&c)) {
            scans.insert(*p);
        }
    }
    let _one = SAVING.lock().unwrap_or_else(|e| e.into_inner());
    let mut all = Answers::load(lib)?;
    for p in photos {
        let key = p.to_string();
        if date.is_none() && !all.photos.contains_key(&key) {
            continue;
        }
        all.photos
            .entry(key)
            .or_insert_with(|| Answer {
                print: scans.contains(p),
                taken: None,
            })
            .taken
            .clone_from(&date);
    }
    all.save(lib)
}

/// Is this "camera" a scanner? COACH is the name written by film and photo
/// scanners built on that chip.
pub fn is_scanner(camera: &str) -> bool {
    let c = camera.trim().to_lowercase();
    c == "coach" || c.contains("scan")
}

/// Scores a photo's embedding against the phrases.
pub struct Finder {
    set: LabelSet,
}

impl Finder {
    pub fn new() -> Result<Self, AiError> {
        Ok(Self {
            set: LabelSet::from_parts(TSV, VECTORS)?,
        })
    }

    /// The first vector of the `Print` or `Other` phrases (tests).
    pub fn example(&self, name: &str) -> Option<&Embedding> {
        self.set
            .labels()
            .iter()
            .find(|l| l.name == name)
            .map(|l| l.vector())
    }

    /// How likely the photo is a picture of a picture (0–1); `None` when
    /// it is more like something else.
    pub fn likely(&self, image: &Embedding) -> Option<f32> {
        let mut print = f32::NEG_INFINITY;
        let mut other = f32::NEG_INFINITY;
        for l in self.set.labels() {
            let c = l.cosine(image);
            if l.name == "Print" {
                print = print.max(c);
            } else {
                other = other.max(c);
            }
        }
        (print > other).then(|| probability(print))
    }
}

/// A photo that is likely a picture of a picture.
#[derive(Debug, Clone, PartialEq)]
pub struct Likely {
    pub photo: AssetId,
    /// The scanner it is from, if it is.
    pub scanner: Option<String>,
    /// How likely (0–1), when analysed.
    pub likely: f32,
}

/// The photos that are likely pictures of pictures and not answered yet:
/// photographed ones first, most likely first; then the scans, newest
/// first.
pub fn likely(cat: &Catalog, answers: &Answers) -> Result<Vec<Likely>, AiError> {
    let finder = Finder::new()?;
    let answered: HashSet<AssetId> = answers
        .photos
        .keys()
        .filter_map(|k| k.parse().ok())
        .collect();
    let mut shot: Vec<Likely> = Vec::new();
    let mut scans: Vec<Likely> = Vec::new();
    cat.read(|tx| {
        tx.ai().each_photo(MODEL_ID, |p| {
            if answered.contains(&p.id) {
                return;
            }
            let likely = p
                .embedding
                .and_then(|(q, s)| Embedding::from_quantized(&q, s).ok())
                .and_then(|e| finder.likely(&e))
                .unwrap_or(0.0);
            if let Some(c) = p.camera.filter(|c| is_scanner(c)) {
                scans.push(Likely {
                    photo: p.id,
                    scanner: Some(c),
                    likely,
                });
            } else if likely >= MIN_PROB {
                shot.push(Likely {
                    photo: p.id,
                    scanner: None,
                    likely,
                });
            }
        })
    })?;
    shot.sort_by(|a, b| b.likely.total_cmp(&a.likely));
    shot.append(&mut scans);
    Ok(shot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(2026, 12, 23).unwrap()
    }

    #[test]
    fn a_year_a_month_or_a_day_is_a_date() {
        let p = |s: &str| parse_date(s, today());
        assert_eq!(p(" 1987 ").as_deref(), Some("1987"));
        assert_eq!(p("1987-6").as_deref(), Some("1987-06"));
        assert_eq!(p("1987-06-02").as_deref(), Some("1987-06-02"));
        assert_eq!(p("2026-12-23").as_deref(), Some("2026-12-23"));
        for bad in [
            "",
            "87",
            "1987-13",
            "1987-02-30",
            "1987-06-02-01",
            "1987-",
            "1700",
            "2026-12-24",
            "2027",
            "June 1987",
            "+987",
        ] {
            assert_eq!(p(bad), None, "{bad}");
        }
    }

    #[test]
    fn scanners_are_known_by_name() {
        assert!(is_scanner("COACH"));
        assert!(is_scanner("HP Scanjet dj_d02a"));
        assert!(!is_scanner("ILCE-7M3"));
        assert!(!is_scanner("COACHELLA 5"));
    }

    #[test]
    fn the_phrases_match_their_vectors_and_tell_prints_from_others() {
        let f = Finder::new().unwrap();
        assert_eq!(f.set.labels().len(), 2);
        let print = &f.set.labels()[0];
        let other = &f.set.labels()[1];
        assert_eq!(
            (print.name.as_str(), other.name.as_str()),
            ("Print", "Other")
        );
        assert!(f.likely(print.vector()).is_some());
        assert!(f.likely(other.vector()).is_none());
    }
}
