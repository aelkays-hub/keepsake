//! Export for flight matching (ADR-075): one CSV row per photo, for a
//! process outside Keepsake to match against historical flight data.
//!
//! The capture columns, camera serial and focal length are read from the
//! original file each time (the RAW companion fills what the JPEG lacks):
//! the catalog keeps the capture time as a UTC instant with an offset that
//! may have been borrowed from a nearby photo, and user time shifts, so it
//! cannot give back what the camera wrote. When the file's drive is
//! offline the catalog's values are used, and the summary says how many.
//! Nothing is written to the catalog or to any media file.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::ai::aircraft::fins::sure_fin;
use crate::ai::aircraft::marks::Candidates;
use crate::catalog::{AssetTag, Catalog, ExportAsset, ExportFile, GpsPoint, TagSource, VolumeId};
use crate::library::Library;
use crate::relpath::RelPath;

use super::exif::{CaptureExif, ExifReader};
use super::{csv, FlightsError};

/// The first capture day exported.
pub const SINCE: &str = "2010-01-01";

/// The columns, in order.
pub const HEADER: [&str; 21] = [
    "photo_id",
    "file_name",
    "file_path",
    "capture_datetime_raw",
    "subsec",
    "offset_time_exif",
    "camera_make",
    "camera_model",
    "camera_serial",
    "lens_model",
    "focal_length_mm",
    "gps_lat",
    "gps_lon",
    "registration",
    "fin_or_fleet_number",
    "airline_tag",
    "aircraft_type_tag",
    "keywords",
    "caption",
    // Not asked for, but needed to read the row right: `exif` (read from
    // the file now), `catalog` (the drive was offline).
    "metadata_source",
    "capture_source_note",
];

/// How many photos one ExifTool request reads.
const BATCH: usize = 40;

/// What to export.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportOptions {
    /// First capture day (`2010-01-01`).
    pub since: String,
    /// Only aircraft photos.
    pub aviation_only: bool,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            since: SINCE.to_owned(),
            aviation_only: true,
        }
    }
}

/// One row, as written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportRow {
    pub photo_id: String,
    pub file_name: String,
    pub file_path: String,
    pub capture_datetime_raw: String,
    pub subsec: String,
    pub offset_time_exif: String,
    pub camera_make: String,
    pub camera_model: String,
    pub camera_serial: String,
    pub lens_model: String,
    pub focal_length_mm: String,
    pub gps_lat: String,
    pub gps_lon: String,
    pub registration: String,
    pub fin_or_fleet_number: String,
    pub airline_tag: String,
    pub aircraft_type_tag: String,
    pub keywords: String,
    pub caption: String,
    /// `exif` or `catalog`.
    pub metadata_source: String,
    /// Why the capture time is blank or not from the file, else blank.
    pub capture_source_note: String,
}

impl ExportRow {
    pub fn fields(&self) -> [&str; 21] {
        [
            &self.photo_id,
            &self.file_name,
            &self.file_path,
            &self.capture_datetime_raw,
            &self.subsec,
            &self.offset_time_exif,
            &self.camera_make,
            &self.camera_model,
            &self.camera_serial,
            &self.lens_model,
            &self.focal_length_mm,
            &self.gps_lat,
            &self.gps_lon,
            &self.registration,
            &self.fin_or_fleet_number,
            &self.airline_tag,
            &self.aircraft_type_tag,
            &self.keywords,
            &self.caption,
            &self.metadata_source,
            &self.capture_source_note,
        ]
    }
}

/// What the export did, shown at the end.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportSummary {
    pub rows: u64,
    pub with_registration: u64,
    pub missing_capture_time: u64,
    /// Rows whose file could not be read (drive offline, or ExifTool
    /// failed): their values are the catalog's.
    pub from_catalog: u64,
    /// First and last capture day exported (`2016-08-20`).
    pub first_date: Option<String>,
    pub last_date: Option<String>,
    /// Rows by camera (`SONY ILCE-7M3 #03712345`), most first.
    pub by_camera: Vec<(String, u64)>,
}

