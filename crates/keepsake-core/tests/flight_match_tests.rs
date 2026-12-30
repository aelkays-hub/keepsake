//! Flight matching (ADR-075): the export, the import (dry run, backup,
//! conflicts, importing again) and the review, on a real library with
//! recorded ExifTool answers: always run, also in CI.
//!
//! One more test reads a real Sony `.ARW` with ExifTool. It is ignored by
//! default and needs `KEEPSAKE_CORPUS` and `vendor/exiftool`:
//!
//! ```text
//! cargo test -p keepsake-core --test flight_match_tests -- --include-ignored corpus
//! ```

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use keepsake_core::catalog::{AssetId, Catalog, MatchFilter, TagPath, VolumeKind};
use keepsake_core::flights::exif::{CaptureExif, ExifReader};
use keepsake_core::flights::export::{self, ExportOptions, ExportRow, HEADER};
use keepsake_core::flights::import::{self, COLUMNS};
use keepsake_core::flights::{csv, review, FlightsError};
use keepsake_core::library::Library;
use keepsake_core::metadata::MetadataService;
use keepsake_core::rebuild::add_volume;
use serde_json::{Map, Value};

struct World {
    tmp: tempfile::TempDir,
    lib: Library,
    cat: Catalog,
    media: PathBuf,
}

impl World {
    /// A library with the folder `media` holding `names` (tiny stand-in
    /// files: ExifTool is replaced by [`Recorded`]).
    fn new(names: &[&str]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let media = tmp.path().join("media");
        std::fs::create_dir_all(&media).unwrap();
        for (i, name) in names.iter().enumerate() {
            std::fs::write(media.join(name), format!("not a real photo {i} {name}")).unwrap();
        }
        let lib = Library::create(&tmp.path().join("lib")).unwrap();
        let mut cat = lib.open_catalog().unwrap();
        add_volume(
            &mut cat,
            &lib,
            "Media",
            VolumeKind::External,
            &media,
            true,
            None,
        )
        .unwrap();
        Self {
            tmp,
            lib,
            cat,
            media,
        }
    }

    fn asset(&self, name: &str) -> AssetId {
        let path = std::fs::canonicalize(self.media.join(name)).unwrap();
        self.lib.locate(&self.cat, &path).unwrap().unwrap().asset_id
    }

    /// Set a capture time (UTC seconds) and offset, as a probe would.
    fn taken(&self, id: AssetId, utc_s: i64, offset_min: Option<i64>) {
        let db = rusqlite::Connection::open(self.lib.catalog_path()).unwrap();
        db.execute(
            "UPDATE assets SET capture_ts_ms = ?2, capture_utc_offset_min = ?3,
                               camera_model = 'catalog model' WHERE id = ?1",
            rusqlite::params![id, utc_s * 1000, offset_min],
        )
        .unwrap();
    }

    fn keywords(&mut self, id: AssetId, paths: &[&str]) {
        let tags: Vec<TagPath> = paths
            .iter()
            .map(|p| TagPath::parse_lightroom(p).unwrap())
            .collect();
        MetadataService::new(&self.lib, &mut self.cat)
            .set_user_tags(id, &tags)
            .unwrap();
    }

    fn user_tags(&mut self, id: AssetId) -> Vec<String> {
        let mut t: Vec<String> = MetadataService::new(&self.lib, &mut self.cat)
            .user_tags(id)
            .unwrap()
            .iter()
            .map(TagPath::to_lightroom)
            .collect();
        t.sort();
        t
    }

    fn comment(&mut self, id: AssetId, text: &str) {
        MetadataService::new(&self.lib, &mut self.cat)
            .set_comment(id, Some(text))
            .unwrap();
    }

    fn media_hashes(&self) -> Vec<(String, blake3::Hash)> {
        let mut out: Vec<(String, blake3::Hash)> = std::fs::read_dir(&self.media)
            .unwrap()
            .map(|e| {
                let p = e.unwrap().path();
                (
                    p.file_name().unwrap().to_string_lossy().into_owned(),
                    blake3::hash(&std::fs::read(&p).unwrap()),
                )
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }
}

/// ExifTool's answers, by file name; remembers what was read.
struct Recorded {
    answers: HashMap<String, Map<String, Value>>,
    read: Mutex<Vec<String>>,
}

impl Recorded {
    fn new(answers: &[(&str, &str)]) -> Self {
        Self {
            answers: answers
                .iter()
                .map(|(name, json)| match serde_json::from_str(json).unwrap() {
                    Value::Object(m) => (name.to_string(), m),
                    _ => panic!("not an object"),
                })
                .collect(),
            read: Mutex::new(Vec::new()),
        }
    }
}

impl ExifReader for Recorded {
    fn read(&self, paths: &[&Path]) -> Vec<Option<Map<String, Value>>> {
        paths
            .iter()
            .map(|p| {
                let name = p.file_name().unwrap().to_string_lossy().into_owned();
                self.read.lock().unwrap().push(name.clone());
                self.answers.get(&name).cloned()
            })
            .collect()
    }
}

/// What ExifTool gives for a Sony ILCE-7M3 `.ARW` (values made up).
const ARW: &str = r#"{"DateTimeOriginal":"2019:06:01 14:02:33","SubSecTimeOriginal":"05",
    "OffsetTimeOriginal":"-04:00","Make":"SONY","Model":"ILCE-7M3","SerialNumber":"03712345",
    "LensModel":"FE 100-400mm F4.5-5.6 GM OSS","FocalLength":400.0,
    "GPSLatitude":43.6777,"GPSLongitude":-79.6248}"#;
/// Its JPEG: the camera's, without the serial and focal length.
const JPG: &str = r#"{"Make":"SONY","Model":"ILCE-7M3"}"#;
/// An ILCE-6000 JPEG: no offset, no serial number.
const A6000: &str = r#"{"DateTimeOriginal":"2016:08:20 09:15:00","Make":"SONY",
    "Model":"ILCE-6000","FocalLength":210.0}"#;

/// 2019-06-01 18:02:33 UTC.
const T_2019: i64 = 1_559_412_153;
/// 2009-07-01 00:00:00 UTC.
const T_2009: i64 = 1_246_406_400;
/// 2016-08-20 13:15:00 UTC.
const T_2016: i64 = 1_471_698_900;

