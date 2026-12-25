//! The photos with no date, sorted by who and what is in them (ADR-081).
//!
//! - A photo whose primary face (ADR-078) has a name is with that person,
//!   younger to older by how old they look ([`super::faces::age`]); those
//!   the user dated (ADR-080) come first, by that date.
//! - Photos of named people with no such face are together, by who is in
//!   them.
//! - The rest are in groups that look alike, by the image embedding each
//!   analysed photo has, named after the tag that suits the group best.
//!
//! Sorting reads the catalog only. [`look`] reads thumbnails, never an
//! original.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};

use image::DynamicImage;

use super::faces::age::{self, AgeScale, Ages, Band, Looks};
use super::faces::primary::{self, Choices, FaceBox};
use super::faces::strangers::Strangers;
use super::labels::LabelSet;
use super::prints::Answers;
use super::{AiError, Embedding, MODEL_ID};
use crate::catalog::{AssetId, Catalog, FaceRow, FaceState};
use crate::library::Library;
use crate::render::Cache;

/// A photo with no date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Photo {
    pub id: AssetId,
    pub name: Option<String>,
    pub camera: Option<String>,
    /// Its primary face, when that has a name.
    pub face: Option<i64>,
    /// When it was really taken, as the user typed it.
    pub taken: Option<String>,
}

/// Why photos are in one section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// The user said when they were taken.
    Dated,
    Looks(Band),
    /// Not looked at yet, or it could not be.
    AgeUnknown,
    /// These people, A to Z.
    People(Vec<String>),
    /// They look alike; the tag that suits them best.
    Alike(String),
    /// Not analysed, so not compared.
    NotAnalysed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    pub kind: Kind,
    pub photos: Vec<Photo>,
}

/// The photos with no date, sorted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sorted {
    /// By primary face: who is in the most photos first.
    pub people: Vec<(String, Vec<Section>)>,
    /// Named people, none of them primary: the most photos first.
    pub together: Vec<Section>,
    /// Nobody named: the biggest group first.
    pub others: Vec<Section>,
    /// Primary faces whose age has not been looked at.
    pub to_look: u64,
}

/// The primary face of each photo with no date, when it has a name.
struct Faces {
    primary: HashMap<AssetId, (FaceRow, String)>,
    named: HashMap<AssetId, Vec<String>>,
}

fn faces(lib: &Library, cat: &Catalog) -> Result<Faces, AiError> {
    let choices = Choices::load(lib)?;
    let strangers = Strangers::load(lib)?;
    let (rows, people) = cat.read(|tx| {
        let f = tx.faces();
        Ok::<_, crate::catalog::CatalogError>((f.in_undated_photos()?, f.people()?))
    })?;
    let people: HashMap<i64, String> = people.into_iter().map(|p| (p.id, p.name)).collect();
    let name = |f: &FaceRow| {
        (f.state == FaceState::Confirmed)
            .then(|| f.person.and_then(|p| people.get(&p)).cloned())
            .flatten()
    };
    let mut out = Faces {
        primary: HashMap::new(),
        named: HashMap::new(),
    };
    for in_photo in strangers
        .reveal(rows)
        .chunk_by(|a, b| a.asset_id == b.asset_id)
    {
        let id = in_photo[0].asset_id;
        let first = primary::primary(in_photo, choices.of(id))
            .and_then(|p| in_photo.iter().find(|f| f.id == p));
        if let Some((f, n)) = first.and_then(|f| name(f).map(|n| (f, n))) {
            out.primary.insert(id, (f.clone(), n));
        }
        let mut names: Vec<String> = in_photo.iter().filter_map(name).collect();
        names.sort();
        names.dedup();
        if !names.is_empty() {
            out.named.insert(id, names);
        }
    }
    Ok(out)
}

