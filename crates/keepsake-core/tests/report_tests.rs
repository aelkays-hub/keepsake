//! Tools → Report: counts and sizes by date, camera, lens, file type and
//! drive, straight from the catalog.

use std::path::PathBuf;
use std::time::Instant;

use keepsake_core::catalog::{
    Asset, AssetId, Blake3Hash, CaptureTime, Catalog, FileHash, FileRole, LibraryReport, MediaKind,
    NewFile, ReportRow, SearchQuery, Volume, VolumeId, VolumeKind,
};
use keepsake_core::relpath::{CaseSensitivity, RelPath};
use keepsake_core::report;

fn volume(label: &str, online: bool) -> Volume {
    Volume {
        id: VolumeId::new_random(),
        label: label.into(),
        fs_id: format!("fs-{}", uuid::Uuid::new_v4()),
        kind: VolumeKind::External,
        case: CaseSensitivity::Insensitive,
        read_only: false,
        online,
        mount_path: online.then(|| PathBuf::from("/mnt/x")),
        last_seen_ms: None,
    }
}

/// A file whose content (hash) is `content`: copies share it.
fn file(vol: &Volume, rel: &str, role: FileRole, size: u64, content: &str) -> NewFile {
    NewFile {
        volume_id: vol.id,
        rel_path: RelPath::parse(rel).unwrap(),
        role,
        size_bytes: size,
        hash: FileHash::Full(Blake3Hash::of(content.as_bytes())),
        xxh3: Some(1),
        mtime_ms: Some(1),
        segment_index: None,
    }
}

/// `day` is `YYYY-MM-DD` (UTC, offset 0).
fn asset(kind: MediaKind, day: Option<&str>, camera: Option<&str>, lens: Option<&str>) -> Asset {
    let mut a = Asset::new(AssetId::new_random(), kind, 1);
    a.capture = day.map(|d| {
        let dt = chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d")
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap()
            .and_utc();
        CaptureTime {
            utc_ms: dt.timestamp_millis(),
            utc_offset_min: Some(0),
        }
    });
    a.camera_model = camera.map(str::to_owned);
    a.lens_model = lens.map(str::to_owned);
    a
}

fn add(cat: &mut Catalog, a: &Asset, files: &[NewFile]) {
    cat.write(|tx| {
        tx.assets().insert(a)?;
        for f in files {
            tx.files().insert(a.id, f)?;
        }
        Ok::<_, keepsake_core::catalog::CatalogError>(())
    })
    .unwrap();
}

fn setup(vols: &[&Volume]) -> Catalog {
    let mut cat = Catalog::open_in_memory().unwrap();
    for v in vols {
        cat.write(|tx| tx.volumes().upsert(v)).unwrap();
    }
    cat
}

fn report(cat: &Catalog) -> LibraryReport {
    cat.read(|tx| tx.report().library()).unwrap()
}

fn find<'a>(rows: &'a [ReportRow], group: Option<&str>) -> &'a ReportRow {
    rows.iter()
        .find(|r| r.group.as_deref() == group)
        .unwrap_or_else(|| panic!("no group {group:?} in {rows:?}"))
}

/// Photos, videos, files, bytes (date, camera and lens breakdowns).
fn counts(r: &ReportRow) -> (u64, u64, u64, u64) {
    let (p, v) = (r.photos.unwrap(), r.videos.unwrap());
    assert_eq!(r.items, p + v);
    (p, v, r.files, r.bytes)
}

/// Items, files, bytes (file types and drives: no photo/video split).
fn items(r: &ReportRow) -> (u64, u64, u64) {
    assert_eq!((r.photos, r.videos), (None, None));
    (r.items, r.files, r.bytes)
}

#[test]
fn empty_library_reports_zeros() {
    let cat = setup(&[]);
    let r = report(&cat);
    assert_eq!(counts(&r.totals), (0, 0, 0, 0));
    assert!(r.years.is_empty() && r.cameras.is_empty() && r.file_types.is_empty());
    assert!(r.drives.is_empty());
}

#[test]
fn raw_jpeg_pair_is_one_photo_but_both_files_count() {
    let v = volume("Photos", true);
    let mut cat = setup(&[&v]);
    let pair = asset(
        MediaKind::Photo,
        Some("2024-06-01"),
        Some("ILCE-7M4"),
        Some("FE 24-70mm F2.8 GM II"),
    );
    add(
        &mut cat,
        &pair,
        &[
            file(&v, "2024/DSC00001.JPG", FileRole::Original, 100, "jpg1"),
            file(&v, "2024/DSC00001.ARW", FileRole::RawPair, 1_000, "arw1"),
        ],
    );
    let r = report(&cat);
    assert_eq!(counts(&r.totals), (1, 0, 2, 1_100));
    assert_eq!(r.totals.items, 1);
    assert_eq!(counts(find(&r.cameras, Some("ILCE-7M4"))), (1, 0, 2, 1_100));
    assert_eq!(
        counts(find(&r.lenses, Some("FE 24-70mm F2.8 GM II"))),
        (1, 0, 2, 1_100)
    );
    // By type the pair shows under both extensions, each with its own bytes.
    assert_eq!(items(find(&r.file_types, Some("ARW"))), (1, 1, 1_000));
    assert_eq!(items(find(&r.file_types, Some("JPG"))), (1, 1, 100));
    // Bigger groups first.
    assert_eq!(r.file_types.len(), 2);
}

#[test]
fn photos_and_videos_are_counted_apart_by_day_month_and_year() {
    let v = volume("Photos", true);
    let mut cat = setup(&[&v]);
    let cam = Some("ILCE-7M4");
    for (i, (kind, day)) in [
        (MediaKind::Photo, "2023-12-31"),
        (MediaKind::Photo, "2024-06-01"),
        (MediaKind::Video, "2024-06-01"),
        (MediaKind::Photo, "2024-06-15"),
        (MediaKind::Video, "2024-07-02"),
    ]
    .into_iter()
    .enumerate()
    {
        let a = asset(kind, Some(day), cam, None);
        let name = format!(
            "f/{i}.{}",
            if kind == MediaKind::Photo {
                "jpg"
            } else {
                "mp4"
            }
        );
        add(
            &mut cat,
            &a,
            &[file(&v, &name, FileRole::Original, 10, &name)],
        );
    }
    let r = report(&cat);
    assert_eq!(counts(&r.totals), (3, 2, 5, 50));
    let years: Vec<_> = r.years.iter().map(|y| y.label().to_owned()).collect();
    assert_eq!(years, ["2024", "2023"], "newest first");
    assert_eq!(counts(find(&r.years, Some("2024"))), (2, 2, 4, 40));
    assert_eq!(counts(find(&r.months, Some("2024-06"))), (2, 1, 3, 30));
    assert_eq!(counts(find(&r.months, Some("2024-07"))), (0, 1, 1, 10));
    assert_eq!(counts(find(&r.days, Some("2024-06-01"))), (1, 1, 2, 20));
    assert_eq!(r.days.first().unwrap().label(), "2024-07-02");
    assert_eq!(r.days.len(), 4);
    // Lower-case extensions are grouped upper-case.
    assert_eq!(items(find(&r.file_types, Some("MP4"))), (2, 2, 20));
}

