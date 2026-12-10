//! An edited JPG saved beside its RAW (ADR-069): Photoshop or Topaz Photo
//! saves `A7405195.jpg` next to a catalogued `A7405195.ARW`. Scanning the
//! folder again makes the JPG an asset of its own (a derivative, not the
//! RAW's pair) with the RAW's keywords, rating, label and comment, written
//! to its sidecar, and never touches the RAW or the JPG.

mod common;

use std::path::Path;

use keepsake_core::catalog::{AssetId, Catalog, Rating, TagPath, VolumeId, FROM_RAW};
use keepsake_core::library::Library;
use keepsake_core::metadata::MetadataService;
use keepsake_core::rebuild::{add_folder, rebuild_catalog, rescan_folder, RebuildOptions};
use keepsake_core::xmp::{sidecar, AssetXmp};

fn tag(s: &str) -> TagPath {
    TagPath::parse_lightroom(s).unwrap()
}

/// The asset holding the file `name`, and how many files that asset has.
fn asset_of(cat: &Catalog, vol: VolumeId, name: &str) -> (AssetId, usize) {
    let files = cat.read(|tx| tx.files().for_volume(vol)).unwrap();
    let f = files
        .iter()
        .find(|f| f.rel_path.file_name() == name)
        .unwrap_or_else(|| panic!("{name} is not catalogued"));
    let n = files.iter().filter(|g| g.asset_id == f.asset_id).count();
    (f.asset_id, n)
}

fn keywords(cat: &Catalog, id: AssetId) -> Vec<String> {
    let mut k: Vec<String> = cat
        .read(|tx| tx.tags().for_asset(id))
        .unwrap()
        .into_iter()
        .map(|t| format!("{}:{}", t.source.as_str(), t.path.to_lightroom()))
        .collect();
    k.sort();
    k
}

/// The asset's sidecar in the library's mirror tree (a folder added in
/// place is never written to).
fn sidecar_of(lib: &Library, cat: &Catalog, vol: VolumeId, id: AssetId) -> AssetXmp {
    let rec = cat
        .read(|tx| tx.sidecars().for_asset(id))
        .unwrap()
        .into_iter()
        .find(|s| s.volume_id == vol)
        .expect("a sidecar");
    let path = rec
        .rel_path
        .to_fs_path(&sidecar::mirror_root(&lib.sidecars_dir(), vol));
    AssetXmp::read(&sidecar::read(&path).unwrap().unwrap().packet)
}

