//! Reconstruct a volume's part of the catalog from its files and XMP sidecars.
//!
//! Rebuild never writes to the volume. It:
//! 1. walks the volume (skipping hidden/system entries) and hashes every file;
//! 2. reads sidecars beside the files and in the library's mirror tree,
//!    keeping the one with the newest `xmp:MetadataDate` per file;
//! 3. forms assets from Keepsake sidecars' member lists, then groups the
//!    remaining files with [`crate::grouping`] (XAVC, stills, AVCHD playlists);
//! 4. with a [`Prober`], reads capture time, camera, lens, duration and GPS
//!    from the media of assets that have no Keepsake sidecar, and flags
//!    burst/bracket/interval sequences;
//! 5. replaces the volume's rows in one transaction.
//!
//! With [`RebuildOptions::batch_files`] (adding a folder), steps 1, 4 and 5
//! run as it goes instead: files are hashed and probed a batch at a time and
//! each batch is saved in its own short transaction, so the library shows
//! the folder at once and fills in as it is read. Files already saved and
//! unchanged (same size and modification time) are not read again, so a
//! scan that stopped carries on from where it was.
//!
//! Values from a Keepsake sidecar win over probed ones (they include the
//! user's corrections). When an asset already exists from another volume, the
//! sidecar wins only if its metadata is newer than the catalog's.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::catalog::{
    Asset, AssetId, AssetTag, Blake3Hash, CaptureSource, Catalog, Confidence, Derivation,
    EditRecipe, Event, EventId, File, FileHash, FileId, FileRole, MediaKind, NewFile, SequenceId,
    SequenceKind, SidecarLocation, SidecarRecord, StillSequence, TagSource, VolumeId, VolumeKind,
    WriteTx, FROM_RAW,
};
use crate::corpus::scanner::skip_reason;
use crate::edited_folder::{self, Outcome};
use crate::grouping::sequences::{self, Frame};
use crate::grouping::{self, Grouping, VIDEO_EXT};
use crate::library::{
    case_of, is_library_dir, is_library_entry, probe_volume, Library, LibraryError, VolumeRecord,
};
use crate::metadata::MetadataService;
use crate::probe::{ProbedAsset, Prober};
use crate::relpath::{path_key, CaseSensitivity, RelPath};
use crate::xmp::{sidecar, AssetXmp};

/// A path that rebuild could not index.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SkippedPath {
    pub path: String,
    pub reason: String,
}

/// Summary of a rebuild.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RebuildReport {
    pub files_indexed: u64,
    pub assets: u64,
    pub sidecars_used: u64,
    /// Assets whose metadata came from probing the media.
    pub probed: u64,
    pub sequences: u64,
    pub hidden_skipped: u64,
    /// Entries left out because they are Keepsake's own: a library's files,
    /// or the thumbnail cache.
    pub keepsake_skipped: u64,
    /// Assets already saved by an earlier scan and unchanged, so not read
    /// again (batched scans only).
    pub resumed: u64,
    pub skipped: Vec<SkippedPath>,
    pub problems: Vec<String>,
    /// Edited stills found beside a RAW already in the library, each made
    /// an asset of its own (ADR-069), for [`inherit_derived`].
    #[serde(skip)]
    pub derived: Vec<DerivedAsset>,
    /// Of those, how many took the RAW's keywords, rating, label and
    /// comment in this scan.
    pub inherited: u64,
}

/// An edited still (`A7405195.jpg`) saved beside a RAW (`A7405195.ARW`)
/// that was already in the library: its own asset, a derivative of the
/// RAW's (ADR-069).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DerivedAsset {
    pub asset: AssetId,
    /// The RAW's asset.
    pub source: AssetId,
    /// The RAW's file name.
    pub source_name: String,
}

/// What a rebuild is doing, for progress displays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebuildProgress<'a> {
    /// The folder was listed: this many files and bytes to read.
    Listed { files: u64, bytes: u64 },
    /// One file was read and hashed.
    File { path: &'a str, bytes: u64 },
    /// A later step started (reading dates, saving).
    Phase(&'static str),
    /// Batched scans: the catalog now holds this many of the folder's
    /// assets and files (first sent, with what an earlier scan saved, when
    /// the folder is registered; then after every saved batch).
    Saved { assets: u64, files: u64 },
}

/// Files per saved batch when adding a folder.
pub const BATCH_FILES: usize = 20;

/// How to run a rebuild.
#[derive(Default)]
pub struct RebuildOptions<'a> {
    /// Read capture time, camera, lens and so on from the media.
    pub prober: Option<&'a Prober>,
    /// Rendition cache folders. Keepsake's own sub-folders in them
    /// (`render::cache::CACHE_DIRS`) are left out; other files there, such as
    /// photos in a folder that is also the cache folder, are not.
    pub cache_dirs: Vec<PathBuf>,
    /// Set to stop after the current file. Nothing is saved (batched scans
    /// keep the batches already saved).
    pub cancel: Option<&'a AtomicBool>,
    /// Save as it goes, about this many files per transaction, and skip
    /// files an earlier scan saved unchanged. `None`: one transaction at
    /// the end, every file read again (rebuilding the catalog).
    pub batch_files: Option<usize>,
    /// Scan only this folder of the volume and what is below it (needs
    /// `batch_files`). Files elsewhere on the volume are left as they are;
    /// files gone from this folder are removed.
    pub only: Option<RelPath>,
    /// The user's edited photos folders (ADR-071): a JPG scanned in one of
    /// them takes the keywords of the RAW it was made from, wherever that
    /// RAW is in the library (batched scans).
    pub edited_folders: Vec<PathBuf>,
    pub progress: Option<&'a mut dyn FnMut(&RebuildProgress<'_>)>,
}

impl RebuildOptions<'_> {
    fn report(&mut self, p: RebuildProgress<'_>) {
        if let Some(f) = self.progress.as_mut() {
            f(&p);
        }
    }

    fn cancelled(&self) -> bool {
        self.cancel.is_some_and(|c| c.load(Ordering::SeqCst))
    }
}

/// Cache folders, whose Keepsake sub-folders a walk leaves out.
#[derive(Default)]
struct Skip {
    caches: Vec<PathBuf>,
}

impl Skip {
    fn new(dirs: &[PathBuf]) -> Self {
        Self {
            caches: dirs
                .iter()
                .filter_map(|d| std::fs::canonicalize(d).ok())
                .collect(),
        }
    }

    /// Is `dir` a cache folder?
    fn cache_here(&self, dir: &Path) -> bool {
        !self.caches.is_empty()
            && std::fs::canonicalize(dir).is_ok_and(|c| self.caches.contains(&c))
    }
}

fn is_cache_entry(name: &str) -> bool {
    crate::render::cache::CACHE_DIRS
        .iter()
        .any(|e| e.eq_ignore_ascii_case(name))
}

struct Scanned {
    rel: RelPath,
    key: String,
    size: u64,
    /// Read in full up front, or (batched scans) a stand-in made from the
    /// quick hash when the file's batch comes.
    hash: Option<FileHash>,
    quick: Option<u64>,
    mtime_ms: Option<i64>,
}

struct FoundSidecar {
    location: SidecarLocation,
    rel: RelPath,
    blake3: Blake3Hash,
    mtime_ms: i64,
    xmp: AssetXmp,
}

struct Discovered {
    asset_id: AssetId,
    xmp: Option<AssetXmp>,
    sidecar: Option<usize>,
    /// `(file index, role, segment index)`.
    members: Vec<(usize, FileRole, Option<u32>)>,
    media_kind: Option<MediaKind>,
    probed: Option<ProbedAsset>,
    /// Its group in the grouping of the remaining files (3b), for probing
    /// a batch.
    group: Option<usize>,
    /// An edited still beside a RAW already in the library (ADR-069).
    derived: Option<(AssetId, String)>,
}

fn ext_of(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default()
}

/// Photo or video, from a file name.
pub fn media_kind_for(name: &str) -> MediaKind {
    if VIDEO_EXT.contains(&ext_of(name).as_str()) {
        MediaKind::Video
    } else {
        MediaKind::Photo
    }
}

pub(crate) fn mtime_ms(meta: &std::fs::Metadata) -> Option<i64> {
    let d = meta
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?;
    i64::try_from(d.as_millis()).ok()
}