#[test]
fn missing_date_camera_lens_and_extension_are_unknown_and_last() {
    let v = volume("Photos", true);
    let mut cat = setup(&[&v]);
    let known = asset(
        MediaKind::Photo,
        Some("2024-01-01"),
        Some("ILCE-7M4"),
        Some("FE 35mm"),
    );
    let unknown = asset(MediaKind::Photo, None, None, Some("  "));
    let other = asset(MediaKind::Photo, None, None, None);
    add(
        &mut cat,
        &known,
        &[file(&v, "a.jpg", FileRole::Original, 5, "a")],
    );
    add(
        &mut cat,
        &unknown,
        &[file(&v, "README", FileRole::Original, 7, "b")],
    );
    add(
        &mut cat,
        &other,
        &[file(&v, "c.jpg", FileRole::Original, 9, "c")],
    );
    let r = report(&cat);
    for rows in [&r.years, &r.months, &r.days, &r.cameras, &r.lenses] {
        let last = rows.last().unwrap();
        assert_eq!(last.group, None, "unknown last in {rows:?}");
        assert_eq!(last.label(), "Unknown");
        assert_eq!(counts(last), (2, 0, 2, 16));
    }
    assert_eq!(r.cameras.len(), 2);
    // A blank lens is unknown too.
    assert_eq!(r.lenses.len(), 2);
    assert_eq!(items(find(&r.file_types, None)), (1, 1, 7));
    assert_eq!(r.file_types.last().unwrap().label(), "Unknown");
}

#[test]
fn unplugged_drives_count_and_backup_copies_count_once() {
    let main = volume("Network photos", true);
    let archive = volume("Archive (unplugged)", false);
    let backup = volume("Backup", false);
    let mut cat = setup(&[&main, &archive, &backup]);
    // Only on the unplugged archive.
    let old = asset(
        MediaKind::Video,
        Some("2019-05-05"),
        Some("FDR-AX700"),
        None,
    );
    add(
        &mut cat,
        &old,
        &[file(&archive, "v.MP4", FileRole::Original, 5_000, "old")],
    );
    // On the main drive and backed up (same content, same hash).
    let pic = asset(MediaKind::Photo, Some("2024-01-01"), Some("ILCE-7M4"), None);
    add(
        &mut cat,
        &pic,
        &[
            file(&main, "p.JPG", FileRole::Original, 300, "pic"),
            file(&backup, "2024/p.JPG", FileRole::Original, 300, "pic"),
        ],
    );
    // Not fingerprinted yet: stand-in keys differ, so both copies count.
    let pending = asset(MediaKind::Photo, Some("2024-01-02"), Some("ILCE-7M4"), None);
    let mut f1 = file(&main, "q.JPG", FileRole::Original, 40, "");
    f1.hash = FileHash::pending_for(main.id, "q.jpg", 40, Some(1));
    add(&mut cat, &pending, &[f1]);

    let r = report(&cat);
    assert_eq!(counts(&r.totals), (2, 1, 3, 5_340));
    assert_eq!(counts(find(&r.years, Some("2019"))), (0, 1, 1, 5_000));
    assert_eq!(counts(find(&r.cameras, Some("ILCE-7M4"))), (2, 0, 2, 340));

    // Drives count every copy, plugged in or not, by name.
    let names: Vec<_> = r.drives.iter().map(|d| d.row.label().to_owned()).collect();
    assert_eq!(names, ["Archive (unplugged)", "Backup", "Network photos"]);
    let d = |name: &str| r.drives.iter().find(|d| d.row.label() == name).unwrap();
    assert!(!d("Archive (unplugged)").online);
    assert_eq!(items(&d("Archive (unplugged)").row), (1, 1, 5_000));
    assert_eq!(items(&d("Backup").row), (1, 1, 300));
    assert_eq!(items(&d("Network photos").row), (2, 2, 340));
}

#[test]
fn csv_has_every_breakdown_with_unknown_groups() {
    let v = volume("Photos, 2024", false);
    let mut cat = setup(&[&v]);
    let a = asset(
        MediaKind::Photo,
        Some("2024-06-01"),
        None,
        Some("FE 24-70mm, F2.8"),
    );
    add(
        &mut cat,
        &a,
        &[file(&v, "x.jpg", FileRole::Original, 2_500_000, "x")],
    );
    let csv = report::to_csv(&report(&cat));
    let lines: Vec<&str> = csv.split("\r\n").filter(|l| !l.is_empty()).collect();
    assert_eq!(lines[0], report::CSV_HEADER);
    assert_eq!(lines[1], "Total,All,1,0,1,1,2500000,2.5 MB");
    for want in [
        "Year,2024,1,0,1,1,2500000,2.5 MB",
        "Month,2024-06,",
        "Day,2024-06-01,",
        "Camera,Unknown,1,0,1,1,",
        "Lens,\"FE 24-70mm, F2.8\",1,",
        "File type,JPG,,,1,1,2500000,2.5 MB",
        "Drive,\"Photos, 2024 (unplugged)\",,,1,1,2500000,2.5 MB",
    ] {
        assert!(
            lines.iter().any(|l| l.starts_with(want)),
            "{want} in\n{csv}"
        );
    }
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("report.csv");
    report::write_csv(&report(&cat), &out).unwrap();
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(&bytes[..3], &[0xEF, 0xBB, 0xBF]);
}

#[test]
fn report_on_a_seeded_library_matches_the_catalog_and_is_quick() {
    let tmp = tempfile::tempdir().unwrap();
    let lib = keepsake_core::library::Library::create(&tmp.path().join("lib")).unwrap();
    let cache = keepsake_core::render::Cache::new(tmp.path().join("cache"));
    keepsake_core::seed::seed(
        &lib,
        &cache,
        &keepsake_core::seed::SeedOptions {
            assets: 5_000,
            distinct: 8,
            offline_share: 0.25,
        },
    )
    .unwrap();
    let cat = lib.open_catalog().unwrap();
    let t = Instant::now();
    let r = report(&cat);
    let took = t.elapsed();
    let assets = cat.read(|tx| tx.assets().count()).unwrap();
    assert_eq!(r.totals.items, assets);
    // Every breakdown adds up to the totals.
    for rows in [&r.years, &r.months, &r.days, &r.cameras, &r.lenses] {
        let sum = |f: fn(&ReportRow) -> u64| rows.iter().map(f).sum::<u64>();
        assert_eq!(sum(|x| x.items), r.totals.items);
        assert_eq!(sum(|x| x.files), r.totals.files);
        assert_eq!(sum(|x| x.bytes), r.totals.bytes);
    }
    assert_eq!(
        r.file_types.iter().map(|x| x.bytes).sum::<u64>(),
        r.totals.bytes
    );
    assert!(
        r.drives.iter().any(|d| !d.online),
        "seed has an unplugged drive"
    );
    assert!(took.as_secs() < 5, "report took {took:?}");
}