/// Sort the photos with no date.
pub fn sort(lib: &Library, cat: &Catalog) -> Result<Sorted, AiError> {
    let faces = faces(lib, cat)?;
    let ages = Ages::load(lib)?;
    let answers = Answers::load(lib)?;
    let mut people: BTreeMap<&str, Vec<(Kind, f32, Photo)>> = BTreeMap::new();
    let mut together: BTreeMap<&[String], Vec<Photo>> = BTreeMap::new();
    let mut rest: Vec<(Photo, Embedding)> = Vec::new();
    let mut unread: Vec<Photo> = Vec::new();
    let mut to_look = 0;
    for (p, name) in cat.read(|tx| tx.ai().undated_photos(MODEL_ID))? {
        let photo = Photo {
            id: p.id,
            name,
            camera: p.camera,
            face: faces.primary.get(&p.id).map(|(f, _)| f.id),
            taken: answers.of(p.id).and_then(|a| a.taken.clone()),
        };
        if let Some((face, who)) = faces.primary.get(&p.id) {
            let looks = ages.of(p.id, &face.face);
            let years = looks.and_then(|l| l.years);
            to_look += u64::from(looks.is_none());
            let kind = match looks.and_then(|l| l.moved).or(years.map(Band::of)) {
                _ if photo.taken.is_some() => Kind::Dated,
                Some(b) => Kind::Looks(b),
                None => Kind::AgeUnknown,
            };
            let row = (kind, years.unwrap_or(f32::MAX), photo);
            people.entry(who).or_default().push(row);
        } else if let Some(names) = faces.named.get(&p.id) {
            together.entry(names).or_default().push(photo);
        } else {
            match p
                .embedding
                .and_then(|(q, s)| Embedding::from_quantized(&q, s).ok())
            {
                Some(e) => rest.push((photo, e)),
                None => unread.push(photo),
            }
        }
    }
    let mut out = Sorted {
        to_look,
        ..Sorted::default()
    };
    for (who, photos) in people {
        out.people.push((who.to_owned(), by_age(photos)));
    }
    let size = |s: &[Section]| s.iter().map(|s| s.photos.len()).sum::<usize>();
    out.people.sort_by_key(|(_, s)| std::cmp::Reverse(size(s)));
    out.together = together
        .into_iter()
        .map(|(names, photos)| Section {
            kind: Kind::People(names.to_vec()),
            photos,
        })
        .collect();
    out.together
        .sort_by_key(|s| std::cmp::Reverse(s.photos.len()));
    out.others = alike(rest)?;
    if !unread.is_empty() {
        out.others.push(Section {
            kind: Kind::NotAnalysed,
            photos: unread,
        });
    }
    Ok(out)
}

/// One person's photos in their sections: dated, younger to older, unknown.
fn by_age(mut photos: Vec<(Kind, f32, Photo)>) -> Vec<Section> {
    let place = |k: &Kind| match k {
        Kind::Dated => 0,
        Kind::Looks(b) => 1 + *b as usize,
        _ => 1 + Band::ALL.len(),
    };
    photos.sort_by(|a, b| {
        (place(&a.0), &a.2.taken)
            .cmp(&(place(&b.0), &b.2.taken))
            .then(a.1.total_cmp(&b.1))
    });
    let mut out: Vec<Section> = Vec::new();
    for (kind, _, photo) in photos {
        match out.last_mut() {
            Some(s) if s.kind == kind => s.photos.push(photo),
            _ => out.push(Section {
                kind,
                photos: vec![photo],
            }),
        }
    }
    out
}

/// About this many photos to a group of look-alikes, before groups with
/// the same name are put together.
const GROUP_SIZE: usize = 25;
const ROUNDS: usize = 20;

