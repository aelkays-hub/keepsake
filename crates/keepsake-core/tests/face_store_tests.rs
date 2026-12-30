//! Searching photos for faces and storing them (ADR-040, step 2), with a
//! stand-in for the face models: always run, also in CI.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::ai::faces::scan::{self, FaceFinder, FinderLoader, JOB_AI_FACES, MIN_FACE_PX};
use keepsake_core::ai::faces::{self, Face, EMBEDDING_LEN};
use keepsake_core::ai::{Accel, AiError, Embedding};
use keepsake_core::catalog::{
    AssetId, Catalog, CatalogError, FaceState, JobState, NewFace, VolumeKind,
};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
use keepsake_core::render::{Cache, RenderEvent, RenderOptions, RenderService, RenderTools};

struct World {
    _tmp: tempfile::TempDir,
    lib: Library,
    cat: Catalog,
    media: PathBuf,
    cache: Cache,
}

fn jpeg(img: &DynamicImage) -> Vec<u8> {
    keepsake_core::render::still::encode_jpeg(img).unwrap()
}

fn photo(seed: u8, w: u32, h: u32) -> DynamicImage {
    DynamicImage::ImageRgb8(RgbImage::from_fn(w, h, |x, y| {
        Rgb([seed.wrapping_add((x / 7) as u8), (y / 5) as u8, 90])
    }))
}

impl World {
    fn new(names: &[&str]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        let lib = Library::create(&root.join("lib")).unwrap();
        let mut cat = lib.open_catalog().unwrap();
        let media = root.join("media");
        std::fs::create_dir_all(&media).unwrap();
        for (i, name) in names.iter().enumerate() {
            std::fs::write(media.join(name), jpeg(&photo(i as u8 * 40, 800, 600))).unwrap();
        }
        // Read-only: the media folder must stay as it was.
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
        let cache = Cache::new(root.join("cache"));
        Self {
            _tmp: tmp,
            lib,
            cat,
            media,
            cache,
        }
    }

    fn asset(&self, name: &str) -> AssetId {
        let path = std::fs::canonicalize(self.media.join(name)).unwrap();
        self.lib.locate(&self.cat, &path).unwrap().unwrap().asset_id
    }

    /// Give `id` a 1024 × 768 thumbnail.
    fn thumb(&mut self, id: AssetId) {
        let hash = keepsake_core::render::source::source_hash(&self.cat, id)
            .unwrap()
            .unwrap();
        self.cache
            .put_bytes(
                &mut self.cat,
                &hash,
                keepsake_core::render::Variant::Thumb1024,
                &jpeg(&photo(7, 1024, 768)),
            )
            .unwrap();
    }

    fn service(&self, loader: FinderLoader) -> RenderService {
        let tools = RenderTools {
            exiftool: PathBuf::from("none"),
            ffprobe: PathBuf::from("none"),
            ffmpeg: PathBuf::from("none"),
            dcraw: PathBuf::from("none"),
        };
        let opts = RenderOptions {
            workers: 1,
            proxy_workers: 0,
            max_bytes: u64::MAX,
            pause_on_battery: false,
            until_empty: true,
            forced_encoder: None,
            evict_every: 25,
            ai: false,
            ai_gpu: false,
            faces: true,
            aircraft: false,
        };
        RenderService::new(&self.lib, tools, self.cache.clone(), opts).with_faces(loader)
    }
}

/// The media folder's files and their hashes.
fn hashes(dir: &std::path::Path) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| {
            let bytes = std::fs::read(e.path()).unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                blake3::hash(&bytes).to_hex().to_string(),
            )
        })
        .collect();
    out.sort();
    out
}

/// Stands in for the face models: every picture has one big face and one
/// too small to keep; the sizes of the pictures it was given are kept.
struct FakeFinder {
    seen: Arc<Mutex<Vec<(u32, u32)>>>,
}

fn fake_face(x: f32, w: f32) -> Face {
    Face {
        x,
        y: 100.0,
        w,
        h: w * 1.2,
        landmarks: [[x + w / 2.0, 150.0]; 5],
        score: 0.97,
    }
}

impl FaceFinder for FakeFinder {
    fn find_and_describe(&mut self, img: &DynamicImage) -> Result<Vec<(Face, Embedding)>, AiError> {
        self.seen.lock().unwrap().push((img.width(), img.height()));
        let e = |v: f32| Embedding::new((0..EMBEDDING_LEN).map(|i| v + i as f32).collect());
        Ok(vec![
            (fake_face(200.0, 256.0), e(1.0)?),
            (fake_face(700.0, MIN_FACE_PX - 1.0), e(2.0)?),
        ])
    }

    fn accel(&self) -> Accel {
        Accel::Cpu
    }
}

fn fake(seen: &Arc<Mutex<Vec<(u32, u32)>>>) -> FinderLoader {
    let seen = Arc::clone(seen);
    Arc::new(move |_gpu| {
        Ok(Box::new(FakeFinder {
            seen: Arc::clone(&seen),
        }) as Box<dyn FaceFinder + Send>)
    })
}

/// The graphics card hangs on the first picture (ADR-094).
struct HangingFinder;

impl FaceFinder for HangingFinder {
    fn find_and_describe(&mut self, _: &DynamicImage) -> Result<Vec<(Face, Embedding)>, AiError> {
        Err(AiError::GpuLost("887A0006 hung".into()))
    }

    fn accel(&self) -> Accel {
        Accel::DirectMl
    }
}

#[test]
fn faces_are_found_on_the_processor_when_the_graphics_card_hangs() {
    let mut w = World::new(&["a.jpg", "b.jpg"]);
    let ids = [w.asset("a.jpg"), w.asset("b.jpg")];
    for id in ids {
        w.thumb(id);
    }
    scan::enqueue(&mut w.cat, &ids, false).unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let loads = Arc::new(Mutex::new(0));
    let (on_cpu, n) = (fake(&seen), Arc::clone(&loads));
    // The first load stands for the graphics card, whatever is asked for.
    let loader: FinderLoader = Arc::new(move |gpu| {
        *n.lock().unwrap() += 1;
        if *n.lock().unwrap() > 1 {
            assert!(!gpu, "not the graphics card again");
            return on_cpu(false);
        }
        Ok(Box::new(HangingFinder) as Box<dyn FaceFinder + Send>)
    });
    w.service(loader)
        .run(&AtomicBool::new(false), &mut |_| {})
        .unwrap();
    assert_eq!(*loads.lock().unwrap(), 2, "loaded again once");
    let st = scan::status(&w.cat).unwrap();
    assert_eq!((st.scanned, st.faces, st.pending), (2, 2, 0));
}

#[test]
fn the_face_worker_searches_thumbnails_and_stores_the_faces() {
    let mut w = World::new(&["a.jpg", "b.jpg"]);
    let before = hashes(&w.media);
    let (a, b) = (w.asset("a.jpg"), w.asset("b.jpg"));
    w.thumb(a);
    // Only the face jobs: b's thumbnail is not queued, so b has to wait.
    assert_eq!(scan::enqueue(&mut w.cat, &[a, b], false).unwrap(), 2);
    let st = scan::status(&w.cat).unwrap();
    assert_eq!((st.photos, st.scanned, st.pending), (2, 0, 2));

    let seen = Arc::new(Mutex::new(Vec::new()));
    let mut events = Vec::new();
    w.service(fake(&seen))
        .run(&AtomicBool::new(false), &mut |e| events.push(e.clone()))
        .unwrap();
    assert!(events
        .iter()
        .any(|e| matches!(e, RenderEvent::FacesReady { accel: Accel::Cpu })));
    // Only a had a thumbnail; it was searched at the thumbnail's size.
    assert_eq!(*seen.lock().unwrap(), [(1024, 768)]);
    let found = w.cat.read(|tx| tx.faces().for_asset(a)).unwrap();
    assert_eq!(found.len(), 1, "the tiny face is not kept");
    let f = &found[0];
    assert!((f.face.x - 200.0 / 1024.0).abs() < 1e-5);
    assert!((f.face.w - 0.25).abs() < 1e-5);
    assert_eq!(f.face.embedding.len(), EMBEDDING_LEN);
    assert_eq!((f.person, f.state), (None, FaceState::Unknown));
    let s = w.cat.read(|tx| tx.faces().scan(a)).unwrap().unwrap();
    assert_eq!(
        (s.model.as_str(), s.width, s.height),
        (faces::MODEL_ID, 1024, 768)
    );
    // b waits for its thumbnail (queued by the job).
    let job = w
        .cat
        .read(|tx| tx.jobs().find(JOB_AI_FACES, b))
        .unwrap()
        .unwrap();
    assert_eq!(job.state, JobState::Queued);
    let st = scan::status(&w.cat).unwrap();
    assert_eq!(
        (st.scanned, st.with_faces, st.faces, st.pending),
        (1, 1, 1, 1)
    );
    // Asked again, a photo already searched is not searched again.
    scan::enqueue(&mut w.cat, &[a], true).unwrap();
    seen.lock().unwrap().clear();
    w.service(fake(&seen))
        .run(&AtomicBool::new(false), &mut |_| {})
        .unwrap();
    assert!(seen.lock().unwrap().is_empty());
    assert_eq!(hashes(&w.media), before, "originals unchanged");
}