#[test]
fn item_totals_follow_fingerprints_and_deletes() {
    let main = volume("Photos", true);
    let backup = volume("Backup", true);
    let mut cat = setup(&[&main, &backup]);
    let a = asset(MediaKind::Photo, Some("2024-01-01"), None, None);
    // Added in place, not read in full yet.
    let mut pending = file(&main, "a.JPG", FileRole::Original, 70, "");
    pending.hash = FileHash::pending_for(main.id, "a.jpg", 70, Some(1));
    add(&mut cat, &a, &[pending]);
    let copy = file(&backup, "2024/a.JPG", FileRole::Original, 70, "real");
    let copy_id = cat.write(|tx| tx.files().insert(a.id, &copy)).unwrap().id;
    // Until the original's fingerprint is known, the two keys differ.
    assert_eq!(counts(&report(&cat).totals), (1, 0, 2, 140));

    let original = cat
        .read(|tx| tx.files().for_volume(main.id))
        .unwrap()
        .remove(0);
    let real = Blake3Hash::of(b"real");
    assert!(cat
        .write(|tx| tx.files().set_fingerprint(original.id, &real))
        .unwrap());
    assert_eq!(counts(&report(&cat).totals), (1, 0, 1, 70));

    cat.write(|tx| tx.files().delete(copy_id)).unwrap();
    assert_eq!(counts(&report(&cat).totals), (1, 0, 1, 70));
    cat.write(|tx| tx.files().delete(original.id)).unwrap();
    assert_eq!(counts(&report(&cat).totals), (1, 0, 0, 0));
}

/// How many items a search finds.
fn found(cat: &Catalog, q: &SearchQuery) -> u64 {
    cat.read(|tx| tx.browse().count(q)).unwrap()
}

/// The search a report row opens (as the UI's `lineQuery` builds it).
fn date_query(group: Option<&str>) -> SearchQuery {
    let Some(g) = group else {
        return SearchQuery {
            undated: true,
            ..Default::default()
        };
    };
    let (from, to) = match g.len() {
        4 => (format!("{g}-01-01"), format!("{g}-12-31")),
        7 => {
            let first = chrono::NaiveDate::parse_from_str(&format!("{g}-01"), "%Y-%m-%d").unwrap();
            let last = first
                .checked_add_months(chrono::Months::new(1))
                .unwrap()
                .pred_opt()
                .unwrap();
            (first.to_string(), last.to_string())
        }
        _ => (g.to_owned(), g.to_owned()),
    };
    SearchQuery {
        from: Some(from),
        to: Some(to),
        ..Default::default()
    }
}

#[test]
fn every_report_row_opens_exactly_its_items() {
    let main = volume("Photos", true);
    let archive = volume("Archive", false);
    let mut cat = setup(&[&main, &archive]);
    // `ILCE-7` is part of `ILCE-7M4`: a row must not show the other's items.
    let a7 = asset(
        MediaKind::Photo,
        Some("2024-02-29"),
        Some("ILCE-7"),
        Some("FE 35mm"),
    );
    add(
        &mut cat,
        &a7,
        &[file(&main, "a.JPG", FileRole::Original, 5, "a")],
    );
    let m4 = asset(
        MediaKind::Photo,
        Some("2024-03-01"),
        Some(" ILCE-7M4 "),
        Some("FE 35mm F1.8"),
    );
    add(
        &mut cat,
        &m4,
        &[
            file(&main, "b.ARW", FileRole::RawPair, 50, "b"),
            file(&main, "b.jpg", FileRole::Original, 5, "b2"),
        ],
    );
    let clip = asset(MediaKind::Video, Some("2023-12-31"), Some("ILCE-7M4"), None);
    add(
        &mut cat,
        &clip,
        &[file(&archive, "c.MP4", FileRole::Original, 500, "c")],
    );
    let odd = asset(MediaKind::Photo, None, None, Some(" "));
    add(
        &mut cat,
        &odd,
        &[file(&main, "README", FileRole::Original, 1, "d")],
    );
    let backed = asset(MediaKind::Photo, Some("2024-02-01"), Some("ILCE-7"), None);
    add(
        &mut cat,
        &backed,
        &[
            file(&main, "e.jpg", FileRole::Original, 5, "e"),
            file(&archive, "2024/e.jpg", FileRole::Original, 5, "e"),
        ],
    );

    let r = report(&cat);
    for rows in [&r.years, &r.months, &r.days] {
        for row in rows {
            let q = date_query(row.group.as_deref());
            assert_eq!(found(&cat, &q), row.items, "{q:?}");
        }
    }
    let exact = |g: &Option<String>| Some(g.clone().unwrap_or_default());
    for row in &r.cameras {
        let q = SearchQuery {
            camera_is: exact(&row.group),
            ..Default::default()
        };
        assert_eq!(found(&cat, &q), row.items, "{q:?}");
    }
    for row in &r.lenses {
        let q = SearchQuery {
            lens_is: exact(&row.group),
            ..Default::default()
        };
        assert_eq!(found(&cat, &q), row.items, "{q:?}");
    }
    for row in &r.file_types {
        let q = SearchQuery {
            file_type: exact(&row.group),
            ..Default::default()
        };
        assert_eq!(found(&cat, &q), row.items, "{q:?}");
    }
    for d in &r.drives {
        let q = SearchQuery {
            volume: Some(d.volume_id),
            ..Default::default()
        };
        assert_eq!(found(&cat, &q), d.row.items, "{q:?}");
    }
    // The rows checked above are the ones that matter here.
    assert_eq!(find(&r.cameras, Some("ILCE-7")).items, 2);
    assert_eq!(find(&r.cameras, Some("ILCE-7M4")).items, 2);
    assert_eq!(find(&r.cameras, None).items, 1);
    assert_eq!(find(&r.months, Some("2024-02")).items, 2);
    assert_eq!(items(find(&r.file_types, Some("JPG"))).0, 3);
    // The filter takes any case and a leading dot, like people type it.
    let q = SearchQuery {
        file_type: Some(".arw".into()),
        ..Default::default()
    };
    assert_eq!(found(&cat, &q), 1);
}

// ---- The aircraft report (ADR-043) ----

use keepsake_core::catalog::{AircraftReport, AircraftRow, AssetTag, TagPath, TagSource};

fn tag(cat: &mut Catalog, a: &Asset, source: TagSource, paths: &[&str]) {
    let tags: Vec<AssetTag> = paths
        .iter()
        .map(|p| AssetTag {
            path: TagPath::new(p.split('|')).unwrap(),
            source,
            confidence: (source == TagSource::Ai).then_some(0.9),
        })
        .collect();
    cat.write(|tx| tx.tags().set_for_asset(a.id, source, &tags))
        .unwrap();
}

fn aircraft(cat: &Catalog) -> AircraftReport {
    cat.read(|tx| tx.aircraft_report().aircraft()).unwrap()
}

fn row<'a>(rows: &'a [AircraftRow], name: &str) -> &'a AircraftRow {
    rows.iter()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("no {name} in {rows:?}"))
}

