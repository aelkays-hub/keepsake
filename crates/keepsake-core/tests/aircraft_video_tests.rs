//! Aircraft videos (ADR-090): the photos found by their keywords, the
//! user's picks saved, and the video made, with its line of text (when
//! ffmpeg is in `vendor/`).

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::ai::aircraft::planes::Plane;
use keepsake_core::aircraft_video::{self, render, Looks, Per};
use keepsake_core::catalog::{
    AircraftOf, AssetId, AssetTag, CaptureTime, Catalog, CatalogError, MediaKind, SearchQuery,
    TagPath, TagSource, VolumeKind,
};
use keepsake_core::face_video::render::part_path;
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
use keepsake_core::render::film::Quality;
use keepsake_core::render::{Cache, RenderTools};

const YEAR: i64 = 365 * 86_400_000;
/// 2020-01-01 12:00 UTC.
const START: i64 = 1_577_880_000_000;

struct World {
    tmp: tempfile::TempDir,
    lib: Library,
    cat: Catalog,
    media: PathBuf,
    ids: Vec<AssetId>,
}

/// A photo for each of `named`: a red plane on blue, a year apart.
fn world(named: &[&[&str]]) -> World {
    let tmp = tempfile::tempdir().unwrap();
    let lib = Library::create(&tmp.path().join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    let media = tmp.path().join("media");
    std::fs::create_dir_all(&media).unwrap();
    let img = RgbImage::from_fn(600, 400, |x, y| {
        let on = (150..450).contains(&x) && (160..240).contains(&y);
        Rgb(if on { [200, 40, 40] } else { [60, 90, 160] })
    });
    let jpeg = keepsake_core::render::still::encode_jpeg(&DynamicImage::ImageRgb8(img)).unwrap();
    for i in 0..named.len() {
        // Not the same file twice: a comment after the picture's end.
        let mut bytes = jpeg.clone();
        bytes.push(i as u8);
        std::fs::write(media.join(format!("DSC0{i}.jpg")), bytes).unwrap();
    }
    let kind = VolumeKind::External;
    add_volume(&mut cat, &lib, "Media", kind, &media, true, None).unwrap();
    let mut ids = Vec::new();
    for (i, tags) in named.iter().enumerate() {
        let path = std::fs::canonicalize(media.join(format!("DSC0{i}.jpg"))).unwrap();
        let id = lib.locate(&cat, &path).unwrap().unwrap().asset_id;
        cat.write(|tx| {
            let mut a = tx.assets().require(id)?;
            a.capture = Some(CaptureTime {
                utc_ms: START + i as i64 * YEAR,
                utc_offset_min: Some(0),
            });
            tx.assets().update(&a)?;
            let tags = tags
                .iter()
                .map(|t| {
                    Ok(AssetTag {
                        path: TagPath::parse_lightroom(&format!("Aircraft|{t}"))?,
                        source: TagSource::User,
                        confidence: None,
                    })
                })
                .collect::<Result<Vec<_>, CatalogError>>()?;
            tx.tags().set_for_asset(id, TagSource::User, &tags)?;
            Ok::<_, CatalogError>(())
        })
        .unwrap();
        ids.push(id);
    }
    World {
        tmp,
        lib,
        cat,
        media,
        ids,
    }
}

const KLM: &str = "Airline|KLM";
const B747: &str = "Type|Boeing 747";

fn klm() -> World {
    world(&[
        &["Registration|PH-BFA", KLM, B747],
        &["Registration|PH-BFA", "Airline|Other", B747],
        &["Registration|PH-BFB", KLM, "Type|Boeing 777"],
        // Which is which is not known.
        &["Registration|PH-BFA", "Registration|PH-BFC", KLM, B747],
        &[KLM, B747],
    ])
}

fn some(s: &str) -> Option<String> {
    Some(s.into())
}

#[test]
fn photos_are_found_at_each_level_by_what_is_named_on_them() {
    let w = klm();
    let find = |of: AircraftOf| {
        let (p, unused) = w
            .cat
            .read(|tx| tx.aircraft_report().photos_of(&of))
            .unwrap();
        (
            p.iter().map(|p| p.asset).collect::<Vec<_>>(),
            unused.two_registrations,
        )
    };
    let of = AircraftOf::default;
    let one = AircraftOf {
        registration: some("PH-BFA"),
        ..of()
    };
    assert_eq!(find(one), (vec![w.ids[0], w.ids[1]], 1));
    // With another airline later: not in KLM's.
    let airline = AircraftOf {
        airline: some("KLM"),
        ..of()
    };
    assert_eq!(find(airline.clone()), (vec![w.ids[0], w.ids[2]], 1));
    let within = AircraftOf {
        aircraft_type: some("Boeing 747"),
        ..airline
    };
    assert_eq!(find(within), (vec![w.ids[0]], 1));
    let kind = AircraftOf {
        aircraft_type: some("Boeing 747"),
        ..of()
    };
    assert_eq!(find(kind).0, vec![w.ids[0], w.ids[1]]);
}

#[test]
fn the_photos_not_used_are_counted_as_the_library_shows_them() {
    let mut w = klm();
    let undated = w.ids[1];
    w.cat
        .write(|tx| {
            let mut a = tx.assets().require(undated)?;
            a.capture = None;
            tx.assets().update(&a)
        })
        .unwrap();
    let of = AircraftOf {
        registration: some("PH-BFA"),
        ..Default::default()
    };
    let (photos, unused) = w
        .cat
        .read(|tx| tx.aircraft_report().photos_of(&of))
        .unwrap();
    assert_eq!(photos.len(), 1);
    assert_eq!((unused.undated, unused.two_registrations), (1, 1));
    let shown = |undated, two_registrations| {
        let q = SearchQuery {
            tags: vec!["Aircraft|Registration|PH-BFA".into()],
            kind: Some(MediaKind::Photo),
            undated,
            two_registrations,
            ..Default::default()
        };
        w.cat.read(|tx| tx.search().query(&q)).unwrap()
    };
    assert_eq!(shown(true, false), vec![undated]);
    assert_eq!(shown(false, true), vec![w.ids[3]]);
}

#[test]
fn picks_are_saved_for_each_choice_of_aircraft() {
    let w = klm();
    let of = AircraftOf {
        airline: some("KLM"),
        ..Default::default()
    };
    let mut p = aircraft_video::load_picks(&w.lib, &of).unwrap();
    assert_eq!(p.per(), Per::Aircraft);
    p.per = Some(Per::Year);
    p.removed.insert("PH-BFB 2022".into());
    p.chosen.insert("PH-BFA 2020".into(), w.ids[0]);
    aircraft_video::save_picks(&w.lib, &p).unwrap();
    assert_eq!(aircraft_video::load_picks(&w.lib, &of).unwrap(), p);
    let other = AircraftOf {
        aircraft_type: some("KLM"),
        ..Default::default()
    };
    let q = aircraft_video::load_picks(&w.lib, &other).unwrap();
    assert!(q.removed.is_empty(), "a type of that name is another video");
}

#[test]
fn the_video_has_every_plane_in_the_same_place_and_its_line() {
    let tools = RenderTools::discover();
    if !tools.ffmpeg.is_file() {
        eprintln!("skipped: no ffmpeg in vendor/");
        return;
    }
    let mut w = klm();
    let cache = Cache::new(w.tmp.path().join("cache"));
    let before = std::fs::read(w.media.join("DSC00.jpg")).unwrap();
    let mut known = Looks::new();
    let mut find = |_: &DynamicImage| {
        Ok(vec![Plane {
            x: 150.0,
            y: 160.0,
            w: 300.0,
            h: 80.0,
            score: 0.9,
        }])
    };
    // No thumbnail yet: passed over, and still in the video, whole.
    let go = AtomicBool::new(false);
    let ids = w.ids.clone();
    aircraft_video::look_at(
        &mut w.cat,
        &cache,
        &ids,
        &mut find,
        &mut known,
        &mut |_, _| {},
        &go,
    )
    .unwrap();
    assert!(known.is_empty());
    let input = |asset, plane, caption: &str| render::Input {
        asset,
        plane,
        caption: caption.into(),
    };
    let box_ = Some([0.25, 0.4, 0.5, 0.2]);
    let inputs = [
        input(w.ids[0], box_, "PH-BFA · KLM · 1 January 2020"),
        input(AssetId::new_random(), box_, "gone"),
        input(w.ids[2], box_, ""),
    ];
    let out = w.tmp.path().join("KLM.mp4");
    let make = |w: &mut World, stop: &AtomicBool| {
        render::make(
            &mut w.cat,
            &w.lib,
            &cache,
            &tools,
            &inputs,
            1.0,
            Quality::Hd,
            &out,
            &mut |_, _| {},
            stop,
        )
    };
    assert!(make(&mut w, &AtomicBool::new(true)).is_err());
    assert!(
        !out.exists() && !part_path(&out).exists(),
        "nothing is left"
    );
    let made = make(&mut w, &go).unwrap();
    assert_eq!((made.pictures, made.skipped), (2, 1));
    assert!(!made.no_text);
    assert!(!part_path(&out).exists());
    let tmp = cache.root().join(".tmp");
    let left = std::fs::read_dir(tmp).map_or(0, |d| d.count());
    assert_eq!(left, 0, "no caption file is left");

    // The first frame, and one of the second picture.
    let frame = |at: &str| {
        let png = w.tmp.path().join(format!("{at}.png"));
        let ok = std::process::Command::new(&tools.ffmpeg)
            .args(["-v", "error", "-y", "-ss", at, "-i"])
            .arg(&out)
            .args(["-frames:v", "1"])
            .arg(&png)
            .status()
            .unwrap();
        assert!(ok.success());
        image::open(&png).unwrap().to_rgb8()
    };
    let (a, b) = (frame("0"), frame("1.8"));
    assert_eq!(a.dimensions(), (1920, 1080));
    for f in [&a, &b] {
        let p = f.get_pixel(960, 540).0;
        assert!(p[0] > 150 && p[2] < 90, "the plane is in the middle: {p:?}");
        let p = f.get_pixel(60, 60).0;
        assert!(p[2] > 120 && p[0] < 100, "sky, not black: {p:?}");
    }
    let white = |f: &RgbImage| {
        f.enumerate_pixels()
            .filter(|(x, y, p)| *x < 900 && *y > 980 && p.0.iter().all(|v| *v > 220))
            .count()
    };
    assert!(white(&a) > 500, "the line is there: {}", white(&a));
    assert_eq!(white(&b), 0);
    if let Ok(p) = std::env::var("KEEP_FRAME") {
        a.save(p).unwrap();
    }
    assert_eq!(before, std::fs::read(w.media.join("DSC00.jpg")).unwrap());
}