/// Read sidecars a few at a time: on a network folder each one is a round
/// trip, so one after another took minutes. Results are in input order.
fn read_sidecars(
    candidates: &[(SidecarLocation, PathBuf, RelPath)],
) -> Vec<Result<Option<sidecar::LoadedSidecar>, crate::xmp::XmpError>> {
    const READERS: usize = 8;
    let chunk = candidates.len().div_ceil(READERS).max(1);
    std::thread::scope(|s| {
        let handles: Vec<_> = candidates
            .chunks(chunk)
            .map(|part| {
                s.spawn(move || {
                    part.iter()
                        .map(|(_, full, _)| sidecar::read(full))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| match h.join() {
                Ok(v) => v,
                Err(p) => std::panic::resume_unwind(p),
            })
            .collect()
    })
}

pub(crate) fn hash_file(path: &Path) -> std::io::Result<Blake3Hash> {
    let mut f = std::fs::File::open(path)?;
    let mut h = blake3::Hasher::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(Blake3Hash(*h.finalize().as_bytes()))
}

/// Recursively list regular files under `dir`, sorted, skipping hidden/system
/// entries, symlinks, Keepsake's own files and the folders in `skip`.
fn walk(
    root: &Path,
    dir: &Path,
    skip: &Skip,
    out: &mut Vec<(RelPath, std::fs::Metadata)>,
    report: &mut RebuildReport,
) {
    let library_here = is_library_dir(dir);
    let cache_here = skip.cache_here(dir);
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) => {
            report
                .problems
                .push(format!("cannot read folder {}: {e}", dir.display()));
            return;
        }
    };
    let mut entries: Vec<_> = entries.filter_map(Result::ok).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        // Does not follow links. On Windows it comes with the listing, so a
        // network folder is not asked about each file again.
        let meta = match entry.metadata() {
            Ok(m) => m,
            Err(e) => {
                report
                    .problems
                    .push(format!("cannot stat {}: {e}", path.display()));
                continue;
            }
        };
        if skip_reason(&path, &meta).is_some() {
            report.hidden_skipped += 1;
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if (library_here && is_library_entry(&name))
            || (cache_here && meta.is_dir() && is_cache_entry(&name))
        {
            report.keepsake_skipped += 1;
            continue;
        }
        if meta.file_type().is_symlink() {
            report.skipped.push(SkippedPath {
                path: path.display().to_string(),
                reason: "symbolic link".into(),
            });
        } else if meta.is_dir() {
            walk(root, &path, skip, out, report);
        } else if meta.is_file() {
            match RelPath::from_fs(root, &path) {
                Ok(rel) => out.push((rel, meta)),
                Err(e) => report.skipped.push(SkippedPath {
                    path: path.display().to_string(),
                    reason: e.to_string(),
                }),
            }
        }
    }
}

/// Every non-hidden, non-sidecar file under `root`, sorted.
pub fn list_media_files(root: &Path) -> (Vec<RelPath>, RebuildReport) {
    let mut report = RebuildReport::default();
    let mut listing = Vec::new();
    walk(root, root, &Skip::default(), &mut listing, &mut report);
    let files = listing
        .into_iter()
        .map(|(r, _)| r)
        .filter(|r| !sidecar::is_sidecar_name(r.file_name()))
        .collect();
    (files, report)
}

/// Give each edited still the scan found beside a RAW (`report.derived`)
/// the RAW's keywords, rating, label and comment, once, through
/// [`MetadataService`] so its sidecar is written too (ADR-069). A failure
/// is a problem in the report; the scan itself stands.
pub fn inherit_derived(cat: &mut Catalog, lib: &Library, report: &mut RebuildReport) {
    let mut svc = MetadataService::new(lib, cat);
    for d in &report.derived {
        match svc.inherit_from_raw(d.asset, d.source, &d.source_name) {
            Ok(true) => report.inherited += 1,
            Ok(false) => {}
            Err(e) => report
                .problems
                .push(format!("keywords from {}: {e}", d.source_name)),
        }
    }
}

/// Edited photos folders (ADR-071): each edited still of the scan that is
/// in one of `folders`, has no RAW beside it and was not matched before, is
/// matched with the RAW it was made from anywhere in the library
/// ([`edited_folder`]) and added to `report.derived` for
/// [`inherit_derived`]. A name that fits no RAW, or several, is a problem
/// in the report; nothing is copied for it.
fn edited_elsewhere(
    cat: &Catalog,
    mount: &Path,
    files: &[Scanned],
    discovered: &[Discovered],
    folders: &[PathBuf],
    report: &mut RebuildReport,
) {
    let roots = edited_folder::Roots::new(folders);
    let stills: Vec<(AssetId, &str)> = discovered
        .iter()
        .filter(|d| d.derived.is_none())
        .filter_map(|d| {
            let [(i, _, _)] = d.members.as_slice() else {
                return None;
            };
            let file = files.get(*i)?;
            let name = file.rel.file_name();
            (grouping::is_edited_still_name(name) && roots.holds(&file.rel.to_fs_path(mount)))
                .then_some((d.asset_id, name))
        })
        .collect();
    if stills.is_empty() {
        return;
    }
    // One read for the whole folder: the RAWs of the library by name, then
    // each still looked up in it (a query per still took minutes on a
    // library of 130,000 files).
    let outcomes = cat.read(|tx| -> Result<Vec<_>, LibraryError> {
        let mut raws: HashMap<String, Vec<(AssetId, String)>> = HashMap::new();
        for (asset, name) in tx.files().names()? {
            if !grouping::is_raw_name(&name) {
                continue;
            }
            if let Some((stem, _)) = name.rsplit_once('.') {
                raws.entry(stem.to_uppercase())
                    .or_default()
                    .push((asset, name.clone()));
            }
        }
        let mut out = Vec::new();
        for (still, name) in &stills {
            out.push((*still, *name, raw_made_from(tx, &raws, *still, name)));
        }
        Ok(out)
    });
    let outcomes = match outcomes {
        Ok(o) => o,
        Err(e) => {
            report.problems.push(format!("edited photos folders: {e}"));
            return;
        }
    };
    for (still, name, outcome) in outcomes {
        match outcome {
            Ok(Some(Outcome::Found(source, source_name))) => report.derived.push(DerivedAsset {
                asset: still,
                source,
                source_name,
            }),
            Ok(Some(Outcome::None)) => report.problems.push(format!(
                "{name}: a RAW has its name but was taken at another moment or by another camera; no keywords copied"
            )),
            Ok(Some(Outcome::Ambiguous(n))) => report.problems.push(format!(
                "{name}: {n} RAW photos fit it equally; no keywords copied"
            )),
            Ok(None) => {}
            Err(e) => report.problems.push(format!("{name}: {e}")),
        }
    }
}

/// The RAWs (from `raws`, by upper-cased stem) an edited still named
/// `name` may be made from, decided ([`edited_folder::choose`]); `None`
/// when it was matched before, or no RAW in the library has its name.
fn raw_made_from(
    tx: &crate::catalog::ReadTx<'_>,
    raws: &HashMap<String, Vec<(AssetId, String)>>,
    still: AssetId,
    name: &str,
) -> Result<Option<Outcome>, LibraryError> {
    if tx.derivations().get(still)?.is_some() {
        return Ok(None);
    }
    let Some(me) = tx.assets().get(still)? else {
        return Ok(None);
    };
    for stem in edited_folder::candidate_stems(name) {
        let mut found = Vec::new();
        for (asset, raw_name) in raws.get(&stem.to_uppercase()).into_iter().flatten() {
            if *asset == still {
                continue;
            }
            if let Some(a) = tx.assets().get(*asset)? {
                found.push((a, raw_name.clone()));
            }
        }
        if !found.is_empty() {
            return Ok(Some(edited_folder::choose(&me, &found)));
        }
    }
    Ok(None)
}

/// Upper-cased `folder/stem` of a path, for matching a RAW with the still
/// an editor saved beside it.
fn stem_key(rel: &RelPath) -> String {
    let stem = grouping::stem_of(rel.file_name());
    match rel.parent() {
        Some(p) => format!("{p}/{stem}"),
        None => stem.to_owned(),
    }
    .to_uppercase()
}

/// The edited stills among `rest` (indices into it), with the RAW each was
/// saved beside: a JPEG, HEIF, PNG or TIFF with the same stem as a RAW in
/// the same folder that the library already has, and that is not already
/// in the RAW's asset (ADR-069). A RAW and JPEG that are both new are the
/// camera's pair and grouped as before.
fn edited_beside_raw(
    cat: &Catalog,
    volume: VolumeId,
    case: CaseSensitivity,
    rest: &[RelPath],
    listed: &HashMap<String, usize>,
) -> Result<HashMap<usize, (AssetId, String)>, LibraryError> {
    let mut out = HashMap::new();
    if !rest
        .iter()
        .any(|r| grouping::is_edited_still_name(r.file_name()))
    {
        return Ok(out);
    }
    let rows = cat.read(|tx| -> Result<_, LibraryError> { Ok(tx.files().for_volume(volume)?) })?;
    let asset_of: HashMap<String, AssetId> = rows
        .iter()
        .map(|f| (f.rel_path.key(case), f.asset_id))
        .collect();
    let raws: HashMap<String, (AssetId, String)> = rows
        .iter()
        .filter(|f| grouping::is_raw_name(f.rel_path.file_name()))
        // The RAW is still there.
        .filter(|f| listed.contains_key(&f.rel_path.key(case)))
        .map(|f| {
            (
                stem_key(&f.rel_path),
                (f.asset_id, f.rel_path.file_name().to_owned()),
            )
        })
        .collect();
    for (i, rel) in rest.iter().enumerate() {
        if !grouping::is_edited_still_name(rel.file_name()) {
            continue;
        }
        let Some((raw_asset, raw_name)) = raws.get(&stem_key(rel)) else {
            continue;
        };
        if asset_of.get(&rel.key(case)) == Some(raw_asset) {
            continue; // the camera's own RAW+JPEG pair
        }
        out.insert(i, (*raw_asset, raw_name.clone()));
    }
    Ok(out)
}

/// Group (and optionally probe) the media under `root` without touching any catalog.
pub fn group_folder(root: &Path, files: &[RelPath]) -> Grouping {
    let (layout, problems) = grouping::read_avchd_layout(root, files);
    let mut g = grouping::group(files, layout.as_ref());
    g.problems.extend(problems);
    g
}

fn newer(a: &FoundSidecar, b: &FoundSidecar) -> bool {
    let (ma, mb) = (
        a.xmp.metadata_ms.unwrap_or(i64::MIN),
        b.xmp.metadata_ms.unwrap_or(i64::MIN),
    );
    ma > mb || (ma == mb && a.location == SidecarLocation::Beside && b.location != a.location)
}

fn keep_newest(map: &mut HashMap<String, usize>, key: String, idx: usize, all: &[FoundSidecar]) {
    match map.get(&key) {
        Some(&cur) if !newer(&all[idx], &all[cur]) => {}
        _ => {
            map.insert(key, idx);
        }
    }
}

/// Rebuild one volume's catalog rows from files and sidecars only.
pub fn rebuild_catalog(
    cat: &mut Catalog,
    lib: &Library,
    volume: VolumeId,
    mount: &Path,
) -> Result<RebuildReport, LibraryError> {
    rebuild_catalog_with(cat, lib, volume, mount, None)
}

/// Rebuild one volume, probing media with `prober` when given.
pub fn rebuild_catalog_with(
    cat: &mut Catalog,
    lib: &Library,
    volume: VolumeId,
    mount: &Path,
    prober: Option<&Prober>,
) -> Result<RebuildReport, LibraryError> {
    rebuild_catalog_opts(
        cat,
        lib,
        volume,
        mount,
        &mut RebuildOptions {
            prober,
            ..Default::default()
        },
    )
}

/// Rebuild one volume with progress, cancellation and folders to leave out.
pub fn rebuild_catalog_opts(
    cat: &mut Catalog,
    lib: &Library,
    volume: VolumeId,
    mount: &Path,
    opts: &mut RebuildOptions<'_>,
) -> Result<RebuildReport, LibraryError> {
    let rec = lib.volume(volume)?;
    rebuild_record(cat, lib, &rec, mount, opts)
}

/// Rebuild the volume `rec` (registered or not yet) from the files at `mount`.
fn rebuild_record(
    cat: &mut Catalog,
    lib: &Library,
    rec: &VolumeRecord,
    mount: &Path,
    opts: &mut RebuildOptions<'_>,
) -> Result<RebuildReport, LibraryError> {
    let volume = rec.id;
    let case = rec.case;
    let prober = opts.prober;
    let batched = opts.batch_files.is_some();
    let mut report = RebuildReport::default();
    let started = std::time::Instant::now();

    // 1. Walk the volume (or the one folder of it being scanned).
    let only = opts.only.clone();
    let start = match &only {
        Some(_) if !batched => {
            return Err(LibraryError::Invalid(
                "scanning one folder needs a batched scan".into(),
            ))
        }
        Some(rel) => {
            let dir = rel.to_fs_path(mount);
            if !dir.is_dir() {
                return Err(LibraryError::Invalid(format!(
                    "{} is not a folder (moved or renamed?)",
                    shown(&dir)
                )));
            }
            dir
        }
        None => mount.to_path_buf(),
    };
    opts.report(RebuildProgress::Phase("Listing files"));
    let skip = Skip::new(&opts.cache_dirs);
    let mut listing = Vec::new();
    walk(mount, &start, &skip, &mut listing, &mut report);
    let (count, bytes) = listing
        .iter()
        .filter(|(r, _)| !sidecar::is_sidecar_name(r.file_name()))
        .fold((0u64, 0u64), |(n, b), (_, m)| (n + 1, b + m.len()));
    tracing::debug!(
        files = count,
        ms = started.elapsed().as_millis() as u64,
        "listed folder"
    );
    opts.report(RebuildProgress::Listed {
        files: count,
        bytes,
    });
    let mut files: Vec<Scanned> = Vec::new();
    let mut beside_sidecars: Vec<RelPath> = Vec::new();
    for (rel, meta) in listing {
        if sidecar::is_sidecar_name(rel.file_name()) {
            beside_sidecars.push(rel);
            continue;
        }
        if opts.cancelled() {
            return Err(LibraryError::Cancelled);
        }
        if batched {
            // Read when its batch comes (or not at all if already saved).
            files.push(Scanned {
                key: rel.key(case),
                quick: None,
                rel,
                size: meta.len(),
                hash: None,
                mtime_ms: mtime_ms(&meta),
            });
            continue;
        }
        let full = rel.to_fs_path(mount);
        let shown = rel.to_string();
        match hash_file(&full) {
            Ok(blake3) => files.push(Scanned {
                key: rel.key(case),
                quick: crate::ingest::source::quick_hash(&full).ok(),
                rel,
                size: meta.len(),
                hash: Some(FileHash::Full(blake3)),
                mtime_ms: mtime_ms(&meta),
            }),
            Err(e) => report.skipped.push(SkippedPath {
                path: shown.clone(),
                reason: format!("cannot read: {e}"),
            }),
        }
        opts.report(RebuildProgress::File {
            path: &shown,
            bytes: meta.len(),
        });
    }
    let by_key: HashMap<String, usize> = files
        .iter()
        .enumerate()
        .map(|(i, f)| (f.key.clone(), i))
        .collect();

    // 2. Read sidecars.
    let mirror_root = sidecar::mirror_root(&lib.sidecars_dir(), volume);
    let mut mirror_listing = Vec::new();
    let mirror_start = only
        .as_ref()
        .map_or_else(|| mirror_root.clone(), |r| r.to_fs_path(&mirror_root));
    if mirror_start.is_dir() {
        walk(
            &mirror_root,
            &mirror_start,
            &Skip::default(),
            &mut mirror_listing,
            &mut report,
        );
    }
    let candidates: Vec<(SidecarLocation, PathBuf, RelPath)> = beside_sidecars
        .into_iter()
        .map(|r| (SidecarLocation::Beside, r.to_fs_path(mount), r))
        .chain(
            mirror_listing
                .into_iter()
                .filter(|(r, _)| sidecar::is_sidecar_name(r.file_name()))
                .map(|(r, _)| (SidecarLocation::Mirror, r.to_fs_path(&mirror_root), r)),
        )
        .collect();
    let mut found: Vec<FoundSidecar> = Vec::new();
    tracing::debug!(
        ms = started.elapsed().as_millis() as u64,
        "reading sidecars"
    );
    if !candidates.is_empty() {
        opts.report(RebuildProgress::Phase("Reading sidecars"));
    }
    let loaded = read_sidecars(&candidates);
    for ((location, full, rel), loaded) in candidates.into_iter().zip(loaded) {
        match loaded {
            Ok(Some(l)) => found.push(FoundSidecar {
                location,
                rel,
                blake3: l.blake3,
                mtime_ms: l.mtime_ms,
                xmp: AssetXmp::read(&l.packet),
            }),
            Ok(None) => {}
            Err(e) => report
                .problems
                .push(format!("unreadable sidecar {}: {e}", full.display())),
        }
    }

    tracing::debug!(
        sidecars = found.len(),
        ms = started.elapsed().as_millis() as u64,
        "read sidecars"
    );
    // Map sidecars to the files they describe.
    let mut exact: HashMap<String, usize> = HashMap::new();
    let mut lightroom: HashMap<String, usize> = HashMap::new();
    // Files by path without extension, for Lightroom `<stem>.xmp` (built
    // once: matching each sidecar against every file took minutes on large
    // folders).
    let mut by_stem: HashMap<String, Vec<usize>> = HashMap::new();
    if !found.is_empty() {
        for (fi, f) in files.iter().enumerate() {
            let Some((stem, _)) = f.rel.file_name().rsplit_once('.') else {
                continue;
            };
            let stem_rel = match f.rel.parent() {
                Some(p) => format!("{p}/{stem}"),
                None => stem.to_owned(),
            };
            by_stem
                .entry(path_key(&stem_rel, case))
                .or_default()
                .push(fi);
        }
    }
    for (i, s) in found.iter().enumerate() {
        let target = s.rel.as_str();
        let target = &target[..target.len().saturating_sub(4)];
        if let Ok(t) = RelPath::parse(target) {
            let key = t.key(case);
            if by_key.contains_key(&key) {
                keep_newest(&mut exact, key, i, &found);
                continue;
            }
            // Lightroom `<stem>.xmp`: matches files with that stem in the same folder.
            for &fi in by_stem.get(&key).into_iter().flatten() {
                keep_newest(&mut lightroom, files[fi].key.clone(), i, &found);
            }
        } else {
            report
                .problems
                .push(format!("sidecar {} has no target name", s.rel));
        }
    }

    tracing::debug!(
        ms = started.elapsed().as_millis() as u64,
        "matched sidecars"
    );
    // 3a. Assets from Keepsake sidecars that list their member files.
    let mut claimed: HashSet<usize> = HashSet::new();
    let mut used_ids: HashSet<AssetId> = HashSet::new();
    let mut discovered: Vec<Discovered> = Vec::new();
    let mut exact_sorted: Vec<(&String, &usize)> = exact.iter().collect();
    exact_sorted.sort();
    for (target_key, &si) in exact_sorted {
        let s = &found[si];
        let (Some(asset_id), false) = (s.xmp.asset_id, s.xmp.files.is_empty()) else {
            continue;
        };
        if used_ids.contains(&asset_id) {
            report.problems.push(format!(
                "asset {asset_id} has more than one sidecar on this volume"
            ));
            continue;
        }
        let Some(&orig) = by_key.get(target_key) else {
            continue;
        };
        if claimed.contains(&orig) {
            continue;
        }
        let mut members = vec![(orig, FileRole::Original, None)];
        for fr in &s.xmp.files {
            let Some(&i) = by_key.get(&fr.rel_path.key(case)) else {
                report.problems.push(format!(
                    "asset {asset_id}: listed file {} is missing",
                    fr.rel_path
                ));
                continue;
            };
            if i == orig || members.iter().any(|(m, _, _)| *m == i) {
                continue;
            }
            if claimed.contains(&i) {
                report.problems.push(format!(
                    "asset {asset_id}: file {} already belongs to another asset",
                    fr.rel_path
                ));
                continue;
            }
            let role = if fr.role == FileRole::Original {
                FileRole::RawPair
            } else {
                fr.role
            };
            members.push((
                i,
                role,
                fr.segment_index.filter(|_| role == FileRole::Segment),
            ));
        }
        claimed.extend(members.iter().map(|(i, _, _)| *i));
        used_ids.insert(asset_id);
        discovered.push(Discovered {
            asset_id,
            xmp: Some(s.xmp.clone()),
            sidecar: Some(si),
            members,
            media_kind: None,
            probed: None,
            group: None,
            derived: None,
        });
    }

    // 3b. Group the remaining files.
    let rest: Vec<usize> = (0..files.len()).filter(|i| !claimed.contains(i)).collect();
    let rest_rels: Vec<RelPath> = rest.iter().map(|i| files[*i].rel.clone()).collect();
    let all_rels: Vec<RelPath> = files.iter().map(|f| f.rel.clone()).collect();
    let (layout, layout_problems) = grouping::read_avchd_layout(mount, &all_rels);
    report.problems.extend(layout_problems);
    tracing::debug!(
        ms = started.elapsed().as_millis() as u64,
        "read AVCHD playlists"
    );
    let mut grouped = grouping::group(&rest_rels, layout.as_ref());
    // An edited still saved later beside a RAW already in the library is
    // an asset of its own, not the RAW's pair (ADR-069).
    let derived = edited_beside_raw(cat, volume, case, &rest_rels, &by_key)?;
    for &ri in derived.keys() {
        grouping::split_off(&mut grouped, &rest_rels, ri);
    }
    tracing::debug!(
        groups = grouped.groups.len(),
        ms = started.elapsed().as_millis() as u64,
        "grouped files"
    );
    report.problems.extend(grouped.problems.iter().cloned());
    for (list, reason) in [
        (&grouped.card_files, "camera card file"),
        (&grouped.ungrouped, "not part of any asset"),
    ] {
        for &i in list {
            report.skipped.push(SkippedPath {
                path: rest_rels[i].to_string(),
                reason: reason.into(),
            });
        }
    }
    // Batched scans probe each batch as it is saved.
    if prober.is_some() && !batched {
        opts.report(RebuildProgress::Phase("Reading dates and cameras"));
    }
    let probe_report = prober
        .filter(|_| !batched)
        .map(|p| p.probe(mount, &rest_rels, &grouped));
    if opts.cancelled() {
        return Err(LibraryError::Cancelled);
    }
    let first_new = discovered.len();
    for (gi, g) in grouped.groups.iter().enumerate() {
        let orig = rest[g.original()];
        let member_files: Vec<usize> = g.members.iter().map(|m| rest[m.index]).collect();
        let pick = |map: &HashMap<String, usize>| -> Option<usize> {
            map.get(&files[orig].key).copied().or_else(|| {
                member_files
                    .iter()
                    .find_map(|i| map.get(&files[*i].key).copied())
            })
        };
        let si = pick(&exact).or_else(|| pick(&lightroom));
        let xmp = si.map(|i| found[i].xmp.clone());
        let asset_id = xmp
            .as_ref()
            .and_then(|x| x.asset_id)
            .filter(|id| !used_ids.contains(id))
            .unwrap_or_else(|| AssetId::for_original(volume, &files[orig].key));
        used_ids.insert(asset_id);
        claimed.extend(member_files.iter().copied());
        discovered.push(Discovered {
            asset_id,
            xmp,
            sidecar: si,
            members: g
                .members
                .iter()
                .map(|m| (rest[m.index], m.role, m.segment.filter(|p| *p > 0)))
                .collect(),
            media_kind: Some(g.media_kind()),
            probed: probe_report
                .as_ref()
                .and_then(|r| r.assets.get(gi).cloned()),
            group: Some(gi),
            derived: derived.get(&g.original()).cloned(),
        });
    }

    // Sequences: from Keepsake sidecars, then from probing.
    let mut sequences: BTreeMap<SequenceId, (SequenceKind, Vec<(u32, AssetId)>)> = BTreeMap::new();
    for d in &discovered {
        if d.probed.is_some() && d.xmp.as_ref().is_none_or(|x| x.asset_id.is_none()) {
            continue; // probed assets take their sequence from the probe below
        }
        if let Some(s) = d.xmp.as_ref().and_then(|x| x.sequence) {
            sequences
                .entry(s.id)
                .or_insert_with(|| (s.kind, Vec::new()))
                .1
                .push((s.position, d.asset_id));
        }
    }
    if let Some(r) = &probe_report {
        for s in &r.sequences {
            let ids: Vec<AssetId> = s
                .members
                .iter()
                .map(|gi| discovered[first_new + gi].asset_id)
                .collect();
            let Some(first) = s.members.first() else {
                continue;
            };
            let first_key = &files[rest[grouped.groups[*first].original()]].key;
            let id = SequenceId::for_first(volume, first_key);
            let entry = sequences.entry(id).or_insert_with(|| (s.kind, Vec::new()));
            entry.1 = ids
                .into_iter()
                .enumerate()
                .map(|(p, a)| (p as u32, a))
                .collect();
        }
    }

    // Events: newest sidecar wins.
    let mut events: BTreeMap<EventId, (i64, Event)> = BTreeMap::new();
    for d in &discovered {
        if let Some(e) = d.xmp.as_ref().and_then(|x| x.event.clone()) {
            let m = d
                .xmp
                .as_ref()
                .and_then(|x| x.metadata_ms)
                .unwrap_or(i64::MIN);
            match events.get(&e.id) {
                Some((cur, _)) if *cur >= m => {}
                _ => {
                    events.insert(e.id, (m, e));
                }
            }
        }
    }

    // Verify recipe files before the transaction.
    let mut recipes: HashMap<AssetId, Vec<EditRecipe>> = HashMap::new();
    for d in &discovered {
        let Some(x) = &d.xmp else { continue };
        for r in &x.recipes {
            let path = r.rel_path.to_fs_path(&lib.recipes_dir());
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let hash = Blake3Hash::of(&bytes);
                    if hash != r.content_hash {
                        report.problems.push(format!(
                            "recipe {} changed on disk since it was referenced",
                            r.id
                        ));
                    }
                    recipes.entry(d.asset_id).or_default().push(EditRecipe {
                        id: r.id,
                        asset_id: d.asset_id,
                        kind: r.kind.clone(),
                        schema_version: r.schema_version,
                        rel_path: r.rel_path.clone(),
                        content_hash: hash,
                        created_ms: r.created_ms,
                        updated_ms: r.updated_ms,
                    });
                }
                Err(_) => report.problems.push(format!(
                    "recipe {} referenced by asset {} is missing ({})",
                    r.id,
                    d.asset_id,
                    path.display()
                )),
            }
        }
    }

    report.derived = discovered
        .iter()
        .filter_map(|d| {
            let (source, name) = d.derived.clone()?;
            Some(DerivedAsset {
                asset: d.asset_id,
                source,
                source_name: name,
            })
        })
        .collect();
    tracing::debug!(ms = started.elapsed().as_millis() as u64, "ready to save");
    if let Some(batch) = opts.batch_files {
        let mut b = Batcher {
            volume,
            case,
            mount,
            prober,
            rest_rels: &rest_rels,
            grouped: &grouped,
            found: &found,
            recipes: &recipes,
            before_by_key: HashMap::new(),
            before_by_asset: HashMap::new(),
            frames: Vec::new(),
            probed: 0,
            only: only.as_ref().map(|r| r.key(case)),
        };
        b.run(
            cat,
            rec,
            opts,
            batch.max(1),
            &mut files,
            &mut discovered,
            sequences,
            &events,
            &mut report,
        )?;
        if !opts.edited_folders.is_empty() {
            edited_elsewhere(
                cat,
                mount,
                &files,
                &discovered,
                &opts.edited_folders,
                &mut report,
            );
        }
        inherit_derived(cat, lib, &mut report);
        return Ok(report);
    }

    // 4. Replace the volume's rows.
    opts.report(RebuildProgress::Phase("Saving"));
    let vol = rec.to_volume(Some(mount));
    let mut probed_count = 0u64;
    cat.write(|tx| -> Result<(), LibraryError> {
        tx.files().delete_for_volume(volume)?;
        tx.sidecars().delete_for_volume(volume)?;
        tx.sequences().delete_for_volume(volume)?;
        tx.assets().delete_orphans()?;
        tx.volumes().upsert(&vol)?;
        for (_, e) in events.values() {
            tx.events().upsert(e)?;
        }
        for d in &discovered {
            save_asset(
                tx,
                volume,
                d,
                &files,
                &found,
                &recipes,
                &mut report.problems,
                &mut probed_count,
            )?;
        }
        save_sequences(tx, volume, std::mem::take(&mut sequences))?;
        tx.sequences().delete_small()?;
        tx.events().delete_empty()?;
        tx.tags().prune_unused()?;
        report.sequences = tx
            .sequences()
            .list()?
            .iter()
            .filter(|s| s.volume_id == volume)
            .count() as u64;
        Ok(())
    })?;

    report.assets = discovered.len() as u64;
    report.files_indexed = discovered.iter().map(|d| d.members.len() as u64).sum();
    report.sidecars_used = discovered.iter().filter(|d| d.sidecar.is_some()).count() as u64;
    report.probed = probed_count;
    tracing::info!(
        %volume,
        assets = report.assets,
        files = report.files_indexed,
        probed = report.probed,
        problems = report.problems.len(),
        "rebuilt volume"
    );
    Ok(report)
}