/// Four aircraft photos: a KLM 747 seen twice (once kept in two folders), a
/// KLM 777, a photo tagged Airplane by AI with nothing named, and a
/// landscape that is not counted.
fn fleet() -> (Catalog, Vec<Asset>) {
    let v = volume("Photos", true);
    let mut cat = setup(&[&v]);
    let mk = |day: &str| asset(MediaKind::Photo, Some(day), Some("ILCE-7M4"), None);
    let a = mk("2019-01-06");
    let a_copy = Asset {
        id: AssetId::new_random(),
        ..a.clone()
    };
    let b = mk("2019-03-01");
    let c = mk("2021-05-05");
    let d = mk("2018-12-31");
    let land = mk("2020-01-01");
    add(
        &mut cat,
        &a,
        &[file(&v, "2019/January/A1.ARW", FileRole::Original, 5, "a")],
    );
    add(
        &mut cat,
        &a_copy,
        &[file(&v, "Edited/A1.jpg", FileRole::Original, 5, "a2")],
    );
    add(
        &mut cat,
        &b,
        &[file(&v, "2019/B1.ARW", FileRole::Original, 5, "b")],
    );
    add(
        &mut cat,
        &c,
        &[file(&v, "2021/C1.ARW", FileRole::Original, 5, "c")],
    );
    add(
        &mut cat,
        &d,
        &[file(&v, "2018/D1.ARW", FileRole::Original, 5, "d")],
    );
    add(
        &mut cat,
        &land,
        &[file(&v, "2020/L1.ARW", FileRole::Original, 5, "l")],
    );
    let klm747 = [
        "Airplane",
        "Aircraft|Airline|KLM",
        "Aircraft|Type|Boeing 747",
        "Aircraft|Registration|PH-BFA",
    ];
    tag(&mut cat, &a, TagSource::User, &klm747);
    tag(&mut cat, &a_copy, TagSource::User, &klm747);
    // Read aircraft's keywords without the Airplane tag still count.
    tag(
        &mut cat,
        &b,
        TagSource::User,
        &[
            "Aircraft|Airline|KLM",
            "Aircraft|Type|Boeing 777-300ER",
            "Aircraft|Registration|PH-BVA",
        ],
    );
    tag(&mut cat, &c, TagSource::Ai, &["Airplane"]);
    tag(
        &mut cat,
        &d,
        TagSource::User,
        &["Aircraft|Airline|KLM", "Aircraft|Registration|PH-BFA"],
    );
    tag(&mut cat, &land, TagSource::Ai, &["Landscape"]);
    (cat, vec![a, a_copy, b, c, d, land])
}

#[test]
fn the_aircraft_report_counts_photos_and_what_is_named_on_them() {
    let (cat, _) = fleet();
    let r = aircraft(&cat);
    let t = &r.totals;
    assert_eq!(
        (t.photos, t.shots),
        (5, 4),
        "the copy in Edited is the same shot"
    );
    assert_eq!(t.with_marks, 4);
    assert_eq!(
        (t.with_airline, t.with_type, t.with_registration),
        (4, 3, 4)
    );
    assert_eq!((t.airlines, t.types, t.registrations), (1, 2, 2));
    assert_eq!(t.waiting_review, 0);

    let klm = row(&r.airlines, "KLM");
    assert_eq!(klm.path, "Aircraft|Airline|KLM");
    assert_eq!((klm.photos, klm.registrations), (4, 2));
    assert_eq!(klm.types, ["Boeing 747", "Boeing 777-300ER"]);
    assert!(klm.airlines.is_empty());
    assert_eq!(klm.first.as_deref(), Some("2018-12-31"));
    assert_eq!(klm.last.as_deref(), Some("2019-03-01"));

    // Most photos first.
    assert_eq!(r.types[0].name, "Boeing 747");
    assert_eq!(r.types[0].airlines, ["KLM"]);
    let bfa = row(&r.registrations, "PH-BFA");
    assert_eq!((bfa.photos, bfa.registrations), (3, 0));
    assert_eq!(
        (bfa.airlines.as_slice(), bfa.types.as_slice()),
        (&["KLM".to_owned()][..], &["Boeing 747".to_owned()][..])
    );

    let years: Vec<_> = r
        .years
        .iter()
        .map(|y| (y.year.as_deref(), y.photos, y.with_marks))
        .collect();
    assert_eq!(
        years,
        [
            (Some("2018"), 1, 1),
            (Some("2019"), 3, 3),
            (Some("2021"), 1, 0)
        ]
    );
}

#[test]
fn every_aircraft_row_opens_exactly_its_photos() {
    let (cat, _) = fleet();
    let r = aircraft(&cat);
    for row in r.airlines.iter().chain(&r.types).chain(&r.registrations) {
        let q = SearchQuery {
            tag: Some(row.path.clone()),
            ..Default::default()
        };
        assert_eq!(found(&cat, &q), row.photos, "{}", row.path);
    }
}

#[test]
fn the_drill_down_goes_from_airline_to_type_to_registration() {
    let (cat, _) = fleet();
    let r = aircraft(&cat);
    let shape = |g: &[keepsake_core::catalog::AircraftGroup]| -> Vec<(Option<String>, u64)> {
        g.iter().map(|x| (x.name.clone(), x.photos)).collect()
    };
    let some = |s: &str| Some(s.to_owned());
    // One airline; its types, most photos first, and last the photo that
    // names no type; their registrations.
    assert_eq!(shape(&r.by_airline), [(some("KLM"), 4)]);
    let klm = &r.by_airline[0];
    assert_eq!(
        shape(&klm.children),
        [
            (some("Boeing 747"), 2),
            (some("Boeing 777-300ER"), 1),
            (None, 1)
        ]
    );
    assert_eq!(shape(&klm.children[0].children), [(some("PH-BFA"), 2)]);
    assert_eq!(shape(&klm.children[1].children), [(some("PH-BVA"), 1)]);
    assert_eq!(
        shape(&klm.children[2].children),
        [(some("PH-BFA"), 1)],
        "PH-BFA once without its type"
    );
    // A step that names every level opens exactly its photos.
    for a in &r.by_airline {
        for t in &a.children {
            for reg in &t.children {
                let (Some(an), Some(tn), Some(rn)) = (&a.name, &t.name, &reg.name) else {
                    continue;
                };
                let q = SearchQuery {
                    tags: vec![
                        format!("Aircraft|Airline|{an}"),
                        format!("Aircraft|Type|{tn}"),
                        format!("Aircraft|Registration|{rn}"),
                    ],
                    ..Default::default()
                };
                assert_eq!(found(&cat, &q), reg.photos, "{an} > {tn} > {rn}");
            }
        }
    }
    let csv = report::aircraft_to_csv(&r);
    let lines: Vec<&str> = csv.split("\r\n").collect();
    assert!(lines.contains(&"Airline > Type > Registration,PH-BFA,2,,KLM,Boeing 747,,,"));
    assert!(lines.contains(&"Airline > Type > Registration,PH-BFA,1,,KLM,,,,"));
}

#[test]
fn reads_waiting_for_review_are_counted_apart() {
    let (mut cat, items) = fleet();
    cat.write(|tx| {
        tx.ai().put_aircraft_read(
            items[3].id,
            r#"{"registrations":[],"airlines":[["KLM",0.9]],"types":[]}"#,
            None,
            true,
            1,
        )
    })
    .unwrap();
    let r = aircraft(&cat);
    assert_eq!(r.totals.waiting_review, 1);
    assert_eq!(r.totals.with_marks, 4);
}

#[test]
fn an_empty_library_has_an_empty_aircraft_report() {
    let cat = setup(&[]);
    assert_eq!(aircraft(&cat), AircraftReport::default());
}