fn new_face(x: f32) -> NewFace {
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

#[test]
fn searching_again_keeps_the_faces_the_user_named() {
    let w = World::new(&["a.jpg"]);
    let mut cat = w.cat;
    let a = {
        let path = std::fs::canonicalize(w.media.join("a.jpg")).unwrap();
        w.lib.locate(&cat, &path).unwrap().unwrap().asset_id
    };
    cat.write(|tx| {
        tx.faces()
            .save_scan(a, "old", 1024, 768, &[new_face(0.1), new_face(0.6)], 1)
    })
    .unwrap();
    let found = cat.read(|tx| tx.faces().for_asset(a)).unwrap();
    let named = found.iter().find(|f| f.face.x < 0.5).unwrap().id;
    let sara = cat
        .write(|tx| {
            let p = tx.faces().add_person("  Sara ", 2)?;
            tx.faces()
                .set_person(named, Some((p, FaceState::Confirmed)))?;
            Ok::<_, CatalogError>(p)
        })
        .unwrap();
    // The same person whatever the case; an empty name is refused.
    assert_eq!(
        cat.write(|tx| tx.faces().add_person("sara", 3)).unwrap(),
        sara
    );
    assert!(cat.write(|tx| tx.faces().add_person(" ", 3)).is_err());
    // A new search finds the named face again (a little moved) and another.
    let added = cat
        .write(|tx| {
            tx.faces()
                .save_scan(a, "new", 1024, 768, &[new_face(0.11), new_face(0.6)], 4)
        })
        .unwrap();
    assert_eq!(added, 1, "the named face is not added twice");
    let found = cat.read(|tx| tx.faces().for_asset(a)).unwrap();
    assert_eq!(found.len(), 2);
    let kept = found.iter().find(|f| f.id == named).unwrap();
    assert_eq!(
        (kept.person, kept.state),
        (Some(sara), FaceState::Confirmed)
    );
    assert_eq!(
        cat.read(|tx| tx.faces().scan(a)).unwrap().unwrap().model,
        "new"
    );
    // "Not this person": no longer hers, and remembered.
    cat.write(|tx| tx.faces().reject(named, sara)).unwrap();
    let f = cat.read(|tx| tx.faces().get(named)).unwrap().unwrap();
    assert_eq!((f.person, f.state), (None, FaceState::Unknown));
    assert_eq!(
        cat.read(|tx| tx.faces().rejected_for(named)).unwrap(),
        [sara]
    );
    // A face with a person is always suggested or confirmed.
    assert!(cat
        .write(|tx| tx
            .faces()
            .set_person(named, Some((sara, FaceState::Unknown))))
        .is_err());
    let people = cat.read(|tx| tx.faces().people()).unwrap();
    assert_eq!(people.len(), 1);
    assert_eq!(people[0].name, "Sara");
}

#[test]
fn delete_all_face_data_forgets_everything_and_stops_the_searches() {
    let mut w = World::new(&["a.jpg", "b.jpg"]);
    let (a, b) = (w.asset("a.jpg"), w.asset("b.jpg"));
    w.cat
        .write(|tx| {
            tx.faces()
                .save_scan(a, faces::MODEL_ID, 1024, 768, &[new_face(0.1)], 1)?;
            tx.faces().add_person("Sara", 1)
        })
        .unwrap();
    scan::enqueue(&mut w.cat, &[b], false).unwrap();
    assert_eq!(scan::delete_all(&w.lib, &mut w.cat).unwrap(), 1);
    let st = scan::status(&w.cat).unwrap();
    assert_eq!((st.scanned, st.faces, st.people, st.pending), (0, 0, 0, 0));
    assert!(w.cat.read(|tx| tx.faces().scan(a)).unwrap().is_none());
    // Every photo is to be searched again.
    let todo = w
        .cat
        .read(|tx| tx.faces().unscanned_photos(faces::MODEL_ID))
        .unwrap();
    assert_eq!(todo.len(), 2);
}

#[test]
fn searching_all_photos_queues_their_thumbnails_too() {
    let mut w = World::new(&["a.jpg", "b.jpg"]);
    let (a, b) = (w.asset("a.jpg"), w.asset("b.jpg"));
    w.cat
        .write(|tx| {
            tx.faces()
                .save_scan(a, faces::MODEL_ID, 1024, 768, &[], 1)
                .map(|_| ())
        })
        .unwrap();
    // a was searched already (and had no faces): only b is queued.
    assert_eq!(scan::enqueue_unscanned(&mut w.cat).unwrap(), 1);
    let job = |kind: &str, id| w.cat.read(|tx| tx.jobs().find(kind, id)).unwrap();
    assert!(job(JOB_AI_FACES, a).is_none());
    assert!(job(JOB_AI_FACES, b).is_some());
    assert!(job(keepsake_core::render::JOB_STILLS, b).is_some());
    let st = scan::status(&w.cat).unwrap();
    assert_eq!(
        (st.photos, st.scanned, st.with_faces, st.pending),
        (2, 1, 0, 1)
    );
}

#[test]
fn without_the_models_the_face_worker_says_why_and_the_rest_goes_on() {
    let mut w = World::new(&["a.jpg"]);
    let a = w.asset("a.jpg");
    w.thumb(a);
    scan::enqueue(&mut w.cat, &[a], false).unwrap();
    let missing: FinderLoader =
        Arc::new(|_| Err(AiError::ModelMissing(PathBuf::from("models/yunet"))));
    let mut events = Vec::new();
    w.service(missing)
        .run(&AtomicBool::new(false), &mut |e| events.push(e.clone()))
        .unwrap();
    assert!(events.iter().any(|e| matches!(
        e,
        RenderEvent::FacesUnavailable { reason } if reason.contains("not installed")
    )));
    assert!(matches!(events.last(), Some(RenderEvent::Finished { .. })));
    // The photo is still to be searched.
    assert_eq!(scan::status(&w.cat).unwrap().pending, 1);
}

// ── Name and find (step 3) ─────────────────────────────────────────────────

use keepsake_core::ai::faces::{known, names, people};
use keepsake_core::catalog::CaptureTime;

const YEAR: i64 = 365 * 24 * 3600 * 1000;
const Y2020: i64 = 1_577_836_800_000;

/// A 128-number int8 embedding: `plus` of the numbers +100, the rest -100.
/// Two of these have a cosine of (2·shared − 128) / 128.
fn emb(plus: usize) -> Vec<i8> {
    (0..EMBEDDING_LEN)
        .map(|i| if i < plus { 100 } else { -100 })
        .collect()
}

fn face_with(x: f32, embedding: Vec<i8>) -> NewFace {
    NewFace {
        embedding,
        ..new_face(x)
    }
}

/// Store one search of `name`'s photo, taken at `at`, with these faces.
fn photo_with(w: &mut World, name: &str, at: Option<i64>, faces_in: &[NewFace]) -> AssetId {
    let id = w.asset(name);
    w.cat
        .write(|tx| {
            if let Some(ms) = at {
                let mut a = tx.assets().require(id)?;
                a.capture = Some(CaptureTime {
                    utc_ms: ms,
                    utc_offset_min: Some(0),
                });
                tx.assets().update(&a)?;
            }
            tx.faces()
                .save_scan(id, faces::MODEL_ID, 1024, 768, faces_in, 1)
                .map(|_| ())
        })
        .unwrap();
    id
}

fn face_of(w: &World, photo: AssetId, n: usize) -> i64 {
    let mut f = w.cat.read(|tx| tx.faces().for_asset(photo)).unwrap();
    f.sort_by(|a, b| a.face.x.total_cmp(&b.face.x));
    f[n].id
}

fn suggested(w: &World, person: i64) -> Vec<AssetId> {
    let mut v: Vec<AssetId> = people::review(&w.cat, person)
        .unwrap()
        .iter()
        .map(|f| f.asset_id)
        .collect();
    v.sort();
    v
}

#[test]
fn name_and_find_suggests_the_faces_most_like_the_named_one() {
    let mut w = World::new(&["a.jpg", "b.jpg", "c.jpg", "d.jpg", "e.jpg"]);
    let t = Some(Y2020);
    // a: Sara; b: almost the same face; c: someone else (cosine 0) and
    // someone only a little like her (0.1, under the threshold, and still
    // under it next to the faces confirmed later); d: two
    // faces like her (only the better one); e: like her, rejected later.
    let a = photo_with(
        &mut w,
        "a.jpg",
        t,
        &[face_with(0.1, emb(128)), face_with(0.6, emb(64))],
    );
    let b = photo_with(&mut w, "b.jpg", t, &[face_with(0.1, emb(124))]);
    let c = photo_with(
        &mut w,
        "c.jpg",
        t,
        &[face_with(0.1, emb(64)), face_with(0.6, emb(70))],
    );
    let d = photo_with(
        &mut w,
        "d.jpg",
        t,
        &[face_with(0.1, emb(110)), face_with(0.6, emb(120))],
    );
    let e = photo_with(&mut w, "e.jpg", t, &[face_with(0.1, emb(120))]);
    let fa = face_of(&w, a, 0);
    let sara = people::name_face(&w.lib, &mut w.cat, fa, "Sara", 1).unwrap();
    // Nothing is suggested before a face is named for that person.
    let nobody = w.cat.write(|tx| tx.faces().add_person("Ali", 1)).unwrap();
    assert!(people::suggest(&mut w.cat, nobody, people::DEFAULT_MATCH).is_err());

    let r = people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH).unwrap();
    assert_eq!((r.added, r.waiting, r.confirmed), (3, 3, 1));
    // The years around the confirmed photo (2020), by year.
    assert_eq!((r.from_year, r.to_year), (Some(2017), Some(2023)));
    let mut want = vec![b, d, e];
    want.sort();
    assert_eq!(suggested(&w, sara), want, "not c; not the other face in a");
    // d's better face, best first overall.
    let rev = people::review(&w.cat, sara).unwrap();
    assert_eq!(rev[0].asset_id, b);
    assert!(rev[0].likeness.unwrap() > rev[1].likeness.unwrap());
    let dd = rev.iter().find(|f| f.asset_id == d).unwrap();
    assert_eq!(dd.id, face_of(&w, d, 1), "the better of d's two faces");
    // Suggesting again adds nothing new.
    assert_eq!(
        people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH)
            .unwrap()
            .added,
        0
    );

    // The answers: b and d are Sara; e is not.
    let fe = face_of(&w, e, 0);
    let (fb, fd) = (face_of(&w, b, 0), dd.id);
    let (yes, no) = people::decide(&w.lib, &mut w.cat, sara, &[fb, fd], &[fe]).unwrap();
    assert_eq!((yes, no), (2, 1));
    assert!(suggested(&w, sara).is_empty());
    let f = w.cat.read(|tx| tx.faces().get(fe)).unwrap().unwrap();
    assert_eq!((f.person, f.state), (None, FaceState::Unknown));
    // A rejected face is not suggested for her again.
    assert_eq!(
        people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH)
            .unwrap()
            .added,
        0
    );
    // Faces not suggested for her are left alone by her answers.
    let other = face_of(&w, c, 0);
    assert_eq!(
        people::decide(&w.lib, &mut w.cat, sara, &[other], &[]).unwrap(),
        (0, 0)
    );
    // Naming a rejected face her after all forgets the rejection.
    assert_eq!(
        people::name_face(&w.lib, &mut w.cat, fe, "sara", 2).unwrap(),
        sara
    );
    assert!(w
        .cat
        .read(|tx| tx.faces().rejected_for(fe))
        .unwrap()
        .is_empty());
    assert_eq!(
        w.cat
            .read(|tx| tx.faces().of_person(sara, FaceState::Confirmed))
            .unwrap()
            .len(),
        4
    );
}

