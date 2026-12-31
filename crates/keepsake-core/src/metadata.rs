//! User-metadata edits that keep the catalog and XMP sidecars in step.
//!
//! Every edit runs in one catalog write transaction: the rows are updated, the
//! asset's sidecars are rewritten atomically, and only then does the
//! transaction commit. If a sidecar write fails, the transaction rolls back.
//! If the commit fails after a sidecar was written, the sidecar (the source of
//! truth) is ahead and a rebuild restores the catalog from it.

use std::path::{Path, PathBuf};

use crate::catalog::{
    now_ms, Asset, AssetId, AssetTag, Blake3Hash, Catalog, Derivation, EditRecipe, Event, NewFile,
    Rating, RecipeId, SidecarLocation, SidecarRecord, TagPath, TagSource, Volume, WriteTx,
    FROM_RAW,
};
use crate::library::{write_bytes_atomic, Library, LibraryError, VolumeRecord};
use crate::relpath::RelPath;
use crate::xmp::{sidecar, AssetXmp, FileRef, RecipeRef, SequenceRef, XmpError, XmpPacket};

/// Applies user edits to a library.
pub struct MetadataService<'a> {
    lib: &'a Library,
    cat: &'a mut Catalog,
}

/// Where a sidecar for a volume copy should be written.
pub(crate) fn sidecar_target(
    lib: &Library,
    vol: &Volume,
    original: &RelPath,
) -> Result<(SidecarLocation, RelPath, PathBuf), LibraryError> {
    let rel = sidecar::beside_rel(original)?;
    match (&vol.mount_path, vol.online && !vol.read_only) {
        (Some(mount), true) => {
            let path = rel.to_fs_path(mount);
            Ok((SidecarLocation::Beside, rel, path))
        }
        _ => {
            let root = sidecar::mirror_root(&lib.sidecars_dir(), vol.id);
            let path = rel.to_fs_path(&root);
            Ok((SidecarLocation::Mirror, rel, path))
        }
    }
}

/// The keyword under which named people are kept: `People|Sara` (ADR-040).
pub const PEOPLE_TAG: &str = "People";

/// The keyword under which places are kept: `Place|City|Toronto` (ADR-092).
pub const PLACE_TAG: &str = "Place";
/// Its kinds, of which an item has one each.
pub const PLACE_KINDS: [&str; 3] = ["Country", "City", "Name"];
/// And where in the place: `Place|Spot|South car park` (ADR-106).
pub const PLACE_SPOT: &str = "Spot";

/// Project an asset's catalog state onto the sidecar for one volume copy.
pub(crate) fn project(
    tx: &WriteTx<'_>,
    asset: &Asset,
    volume: &Volume,
) -> Result<AssetXmp, LibraryError> {
    let tags = tx.tags().for_asset(asset.id)?;
    let files = tx.files().for_asset(asset.id)?;
    let recipes = tx.recipes().for_asset(asset.id)?;
    let sequence = tx
        .sequences()
        .for_asset(asset.id)?
        .map(|(s, position)| SequenceRef {
            id: s.id,
            kind: s.kind,
            position,
        });
    let event = match asset.event_id {
        Some(e) => tx.events().get(e)?,
        None => None,
    };
    // A private place's spot stays in the library (ADR-104).
    let gps = match asset.gps {
        Some(g) if crate::geotag::is_private(tx, g)? => None,
        other => other,
    };
    Ok(AssetXmp {
        asset_id: Some(asset.id),
        media_kind: Some(asset.media_kind),
        added_ms: Some(asset.created_ms),
        metadata_ms: Some(asset.metadata_ms),
        rating: Some(asset.rating),
        label: asset.label.clone(),
        comment: asset.comment.clone(),
        user_tags: tags
            .iter()
            .filter(|t| t.source == TagSource::User)
            .map(|t| t.path.clone())
            .collect(),
        ai_tags: tags
            .iter()
            .filter(|t| t.source == TagSource::Ai)
            .map(|t| (t.path.clone(), t.confidence.unwrap_or(0.0)))
            .collect(),
        ai_tags_rejected: tx.ai().rejections(asset.id)?,
        duplicate_choice: tx.ai().choice(asset.id)?,
        ai_tag_sources: tx.ai().tag_sources(asset.id)?,
        face_regions: tx
            .faces()
            .confirmed_regions(asset.id)?
            .iter()
            .map(|(name, f)| crate::xmp::FaceRegion::from_box(name, f.x, f.y, f.w, f.h))
            .collect(),
        face_size: tx.faces().scan(asset.id)?.map(|s| (s.width, s.height)),
        face_rejections: tx
            .faces()
            .rejection_boxes(asset.id)?
            .into_iter()
            .map(|(person, x, y, w, h)| crate::xmp::FaceRejection {
                person,
                cx: x + w / 2.0,
                cy: y + h / 2.0,
                w,
                h,
            })
            .collect(),
        face_names: tx.faces().people()?.into_iter().map(|p| p.name).collect(),
        capture: asset.capture,
        capture_shift_s: asset.capture_shift_s,
        duration_ms: asset.duration_ms,
        camera_make: asset.camera_make.clone(),
        camera_model: asset.camera_model.clone(),
        lens_model: asset.lens_model.clone(),
        event,
        recipes: recipes
            .into_iter()
            .map(|r| RecipeRef {
                id: r.id,
                kind: r.kind,
                schema_version: r.schema_version,
                rel_path: r.rel_path,
                content_hash: r.content_hash,
                created_ms: r.created_ms,
                updated_ms: r.updated_ms,
            })
            .collect(),
        files: files
            .into_iter()
            .filter(|f| f.volume_id == volume.id)
            .map(|f| FileRef {
                rel_path: f.rel_path,
                role: f.role,
                segment_index: f.segment_index,
            })
            .collect(),
        capture_source: asset.capture_source,
        capture_confidence: asset.capture_confidence,
        gps,
        gps_from_place: match gps {
            Some(g) => crate::geotag::from_place(tx, g)?,
            None => false,
        },
        sequence,
        derived_from: tx.derivations().get(asset.id)?.map(|d| d.source_name),
    })
}