type Sequences = BTreeMap<SequenceId, (SequenceKind, Vec<(u32, AssetId)>)>;

/// Write one asset's rows: the asset (unless the catalog's is newer), its
/// tags and recipes, its files and its sidecar.
#[allow(clippy::too_many_arguments)]
fn save_asset(
    tx: &WriteTx<'_>,
    volume: VolumeId,
    d: &Discovered,
    files: &[Scanned],
    found: &[FoundSidecar],
    recipes: &HashMap<AssetId, Vec<EditRecipe>>,
    problems: &mut Vec<String>,
    probed_count: &mut u64,
) -> Result<(), LibraryError> {
    let orig = d
        .members
        .iter()
        .find(|(_, r, _)| *r == FileRole::Original)
        .map(|(i, _, _)| &files[*i])
        .ok_or_else(|| LibraryError::Invalid("asset without original".into()))?;
    let x = d.xmp.clone().unwrap_or_default();
    let own_sidecar = x.asset_id.is_some();
    let mut asset = Asset {
        id: d.asset_id,
        media_kind: x
            .media_kind
            .or(d.media_kind)
            .unwrap_or_else(|| media_kind_for(orig.rel.file_name())),
        capture: x.capture,
        capture_shift_s: x.capture_shift_s,
        duration_ms: x.duration_ms,
        camera_make: x.camera_make.clone(),
        camera_model: x.camera_model.clone(),
        lens_model: x.lens_model.clone(),
        event_id: x.event.as_ref().map(|e| e.id),
        rating: x.rating.unwrap_or_default(),
        label: x.label.clone(),
        comment: x.comment.clone(),
        created_ms: x.added_ms.or(orig.mtime_ms).unwrap_or(0),
        metadata_ms: x.metadata_ms.unwrap_or(0),
        capture_source: x.capture_source,
        capture_confidence: x.capture_confidence,
        gps: x.gps,
    };
    if !own_sidecar {
        // A foreign (Lightroom/digiKam) date is a fallback only.
        if asset.capture.is_some() && asset.capture_source.is_none() {
            asset.capture_source = Some(CaptureSource::Sidecar);
            asset.capture_confidence = Some(
                if asset.capture.is_some_and(|c| c.utc_offset_min.is_some()) {
                    Confidence::High
                } else {
                    Confidence::Low
                },
            );
        }
        if let Some(p) = &d.probed {
            *probed_count += 1;
            if let Some(c) = &p.capture {
                asset.capture = Some(c.time);
                asset.capture_source = Some(c.source);
                asset.capture_confidence = Some(c.confidence);
            }
            asset.camera_make = p.make.clone().or(asset.camera_make);
            asset.camera_model = p.model.clone().or(asset.camera_model);
            asset.lens_model = p.lens.clone().or(asset.lens_model);
            asset.duration_ms = p.duration_ms.or(asset.duration_ms);
            asset.gps = p.gps.or(asset.gps);
            for prob in &p.problems {
                problems.push(format!("{}: {prob}", orig.rel));
            }
        }
    }
    if let Some(g) = x.gps.filter(|_| x.gps_from_place) {
        crate::geotag::remember(tx, g)?;
    }
    let apply = match tx.assets().get(d.asset_id)? {
        None => {
            tx.assets().insert(&asset)?;
            true
        }
        Some(existing) if asset.metadata_ms > existing.metadata_ms => {
            // A private place's spot is not in the sidecar (ADR-104).
            if let (None, Some(g)) = (asset.gps, existing.gps) {
                if crate::geotag::is_private(tx, g)? {
                    asset.gps = Some(g);
                }
            }
            tx.assets().update(&asset)?;
            true
        }
        Some(_) => false,
    };
    if apply {
        let user: Vec<AssetTag> = x.user_tags.iter().cloned().map(AssetTag::user).collect();
        let ai: Vec<AssetTag> = x
            .ai_tags
            .iter()
            .map(|(p, c)| AssetTag::ai(p.clone(), *c))
            .collect();
        tx.tags()
            .set_for_asset(d.asset_id, TagSource::User, &user)?;
        tx.tags().set_for_asset(d.asset_id, TagSource::Ai, &ai)?;
        tx.ai().set_rejections(d.asset_id, &x.ai_tags_rejected)?;
        tx.ai().set_tag_sources(d.asset_id, &x.ai_tag_sources)?;
        // Named faces and "not this person" (ADR-040). The faces themselves
        // are a cache: the next search of the photo finds them again and
        // keeps these names.
        let now = crate::jobs::now_ms();
        for r in &x.face_regions {
            let person = tx.faces().add_person(&r.name, now)?;
            let (fx, fy, fw, fh) = r.to_box();
            tx.faces()
                .restore_confirmed(d.asset_id, person, fx, fy, fw, fh)?;
        }
        for r in &x.face_rejections {
            let person = tx.faces().add_person(&r.person, now)?;
            let region = crate::xmp::FaceRegion {
                name: r.person.clone(),
                cx: r.cx,
                cy: r.cy,
                w: r.w,
                h: r.h,
            };
            let (fx, fy, fw, fh) = region.to_box();
            tx.faces()
                .restore_rejection(d.asset_id, person, fx, fy, fw, fh)?;
        }
        tx.ai()
            .set_choice(d.asset_id, x.duplicate_choice, x.metadata_ms.unwrap_or(0))?;
        // An edited copy of a RAW keeps saying so (ADR-069).
        if let Some(name) = &x.derived_from {
            if tx.derivations().get(d.asset_id)?.is_none() {
                tx.derivations().put(&Derivation {
                    asset_id: d.asset_id,
                    kind: FROM_RAW.to_owned(),
                    source_name: name.clone(),
                    source_id: None,
                    made_ms: x.metadata_ms.unwrap_or(0),
                })?;
            }
        }
        for old in tx.recipes().for_asset(d.asset_id)? {
            tx.recipes().delete(old.id)?;
        }
        for r in recipes.get(&d.asset_id).into_iter().flatten() {
            tx.recipes().upsert(r)?;
        }
    }
    for (i, role, seg) in &d.members {
        let f = &files[*i];
        let hash = f
            .hash
            .ok_or_else(|| LibraryError::Invalid(format!("{} was not read", f.rel)))?;
        tx.files().insert(
            d.asset_id,
            &NewFile {
                volume_id: volume,
                rel_path: f.rel.clone(),
                role: *role,
                size_bytes: f.size,
                hash,
                xxh3: f.quick,
                mtime_ms: f.mtime_ms,
                segment_index: *seg,
            },
        )?;
    }
    if let Some(si) = d.sidecar {
        let s = &found[si];
        tx.sidecars().upsert(&SidecarRecord {
            asset_id: d.asset_id,
            volume_id: volume,
            location: s.location,
            rel_path: s.rel.clone(),
            blake3: s.blake3,
            mtime_ms: s.mtime_ms,
        })?;
    }
    Ok(())
}