#[test]
fn find_more_steps_back_through_the_years() {
    let mut w = World::new(&[
        "y2020.jpg",
        "y2018.jpg",
        "y2016.jpg",
        "y2014.jpg",
        "none.jpg",
    ]);
    let at = |years: i64| Some(Y2020 - years * YEAR);
    let p2020 = photo_with(&mut w, "y2020.jpg", at(0), &[face_with(0.1, emb(128))]);
    let p2018 = photo_with(&mut w, "y2018.jpg", at(2), &[face_with(0.1, emb(120))]);
    let p2016 = photo_with(&mut w, "y2016.jpg", at(4), &[face_with(0.1, emb(118))]);
    let p2014 = photo_with(&mut w, "y2014.jpg", at(6), &[face_with(0.1, emb(116))]);
    // A photo with no date is always looked at.
    let undated = photo_with(&mut w, "none.jpg", None, &[face_with(0.1, emb(126))]);
    let f2020 = face_of(&w, p2020, 0);
    let sara = people::name_face(&w.lib, &mut w.cat, f2020, "Sara", 1).unwrap();

    let mut reached = Vec::new();
    for want in [vec![p2018, undated], vec![p2016], vec![p2014]] {
        people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH).unwrap();
        let mut want = want;
        want.sort();
        let got = suggested(&w, sara);
        assert_eq!(got, want, "after {reached:?}");
        let ids: Vec<i64> = people::review(&w.cat, sara)
            .unwrap()
            .iter()
            .map(|f| f.id)
            .collect();
        people::decide(&w.lib, &mut w.cat, sara, &ids, &[]).unwrap();
        reached.extend(got);
    }
    assert_eq!(
        people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH)
            .unwrap()
            .added,
        0
    );
}

// ── Names in the sidecars and search (step 4) ──────────────────────────────

use keepsake_core::catalog::TagPath;
use keepsake_core::metadata::MetadataService;
use keepsake_core::rebuild::rebuild_catalog;

fn keywords_of(w: &mut World, id: AssetId) -> Vec<String> {
    let mut k: Vec<String> = MetadataService::new(&w.lib, &mut w.cat)
        .user_tags(id)
        .unwrap()
        .iter()
        .map(TagPath::to_lightroom)
        .collect();
    k.sort();
    k
}

/// Throw the catalog away and rebuild it from the files and sidecars.
fn rebuild(w: &mut World) {
    let vol = w.cat.read(|tx| tx.volumes().list()).unwrap()[0].id;
    drop(std::mem::replace(
        &mut w.cat,
        Catalog::open_in_memory().unwrap(),
    ));
    Catalog::delete_files(&w.lib.catalog_path()).unwrap();
    w.cat = w.lib.open_catalog().unwrap();
    rebuild_catalog(&mut w.cat, &w.lib, vol, &w.media).unwrap();
}

#[test]
fn names_go_into_keywords_and_sidecars_and_a_rebuild_keeps_them() {
    let mut w = World::new(&["a.jpg", "b.jpg"]);
    let before = hashes(&w.media);
    let a = photo_with(
        &mut w,
        "a.jpg",
        Some(Y2020),
        &[face_with(0.1, emb(128)), face_with(0.6, emb(64))],
    );
    let b = photo_with(&mut w, "b.jpg", Some(Y2020), &[face_with(0.1, emb(126))]);
    MetadataService::new(&w.lib, &mut w.cat)
        .set_user_tags(a, &[TagPath::parse_lightroom("Holiday").unwrap()])
        .unwrap();
    let fa = face_of(&w, a, 0);
    let sara = people::name_face(&w.lib, &mut w.cat, fa, "Sara", 1).unwrap();
    assert_eq!(keywords_of(&mut w, a), ["Holiday", "People|Sara"]);
    // b's face: suggested, then confirmed; a's other face: not Ali.
    people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH).unwrap();
    let fb = face_of(&w, b, 0);
    people::decide(&w.lib, &mut w.cat, sara, &[fb], &[]).unwrap();
    assert_eq!(keywords_of(&mut w, b), ["People|Sara"]);
    let other = face_of(&w, a, 1);
    let ali = people::name_face(&w.lib, &mut w.cat, other, "Ali", 2).unwrap();
    w.cat
        .write(|tx| {
            tx.faces()
                .set_person(other, Some((ali, FaceState::Suggested)))
        })
        .unwrap();
    people::decide(&w.lib, &mut w.cat, ali, &[], &[other]).unwrap();
    assert_eq!(
        keywords_of(&mut w, a),
        ["Holiday", "People|Sara"],
        "Ali's keyword went"
    );

    // Rebuilt from the sidecars: Sara with her two faces, and "not Ali".
    rebuild(&mut w);
    let people_now: Vec<String> = w
        .cat
        .read(|tx| tx.faces().people())
        .unwrap()
        .into_iter()
        .map(|p| p.name)
        .collect();
    assert_eq!(people_now, ["Ali", "Sara"]);
    let sara = w
        .cat
        .read(|tx| tx.faces().person_named("sara"))
        .unwrap()
        .unwrap()
        .id;
    let ali = w
        .cat
        .read(|tx| tx.faces().person_named("Ali"))
        .unwrap()
        .unwrap()
        .id;
    let hers = w
        .cat
        .read(|tx| tx.faces().of_person(sara, FaceState::Confirmed))
        .unwrap();
    assert_eq!(hers.len(), 2);
    assert!(hers
        .iter()
        .all(|f| f.model == keepsake_core::catalog::RESTORED_MODEL));
    assert!((hers.iter().find(|f| f.asset_id == a).unwrap().face.x - 0.1).abs() < 1e-5);
    assert_eq!(keywords_of(&mut w, a), ["Holiday", "People|Sara"]);

    // The next search of a finds both faces again: Sara's keeps her name
    // and gets its description; the other is "not Ali" again.
    w.cat
        .write(|tx| {
            tx.faces()
                .save_scan(
                    a,
                    faces::MODEL_ID,
                    1024,
                    768,
                    &[face_with(0.1, emb(128)), face_with(0.6, emb(64))],
                    5,
                )
                .map(|_| ())
        })
        .unwrap();
    let found = w.cat.read(|tx| tx.faces().for_asset(a)).unwrap();
    assert_eq!(found.len(), 2);
    let hers = found.iter().find(|f| f.face.x < 0.5).unwrap();
    assert_eq!(
        (hers.person, hers.state),
        (Some(sara), FaceState::Confirmed)
    );
    assert_eq!(hers.model, faces::MODEL_ID);
    assert_eq!(hers.face.embedding, emb(128));
    let not_ali = found.iter().find(|f| f.face.x > 0.5).unwrap();
    assert_eq!(
        w.cat
            .read(|tx| tx.faces().rejected_for(not_ali.id))
            .unwrap(),
        [ali]
    );

    // Taking Sara's only face off b takes her keyword off b.
    let fb = face_of(&w, b, 0);
    w.cat.write(|tx| tx.faces().set_person(fb, None)).unwrap();
    MetadataService::new(&w.lib, &mut w.cat)
        .sync_faces(b)
        .unwrap();
    assert!(keywords_of(&mut w, b).is_empty());
    assert_eq!(hashes(&w.media), before, "originals unchanged");
}