/// A folder with a RAW, added to the library and given keywords, a
/// rating, a label and a comment.
fn raw_with_keywords(root: &Path) -> (Library, Catalog, std::path::PathBuf, VolumeId, AssetId) {
    let dir = root.join("Pictures");
    common::write_file(&dir, "2025/A7405195.ARW", b"raw bytes");
    common::write_file(&dir, "2025/B.JPG", b"another photo");
    let lib = Library::create(&root.join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    let (rec, _) = add_folder(&mut cat, &lib, &dir, &mut RebuildOptions::default()).unwrap();
    let (raw, n) = asset_of(&cat, rec.id, "A7405195.ARW");
    assert_eq!(n, 1);
    {
        let mut svc = MetadataService::new(&lib, &mut cat);
        svc.set_user_tags(
            raw,
            &[
                tag("Aircraft|Boeing 787"),
                tag("People|Sara"),
                tag("Route|LHR-DXB"),
            ],
        )
        .unwrap();
        svc.set_ai_tags(raw, &[(tag("Sky"), 0.9)]).unwrap();
        svc.set_rating(raw, Rating::new(2).unwrap()).unwrap();
        svc.set_label(raw, Some("Green")).unwrap();
        svc.set_comment(raw, Some("Landing at dusk")).unwrap();
    }
    (lib, cat, dir, rec.id, raw)
}

#[test]
fn an_edited_jpg_beside_a_raw_is_its_own_asset_with_the_raws_keywords() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, dir, vol, raw) = raw_with_keywords(tmp.path());
    let raw_before = keywords(&cat, raw);

    // Photoshop saves the edit next to the RAW, same stem.
    common::write_file(&dir, "2025/A7405195.jpg", b"edited jpeg");
    let before = common::tree_hashes(&dir);

    // What the watcher runs: the one folder scanned again.
    let folder = keepsake_core::relpath::RelPath::parse("2025").unwrap();
    let (_, report) = rescan_folder(
        &mut cat,
        &lib,
        vol,
        Some(&folder),
        &mut RebuildOptions::default(),
    )
    .unwrap();
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert_eq!(report.inherited, 1);

    // Its own asset (a derivative), not a member of the RAW's.
    let (jpg, n) = asset_of(&cat, vol, "A7405195.jpg");
    assert_eq!(n, 1, "the JPG is alone in its asset");
    assert_ne!(jpg, raw);
    assert_eq!(
        asset_of(&cat, vol, "A7405195.ARW"),
        (raw, 1),
        "the RAW keeps its asset"
    );

    // Every keyword of the RAW, AI ones too, and its rating, label, comment.
    assert_eq!(keywords(&cat, jpg), raw_before);
    assert!(raw_before.contains(&"user:Aircraft|Boeing 787".to_owned()));
    assert!(raw_before.contains(&"ai:Sky".to_owned()));
    let a = cat.read(|tx| tx.assets().require(jpg)).unwrap();
    assert_eq!(a.rating.get(), 2);
    assert_eq!(a.label.as_deref(), Some("Green"));
    assert_eq!(a.comment.as_deref(), Some("Landing at dusk"));

    // Where they came from, in the catalog and the sidecar.
    let d = cat
        .read(|tx| tx.derivations().get(jpg))
        .unwrap()
        .expect("a derivation");
    assert_eq!(d.kind, FROM_RAW);
    assert_eq!(d.source_name, "A7405195.ARW");
    assert_eq!(d.source_id, Some(raw));
    let x = sidecar_of(&lib, &cat, vol, jpg);
    assert_eq!(x.asset_id, Some(jpg));
    assert_eq!(x.derived_from.as_deref(), Some("A7405195.ARW"));
    assert!(x.user_tags.contains(&tag("Route|LHR-DXB")));
    assert_eq!(x.rating, Some(Rating::new(2).unwrap()));

    // Nothing in the folder was changed, moved or added.
    assert_eq!(common::tree_hashes(&dir), before);

    // Scanning again changes nothing, and the keywords are not copied again
    // (a keyword taken off the JPG stays off).
    MetadataService::new(&lib, &mut cat)
        .set_user_tags(jpg, &[tag("Aircraft|Boeing 787")])
        .unwrap();
    let (_, again) =
        rescan_folder(&mut cat, &lib, vol, None, &mut RebuildOptions::default()).unwrap();
    assert_eq!(again.inherited, 0);
    assert_eq!(asset_of(&cat, vol, "A7405195.jpg"), (jpg, 1));
    assert_eq!(keywords(&cat, jpg), ["ai:Sky", "user:Aircraft|Boeing 787"]);

    // A rebuild of the catalog from the files keeps the two apart, and the
    // derivation (from the JPG's sidecar).
    let mount = lib.volume(vol).unwrap().last_mount.unwrap();
    rebuild_catalog(&mut cat, &lib, vol, &mount).unwrap();
    assert_eq!(asset_of(&cat, vol, "A7405195.jpg").1, 1);
    assert_eq!(asset_of(&cat, vol, "A7405195.ARW").1, 1);
    let (jpg2, _) = asset_of(&cat, vol, "A7405195.jpg");
    assert_eq!(
        cat.read(|tx| tx.derivations().get(jpg2))
            .unwrap()
            .map(|d| d.source_name),
        Some("A7405195.ARW".to_owned())
    );
}

