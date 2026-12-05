//! The Face report (ADR-068): who is named and in how many photos, how
//! many faces have no name yet, and those faces put into groups that look
//! alike, so one person's can be named at once
//! (`people::name_faces`).
//!
//! - [`report`]: every person named in a `People|<name>` keyword, with the
//!   photos they are in (exactly as the sidebar's face tree counts them,
//!   ADR-053, so a row opens the same photos) and their confirmed faces;
//!   the photos with an unnamed face and how many faces that is.
//! - [`group_unnamed`]: the unnamed faces in groups of look-alikes,
//!   biggest first; the rest (too small to compare, no description, or
//!   like no other) are left alone.
//!
//! Read-only: nothing is named here.

use std::collections::{HashMap, HashSet};

use super::people::{big_enough, clamp_match};
use super::MODEL_ID;
use crate::ai::embedding::Embedding;
use crate::ai::AiError;
use crate::catalog::{AssetId, Catalog, FaceRow};

/// One named person in the report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReportPerson {
    /// As in the keyword.
    pub name: String,
    /// The photos with their `People|<name>` keyword (or one below it).
    pub photos: u64,
    /// Their faces confirmed in those photos (0: named by keyword only,
    /// by another app or by drop-to-tag on a photo of several faces).
    pub faces: u64,
}

/// The Face report.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FaceReport {
    /// A to Z.
    pub people: Vec<ReportPerson>,
    /// The photos with a face that has no name.
    pub unnamed_photos: u64,
    /// The faces with no name in them.
    pub unnamed_faces: u64,
}

/// Who is named, in how many photos, and the faces with no name.
pub fn report(cat: &Catalog) -> Result<FaceReport, AiError> {
    let (tree, counts, unnamed) = cat.read(|tx| {
        let f = tx.faces();
        Ok::<_, crate::catalog::CatalogError>((
            f.tree()?,
            f.confirmed_counts()?,
            f.unnamed()?.len() as u64,
        ))
    })?;
    let counts: HashMap<String, u64> = counts.into_iter().collect();
    let mut out = FaceReport {
        unnamed_faces: unnamed,
        ..FaceReport::default()
    };
    for n in tree {
        match n.name {
            Some(name) => out.people.push(ReportPerson {
                faces: counts
                    .get(&crate::catalog::name_key(&name))
                    .copied()
                    .unwrap_or(0),
                name,
                photos: n.photos,
            }),
            None => out.unnamed_photos = n.photos,
        }
    }
    Ok(out)
}

/// At most this many unnamed faces are grouped (the biggest): grouping
/// takes longer the more there are, and the rest wait for the next time.
pub const GROUP_MAX: usize = 8000;

/// The unnamed faces sorted into look-alikes.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FaceGroups {
    /// Each group's faces, most like the group first; the biggest group
    /// first. Never two faces of one photo in a group.
    pub groups: Vec<Vec<FaceRow>>,
    /// The faces in no group, newest photo first.
    pub alone: Vec<FaceRow>,
}

struct Group {
    sum: Vec<f32>,
    size: usize,
    photos: HashSet<AssetId>,
}

impl Group {
    fn centre(&self) -> Option<Embedding> {
        Embedding::new(self.sum.clone()).ok()
    }
}