#[test]
fn delete_all_face_data_takes_the_names_off_the_photos_too() {
    let mut w = World::new(&["a.jpg"]);
    let a = photo_with(&mut w, "a.jpg", Some(Y2020), &[face_with(0.1, emb(128))]);
    MetadataService::new(&w.lib, &mut w.cat)
        .set_user_tags(a, &[TagPath::parse_lightroom("People|Bob").unwrap()])
        .unwrap();
    let fa = face_of(&w, a, 0);
    people::name_face(&w.lib, &mut w.cat, fa, "Sara", 1).unwrap();
    assert_eq!(keywords_of(&mut w, a), ["People|Bob", "People|Sara"]);
    scan::delete_all(&w.lib, &mut w.cat).unwrap();
    // Bob is the user's own keyword (not a person here): it stays.
    assert_eq!(keywords_of(&mut w, a), ["People|Bob"]);
    // Nothing comes back from the sidecar.
    rebuild(&mut w);
    assert!(w.cat.read(|tx| tx.faces().people()).unwrap().is_empty());
    assert_eq!(keywords_of(&mut w, a), ["People|Bob"]);
}

// ── The viewer's face menu (step 5) ────────────────────────────────────────

#[test]
fn not_this_person_and_not_a_face() {
    let mut w = World::new(&["a.jpg"]);
    let a = photo_with(
        &mut w,
        "a.jpg",
        Some(Y2020),
        &[face_with(0.1, emb(128)), face_with(0.6, emb(64))],
    );
    let (f0, f1) = (face_of(&w, a, 0), face_of(&w, a, 1));
    let sara = people::name_face(&w.lib, &mut w.cat, f0, "Sara", 1).unwrap();
    assert_eq!(keywords_of(&mut w, a), ["People|Sara"]);
    // Not Sara: her name and keyword come off, and it is remembered.
    assert!(people::not_this_person(&w.lib, &mut w.cat, f0).unwrap());
    assert!(keywords_of(&mut w, a).is_empty());
    assert_eq!(
        w.cat.read(|tx| tx.faces().rejected_for(f0)).unwrap(),
        [sara]
    );
    assert!(
        !people::not_this_person(&w.lib, &mut w.cat, f0).unwrap(),
        "no one's now"
    );
    // Not a face: hidden, not counted, and a new search does not bring it
    // back.
    people::not_a_face(&w.lib, &mut w.cat, f1).unwrap();
    let f = w.cat.read(|tx| tx.faces().get(f1)).unwrap().unwrap();
    assert_eq!((f.person, f.state), (None, FaceState::Hidden));
    assert_eq!(scan::status(&w.cat).unwrap().faces, 1);
    w.cat
        .write(|tx| {
            tx.faces()
                .save_scan(
                    a,
                    faces::MODEL_ID,
                    1024,
                    768,
                    &[face_with(0.1, emb(128)), face_with(0.6, emb(64))],
                    9,
                )
                .map(|_| ())
        })
        .unwrap();
    let found = w.cat.read(|tx| tx.faces().for_asset(a)).unwrap();
    assert_eq!(found.len(), 2, "the hidden face is not added again");
    assert!(found
        .iter()
        .any(|f| f.id == f1 && f.state == FaceState::Hidden));
    // A hidden face is never suggested.
    let ok = people::name_face(&w.lib, &mut w.cat, f0, "Sara", 2).unwrap();
    people::suggest(&mut w.cat, ok, people::DEFAULT_MATCH).unwrap();
    assert!(people::review(&w.cat, ok).unwrap().is_empty());
}

// ── Better matching (ADR-040, tuned on the product owner's library) ────────

/// An embedding unlike `emb(n)`: alternate signs (cosine 0 with all +).
fn stranger(shift: usize) -> Vec<i8> {
    (0..EMBEDDING_LEN)
        .map(|i| {
            if (i + shift).is_multiple_of(2) {
                100
            } else {
                -100
            }
        })
        .collect()
}

fn photos(w: &mut World, n: usize) -> Vec<AssetId> {
    (0..n)
        .map(|i| {
            let name = format!("p{i}.jpg");
            photo_with(w, &name, Some(Y2020), &[face_with(0.1, emb(128 - i % 3))])
        })
        .collect()
}

fn world(n: usize) -> World {
    let names: Vec<String> = (0..n).map(|i| format!("p{i}.jpg")).collect();
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    World::new(&refs)
}

#[test]
fn one_wrong_confirmation_does_not_pull_in_that_stranger() {
    // Five photos of Sara and one of a stranger, wrongly confirmed as her;
    // then another photo of the stranger.
    let mut w = world(7);
    let sara_photos = photos(&mut w, 5);
    let wrong = w.asset("p5.jpg");
    let again = w.asset("p6.jpg");
    for (id, e) in [(wrong, stranger(0)), (again, stranger(0))] {
        w.cat
            .write(|tx| {
                tx.faces()
                    .save_scan(
                        id,
                        faces::MODEL_ID,
                        1024,
                        768,
                        &[face_with(0.1, e.clone())],
                        1,
                    )
                    .map(|_| ())
            })
            .unwrap();
    }
    let f0 = face_of(&w, sara_photos[0], 0);
    let sara = people::name_face(&w.lib, &mut w.cat, f0, "Sara", 1).unwrap();
    let mut confirm = Vec::new();
    for p in &sara_photos[1..] {
        confirm.push(face_of(&w, *p, 0));
    }
    confirm.push(face_of(&w, wrong, 0));
    for f in &confirm {
        w.cat
            .write(|tx| {
                tx.faces()
                    .set_person(*f, Some((sara, FaceState::Confirmed)))
            })
            .unwrap();
    }
    // The nearest-face matching suggested the stranger's other photo (it is
    // the same face as a confirmed one); the average face does not.
    people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH).unwrap();
    assert!(suggested(&w, sara).is_empty(), "{:?}", suggested(&w, sara));
    // And Check puts the wrong one first.
    let checked = people::check(&w.cat, sara).unwrap();
    assert_eq!(checked.len(), 6);
    assert_eq!(checked[0].0.asset_id, wrong);
    assert!(
        checked[0].1 < 0.3 && checked[5].1 > 0.9,
        "{:?}",
        checked.iter().map(|c| c.1).collect::<Vec<_>>()
    );
}

#[test]
fn a_face_like_one_rejected_for_her_is_not_suggested() {
    let mut w = world(3);
    let a = photo_with(&mut w, "p0.jpg", Some(Y2020), &[face_with(0.1, emb(128))]);
    // 104 of 128 alike: cosine 0.625 with Sara, over the cut-off.
    let b = photo_with(&mut w, "p1.jpg", Some(Y2020), &[face_with(0.1, emb(104))]);
    let fa = face_of(&w, a, 0);
    let sara = people::name_face(&w.lib, &mut w.cat, fa, "Sara", 1).unwrap();
    people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH).unwrap();
    assert_eq!(suggested(&w, sara), [b]);
    let fb = face_of(&w, b, 0);
    people::decide(&w.lib, &mut w.cat, sara, &[], &[fb]).unwrap();
    // The same face in another photo: more like the rejected one than her.
    let c = photo_with(&mut w, "p2.jpg", Some(Y2020), &[face_with(0.1, emb(104))]);
    people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH).unwrap();
    assert!(!suggested(&w, sara).contains(&c));
}