/// One sidecar to write: where, and what the catalog says it holds.
struct SidecarJob {
    asset_id: AssetId,
    volume_id: crate::catalog::VolumeId,
    location: SidecarLocation,
    rel: RelPath,
    path: PathBuf,
    xmp: AssetXmp,
}

impl SidecarJob {
    /// Merge into the sidecar on disk (keeping what other programs wrote)
    /// and write it atomically. File work only: safe on any thread.
    fn write(&self) -> Result<(Blake3Hash, i64), XmpError> {
        let mut packet = match sidecar::read(&self.path)? {
            Some(existing) => existing.packet,
            None => XmpPacket::new(),
        };
        self.xmp.write(&mut packet);
        sidecar::write_atomic(&self.path, &packet)
    }

    fn record(&self, blake3: Blake3Hash, mtime_ms: i64) -> SidecarRecord {
        SidecarRecord {
            asset_id: self.asset_id,
            volume_id: self.volume_id,
            location: self.location,
            rel_path: self.rel.clone(),
            blake3,
            mtime_ms,
        }
    }
}

/// The sidecars of an asset (one per volume holding an original).
fn sidecar_jobs(
    tx: &WriteTx<'_>,
    lib: &Library,
    asset: &Asset,
) -> Result<Vec<SidecarJob>, LibraryError> {
    let mut jobs = Vec::new();
    for original in tx.files().originals(asset.id)? {
        let vol = tx.volumes().require(original.volume_id)?;
        let (location, rel, path) = sidecar_target(lib, &vol, &original.rel_path)?;
        jobs.push(SidecarJob {
            asset_id: asset.id,
            volume_id: vol.id,
            location,
            rel,
            path,
            xmp: project(tx, asset, &vol)?,
        });
    }
    Ok(jobs)
}

/// Rewrite every sidecar of an asset (one per volume holding an original).
pub(crate) fn sync_sidecars(
    tx: &WriteTx<'_>,
    lib: &Library,
    id: AssetId,
) -> Result<(), LibraryError> {
    let asset = tx.assets().require(id)?;
    for job in sidecar_jobs(tx, lib, &asset)? {
        let (blake3, mtime_ms) = job.write()?;
        tx.sidecars().upsert(&job.record(blake3, mtime_ms))?;
    }
    Ok(())
}

/// Make `change` to one asset inside a batch and return its sidecars to
/// write; none when the change leaves it as it was.
fn plan(
    tx: &WriteTx<'_>,
    lib: &Library,
    id: AssetId,
    change: &Change,
) -> Result<Vec<SidecarJob>, LibraryError> {
    let before = tx.assets().require(id)?;
    let mut a = before.clone();
    let carry = Carry::start(tx, &a)?;
    let rows = change.apply(tx, &mut a)?;
    if !rows && a == before {
        return Ok(Vec::new());
    }
    a.metadata_ms = now_ms().max(a.metadata_ms + 1);
    tx.assets().update(&a)?;
    let mut jobs = sidecar_jobs(tx, lib, &a)?;
    carry.finish(tx, &a, |child| {
        jobs.extend(sidecar_jobs(tx, lib, child)?);
        Ok(())
    })?;
    Ok(jobs)
}

/// A RAW's edit passed on to the edited JPGs made from it (ADR-072): the
/// keywords added to the RAW are added to each, those taken off are taken
/// off (a JPG's own keywords stay), and a rating, label or comment the edit
/// changed is set. One way only: a JPG's edits stay its own. Started before
/// the edit with the RAW as it was; nothing to do for an asset no JPG was
/// made from.
struct Carry {
    source: AssetId,
    children: Vec<AssetId>,
    before: Option<Carried>,
}

/// What a RAW passes on.
struct Carried {
    keywords: Vec<TagPath>,
    rating: Rating,
    label: Option<String>,
    comment: Option<String>,
}

impl Carried {
    fn of(tx: &WriteTx<'_>, a: &Asset) -> Result<Self, LibraryError> {
        Ok(Self {
            keywords: user_tags_of(tx, a.id)?,
            rating: a.rating,
            label: a.label.clone(),
            comment: a.comment.clone(),
        })
    }
}

impl Carry {
    fn start(tx: &WriteTx<'_>, a: &Asset) -> Result<Self, LibraryError> {
        let children = tx.derivations().made_from(a.id)?;
        let before = if children.is_empty() {
            None
        } else {
            Some(Carried::of(tx, a)?)
        };
        Ok(Self {
            source: a.id,
            children,
            before,
        })
    }