fn export_world() -> (World, Recorded) {
    let mut w = World::new(&[
        "DSC01234.JPG",
        "DSC01234.ARW",
        "a6000.JPG",
        "old.JPG",
        "landscape.JPG",
        "undated.JPG",
    ]);
    let pair = w.asset("DSC01234.JPG");
    assert_eq!(
        pair,
        w.asset("DSC01234.ARW"),
        "the RAW and its JPEG are one photo"
    );
    let a6000 = w.asset("a6000.JPG");
    let old = w.asset("old.JPG");
    let landscape = w.asset("landscape.JPG");
    let undated = w.asset("undated.JPG");
    w.taken(pair, T_2019, Some(-240));
    w.taken(a6000, T_2016, Some(-240));
    w.taken(old, T_2009, Some(0));
    w.taken(landscape, T_2019, Some(-240));
    w.keywords(
        pair,
        &[
            "Aircraft|Registration|c-gkkn",
            "Aircraft|Airline|Air Canada",
            "Aircraft|Type|Boeing 787-9",
            "Trip|Toronto",
        ],
    );
    w.comment(pair, "Rotate, \"heavy\" departure");
    w.keywords(a6000, &["Airplane"]);
    w.keywords(old, &["Airplane"]);
    w.keywords(undated, &["Aircraft|Airline|KLM"]);
    w.keywords(landscape, &["Landscape"]);
    let exif = Recorded::new(&[
        ("DSC01234.JPG", JPG),
        ("DSC01234.ARW", ARW),
        ("a6000.JPG", A6000),
        ("landscape.JPG", A6000),
    ]);
    (w, exif)
}