#[test]
fn small_faces_are_not_matched_and_the_cut_off_can_be_stricter() {
    let mut w = world(3);
    let a = photo_with(&mut w, "p0.jpg", Some(Y2020), &[face_with(0.1, emb(128))]);
    // 0.04 of 1024 px: 41 px wide, too small.
    let small = NewFace {
        w: 0.04,
        h: 0.05,
        ..face_with(0.5, emb(127))
    };
    let tiny = photo_with(&mut w, "p1.jpg", Some(Y2020), &[small]);
    let fair = photo_with(&mut w, "p2.jpg", Some(Y2020), &[face_with(0.1, emb(104))]);
    let fa = face_of(&w, a, 0);
    let sara = people::name_face(&w.lib, &mut w.cat, fa, "Sara", 1).unwrap();
    let r = people::suggest(&mut w.cat, sara, people::DEFAULT_MATCH).unwrap();
    assert_eq!(suggested(&w, sara), [fair], "not the tiny face");
    assert_eq!((r.from_year, r.to_year), (Some(2017), Some(2023)));
    // Stricter: the 0.625 suggestion is taken off; looser again: back.
    assert_eq!(people::rescore(&mut w.cat, sara, 0.7).unwrap(), 1);
    assert!(suggested(&w, sara).is_empty());
    let ff = face_of(&w, fair, 0);
    let f = w.cat.read(|tx| tx.faces().get(ff)).unwrap().unwrap();
    assert_eq!(
        (f.person, f.state, f.likeness),
        (None, FaceState::Unknown, None)
    );
    people::suggest(&mut w.cat, sara, 0.6).unwrap();
    assert_eq!(suggested(&w, sara), [fair]);
    assert!(!suggested(&w, sara).contains(&tiny));
    // rescore_all scores everyone's again.
    assert_eq!(people::rescore_all(&mut w.cat, 0.75).unwrap(), 1);
}

/// Photos dropped on a name in the face tree: theirs and nobody else's.
#[test]
fn photos_dropped_on_a_name_are_that_persons_only() {
    let mut w = World::new(&["one.jpg", "two.jpg", "none.jpg", "bob.jpg"]);
    let before = hashes(&w.media);
    // one: a single face, confirmed as Bob. two: two faces, Bob and an
    // unnamed one. none: no face. bob: Bob alone, not dropped.
    let one = photo_with(&mut w, "one.jpg", Some(Y2020), &[face_with(0.1, emb(128))]);
    let two = photo_with(
        &mut w,
        "two.jpg",
        Some(Y2020),
        &[face_with(0.1, emb(120)), face_with(0.6, emb(64))],
    );
    let none = photo_with(&mut w, "none.jpg", Some(Y2020), &[]);
    let bob_only = photo_with(&mut w, "bob.jpg", Some(Y2020), &[face_with(0.1, emb(126))]);
    for (p, n) in [(one, 0), (two, 0), (bob_only, 0)] {
        let f = face_of(&w, p, n);
        people::name_face(&w.lib, &mut w.cat, f, "Bob", 1).unwrap();
    }
    MetadataService::new(&w.lib, &mut w.cat)
        .set_user_tags(
            none,
            &[
                TagPath::parse_lightroom("People|Bob").unwrap(),
                TagPath::parse_lightroom("Holiday").unwrap(),
            ],
        )
        .unwrap();

    let out = people::tag_person(&w.lib, &mut w.cat, &[one, two, none], "Sara", 2).unwrap();
    assert_eq!(out.photos, 3);
    assert!(out.failed.is_empty());
    assert_eq!(out.faces_named, 1, "the single face");
    assert_eq!(out.faces_unnamed, 1, "Bob's face on two");

    for p in [one, two] {
        assert_eq!(keywords_of(&mut w, p), ["People|Sara"]);
    }
    assert_eq!(keywords_of(&mut w, none), ["Holiday", "People|Sara"]);
    assert_eq!(keywords_of(&mut w, bob_only), ["People|Bob"], "not dropped");
    // one's face is Sara's, confirmed; two's faces have no name now.
    let state = |w: &World, p: AssetId, n: usize| {
        let f = face_of(w, p, n);
        let row = w.cat.read(|tx| tx.faces().get(f)).unwrap().unwrap();
        let who = row
            .person
            .and_then(|id| w.cat.read(|tx| tx.faces().person(id)).unwrap())
            .map(|p| p.name);
        (who, row.state)
    };
    assert_eq!(
        state(&w, one, 0),
        (Some("Sara".into()), FaceState::Confirmed)
    );
    assert_eq!(state(&w, two, 0), (None, FaceState::Unknown));
    // The keyword holds when the photo's faces are synced again.
    MetadataService::new(&w.lib, &mut w.cat)
        .sync_faces(one)
        .unwrap();
    assert_eq!(keywords_of(&mut w, one), ["People|Sara"]);
    // The originals are untouched (only sidecars were written).
    let originals = |h: Vec<(String, String)>| {
        h.into_iter()
            .filter(|(p, _)| !p.ends_with(".xmp"))
            .collect::<Vec<_>>()
    };
    assert_eq!(originals(hashes(&w.media)), originals(before));
}

// ── The Face report (ADR-068) ──────────────────────────────────────────────

use keepsake_core::ai::faces::report;

fn small(f: NewFace) -> NewFace {
    NewFace { w: 0.02, ..f }
}

#[test]
fn face_report_counts_people_and_unnamed_faces() {
    let mut w = World::new(&["a.jpg", "b.jpg", "c.jpg", "d.jpg"]);
    let t = Some(Y2020);
    // a: Sara and an unnamed face; b: Sara; c: one unnamed face; d: Bob
    // by keyword only.
    let a = photo_with(
        &mut w,
        "a.jpg",
        t,
        &[face_with(0.1, emb(128)), face_with(0.6, stranger(0))],
    );
    let b = photo_with(&mut w, "b.jpg", t, &[face_with(0.1, emb(127))]);
    photo_with(&mut w, "c.jpg", t, &[face_with(0.1, stranger(1))]);
    let d = photo_with(&mut w, "d.jpg", t, &[]);
    for p in [a, b] {
        let f = face_of(&w, p, 0);
        people::name_face(&w.lib, &mut w.cat, f, "Sara", 1).unwrap();
    }
    MetadataService::new(&w.lib, &mut w.cat)
        .set_user_tags(d, &[TagPath::parse_lightroom("People|Bob").unwrap()])
        .unwrap();

    let r = report::report(&w.cat).unwrap();
    let rows: Vec<(&str, u64, u64)> = r
        .people
        .iter()
        .map(|p| (p.name.as_str(), p.photos, p.faces))
        .collect();
    assert_eq!(rows, [("Bob", 1, 0), ("Sara", 2, 2)]);
    assert_eq!(r.unnamed_photos, 2, "a and c");
    assert_eq!(r.unnamed_faces, 2);
}

#[test]
fn unnamed_faces_are_grouped_by_likeness() {
    let mut w = world(7);
    let t = Some(Y2020);
    // p0–p3: one person (p0 has them twice); p4, p5: another; p6: a face
    // like no other, and a small one of the first person (too small for
    // Name and find, but grouped).
    photo_with(
        &mut w,
        "p0.jpg",
        t,
        &[face_with(0.1, emb(128)), face_with(0.6, emb(127))],
    );
    for i in 1..4 {
        photo_with(
            &mut w,
            &format!("p{i}.jpg"),
            t,
            &[face_with(0.1, emb(126 + i % 2))],
        );
    }
    for i in 4..6 {
        photo_with(
            &mut w,
            &format!("p{i}.jpg"),
            t,
            &[face_with(0.1, stranger(0))],
        );
    }
    photo_with(
        &mut w,
        "p6.jpg",
        t,
        &[face_with(0.1, stranger(1)), small(face_with(0.6, emb(126)))],
    );

    let g = report::unnamed_groups(&w.cat, people::DEFAULT_MATCH).unwrap();
    let sizes: Vec<usize> = g.groups.iter().map(Vec::len).collect();
    assert_eq!(sizes, [5, 2], "biggest first");
    for grp in &g.groups {
        let mut photos: Vec<AssetId> = grp.iter().map(|f| f.asset_id).collect();
        photos.sort();
        photos.dedup();
        assert_eq!(photos.len(), grp.len(), "one face of a photo per group");
    }
    assert_eq!(g.alone.len(), 2, "p0's second face and p6's first");
    let total: usize = sizes.iter().sum::<usize>() + g.alone.len();
    assert_eq!(total, 9, "every unnamed face once");
}

#[test]
fn groups_are_stricter_than_a_loose_name_and_find() {
    let mut w = world(2);
    // 56% alike: Name and find set to its loosest would match them.
    photo_with(&mut w, "p0.jpg", None, &[face_with(0.1, emb(128))]);
    photo_with(&mut w, "p1.jpg", None, &[face_with(0.1, emb(100))]);
    let g = report::unnamed_groups(&w.cat, people::MATCH_RANGE.0).unwrap();
    assert!(g.groups.is_empty());
    assert_eq!(g.alone.len(), 2);
    assert_eq!(report::group_match(0.45), report::GROUP_MIN_MATCH);
    assert_eq!(report::group_match(0.70), 0.70);
}