#[test]
fn the_aircraft_csv_has_the_totals_and_every_table() {
    let (cat, _) = fleet();
    let csv = report::aircraft_to_csv(&aircraft(&cat));
    let lines: Vec<&str> = csv.split("\r\n").collect();
    assert_eq!(lines[0], report::AIRCRAFT_CSV_HEADER);
    assert!(lines.contains(&"Total,Aircraft photos,5,,,,,,"));
    assert!(lines.contains(&"Airline,KLM,4,2,,Boeing 747; Boeing 777-300ER,2018-12-31,2019-03-01,"));
    assert!(lines.contains(&"Registration,PH-BFA,3,0,KLM,Boeing 747,2018-12-31,2019-01-06,"));
}

// ---- What is still to fill in (ADR-063) ----

use keepsake_core::catalog::{FLIGHT_KINDS, NO_FLIGHT_FROM};

/// The search the "Nothing named" tile opens (as the UI's `gapQuery`).
fn nothing_named_query() -> SearchQuery {
    SearchQuery {
        aircraft: true,
        without_tags: ["Aircraft|Airline", "Aircraft|Type", "Aircraft|Registration"]
            .map(str::to_owned)
            .to_vec(),
        ..Default::default()
    }
}

/// The search the "Registrations without flight" tile opens.
fn no_flight_query() -> SearchQuery {
    SearchQuery {
        tags: vec!["Aircraft|Registration".into()],
        from: Some(NO_FLIGHT_FROM.into()),
        without_tags: FLIGHT_KINDS.map(|k| format!("Aircraft|{k}")).to_vec(),
        ..Default::default()
    }
}

/// The fleet (all before 2023; one photo tagged Airplane names nothing)
/// and more: registrations from 2023 on with and without flight
/// information, and aircraft photos naming nothing in other ways.
fn fleet_to_fill_in() -> Catalog {
    let (mut cat, _) = fleet();
    let mk = |day: Option<&str>| asset(MediaKind::Photo, day, None, None);
    let mut put = |day: Option<&str>, source: TagSource, paths: &[&str]| {
        let a = mk(day);
        add(&mut cat, &a, &[]);
        tag(&mut cat, &a, source, paths);
    };
    // Registrations from 2023 on with no flight: counted.
    put(
        Some("2023-01-01"),
        TagSource::User,
        &["Aircraft|Registration|PH-BHA"],
    );
    put(
        Some("2025-08-09"),
        TagSource::User,
        &[
            "Airplane",
            "Aircraft|Registration|C-FIVK",
            "Aircraft|Airline|Air Canada",
            "Aircraft|Built|2014",
        ],
    );
    // Not counted: before 2023, undated, with a flight, with only From or
    // only To country, or with no registration.
    put(
        Some("2022-12-31"),
        TagSource::User,
        &["Aircraft|Registration|PH-BHB"],
    );
    put(None, TagSource::User, &["Aircraft|Registration|PH-BHC"]);
    put(
        Some("2024-03-03"),
        TagSource::User,
        &["Aircraft|Registration|PH-BHD", "Aircraft|Flight|KL1234"],
    );
    put(
        Some("2024-03-04"),
        TagSource::User,
        &["Aircraft|Registration|PH-BHE", "Aircraft|From|AMS"],
    );
    put(
        Some("2024-03-05"),
        TagSource::User,
        &["Aircraft|Registration|PH-BHF", "Aircraft|To country|Poland"],
    );
    put(
        Some("2024-03-06"),
        TagSource::User,
        &["Aircraft|Airline|KLM", "Aircraft|Type|Boeing 787"],
    );
    // Aircraft photos naming nothing: only a built year, only a flight, the
    // AI's Airplane tag, a tag below Airplane.
    put(
        Some("2024-04-01"),
        TagSource::User,
        &["Aircraft|Built|1999"],
    );
    put(
        Some("2024-04-02"),
        TagSource::User,
        &["Aircraft|Flight|LO42"],
    );
    put(Some("2024-04-03"), TagSource::Ai, &["Airplane"]);
    put(Some("2024-04-04"), TagSource::User, &["Airplane|Glider"]);
    // Not aircraft photos.
    put(Some("2024-04-05"), TagSource::Ai, &["Landscape"]);
    put(Some("2024-04-06"), TagSource::User, &["Aircraft"]);
    cat
}

#[test]
fn the_aircraft_report_counts_what_is_still_to_fill_in() {
    let (cat, _) = fleet();
    let t = aircraft(&cat).totals;
    assert_eq!((t.nothing_named, t.registration_no_flight), (1, 0));

    let cat = fleet_to_fill_in();
    let t = aircraft(&cat).totals;
    assert_eq!(t.nothing_named, 5, "the fleet's one and four more");
    assert_eq!(t.registration_no_flight, 2);
    assert_eq!(t.nothing_named, t.photos - t.with_marks);
}

#[test]
fn the_fill_in_tiles_open_exactly_their_photos() {
    for cat in [fleet().0, fleet_to_fill_in()] {
        let t = aircraft(&cat).totals;
        assert_eq!(found(&cat, &nothing_named_query()), t.nothing_named);
        assert_eq!(found(&cat, &no_flight_query()), t.registration_no_flight);
        let all = SearchQuery {
            aircraft: true,
            ..Default::default()
        };
        assert_eq!(found(&cat, &all), t.photos, "the aircraft filter");
    }
}

#[test]
fn the_fill_in_tiles_open_in_date_order() {
    let cat = fleet_to_fill_in();
    let days = |q: &SearchQuery| -> Vec<String> {
        let ids = cat.read(|tx| tx.search().query(q)).unwrap();
        ids.iter()
            .map(|id| {
                cat.read(|tx| tx.assets().get(*id))
                    .unwrap()
                    .and_then(|a| a.capture)
                    .and_then(|c| chrono::DateTime::from_timestamp_millis(c.utc_ms))
                    .map(|d| d.format("%Y-%m-%d").to_string())
                    .unwrap_or_default()
            })
            .collect()
    };
    assert_eq!(days(&no_flight_query()), ["2023-01-01", "2025-08-09"]);
    assert_eq!(
        days(&nothing_named_query()),
        [
            "2021-05-05",
            "2024-04-01",
            "2024-04-02",
            "2024-04-03",
            "2024-04-04"
        ]
    );
}

// ---- Ask in plain English (ADR-064) ----

/// What a question finds, by the rules on this computer.
fn asked(cat: &Catalog, question: &str) -> (u64, keepsake_core::ask::Answer) {
    use keepsake_core::ask::{ask, Vocab};
    let v = Vocab::from_catalog(cat).unwrap();
    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
    let a = ask(question, &v, today, None);
    (found(cat, &a.query.search_query()), a)
}

#[test]
fn questions_in_plain_english_find_the_same_photos_as_the_tiles() {
    let cat = fleet_to_fill_in();
    let t = aircraft(&cat).totals;
    let (n, a) = asked(&cat, "Show me aircraft photos with nothing named");
    assert_eq!(n, t.nothing_named, "{}", a.understood);
    assert_eq!(a.note, None);
    let (n, a) = asked(&cat, "registrations from 2023 on without a flight");
    assert_eq!(n, t.registration_no_flight, "{}", a.understood);
    let (n, _) = asked(&cat, "all the planes");
    assert_eq!(n, t.photos);
}