    /// Pass the edit of `a` (the RAW as it is now) on, saving each JPG it
    /// changes and giving it to `saved` (its sidecars). A JPG it fails
    /// for, `saved` included, is left as it was and the RAW's edit stands.
    fn finish(
        self,
        tx: &WriteTx<'_>,
        a: &Asset,
        mut saved: impl FnMut(&Asset) -> Result<(), LibraryError>,
    ) -> Result<(), LibraryError> {
        let Some(before) = self.before else {
            return Ok(());
        };
        let after = Carried::of(tx, a)?;
        for id in self.children {
            exec(tx, "SAVEPOINT carry")?;
            let done = pass_on(tx, self.source, id, &before, &after)
                .and_then(|child| child.map_or(Ok(()), |c| saved(&c)));
            match done {
                Ok(()) => exec(tx, "RELEASE carry")?,
                Err(e) => {
                    exec(tx, "ROLLBACK TO carry; RELEASE carry")?;
                    tracing::warn!(raw = %self.source, jpg = %id, error = %e, "edit not passed on to the JPG");
                }
            }
        }
        Ok(())
    }
}

/// Pass the RAW `source`'s edit (`before` to `after`) on to the asset
/// `id` made from it, and save it; `None` when it is gone or already as
/// the edit leaves it.
fn pass_on(
    tx: &WriteTx<'_>,
    source: AssetId,
    id: AssetId,
    before: &Carried,
    after: &Carried,
) -> Result<Option<Asset>, LibraryError> {
    let Some(mut child) = tx.assets().get(id)? else {
        return Ok(None);
    };
    let was = child.clone();
    let added: Vec<&TagPath> = after
        .keywords
        .iter()
        .filter(|t| !before.keywords.contains(t))
        .collect();
    let removed: Vec<&TagPath> = before
        .keywords
        .iter()
        .filter(|t| !after.keywords.contains(t))
        .collect();
    let mut tags_changed = false;
    if !added.is_empty() || !removed.is_empty() {
        let mine = user_tags_of(tx, id)?;
        let mut next: Vec<TagPath> = mine
            .iter()
            .filter(|t| !removed.contains(t))
            .cloned()
            .collect();
        for t in &added {
            if !next.contains(t) {
                next.push((*t).clone());
            }
        }
        if !same_set(&next, &mine) {
            put_user_tags(tx, id, &next)?;
            // Which AI gave the keywords added, as on the RAW.
            for (provider, p) in tx.ai().tag_sources(source)? {
                if added.contains(&&p) {
                    tx.ai()
                        .add_tag_sources(id, &provider, std::slice::from_ref(&p))?;
                }
            }
            tags_changed = true;
        }
    }
    if before.rating != after.rating {
        child.rating = after.rating;
    }
    if before.label != after.label {
        child.label = after.label.clone();
    }
    if before.comment != after.comment {
        child.comment = after.comment.clone();
    }
    if !tags_changed && child == was {
        return Ok(None);
    }
    child.metadata_ms = now_ms().max(child.metadata_ms + 1);
    tx.assets().update(&child)?;
    Ok(Some(child))
}

/// Sidecars written at once by [`MetadataService::edit_many`]. Each one on
/// a network drive is several round trips; four at a time read a NAS three
/// times faster than one, and more gained nothing.
const SIDECAR_WORKERS: usize = 4;

/// Items edited in one catalog write by [`MetadataService::edit_many`]. The
/// write is held while their sidecars are written, so it stays short.
const EDIT_BATCH: usize = 16;

/// What writing one sidecar gave: its hash and modification time.
type Written = Result<(Blake3Hash, i64), XmpError>;

/// Write `jobs` on up to [`SIDECAR_WORKERS`] threads; results in order.
fn write_all(jobs: &[SidecarJob]) -> Vec<Written> {
    if jobs.len() <= 1 {
        return jobs.iter().map(SidecarJob::write).collect();
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let workers = SIDECAR_WORKERS.min(jobs.len());
    let mut done: Vec<(usize, Written)> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                s.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(job) = jobs.get(i) else {
                            return out;
                        };
                        out.push((i, job.write()));
                    }
                })
            })
            .collect();
        handles
            .into_iter()
            // A worker that panicked: its jobs are missing and fail below.
            .flat_map(|h| h.join().unwrap_or_default())
            .collect()
    });
    done.sort_by_key(|(i, _)| *i);
    let mut it = done.into_iter().peekable();
    (0..jobs.len())
        .map(|i| match it.next_if(|(j, _)| *j == i) {
            Some((_, r)) => r,
            None => Err(XmpError::Parse("sidecar writer stopped".into())),
        })
        .collect()
}

/// An edit that can be made to many items at once ([`MetadataService::edit_many`]).
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Rating(Rating),
    /// `None` or blank clears it.
    Label(Option<String>),
    /// `None` or blank clears it.
    Comment(Option<String>),
    /// Keywords added and taken off (an item keeps its others).
    Keywords {
        add: Vec<TagPath>,
        remove: Vec<TagPath>,
    },
    /// Set each of these keywords in place of the item's others of the same
    /// kind: the keywords with the same parent (`Aircraft|Airline|KLM`
    /// replaces any other `Aircraft|Airline|…`). Others are kept. Each must
    /// have a parent.
    ReplaceKind(Vec<TagPath>),
    /// The person `from` is called `to` now (ADR-097): their `People|…`
    /// keyword, whatever its case. The sidecar is always written again, as
    /// the names of its face boxes come from the catalog's people.
    RenamePerson {
        from: String,
        to: String,
    },
    /// Where it was taken, as keywords (ADR-092, ADR-104): for each kind, by
    /// its place in [`PLACE_KINDS`], after them [`PLACE_SPOT`], the new name
    /// or none.
    SetPlace(Vec<(usize, Option<String>)>),
    /// Move the capture time by this many seconds (items need one).
    ShiftCapture(i64),
    /// Set the time zone, minutes from UTC (items need a capture time).
    CaptureOffset(i16),
    /// The location of the item's place (ADR-103), or none. A location its
    /// camera gave is never changed.
    PlaceLocation(Option<crate::catalog::GpsPoint>),
    /// Remove these on-device AI tags for good: each is taken off the items
    /// that carry it and is not given to them again. Keywords stay.
    RejectAiTags(Vec<TagPath>),
}