#[test]
fn people_the_user_does_not_know_leave_the_list_and_can_come_back() {
    use keepsake_core::ai::faces::primary;
    use keepsake_core::ai::faces::strangers::{self, Strangers};
    let mut w = world(3);
    let before = hashes(&w.media);
    let t = Some(Y2020);
    // p0: Sara, and a stranger as big; p1: a stranger and a poster.
    let p0 = photo_with(
        &mut w,
        "p0.jpg",
        t,
        &[face_with(0.1, emb(128)), face_with(0.6, stranger(0))],
    );
    let p1 = photo_with(
        &mut w,
        "p1.jpg",
        t,
        &[face_with(0.1, stranger(0)), face_with(0.6, stranger(0))],
    );
    let sara = face_of(&w, p0, 0);
    people::name_face(&w.lib, &mut w.cat, sara, "Sara", 1).unwrap();
    let (beside, other, poster) = (face_of(&w, p0, 1), face_of(&w, p1, 0), face_of(&w, p1, 1));
    let primary_of_sara = |w: &World| primary::photos_of(&w.lib, &w.cat, "Sara").unwrap();
    assert!(primary_of_sara(&w).is_empty(), "too close to call");

    let ids = [beside, other];
    assert_eq!(strangers::dont_know(&w.lib, &mut w.cat, &ids).unwrap(), 2);
    assert_eq!(strangers::dont_know(&w.lib, &mut w.cat, &ids).unwrap(), 0);
    assert_eq!(people::not_faces(&w.lib, &mut w.cat, &[poster]).unwrap(), 1);
    let r = report::report(&w.cat).unwrap();
    assert_eq!((r.unnamed_faces, r.unnamed_photos), (0, 0));

    // Still faces of their photo, unlike the poster: Sara is not alone.
    let shown = |w: &World, p: AssetId| {
        let rows = w.cat.read(|tx| tx.faces().for_asset(p)).unwrap();
        let mut ids: Vec<i64> = Strangers::load(&w.lib)
            .unwrap()
            .reveal(rows)
            .iter()
            .map(|f| f.id)
            .collect();
        ids.sort_unstable();
        ids
    };
    assert_eq!(shown(&w, p0).len(), 2);
    assert_eq!(shown(&w, p1), [other]);
    assert!(primary_of_sara(&w).is_empty());

    // Searched again: not back in the list, and still known as a stranger.
    w.cat
        .write(|tx| {
            let again = [face_with(0.101, stranger(0)), face_with(0.6, stranger(0))];
            tx.faces().save_scan(p1, "m2", 1024, 768, &again, 4)
        })
        .unwrap();
    assert_eq!(report::report(&w.cat).unwrap().unnamed_faces, 0);
    assert_eq!(shown(&w, p1).len(), 1);

    // Put back: a face with no name. "Not a face" cannot be put back so.
    assert!(strangers::put_back(&w.lib, &mut w.cat, beside).unwrap());
    assert!(!strangers::put_back(&w.lib, &mut w.cat, beside).unwrap());
    assert!(!strangers::put_back(&w.lib, &mut w.cat, poster).unwrap());
    assert_eq!(report::report(&w.cat).unwrap().unnamed_faces, 1);

    // "Not a face" on a stranger: no longer a face of the photo.
    let id = shown(&w, p1)[0];
    people::not_a_face(&w.lib, &mut w.cat, id).unwrap();
    assert!(shown(&w, p1).is_empty());

    // A named face loses its name with it.
    assert_eq!(
        strangers::dont_know(&w.lib, &mut w.cat, &[sara]).unwrap(),
        1
    );
    assert_eq!(keywords_of(&mut w, p0), Vec::<String>::new());

    scan::delete_all(&w.lib, &mut w.cat).unwrap();
    assert_eq!(Strangers::load(&w.lib).unwrap(), Strangers::default());
    let originals = |h: Vec<(String, String)>| {
        h.into_iter()
            .filter(|(p, _)| !p.ends_with(".xmp"))
            .collect::<Vec<_>>()
    };
    assert_eq!(originals(hashes(&w.media)), originals(before));
}

#[test]
fn a_group_is_named_at_once_and_not_a_face_hides_several() {
    let mut w = world(4);
    let before = hashes(&w.media);
    let t = Some(Y2020);
    let p0 = photo_with(
        &mut w,
        "p0.jpg",
        t,
        &[face_with(0.1, emb(128)), face_with(0.6, emb(127))],
    );
    let p1 = photo_with(&mut w, "p1.jpg", t, &[face_with(0.1, emb(126))]);
    let p2 = photo_with(&mut w, "p2.jpg", t, &[face_with(0.1, stranger(0))]);
    let p3 = photo_with(&mut w, "p3.jpg", t, &[face_with(0.1, stranger(1))]);

    // Both of p0's faces ticked: only the first is named.
    let ticked = [face_of(&w, p0, 0), face_of(&w, p0, 1), face_of(&w, p1, 0)];
    let out = people::name_faces(&w.lib, &mut w.cat, &ticked, "  Sara ", 5).unwrap();
    assert_eq!((out.faces, out.photos), (2, 2));
    assert_eq!(keywords_of(&mut w, p0), ["People|Sara"]);
    assert_eq!(keywords_of(&mut w, p1), ["People|Sara"]);
    let row = |w: &World, f: i64| w.cat.read(|tx| tx.faces().get(f)).unwrap().unwrap();
    assert_eq!(row(&w, ticked[0]).state, FaceState::Confirmed);
    assert_eq!(row(&w, ticked[0]).person, Some(out.person));
    assert_eq!(row(&w, ticked[1]).state, FaceState::Unknown);
    // The same name, any case, is the same person.
    let f2 = face_of(&w, p2, 0);
    let again = people::name_faces(&w.lib, &mut w.cat, &[f2], "sara", 6).unwrap();
    assert_eq!(again.person, out.person);
    assert!(people::name_faces(&w.lib, &mut w.cat, &[ticked[1]], " ", 7).is_err());

    // Not a face: hidden for good, and no longer unnamed.
    let hide = [face_of(&w, p3, 0), ticked[1], face_of(&w, p2, 0)];
    assert_eq!(people::not_faces(&w.lib, &mut w.cat, &hide).unwrap(), 3);
    assert_eq!(people::not_faces(&w.lib, &mut w.cat, &hide).unwrap(), 0);
    assert_eq!(
        keywords_of(&mut w, p2),
        Vec::<String>::new(),
        "her name went with it"
    );
    let r = report::report(&w.cat).unwrap();
    assert_eq!(r.unnamed_faces, 0);
    assert_eq!(r.unnamed_photos, 0);
    assert_eq!(r.people[0].photos, 2);

    // The originals are untouched (only sidecars were written).
    let originals = |h: Vec<(String, String)>| {
        h.into_iter()
            .filter(|(p, _)| !p.ends_with(".xmp"))
            .collect::<Vec<_>>()
    };
    assert_eq!(originals(hashes(&w.media)), originals(before));
}

#[test]
fn a_persons_photos_are_told_apart_by_the_primary_face() {
    use keepsake_core::ai::faces::primary::{self, Choices};
    use keepsake_core::catalog::SearchQuery;
    let mut w = World::new(&["alone.jpg", "group.jpg", "behind.jpg"]);
    let before = hashes(&w.media);
    let ids = ["alone.jpg", "group.jpg", "behind.jpg"].map(|n| w.asset(n));
    let [alone, group, behind] = ids;
    let small = |x: f32| NewFace {
        h: 0.1,
        w: 0.07,
        ..new_face(x)
    };
    // Sara is always the face on the left.
    let sets = [
        vec![new_face(0.2)],
        vec![new_face(0.2), new_face(0.6)],
        vec![small(0.2), new_face(0.6)],
    ];
    for (id, set) in ids.iter().zip(&sets) {
        w.cat
            .write(|tx| tx.faces().save_scan(*id, "m", 1024, 768, set, 1))
            .unwrap();
        let faces = w.cat.read(|tx| tx.faces().for_asset(*id)).unwrap();
        let left = faces.iter().find(|f| f.face.x < 0.5).unwrap().id;
        w.cat
            .write(|tx| {
                let p = tx.faces().add_person("Sara", 2)?;
                tx.faces().set_person(left, Some((p, FaceState::Confirmed)))
            })
            .unwrap();
    }
    let of = |w: &World| primary::photos_of(&w.lib, &w.cat, "sara").unwrap();
    assert_eq!(of(&w), [alone], "the group is too close to call");
    assert!(primary::photos_of(&w.lib, &w.cat, "Nobody")
        .unwrap()
        .is_empty());

    // The user's choices win, also after the photo is searched again.
    let sara = |w: &World, id| {
        let faces = w.cat.read(|tx| tx.faces().for_asset(id)).unwrap();
        faces.iter().find(|f| f.face.x < 0.5).unwrap().id
    };
    primary::choose(&w.lib, &w.cat, behind, Some(sara(&w, behind))).unwrap();
    primary::choose(&w.lib, &w.cat, alone, None).unwrap();
    assert_eq!(of(&w), [behind]);
    w.cat
        .write(|tx| {
            tx.faces()
                .save_scan(behind, "m2", 1024, 768, &[small(0.201), new_face(0.6)], 4)
        })
        .unwrap();
    assert_eq!(of(&w), [behind]);
    assert!(
        primary::choose(&w.lib, &w.cat, alone, Some(sara(&w, behind))).is_err(),
        "a face of another photo"
    );

    // A search keeps to them, and to none.
    let found = |only: Vec<AssetId>| {
        let q = SearchQuery {
            only: Some(only),
            ..SearchQuery::default()
        };
        w.cat.read(|tx| tx.search().query(&q)).unwrap()
    };
    assert_eq!(found(of(&w)), [behind]);
    assert_eq!(found(vec![alone, group]).len(), 2);
    assert!(found(Vec::new()).is_empty());

    // Back to automatic; deleting all face data forgets the choices.
    primary::automatic(&w.lib, behind).unwrap();
    assert!(of(&w).is_empty());
    scan::delete_all(&w.lib, &mut w.cat).unwrap();
    assert_eq!(Choices::load(&w.lib).unwrap(), Choices::default());
    let originals = |h: Vec<(String, String)>| {
        h.into_iter()
            .filter(|(p, _)| !p.ends_with(".xmp"))
            .collect::<Vec<_>>()
    };
    assert_eq!(originals(hashes(&w.media)), originals(before));
}