/// The default file name for an export made on `date`
/// (`keepsake_flight_export_20261213.csv`).
pub fn default_file_name(date: chrono::NaiveDate) -> String {
    format!("keepsake_flight_export_{}.csv", date.format("%Y%m%d"))
}

/// What one photo's keywords give the export.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct KeywordColumns {
    pub registration: Vec<String>,
    pub airline: Vec<String>,
    pub aircraft_type: Vec<String>,
    /// Every user keyword, written `A/B/C`.
    pub all: Vec<String>,
}

/// The user's own keywords (typed, imported, or accepted from a reader),
/// not the AI's suggestions.
pub(crate) fn keyword_columns(tags: &[AssetTag]) -> KeywordColumns {
    let mut k = KeywordColumns::default();
    for t in tags.iter().filter(|t| t.source == TagSource::User) {
        k.all.push(t.path.to_digikam());
        let s = t.path.segments();
        if s.len() != 3 || s[0] != crate::ai::aircraft::scan::TAG_PARENT {
            continue;
        }
        let name = s[2].trim();
        let (list, value) = match s[1].as_str() {
            "Registration" => (&mut k.registration, name.to_uppercase()),
            "Airline" => (&mut k.airline, name.to_owned()),
            "Type" => (&mut k.aircraft_type, name.to_owned()),
            _ => continue,
        };
        if !value.is_empty() && !list.contains(&value) {
            list.push(value);
        }
    }
    k
}

/// `2019-06-01 14:02:33`: the camera's clock as the catalog holds it
/// (its instant, less any user shift, at its offset).
pub(crate) fn catalog_datetime(a: &ExportAsset) -> Option<String> {
    let ts = a.capture_ts_ms?;
    let local = ts - a.capture_shift_s * 1000 + a.capture_utc_offset_min.unwrap_or(0) * 60_000;
    chrono::DateTime::from_timestamp_millis(local)
        .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
}

/// Where each volume is mounted right now (asked once per volume).
struct Mounts<'a> {
    cat: &'a Catalog,
    lib: &'a Library,
    known: HashMap<VolumeId, Option<PathBuf>>,
}

impl Mounts<'_> {
    /// The absolute path of `f`, when its drive is mounted.
    fn path(&mut self, f: &ExportFile) -> Option<PathBuf> {
        let (cat, lib) = (self.cat, self.lib);
        let mount = self
            .known
            .entry(f.volume_id)
            .or_insert_with(|| crate::verify::mount_of(cat, lib, f.volume_id))
            .clone()?;
        let rel = RelPath::parse(&f.rel_path).ok()?;
        Some(rel.to_fs_path(&mount))
    }

    /// The first of `files` with `role` whose drive is mounted (else the
    /// first with `role`, with no path).
    fn pick(&mut self, files: &[ExportFile], role: &str) -> (Option<ExportFile>, Option<PathBuf>) {
        let mut first = None;
        for f in files.iter().filter(|f| f.role == role) {
            if let Some(p) = self.path(f) {
                return (Some(f.clone()), Some(p));
            }
            first.get_or_insert_with(|| f.clone());
        }
        (first, None)
    }
}

fn opt(s: Option<String>) -> String {
    s.unwrap_or_default()
}

fn coord(v: Option<f64>) -> String {
    v.map(|v| format!("{v:.6}")).unwrap_or_default()
}

/// One photo, ready to read.
struct Pending {
    asset: ExportAsset,
    original: Option<ExportFile>,
    original_path: Option<PathBuf>,
    raw_path: Option<PathBuf>,
    keywords: KeywordColumns,
    fin: Option<String>,
}