/// Put `faces` (the unnamed ones) into groups of faces at least `cut`
/// alike (cosine to the group's average face, as Name and find measures
/// a person's). Each face joins the group it is most like that has no
/// face of its photo yet, or starts one; then each face is placed again
/// with the groups' final averages, so the order they came in matters
/// little. Groups of one are not groups.
pub fn group_unnamed(faces: Vec<FaceRow>, cut: f32) -> FaceGroups {
    let cut = clamp_match(cut);
    let (mut usable, mut alone): (Vec<(FaceRow, Embedding)>, Vec<FaceRow>) =
        (Vec::new(), Vec::new());
    for f in faces {
        let e = (f.model == MODEL_ID && big_enough(&f))
            .then(|| Embedding::from_quantized(&f.face.embedding, f.face.emb_scale).ok())
            .flatten()
            .filter(|e| !e.is_empty());
        match e {
            Some(e) => usable.push((f, e)),
            None => alone.push(f),
        }
    }
    // The biggest faces first: they are described best and seed the groups.
    usable.sort_by(|a, b| {
        let w = |f: &FaceRow| f.width_px().unwrap_or(0.0) * f.face.score;
        w(&b.0).total_cmp(&w(&a.0)).then(a.0.id.cmp(&b.0.id))
    });
    if usable.len() > GROUP_MAX {
        for (f, _) in usable.split_off(GROUP_MAX) {
            alone.push(f);
        }
    }

    // First pass: grow groups.
    let mut groups: Vec<Group> = Vec::new();
    let mut centres: Vec<Embedding> = Vec::new();
    for (f, e) in &usable {
        let best = best_group(&centres, &groups, e, f.asset_id, cut);
        match best {
            Some(g) => {
                let grp = &mut groups[g];
                for (a, b) in grp.sum.iter_mut().zip(e.values()) {
                    *a += b;
                }
                grp.size += 1;
                grp.photos.insert(f.asset_id);
                if let Some(c) = grp.centre() {
                    centres[g] = c;
                }
            }
            None => {
                groups.push(Group {
                    sum: e.values().to_vec(),
                    size: 1,
                    photos: HashSet::from([f.asset_id]),
                });
                centres.push(e.clone());
            }
        }
    }

    // Second pass: place every face again with the final averages, among
    // the groups of more than one face.
    let fixed: Vec<usize> = (0..groups.len()).filter(|g| groups[*g].size > 1).collect();
    let fixed_centres: Vec<Embedding> = fixed.iter().map(|g| centres[*g].clone()).collect();
    let mut placed: Vec<Vec<(usize, f32)>> = vec![Vec::new(); fixed.len()];
    let mut taken: Vec<HashSet<AssetId>> = vec![HashSet::new(); fixed.len()];
    // Most alike first, so a photo's best face wins its place.
    let mut order: Vec<(usize, usize, f32)> = Vec::new();
    for (i, (_, e)) in usable.iter().enumerate() {
        let mut likes: Vec<(usize, f32)> = fixed_centres
            .iter()
            .enumerate()
            .map(|(g, c)| (g, c.cosine(e)))
            .filter(|(_, l)| *l >= cut)
            .collect();
        likes.sort_by(|a, b| b.1.total_cmp(&a.1));
        if let Some((g, l)) = likes.first() {
            order.push((i, *g, *l));
        }
    }
    order.sort_by(|a, b| b.2.total_cmp(&a.2).then(a.0.cmp(&b.0)));
    for (i, g, l) in order {
        let photo = usable[i].0.asset_id;
        // Its best group may have a face of this photo already: then the
        // next best that has not.
        let pick = if taken[g].contains(&photo) {
            let e = &usable[i].1;
            fixed_centres
                .iter()
                .enumerate()
                .filter(|(h, _)| !taken[*h].contains(&photo))
                .map(|(h, c)| (h, c.cosine(e)))
                .filter(|(_, l)| *l >= cut)
                .max_by(|a, b| a.1.total_cmp(&b.1))
        } else {
            Some((g, l))
        };
        if let Some((h, l)) = pick {
            placed[h].push((i, l));
            taken[h].insert(photo);
        }
    }

    let mut rows: Vec<Option<FaceRow>> = usable.into_iter().map(|(f, _)| Some(f)).collect();
    let mut out: Vec<Vec<FaceRow>> = Vec::new();
    for mut members in placed {
        if members.len() < 2 {
            continue;
        }
        members.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out.push(
            members
                .into_iter()
                .filter_map(|(i, _)| rows.get_mut(i).and_then(Option::take))
                .collect(),
        );
    }
    alone.extend(rows.into_iter().flatten());
    out.sort_by_key(|g| std::cmp::Reverse(g.len()));
    alone.sort_by(|a, b| {
        b.capture_ms
            .is_some()
            .cmp(&a.capture_ms.is_some())
            .then(b.capture_ms.cmp(&a.capture_ms))
            .then(a.id.cmp(&b.id))
    });
    FaceGroups { groups: out, alone }
}

fn best_group(
    centres: &[Embedding],
    groups: &[Group],
    e: &Embedding,
    photo: AssetId,
    cut: f32,
) -> Option<usize> {
    centres
        .iter()
        .enumerate()
        .filter(|(g, _)| !groups[*g].photos.contains(&photo))
        .map(|(g, c)| (g, c.cosine(e)))
        .filter(|(_, l)| *l >= cut)
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(g, _)| g)
}

/// The library's unnamed faces in look-alike groups (see [`group_unnamed`]).
pub fn unnamed_groups(cat: &Catalog, cut: f32) -> Result<FaceGroups, AiError> {
    let faces = cat.read(|tx| tx.faces().unnamed())?;
    Ok(group_unnamed(faces, cut))
}