// ── Match faces (ADR-096) ───────────────────────────────────────────────────

#[test]
fn unnamed_faces_are_matched_to_everyone_named_at_once() {
    let mut w = world(7);
    let t = Some(Y2020);
    // Sara and Tom (cosine 0) are named, each in one photo.
    let s0 = photo_with(&mut w, "p0.jpg", t, &[face_with(0.1, emb(128))]);
    let t0 = photo_with(&mut w, "p1.jpg", t, &[face_with(0.1, stranger(0))]);
    // New: both of them in one photo; Sara twice in one; a stranger to all;
    // someone as like Tom as Sara (0.5 each: under the cut-off); her, small;
    // and her, ten years on.
    let both = photo_with(
        &mut w,
        "p2.jpg",
        t,
        &[face_with(0.1, emb(126)), face_with(0.6, stranger(0))],
    );
    let twice = photo_with(
        &mut w,
        "p3.jpg",
        t,
        &[face_with(0.1, emb(112)), face_with(0.6, emb(125))],
    );
    let nobody = photo_with(&mut w, "p4.jpg", t, &[face_with(0.1, emb(0))]);
    photo_with(&mut w, "p5.jpg", t, &[small(face_with(0.1, emb(128)))]);
    let far = photo_with(
        &mut w,
        "p6.jpg",
        Some(Y2020 + 10 * YEAR),
        &[face_with(0.1, emb(128))],
    );
    let f = face_of(&w, s0, 0);
    let sara = people::name_face(&w.lib, &mut w.cat, f, "Sara", 1).unwrap();
    let f = face_of(&w, t0, 0);
    let tom = people::name_face(&w.lib, &mut w.cat, f, "Tom", 1).unwrap();

    let m = known::matches(&w.cat, people::DEFAULT_MATCH).unwrap();
    assert_eq!((m.unnamed, m.small), (7, 1));
    let ids = |m: &known::KnownFaces, person: i64| -> Vec<i64> {
        m.people
            .iter()
            .filter(|p| p.person.id == person)
            .flat_map(|p| p.faces.iter().map(|f| f.id))
            .collect()
    };
    // Sara first (more faces), most alike first; the better of the two.
    assert_eq!(m.people.len(), 2);
    assert_eq!(m.people[0].person.name, "Sara");
    assert_eq!(m.people[0].confirmed, 1);
    let (s1, s2) = (face_of(&w, both, 0), face_of(&w, twice, 1));
    let t1 = face_of(&w, both, 1);
    assert_eq!(ids(&m, sara), [s1, s2]);
    assert_eq!(ids(&m, tom), [t1]);
    assert!(m.people[0].faces[0].likeness.unwrap() > 0.9);
    // Not who is like nobody, nor her ten years on.
    for p in [nobody, far] {
        let f = face_of(&w, p, 0);
        assert!(!ids(&m, sara).contains(&f) && !ids(&m, tom).contains(&f));
    }
    // Looking stored nothing.
    assert!(suggested(&w, sara).is_empty());

    // The answers: one is Sara, the other is not.
    let n = known::answer(&w.lib, &mut w.cat, sara, &[s1], &[s2]).unwrap();
    assert_eq!(n, 1);
    assert!(keywords_of(&mut w, both).contains(&"People|Sara".to_owned()));
    assert!(!keywords_of(&mut w, twice).contains(&"People|Sara".to_owned()));
    let m = known::matches(&w.cat, people::DEFAULT_MATCH).unwrap();
    assert!(!ids(&m, sara).contains(&s2), "said not to be her");
    assert_eq!(ids(&m, tom), [t1], "still waiting");
    // Named since, or in a photo she is named in: left alone.
    assert_eq!(
        known::answer(&w.lib, &mut w.cat, tom, &[s1], &[]).unwrap(),
        0
    );
    assert_eq!(
        known::answer(&w.lib, &mut w.cat, sara, &[t1], &[]).unwrap(),
        0
    );
}

#[test]
fn a_face_as_like_two_people_is_not_offered_as_either() {
    let mut w = world(3);
    let t = Some(Y2020);
    // Two people who look much alike, and a face in between.
    let a = photo_with(&mut w, "p0.jpg", t, &[face_with(0.1, emb(128))]);
    let b = photo_with(&mut w, "p1.jpg", t, &[face_with(0.1, emb(112))]);
    photo_with(&mut w, "p2.jpg", t, &[face_with(0.1, emb(120))]);
    let f = face_of(&w, a, 0);
    people::name_face(&w.lib, &mut w.cat, f, "Sara", 1).unwrap();
    let m = known::matches(&w.cat, people::DEFAULT_MATCH).unwrap();
    assert_eq!(m.people.len(), 1, "only Sara is named: hers");
    let f = face_of(&w, b, 0);
    people::name_face(&w.lib, &mut w.cat, f, "Mona", 1).unwrap();
    let m = known::matches(&w.cat, people::DEFAULT_MATCH).unwrap();
    assert!(m.people.is_empty());
    assert_eq!(m.unnamed, 1);
}

// ── Names (ADR-097) ─────────────────────────────────────────────────────────

fn people_named(w: &World) -> Vec<String> {
    names::names(&w.cat)
        .unwrap()
        .into_iter()
        .map(|n| format!("{} {} {}", n.name, n.photos, n.faces))
        .collect()
}

/// Every sidecar's text, joined.
fn sidecars_text(dir: &std::path::Path) -> String {
    let mut out = String::new();
    let Ok(rd) = std::fs::read_dir(dir) else {
        return out;
    };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            out += &sidecars_text(&p);
        } else if p.extension().is_some_and(|x| x == "xmp") {
            out += &std::fs::read_to_string(&p).unwrap();
        }
    }
    out
}

#[test]
fn a_corrected_name_is_corrected_everywhere() {
    let mut w = world(4);
    let before = hashes(&w.media);
    let t = Some(Y2020);
    let a = photo_with(&mut w, "p0.jpg", t, &[face_with(0.1, emb(128))]);
    let b = photo_with(
        &mut w,
        "p1.jpg",
        t,
        &[face_with(0.1, emb(126)), face_with(0.6, stranger(0))],
    );
    // Only a "not Sarra" in this one, and only the keyword in the last.
    let c = photo_with(&mut w, "p2.jpg", t, &[face_with(0.1, stranger(0))]);
    let d = w.asset("p3.jpg");
    let (fa, fb, fc) = (face_of(&w, a, 0), face_of(&w, b, 0), face_of(&w, c, 0));
    people::name_face(&w.lib, &mut w.cat, fa, "Sarra", 1).unwrap();
    let id = people::name_face(&w.lib, &mut w.cat, fb, "Sarra", 1).unwrap();
    known::answer(&w.lib, &mut w.cat, id, &[], &[fc]).unwrap();
    let tag = |s: &str| TagPath::parse_lightroom(s).unwrap();
    MetadataService::new(&w.lib, &mut w.cat)
        .set_user_tags(d, &[tag("Holiday"), tag("People|sarra")])
        .unwrap();
    let mut picks = keepsake_core::face_video::load_picks(&w.lib, "Sarra").unwrap();
    picks.removed.insert("2020-01-01".into());
    keepsake_core::face_video::save_picks(&w.lib, &picks).unwrap();
    assert_eq!(people_named(&w), ["Sarra 3 2"]);
    assert!(sidecars_text(&w.lib.sidecars_dir()).contains("Sarra"));

    let mut seen = Vec::new();
    let out = names::rename(&w.lib, &mut w.cat, "Sarra", " Sara ", false, &mut |d, n| {
        seen.push((d, n))
    })
    .unwrap();
    assert_eq!((out.photos, out.failed.len()), (4, 0));
    assert_eq!(seen.last(), Some(&(4, 4)));
    assert_eq!(people_named(&w), ["Sara 3 2"]);
    assert_eq!(keywords_of(&mut w, a), ["People|Sara"]);
    assert_eq!(keywords_of(&mut w, d), ["Holiday", "People|Sara"]);
    // The same person: same id, and still not the one in c.
    let now = w
        .cat
        .read(|tx| tx.faces().person_named("sara"))
        .unwrap()
        .unwrap();
    assert_eq!((now.id, now.name.as_str()), (id, "Sara"));
    let text = sidecars_text(&w.lib.sidecars_dir());
    assert!(text.contains("Sara") && !text.to_lowercase().contains("sarra"));
    assert!(names::unfinished(&w.lib).unwrap().is_empty());
    let picks = keepsake_core::face_video::load_picks(&w.lib, "Sara").unwrap();
    assert!(picks.removed.contains("2020-01-01") && picks.person == "Sara");

    // Only the case.
    names::rename(&w.lib, &mut w.cat, "Sara", "SARA", false, &mut |_, _| {}).unwrap();
    assert_eq!(people_named(&w), ["SARA 3 2"]);
    assert_eq!(keywords_of(&mut w, a), ["People|SARA"]);
    let text = sidecars_text(&w.lib.sidecars_dir());
    assert!(text.contains("SARA") && !text.contains("Sara"));

    // A rebuild from the sidecars has the new name, and the photos are as
    // they were.
    rebuild(&mut w);
    assert_eq!(people_named(&w), ["SARA 3 2"]);
    assert_eq!(hashes(&w.media), before);

    for bad in ["", "  ", "A|B", "A/B"] {
        assert!(names::rename(&w.lib, &mut w.cat, "SARA", bad, false, &mut |_, _| {}).is_err());
    }
}

