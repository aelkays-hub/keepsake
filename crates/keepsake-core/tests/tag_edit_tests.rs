//! Keyword edits: they reach the sidecars, take off only what they should,
//! and stay quick in a library with thousands of tags.

mod common;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use keepsake_core::catalog::{
    Asset, AssetId, AssetTag, Catalog, CatalogError, MediaKind, TagPath, TagSource, VolumeKind,
};
use keepsake_core::library::Library;
use keepsake_core::metadata::MetadataService;
use keepsake_core::rebuild::add_volume;
use keepsake_core::xmp::{sidecar, AssetXmp};

fn tag(s: &str) -> TagPath {
    TagPath::parse_lightroom(s).unwrap()
}

fn names(v: &[TagPath]) -> Vec<String> {
    v.iter().map(TagPath::to_lightroom).collect()
}

/// A library over a copy of the photo fixtures.
fn library(tmp: &Path) -> (Library, Catalog, PathBuf, Vec<AssetId>) {
    let lib = Library::create(&tmp.join("lib")).unwrap();
    let media = tmp.join("media");
    common::copy_dir(&common::fixture("dcim"), &media);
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
    assert!(ids.len() >= 2, "the fixtures need two assets");
    (lib, cat, media, ids)
}

/// The user keywords in the sidecar beside an asset's original.
fn sidecar_keywords(cat: &Catalog, media: &Path, id: AssetId) -> Vec<String> {
    let original = cat.read(|tx| tx.files().originals(id)).unwrap();
    let rel = sidecar::beside_rel(&original[0].rel_path).unwrap();
    let loaded = sidecar::read(&rel.to_fs_path(media)).unwrap().unwrap();
    names(&AssetXmp::read(&loaded.packet).user_tags)
}

fn all_paths(cat: &Catalog) -> Vec<String> {
    names(&cat.read(|tx| tx.tags().all_paths()).unwrap())
}

#[test]
fn keyword_edits_reach_the_sidecar_and_take_off_only_unused_tags() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, media, ids) = library(tmp.path());
    let (a, b) = (ids[0], ids[1]);
    let originals_before: Vec<_> = common::tree_hashes(&media)
        .into_iter()
        .filter(|(p, _)| !p.to_string_lossy().to_lowercase().ends_with(".xmp"))
        .collect();

    {
        let mut svc = MetadataService::new(&lib, &mut cat);
        svc.set_user_tags(a, &[tag("Trips|Japan|Tokyo"), tag("Trips|Italy")])
            .unwrap();
        svc.set_user_tags(b, &[tag("Trips|Italy|Rome")]).unwrap();
    }
    assert_eq!(
        sidecar_keywords(&cat, &media, a),
        ["Trips|Italy", "Trips|Japan|Tokyo"]
    );
    assert_eq!(
        all_paths(&cat),
        [
            "Trips",
            "Trips|Italy",
            "Trips|Italy|Rome",
            "Trips|Japan",
            "Trips|Japan|Tokyo"
        ]
    );

    // Taking Tokyo off: Tokyo and Japan go (nothing else uses them);
    // Trips stays for Italy.
    MetadataService::new(&lib, &mut cat)
        .set_user_tags(a, &[tag("Trips|Italy")])
        .unwrap();
    assert_eq!(sidecar_keywords(&cat, &media, a), ["Trips|Italy"]);
    assert_eq!(
        all_paths(&cat),
        ["Trips", "Trips|Italy", "Trips|Italy|Rome"]
    );

    // Taking Italy off a: still Rome's parent on b, so it stays.
    MetadataService::new(&lib, &mut cat)
        .set_user_tags(a, &[])
        .unwrap();
    assert!(sidecar_keywords(&cat, &media, a).is_empty());
    assert_eq!(
        all_paths(&cat),
        ["Trips", "Trips|Italy", "Trips|Italy|Rome"]
    );

    // A keyword the user takes off but an AI also gave stays as the AI's.
    cat.write(|tx| {
        tx.tags().set_for_asset(
            b,
            TagSource::Ai,
            &[AssetTag::ai(tag("Trips|Italy|Rome"), 0.9)],
        )
    })
    .unwrap();
    MetadataService::new(&lib, &mut cat)
        .set_user_tags(b, &[])
        .unwrap();
    assert!(sidecar_keywords(&cat, &media, b).is_empty());
    assert_eq!(
        all_paths(&cat),
        ["Trips", "Trips|Italy", "Trips|Italy|Rome"]
    );
    cat.write(|tx| {
        tx.tags().set_for_asset(b, TagSource::Ai, &[])?;
        tx.tags().prune_unused()
    })
    .unwrap();
    assert!(all_paths(&cat).is_empty());

    assert!(cat.read(|tx| tx.fts_mismatches()).unwrap().is_empty());
    let originals_after: Vec<_> = common::tree_hashes(&media)
        .into_iter()
        .filter(|(p, _)| !p.to_string_lossy().to_lowercase().ends_with(".xmp"))
        .collect();
    assert_eq!(originals_before, originals_after, "originals untouched");
}