fn build(w: &World, exif: &Recorded, aviation_only: bool) -> Vec<ExportRow> {
    let opts = ExportOptions {
        aviation_only,
        ..Default::default()
    };
    let mut seen = Vec::new();
    let (rows, summary) = export::build(
        &w.cat,
        &w.lib,
        exif,
        &opts,
        &mut |d, t| seen.push((d, t)),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(summary, export::summarise(&rows));
    assert_eq!(seen.last().map(|s| s.0), Some(rows.len() as u64));
    rows
}

#[test]
fn export_reads_the_capture_time_as_the_camera_wrote_it() {
    let (w, exif) = export_world();
    let before = w.media_hashes();
    let rows = build(&w, &exif, true);

    // Aviation only: not the landscape; not 2009; the undated one last.
    let names: Vec<&str> = rows.iter().map(|r| r.file_name.as_str()).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert_eq!(names[2], "undated.JPG");
    assert!(!names.contains(&"old.JPG"));
    assert!(!names.contains(&"landscape.JPG"));

    let a6000 = rows.iter().find(|r| r.file_name == "a6000.JPG").unwrap();
    assert_eq!(a6000.capture_datetime_raw, "2016-08-20 09:15:00");
    assert_eq!(a6000.offset_time_exif, "");
    assert_eq!(a6000.camera_serial, "");
    assert_eq!(a6000.focal_length_mm, "210");

    let pair = rows
        .iter()
        .find(|r| r.photo_id == w.asset("DSC01234.ARW").to_string())
        .unwrap();
    // The JPEG has no date: the RAW's, untouched (no offset applied).
    assert_eq!(pair.capture_datetime_raw, "2019-06-01 14:02:33");
    assert_eq!(pair.subsec, "05");
    assert_eq!(pair.offset_time_exif, "-04:00");
    assert_eq!(pair.camera_make, "SONY");
    assert_eq!(pair.camera_model, "ILCE-7M3");
    assert_eq!(pair.camera_serial, "03712345");
    assert_eq!(pair.lens_model, "FE 100-400mm F4.5-5.6 GM OSS");
    assert_eq!(pair.focal_length_mm, "400");
    assert_eq!(pair.gps_lat, "43.677700");
    assert_eq!(pair.gps_lon, "-79.624800");
    assert_eq!(pair.registration, "C-GKKN", "uppercase");
    assert_eq!(pair.airline_tag, "Air Canada");
    assert_eq!(pair.aircraft_type_tag, "Boeing 787-9");
    assert!(pair.keywords.contains("Aircraft/Registration/c-gkkn"));
    assert!(pair.keywords.contains("|Trip/Toronto") || pair.keywords.starts_with("Trip/Toronto"));
    assert_eq!(pair.caption, "Rotate, \"heavy\" departure");
    assert_eq!(pair.metadata_source, "exif");
    let path = PathBuf::from(&pair.file_path);
    assert!(path.is_absolute() && path.exists(), "{}", pair.file_path);

    // The file the undated photo is has no EXIF answer: blank, noted.
    let undated = &rows[2];
    assert_eq!(undated.capture_datetime_raw, "");
    assert_eq!(undated.metadata_source, "catalog");

    // Everything off: the landscape too.
    let all = build(&w, &exif, false);
    assert_eq!(all.len(), 4);

    // The originals were only read.
    assert_eq!(w.media_hashes(), before);
    let read = exif.read.lock().unwrap();
    assert!(
        read.contains(&"DSC01234.ARW".to_owned()),
        "the RAW filled the gaps"
    );
}

#[test]
fn an_offline_drive_gives_the_catalog_s_camera_time() {
    let (w, exif) = export_world();
    // The drive is unplugged: its folder is not there.
    let db = rusqlite::Connection::open(w.lib.catalog_path()).unwrap();
    db.execute("UPDATE volumes SET online = 0", []).unwrap();
    drop(db);
    std::fs::rename(&w.media, w.tmp.path().join("unplugged")).unwrap();
    let rows = build(&w, &exif, true);
    let pair = rows
        .iter()
        .find(|r| r.camera_model == "catalog model")
        .unwrap();
    assert_eq!(pair.file_path, "");
    assert_eq!(pair.metadata_source, "catalog");
    // 18:02:33 UTC at -04:00: the camera read 14:02:33.
    assert!(rows
        .iter()
        .any(|r| r.capture_datetime_raw == "2019-06-01 14:02:33"));
    assert!(
        exif.read.lock().unwrap().is_empty(),
        "nothing could be read"
    );
}

#[test]
fn export_csv_round_trips_with_its_summary() {
    let (w, exif) = export_world();
    let rows = build(&w, &exif, true);
    let out = w.tmp.path().join(export::default_file_name(
        chrono::NaiveDate::from_ymd_opt(2026, 12, 13).unwrap(),
    ));
    assert!(out.ends_with("keepsake_flight_export_20261213.csv"));
    export::write_csv(&rows, &out).unwrap();
    let text = std::fs::read_to_string(&out).unwrap();
    let back = csv::parse(&text).unwrap();
    assert_eq!(back[0].fields, HEADER);
    assert_eq!(back.len(), rows.len() + 1);
    for (rec, row) in back[1..].iter().zip(&rows) {
        assert_eq!(rec.fields, row.fields());
    }

    let s = export::summarise(&rows);
    assert_eq!(s.rows, 3);
    assert_eq!(s.with_registration, 1);
    assert_eq!(s.missing_capture_time, 1);
    assert_eq!(s.first_date.as_deref(), Some("2016-08-20"));
    assert_eq!(s.last_date.as_deref(), Some("2019-06-01"));
    assert!(s
        .by_camera
        .contains(&("SONY ILCE-7M3 #03712345".to_owned(), 1)));
    assert!(s.by_camera.contains(&("SONY ILCE-6000".to_owned(), 1)));
}

// ── Import ──────────────────────────────────────────────────────────────

fn import_world() -> (World, AssetId, AssetId, AssetId) {
    let mut w = World::new(&["mine.JPG", "free.JPG", "other.JPG"]);
    let mine = w.asset("mine.JPG");
    let free = w.asset("free.JPG");
    let other = w.asset("other.JPG");
    w.keywords(mine, &["Aircraft|Registration|C-GKKN"]);
    w.comment(mine, "my caption");
    (w, mine, free, other)
}

fn csv_of(rows: &[[&str; 15]]) -> Vec<u8> {
    let mut text = String::new();
    csv::push_record(&mut text, &COLUMNS);
    for r in rows {
        csv::push_record(&mut text, r);
    }
    text.into_bytes()
}

const CANDIDATES: &str = r#"[{"registration":"C-FRSA","flight_number":"AC870","origin_icao":"CYUL","destination_icao":"LFPG","event":"departure","confidence":0.55},{"registration":"C-FRSB","flight_number":"AC872","origin_icao":"CYUL","destination_icao":"LFPG","confidence":0.35}]"#;

fn first_file(_w: &World, mine: AssetId, free: AssetId, other: AssetId) -> Vec<u8> {
    let (m, f, o) = (mine.to_string(), free.to_string(), other.to_string());
    csv_of(&[
        // Says C-GKKM where the user entered C-GKKN.
        [
            &m,
            "confirmed",
            "C-GKKM",
            "AC856",
            "ACA856",
            "Air Canada",
            "B789",
            "CYYZ",
            "LFPG",
            "departure",
            "2019-06-01T18:02:33Z",
            "-3",
            "0.9",
            "",
            "",
        ],
        [
            &f,
            "candidate",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "0",
            "0.4",
            CANDIDATES,
            "two",
        ],
        [
            &o,
            "confirmed",
            "C-FTJP",
            "AC101",
            "",
            "Air Canada",
            "A320",
            "CYYZ",
            "CYVR",
            "overflight",
            "2019-06-01T18:10:00Z",
            "0",
            "0.95",
            "",
            "",
        ],
        [
            "9a9a9a9a-0000-4000-8000-000000000001",
            "none",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
            "",
        ],
        [
            "bad-id", "none", "", "", "", "", "", "", "", "", "", "", "", "", "",
        ],
    ])
}

fn backup(lib: &Library, name: &str) -> PathBuf {
    lib.root().join("backups").join(name)
}

#[test]
fn the_dry_run_writes_nothing_and_counts_everything() {
    let (w, mine, free, other) = import_world();
    let bytes = first_file(&w, mine, free, other);
    let p = import::preview(&w.cat, &bytes).unwrap();
    assert_eq!(p.rows_in_file, 5);
    assert_eq!(p.to_write, 3);
    assert_eq!(p.by_status.get("confirmed"), Some(&2));
    assert_eq!(p.by_status.get("candidate"), Some(&1));
    assert_eq!(p.new, 3);
    assert_eq!(p.unknown_ids, ["9a9a9a9a-0000-4000-8000-000000000001"]);
    assert_eq!(p.problems.len(), 1, "{:?}", p.problems);
    assert_eq!(p.conflicts.len(), 1);
    assert_eq!(p.conflicts[0].asset_id, mine);
    assert_eq!(
        p.conflicts[0].why,
        "you tagged registration C-GKKN, the match says C-GKKM"
    );
    assert_eq!(p.conflicts[0].file_name.as_deref(), Some("mine.JPG"));
    let none = w
        .cat
        .read(|tx| tx.flight_match().list(&MatchFilter::default()))
        .unwrap();
    assert!(none.is_empty(), "a dry run writes nothing");
    assert!(!w.lib.root().join("backups").exists());
}

#[test]
fn importing_backs_up_first_and_never_touches_the_user_s_entries() {
    let (mut w, mine, free, other) = import_world();
    let bytes = first_file(&w, mine, free, other);
    let p = import::preview(&w.cat, &bytes).unwrap();
    let to = backup(&w.lib, "first.db");
    let done = import::apply(&mut w.cat, &bytes, "matches.csv", &p.file_blake3, &to).unwrap();
    assert_eq!(done.preview, p);

    // The copy is a whole catalog, from before the import.
    let copy = rusqlite::Connection::open(&to).unwrap();
    let n: i64 = copy
        .query_row("SELECT count(*) FROM flight_matches", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
    let assets: i64 = copy
        .query_row("SELECT count(*) FROM assets", [], |r| r.get(0))
        .unwrap();
    assert_eq!(assets, 3);

    let get = |w: &World, id| w.cat.read(|tx| tx.flight_match().get(id)).unwrap().unwrap();
    let m = get(&w, mine);
    assert_eq!(m.fields.registration.as_deref(), Some("C-GKKM"));
    assert!(m.conflict.is_some());
    assert_eq!(m.review, "pending", "a conflict waits for review");
    assert!(m.confirmed.is_empty());
    let o = get(&w, other);
    assert_eq!(o.review, "accepted", "confirmed without conflict");
    assert_eq!(o.confirmed.flight_number.as_deref(), Some("AC101"));
    assert_eq!(o.camera_offset_applied_minutes, Some(0.0));

    // The user's keyword and comment are as they were.
    assert_eq!(w.user_tags(mine), ["Aircraft|Registration|C-GKKN"]);
    let a = w.cat.read(|tx| tx.assets().get(mine)).unwrap().unwrap();
    assert_eq!(a.comment.as_deref(), Some("my caption"));

    // A file other than the one previewed is refused.
    let mut changed = bytes.clone();
    changed.extend_from_slice(b"\r\n");
    let e = import::apply(
        &mut w.cat,
        &changed,
        "x.csv",
        &p.file_blake3,
        &backup(&w.lib, "x.db"),
    );
    assert!(matches!(e, Err(FlightsError::Changed)));
}

#[test]
fn importing_again_replaces_only_the_photos_in_the_file() {
    let (mut w, mine, free, other) = import_world();
    let bytes = first_file(&w, mine, free, other);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "a.csv",
        &p.file_blake3,
        &backup(&w.lib, "1.db"),
    )
    .unwrap();
    review::accept(&mut w.cat, free, Some(1)).unwrap();
    let get = |w: &World, id| w.cat.read(|tx| tx.flight_match().get(id)).unwrap().unwrap();
    let before_mine = get(&w, mine);

    // The same file again: nothing changes, the review is kept.
    let p2 = import::preview(&w.cat, &bytes).unwrap();
    assert_eq!((p2.new, p2.changed, p2.unchanged), (0, 0, 3));
    import::apply(
        &mut w.cat,
        &bytes,
        "a.csv",
        &p2.file_blake3,
        &backup(&w.lib, "2.db"),
    )
    .unwrap();
    let f = get(&w, free);
    assert_eq!(f.review, "accepted");
    assert_eq!(f.accepted_index, Some(1));
    assert_eq!(f.confirmed.flight_number.as_deref(), Some("AC872"));
    let mut again = get(&w, mine);
    again.import_id = before_mine.import_id;
    again.imported_ms = before_mine.imported_ms;
    assert_eq!(again, before_mine);

    // An updated file with only the free photo, now likely.
    let updated = csv_of(&[[
        &free.to_string(),
        "likely",
        "C-FRSA",
        "AC870",
        "",
        "Air Canada",
        "B77W",
        "CYUL",
        "LFPG",
        "departure",
        "2019-06-01T18:30:00Z",
        "2",
        "0.7",
        CANDIDATES,
        "",
    ]]);
    let p3 = import::preview(&w.cat, &updated).unwrap();
    assert_eq!((p3.new, p3.changed, p3.unchanged), (0, 1, 0));
    import::apply(
        &mut w.cat,
        &updated,
        "b.csv",
        &p3.file_blake3,
        &backup(&w.lib, "3.db"),
    )
    .unwrap();
    let f = get(&w, free);
    assert_eq!(f.match_status, "likely");
    assert_eq!(f.review, "pending", "a changed row is reviewed again");
    assert_eq!(f.camera_offset_applied_minutes, Some(2.0));
    // The others are as they were.
    assert_eq!(
        get(&w, other).fields.flight_number.as_deref(),
        Some("AC101")
    );
    assert_eq!(get(&w, mine).fields.registration.as_deref(), Some("C-GKKM"));
    let counts = w.cat.read(|tx| tx.flight_match().counts()).unwrap();
    assert_eq!(counts.conflicts, 1);
}

// ── Review ──────────────────────────────────────────────────────────────

#[test]
fn review_accepts_one_candidate_or_rejects_them_all() {
    let (mut w, mine, free, other) = import_world();
    let bytes = first_file(&w, mine, free, other);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "a.csv",
        &p.file_blake3,
        &backup(&w.lib, "1.db"),
    )
    .unwrap();

    let waiting = w
        .cat
        .read(|tx| {
            tx.flight_match().list(&MatchFilter {
                statuses: vec!["likely".into(), "candidate".into()],
                reviews: vec!["pending".into()],
                conflicts_only: false,
            })
        })
        .unwrap();
    assert_eq!(waiting.len(), 1);
    assert_eq!(review::candidates_of(&waiting[0].m).len(), 2);

    let m = review::accept(&mut w.cat, free, Some(0)).unwrap();
    assert_eq!(m.confirmed.registration.as_deref(), Some("C-FRSA"));
    assert_eq!(m.confirmed.origin_icao.as_deref(), Some("CYUL"));
    assert!(review::accept(&mut w.cat, free, Some(5)).is_err());

    let m = review::reject(&mut w.cat, free).unwrap();
    assert_eq!(m.review, "rejected");
    assert!(m.confirmed.is_empty());
    let m = review::reopen(&mut w.cat, free).unwrap();
    assert_eq!(m.review, "pending");

    // Accepting the conflicting row's own flight keeps the conflict shown.
    let m = review::accept(&mut w.cat, mine, None).unwrap();
    assert!(m.conflict.is_some());
    assert_eq!(w.user_tags(mine), ["Aircraft|Registration|C-GKKN"]);
}