#[test]
fn questions_use_the_librarys_own_names_and_dates() {
    let cat = fleet_to_fill_in();
    let v = keepsake_core::ask::Vocab::from_catalog(&cat).unwrap();
    assert!(v.tags.contains(&"Aircraft|Airline|KLM".to_owned()));
    assert_eq!(v.cameras, ["ILCE-7M4"]);
    // KLM: the fleet's four and one from 2024.
    assert_eq!(asked(&cat, "KLM").0, 5);
    assert_eq!(asked(&cat, "KLM photos from 2019").0, 3);
    assert_eq!(asked(&cat, "KLM between 2018 and 2019").0, 4);
    assert_eq!(asked(&cat, "PH-BFA in January 2019").0, 2);
    assert_eq!(asked(&cat, "KLM without a registration").0, 1);
    assert_eq!(asked(&cat, "to Poland").0, 1);
    // Not understood: searched as words.
    let (n, a) = asked(&cat, "gliders");
    assert_eq!(a.query.text.as_deref(), Some("gliders"));
    assert!(a.note.is_some());
    assert_eq!(n, 0);
}

// ---- The sidebar's tree by aircraft (ADR-053) ----

use keepsake_core::catalog::{AircraftGroup, NameTreeNode};

/// The fleet, and an undated photo naming KLM and two registrations, and
/// one with only a built year (an aircraft keyword, but no name of any
/// kind).
fn fleet_and_more() -> Catalog {
    let (mut cat, _) = fleet();
    let e = asset(MediaKind::Photo, None, None, None);
    let f = asset(MediaKind::Photo, Some("2020-07-04"), None, None);
    add(&mut cat, &e, &[]);
    add(&mut cat, &f, &[]);
    tag(
        &mut cat,
        &e,
        TagSource::User,
        &[
            "Aircraft|Airline|KLM",
            "Aircraft|Registration|PH-BFA",
            "Aircraft|Registration|PH-BVA",
        ],
    );
    tag(&mut cat, &f, TagSource::User, &["Aircraft|Built|2014"]);
    cat
}

/// `(name, photos, [(year, photos, [(month, photos)])])`.
type Shape = Vec<(
    Option<String>,
    u64,
    Vec<(Option<i32>, u64, Vec<(u32, u64)>)>,
)>;

fn shape(t: &[NameTreeNode]) -> Shape {
    t.iter()
        .map(|n| {
            (
                n.name.clone(),
                n.photos,
                n.years
                    .iter()
                    .map(|y| {
                        (
                            y.year,
                            y.photos,
                            y.months.iter().map(|m| (m.month, m.photos)).collect(),
                        )
                    })
                    .collect(),
            )
        })
        .collect()
}

/// Every drill-down line, at every step and named or not, as the sidebar's
/// tree By aircraft opens it (`nameTree.ts`, from `drillRows`): the
/// keywords of the steps named down to it, and none of the kinds unnamed
/// (`Aircraft` alone when nothing is named).
fn assert_drill_opens(cat: &Catalog, groups: &[AircraftGroup], path: &[Option<&str>]) {
    const KINDS: [&str; 3] = ["Airline", "Type", "Registration"];
    for g in groups {
        let mut p = path.to_vec();
        p.push(g.name.as_deref());
        let mut tags: Vec<String> = p
            .iter()
            .zip(KINDS)
            .filter_map(|(n, k)| n.map(|n| format!("Aircraft|{k}|{n}")))
            .collect();
        if tags.is_empty() {
            tags.push("Aircraft".into());
        }
        let without_tags = p
            .iter()
            .zip(KINDS)
            .filter(|(n, _)| n.is_none())
            .map(|(_, k)| format!("Aircraft|{k}"))
            .collect();
        let q = SearchQuery {
            tags,
            without_tags,
            ..Default::default()
        };
        assert_eq!(found(cat, &q), g.photos, "{p:?}");
        assert_drill_opens(cat, &g.children, &p);
    }
}

#[test]
fn every_line_of_the_aircraft_tree_opens_exactly_its_photos() {
    let cat = fleet_and_more();
    let r = aircraft(&cat);
    // An unnamed step is among them: KLM's photo naming no type.
    let klm = &r.by_airline[0];
    assert!(klm.children.iter().any(|t| t.name.is_none()));
    assert_drill_opens(&cat, &r.by_airline, &[]);
}

/// Each node, year and month of `n` finds exactly its photos with `base`
/// (its name's search) and its dates, as the sidebar asks for them.
fn assert_opens(cat: &Catalog, n: &NameTreeNode, base: &SearchQuery) {
    assert_eq!(found(cat, base), n.photos, "{:?}", n.name);
    for y in &n.years {
        let Some(year) = y.year else {
            let q = SearchQuery {
                undated: true,
                ..base.clone()
            };
            assert_eq!(found(cat, &q), y.photos, "{:?} undated", n.name);
            continue;
        };
        let q = SearchQuery {
            from: Some(format!("{year}-01-01")),
            to: Some(format!("{year}-12-31")),
            ..base.clone()
        };
        assert_eq!(found(cat, &q), y.photos, "{:?} {year}", n.name);
        for m in &y.months {
            let g = format!("{year}-{:02}", m.month);
            let d = date_query(Some(&g));
            let q = SearchQuery {
                from: d.from,
                to: d.to,
                ..base.clone()
            };
            assert_eq!(found(cat, &q), m.photos, "{:?} {g}", n.name);
        }
    }
}

// ---- The sidebar's tree by face (ADR-053) ----

use keepsake_core::ai::faces::EMBEDDING_LEN;
use keepsake_core::catalog::{FaceState, NewFace};

fn face_at(x: f32) -> NewFace {
    NewFace {
        x,
        y: 0.1,
        w: 0.2,
        h: 0.3,
        landmarks: [[x + 0.1, 0.2]; 5],
        score: 0.9,
        embedding: vec![1; EMBEDDING_LEN],
        emb_scale: 0.01,
    }
}

/// `n` faces found in `a`'s picture, with no person; their ids.
fn faces(cat: &mut Catalog, a: &Asset, n: usize) -> Vec<i64> {
    let found: Vec<NewFace> = (0..n).map(|i| face_at(0.05 + 0.3 * i as f32)).collect();
    cat.write(|tx| {
        tx.faces().save_scan(a.id, "test", 1024, 768, &found, 1)?;
        Ok::<_, keepsake_core::catalog::CatalogError>(
            tx.faces().for_asset(a.id)?.iter().map(|f| f.id).collect(),
        )
    })
    .unwrap()
}

