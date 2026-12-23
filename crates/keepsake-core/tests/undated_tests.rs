//! The photos with no date (ADR-081): sorted by primary face, younger to
//! older, with the user's corrections and dates, and the originals
//! untouched.

mod common;

use std::path::Path;
use std::sync::atomic::AtomicBool;

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::ai::faces::age::{AgeScale, Ages, Band};
use keepsake_core::ai::faces::{scan, MODEL_ID as FACES};
use keepsake_core::ai::undated::{self, Kind, Section};
use keepsake_core::ai::{prints, LabelSet, MODEL_ID};
use keepsake_core::catalog::{
    AiAnalysis, AssetId, CaptureTime, Catalog, CatalogError, FaceState, NewFace, VolumeKind,
};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
use keepsake_core::render::{source, still, Cache, Variant};

const NAMES: [&str; 8] = [
    "a-old.jpg",
    "b-baby.jpg",
    "c-dated.jpg",
    "d-pair.jpg",
    "e-beach.jpg",
    "f-new.jpg",
    "g-typed.jpg",
    "h-nothumb.jpg",
];

fn face(x: f32, size: f32) -> NewFace {
    let at = |fx: f32, fy: f32| [x + size * fx, 0.3 + size * fy];
    NewFace {
        x,
        y: 0.3,
        w: size,
        h: size,
        landmarks: [
            at(0.3, 0.4),
            at(0.7, 0.4),
            at(0.5, 0.6),
            at(0.35, 0.8),
            at(0.65, 0.8),
        ],
        score: 0.9,
        embedding: vec![1; 128],
        emb_scale: 0.01,
    }
}

/// These faces in `photo`, left to right, confirmed as these people.
fn put_faces(cat: &mut Catalog, photo: AssetId, faces: &[(NewFace, i64)]) {
    let new: Vec<NewFace> = faces.iter().map(|f| f.0.clone()).collect();
    cat.write(|tx| {
        tx.faces().save_scan(photo, FACES, 400, 300, &new, 1)?;
        let mut rows = tx.faces().for_asset(photo)?;
        rows.sort_by(|a, b| a.face.x.total_cmp(&b.face.x));
        for (row, (_, who)) in rows.iter().zip(faces) {
            tx.faces()
                .set_person(row.id, Some((*who, FaceState::Confirmed)))?;
        }
        Ok::<_, CatalogError>(())
    })
    .unwrap();
}

/// Its thumbnail: plain, of this brightness.
fn put_thumb(cat: &mut Catalog, cache: &Cache, photo: AssetId, grey: u8) {
    let hash = source::source_hash(cat, photo).unwrap().unwrap();
    let img = DynamicImage::ImageRgb8(RgbImage::from_pixel(400, 300, Rgb([grey; 3])));
    let bytes = still::encode_jpeg(&img).unwrap();
    cache
        .put_bytes(cat, &hash, Variant::Thumb1024, &bytes)
        .unwrap();
}

fn shape(s: &[Section]) -> Vec<(Kind, Vec<&str>)> {
    s.iter()
        .map(|s| {
            let names = s.photos.iter().map(|p| p.name.as_deref().unwrap());
            (s.kind.clone(), names.collect())
        })
        .collect()
}

fn files(dir: &Path) -> Vec<Vec<u8>> {
    NAMES
        .iter()
        .map(|n| std::fs::read(dir.join(n)).unwrap())
        .collect()
}