impl Change {
    /// Make the change to `a` (and its rows). Returns whether anything
    /// besides the asset row itself changed.
    fn apply(&self, tx: &WriteTx<'_>, a: &mut Asset) -> Result<bool, LibraryError> {
        let id = a.id;
        let needs_time = || LibraryError::Invalid(format!("asset {id} has no capture time"));
        match self {
            Change::Rating(r) => a.rating = *r,
            Change::Label(l) => {
                a.label = l
                    .as_deref()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .map(str::to_owned);
            }
            Change::Comment(c) => {
                a.comment = c
                    .as_deref()
                    .filter(|c| !c.trim().is_empty())
                    .map(str::to_owned);
            }
            Change::Keywords { add, remove } => {
                let before = user_tags_of(tx, id)?;
                let mut after: Vec<TagPath> = before
                    .iter()
                    .filter(|t| !remove.contains(t))
                    .cloned()
                    .collect();
                for t in add {
                    if !after.contains(t) {
                        after.push(t.clone());
                    }
                }
                if after == before {
                    return Ok(false);
                }
                put_user_tags(tx, id, &after)?;
                return Ok(true);
            }
            Change::ReplaceKind(set) => {
                if let Some(bare) = set.iter().find(|t| t.segments().len() < 2) {
                    return Err(LibraryError::Invalid(format!(
                        "keyword {bare} has no kind to replace"
                    )));
                }
                let before = user_tags_of(tx, id)?;
                let mut after: Vec<TagPath> = before
                    .iter()
                    .filter(|t| !set.iter().any(|s| same_kind(t, s)))
                    .cloned()
                    .collect();
                after.extend(set.iter().cloned());
                if same_set(&after, &before) {
                    return Ok(false);
                }
                put_user_tags(tx, id, &after)?;
                return Ok(true);
            }
            Change::RenamePerson { from, to } => {
                let key = crate::catalog::name_key;
                let before = user_tags_of(tx, id)?;
                let mut after: Vec<TagPath> = Vec::new();
                for t in &before {
                    let s = t.segments();
                    let theirs =
                        s.len() >= 2 && key(&s[0]) == key(PEOPLE_TAG) && key(&s[1]) == key(from);
                    let t = if theirs {
                        let mut s = s.to_vec();
                        s[1].clone_from(to);
                        TagPath::new(s)?
                    } else {
                        t.clone()
                    };
                    if !after.contains(&t) {
                        after.push(t);
                    }
                }
                if after != before {
                    put_user_tags(tx, id, &after)?;
                }
                return Ok(true);
            }
            Change::PlaceLocation(to) => {
                if crate::geotag::camera_only(tx, a.gps)?.is_none() {
                    a.gps = *to;
                }
                // Also when it has it: the sidecar may not be as it should.
                return Ok(true);
            }
            Change::SetPlace(set) => {
                let key = crate::catalog::name_key;
                let mut after = user_tags_of(tx, id)?;
                for (kind, name) in set {
                    let Some(kind) = PLACE_KINDS.iter().chain([&PLACE_SPOT]).nth(*kind) else {
                        continue;
                    };
                    after.retain(|t| {
                        let s = t.segments();
                        s.len() < 3 || key(&s[0]) != key(PLACE_TAG) || key(&s[1]) != key(kind)
                    });
                    if let Some(name) = name {
                        after.push(TagPath::new([PLACE_TAG, kind, name.as_str()])?);
                    }
                }
                put_user_tags(tx, id, &after)?;
                return Ok(true);
            }
            Change::RejectAiTags(paths) => return reject_ai_tags(tx, id, paths),
            Change::ShiftCapture(delta_s) => {
                let c = a.capture.as_mut().ok_or_else(needs_time)?;
                c.utc_ms += delta_s * 1000;
                a.capture_shift_s += delta_s;
            }
            Change::CaptureOffset(offset_min) => {
                if !(-720..=840).contains(offset_min) {
                    return Err(LibraryError::Invalid(format!(
                        "UTC{offset_min:+} minutes is not a time zone"
                    )));
                }
                let c = a.capture.as_mut().ok_or_else(needs_time)?;
                let wall = c.utc_ms + i64::from(c.utc_offset_min.unwrap_or(0)) * 60_000;
                c.utc_ms = wall - i64::from(*offset_min) * 60_000;
                c.utc_offset_min = Some(*offset_min);
                a.capture_source = Some(crate::catalog::CaptureSource::Sidecar);
                a.capture_confidence = Some(crate::catalog::Confidence::High);
            }
        }
        Ok(false)
    }
}

/// Take `paths` off the AI tags of `id` and remember them as rejected, so
/// the next analysis does not give them again. Only the ones it carries;
/// returns whether it carried any.
fn reject_ai_tags(tx: &WriteTx<'_>, id: AssetId, paths: &[TagPath]) -> Result<bool, LibraryError> {
    let (gone, keep): (Vec<AssetTag>, Vec<AssetTag>) = tx
        .tags()
        .for_asset(id)?
        .into_iter()
        .filter(|t| t.source == TagSource::Ai)
        .partition(|t| paths.contains(&t.path));
    if gone.is_empty() {
        return Ok(false);
    }
    let mut rejected = tx.ai().rejections(id)?;
    for t in gone {
        if !rejected.contains(&t.path) {
            rejected.push(t.path);
        }
    }
    tx.ai().set_rejections(id, &rejected)?;
    tx.tags().set_for_asset(id, TagSource::Ai, &keep)?;
    tx.tags().prune_unused()?;
    Ok(true)
}