#[test]
fn route_keywords_are_added_without_replacing_the_user_s() {
    let (mut w, mine, free, other) = import_world();
    let bytes = first_file(&w, mine, free, other);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "a.csv",
        &p.file_blake3,
        &backup(&w.lib, "1.db"),
    )
    .unwrap();
    review::accept(&mut w.cat, free, Some(0)).unwrap();
    // The user gave `mine` a route of their own; then accepted the match.
    w.keywords(
        mine,
        &["Aircraft|Registration|C-GKKN", "Aircraft|Flight|AC999"],
    );
    review::accept(&mut w.cat, mine, None).unwrap();

    let r = review::add_route_keywords(&mut w.cat, &w.lib.clone(), None).unwrap();
    assert_eq!(r.added, 2, "{r:?}");
    assert_eq!(r.other_route, vec![mine]);
    let tags = w.user_tags(other);
    assert!(
        tags.contains(&"Aircraft|Flight|AC101".to_owned()),
        "{tags:?}"
    );
    assert!(tags.contains(&"Aircraft|From|YYZ".to_owned()), "{tags:?}");
    assert!(tags.contains(&"Aircraft|To|YVR".to_owned()), "{tags:?}");
    assert_eq!(
        w.user_tags(mine),
        ["Aircraft|Flight|AC999", "Aircraft|Registration|C-GKKN"],
        "the user's route stays"
    );
    // Again: nothing new.
    let r = review::add_route_keywords(&mut w.cat, &w.lib.clone(), None).unwrap();
    assert_eq!((r.added, r.already), (0, 2));

    // The registration came with the route where the photo had none; one
    // is never added over the user's.
    assert!(w
        .user_tags(free)
        .contains(&"Aircraft|Registration|C-FRSA".to_owned()));
    assert!(review::add_registration(&mut w.cat, &w.lib.clone(), free).is_err());
    assert!(review::add_registration(&mut w.cat, &w.lib.clone(), mine).is_err());
    assert_eq!(
        w.user_tags(mine),
        ["Aircraft|Flight|AC999", "Aircraft|Registration|C-GKKN"]
    );
}

