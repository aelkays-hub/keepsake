//! The face video (ADR-077): a person's photos by day, the best of each
//! day, the user's picks saved between visits, and the video itself
//! (when ffmpeg is in `vendor/`).

mod common;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::ai::faces::{self, align::TEMPLATE, people, EMBEDDING_LEN};
use keepsake_core::catalog::{AiAnalysis, AssetId, CaptureTime, Catalog, NewFace, VolumeKind};
use keepsake_core::face_video::{self, render, FaceVideoError, Picks};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
use keepsake_core::render::film::Quality;
use keepsake_core::render::{Cache, RenderTools, Variant};

const DAY: i64 = 86_400_000;
/// 2020-01-01 12:00 UTC.
const Y2020: i64 = 1_577_880_000_000;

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

/// A 1024 × 768 picture with the template face, `k` times its size, at
/// (400, 200): light dots on a mid grey.
fn face_picture(k: f32) -> (RgbImage, [[f32; 2]; 5]) {
    let lm = TEMPLATE.map(|[x, y]| [400.0 + x * k, 200.0 + y * k]);
    let mut img = RgbImage::from_pixel(1024, 768, Rgb([110, 100, 95]));
    for [x, y] in lm {
        for dy in -8i32..=8 {
            for dx in -8i32..=8 {
                img.put_pixel(
                    (x as i32 + dx) as u32,
                    (y as i32 + dy) as u32,
                    Rgb([240; 3]),
                );
            }
        }
    }
    (img, lm)
}