#[test]
fn a_jpg_that_has_its_own_rating_keeps_it() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, dir, vol, _) = raw_with_keywords(tmp.path());
    // The editor wrote a Lightroom-style sidecar for the JPG with a rating.
    let lr = std::fs::read(common::fixture("xmp/lightroom.xmp")).unwrap();
    common::write_file(&dir, "2025/A7405195.jpg", b"edited jpeg");
    common::write_file(&dir, "2025/A7405195.jpg.xmp", &lr);
    rescan_folder(&mut cat, &lib, vol, None, &mut RebuildOptions::default()).unwrap();
    let (jpg, _) = asset_of(&cat, vol, "A7405195.jpg");
    let a = cat.read(|tx| tx.assets().require(jpg)).unwrap();
    // The fixture's 4 stars, not the RAW's 2; the keywords still come.
    assert_eq!(a.rating.get(), 4, "its own rating wins");
    assert!(keywords(&cat, jpg).contains(&"user:Route|LHR-DXB".to_owned()));
}

#[test]
fn a_raw_and_jpeg_from_the_camera_stay_one_asset() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("Card copy");
    common::write_file(&dir, "DSC00001.ARW", b"raw");
    common::write_file(&dir, "DSC00001.JPG", b"jpeg");
    let lib = Library::create(&tmp.path().join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    let (rec, report) = add_folder(&mut cat, &lib, &dir, &mut RebuildOptions::default()).unwrap();
    assert_eq!(report.assets, 1);
    assert!(report.derived.is_empty());
    // And scanning again keeps them together.
    let (_, again) =
        rescan_folder(&mut cat, &lib, rec.id, None, &mut RebuildOptions::default()).unwrap();
    assert!(again.derived.is_empty());
    assert_eq!(asset_of(&cat, rec.id, "DSC00001.ARW").1, 2);
}

/// Edited photos folders (ADR-071): the JPG is saved in another folder
/// than its RAW, named as Camera Raw (`A7405195.jpg`) or Topaz Photo
/// (`A7405195-denoise-sharpen.jpg`) names it.
fn scan_edits(
    lib: &Library,
    cat: &mut Catalog,
    edits: &Path,
    folders: Vec<std::path::PathBuf>,
) -> keepsake_core::rebuild::RebuildReport {
    let mut opts = RebuildOptions {
        batch_files: Some(keepsake_core::rebuild::BATCH_FILES),
        edited_folders: folders,
        ..RebuildOptions::default()
    };
    add_folder(cat, lib, edits, &mut opts).unwrap().1
}

#[test]
fn a_jpg_in_an_edited_photos_folder_takes_the_keywords_of_its_raw_elsewhere() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, dir, _, raw) = raw_with_keywords(tmp.path());
    let raw_before = keywords(&cat, raw);
    let edits = tmp.path().join("Edits");
    common::write_file(&edits, "A7405195-denoise-sharpen.jpg", b"topaz jpeg");
    common::write_file(&edits, "2026/A7405195.jpg", b"camera raw jpeg");
    common::write_file(&edits, "Z9999-denoise.jpg", b"no raw has this name");
    let pictures_before = common::tree_hashes(&dir);
    let edits_before = common::tree_hashes(&edits);

    let report = scan_edits(&lib, &mut cat, &edits, vec![edits.clone()]);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert_eq!(report.inherited, 2);

    let files = cat.read(|tx| tx.files().named_stem("A7405195")).unwrap();
    assert_eq!(files.len(), 2, "the RAW and the Camera Raw JPG");
    for name in ["A7405195-denoise-sharpen.jpg", "A7405195.jpg"] {
        let vol = cat
            .read(|tx| tx.volumes().list())
            .unwrap()
            .into_iter()
            .find(|v| {
                v.mount_path
                    .as_deref()
                    .is_some_and(|m| m.ends_with("Edits"))
            })
            .expect("the edits folder")
            .id;
        let (jpg, n) = asset_of(&cat, vol, name);
        assert_eq!(n, 1);
        assert_eq!(keywords(&cat, jpg), raw_before, "{name}");
        let d = cat.read(|tx| tx.derivations().get(jpg)).unwrap().unwrap();
        assert_eq!(d.source_id, Some(raw));
        assert_eq!(d.source_name, "A7405195.ARW");
    }

    // Scanned again ("Match now"): nothing copied twice; nothing on disk
    // changed in either folder.
    let again = scan_edits(&lib, &mut cat, &edits, vec![edits.clone()]);
    assert_eq!(again.inherited, 0);
    assert_eq!(common::tree_hashes(&dir), pictures_before);
    assert_eq!(common::tree_hashes(&edits), edits_before);
}