/// Whether `a` and `b` are of the same kind: the same parent (names
/// compared as the catalog compares them, ignoring case).
fn same_kind(a: &TagPath, b: &TagPath) -> bool {
    let (a, b) = (a.segments(), b.segments());
    a.len() == b.len()
        && a.len() >= 2
        && a[..a.len() - 1]
            .iter()
            .zip(&b[..b.len() - 1])
            .all(|(x, y)| crate::catalog::name_key(x) == crate::catalog::name_key(y))
}

/// The same keywords, in any order.
fn same_set(a: &[TagPath], b: &[TagPath]) -> bool {
    a.len() == b.len() && a.iter().all(|t| b.contains(t))
}

/// The asset's user keywords (not AI tags).
fn user_tags_of(tx: &WriteTx<'_>, id: AssetId) -> Result<Vec<TagPath>, LibraryError> {
    Ok(tx
        .tags()
        .for_asset(id)?
        .into_iter()
        .filter(|t| t.source == TagSource::User)
        .map(|t| t.path)
        .collect())
}

/// Replace the asset's keywords. A keyword removed also loses its record of
/// which AI gave it; tags left unused are removed.
fn put_user_tags(tx: &WriteTx<'_>, id: AssetId, paths: &[TagPath]) -> Result<(), LibraryError> {
    let removed: Vec<TagPath> = user_tags_of(tx, id)?
        .into_iter()
        .filter(|t| !paths.contains(t))
        .collect();
    let tags: Vec<AssetTag> = paths.iter().cloned().map(AssetTag::user).collect();
    tx.tags().set_for_asset(id, TagSource::User, &tags)?;
    tx.ai().prune_tag_sources(id, paths)?;
    // Only the keywords taken off can have become unused.
    tx.tags().prune_paths(&removed)?;
    Ok(())
}

fn exec(tx: &WriteTx<'_>, sql: &str) -> Result<(), LibraryError> {
    tx.conn()
        .execute_batch(sql)
        .map_err(|e| LibraryError::Catalog(e.into()))
}

/// What a multi-selection has in common, for the inspector.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectionSummary {
    pub fields: crate::catalog::EditFields,
    /// Every user keyword on the selection with how many items carry it.
    /// A keyword on all of them has a count of `fields.count`.
    pub keywords: Vec<(TagPath, u64)>,
    /// Every on-device AI tag on the selection with how many items carry it.
    pub ai_tags: Vec<(TagPath, u64)>,
}

/// Summarise the editable metadata of `ids` (any order, duplicates allowed).
pub fn selection_summary(cat: &Catalog, ids: &[AssetId]) -> Result<SelectionSummary, LibraryError> {
    let mut ids = ids.to_vec();
    ids.sort();
    ids.dedup();
    Ok(cat.read(
        |tx| -> Result<SelectionSummary, crate::catalog::CatalogError> {
            Ok(SelectionSummary {
                fields: tx.browse().edit_fields(&ids)?,
                keywords: tx.tags().user_counts(&ids)?,
                ai_tags: tx.tags().ai_counts(&ids)?,
            })
        },
    )?)
}

impl<'a> MetadataService<'a> {
    pub fn new(lib: &'a Library, cat: &'a mut Catalog) -> Self {
        Self { lib, cat }
    }

    /// Register a volume in the library and the catalog. Pass `mount` when it is online.
    pub fn register_volume(
        &mut self,
        rec: &VolumeRecord,
        mount: Option<&Path>,
    ) -> Result<Volume, LibraryError> {
        self.lib.register_volume(rec)?;
        let v = rec.to_volume(mount);
        self.cat
            .write(|tx| -> Result<(), LibraryError> { Ok(tx.volumes().upsert(&v)?) })?;
        Ok(v)
    }

    /// Catalogue a new asset with its files and write its sidecars.
    pub fn add_asset(&mut self, asset: &Asset, files: &[NewFile]) -> Result<(), LibraryError> {
        let lib = self.lib;
        self.cat.write(|tx| -> Result<(), LibraryError> {
            tx.assets().insert(asset)?;
            for f in files {
                tx.files().insert(asset.id, f)?;
            }
            sync_sidecars(tx, lib, asset.id)
        })
    }