fn row(p: &Pending, exif: Option<CaptureExif>) -> ExportRow {
    let a = &p.asset;
    let from_file = exif.is_some();
    let e = exif.unwrap_or_default();
    let (datetime, note) = match (&e.datetime_raw, from_file) {
        (Some(d), _) => (d.clone(), String::new()),
        (None, true) => (String::new(), "no DateTimeOriginal in the file".to_owned()),
        (None, false) => match catalog_datetime(a) {
            Some(d) => (d, "file offline: catalog time".to_owned()),
            None => (String::new(), "file offline; no capture time".to_owned()),
        },
    };
    let file_name = p
        .original
        .as_ref()
        .map(|f| f.file_name.clone())
        .or_else(|| a.primary_name.clone())
        .unwrap_or_default();
    ExportRow {
        photo_id: a.id.to_string(),
        file_name,
        file_path: p
            .original_path
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default(),
        capture_datetime_raw: datetime,
        subsec: opt(e.subsec),
        offset_time_exif: opt(e.offset),
        camera_make: opt(e.make.or_else(|| a.camera_make.clone())),
        camera_model: opt(e.model.or_else(|| a.camera_model.clone())),
        camera_serial: opt(e.serial),
        lens_model: opt(e.lens.or_else(|| a.lens_model.clone())),
        focal_length_mm: opt(e.focal_length_mm),
        gps_lat: coord(e.gps_lat.or(a.gps_lat)),
        gps_lon: coord(e.gps_lon.or(a.gps_lon)),
        registration: p.keywords.registration.join("|"),
        fin_or_fleet_number: p.fin.clone().unwrap_or_default(),
        airline_tag: p.keywords.airline.join("|"),
        aircraft_type_tag: p.keywords.aircraft_type.join("|"),
        keywords: p.keywords.all.join("|"),
        caption: a.comment.clone().unwrap_or_default(),
        metadata_source: if from_file { "exif" } else { "catalog" }.to_owned(),
        capture_source_note: note,
    }
}

/// Read the EXIF of a batch of photos: each original, then the RAW
/// companion of those still missing something. `None`: neither file could
/// be read.
fn read_batch(exif: &dyn ExifReader, batch: &[Pending]) -> Vec<Option<CaptureExif>> {
    let paths: Vec<&Path> = batch
        .iter()
        .filter_map(|p| p.original_path.as_deref())
        .collect();
    let mut answers = exif.read(&paths).into_iter();
    let mut out: Vec<Option<CaptureExif>> = batch
        .iter()
        .map(|p| {
            p.original_path.as_ref()?;
            answers.next().flatten().map(|m| CaptureExif::from_json(&m))
        })
        .collect();
    let again: Vec<usize> = (0..batch.len())
        .filter(|&i| {
            batch[i].raw_path.is_some() && out[i].as_ref().is_none_or(CaptureExif::incomplete)
        })
        .collect();
    if !again.is_empty() {
        let raw_paths: Vec<&Path> = again
            .iter()
            .filter_map(|&i| batch[i].raw_path.as_deref())
            .collect();
        for (&i, m) in again.iter().zip(exif.read(&raw_paths)) {
            if let Some(m) = m {
                let raw = CaptureExif::from_json(&m);
                out[i] = Some(match out[i].take() {
                    Some(o) => o.or(raw),
                    None => raw,
                });
            }
        }
    }
    out
}