fn save_sequences(
    tx: &WriteTx<'_>,
    volume: VolumeId,
    sequences: Sequences,
) -> Result<(), LibraryError> {
    for (id, (kind, mut members)) in sequences {
        members.sort();
        tx.sequences().upsert(&StillSequence {
            id,
            volume_id: volume,
            kind,
            members: members.into_iter().map(|(_, a)| a).collect(),
        })?;
    }
    Ok(())
}

/// Saving a folder as it is read, a batch at a time (see
/// [`RebuildOptions::batch_files`]).
struct Batcher<'a> {
    volume: VolumeId,
    case: CaseSensitivity,
    mount: &'a Path,
    prober: Option<&'a Prober>,
    rest_rels: &'a [RelPath],
    grouped: &'a Grouping,
    found: &'a [FoundSidecar],
    recipes: &'a HashMap<AssetId, Vec<EditRecipe>>,
    /// Rows an earlier scan saved: file key to row, and asset to its rows.
    before_by_key: HashMap<String, File>,
    before_by_asset: HashMap<AssetId, Vec<FileId>>,
    /// Stills probed in this scan, for sequences (`id`: index in `discovered`).
    frames: Vec<Frame>,
    probed: u64,
    /// The key of the one folder scanned ([`RebuildOptions::only`]): only
    /// files under it can be found gone.
    only: Option<String>,
}