    /// Load the asset, let `f` change it, bump `metadata_ms`, save, sync sidecars.
    fn edit(
        &mut self,
        id: AssetId,
        f: impl FnOnce(&WriteTx<'_>, &mut Asset) -> Result<(), LibraryError>,
    ) -> Result<Asset, LibraryError> {
        let lib = self.lib;
        self.cat.write(|tx| -> Result<Asset, LibraryError> {
            let mut a = tx.assets().require(id)?;
            let carry = Carry::start(tx, &a)?;
            f(tx, &mut a)?;
            a.metadata_ms = now_ms().max(a.metadata_ms + 1);
            tx.assets().update(&a)?;
            sync_sidecars(tx, lib, id)?;
            // Passed on to the JPGs made from it (ADR-072).
            carry.finish(tx, &a, |child| sync_sidecars(tx, lib, child.id))?;
            Ok(a)
        })
    }

    pub fn set_rating(&mut self, id: AssetId, rating: Rating) -> Result<Asset, LibraryError> {
        self.change(id, &Change::Rating(rating))
    }

    pub fn set_label(&mut self, id: AssetId, label: Option<&str>) -> Result<Asset, LibraryError> {
        self.change(id, &Change::Label(label.map(str::to_owned)))
    }

    pub fn set_comment(
        &mut self,
        id: AssetId,
        comment: Option<&str>,
    ) -> Result<Asset, LibraryError> {
        self.change(id, &Change::Comment(comment.map(str::to_owned)))
    }

    /// The asset's user keywords (not AI tags).
    pub fn user_tags(&self, id: AssetId) -> Result<Vec<TagPath>, LibraryError> {
        Ok(self
            .cat
            .read(|tx| tx.tags().for_asset(id))?
            .into_iter()
            .filter(|t| t.source == crate::catalog::TagSource::User)
            .map(|t| t.path)
            .collect())
    }

    /// An edited still `id` saved beside the RAW `source` (named
    /// `source_name`) takes the RAW's keywords: every tag of every source
    /// (with which AI gave which, and AI tags turned down), and its rating,
    /// label and comment where it has none (ADR-069). Done once: the
    /// derivation is recorded (`from-raw`) and written to the sidecar.
    /// Returns whether it was done now (`false`: done before, or either
    /// asset is gone).
    pub fn inherit_from_raw(
        &mut self,
        id: AssetId,
        source: AssetId,
        source_name: &str,
    ) -> Result<bool, LibraryError> {
        let ready = self.cat.read(|tx| -> Result<bool, LibraryError> {
            Ok(tx.derivations().get(id)?.is_none()
                && tx.assets().get(id)?.is_some()
                && tx.assets().get(source)?.is_some())
        })?;
        if !ready {
            return Ok(false);
        }
        self.edit(id, |tx, a| {
            let raw = tx.assets().require(source)?;
            let mine = tx.tags().for_asset(id)?;
            let theirs = tx.tags().for_asset(source)?;
            for kind in [TagSource::User, TagSource::Ai] {
                let mut tags: Vec<AssetTag> =
                    mine.iter().filter(|t| t.source == kind).cloned().collect();
                for t in theirs.iter().filter(|t| t.source == kind) {
                    if !tags.iter().any(|m| m.path == t.path) {
                        tags.push(t.clone());
                    }
                }
                tx.tags().set_for_asset(id, kind, &tags)?;
            }
            let mut sources = tx.ai().tag_sources(id)?;
            sources.extend(tx.ai().tag_sources(source)?);
            sources.sort();
            sources.dedup();
            tx.ai().set_tag_sources(id, &sources)?;
            let mut rejected = tx.ai().rejections(id)?;
            rejected.extend(tx.ai().rejections(source)?);
            rejected.sort();
            rejected.dedup();
            tx.ai().set_rejections(id, &rejected)?;
            if a.rating == Rating::default() {
                a.rating = raw.rating;
            }
            if a.label.is_none() {
                a.label = raw.label.clone();
            }
            if a.comment.is_none() {
                a.comment = raw.comment.clone();
            }
            tx.derivations().put(&Derivation {
                asset_id: id,
                kind: FROM_RAW.to_owned(),
                source_name: source_name.to_owned(),
                source_id: Some(source),
                made_ms: now_ms(),
            })?;
            Ok(())
        })?;
        Ok(true)
    }

    /// Replace the asset's keywords. A keyword removed also loses its
    /// record of which AI gave it.
    pub fn set_user_tags(&mut self, id: AssetId, tags: &[TagPath]) -> Result<Asset, LibraryError> {
        self.edit(id, |tx, _| put_user_tags(tx, id, tags))
    }

    /// Make one [`Change`] to one asset.
    pub fn change(&mut self, id: AssetId, change: &Change) -> Result<Asset, LibraryError> {
        self.edit(id, |tx, a| change.apply(tx, a).map(|_| ()))
    }

    /// Make `change` to every asset of `ids`; returns those it failed for,
    /// with why. An item the change leaves as it was is not written.
    ///
    /// [`EDIT_BATCH`] items share one catalog write and their sidecars are
    /// written [`SIDECAR_WORKERS`] at a time; the write commits only once
    /// every one of them is written, as with a single edit. If a sidecar
    /// fails, that write is rolled back and its items are edited one at a
    /// time, so each failure is reported for its own item.
    pub fn edit_many(&mut self, ids: &[AssetId], change: &Change) -> Vec<(AssetId, LibraryError)> {
        ids.chunks(EDIT_BATCH)
            .flat_map(|chunk| self.edit_batch(chunk, change))
            .collect()
    }

    fn edit_batch(&mut self, ids: &[AssetId], change: &Change) -> Vec<(AssetId, LibraryError)> {
        let lib = self.lib;
        let together = self
            .cat
            .write(|tx| -> Result<Vec<(AssetId, LibraryError)>, LibraryError> {
                let mut failed = Vec::new();
                let mut jobs = Vec::new();
                for &id in ids {
                    // Each item in a savepoint: one that fails leaves no trace.
                    exec(tx, "SAVEPOINT item")?;
                    match plan(tx, lib, id, change) {
                        Ok(mine) => {
                            exec(tx, "RELEASE item")?;
                            jobs.extend(mine);
                        }
                        Err(e) => {
                            exec(tx, "ROLLBACK TO item; RELEASE item")?;
                            failed.push((id, e));
                        }
                    }
                }
                let written = write_all(&jobs);
                for (job, r) in jobs.iter().zip(written) {
                    let (blake3, mtime_ms) = r?;
                    tx.sidecars().upsert(&job.record(blake3, mtime_ms))?;
                }
                Ok(failed)
            });
        match together {
            Ok(failed) => failed,
            Err(e) => {
                tracing::warn!(error = %e, items = ids.len(), "batch edit rolled back; editing one at a time");
                ids.iter()
                    .filter_map(|&id| self.change(id, change).err().map(|e| (id, e)))
                    .collect()
            }
        }
    }

    /// A photo's faces changed (ADR-040): its `People|<name>` keywords
    /// follow its confirmed faces (a person's keyword is added when one of
    /// their faces is confirmed here, and taken off when none is left), and
    /// its sidecar gets its face regions. Keywords of names that are not
    /// people are left alone.
    pub fn sync_faces(&mut self, id: AssetId) -> Result<Asset, LibraryError> {
        self.edit(id, |tx, _| {
            let here = tx.faces().confirmed_names(id)?;
            let people: Vec<String> = tx.faces().people()?.into_iter().map(|p| p.name).collect();
            let key = |n: &str| crate::catalog::name_key(n);
            let mine = |p: &TagPath| {
                let parts = p.segments();
                parts.len() == 2
                    && parts[0] == PEOPLE_TAG
                    && people.iter().any(|n| key(n) == key(&parts[1]))
            };
            let mut user: Vec<AssetTag> = tx
                .tags()
                .for_asset(id)?
                .into_iter()
                .filter(|t| t.source == TagSource::User)
                .filter(|t| {
                    !mine(&t.path) || here.iter().any(|n| key(n) == key(&t.path.segments()[1]))
                })
                .collect();
            for n in &here {
                let Ok(p) = TagPath::new([PEOPLE_TAG, n.as_str()]) else {
                    continue;
                };
                if !user.iter().any(|t| t.path == p) {
                    user.push(AssetTag::user(p));
                }
            }
            let paths: Vec<TagPath> = user.iter().map(|t| t.path.clone()).collect();
            tx.tags().set_for_asset(id, TagSource::User, &user)?;
            tx.ai().prune_tag_sources(id, &paths)?;
            tx.tags().prune_unused()?;
            Ok(())
        })
    }

    /// Tag with AI: add the keywords `provider` (its id: `claude`) gave the
    /// asset, those it has stay, and record that `provider` gave each one,
    /// also those the asset had already (ADR-039). Returns the keywords
    /// added.
    pub fn add_ai_keywords(
        &mut self,
        id: AssetId,
        provider: &str,
        given: &[TagPath],
    ) -> Result<Vec<TagPath>, LibraryError> {
        let mut added = Vec::new();
        self.edit(id, |tx, _| {
            let mut user: Vec<AssetTag> = tx
                .tags()
                .for_asset(id)?
                .into_iter()
                .filter(|t| t.source == TagSource::User)
                .collect();
            for p in given {
                if !user.iter().any(|t| &t.path == p) && !added.contains(p) {
                    added.push(p.clone());
                    user.push(AssetTag::user(p.clone()));
                }
            }
            tx.tags().set_for_asset(id, TagSource::User, &user)?;
            tx.ai().add_tag_sources(id, provider, given)?;
            Ok(())
        })?;
        Ok(added)
    }

    /// Replace the asset's AI tags (confidence 0–1).
    pub fn set_ai_tags(
        &mut self,
        id: AssetId,
        tags: &[(TagPath, f64)],
    ) -> Result<Asset, LibraryError> {
        let tags: Vec<AssetTag> = tags
            .iter()
            .map(|(p, c)| AssetTag::ai(p.clone(), *c))
            .collect();
        self.edit(id, |tx, _| {
            tx.tags().set_for_asset(id, TagSource::Ai, &tags)?;
            tx.tags().prune_unused()?;
            Ok(())
        })
    }

    /// Remove an AI tag from an asset for good: the background analysis will
    /// not give it again (ADR-035).
    pub fn reject_ai_tag(&mut self, id: AssetId, path: &TagPath) -> Result<Asset, LibraryError> {
        self.edit(id, |tx, _| {
            let mut rejected = tx.ai().rejections(id)?;
            if !rejected.contains(path) {
                rejected.push(path.clone());
            }
            tx.ai().set_rejections(id, &rejected)?;
            let keep: Vec<AssetTag> = tx
                .tags()
                .for_asset(id)?
                .into_iter()
                .filter(|t| t.source == TagSource::Ai && &t.path != path)
                .collect();
            tx.tags().set_for_asset(id, TagSource::Ai, &keep)?;
            tx.tags().prune_unused()?;
            Ok(())
        })
    }

    /// Make an AI tag the user's own keyword (it then stays whatever the
    /// analysis decides).
    pub fn keep_ai_tag(&mut self, id: AssetId, path: &TagPath) -> Result<Asset, LibraryError> {
        self.edit(id, |tx, _| {
            let mut user: Vec<AssetTag> = tx
                .tags()
                .for_asset(id)?
                .into_iter()
                .filter(|t| t.source == TagSource::User)
                .collect();
            if !user.iter().any(|t| &t.path == path) {
                user.push(AssetTag::user(path.clone()));
            }
            tx.tags().set_for_asset(id, TagSource::User, &user)?;
            Ok(())
        })
    }

    /// Record the user's decision about an asset in a group of duplicates
    /// (`None` clears it). Nothing is moved or deleted.
    pub fn set_duplicate_choice(
        &mut self,
        id: AssetId,
        choice: Option<crate::catalog::DuplicateChoice>,
    ) -> Result<Asset, LibraryError> {
        self.edit(id, |tx, _| {
            tx.ai().set_choice(id, choice, now_ms())?;
            Ok(())
        })
    }

    /// Keep these of a group of duplicates, one or more; the others of
    /// `group` become "not kept" (nothing kept: nothing is changed). Only
    /// recorded; no file is moved or deleted.
    pub fn keep_of_group(
        &mut self,
        keep: &[AssetId],
        group: &[AssetId],
    ) -> Result<(), LibraryError> {
        use crate::catalog::DuplicateChoice;
        if !group.iter().any(|id| keep.contains(id)) {
            return Ok(());
        }
        // The kept first: stopped half-way, none is hidden for nothing.
        let (kept, others): (Vec<_>, Vec<_>) = group.iter().partition(|id| keep.contains(id));
        for id in kept {
            self.set_duplicate_choice(id, Some(DuplicateChoice::Keeper))?;
        }
        for id in others {
            self.set_duplicate_choice(id, Some(DuplicateChoice::NotKept))?;
        }
        Ok(())
    }

    /// Shift the capture time by `delta_s` seconds (cumulative). Errors when the
    /// asset has no capture time.
    pub fn shift_capture_time(&mut self, id: AssetId, delta_s: i64) -> Result<Asset, LibraryError> {
        self.change(id, &Change::ShiftCapture(delta_s))
    }

    /// Set the time zone the photo was taken in (`offset_min` from UTC,
    /// −12:00 to +14:00): the time the camera's clock showed stays, the
    /// instant moves. Its source becomes the sidecar (where it is now
    /// kept). Errors when the asset has no capture time.
    pub fn set_capture_offset(
        &mut self,
        id: AssetId,
        offset_min: i16,
    ) -> Result<Asset, LibraryError> {
        self.change(id, &Change::CaptureOffset(offset_min))
    }

    /// Create or update an event and put `assets` in it.
    pub fn set_event(&mut self, event: &Event, assets: &[AssetId]) -> Result<(), LibraryError> {
        let lib = self.lib;
        self.cat.write(|tx| -> Result<(), LibraryError> {
            tx.events().upsert(event)?;
            tx.events().assign(assets, Some(event.id))?;
            let mut affected = tx.assets().in_event(event.id)?;
            affected.extend_from_slice(assets);
            affected.sort();
            affected.dedup();
            for id in affected {
                let mut a = tx.assets().require(id)?;
                a.metadata_ms = now_ms().max(a.metadata_ms + 1);
                tx.assets().update(&a)?;
                sync_sidecars(tx, lib, id)?;
            }
            tx.events().delete_empty()?;
            Ok(())
        })
    }

    /// Take assets out of whatever event they are in.
    pub fn clear_event(&mut self, assets: &[AssetId]) -> Result<(), LibraryError> {
        let lib = self.lib;
        self.cat.write(|tx| -> Result<(), LibraryError> {
            tx.events().assign(assets, None)?;
            for &id in assets {
                let mut a = tx.assets().require(id)?;
                a.metadata_ms = now_ms().max(a.metadata_ms + 1);
                tx.assets().update(&a)?;
                sync_sidecars(tx, lib, id)?;
            }
            tx.events().delete_empty()?;
            Ok(())
        })
    }

    /// Save a new edit recipe for an asset.
    pub fn add_recipe(
        &mut self,
        asset: AssetId,
        kind: &str,
        schema_version: u32,
        json: &serde_json::Value,
    ) -> Result<EditRecipe, LibraryError> {
        let id = RecipeId::new_random();
        let rel = RelPath::parse(&format!("{asset}/{id}.json"))?;
        let now = now_ms();
        let recipe = EditRecipe {
            id,
            asset_id: asset,
            kind: kind.to_owned(),
            schema_version,
            rel_path: rel,
            content_hash: Blake3Hash::of(&[]),
            created_ms: now,
            updated_ms: now,
        };
        self.save_recipe(recipe, json)
    }

    /// Replace the content of an existing recipe.
    pub fn update_recipe(
        &mut self,
        id: RecipeId,
        json: &serde_json::Value,
    ) -> Result<EditRecipe, LibraryError> {
        let mut r = self
            .cat
            .read(|tx| tx.recipes().get(id))?
            .ok_or_else(|| LibraryError::Invalid(format!("unknown recipe {id}")))?;
        r.updated_ms = now_ms().max(r.updated_ms + 1);
        self.save_recipe(r, json)
    }

    fn save_recipe(
        &mut self,
        mut recipe: EditRecipe,
        json: &serde_json::Value,
    ) -> Result<EditRecipe, LibraryError> {
        let bytes = serde_json::to_vec_pretty(json)?;
        recipe.content_hash = Blake3Hash::of(&bytes);
        let path = recipe.rel_path.to_fs_path(&self.lib.recipes_dir());
        write_bytes_atomic(&path, &bytes)?;
        let r2 = recipe.clone();
        self.edit(recipe.asset_id, move |tx, _| {
            Ok(tx.recipes().upsert(&r2)?)
        })?;
        Ok(recipe)
    }

    /// Remove a recipe reference and delete its JSON file from the library.
    pub fn remove_recipe(&mut self, id: RecipeId) -> Result<(), LibraryError> {
        let Some(r) = self.cat.read(|tx| tx.recipes().get(id))? else {
            return Ok(());
        };
        self.edit(r.asset_id, |tx, _| Ok(tx.recipes().delete(id)?))?;
        let path = r.rel_path.to_fs_path(&self.lib.recipes_dir());
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}
