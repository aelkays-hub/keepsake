//! Editing many items at once (`MetadataService::edit_many`): one catalog
//! write per batch with the sidecars written side by side, and the same
//! results as editing them one by one.

mod common;

use std::path::{Path, PathBuf};

use keepsake_core::catalog::{AssetId, Catalog, Rating, TagPath, VolumeKind};
use keepsake_core::library::Library;
use keepsake_core::metadata::{Change, MetadataService};
use keepsake_core::rebuild::add_volume;
use keepsake_core::xmp::{sidecar, AssetXmp};

fn tag(s: &str) -> TagPath {
    TagPath::parse_lightroom(s).unwrap()
}

/// A library of `copies` copies of the photo fixtures (two items each).
fn library(tmp: &Path, copies: usize) -> (Library, Catalog, PathBuf, Vec<AssetId>) {
    let lib = Library::create(&tmp.join("lib")).unwrap();
    let media = tmp.join("media");
    for i in 0..copies {
        common::copy_dir(&common::fixture("dcim"), &media.join(format!("card{i:02}")));
    }
    let mut cat = lib.open_catalog().unwrap();
    add_volume(
        &mut cat,
        &lib,
        "M",
        VolumeKind::External,
        &media,
        false,
        None,
    )
    .unwrap();
    let ids = cat.read(|tx| tx.assets().list_ids()).unwrap();
    (lib, cat, media, ids)
}

fn sidecar_path(cat: &Catalog, media: &Path, id: AssetId) -> PathBuf {
    let original = cat.read(|tx| tx.files().originals(id)).unwrap();
    sidecar::beside_rel(&original[0].rel_path)
        .unwrap()
        .to_fs_path(media)
}

fn sidecar_of(cat: &Catalog, media: &Path, id: AssetId) -> AssetXmp {
    let loaded = sidecar::read(&sidecar_path(cat, media, id))
        .unwrap()
        .unwrap();
    AssetXmp::read(&loaded.packet)
}

fn keywords(cat: &Catalog, id: AssetId) -> Vec<String> {
    cat.read(|tx| tx.tags().for_asset(id))
        .unwrap()
        .into_iter()
        .map(|t| t.path.to_lightroom())
        .collect()
}

fn originals(media: &Path) -> Vec<(PathBuf, keepsake_core::catalog::Blake3Hash)> {
    common::tree_hashes(media)
        .into_iter()
        .filter(|(p, _)| !p.to_string_lossy().to_lowercase().ends_with(".xmp"))
        .collect()
}

#[test]
fn many_items_are_edited_in_batches_and_reach_their_sidecars() {
    let tmp = tempfile::tempdir().unwrap();
    // More items than one batch holds.
    let (lib, mut cat, media, ids) = library(tmp.path(), 12);
    assert!(ids.len() > 16, "{} items", ids.len());
    let before = originals(&media);

    let mut svc = MetadataService::new(&lib, &mut cat);
    let add = Change::Keywords {
        add: vec![tag("Trips|Lake")],
        remove: vec![],
    };
    assert!(svc.edit_many(&ids, &add).is_empty());
    assert!(svc
        .edit_many(&ids, &Change::Rating(Rating::new(3).unwrap()))
        .is_empty());
    assert!(svc
        .edit_many(&ids, &Change::Label(Some(" Red ".into())))
        .is_empty());
    for id in &ids {
        assert_eq!(keywords(&cat, *id), ["Trips|Lake"]);
        let x = sidecar_of(&cat, &media, *id);
        assert_eq!(x.user_tags, [tag("Trips|Lake")]);
        assert_eq!(x.rating, Some(Rating::new(3).unwrap()));
        assert_eq!(x.label.as_deref(), Some("Red"));
    }
    // The catalog records each sidecar as written.
    assert!(cat
        .read(|tx| tx.sidecars().for_asset(ids[0]))
        .unwrap()
        .iter()
        .any(|s| s.blake3
            == keepsake_core::catalog::Blake3Hash::of(
                &std::fs::read(sidecar_path(&cat, &media, ids[0])).unwrap()
            )));

    // Taking a keyword off items of which only some have it: the others
    // are not written again.
    let some = &ids[..3];
    let mut svc = MetadataService::new(&lib, &mut cat);
    let rome = Change::Keywords {
        add: vec![tag("Trips|Rome")],
        remove: vec![],
    };
    assert!(svc.edit_many(some, &rome).is_empty());
    let stamp = |cat: &Catalog, id| cat.read(|tx| tx.assets().require(id)).unwrap().metadata_ms;
    let untouched = ids[5];
    let untouched_ms = stamp(&cat, untouched);
    let untouched_file = std::fs::read(sidecar_path(&cat, &media, untouched)).unwrap();
    let remove = Change::Keywords {
        add: vec![],
        remove: vec![tag("Trips|Rome")],
    };
    assert!(MetadataService::new(&lib, &mut cat)
        .edit_many(&ids, &remove)
        .is_empty());
    assert_eq!(stamp(&cat, untouched), untouched_ms);
    assert_eq!(
        std::fs::read(sidecar_path(&cat, &media, untouched)).unwrap(),
        untouched_file
    );
    for id in some {
        assert_eq!(keywords(&cat, *id), ["Trips|Lake"]);
        assert_eq!(sidecar_of(&cat, &media, *id).user_tags, [tag("Trips|Lake")]);
    }
    let all: Vec<String> = cat
        .read(|tx| tx.tags().all_paths())
        .unwrap()
        .iter()
        .map(TagPath::to_lightroom)
        .collect();
    assert_eq!(all, ["Trips", "Trips|Lake"], "Rome is removed once unused");

    assert!(cat.read(|tx| tx.fts_mismatches()).unwrap().is_empty());
    assert_eq!(originals(&media), before, "originals untouched");
}

#[test]
fn an_item_that_fails_is_reported_and_the_others_are_edited() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, media, ids) = library(tmp.path(), 3);
    let three = Rating::new(3).unwrap();
    let five = Rating::new(5).unwrap();
    assert!(MetadataService::new(&lib, &mut cat)
        .edit_many(&ids, &Change::Rating(three))
        .is_empty());

    // An item that is not in the catalog fails on its own.
    let gone = AssetId::new_random();
    let mut asked = ids.clone();
    asked.insert(1, gone);
    let failed = MetadataService::new(&lib, &mut cat).edit_many(&asked, &Change::Rating(five));
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].0, gone);
    for id in &ids {
        assert_eq!(sidecar_of(&cat, &media, *id).rating, Some(five));
    }

    // A sidecar that cannot be written (a folder where it should be): that
    // item keeps its old rating in the catalog; the rest of its batch is
    // still edited.
    let blocked = ids[2];
    let path = sidecar_path(&cat, &media, blocked);
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    let failed = MetadataService::new(&lib, &mut cat).edit_many(&ids, &Change::Rating(three));
    assert_eq!(
        failed.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
        [blocked]
    );
    let rating = |id| cat.read(|tx| tx.assets().require(id)).unwrap().rating;
    assert_eq!(rating(blocked), five);
    for id in ids.iter().filter(|id| **id != blocked) {
        assert_eq!(rating(*id), three);
        assert_eq!(sidecar_of(&cat, &media, *id).rating, Some(three));
    }
}