impl Batcher<'_> {
    /// Is the file with key `key` in the part of the volume being scanned?
    fn scanned(&self, key: &str) -> bool {
        self.only.as_deref().is_none_or(|p| {
            key.strip_prefix(p)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
        })
    }
}

impl Batcher<'_> {
    #[allow(clippy::too_many_arguments)]
    fn run(
        &mut self,
        cat: &mut Catalog,
        rec: &VolumeRecord,
        opts: &mut RebuildOptions<'_>,
        batch: usize,
        files: &mut [Scanned],
        discovered: &mut [Discovered],
        mut sequences: Sequences,
        events: &BTreeMap<EventId, (i64, Event)>,
        report: &mut RebuildReport,
    ) -> Result<(), LibraryError> {
        let volume = self.volume;
        let vol = rec.to_volume(Some(self.mount));
        // The folder is in the library from now on, with what an earlier
        // scan saved.
        let (before, sidecars) = cat.write(|tx| -> Result<_, LibraryError> {
            tx.volumes().upsert(&vol)?;
            for (_, e) in events.values() {
                tx.events().upsert(e)?;
            }
            let before = tx.files().for_volume(volume)?;
            let mut sidecars: HashMap<AssetId, Blake3Hash> = HashMap::new();
            for a in before.iter().map(|f| f.asset_id).collect::<HashSet<_>>() {
                if let Some(s) = tx
                    .sidecars()
                    .for_asset(a)?
                    .into_iter()
                    .find(|s| s.volume_id == volume)
                {
                    sidecars.insert(a, s.blake3);
                }
            }
            Ok((before, sidecars))
        })?;
        for f in before {
            self.before_by_asset
                .entry(f.asset_id)
                .or_default()
                .push(f.id);
            self.before_by_key.insert(f.rel_path.key(self.case), f);
        }
        let mut saved_assets = self.before_by_asset.len() as u64;
        let mut saved_files = self.before_by_key.len() as u64;
        opts.report(RebuildProgress::Saved {
            assets: saved_assets,
            files: saved_files,
        });

        // Keys of the files the folder still has, and the assets kept.
        let mut keep: HashSet<String> = HashSet::new();
        let mut kept: Vec<usize> = Vec::new();
        let mut pending: Vec<usize> = Vec::new();
        let mut pending_files = 0usize;
        for di in 0..discovered.len() {
            if opts.cancelled() {
                break;
            }
            if self.unchanged(&discovered[di], files, &sidecars) {
                report.resumed += 1;
                for (i, _, _) in &discovered[di].members {
                    keep.insert(files[*i].key.clone());
                    let shown = files[*i].rel.to_string();
                    opts.report(RebuildProgress::File {
                        path: &shown,
                        bytes: files[*i].size,
                    });
                }
                kept.push(di);
                continue;
            }
            // Read the start and end of its files (the quick hash); the full
            // fingerprint is made later by a background job. A file that
            // cannot be read is left out.
            let mut readable = Vec::new();
            for &(i, role, seg) in &discovered[di].members {
                let f = &mut files[i];
                let full = f.rel.to_fs_path(self.mount);
                let shown = f.rel.to_string();
                match crate::ingest::source::quick_hash(&full) {
                    Ok(q) => {
                        f.quick = Some(q);
                        f.hash = Some(FileHash::pending_for(volume, &f.key, f.size, Some(q)));
                        readable.push((i, role, seg));
                    }
                    Err(e) => report.skipped.push(SkippedPath {
                        path: shown.clone(),
                        reason: format!("cannot read: {e}"),
                    }),
                }
                opts.report(RebuildProgress::File {
                    path: &shown,
                    bytes: f.size,
                });
            }
            if !readable.iter().any(|(_, r, _)| *r == FileRole::Original) {
                continue;
            }
            for (i, _, _) in &readable {
                keep.insert(files[*i].key.clone());
            }
            pending_files += readable.len();
            discovered[di].members = readable;
            pending.push(di);
            kept.push(di);
            if pending_files >= batch {
                let (a, n) = self.save(cat, files, discovered, &pending, report)?;
                saved_assets += a;
                saved_files = saved_files.saturating_add_signed(n);
                opts.report(RebuildProgress::Saved {
                    assets: saved_assets,
                    files: saved_files,
                });
                pending.clear();
                pending_files = 0;
            }
        }
        // What was read is kept, even when stopped.
        if !pending.is_empty() {
            let (a, n) = self.save(cat, files, discovered, &pending, report)?;
            saved_assets += a;
            saved_files = saved_files.saturating_add_signed(n);
            opts.report(RebuildProgress::Saved {
                assets: saved_assets,
                files: saved_files,
            });
        }
        if opts.cancelled() {
            return Err(LibraryError::Cancelled);
        }
        // Files that are in no asset (notes, camera bookkeeping) were not
        // read; count them so the progress reaches the end.
        let in_assets: HashSet<usize> = discovered
            .iter()
            .flat_map(|d| d.members.iter().map(|(i, _, _)| *i))
            .collect();
        for (i, f) in files.iter().enumerate() {
            if !in_assets.contains(&i) && !keep.contains(&f.key) {
                let shown = f.rel.to_string();
                opts.report(RebuildProgress::File {
                    path: &shown,
                    bytes: f.size,
                });
            }
        }

        // Finish: files no longer in the folder, sequences, tidying.
        opts.report(RebuildProgress::Phase("Finishing"));
        for s in sequences::detect(&self.frames) {
            let ids: Vec<AssetId> = s
                .members
                .iter()
                .map(|di| discovered[*di].asset_id)
                .collect();
            let Some(&first) = s.members.first() else {
                continue;
            };
            let Some(first_key) = discovered[first]
                .members
                .iter()
                .find(|(_, r, _)| *r == FileRole::Original)
                .map(|(i, _, _)| &files[*i].key)
            else {
                continue;
            };
            let id = SequenceId::for_first(volume, first_key);
            sequences.insert(
                id,
                (
                    s.kind,
                    ids.into_iter()
                        .enumerate()
                        .map(|(p, a)| (p as u32, a))
                        .collect(),
                ),
            );
        }
        let resumed = report.resumed;
        let case = self.case;
        report.sequences = cat.write(|tx| -> Result<u64, LibraryError> {
            for f in tx.files().for_volume(volume)? {
                let key = f.rel_path.key(case);
                if !keep.contains(&key) && self.scanned(&key) {
                    tx.files().delete(f.id)?;
                }
            }
            tx.assets().delete_orphans()?;
            // Sequences are worked out again unless part of the folder was
            // saved before and not probed now, or only one folder was read.
            if resumed == 0 && self.only.is_none() {
                tx.sequences().delete_for_volume(volume)?;
            }
            save_sequences(tx, volume, sequences)?;
            tx.sequences().delete_small()?;
            tx.events().delete_empty()?;
            tx.tags().prune_unused()?;
            tx.volumes().upsert(&vol)?;
            Ok(tx
                .sequences()
                .list()?
                .iter()
                .filter(|s| s.volume_id == volume)
                .count() as u64)
        })?;
        report.assets = kept.len() as u64;
        report.files_indexed = kept
            .iter()
            .map(|di| discovered[*di].members.len() as u64)
            .sum();
        report.sidecars_used = kept
            .iter()
            .filter(|di| discovered[**di].sidecar.is_some())
            .count() as u64;
        report.probed = self.probed;
        tracing::info!(
            %volume,
            assets = report.assets,
            files = report.files_indexed,
            resumed = report.resumed,
            probed = report.probed,
            problems = report.problems.len(),
            "scanned folder in batches"
        );
        Ok(())
    }

    /// Saved by an earlier scan, and neither its files nor its sidecar have
    /// changed since.
    fn unchanged(
        &self,
        d: &Discovered,
        files: &[Scanned],
        sidecars: &HashMap<AssetId, Blake3Hash>,
    ) -> bool {
        let Some(rows) = self.before_by_asset.get(&d.asset_id) else {
            return false;
        };
        rows.len() == d.members.len()
            && d.members.iter().all(|(i, role, _)| {
                let f = &files[*i];
                self.before_by_key.get(&f.key).is_some_and(|b| {
                    b.asset_id == d.asset_id
                        && b.role == *role
                        && b.size_bytes == f.size
                        && f.mtime_ms.is_some()
                        && b.mtime_ms == f.mtime_ms
                })
            })
            && match d.sidecar {
                Some(si) => sidecars.get(&d.asset_id) == Some(&self.found[si].blake3),
                None => !sidecars.contains_key(&d.asset_id),
            }
    }

    /// Probe and save the assets `idxs` in one transaction. Returns how many
    /// assets the catalog gained, and the change in its file count.
    fn save(
        &mut self,
        cat: &mut Catalog,
        files: &[Scanned],
        discovered: &mut [Discovered],
        idxs: &[usize],
        report: &mut RebuildReport,
    ) -> Result<(u64, i64), LibraryError> {
        if let Some(p) = self.prober {
            let picks: Vec<(usize, usize)> = idxs
                .iter()
                .filter_map(|&di| discovered[di].group.map(|g| (di, g)))
                .collect();
            if !picks.is_empty() {
                let sub = Grouping {
                    groups: picks
                        .iter()
                        .map(|(_, g)| self.grouped.groups[*g].clone())
                        .collect(),
                    ..Default::default()
                };
                let r = p.probe(self.mount, self.rest_rels, &sub);
                for (k, (di, _)) in picks.iter().enumerate() {
                    discovered[*di].probed = r.assets.get(k).cloned();
                }
                for f in r.frames {
                    if let Some((di, _)) = picks.get(f.id) {
                        self.frames.push(Frame { id: *di, ..f });
                    }
                }
            }
        }
        let volume = self.volume;
        let (found, recipes) = (self.found, self.recipes);
        let before_by_key = &self.before_by_key;
        let before_by_asset = &self.before_by_asset;
        let probed = &mut self.probed;
        let problems = &mut report.problems;
        cat.write(|tx| -> Result<(u64, i64), LibraryError> {
            let (mut assets, mut n) = (0u64, 0i64);
            for &di in idxs {
                let d = &discovered[di];
                // Rows an earlier scan saved for this asset or these files.
                let mut stale: HashSet<FileId> = before_by_asset
                    .get(&d.asset_id)
                    .into_iter()
                    .flatten()
                    .copied()
                    .collect();
                for (i, _, _) in &d.members {
                    if let Some(b) = before_by_key.get(&files[*i].key) {
                        stale.insert(b.id);
                    }
                }
                let had = !stale.is_empty();
                n -= stale.len() as i64;
                for id in stale {
                    tx.files().delete(id)?;
                }
                // Read again from scratch, as a first scan would.
                if had && tx.files().for_asset(d.asset_id)?.is_empty() {
                    tx.assets().delete(d.asset_id)?;
                }
                save_asset(tx, volume, d, files, found, recipes, problems, probed)?;
                if !had {
                    assets += 1;
                }
                n += d.members.len() as i64;
            }
            Ok((assets, n))
        })
    }
}