/// Groups of photos that look alike, the biggest first.
fn alike(photos: Vec<(Photo, Embedding)>) -> Result<Vec<Section>, AiError> {
    if photos.is_empty() {
        return Ok(Vec::new());
    }
    let labels = LabelSet::builtin()?;
    let vectors: Vec<&[f32]> = photos.iter().map(|(_, e)| e.values()).collect();
    let group = groups(&vectors, photos.len().div_ceil(GROUP_SIZE));
    let mut found: BTreeMap<usize, (Vec<f32>, Vec<Photo>)> = BTreeMap::new();
    for ((photo, e), g) in photos.into_iter().zip(group) {
        let (sum, list) = found
            .entry(g)
            .or_insert_with(|| (vec![0.0; e.len()], Vec::new()));
        for (s, x) in sum.iter_mut().zip(e.values()) {
            *s += x;
        }
        list.push(photo);
    }
    let mut named: BTreeMap<String, Vec<Photo>> = BTreeMap::new();
    for (sum, mut list) in found.into_values() {
        let centre = Embedding::new(sum)?;
        let name = labels
            .probabilities(&centre)
            .first()
            .map_or_else(|| "Other".to_owned(), |(n, _)| (*n).to_owned());
        named.entry(name).or_default().append(&mut list);
    }
    let mut out: Vec<Section> = named
        .into_iter()
        .map(|(name, photos)| Section {
            kind: Kind::Alike(name),
            photos,
        })
        .collect();
    out.sort_by_key(|s| std::cmp::Reverse(s.photos.len()));
    Ok(out)
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn unit(v: &mut [f32]) {
    let n = dot(v, v).sqrt();
    if n > 0.0 {
        v.iter_mut().for_each(|x| *x /= n);
    }
}

/// Put `vectors` into at most `k` groups (k-means on what sets each apart
/// from the average). The same photos always give the same groups: the
/// first centres are spread out with a fixed sequence, not chance.
fn groups(vectors: &[&[f32]], k: usize) -> Vec<usize> {
    let n = vectors.len();
    let k = k.clamp(1, n.max(1));
    let Some(dim) = vectors.first().map(|v| v.len()) else {
        return Vec::new();
    };
    let mut mean = vec![0f32; dim];
    for v in vectors {
        for (m, x) in mean.iter_mut().zip(*v) {
            *m += x / n as f32;
        }
    }
    let points: Vec<Vec<f32>> = vectors
        .iter()
        .map(|v| {
            let mut p: Vec<f32> = v.iter().zip(&mean).map(|(x, m)| x - m).collect();
            unit(&mut p);
            p
        })
        .collect();
    // k-means++: each next centre is a photo unlike the centres so far.
    let mut centres = vec![points[0].clone()];
    let mut far: Vec<f32> = vec![f32::MAX; n];
    let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
    while centres.len() < k {
        let last = &centres[centres.len() - 1];
        for (f, p) in far.iter_mut().zip(&points) {
            *f = f.min((1.0 - dot(p, last)).max(0.0));
        }
        let total: f32 = far.iter().sum();
        if total <= f32::EPSILON {
            break;
        }
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let mut at = (seed >> 40) as f32 / (1u64 << 24) as f32 * total;
        let next = far
            .iter()
            .position(|f| {
                at -= f;
                at < 0.0
            })
            .unwrap_or(n - 1);
        centres.push(points[next].clone());
    }
    let mut group = vec![0; n];
    for round in 0..ROUNDS {
        let mut moved = round == 0;
        for (g, p) in group.iter_mut().zip(&points) {
            let best = centres
                .iter()
                .enumerate()
                .map(|(i, c)| (i, dot(p, c)))
                .fold((0, f32::NEG_INFINITY), |a, b| if b.1 > a.1 { b } else { a })
                .0;
            moved |= *g != best;
            *g = best;
        }
        if !moved {
            break;
        }
        for (i, c) in centres.iter_mut().enumerate() {
            let mut sum = vec![0f32; dim];
            let mut any = false;
            for (_, p) in group.iter().zip(&points).filter(|(g, _)| **g == i) {
                any = true;
                for (s, x) in sum.iter_mut().zip(p) {
                    *s += x;
                }
            }
            if any {
                unit(&mut sum);
                *c = sum;
            }
        }
    }
    group
}

/// Ages saved at a time.
const SAVE_EVERY: usize = 50;

/// Look at the primary faces whose age is not known, with `embed` (the
/// image model). A photo with no thumbnail is left for the next time.
/// Returns how many were looked at.
pub fn look(
    lib: &Library,
    cat: &mut Catalog,
    cache: &Cache,
    embed: &mut dyn FnMut(&DynamicImage) -> Result<Embedding, AiError>,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<u64, AiError> {
    let scale = AgeScale::new()?;
    let ages = Ages::load(lib)?;
    let mut todo: Vec<(AssetId, FaceRow)> = faces(lib, cat)?
        .primary
        .into_iter()
        .filter(|(id, (f, _))| ages.of(*id, &f.face).is_none())
        .map(|(id, (f, _))| (id, f))
        .collect();
    todo.sort_by_key(|t| t.1.id);
    let total = todo.len() as u64;
    let mut done = 0;
    progress(0, total);
    for (i, part) in todo.chunks(SAVE_EVERY).enumerate() {
        let mut found: Vec<(String, Looks)> = Vec::new();
        for (j, (id, f)) in part.iter().enumerate() {
            if cancel.load(Ordering::SeqCst) {
                break;
            }
            match super::analyze::thumbnail(cat, cache, *id) {
                Ok(img) => {
                    let years = scale.years(&embed(&age::crop(&img, &f.face))?);
                    found.push((
                        id.to_string(),
                        Looks {
                            face: FaceBox::of(&f.face),
                            years: Some(years),
                            moved: None,
                        },
                    ));
                }
                Err(AiError::Catalog(e)) => return Err(e.into()),
                Err(e) => tracing::info!("no-date photos: {id} not looked at: {e}"),
            }
            progress((i * SAVE_EVERY + j + 1) as u64, total);
        }
        done += found.len() as u64;
        if !found.is_empty() {
            Ages::change(lib, |a| {
                for (id, new) in found {
                    // Moved by the user meanwhile: that stays.
                    let moved = a
                        .photos
                        .get(&id)
                        .filter(|l| l.face == new.face)
                        .and_then(|l| l.moved);
                    a.photos.insert(id, Looks { moved, ..new });
                }
            })?;
        }
        if cancel.load(Ordering::SeqCst) {
            break;
        }
    }
    Ok(done)
}

/// Put these photos' primary faces in `band`; `None`: as they look.
pub fn move_to(
    lib: &Library,
    cat: &Catalog,
    photos: &[AssetId],
    band: Option<Band>,
) -> Result<(), AiError> {
    let faces = faces(lib, cat)?;
    Ages::change(lib, |a| {
        for id in photos {
            let Some((f, _)) = faces.primary.get(id) else {
                continue;
            };
            let years = a.of(*id, &f.face).and_then(|l| l.years);
            if band.is_none() && years.is_none() {
                a.photos.remove(&id.to_string());
                continue;
            }
            a.photos.insert(
                id.to_string(),
                Looks {
                    face: FaceBox::of(&f.face),
                    years,
                    moved: band,
                },
            );
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_alikes_are_grouped_the_same_way_each_time() {
        let v: Vec<Vec<f32>> = (0..30)
            .map(|i| {
                let mut v = vec![0.02 * (i % 4) as f32; 6];
                v[i % 3] = 1.0;
                v
            })
            .collect();
        let r: Vec<&[f32]> = v.iter().map(Vec::as_slice).collect();
        let g = groups(&r, 3);
        for i in 0..30 {
            assert_eq!(g[i], g[i % 3], "{i}");
        }
        assert!(g[0] != g[1] && g[1] != g[2] && g[0] != g[2]);
        assert_eq!(g, groups(&r, 3));
        assert_eq!(groups(&r[..1], 5), [0]);
        assert!(groups(&[], 3).is_empty());
        let same = vec![r[0]; 5];
        assert_eq!(groups(&same, 3), [0; 5], "copies stay together");
    }
}