#[test]
fn accepting_a_match_that_disagrees_replaces_only_the_keywords_it_disagrees_with() {
    let (mut w, mine, free, other) = import_world();
    let bytes = first_file(&w, mine, free, other);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "a.csv",
        &p.file_blake3,
        &backup(&w.lib, "1.db"),
    )
    .unwrap();
    // `mine`: C-GKKN and a route of its own; the match says C-GKKM, AC856 CYYZ → LFPG.
    w.keywords(
        mine,
        &[
            "Aircraft|Registration|C-GKKN",
            "Aircraft|Flight|AC999",
            "Aircraft|From|YUL",
            "Aircraft|To|YVR",
            "Aircraft|Airline|Air Canada",
            "Trip|Paris",
        ],
    );
    let before = std::fs::read(w.media.join("mine.JPG")).unwrap();

    // What it would change, before anything is written.
    let plan = review::plan_for(&w.cat, mine, None, true).unwrap();
    let names = |v: &[TagPath]| -> Vec<String> {
        let mut v: Vec<String> = v.iter().map(TagPath::to_lightroom).collect();
        v.sort();
        v
    };
    assert_eq!(
        names(&plan.removed),
        [
            "Aircraft|Flight|AC999",
            "Aircraft|From|YUL",
            "Aircraft|Registration|C-GKKN",
            "Aircraft|To|YVR"
        ]
    );
    assert!(names(&plan.added).contains(&"Aircraft|Registration|C-GKKM".to_owned()));
    assert!(names(&plan.added).contains(&"Aircraft|Flight|AC856".to_owned()));
    assert_eq!(w.user_tags(mine).len(), 6, "nothing written yet");

    let (m, done) =
        review::accept_with_keywords(&mut w.cat, &w.lib.clone(), mine, None, true).unwrap();
    assert_eq!(done, plan);
    assert_eq!(m.review, "accepted");
    assert_eq!(m.conflict, None, "it agrees now");
    assert!(m.keywords_added);
    let tags = w.user_tags(mine);
    for k in [
        "Aircraft|Registration|C-GKKM",
        "Aircraft|Flight|AC856",
        "Aircraft|From|YYZ",
        "Aircraft|To|CDG",
        "Aircraft|Airline|Air Canada",
        "Trip|Paris",
    ] {
        assert!(tags.contains(&k.to_owned()), "{k} in {tags:?}");
    }
    for k in [
        "Aircraft|Registration|C-GKKN",
        "Aircraft|Flight|AC999",
        "Aircraft|From|YUL",
    ] {
        assert!(!tags.contains(&k.to_owned()), "{k} gone from {tags:?}");
    }
    let a = w.cat.read(|tx| tx.assets().get(mine)).unwrap().unwrap();
    assert_eq!(a.comment.as_deref(), Some("my caption"));
    assert_eq!(std::fs::read(w.media.join("mine.JPG")).unwrap(), before);

    // A photo with no aircraft keywords: accepting gives it the flight's
    // registration and route keywords.
    let (m, added) =
        review::accept_with_keywords(&mut w.cat, &w.lib.clone(), other, None, false).unwrap();
    assert!(added.removed.is_empty());
    assert!(m.keywords_added);
    let tags = w.user_tags(other);
    for k in [
        "Aircraft|Registration|C-FTJP",
        "Aircraft|Flight|AC101",
        "Aircraft|From|YYZ",
        "Aircraft|To|YVR",
    ] {
        assert!(tags.contains(&k.to_owned()), "{k} in {tags:?}");
    }
    // Accepted again: nothing more to add.
    let again = review::plan_for(&w.cat, other, None, false).unwrap();
    assert!(again.is_empty(), "{again:?}");

    // Accept, keep my keywords: the user's registration and route stay,
    // nothing of the flight's is added over them.
    w.keywords(
        free,
        &["Aircraft|Registration|C-GZZZ", "Aircraft|Flight|AC999"],
    );
    let (_, kept) =
        review::accept_with_keywords(&mut w.cat, &w.lib.clone(), free, Some(0), false).unwrap();
    assert!(kept.is_empty(), "{kept:?}");
    assert_eq!(
        w.user_tags(free),
        ["Aircraft|Flight|AC999", "Aircraft|Registration|C-GZZZ"]
    );
}

// ── Real files ──────────────────────────────────────────────────────────

/// The first `.ARW` under `dir`.
fn find_arw(dir: &Path) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_arw(&p) {
                return Some(f);
            }
        } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("arw")) {
            return Some(p);
        }
    }
    None
}

#[test]
#[ignore = "needs KEEPSAKE_CORPUS and vendor/exiftool"]
fn corpus_arw_exif_is_read_without_changing_the_file() {
    let Ok(corpus) = std::env::var("KEEPSAKE_CORPUS") else {
        eprintln!("KEEPSAKE_CORPUS is not set: skipped");
        return;
    };
    let Some(arw) = find_arw(&PathBuf::from(corpus).join("cards")) else {
        eprintln!("no .ARW in the corpus: skipped");
        return;
    };
    let tools = keepsake_core::probe::ToolPaths::discover();
    let et =
        keepsake_core::probe::ExifTool::start(&tools.exiftool, std::time::Duration::from_secs(60))
            .expect("ExifTool (run scripts/setup)");
    let before = blake3::hash(&std::fs::read(&arw).unwrap());
    let got = ExifReader::read(&et, &[arw.as_path()]);
    let e = CaptureExif::from_json(got[0].as_ref().expect("ExifTool read the ARW"));
    eprintln!("{}: {e:?}", arw.display());
    let dt = e.datetime_raw.expect("DateTimeOriginal");
    assert_eq!(dt.len(), 19);
    assert_eq!(&dt[4..5], "-");
    assert!(e
        .model
        .is_some_and(|m| m.starts_with("ILCE") || m.starts_with("DSC")));
    assert!(e.focal_length_mm.is_some());
    assert_eq!(blake3::hash(&std::fs::read(&arw).unwrap()), before);
}