/// Register the folder at `mount` as a volume (or find it again if it was
/// registered before) and index it. Read-only is detected, or forced with
/// `force_read_only`.
///
/// Until the device watcher provides real file-system ids, the canonical mount
/// path is used as the volume's `fs_id`.
pub fn add_volume(
    cat: &mut Catalog,
    lib: &Library,
    label: &str,
    kind: VolumeKind,
    mount: &Path,
    force_read_only: bool,
    prober: Option<&Prober>,
) -> Result<(VolumeRecord, RebuildReport), LibraryError> {
    let mount = std::fs::canonicalize(mount)?;
    if !mount.is_dir() {
        return Err(LibraryError::Invalid(format!(
            "{} is not a folder",
            mount.display()
        )));
    }
    let fs_id = mount.display().to_string();
    let probe = probe_volume(&mount);
    let existing = lib.volumes()?.into_iter().find(|v| v.fs_id == fs_id);
    let rec = VolumeRecord {
        id: existing
            .as_ref()
            .map(|v| v.id)
            .unwrap_or_else(VolumeId::new_random),
        label: label.to_owned(),
        fs_id,
        kind,
        case: probe.case,
        read_only: force_read_only || probe.read_only,
        last_mount: Some(mount.clone()),
    };
    lib.register_volume(&rec)?;
    let report = rebuild_catalog_with(cat, lib, rec.id, &mount, prober)?;
    Ok((rec, report))
}