#[test]
fn photos_with_no_date_are_sorted_by_primary_face_then_age() {
    let tmp = tempfile::tempdir().unwrap();
    let lib = Library::create(&tmp.path().join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    let cache = Cache::new(tmp.path().join("cache"));
    let media = tmp.path().join("media");
    std::fs::create_dir_all(&media).unwrap();
    for (i, n) in NAMES.iter().enumerate() {
        let img = RgbImage::from_pixel(64, 48, Rgb([20 * i as u8, 90, 120]));
        img.save(media.join(n)).unwrap();
    }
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
    let before = files(&media);
    let ids: Vec<AssetId> = NAMES
        .iter()
        .map(|n| {
            let path = std::fs::canonicalize(media.join(n)).unwrap();
            lib.locate(&cat, &path).unwrap().unwrap().asset_id
        })
        .collect();
    let [old, baby, dated, pair, beach, _new, typed, nothumb] = ids[..] else {
        panic!("eight photos");
    };

    let (ann, bob) = cat
        .write(|tx| {
            // Only the third has a date; the others none.
            for id in &ids {
                let mut a = tx.assets().require(*id)?;
                a.capture = (*id == dated).then_some(CaptureTime {
                    utc_ms: 1_577_880_000_000,
                    utc_offset_min: Some(0),
                });
                if *id == old {
                    a.camera_model = Some("COACH".into());
                }
                tx.assets().update(&a)?;
            }
            let set = LabelSet::builtin().unwrap();
            let sea = set.labels().iter().find(|l| l.name == "Beach").unwrap();
            let (embedding, emb_scale) = sea.vector().quantize();
            tx.ai().put_analysis(&AiAnalysis {
                asset_id: beach,
                model: MODEL_ID.to_owned(),
                embedding,
                emb_scale,
                dhash: 0,
                made_ms: 1,
                tag_list: 0,
            })?;
            Ok::<_, CatalogError>((
                tx.faces().add_person("Ann", 1)?,
                tx.faces().add_person("Bob", 1)?,
            ))
        })
        .unwrap();
    // Ann is the main one of two; in the pair nobody is.
    put_faces(
        &mut cat,
        old,
        &[(face(0.05, 0.1), bob), (face(0.4, 0.3), ann)],
    );
    for id in [baby, dated, typed, nothumb] {
        put_faces(&mut cat, id, &[(face(0.4, 0.3), ann)]);
    }
    put_faces(
        &mut cat,
        pair,
        &[(face(0.2, 0.25), bob), (face(0.55, 0.25), ann)],
    );
    put_thumb(&mut cat, &cache, old, 240);
    put_thumb(&mut cat, &cache, baby, 10);
    put_thumb(&mut cat, &cache, typed, 240);

    let s = undated::sort(&lib, &cat).unwrap();
    assert_eq!(s.to_look, 4);
    assert_eq!(s.people.len(), 1);
    assert_eq!(s.people[0].0, "Ann");
    assert_eq!(
        shape(&s.people[0].1),
        [(
            Kind::AgeUnknown,
            vec!["a-old.jpg", "b-baby.jpg", "g-typed.jpg", "h-nothumb.jpg"]
        )]
    );
    let main = s.people[0].1[0].photos[0].face.unwrap();
    let main = cat.read(|tx| tx.faces().get(main)).unwrap().unwrap();
    assert_eq!((main.asset_id, main.person), (old, Some(ann)));
    assert!(s.together[0].photos[0].face.is_none());
    assert_eq!(
        shape(&s.together),
        [(
            Kind::People(vec!["Ann".into(), "Bob".into()]),
            vec!["d-pair.jpg"]
        )]
    );
    assert_eq!(
        shape(&s.others),
        [
            (Kind::Alike("Beach".into()), vec!["e-beach.jpg"]),
            (Kind::NotAnalysed, vec!["f-new.jpg"]),
        ]
    );

    // The model, played by the brightness: a dark face is a baby's.
    let scale = AgeScale::new().unwrap();
    let mut looked = 0;
    let mut embed = |img: &DynamicImage| {
        looked += 1;
        let px = img.to_rgb8();
        assert_eq!(px.width(), px.height(), "the face alone, cut square");
        let grey = px.get_pixel(px.width() / 2, px.height() / 2).0[0];
        let years = if grey < 100 { 1.0 } else { 80.0 };
        Ok(scale.example(years).unwrap().clone())
    };
    let go = AtomicBool::new(false);
    let mut last = (0, 0);
    let n = undated::look(
        &lib,
        &mut cat,
        &cache,
        &mut embed,
        &mut |d, t| last = (d, t),
        &go,
    )
    .unwrap();
    assert_eq!((n, last), (3, (4, 4)), "no thumbnail: left for later");
    let n = undated::look(&lib, &mut cat, &cache, &mut embed, &mut |_, _| {}, &go).unwrap();
    assert_eq!((n, looked), (0, 3), "each is looked at once");

    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
    prints::set_taken(&lib, &cat, &[typed, old], "1987-6", today).unwrap();
    assert!(prints::set_taken(&lib, &cat, &[old], "long ago", today).is_err());
    let answers = prints::Answers::load(&lib).unwrap();
    assert!(answers.of(old).unwrap().print, "from a scanner");
    assert!(!answers.of(typed).unwrap().print, "from a camera");
    prints::set_taken(&lib, &cat, &[old], "", today).unwrap();
    let s = undated::sort(&lib, &cat).unwrap();
    assert_eq!(s.to_look, 1);
    assert_eq!(
        shape(&s.people[0].1),
        [
            (Kind::Dated, vec!["g-typed.jpg"]),
            (Kind::Looks(Band::Baby), vec!["b-baby.jpg"]),
            (Kind::Looks(Band::OlderAdult), vec!["a-old.jpg"]),
            (Kind::AgeUnknown, vec!["h-nothumb.jpg"]),
        ]
    );

    // Put elsewhere by the user, and back to how it looks.
    undated::move_to(&lib, &cat, &[old, nothumb, beach], Some(Band::Child)).unwrap();
    let s = undated::sort(&lib, &cat).unwrap();
    assert_eq!(
        shape(&s.people[0].1)[2],
        (Kind::Looks(Band::Child), vec!["a-old.jpg", "h-nothumb.jpg"])
    );
    undated::move_to(&lib, &cat, &[old, nothumb], None).unwrap();
    let s = undated::sort(&lib, &cat).unwrap();
    assert_eq!(s.to_look, 1);
    assert_eq!(shape(&s.people[0].1)[2].0, Kind::Looks(Band::OlderAdult));

    assert_eq!(files(&media), before, "the photos never change");
    assert_eq!(std::fs::read_dir(&media).unwrap().count(), NAMES.len());

    // Delete all face data forgets the ages too.
    assert!(!Ages::load(&lib).unwrap().photos.is_empty());
    scan::delete_all(&lib, &mut cat).unwrap();
    assert!(Ages::load(&lib).unwrap().photos.is_empty());
    assert!(!lib.recipes_dir().join("face-ages.json").exists());
}