/// "On the ground at …: arrived … as …": no movement at the photo's time; the
/// row's flight is the one before the photo (the owner, 2026-12-14: "a
/// departure to DXB not an arrival from DXB"). Accepting tags the aircraft,
/// never that flight's route.
#[test]
fn a_match_on_the_ground_tags_the_aircraft_not_the_flight_before() {
    let (mut w, _mine, free, _other) = import_world();
    let f = free.to_string();
    let bytes = csv_of(&[[
        &f,
        "candidate",
        "A6-EUT",
        "",
        "UAE30Y",
        "Emirates",
        "A388",
        "OMDB",
        "CYYZ",
        "arrival",
        "2022-12-04T14:09:29Z",
        "318.5",
        "0.50",
        "",
        "On the ground at Toronto Pearson: arrived 2022-12-04 14:09Z as UAE30Y",
    ]]);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "g.csv",
        &p.file_blake3,
        &backup(&w.lib, "g.db"),
    )
    .unwrap();
    assert!(review::on_the_ground(Some(
        "On the ground at Toronto Pearson: departed 2021-03-15 01:05Z as ETD140"
    )));
    assert!(!review::on_the_ground(None));

    let plan = review::plan_for(&w.cat, free, None, true).unwrap();
    assert_eq!(
        plan.added
            .iter()
            .map(|t| t.to_lightroom())
            .collect::<Vec<_>>(),
        ["Aircraft|Registration|A6-EUT"]
    );
    let (m, done) =
        review::accept_with_keywords(&mut w.cat, &w.lib.clone(), free, None, false).unwrap();
    assert_eq!(done, plan);
    assert!(!m.keywords_added);
    assert_eq!(w.user_tags(free), ["Aircraft|Registration|A6-EUT"]);
    // The bulk button: nothing more (no route for a flight that is not the photo's).
    let r = review::add_route_keywords(&mut w.cat, &w.lib.clone(), None).unwrap();
    assert_eq!((r.added, r.nothing_to_add), (0, 1));
    assert_eq!(w.user_tags(free), ["Aircraft|Registration|A6-EUT"]);
}

/// A row the file marks confirmed but warns about ("photos may be from
/// elsewhere") waits for the user; an airport it calls mis-assigned is no
/// keyword.
#[test]
fn a_confirmed_row_with_a_warning_waits_and_a_bad_airport_is_no_keyword() {
    let (mut w, _mine, free, other) = import_world();
    let (f, o) = (free.to_string(), other.to_string());
    let bytes = csv_of(&[
        [
            &f,
            "confirmed",
            "C-FIUW",
            "AC1921",
            "ACA1921",
            "Air Canada",
            "B38M",
            "CYYZ",
            "KFLL",
            "departure",
            "2019-06-01T18:02:33Z",
            "-3",
            "0.95",
            "",
            "Tagged aircraft this day don't fit a Toronto timeline - photos may be from elsewhere",
        ],
        [
            &o,
            "confirmed",
            "C-FSOI",
            "AC1208",
            "ACA1208",
            "Air Canada",
            "",
            "CYYZ",
            "82FL",
            "departure",
            "2019-06-01T18:02:33Z",
            "-3",
            "0.95",
            "",
            "OpenSky destination '82FL' looks like a mis-assigned small field",
        ],
    ]);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "w.csv",
        &p.file_blake3,
        &backup(&w.lib, "w.db"),
    )
    .unwrap();
    let all = review::list(&w.cat, &Default::default()).unwrap();
    let review_of = |id: AssetId| {
        all.iter()
            .find(|(l, _)| l.m.asset_id == id)
            .map(|(l, _)| l.m.review.clone())
            .unwrap()
    };
    assert_eq!(review_of(free), "pending");
    assert_eq!(review_of(other), "accepted");
    let plan = review::plan_for(&w.cat, other, None, false).unwrap();
    let added: Vec<String> = plan.added.iter().map(|t| t.to_lightroom()).collect();
    assert!(added.contains(&"Aircraft|From|YYZ".to_owned()), "{added:?}");
    assert!(
        !added
            .iter()
            .any(|k| k.contains("82FL") || k.starts_with("Aircraft|To|")),
        "{added:?}"
    );
}

/// A group (the same flight on the same day) is decided at once; each photo
/// gets its own keywords (asked for by the owner, 2026-12-14).
#[test]
fn a_group_is_accepted_rejected_and_reopened_at_once() {
    let (mut w, mine, free, other) = import_world();
    let row = |id: &AssetId| {
        [
            id.to_string(),
            "confirmed".into(),
            "C-GKKM".into(),
            "AC856".into(),
            "ACA856".into(),
            "Air Canada".into(),
            "B789".into(),
            "CYYZ".into(),
            "LFPG".into(),
            "departure".into(),
            "2019-06-01T18:02:33Z".into(),
            "-3".into(),
            "0.5".into(),
            String::new(),
            String::new(),
        ]
    };
    let rows: Vec<[String; 15]> = [mine, free, other].iter().map(row).collect();
    let refs: Vec<[&str; 15]> = rows
        .iter()
        .map(|r| r.each_ref().map(String::as_str))
        .collect();
    let bytes = csv_of(&refs);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "m.csv",
        &p.file_blake3,
        &backup(&w.lib, "m.db"),
    )
    .unwrap();
    let all = [mine, free, other];

    // `mine` says C-GKKN: replacing is asked once for the group.
    let plan = review::plan_many(&w.cat, &all, None, true).unwrap();
    assert_eq!(
        plan.removed
            .iter()
            .map(|t| t.to_lightroom())
            .collect::<Vec<_>>(),
        ["Aircraft|Registration|C-GKKN"]
    );
    let done = review::accept_many(&mut w.cat, &w.lib.clone(), &all, None, false).unwrap();
    assert!(done.removed.is_empty());
    // Keep mine: `mine` keeps C-GKKN; the others get C-GKKM; all get the route.
    assert!(w
        .user_tags(mine)
        .contains(&"Aircraft|Registration|C-GKKN".to_owned()));
    for a in [free, other] {
        let tags = w.user_tags(a);
        assert!(
            tags.contains(&"Aircraft|Registration|C-GKKM".to_owned()),
            "{tags:?}"
        );
        assert!(
            tags.contains(&"Aircraft|Flight|AC856".to_owned()),
            "{tags:?}"
        );
    }
    let reviews = |w: &World| -> Vec<String> {
        let l = review::list(&w.cat, &Default::default()).unwrap();
        all.iter()
            .map(|a| {
                l.iter()
                    .find(|(x, _)| x.m.asset_id == *a)
                    .unwrap()
                    .0
                    .m
                    .review
                    .clone()
            })
            .collect()
    };
    assert_eq!(reviews(&w), ["accepted"; 3]);
    review::reject_many(&mut w.cat, &all).unwrap();
    assert_eq!(reviews(&w), ["rejected"; 3]);
    review::reopen_many(&mut w.cat, &all).unwrap();
    assert_eq!(reviews(&w), ["pending"; 3]);
}