/// A path for messages: without Windows' verbatim `\\?\` prefix.
fn shown(p: &Path) -> String {
    let s = p.display().to_string();
    match s.strip_prefix(r"\\?\UNC\") {
        Some(rest) => format!(r"\\{rest}"),
        None => s.strip_prefix(r"\\?\").map(str::to_owned).unwrap_or(s),
    }
}

/// The volume already in the library whose folder is or holds `folder`,
/// and the folder's path on it (`None`: the volume's top), so it can be
/// scanned in place ([`rescan_folder`]) where [`add_folder`] would refuse
/// it (edited photos folders, ADR-071). Camera cards are left out; `None`
/// when no volume holds it.
pub fn folder_in_library(
    lib: &Library,
    folder: &Path,
) -> Result<Option<(VolumeId, Option<RelPath>)>, LibraryError> {
    let Ok(folder) = std::fs::canonicalize(folder) else {
        return Ok(None);
    };
    let mounts: Vec<(VolumeId, PathBuf)> = lib
        .volumes()?
        .into_iter()
        .filter(|v| v.kind != VolumeKind::Card)
        .filter_map(|v| {
            let m = v.last_mount?;
            Some((v.id, std::fs::canonicalize(&m).unwrap_or(m)))
        })
        .collect();
    Ok(crate::folder_watch::locate(&mounts, &folder))
}

/// Add a folder of photos and videos that are already on disk, where they
/// are: nothing is copied, moved or changed, and nothing is written into the
/// folder. Its sidecars (ratings, labels, comments) go to the library's
/// mirror tree, and Lightroom or digiKam `.xmp` files already there are read.
///
/// Adding the same folder again scans it again (new, changed and removed
/// files) and keeps its edits. A folder that overlaps one already in the
/// library (inside it, or holding it) is refused, so no file is catalogued
/// twice. A library inside the folder, and the folders in `opts.skip`, are
/// left out. If the scan is stopped or fails, the library is unchanged.
pub fn add_folder(
    cat: &mut Catalog,
    lib: &Library,
    folder: &Path,
    opts: &mut RebuildOptions<'_>,
) -> Result<(VolumeRecord, RebuildReport), LibraryError> {
    let mount = std::fs::canonicalize(folder)
        .map_err(|e| LibraryError::Invalid(format!("{}: {e}", folder.display())))?;
    if !mount.is_dir() {
        return Err(LibraryError::Invalid(format!(
            "{} is not a folder",
            shown(&mount)
        )));
    }
    let lib_root = std::fs::canonicalize(lib.root())?;
    if mount != lib_root && mount.starts_with(&lib_root) {
        return Err(LibraryError::Invalid(format!(
            "{} is inside the library folder; choose a folder of photos instead",
            shown(&mount)
        )));
    }
    let fs_id = mount.display().to_string();
    let records = lib.volumes()?;
    let mut existing: Option<VolumeRecord> = None;
    for v in &records {
        let at = v
            .last_mount
            .as_deref()
            .map(|m| std::fs::canonicalize(m).unwrap_or_else(|_| m.to_path_buf()));
        if v.fs_id == fs_id || at.as_deref() == Some(mount.as_path()) {
            existing = Some(v.clone());
            break;
        }
        let Some(at) = at else { continue };
        if mount.starts_with(&at) {
            return Err(LibraryError::Invalid(format!(
                "{} is inside {} (\"{}\"), which is already in the library",
                shown(&mount),
                shown(&at),
                v.label
            )));
        }
        if at.starts_with(&mount) {
            return Err(LibraryError::Invalid(format!(
                "{} holds {} (\"{}\"), which is already in the library",
                shown(&mount),
                shown(&at),
                v.label
            )));
        }
    }
    if existing
        .as_ref()
        .is_some_and(|v| v.kind == VolumeKind::Card)
    {
        return Err(LibraryError::Invalid(format!(
            "{} is a camera card: import it instead",
            shown(&mount)
        )));
    }
    let rec = match existing {
        // Scanning again keeps the folder's identity and settings.
        Some(v) => VolumeRecord {
            last_mount: Some(mount.clone()),
            ..v
        },
        None => {
            let name = mount
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| shown(&mount));
            let mut label = name.clone();
            let mut n = 2;
            while records.iter().any(|v| v.label == label) {
                label = format!("{name} ({n})");
                n += 1;
            }
            VolumeRecord {
                id: VolumeId::new_random(),
                label,
                fs_id,
                kind: VolumeKind::External,
                case: case_of(&mount),
                // Keepsake never writes into a folder added in place.
                read_only: true,
                last_mount: Some(mount.clone()),
            }
        }
    };
    // Saving as it goes: the folder is in the library from the start, and
    // stays if the scan stops (the next scan carries on).
    if opts.batch_files.is_some() {
        lib.register_volume(&rec)?;
    }
    let report = rebuild_record(cat, lib, &rec, &mount, opts)?;
    lib.register_volume(&rec)?;
    Ok((rec, report))
}