/// Sara and Tom named (their `People|` keywords, as a confirmed face
/// writes them), faces with no name, only suggested, or "not a face", and
/// the AI's bare `People` label.
fn family() -> Catalog {
    let mut cat = setup(&[]);
    let day = |d: &str| asset(MediaKind::Photo, Some(d), None, None);
    let both = day("2019-01-05"); // Sara, and a face with no name
    let pair = day("2019-03-02"); // Sara and Tom
    let undated = asset(MediaKind::Photo, None, None, None); // Tom
    let stranger = day("2021-06-01"); // a face with no name
    let maybe = day("2021-06-10"); // a face only suggested for Tom
    let not_face = day("2022-02-02"); // "not a face"
    let crowd = day("2023-05-05"); // the AI's People label
    for a in [&both, &pair, &undated, &stranger, &maybe, &not_face, &crowd] {
        add(&mut cat, a, &[]);
    }
    tag(&mut cat, &both, TagSource::User, &["People|Sara"]);
    tag(
        &mut cat,
        &pair,
        TagSource::User,
        &["People|Sara", "People|Tom"],
    );
    tag(&mut cat, &undated, TagSource::User, &["People|Tom"]);
    tag(&mut cat, &crowd, TagSource::Ai, &["People"]);
    let sara = cat.write(|tx| tx.faces().add_person("Sara", 1)).unwrap();
    let tom = cat.write(|tx| tx.faces().add_person("Tom", 1)).unwrap();
    let f = faces(&mut cat, &both, 2);
    cat.write(|tx| {
        tx.faces()
            .set_person(f[0], Some((sara, FaceState::Confirmed)))
    })
    .unwrap();
    faces(&mut cat, &stranger, 1);
    let f = faces(&mut cat, &maybe, 1);
    cat.write(|tx| {
        tx.faces()
            .set_person(f[0], Some((tom, FaceState::Suggested)))
    })
    .unwrap();
    let f = faces(&mut cat, &not_face, 1);
    cat.write(|tx| tx.faces().hide(f[0])).unwrap();
    cat
}

fn face_tree(cat: &Catalog) -> Vec<NameTreeNode> {
    cat.read(|tx| tx.faces().tree()).unwrap()
}

#[test]
fn the_face_tree_goes_by_person_then_year_then_month_with_the_unnamed_last() {
    let cat = family();
    let some = |s: &str| Some(s.to_owned());
    assert_eq!(
        shape(&face_tree(&cat)),
        [
            (some("Sara"), 2, vec![(Some(2019), 2, vec![(1, 1), (3, 1)])]),
            (
                some("Tom"),
                2,
                vec![(Some(2019), 1, vec![(3, 1)]), (None, 1, vec![])]
            ),
            // A photo with a named face and one with no name is in both;
            // a face only suggested has no name yet; "not a face" is none.
            (
                None,
                3,
                vec![(Some(2019), 1, vec![(1, 1)]), (Some(2021), 2, vec![(6, 2)]),]
            ),
        ]
    );
    assert!(face_tree(&setup(&[])).is_empty());
}

#[test]
fn every_face_tree_node_opens_exactly_its_photos() {
    let cat = family();
    let t = face_tree(&cat);
    assert_eq!(t.len(), 3);
    for n in &t {
        // As the sidebar asks for them (`nameTree.ts`).
        let base = match &n.name {
            Some(name) => SearchQuery {
                tags: vec![format!("People|{name}")],
                ..Default::default()
            },
            None => SearchQuery {
                unnamed_faces: true,
                ..Default::default()
            },
        };
        assert_opens(&cat, n, &base);
    }
}

// ---- The sidebar's tree by subject (ADR-091) ----

use keepsake_core::catalog::{SubjectGroup, NOT_SURE, NO_SUBJECT, OWN_KEYWORDS};

fn subject_tree(cat: &Catalog) -> Vec<SubjectGroup> {
    cat.read(|tx| tx.tags().subject_tree()).unwrap()
}

/// AI tags, each with how sure it is.
fn ai_tags(cat: &mut Catalog, a: &Asset, tags: &[(&str, f64)]) {
    let tags: Vec<AssetTag> = tags
        .iter()
        .map(|(p, c)| AssetTag {
            path: TagPath::new([*p]).unwrap(),
            source: TagSource::Ai,
            confidence: Some(*c),
        })
        .collect();
    cat.write(|tx| tx.tags().set_for_asset(a.id, TagSource::Ai, &tags))
        .unwrap();
}

/// Photos of animals and places, and those that have another tree.
fn album() -> Catalog {
    let mut cat = setup(&[]);
    let mut put = |day: Option<&str>, ai: &[(&str, f64)], own: &[&str], with_face: bool| {
        let a = asset(MediaKind::Photo, day, None, None);
        add(&mut cat, &a, &[]);
        ai_tags(&mut cat, &a, ai);
        tag(&mut cat, &a, TagSource::User, own);
        if with_face {
            faces(&mut cat, &a, 1);
        }
    };
    let cat_ = ("Cat", 0.8);
    put(Some("2019-01-05"), &[cat_], &[], false);
    // Two subjects of two groups, and two of one.
    put(
        Some("2019-03-02"),
        &[("Sunset", 0.5), ("Sea", 0.02)],
        &[],
        false,
    );
    put(None, &[cat_, ("Dog", 0.3)], &[], false);
    // The user's own wins over what the AI is sure of, and over a face.
    put(Some("2020-02-02"), &[("Car", 0.9)], &["Bird"], false);
    put(Some("2020-02-03"), &[("People", 0.9)], &["dog|Rex"], true);
    // Only guessed; and a guess at people with no face found.
    put(
        Some("2021-06-01"),
        &[("Car", 0.01), ("Bus", 0.006)],
        &[],
        false,
    );
    put(
        Some("2021-06-02"),
        &[("Portrait", 0.01), ("People", 0.01)],
        &[],
        false,
    );
    // Another keyword of the user's, beside a subject and alone.
    put(Some("2022-01-01"), &[("Lake", 0.6)], &["Trip|Banff"], false);
    put(Some("2022-01-02"), &[], &["Trip"], false);
    // Nothing known.
    put(Some("2023-01-02"), &[], &[], false);
    put(
        Some("2023-01-03"),
        &[],
        &["AI|Fog", "Place|City|Paris"],
        false,
    );
    // Aircraft and people: not here.
    put(
        Some("2024-01-01"),
        &[("Airplane", 0.01), ("Sky", 0.9)],
        &[],
        false,
    );
    put(
        Some("2024-01-02"),
        &[("Sky", 0.9)],
        &["Aircraft|Airline|KLM", "Sunset"],
        false,
    );
    put(Some("2024-01-03"), &[("Party", 0.9)], &[], true);
    put(
        Some("2024-01-04"),
        &[("Party", 0.9), ("People", 0.4)],
        &[],
        false,
    );
    put(
        Some("2024-01-05"),
        &[("Party", 0.9)],
        &["People|Sara", "Wedding"],
        false,
    );
    cat
}

#[test]
fn the_subject_tree_goes_by_group_then_subject() {
    let t = subject_tree(&album());
    let got: Vec<_> = t
        .iter()
        .filter(|g| g.photos > 0)
        .map(|g| {
            let of = g.subjects.iter();
            let of = of.map(|n| (n.name.as_deref().unwrap(), n.photos));
            (g.name.as_str(), g.photos, of.collect())
        })
        .collect();
    assert_eq!(
        got,
        [
            // The photo of a cat and a dog counts once in the group.
            ("Animals", 4, vec![("Bird", 1), ("Cat", 2), ("Dog", 2)]),
            ("Sky & weather", 1, vec![("Sunset", 1)]),
            ("Water", 2, vec![("Lake", 1), ("Sea", 1)]),
            (OWN_KEYWORDS, 2, vec![("Trip", 2)]),
            (NOT_SURE, 2, vec![("Bus", 1), ("Car", 1), ("People", 1)]),
            (NO_SUBJECT, 2, vec![]),
        ]
    );
    // An empty group is there with its names, for what a drop replaces.
    let sport = t.iter().find(|g| g.name == "Sport & outdoors").unwrap();
    assert!(sport.photos == 0 && sport.all.contains(&"Golf".to_owned()));
}