#[test]
fn two_spellings_become_one_person_only_when_asked() {
    let mut w = world(3);
    let t = Some(Y2020);
    let a = photo_with(&mut w, "p0.jpg", t, &[face_with(0.1, emb(128))]);
    let b = photo_with(&mut w, "p1.jpg", t, &[face_with(0.1, emb(126))]);
    let both = photo_with(
        &mut w,
        "p2.jpg",
        t,
        &[face_with(0.1, emb(125)), face_with(0.6, emb(124))],
    );
    let (fa, fb) = (face_of(&w, a, 0), face_of(&w, b, 0));
    let (f0, f1) = (face_of(&w, both, 0), face_of(&w, both, 1));
    let ali = people::name_face(&w.lib, &mut w.cat, fa, "Ali", 1).unwrap();
    let aly = people::name_face(&w.lib, &mut w.cat, fb, "Aly", 1).unwrap();
    people::name_face(&w.lib, &mut w.cat, f0, "Ali", 1).unwrap();
    // Said not to be Aly, and Ali's: once they are one, only the latter.
    known::answer(&w.lib, &mut w.cat, aly, &[], &[f1]).unwrap();
    people::name_face(&w.lib, &mut w.cat, f1, "Ali", 1).unwrap();
    assert_eq!(names::together(&w.cat, "Ali", "Aly").unwrap(), 0);

    let e = names::rename(&w.lib, &mut w.cat, "Aly", "ali", false, &mut |_, _| {});
    assert!(e.unwrap_err().to_string().contains("Ali already"));
    assert_eq!(people_named(&w), ["Ali 2 3", "Aly 1 1"], "nothing changed");

    names::rename(&w.lib, &mut w.cat, "Aly", "ali", true, &mut |_, _| {}).unwrap();
    assert_eq!(people_named(&w), ["Ali 3 4"]);
    assert_eq!(keywords_of(&mut w, b), ["People|Ali"]);
    let f = w.cat.read(|tx| tx.faces().get(fb)).unwrap().unwrap();
    assert_eq!((f.person, f.state), (Some(ali), FaceState::Confirmed));
    assert!(w
        .cat
        .read(|tx| tx.faces().rejected_for(f1))
        .unwrap()
        .is_empty());
}

#[test]
fn a_change_of_name_cut_short_is_finished() {
    let mut w = world(2);
    let t = Some(Y2020);
    let a = photo_with(&mut w, "p0.jpg", t, &[face_with(0.1, emb(128))]);
    let b = photo_with(&mut w, "p1.jpg", t, &[face_with(0.1, emb(126))]);
    for p in [a, b] {
        let f = face_of(&w, p, 0);
        people::name_face(&w.lib, &mut w.cat, f, "Tm", 1).unwrap();
    }
    // As left when Keepsake is closed after the person and one photo.
    let left = [names::NameChange {
        from: "Tm".into(),
        to: "Tom".into(),
        photos: vec![a, b],
    }];
    std::fs::write(
        w.lib.recipes_dir().join("name-changes.json"),
        serde_json::to_vec(&left).unwrap(),
    )
    .unwrap();
    w.cat
        .write(|tx| tx.faces().rename_person("Tm", "Tom"))
        .unwrap();
    let change = keepsake_core::metadata::Change::RenamePerson {
        from: "Tm".into(),
        to: "Tom".into(),
    };
    MetadataService::new(&w.lib, &mut w.cat)
        .change(a, &change)
        .unwrap();
    assert_eq!(names::unfinished(&w.lib).unwrap(), left);

    let out = names::finish(&w.lib, &mut w.cat, &mut |_, _| {}).unwrap();
    assert_eq!((out.photos, out.failed.len()), (2, 0));
    assert_eq!(people_named(&w), ["Tom 2 2"]);
    assert!(names::unfinished(&w.lib).unwrap().is_empty());
    assert!(!sidecars_text(&w.lib.sidecars_dir()).contains("Tm"));
}

#[test]
fn a_name_that_is_several_people_is_split() {
    use keepsake_core::ai::faces::split;
    let mut w = world(6);
    let t = Some(Y2020);
    // "The kids" are a girl (p0, p1, p3, p4) and a boy (p2, p3), and Mum is
    // in p0 too.
    let mum = |x| face_with(x, emb(0));
    let p0 = photo_with(&mut w, "p0.jpg", t, &[face_with(0.1, emb(128)), mum(0.6)]);
    let p1 = photo_with(&mut w, "p1.jpg", t, &[face_with(0.1, emb(126))]);
    let p2 = photo_with(&mut w, "p2.jpg", t, &[face_with(0.1, stranger(0))]);
    let p3 = photo_with(
        &mut w,
        "p3.jpg",
        t,
        &[face_with(0.1, emb(127)), face_with(0.6, stranger(0))],
    );
    let p4 = photo_with(&mut w, "p4.jpg", t, &[face_with(0.1, emb(125))]);
    let before = hashes(&w.media);
    let f = |w: &World, p, n| face_of(w, p, n);
    let (g0, g1, b2, g3, b3, g4) = (
        f(&w, p0, 0),
        f(&w, p1, 0),
        f(&w, p2, 0),
        f(&w, p3, 0),
        f(&w, p3, 1),
        f(&w, p4, 0),
    );
    for id in [g0, g1, b2, g3, b3, g4] {
        people::name_face(&w.lib, &mut w.cat, id, "The kids", 1).unwrap();
    }
    let m = f(&w, p0, 1);
    people::name_face(&w.lib, &mut w.cat, m, "Mum", 1).unwrap();
    let ids = |v: &[keepsake_core::catalog::FaceRow]| -> Vec<i64> {
        let mut v: Vec<i64> = v.iter().map(|f| f.id).collect();
        v.sort();
        v
    };
    let look = |w: &World| {
        split::split(
            &w.cat,
            "the KIDS",
            people::DEFAULT_MATCH,
            split::DEFAULT_ALIKE,
        )
        .unwrap()
        .unwrap()
    };

    // Two groups; nobody named looks like them.
    let s = look(&w);
    assert_eq!((s.faces, s.photos, s.like.len()), (6, 5, 0));
    assert_eq!(s.rest.groups.len(), 2);
    assert_eq!(ids(&s.rest.groups[0]), {
        let mut v = vec![g0, g1, g3, g4];
        v.sort();
        v
    });
    assert_eq!(ids(&s.rest.groups[1]), {
        let mut v = vec![b2, b3];
        v.sort();
        v
    });

    // Two of the girl's are named: her others are offered as her, and Mum
    // keeps her name in the photo.
    people::name_faces(&w.lib, &mut w.cat, &[g0, g1], "Sara", 2).unwrap();
    assert_eq!(keywords_of(&mut w, p0), ["People|Mum", "People|Sara"]);
    assert_eq!(keywords_of(&mut w, p1), ["People|Sara"]);
    let s = look(&w);
    assert_eq!((s.faces, s.photos), (4, 3));
    assert_eq!(s.like.len(), 1);
    assert_eq!(s.like[0].person.name, "Sara");
    assert_eq!(ids(&s.like[0].faces), {
        let mut v = vec![g3, g4];
        v.sort();
        v
    });

    // The photo of both has one of them corrected, then the other.
    people::name_faces(&w.lib, &mut w.cat, &[g3, g4], "Sara", 2).unwrap();
    assert_eq!(keywords_of(&mut w, p3), ["People|Sara", "People|The kids"]);
    people::name_faces(&w.lib, &mut w.cat, &[b2, b3], "Tom", 2).unwrap();
    assert_eq!(keywords_of(&mut w, p3), ["People|Sara", "People|Tom"]);
    let s = look(&w);
    assert_eq!((s.faces, s.photos), (0, 0));
    assert!(split::split(&w.cat, "Nobody", 0.55, 0.65)
        .unwrap()
        .is_none());

    // A rebuild from the sidecars has the new names; the photos are as they
    // were.
    rebuild(&mut w);
    assert_eq!(keywords_of(&mut w, p0), ["People|Mum", "People|Sara"]);
    let after = hashes(&w.media);
    for h in &before {
        assert!(after.contains(h), "{} was changed", h.0);
    }
}