/// Scan again one folder of a volume already in the library, and what is
/// below it (`folder`; `None` for the whole volume), as a batched scan:
/// new and changed files there are read, files gone from there are removed,
/// and the rest of the volume is left as it is.
pub fn rescan_folder(
    cat: &mut Catalog,
    lib: &Library,
    volume: VolumeId,
    folder: Option<&RelPath>,
    opts: &mut RebuildOptions<'_>,
) -> Result<(VolumeRecord, RebuildReport), LibraryError> {
    let rec = lib.volume(volume)?;
    let mount = crate::verify::mount_of(cat, lib, volume)
        .ok_or_else(|| LibraryError::Invalid(format!("\"{}\" is not connected", rec.label)))?;
    if opts.batch_files.is_none() {
        opts.batch_files = Some(BATCH_FILES);
    }
    opts.only = folder.cloned();
    add_folder(cat, lib, &mount, opts)
}

/// Rebuild every registered volume found at its last mount point. Volumes that
/// are not mounted are marked offline and reported as `None`.
pub fn rebuild_library(
    cat: &mut Catalog,
    lib: &Library,
    prober: Option<&Prober>,
) -> Result<Vec<(VolumeRecord, Option<RebuildReport>)>, LibraryError> {
    rebuild_library_opts(
        cat,
        lib,
        &mut RebuildOptions {
            prober,
            ..Default::default()
        },
    )
}

/// [`rebuild_library`] with progress, cancellation and folders to leave out.
pub fn rebuild_library_opts(
    cat: &mut Catalog,
    lib: &Library,
    opts: &mut RebuildOptions<'_>,
) -> Result<Vec<(VolumeRecord, Option<RebuildReport>)>, LibraryError> {
    let mut out = Vec::new();
    // Cards are import sources; their files are not library storage.
    for rec in lib
        .volumes()?
        .into_iter()
        .filter(|v| v.kind != VolumeKind::Card)
    {
        match rec.last_mount.as_deref().filter(|m| m.is_dir()) {
            Some(m) => {
                let report = rebuild_record(cat, lib, &rec, m, opts)?;
                out.push((rec, Some(report)));
            }
            None => {
                let v = rec.to_volume(None);
                cat.write(|tx| -> Result<(), LibraryError> {
                    if tx.volumes().get(v.id)?.is_some() {
                        tx.volumes()
                            .set_mount(v.id, None, crate::catalog::now_ms())?;
                    } else {
                        tx.volumes().upsert(&v)?;
                    }
                    Ok(())
                })?;
                out.push((rec, None));
            }
        }
    }
    Ok(out)
}