/// The keywords the user settled on are written to every photo of the group:
/// removals only where a photo has them, additions only where it lacks them.
#[test]
fn a_group_is_accepted_with_the_keywords_the_user_edited() {
    let (mut w, mine, free, _other) = import_world();
    let row = |id: &AssetId| {
        [
            id.to_string(),
            "candidate".into(),
            "A6-EUT".into(),
            String::new(),
            "UAE30Y".into(),
            "Emirates".into(),
            "A388".into(),
            "OMDB".into(),
            "CYYZ".into(),
            "arrival".into(),
            "2022-12-04T14:09:29Z".into(),
            "318.5".into(),
            "0.5".into(),
            String::new(),
            "On the ground at Toronto Pearson: arrived 2022-12-04 14:09Z as UAE30Y".into(),
        ]
    };
    let rows: Vec<[String; 15]> = [mine, free].iter().map(row).collect();
    let refs: Vec<[&str; 15]> = rows
        .iter()
        .map(|r| r.each_ref().map(String::as_str))
        .collect();
    let bytes = csv_of(&refs);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "e.csv",
        &p.file_blake3,
        &backup(&w.lib, "e.db"),
    )
    .unwrap();
    let tag = |s: &str| TagPath::parse_lightroom(s).unwrap();
    // The user's own departure: EK242 to DXB, and A6-EUT in place of C-GKKN.
    let add = [
        tag("Aircraft|Registration|A6-EUT"),
        tag("Aircraft|Flight|EK242"),
        tag("Aircraft|To|DXB"),
    ];
    let remove = [tag("Aircraft|Registration|C-GKKN")];
    let done = review::accept_many_with(
        &mut w.cat,
        &w.lib.clone(),
        &[mine, free],
        None,
        &add,
        &remove,
    )
    .unwrap();
    assert_eq!(done.removed, remove);
    assert_eq!(done.added, add);
    for a in [mine, free] {
        let tags = w.user_tags(a);
        assert_eq!(
            tags,
            [
                "Aircraft|Flight|EK242",
                "Aircraft|Registration|A6-EUT",
                "Aircraft|To|DXB"
            ],
            "{tags:?}"
        );
    }
    let l = review::list(&w.cat, &Default::default()).unwrap();
    assert!(l
        .iter()
        .all(|(x, _)| x.m.review == "accepted" && x.m.keywords_added));
    // Again: nothing more to do.
    let again = review::accept_many_with(
        &mut w.cat,
        &w.lib.clone(),
        &[mine, free],
        None,
        &add,
        &remove,
    )
    .unwrap();
    assert!(again.is_empty());
}

/// The Accept box proposes the chosen flight in full: every keyword of it a
/// photo lacks, even when the photo has some route keywords already.
#[test]
fn the_accept_box_proposes_every_keyword_of_the_chosen_flight_a_photo_lacks() {
    let (mut w, mine, free, other) = import_world();
    let bytes = first_file(&w, mine, free, other);
    let p = import::preview(&w.cat, &bytes).unwrap();
    import::apply(
        &mut w.cat,
        &bytes,
        "a.csv",
        &p.file_blake3,
        &backup(&w.lib, "1.db"),
    )
    .unwrap();
    // Tagged with where it left from, but not the flight.
    w.keywords(
        other,
        &["Aircraft|From|YYZ", "Aircraft|From country|Canada"],
    );
    let p = review::proposal_many(&w.cat, &[other], None).unwrap();
    assert!(p.removed.is_empty(), "{p:?}");
    let mut added: Vec<String> = p.added.iter().map(|t| t.to_lightroom()).collect();
    added.sort();
    assert_eq!(
        added,
        [
            "Aircraft|Flight|AC101",
            "Aircraft|Registration|C-FTJP",
            "Aircraft|To country|Canada",
            "Aircraft|To|YVR"
        ]
    );
}

// ── Missing details (ADR-099) ───────────────────────────────────────────

mod missing_details {
    use super::*;
    use keepsake_core::flights::blanks::{self, Outcome};

    fn world() -> (World, [AssetId; 5]) {
        let names = ["full.JPG", "part.JPG", "airline.JPG", "tree.JPG", "reg.JPG"];
        let mut w = World::new(&names);
        let ids = names.map(|n| w.asset(n));
        for (i, id) in ids.iter().enumerate() {
            w.taken(*id, 1_559_412_153 + i as i64 * 60, Some(-240));
        }
        w.keywords(
            ids[0],
            &[
                "Aircraft|Airline|KLM",
                "Aircraft|Flight|KL691",
                "Aircraft|From|AMS",
                "Aircraft|To|YYZ",
            ],
        );
        w.keywords(
            ids[1],
            &[
                "Aircraft|Registration|C-GKKN",
                "Aircraft|Airline|Air Canada",
                "Aircraft|Type|Boeing 787-9",
                "Aircraft|From|YYZ",
                "Trip|Toronto",
            ],
        );
        w.keywords(ids[2], &["Aircraft|Airline|Aeroméxico"]);
        w.keywords(ids[3], &["Trees"]);
        w.keywords(ids[4], &["Aircraft|Registration|PH-BVA"]);
        (w, ids)
    }