/// The shape of a library with aircraft reads: thousands of tags.
/// Counting the toolbar's tag list compared every tag's path with every
/// other's (two minutes at 2,600 tags); an edit re-read the whole tree.
#[test]
fn tag_counts_and_edits_stay_quick_with_thousands_of_tags() {
    let tmp = tempfile::tempdir().unwrap();
    let (lib, mut cat, _media, ids) = library(tmp.path());
    let (a, b) = (ids[0], ids[1]);
    let many: Vec<AssetTag> = (0..3000)
        .map(|i| {
            AssetTag::user(tag(&format!(
                "Aircraft|Airline {}|Type {}|R-{i:04}",
                i % 40,
                i % 7
            )))
        })
        .collect();
    cat.write(|tx| tx.tags().set_for_asset(a, TagSource::User, &many))
        .unwrap();
    cat.write(|tx| {
        tx.tags().set_for_asset(
            b,
            TagSource::User,
            &[
                AssetTag::user(tag("Aircraft|Airline 1|Type 1|R-0001")),
                AssetTag::user(tag("Aircraft|Airline 1|Type 1|R-0281")),
                AssetTag::user(tag("Trips")),
            ],
        )
    })
    .unwrap();

    let t = Instant::now();
    let counts = cat.read(|tx| tx.tags().counts()).unwrap();
    let took = t.elapsed();
    assert!(took < Duration::from_secs(5), "counts took {took:?}");
    let count_of = |p: &str| {
        counts
            .iter()
            .find(|(t, _)| t.to_lightroom() == p)
            .map(|(_, n)| *n)
    };
    // An asset counts once for a tag however many tags it has below it.
    assert_eq!(count_of("Aircraft"), Some(2));
    assert_eq!(count_of("Aircraft|Airline 1|Type 1"), Some(2));
    assert_eq!(count_of("Aircraft|Airline 0|Type 0"), Some(1));
    assert_eq!(counts.len(), 1000, "the list stops at 1,000");
    assert_eq!(counts[0].0.to_lightroom(), "Aircraft", "most used first");
    // Equal counts by path.
    let ones: Vec<String> = counts
        .iter()
        .filter(|(_, n)| *n == 1)
        .map(|(t, _)| t.to_lightroom())
        .collect();
    let mut sorted = ones.clone();
    sorted.sort();
    assert_eq!(ones, sorted);

    // Many items sharing those tags (30,000 more assignments): the list
    // matches a count made the plain way, and comes quickly.
    let mut model: Vec<Vec<String>> = vec![
        many.iter().map(|t| t.path.to_lightroom()).collect(),
        vec![
            "Aircraft|Airline 1|Type 1|R-0001".into(),
            "Aircraft|Airline 1|Type 1|R-0281".into(),
            "Trips".into(),
        ],
    ];
    cat.write(|tx| -> Result<(), CatalogError> {
        for n in 0..200 {
            let x = Asset::new(AssetId::new_random(), MediaKind::Photo, 1_000);
            tx.assets().insert(&x)?;
            let tags: Vec<AssetTag> = many.iter().skip(n).step_by(20).cloned().collect();
            model.push(tags.iter().map(|t| t.path.to_lightroom()).collect());
            tx.tags().set_for_asset(x.id, TagSource::User, &tags)?;
        }
        Ok(())
    })
    .unwrap();
    let mut expected: HashMap<String, u64> = HashMap::new();
    for item in &model {
        let mut above: HashSet<String> = HashSet::new();
        for p in item {
            let parts: Vec<&str> = p.split('|').collect();
            for i in 1..=parts.len() {
                above.insert(parts[..i].join("|"));
            }
        }
        for p in above {
            *expected.entry(p).or_insert(0) += 1;
        }
    }
    let mut expected: Vec<(String, u64)> = expected.into_iter().collect();
    expected.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    expected.truncate(1000);
    let t = Instant::now();
    let counts = cat.read(|tx| tx.tags().counts()).unwrap();
    let took = t.elapsed();
    let got: Vec<(String, u64)> = counts
        .into_iter()
        .map(|(p, n)| (p.to_lightroom(), n))
        .collect();
    assert_eq!(got, expected);
    assert!(took < Duration::from_secs(5), "counts took {took:?}");

    // One asset's own tags, with whole paths.
    assert_eq!(
        names(
            &cat.read(|tx| tx.tags().for_asset(b))
                .unwrap()
                .into_iter()
                .map(|t| t.path)
                .collect::<Vec<_>>()
        ),
        [
            "Aircraft|Airline 1|Type 1|R-0001",
            "Aircraft|Airline 1|Type 1|R-0281",
            "Trips"
        ]
    );

    // Adding and removing a keyword on one item, many times over.
    let t = Instant::now();
    for _ in 0..20 {
        let mut svc = MetadataService::new(&lib, &mut cat);
        let mut tags = svc.user_tags(b).unwrap();
        tags.push(tag("Spotting|Runway 24"));
        svc.set_user_tags(b, &tags).unwrap();
        tags.pop();
        svc.set_user_tags(b, &tags).unwrap();
    }
    let took = t.elapsed();
    assert!(took < Duration::from_secs(20), "40 edits took {took:?}");
    assert!(!all_paths(&cat).iter().any(|p| p.starts_with("Spotting")));
}