#[test]
fn outside_the_edited_photos_folders_or_with_two_raws_nothing_is_copied() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, _, _, _) = raw_with_keywords(tmp.path());

    // Not an edited photos folder: left alone.
    let other = tmp.path().join("Other");
    common::write_file(&other, "A7405195.jpg", b"a jpeg");
    let report = scan_edits(&lib, &mut cat, &other, Vec::new());
    assert_eq!(report.inherited, 0);

    // A second card with the same camera number: which RAW is not guessed.
    let card2 = tmp.path().join("Card2");
    common::write_file(&card2, "A7405195.ARW", b"another raw");
    add_folder(&mut cat, &lib, &card2, &mut RebuildOptions::default()).unwrap();
    let edits = tmp.path().join("Edits");
    common::write_file(&edits, "A7405195-denoise.jpg", b"topaz jpeg");
    let report = scan_edits(&lib, &mut cat, &edits, vec![edits.clone()]);
    assert_eq!(report.inherited, 0);
    assert_eq!(
        report.problems,
        ["A7405195-denoise.jpg: 2 RAW photos fit it equally; no keywords copied"]
    );
}

/// The owner's layout: the edited photos folder is inside a folder already
/// in the library (`Pictures/Edited JPEG`), so it is scanned in place
/// (`folder_in_library` and `rescan_folder`) rather than added, which
/// `add_folder` refuses. The JPGs already there and a new one are matched.
#[test]
fn an_edited_photos_folder_inside_a_library_folder_is_scanned_in_place() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, dir, vol, raw) = raw_with_keywords(tmp.path());
    let raw_before = keywords(&cat, raw);
    let edits = dir.join("Edited JPEG");
    common::write_file(&edits, "A7405195.jpg", b"camera raw jpeg");
    assert!(
        add_folder(&mut cat, &lib, &edits, &mut RebuildOptions::default()).is_err(),
        "adding a folder inside one in the library is refused"
    );

    let (held, rel) = keepsake_core::rebuild::folder_in_library(&lib, &edits)
        .unwrap()
        .expect("inside Pictures");
    assert_eq!(held, vol);
    assert_eq!(rel.as_ref().map(|r| r.as_str()), Some("Edited JPEG"));
    assert_eq!(
        keepsake_core::rebuild::folder_in_library(&lib, &tmp.path().join("lib")).unwrap(),
        None,
        "the library's own folder is no volume"
    );

    let scan = |cat: &mut Catalog| {
        let mut opts = RebuildOptions {
            edited_folders: vec![edits.clone()],
            ..RebuildOptions::default()
        };
        rescan_folder(cat, &lib, vol, rel.as_ref(), &mut opts)
            .unwrap()
            .1
    };
    let report = scan(&mut cat);
    assert!(report.problems.is_empty(), "{:?}", report.problems);
    assert_eq!(report.inherited, 1);
    let (jpg, _) = asset_of(&cat, vol, "A7405195.jpg");
    assert_eq!(keywords(&cat, jpg), raw_before);

    // A new Topaz JPG saved later: matched by the next scan, the first one
    // not again.
    common::write_file(&edits, "A7405195-denoise.jpg", b"topaz jpeg");
    let report = scan(&mut cat);
    assert_eq!(report.inherited, 1);
    let (topaz, _) = asset_of(&cat, vol, "A7405195-denoise.jpg");
    assert_eq!(keywords(&cat, topaz), raw_before);
}