    fn export(w: &World, started: bool) -> Vec<csv::Record> {
        let path = w.tmp.path().join("blanks.csv");
        blanks::write(&blanks::scan(&w.cat, started).unwrap(), &path).unwrap();
        csv::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    fn fill(w: &mut World, bytes: &[u8], stop: bool) -> Outcome {
        let hash = blanks::preview(&w.cat, bytes).unwrap().file_blake3;
        let backup = w.tmp.path().join("backups").join(format!("{stop}.db"));
        let _ = std::fs::remove_file(&backup);
        let out = blanks::fill(
            &w.lib,
            &mut w.cat,
            bytes,
            &hash,
            &backup,
            &mut |_, _| {},
            &AtomicBool::new(stop),
        )
        .unwrap();
        assert!(backup.exists() || out == Outcome::default());
        out
    }

    #[test]
    fn photos_with_a_missing_detail_are_exported_with_blanks() {
        let (w, ids) = world();
        let rows = export(&w, false);
        assert_eq!(rows[0].fields, blanks::HEADER);
        // Not the complete one, nor the photo of a tree.
        let got: Vec<&str> = rows[1..].iter().map(|r| r.fields[0].as_str()).collect();
        assert_eq!(got, [1, 2, 4].map(|i: usize| ids[i].to_string()));
        assert_eq!(
            rows[1].fields[1..],
            [
                "part.JPG",
                "2019-06-01 14:03:33",
                "C-GKKN",
                "Boeing 787-9",
                "Air Canada",
                "",
                "YYZ",
                ""
            ]
        );
        assert_eq!(rows[2].fields[5], "Aeroméxico");
        let c = blanks::counts(&blanks::scan(&w.cat, false).unwrap());
        assert_eq!(
            (c.photos, c.airline, c.flight_number, c.from, c.to),
            (3, 1, 3, 2, 3)
        );
        // Only those with part of a flight.
        assert_eq!(export(&w, true).len(), 2);
    }

    #[test]
    fn an_import_fills_the_blanks_and_nothing_else() {
        let (mut w, ids) = world();
        let before = w.media_hashes();
        let text = format!(
            "photo_id,file_name,registration,airline,flight_number,from,to\r\n\
             {},part.JPG,C-GKKN,Lufthansa,ac 856,CYYZ,lhr\r\n\
             {},airline.JPG,,,,not an airport,\r\n\
             {},reg.JPG,,klm,KLM0692,YYZ,AMS\r\n\
             {},again,,,KL1,,\r\n\
             00000000-0000-4000-8000-000000000000,gone,,,KL1,,\r\n\
             ,,,,,,\r\n",
            ids[1], ids[2], ids[4], ids[4]
        );
        let p = blanks::preview(&w.cat, text.as_bytes()).unwrap();
        assert_eq!((p.rows_in_file, p.photos, p.unknown), (5, 2, 1));
        assert_eq!(p.filled, [0, 1, 2, 1, 2]);
        assert_eq!(p.kept.len(), 1, "{:?}", p.kept);
        assert!(p.kept[0].contains("Airline stays Air Canada, not Lufthansa"));
        assert_eq!(p.problems.len(), 2, "{:?}", p.problems);
        assert!(w.user_tags(ids[4]).len() == 1, "a preview writes nothing");

        assert!(fill(&mut w, text.as_bytes(), true).stopped);
        assert_eq!(w.user_tags(ids[4]).len(), 1);
        let out = fill(&mut w, text.as_bytes(), false);
        assert_eq!((out.photos, out.failed.len(), out.stopped), (2, 0, false));
        assert_eq!(
            w.user_tags(ids[1]),
            [
                "Aircraft|Airline|Air Canada",
                "Aircraft|Flight|AC856",
                "Aircraft|From|YYZ",
                "Aircraft|Registration|C-GKKN",
                "Aircraft|To country|United Kingdom",
                "Aircraft|To|LHR",
                "Aircraft|Type|Boeing 787-9",
                "Trip|Toronto",
            ]
        );
        // As the library spells it, and the callsign as a flight number.
        let t = w.user_tags(ids[4]);
        assert!(t.contains(&"Aircraft|Airline|KLM".to_owned()), "{t:?}");
        assert!(t.contains(&"Aircraft|Flight|KL692".to_owned()), "{t:?}");
        assert_eq!(w.user_tags(ids[2]).len(), 1);

        // The same file again: nothing left to do.
        let again = blanks::preview(&w.cat, text.as_bytes()).unwrap();
        assert_eq!((again.photos, again.filled), (0, [0; 5]));
        assert_eq!(fill(&mut w, text.as_bytes(), false), Outcome::default());

        // Only sidecars appear beside the photos.
        let after: Vec<_> = w
            .media_hashes()
            .into_iter()
            .filter(|(n, _)| n.ends_with(".JPG"))
            .collect();
        assert_eq!(before, after);
    }

    #[test]
    fn a_file_saved_by_excel_is_read_and_a_changed_one_refused() {
        let (mut w, ids) = world();
        // Windows text, as Excel saves a plain CSV.
        let mut bytes = format!("Photo_ID,Airline\r\n{},A", ids[4]).into_bytes();
        bytes.extend([
            b'e', b'r', b'o', b'm', 0xe9, b'x', b'i', b'c', b'o', b'\r', b'\n',
        ]);
        assert_eq!(fill(&mut w, &bytes, false).photos, 1);
        assert!(w
            .user_tags(ids[4])
            .contains(&"Aircraft|Airline|Aeroméxico".to_owned()));
        for bad in ["", "photo_id,name\r\n", "airline\r\nKLM\r\n"] {
            assert!(blanks::preview(&w.cat, bad.as_bytes()).is_err(), "{bad}");
        }
        let r = blanks::fill(
            &w.lib,
            &mut w.cat,
            &bytes,
            &[0; 32],
            Path::new("x"),
            &mut |_, _| {},
            &AtomicBool::new(false),
        );
        assert!(matches!(r, Err(FlightsError::Changed)));
    }
}