/// Animals the user named like people (`People|monkey`), by naming a face
/// or by hand, are under Animals; with a person they are not.
#[test]
fn an_animal_named_like_a_person_is_an_animal_in_the_subject_tree() {
    let mut cat = setup(&[]);
    let mut put = |ai: &[(&str, f64)], own: &[&str], with_face: bool| {
        let a = asset(MediaKind::Photo, Some("2025-01-02"), None, None);
        add(&mut cat, &a, &[]);
        ai_tags(&mut cat, &a, ai);
        tag(&mut cat, &a, TagSource::User, own);
        if with_face {
            faces(&mut cat, &a, 1);
        }
    };
    // Both names, one subject: once. A face the AI saw does not matter.
    put(
        &[("Zoo", 0.9)],
        &["People|monkey", "People|Animals", "Place|City|Ubud"],
        true,
    );
    put(&[], &["People|MONKEY"], false);
    put(&[], &["People|Dog"], false);
    // Of people: with a person, and names that only begin like an animal's.
    put(&[], &["People|monkey", "People|Sara"], false);
    put(&[], &["People|Doga"], false);
    put(&[], &["People|Sara|Dog"], false);
    let t = subject_tree(&cat);
    let got: Vec<_> = t
        .iter()
        .filter(|g| g.photos > 0)
        .map(|g| {
            let of = g.subjects.iter();
            let of = of.map(|n| (n.name.as_deref().unwrap(), n.photos));
            (g.name.as_str(), g.photos, of.collect::<Vec<_>>())
        })
        .collect();
    assert_eq!(got, [("Animals", 3, vec![("Dog", 1), ("Wildlife", 2)])]);
    check_subject_tree(&cat);
}

#[test]
fn every_line_of_the_subject_tree_opens_exactly_its_photos() {
    check_subject_tree(&album());
}

fn check_subject_tree(cat: &Catalog) {
    let of = |path: String| SearchQuery {
        subject: Some(path),
        ..Default::default()
    };
    for g in subject_tree(cat) {
        if g.name != OWN_KEYWORDS || g.photos > 0 {
            assert_eq!(found(cat, &of(g.name.clone())), g.photos, "{}", g.name);
        }
        for n in &g.subjects {
            let name = n.name.as_deref().unwrap();
            assert_opens(cat, n, &of(format!("{}|{name}", g.name)));
        }
        let rest = NameTreeNode {
            name: None,
            photos: g.photos,
            years: g.years,
        };
        assert_opens(cat, &rest, &of(g.name));
    }
}

// ---- The location report (ADR-095) ----

#[test]
fn the_location_report_counts_by_country_city_and_place_and_its_rows_open_them() {
    use keepsake_core::catalog::PlaceRow;

    let vol = volume("A", true);
    let mut cat = setup(&[&vol]);
    let toronto = ["Place|Country|Canada", "Place|City|Toronto"];
    let tower = [toronto[0], toronto[1], "Place|Name|CN Tower"];
    let paris = ["Place|Country|France", "Place|City|Paris"];
    let items: [(MediaKind, Option<&str>, &[&str]); 8] = [
        (MediaKind::Photo, Some("2024-06-01"), &tower),
        (MediaKind::Video, Some("2020-01-02"), &tower),
        (MediaKind::Photo, None, &toronto),
        (MediaKind::Photo, Some("2023-03-03"), &toronto[..1]),
        (MediaKind::Photo, Some("2022-02-02"), &paris),
        // No country, and other keywords: not a location.
        (
            MediaKind::Photo,
            Some("2021-01-01"),
            &["Place|City|Atlantis"],
        ),
        (MediaKind::Photo, Some("2021-01-01"), &["Animals|Cat"]),
        (MediaKind::Video, None, &[]),
    ];
    for (i, (kind, day, tags)) in items.iter().enumerate() {
        let a = asset(*kind, *day, None, None);
        let name = format!("{i}.jpg");
        add(
            &mut cat,
            &a,
            &[file(&vol, &name, FileRole::Original, 1, &name)],
        );
        tag(&mut cat, &a, TagSource::User, tags);
    }

    let r = cat.read(|tx| tx.place_report().places()).unwrap();
    let row = |at: [Option<&str>; 3], photos, videos, first: Option<&str>, last: Option<&str>| {
        let s = |v: Option<&str>| v.map(str::to_owned);
        PlaceRow {
            country: s(at[0]),
            city: s(at[1]),
            name: s(at[2]),
            spot: None,
            photos,
            videos,
            first: s(first),
            last: s(last),
        }
    };
    let (canada, d) = (Some("Canada"), Some);
    assert_eq!(
        r.rows,
        [
            row(
                [canada, d("Toronto"), d("CN Tower")],
                1,
                1,
                d("2020-01-02"),
                d("2024-06-01")
            ),
            row([canada, d("Toronto"), None], 1, 0, None, None),
            row([canada, None, None], 1, 0, d("2023-03-03"), d("2023-03-03")),
            row(
                [d("France"), d("Paris"), None],
                1,
                0,
                d("2022-02-02"),
                d("2022-02-02")
            ),
            row(
                [None, d("Atlantis"), None],
                1,
                0,
                d("2021-01-01"),
                d("2021-01-01")
            ),
        ]
    );
    assert_eq!((r.no_place_photos, r.no_place_videos), (1, 1));

    // Every line opens exactly its items, as `placeReport.ts` asks for them.
    let kinds = ["Place|Country", "Place|City", "Place|Name"];
    let q = |tags: &[&str], without: &[&str]| SearchQuery {
        tags: tags.iter().map(|t| (*t).to_owned()).collect(),
        without_tags: without.iter().map(|t| (*t).to_owned()).collect(),
        ..SearchQuery::default()
    };
    assert_eq!(found(&cat, &q(&toronto[..1], &[])), 4);
    assert_eq!(found(&cat, &q(&toronto, &[])), 3);
    assert_eq!(found(&cat, &q(&tower, &[])), 2);
    assert_eq!(found(&cat, &q(&toronto, &kinds[2..])), 1);
    assert_eq!(found(&cat, &q(&toronto[..1], &kinds[1..2])), 1);
    assert_eq!(found(&cat, &q(&["Place"], &kinds[..1])), 1);
    assert_eq!(found(&cat, &q(&[], &kinds)), 2);

    let csv = report::places_to_csv(&r);
    assert!(csv.starts_with("Country,City,Place name,Spot,Photos,Videos,First,Last\r\n"));
    assert!(csv.contains("Canada,Toronto,CN Tower,,1,1,2020-01-02,2024-06-01\r\n"));
    assert!(csv.ends_with("No location,,,,1,1,,\r\n"));

    let empty = setup(&[&vol]);
    let r = empty.read(|tx| tx.place_report().places()).unwrap();
    assert!(r.rows.is_empty() && r.no_place_photos == 0);
}