/// Later edits of the RAW are passed on to the JPG made from it (ADR-072):
/// keywords added and taken off (the JPG's own stay), the rating, label and
/// comment, one at a time or for a selection; the JPG's own edits never go
/// back to the RAW; the JPG's sidecar follows; no photo file changes.
#[test]
fn later_edits_of_the_raw_are_passed_on_to_its_jpg() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, dir, vol, raw) = raw_with_keywords(tmp.path());
    common::write_file(&dir, "2025/A7405195.jpg", b"edited jpeg");
    let folder = keepsake_core::relpath::RelPath::parse("2025").unwrap();
    rescan_folder(
        &mut cat,
        &lib,
        vol,
        Some(&folder),
        &mut RebuildOptions::default(),
    )
    .unwrap();
    let (jpg, _) = asset_of(&cat, vol, "A7405195.jpg");
    let on_disk = common::tree_hashes(&dir);
    let mut svc = MetadataService::new(&lib, &mut cat);
    // The JPG's own keyword, and one it no longer has.
    svc.set_user_tags(
        jpg,
        &[
            tag("Aircraft|Boeing 787"),
            tag("People|Sara"),
            tag("Edit|Night"),
        ],
    )
    .unwrap();

    // Keywords on the RAW: one added, one taken off.
    svc.set_user_tags(
        raw,
        &[
            tag("Aircraft|Boeing 787"),
            tag("Route|LHR-DXB"),
            tag("Place|Dubai"),
        ],
    )
    .unwrap();
    let mut jpg_tags = svc.user_tags(jpg).unwrap();
    jpg_tags.sort();
    let mut want = vec![
        tag("Aircraft|Boeing 787"),
        tag("Edit|Night"),
        tag("Place|Dubai"),
    ];
    want.sort();
    assert_eq!(
        jpg_tags, want,
        "Place added, Sara taken off, the JPG's own Night kept, Route (taken off the JPG before) not put back"
    );

    // Rating, label and comment.
    svc.set_rating(raw, Rating::new(5).unwrap()).unwrap();
    svc.set_label(raw, None).unwrap();
    svc.set_comment(raw, Some("Night landing")).unwrap();
    let a = cat.read(|tx| tx.assets().require(jpg)).unwrap();
    assert_eq!(a.rating.get(), 5);
    assert_eq!(a.label, None);
    assert_eq!(a.comment.as_deref(), Some("Night landing"));

    // A selection edited at once (the RAW among others).
    let mut svc = MetadataService::new(&lib, &mut cat);
    let failed = svc.edit_many(
        &[raw],
        &keepsake_core::metadata::Change::Keywords {
            add: vec![tag("Aircraft|Airline|Emirates")],
            remove: vec![tag("Place|Dubai")],
        },
    );
    assert!(failed.is_empty(), "{failed:?}");
    let jpg_tags = svc.user_tags(jpg).unwrap();
    assert!(jpg_tags.contains(&tag("Aircraft|Airline|Emirates")));
    assert!(!jpg_tags.contains(&tag("Place|Dubai")));

    // The JPG's own edits stay its own.
    svc.set_rating(jpg, Rating::new(1).unwrap()).unwrap();
    svc.set_user_tags(jpg, &[tag("Edit|Only the JPG")]).unwrap();
    assert!(!svc
        .user_tags(raw)
        .unwrap()
        .contains(&tag("Edit|Only the JPG")));
    let r = cat.read(|tx| tx.assets().require(raw)).unwrap();
    assert_eq!(r.rating.get(), 5);

    // The JPG's sidecar follows; no photo file changed.
    let x = sidecar_of(&lib, &cat, vol, jpg);
    assert_eq!(x.user_tags, vec![tag("Edit|Only the JPG")]);
    assert_eq!(x.rating, Some(Rating::new(1).unwrap()));
    assert_eq!(x.comment.as_deref(), Some("Night landing"));
    assert_eq!(common::tree_hashes(&dir), on_disk);
}