impl World {
    fn new(names: &[&str]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        let lib = Library::create(&root.join("lib")).unwrap();
        let mut cat = lib.open_catalog().unwrap();
        let media = root.join("media");
        std::fs::create_dir_all(&media).unwrap();
        let (img, _) = face_picture(3.0);
        for name in names {
            // The name after the picture: each file has its own previews.
            let mut bytes = jpeg(&DynamicImage::ImageRgb8(img.clone()));
            bytes.extend(name.as_bytes());
            std::fs::write(media.join(name), bytes).unwrap();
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

    /// Give `id` the 1024 × 768 face picture as its thumbnail and preview.
    fn pictures(&mut self, id: AssetId) {
        let hash = keepsake_core::render::source::source_hash(&self.cat, id)
            .unwrap()
            .unwrap();
        let (img, _) = face_picture(3.0);
        let bytes = jpeg(&DynamicImage::ImageRgb8(img));
        for v in [Variant::Thumb1024, Variant::Preview2560] {
            self.cache
                .put_bytes(&mut self.cat, &hash, v, &bytes)
                .unwrap();
        }
    }

    /// `name`, taken at `at`, with these faces (the first is the person's).
    fn photo(&mut self, name: &str, at: Option<i64>, faces_in: &[NewFace]) -> AssetId {
        let id = self.asset(name);
        self.cat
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

    fn name_first_face(&mut self, photo: AssetId, name: &str) -> i64 {
        let mut f = self.cat.read(|tx| tx.faces().for_asset(photo)).unwrap();
        f.sort_by(|a, b| a.face.x.total_cmp(&b.face.x));
        people::name_face(&self.lib, &mut self.cat, f[0].id, name, 1).unwrap()
    }
}

/// The face picture's face as stored (0–1 of 1024 × 768), moved across by
/// `x` (0–1) and as wide as `w` (0–1).
fn the_face(x: f32, w: f32) -> NewFace {
    let (_, lm) = face_picture(3.0);
    NewFace {
        x: 400.0 / 1024.0 + x,
        y: 200.0 / 768.0,
        w,
        h: w * 1.3,
        landmarks: lm.map(|[px, py]| [px / 1024.0 + x, py / 768.0]),
        score: 0.95,
        embedding: vec![1; EMBEDDING_LEN],
        emb_scale: 0.01,
    }
}

use keepsake_core::ai::faces::strangers::Strangers;

fn scored(w: &mut World, person: i64) -> Vec<face_video::Scored> {
    face_video::photos(
        &mut w.cat,
        &w.cache,
        person,
        &Strangers::default(),
        &mut HashMap::new(),
        &mut |_, _| {},
        &AtomicBool::new(false),
    )
    .unwrap()
}

#[test]
fn each_day_gets_the_best_photo_and_alone_comes_first() {
    let names = [
        "alone.jpg",
        "group.jpg",
        "next.jpg",
        "undated.jpg",
        "later.jpg",
    ];
    let mut w = World::new(&names);
    // Day one: alone, and with someone else as big; day two: alone; and
    // one with no date.
    let alone = w.photo("alone.jpg", Some(Y2020), &[the_face(0.0, 0.2)]);
    let group = w.photo(
        "group.jpg",
        Some(Y2020 + 3_600_000),
        &[the_face(0.0, 0.2), the_face(0.4, 0.2)],
    );
    let next = w.photo("next.jpg", Some(Y2020 + DAY), &[the_face(0.0, 0.2)]);
    let undated = w.photo("undated.jpg", None, &[the_face(0.0, 0.2)]);
    // In another month, to be left out of the days below.
    let later = w.photo("later.jpg", Some(Y2020 + 60 * DAY), &[the_face(0.0, 0.2)]);
    let sara = w.name_first_face(alone, "Sara");
    for p in [group, next, undated, later] {
        assert_eq!(w.name_first_face(p, "Sara"), sara);
    }
    for p in [alone, group, next, later] {
        w.pictures(p);
    }

    let mut s = scored(&mut w, sara);
    assert_eq!(s.len(), 5, "the undated photo is in");
    let g = s.iter().find(|x| x.asset() == group).unwrap();
    assert_eq!(g.photo.others, 1);
    assert!(
        g.parts.quality.is_some(),
        "a day with a choice is looked at"
    );
    let n = s.iter().find(|x| x.asset() == next).unwrap();
    assert!(
        n.parts.quality.is_some(),
        "alone on its day, but not in its month: a photo a year chooses there"
    );
    let n = s.iter().find(|x| x.asset() == later).unwrap();
    assert!(
        n.parts.quality.is_none(),
        "the only photo of its month is not"
    );

    s.retain(|x| x.asset() != later);
    let days = face_video::days(s, &Picks::default());
    let dates: Vec<String> = days.iter().map(|d| d.date.clone()).collect();
    assert_eq!(
        dates,
        [
            face_video::undated_key(undated),
            "2020-01-01".into(),
            "2020-01-02".into()
        ],
        "the photo with no date first"
    );
    assert!(days[0].undated && !days[1].undated);
    assert_eq!(days[1].photos.len(), 2);
    assert_eq!(days[1].photo().asset(), alone);
    assert!(!days[0].included, "not in the film strip: not in the video");
    assert!(days[1..].iter().all(|d| d.included && !d.chosen_by_user));
}

#[test]
fn only_photos_mostly_of_the_person_are_used_unless_all_are_asked_for() {
    let names = [
        "alone.jpg",
        "group.jpg",
        "crowd.jpg",
        "strip.jpg",
        "pool.jpg",
    ];
    let mut w = World::new(&names);
    // Someone nearer the camera beside her.
    let two = [the_face(0.0, 0.2), the_face(0.25, 0.3)];
    // Day one: alone and in a group; day two: only in a group; and two
    // groups with no date.
    let alone = w.photo("alone.jpg", Some(Y2020), &[the_face(0.0, 0.2)]);
    let group = w.photo("group.jpg", Some(Y2020 + 3_600_000), &two);
    let crowd = w.photo("crowd.jpg", Some(Y2020 + DAY), &two);
    let strip = w.photo("strip.jpg", None, &two);
    let pool = w.photo("pool.jpg", None, &two);
    let sara = w.name_first_face(alone, "Sara");
    for p in [group, crowd, strip, pool] {
        w.name_first_face(p, "Sara");
    }
    let primary: HashSet<AssetId> = faces::primary::photos_of(&w.lib, &w.cat, "Sara")
        .unwrap()
        .into_iter()
        .collect();
    assert_eq!(primary, HashSet::from([alone]));
    let s = scored(&mut w, sara);
    let used = |picks: &Picks| {
        let (v, left) = face_video::usable(s.clone(), &primary, picks);
        (
            v.iter().map(|x| x.asset()).collect::<HashSet<AssetId>>(),
            left,
        )
    };

    assert_eq!(used(&Picks::default()), (HashSet::from([alone]), 1));
    // Picked by hand: they stay.
    let mut picks = Picks {
        undated_order: vec![strip],
        ..Picks::default()
    };
    picks.chosen.insert("2020-01-02".into(), crowd);
    assert_eq!(used(&picks), (HashSet::from([alone, crowd, strip]), 0));
    let all = Picks {
        all_photos: true,
        ..Picks::default()
    };
    assert_eq!(
        used(&all),
        (HashSet::from([alone, group, crowd, strip, pool]), 0)
    );
}

#[test]
fn only_photos_with_no_date_in_the_film_strip_are_in_the_video_in_its_order() {
    let names = ["dated.jpg", "a.jpg", "b.jpg", "c.jpg"];
    let mut w = World::new(&names);
    let dated = w.photo("dated.jpg", Some(Y2020), &[the_face(0.0, 0.2)]);
    let c = w.photo("c.jpg", None, &[the_face(0.0, 0.2)]);
    let a = w.photo("a.jpg", None, &[the_face(0.0, 0.2)]);
    let b = w.photo("b.jpg", None, &[the_face(0.0, 0.2)]);
    let sara = w.name_first_face(dated, "Sara");
    for p in [a, b, c] {
        w.name_first_face(p, "Sara");
    }
    let order = |days: &[face_video::Day]| -> Vec<AssetId> {
        days.iter().map(|d| d.photo().asset()).collect()
    };

    // None in the film strip yet: offered by file name, none in the video.
    let days = face_video::days(scored(&mut w, sara), &Picks::default());
    assert_eq!(order(&days), [a, b, c, dated]);
    let state = |days: &[face_video::Day]| -> Vec<(bool, bool)> {
        days.iter().map(|d| (d.placed, d.included)).collect()
    };
    assert_eq!(
        state(&days),
        [
            (false, false),
            (false, false),
            (false, false),
            (false, true)
        ]
    );

    // c then a dragged into the strip: first, in that order; b stays out.
    let mut picks = Picks {
        undated_order: vec![c, a],
        ..Picks::default()
    };
    let days = face_video::days(scored(&mut w, sara), &picks);
    assert_eq!(order(&days), [c, a, b, dated]);
    assert_eq!(
        state(&days),
        [(true, true), (true, true), (false, false), (false, true)]
    );

    // A From date leaves out every photo with no date, still in the strip.
    picks.from = Some("2019-01-01".into());
    let days = face_video::days(scored(&mut w, sara), &picks);
    assert_eq!(
        state(&days),
        [(true, false), (true, false), (false, false), (false, true)]
    );
}

#[test]
fn picks_remove_days_choose_photos_and_are_saved() {
    let names = ["a.jpg", "b.jpg", "c.jpg", "d.jpg"];
    let mut w = World::new(&names);
    let a = w.photo("a.jpg", Some(Y2020), &[the_face(0.0, 0.2)]);
    let b = w.photo("b.jpg", Some(Y2020 + 60_000), &[the_face(0.0, 0.1)]);
    let c = w.photo("c.jpg", Some(Y2020 + DAY), &[the_face(0.0, 0.2)]);
    let d = w.photo("d.jpg", Some(Y2020 + 2 * DAY), &[the_face(0.0, 0.2)]);
    let sara = w.name_first_face(a, "Sara");
    for p in [b, c, d] {
        w.name_first_face(p, "Sara");
    }
    let originals: Vec<Vec<u8>> = names
        .iter()
        .map(|n| std::fs::read(w.media.join(n)).unwrap())
        .collect();

    let mut picks = face_video::load_picks(&w.lib, "Sara").unwrap();
    assert_eq!(
        picks,
        Picks {
            person: "Sara".into(),
            ..Picks::default()
        }
    );
    picks.chosen.insert("2020-01-01".into(), b);
    picks.removed.insert("2020-01-02".into());
    picks.to = Some("2020-01-02".into());
    picks.seconds_per_day = Some(0.5);
    face_video::save_picks(&w.lib, &picks).unwrap();
    // Saved in the library's recipes folder, found whatever the name's case.
    let path = face_video::picks_path(&w.lib, "SARA ");
    assert!(
        path.starts_with(w.lib.recipes_dir()) && path.exists(),
        "{path:?}"
    );
    let again = face_video::load_picks(&w.lib, "sara").unwrap();
    assert_eq!(again, picks);

    let days = face_video::days(scored(&mut w, sara), &again);
    assert_eq!(days.len(), 3);
    assert_eq!(days[0].photo().asset(), b);
    assert!(days[0].chosen_by_user && days[0].included);
    assert!(days[1].removed && !days[1].included);
    assert!(!days[2].removed && !days[2].included, "after the range");

    // A chosen photo no longer the person's falls back to the best.
    let mut gone = again.clone();
    gone.chosen.insert("2020-01-03".into(), a);
    let days = face_video::days(scored(&mut w, sara), &gone);
    assert_eq!(days[2].photo().asset(), d);
    assert!(!days[2].chosen_by_user);

    for (n, before) in names.iter().zip(originals) {
        assert_eq!(
            std::fs::read(w.media.join(n)).unwrap(),
            before,
            "{n} changed"
        );
    }
}

fn tools() -> Option<RenderTools> {
    let (t, ffmpeg) = common::media::tools()?;
    Some(RenderTools {
        exiftool: t.exiftool,
        ffprobe: t.ffprobe,
        ffmpeg,
        dcraw: PathBuf::from("none"),
    })
}

#[test]
fn the_video_is_made_and_a_stopped_one_leaves_nothing() {
    let Some(tools) = tools() else {
        eprintln!("skipped: no ffmpeg in vendor/");
        return;
    };
    let names = ["a.jpg", "b.jpg", "c.jpg"];
    let mut w = World::new(&names);
    let mut inputs = Vec::new();
    for (i, n) in names.iter().enumerate() {
        let id = w.photo(n, Some(Y2020 + i as i64 * DAY), &[the_face(0.0, 0.2)]);
        w.pictures(id);
        inputs.push(render::Input {
            asset: id,
            landmarks: the_face(0.0, 0.2).landmarks,
        });
    }
    let out = w._tmp.path().join("Sara 2020.mp4");
    let mut steps = Vec::new();
    let made = render::make(
        &mut w.cat,
        &w.lib,
        &w.cache,
        &tools,
        &inputs,
        0.2,
        Quality::Hd,
        true,
        true,
        &out,
        &mut |d, t| steps.push((d, t)),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!((made.days, made.skipped), (3, 0));
    assert!((made.seconds - 0.6).abs() < 0.01);
    assert_eq!(steps.last(), Some(&(3, 3)));
    assert!(out.exists() && !render::part_path(&out).exists());

    // ffprobe: square, 1080, 18 frames, no sound.
    let probe = std::process::Command::new(&tools.ffprobe)
        .args([
            "-v",
            "error",
            "-count_frames",
            "-show_entries",
            "stream=codec_type,width,height,nb_read_frames",
            "-of",
            "csv=p=0",
        ])
        .arg(&out)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&probe.stdout).trim().to_owned();
    assert_eq!(text, "video,1080,1080,18", "{text}");

    // Stopped before it starts: no video, no unfinished file.
    let out2 = w._tmp.path().join("stopped.mp4");
    let r = render::make(
        &mut w.cat,
        &w.lib,
        &w.cache,
        &tools,
        &inputs,
        0.2,
        Quality::FourK,
        true,
        true,
        &out2,
        &mut |_, _| {},
        &AtomicBool::new(true),
    );
    assert!(matches!(r, Err(FaceVideoError::Cancelled)), "{r:?}");
    assert!(!out2.exists() && !render::part_path(&out2).exists());
}

#[test]
fn copies_of_a_photo_with_no_date_show_once() {
    let names = ["dated.jpg", "a.jpg", "a copy.jpg", "b.jpg"];
    let mut w = World::new(&names);
    let dated = w.photo("dated.jpg", Some(Y2020), &[the_face(0.0, 0.2)]);
    let copy = w.photo("a copy.jpg", None, &[the_face(0.0, 0.2)]);
    let a = w.photo("a.jpg", None, &[the_face(0.0, 0.2)]);
    let b = w.photo("b.jpg", None, &[the_face(0.0, 0.2)]);
    let sara = w.name_first_face(dated, "Sara");
    for p in [a, copy, b] {
        w.name_first_face(p, "Sara");
    }
    // a and its copy are the same picture (their AI analysis: one
    // difference hash); b another.
    for (p, dhash) in [
        (a, 0x00ff_00ff_00ff_00ffu64),
        (copy, 0x00ff_00ff_00ff_00fe),
        (b, !0x00ff_00ff_00ff_00ffu64),
    ] {
        w.cat
            .write(|tx| {
                tx.ai().put_analysis(&AiAnalysis {
                    asset_id: p,
                    model: "test@1".into(),
                    embedding: Vec::new(),
                    emb_scale: 0.0,
                    dhash,
                    made_ms: 0,
                    tag_list: 0,
                })
            })
            .unwrap();
    }

    let days = face_video::days(scored(&mut w, sara), &Picks::default());
    let undated: Vec<&face_video::Day> = days.iter().filter(|d| d.undated).collect();
    assert_eq!(undated.len(), 2, "the copy is shown once");
    let both: Vec<AssetId> = undated[0].photos.iter().map(|p| p.asset()).collect();
    assert_eq!(both.len(), 2);
    assert!(both.contains(&a) && both.contains(&copy));
    assert_eq!(
        undated[0].date,
        face_video::undated_key(copy),
        "keyed by the first by name"
    );
    assert_eq!(undated[1].photos.len(), 1);
    assert_eq!(undated[1].photo().asset(), b);

    // The other copy chosen; the order saved by either copy.
    let mut picks = Picks::default();
    let key = undated[0].date.clone();
    let other = undated[0].photos[1].asset();
    picks.chosen.insert(key.clone(), other);
    picks.undated_order = vec![b, a];
    let days = face_video::days(scored(&mut w, sara), &picks);
    assert_eq!(days[0].photo().asset(), b, "b first");
    assert!(
        days[0].placed && days[1].placed,
        "a placed by its other copy"
    );
    assert_eq!(days[1].date, key);
    assert_eq!(days[1].photo().asset(), other);
    assert!(days[1].chosen_by_user);
}

#[test]
fn photos_with_no_date_go_in_between_the_dated_days() {
    let names = ["one.jpg", "two.jpg", "three.jpg", "a.jpg", "b.jpg"];
    let mut w = World::new(&names);
    let one = w.photo("one.jpg", Some(Y2020), &[the_face(0.0, 0.2)]);
    let two = w.photo("two.jpg", Some(Y2020 + DAY), &[the_face(0.0, 0.2)]);
    let three = w.photo("three.jpg", Some(Y2020 + 2 * DAY), &[the_face(0.0, 0.2)]);
    let a = w.photo("a.jpg", None, &[the_face(0.0, 0.2)]);
    let b = w.photo("b.jpg", None, &[the_face(0.0, 0.2)]);
    let sara = w.name_first_face(one, "Sara");
    for p in [two, three, a, b] {
        w.name_first_face(p, "Sara");
    }
    let s = scored(&mut w, sara);
    let shown = |picks: &Picks| -> Vec<(AssetId, bool, bool)> {
        face_video::days(s.clone(), picks)
            .iter()
            .map(|d| (d.photo().asset(), d.between, d.included))
            .collect()
    };

    // a after day one; day two is not in the saved order (new since): it
    // goes in by its date; b stays out.
    let mut picks = Picks {
        day_order: vec![
            "2020-01-01".into(),
            face_video::undated_key(a),
            "2020-01-03".into(),
        ],
        ..Picks::default()
    };
    assert_eq!(
        shown(&picks),
        [
            (b, false, false),
            (one, false, true),
            (two, false, true),
            (a, true, true),
            (three, false, true)
        ]
    );
    // Not the primary face there: used all the same, as it was put in.
    let (used, _) = face_video::usable(s.clone(), &HashSet::from([one]), &picks);
    assert!(used.iter().any(|x| x.asset() == a));
    assert!(!used.iter().any(|x| x.asset() == b));

    // Outside the dates with the day before it.
    picks.day_order.insert(1, "2020-01-02".into());
    picks.from = Some("2020-01-03".into());
    assert_eq!(
        shown(&picks)[1..],
        [
            (one, false, false),
            (two, false, false),
            (a, true, false),
            (three, false, true)
        ]
    );
    picks.from = Some("2020-01-02".into());
    assert!(shown(&picks)[3].2);

    // In the film strip as well: only there.
    picks.from = None;
    picks.undated_order = vec![a];
    assert_eq!(
        shown(&picks),
        [
            (a, false, true),
            (b, false, false),
            (one, false, true),
            (two, false, true),
            (three, false, true)
        ]
    );
}

#[test]
fn a_photo_a_year_is_from_the_same_time_of_year_and_typed_dates_count() {
    use keepsake_core::ai::prints::{self, Answers};
    use keepsake_core::face_video::plan::{plan, Mode};

    let names = [
        "2020 june.jpg",
        "2020 june crowd.jpg",
        "2020 december.jpg",
        "2021 may.jpg",
        "2022 december.jpg",
        "typed june.jpg",
        "typed year.jpg",
        "nothing.jpg",
    ];
    let mut w = World::new(&names);
    let one = [the_face(0.0, 0.2)];
    let two = [the_face(0.0, 0.2), the_face(0.4, 0.2)];
    // 2020-06-01, 2020-12-01, 2021-05-01, 2022-12-01.
    let june20 = w.photo(names[0], Some(Y2020 + 152 * DAY), &one);
    let crowd = w.photo(names[1], Some(Y2020 + 153 * DAY), &two);
    let december20 = w.photo(names[2], Some(Y2020 + 335 * DAY), &one);
    let may21 = w.photo(names[3], Some(Y2020 + 486 * DAY), &two);
    let december22 = w.photo(names[4], Some(Y2020 + 1065 * DAY), &one);
    // A scan: its capture day is that of the scan; and two with no date.
    let june10 = w.photo(names[5], Some(Y2020 + 1066 * DAY), &one);
    let year12 = w.photo(names[6], None, &one);
    let nothing = w.photo(names[7], None, &one);
    let sara = w.name_first_face(june20, "Sara");
    for p in [
        crowd, december20, may21, december22, june10, year12, nothing,
    ] {
        w.name_first_face(p, "Sara");
    }
    let today = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    prints::set_taken(&w.lib, &w.cat, &[june10], "2010-06", today).unwrap();
    prints::set_taken(&w.lib, &w.cat, &[year12], "2012", today).unwrap();
    let typed = Answers::load(&w.lib).unwrap();
    let s = scored(&mut w, sara);

    let mut picks = Picks {
        mode: Mode::Years,
        all_photos: true,
        ..Picks::default()
    };
    let p = plan(s.clone(), &picks, &typed);
    let shown = |p: &face_video::plan::Plan| -> Vec<(String, AssetId)> {
        p.days
            .iter()
            .map(|d| (d.date.clone(), d.photo().asset()))
            .collect()
    };
    // Around June there is one in three years, the most; the others have
    // what they have. Alone in the picture beats the crowd.
    assert!(matches!(p.month, Some(5 | 6)), "{:?}", p.month);
    let year = |y: &str, a: AssetId| (format!("year-{y}"), a);
    assert_eq!(
        shown(&p),
        [
            year("2010", june10),
            year("2012", year12),
            year("2020", june20),
            year("2021", may21),
            year("2022", december22),
        ]
    );
    assert_eq!(p.no_date, 1);
    assert_eq!(p.years, [2010, 2012, 2020, 2021, 2022]);
    assert!(p.days.iter().all(|d| d.included));

    // Those of June too small to look sharp: another month's is used, when
    // it is known to be big enough; when not, they are.
    let small = |other: Option<f32>| {
        let mut s = s.clone();
        for x in &mut s {
            if [june20, crowd].contains(&x.asset()) {
                x.parts.enlarge = Some(3.0);
            } else if x.asset() == december20 {
                x.parts.enlarge = other;
            }
        }
        plan(s, &picks, &typed).days[2].photo().asset()
    };
    assert_eq!(small(Some(0.5)), december20);
    assert_eq!(small(Some(2.0)), june20);

    // December asked for: 2020 changes. A year left out, another photo.
    picks.month = Some(12);
    picks.removed.insert("year-2012".into());
    picks.chosen.insert("year-2021".into(), may21);
    let p = plan(s.clone(), &picks, &typed);
    assert_eq!(p.days[2].photo().asset(), december20);
    assert!(!p.days[1].included && p.days[3].chosen_by_user);

    // One year: its days, the last year unless another is asked for.
    picks.mode = Mode::Year;
    let p = plan(s.clone(), &picks, &typed);
    assert_eq!(p.year, Some(2022));
    picks.year = Some(2020);
    let p = plan(s.clone(), &picks, &typed);
    let dates: Vec<&str> = p.days.iter().map(|d| d.date.as_str()).collect();
    assert_eq!(dates, ["2020-06-01", "2020-06-02", "2020-12-01"]);
    // Typed with a month only: on its own, called by it.
    picks.year = Some(2010);
    let p = plan(s, &picks, &typed);
    assert_eq!(p.days.len(), 1);
    assert_eq!(p.days[0].label.as_deref(), Some("2010-06"));
    assert_eq!(p.days[0].date, face_video::undated_key(june10));

    // The choice is saved; picks from before it are a photo a day.
    face_video::save_picks(
        &w.lib,
        &Picks {
            person: "Sara".into(),
            ..picks.clone()
        },
    )
    .unwrap();
    assert_eq!(
        face_video::load_picks(&w.lib, "Sara").unwrap().mode,
        Mode::Year
    );
    let old: Picks = serde_json::from_str(r#"{"person":"Sara"}"#).unwrap();
    assert_eq!(old.mode, Mode::Days);
}

#[test]
fn photos_with_no_date_go_by_the_date_typed_for_them_and_show_it() {
    use keepsake_core::ai::prints::{self, Answers};
    use keepsake_core::face_video::plan::plan;

    let names = [
        "day.jpg", "a.jpg", "b.jpg", "c.jpg", "d.jpg", "e.jpg", "f.jpg",
    ];
    let mut w = World::new(&names);
    let one = [the_face(0.0, 0.2)];
    let day = w.photo(names[0], Some(Y2020), &one);
    let undated: Vec<AssetId> = names[1..].iter().map(|n| w.photo(n, None, &one)).collect();
    let sara = w.name_first_face(day, "Sara");
    for p in &undated {
        w.name_first_face(*p, "Sara");
    }
    let [a, b, c, d, e, f] = undated[..] else {
        panic!("six photos");
    };
    let today = chrono::NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
    for (photo, date) in [(b, "1995"), (c, "1987-06"), (d, "1987"), (e, "1990")] {
        prints::set_taken(&w.lib, &w.cat, &[photo], date, today).unwrap();
    }
    let typed = Answers::load(&w.lib).unwrap();
    let s = scored(&mut w, sara);
    let shown = |picks: &Picks| -> Vec<(AssetId, Option<String>)> {
        plan(s.clone(), picks, &typed)
            .days
            .iter()
            .map(|d| (d.photo().asset(), d.label.clone()))
            .collect()
    };
    let on = |p: AssetId, date: &str| (p, Some(date.to_owned()));

    // Oldest first; those with no typed date last, by file name.
    assert_eq!(
        shown(&Picks::default()),
        [
            on(d, "1987"),
            on(c, "1987-06"),
            on(e, "1990"),
            on(b, "1995"),
            (a, None),
            (f, None),
            (day, None),
        ]
    );
    // The film strip and the dated days stay as the user put them, with
    // the date shown.
    let picks = Picks {
        undated_order: vec![b, d],
        day_order: vec!["2020-01-01".into(), face_video::undated_key(e)],
        ..Picks::default()
    };
    assert_eq!(
        shown(&picks),
        [
            on(b, "1995"),
            on(d, "1987"),
            on(c, "1987-06"),
            (a, None),
            (f, None),
            (day, None),
            on(e, "1990"),
        ]
    );
}

/// [`the_face`] with the nose moved to a side, by `t` of the eyes' distance.
fn turned(t: f32) -> NewFace {
    let mut f = the_face(0.0, 0.2);
    f.landmarks[2][0] += t * (f.landmarks[1][0] - f.landmarks[0][0]);
    f
}

#[test]
fn a_photo_posed_like_those_beside_it_is_used_when_nearly_as_good() {
    use keepsake_core::ai::prints::Answers;
    use keepsake_core::face_video::plan::plan;

    let names = [
        "1.jpg",
        "2 straight.jpg",
        "2 turned.jpg",
        "2 crowd.jpg",
        "3.jpg",
    ];
    let mut w = World::new(&names);
    let one = w.photo(names[0], Some(Y2020), &[turned(0.12)]);
    let straight = w.photo(names[1], Some(Y2020 + DAY), &[turned(0.0)]);
    let like = w.photo(names[2], Some(Y2020 + DAY + 1000), &[turned(0.11)]);
    let crowd = w.photo(
        names[3],
        Some(Y2020 + DAY + 2000),
        &[turned(0.12), the_face(0.4, 0.2)],
    );
    let three = w.photo(names[4], Some(Y2020 + 2 * DAY), &[turned(0.12)]);
    let sara = w.name_first_face(one, "Sara");
    for p in [straight, like, crowd, three] {
        w.name_first_face(p, "Sara");
    }
    let s = scored(&mut w, sara);
    let used = |picks: &Picks| -> Vec<AssetId> {
        plan(s.clone(), picks, &Answers::default())
            .days
            .iter()
            .filter(|d| d.included)
            .map(|d| d.photo().asset())
            .collect()
    };
    // The straight one is the day's best on its own.
    let best = face_video::days(s.clone(), &Picks::default());
    assert_eq!(best[1].photo().asset(), straight);
    let mut picks = Picks::default();
    assert_eq!(used(&picks), [one, like, three], "not the crowd's");

    // With the days beside it left out there is nothing to be like.
    picks.removed = ["2020-01-01".into(), "2020-01-03".into()].into();
    assert_eq!(used(&picks), [straight]);

    // The user's choice stays.
    picks.removed.clear();
    picks.chosen.insert("2020-01-02".into(), straight);
    assert_eq!(used(&picks), [one, straight, three]);
}

#[test]
fn a_face_too_small_for_the_video_is_marked() {
    let mut w = World::new(&["small.jpg", "big.jpg", "shown.jpg"]);
    let mut far = the_face(0.0, 0.1);
    let [cx, cy] = far.landmarks[2];
    // Half as big a face in the photo.
    far.landmarks = far
        .landmarks
        .map(|[x, y]| [cx + (x - cx) / 2.0, cy + (y - cy) / 2.0]);
    let small = w.photo("small.jpg", Some(Y2020), std::slice::from_ref(&far));
    let big = w.photo("big.jpg", Some(Y2020 + DAY), std::slice::from_ref(&far));
    let shown = w.photo("shown.jpg", Some(Y2020 + 2 * DAY), &[far]);
    let sara = w.name_first_face(small, "Sara");
    for p in [big, shown] {
        w.name_first_face(p, "Sara");
    }
    // The preview tells the size of the last: 1,024 pixels.
    w.pictures(shown);
    let mut rows = w.cat.read(|tx| tx.faces().person_photos(sara)).unwrap();
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    assert!(rows.iter().all(|r| r.bytes.is_some() && !r.raw), "{rows:?}");
    // The files are on a drive that is away: nothing of them is needed.
    std::fs::remove_file(w.media.join("shown.jpg")).unwrap();
    let mut s = scored(&mut w, sara);
    let soft = |s: &[face_video::Scored], a: AssetId| {
        let x = s.iter().find(|x| x.asset() == a).unwrap();
        (x.parts.soft(), x.parts.enlarge)
    };
    // A file of a few kilobytes has few pixels.
    assert!(soft(&s, small).0, "{:?}", soft(&s, small));
    assert!(soft(&s, shown).0, "{:?}", soft(&s, shown));
    // One of 6 MB, or a RAW, has enough.
    let i = s.iter().position(|x| x.asset() == big).unwrap();
    for (bytes, raw) in [(6_000_000, false), (1000, true)] {
        s[i].photo.bytes = Some(bytes);
        s[i].photo.raw = raw;
        let seen = face_video::look::look(
            &mut w.cat,
            &w.cache,
            &s,
            &[],
            &[i],
            &mut HashMap::new(),
            &mut |_, _| {},
            &AtomicBool::new(false),
        )
        .unwrap();
        assert!(seen[&i].enlarge.unwrap() < face_video::look::SOFT);
    }
}

#[test]
fn the_light_is_evened_out_between_the_pictures() {
    let Some(tools) = tools() else {
        eprintln!("skipped: no ffmpeg in vendor/");
        return;
    };
    let names = ["a.jpg", "dark.jpg", "c.jpg", "d.jpg"];
    let mut w = World::new(&names);
    let mut inputs = Vec::new();
    for (i, n) in names.iter().enumerate() {
        let id = w.photo(n, Some(Y2020 + i as i64 * DAY), &[the_face(0.0, 0.2)]);
        let (mut img, _) = face_picture(3.0);
        if i == 1 {
            img.pixels_mut()
                .for_each(|p| p.0 = p.0.map(|v| (f32::from(v) * 0.6) as u8));
        }
        let bytes = jpeg(&DynamicImage::ImageRgb8(img));
        let hash = keepsake_core::render::source::source_hash(&w.cat, id)
            .unwrap()
            .unwrap();
        for v in [Variant::Thumb1024, Variant::Preview2560] {
            w.cache.put_bytes(&mut w.cat, &hash, v, &bytes).unwrap();
        }
        inputs.push(render::Input {
            asset: id,
            landmarks: the_face(0.0, 0.2).landmarks,
        });
    }
    // The brightness of the middle of the last frame of each picture.
    let mut brightness = |even: bool| -> Vec<i32> {
        let out = w._tmp.path().join(format!("{even}.mp4"));
        render::make(
            &mut w.cat,
            &w.lib,
            &w.cache,
            &tools,
            &inputs,
            0.2,
            Quality::Hd,
            even,
            false,
            &out,
            &mut |_, _| {},
            &AtomicBool::new(false),
        )
        .unwrap();
        let raw = std::process::Command::new(&tools.ffmpeg)
            .args(["-v", "error", "-i"])
            .arg(&out)
            .args(["-vf", "crop=300:300:390:480,scale=1:1:flags=area"])
            .args(["-f", "rawvideo", "-pix_fmt", "gray", "-"])
            .output()
            .unwrap()
            .stdout;
        assert_eq!(raw.len(), 24);
        [5, 11, 17, 23].map(|i| i32::from(raw[i])).to_vec()
    };
    let (own, even) = (brightness(false), brightness(true));
    let gap = |v: &[i32]| v[0] - v[1];
    assert!(gap(&own) > 30, "{own:?}");
    assert!(gap(&even) * 2 < gap(&own), "{own:?} {even:?}");
    assert!((even[0] - own[0]).abs() <= 3, "{own:?} {even:?}");
}