/// The rows to export and their summary. `progress(done, total)` is called
/// after each batch; `cancel` stops between batches.
pub fn build(
    cat: &Catalog,
    lib: &Library,
    exif: &dyn ExifReader,
    opts: &ExportOptions,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<(Vec<ExportRow>, ExportSummary), FlightsError> {
    let assets = cat.read(|tx| {
        let mut all = tx
            .flight_match()
            .export_assets(&opts.since, opts.aviation_only)?;
        // A location given by place name (ADR-103) is not where the camera
        // was: only the camera's own is exported.
        for a in &mut all {
            let gps = a.gps_lat.zip(a.gps_lon).map(|(lat, lon)| GpsPoint {
                lat,
                lon,
                alt_m: None,
            });
            if crate::geotag::camera_only(tx, gps)?.is_none() {
                (a.gps_lat, a.gps_lon) = (None, None);
            }
        }
        Ok::<_, crate::catalog::CatalogError>(all)
    })?;
    let reads = cat.read(|tx| tx.flight_match().accepted_reads())?;
    let total = assets.len() as u64;
    let mut mounts = Mounts {
        cat,
        lib,
        known: HashMap::new(),
    };
    progress(0, total);
    let mut rows = Vec::with_capacity(assets.len());
    let mut assets = assets.into_iter().peekable();
    while assets.peek().is_some() {
        if cancel.load(Ordering::Relaxed) {
            return Err(FlightsError::Cancelled);
        }
        let mut batch = Vec::with_capacity(BATCH);
        for asset in assets.by_ref().take(BATCH) {
            let files = cat.read(|tx| tx.flight_match().export_files(asset.id))?;
            let tags = cat.read(|tx| tx.tags().for_asset(asset.id))?;
            let (original, original_path) = mounts.pick(&files, "original");
            let (_, raw_path) = mounts.pick(&files, "raw_pair");
            let fin = reads.get(&asset.id).and_then(|json| {
                let c: Candidates = serde_json::from_str(json).ok()?;
                sure_fin(&c).map(str::to_owned)
            });
            batch.push(Pending {
                keywords: keyword_columns(&tags),
                asset,
                original,
                original_path,
                raw_path,
                fin,
            });
        }
        for (p, e) in batch.iter().zip(read_batch(exif, &batch)) {
            rows.push(row(p, e));
        }
        progress(rows.len() as u64, total);
    }
    let summary = summarise(&rows);
    Ok((rows, summary))
}

/// The summary of `rows`.
pub fn summarise(rows: &[ExportRow]) -> ExportSummary {
    let mut s = ExportSummary {
        rows: rows.len() as u64,
        ..Default::default()
    };
    let mut cameras: BTreeMap<String, u64> = BTreeMap::new();
    for r in rows {
        if !r.registration.is_empty() {
            s.with_registration += 1;
        }
        if r.metadata_source == "catalog" {
            s.from_catalog += 1;
        }
        if r.capture_datetime_raw.is_empty() {
            s.missing_capture_time += 1;
        } else {
            let day = r.capture_datetime_raw[..10].to_owned();
            if s.first_date.as_ref().is_none_or(|d| &day < d) {
                s.first_date = Some(day.clone());
            }
            if s.last_date.as_ref().is_none_or(|d| &day > d) {
                s.last_date = Some(day);
            }
        }
        let mut camera = [r.camera_make.as_str(), r.camera_model.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        if camera.is_empty() {
            camera = "Unknown camera".to_owned();
        }
        if !r.camera_serial.is_empty() {
            camera = format!("{camera} #{}", r.camera_serial);
        }
        *cameras.entry(camera).or_default() += 1;
    }
    let mut by: Vec<(String, u64)> = cameras.into_iter().collect();
    by.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    s.by_camera = by;
    s
}

/// The CSV text of `rows`, with its header.
pub fn to_csv(rows: &[ExportRow]) -> String {
    let mut out = String::new();
    csv::push_record(&mut out, &HEADER);
    for r in rows {
        csv::push_record(&mut out, &r.fields());
    }
    out
}

/// Write `rows` to `path` (a file beside it first, then renamed, so a
/// half-written export is never left under the chosen name).
pub fn write_csv(rows: &[ExportRow], path: &Path) -> Result<(), FlightsError> {
    write_text(&to_csv(rows), path)
}

pub(crate) fn write_text(text: &str, path: &Path) -> Result<(), FlightsError> {
    let tmp = path.with_extension("csv.part");
    std::fs::write(&tmp, text)?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e.into());
    }
    Ok(())
}
