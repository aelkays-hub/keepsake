//! Burst videos (ADR-082): found by capture time, made whole and smooth
//! (when ffmpeg is in `vendor/`), and apart from Duplicates.

mod common;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::bursts::sound::{self, Sound, Source};
use keepsake_core::bursts::{self, render};
use keepsake_core::catalog::{
    AiAnalysis, AssetId, CaptureTime, Catalog, DuplicateChoice, VolumeKind,
};
use keepsake_core::face_video::{render::part_path, FaceVideoError};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
use keepsake_core::render::film::Quality;
use keepsake_core::render::{Cache, RenderTools};

/// 2020-01-01 12:00 UTC.
const START: i64 = 1_577_880_000_000;

struct World {
    tmp: tempfile::TempDir,
    lib: Library,
    cat: Catalog,
    media: PathBuf,
    ids: Vec<AssetId>,
}

/// Six 300 × 200 photos, five a second, of a square moving across.
fn world() -> World {
    world_of(300, 200)
}

fn world_of(wide: u32, high: u32) -> World {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    let lib = Library::create(&root.join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    let media = root.join("media");
    std::fs::create_dir_all(&media).unwrap();
    for i in 0..6u32 {
        let at = 20 + i * 30;
        let img = RgbImage::from_fn(wide, high, |x, y| {
            let on = (at..at + 60).contains(&x) && (70..120).contains(&y);
            Rgb(if on { [200, 40, 40] } else { [120, 160, 200] })
        });
        let bytes = keepsake_core::render::still::encode_jpeg(&DynamicImage::ImageRgb8(img));
        std::fs::write(media.join(format!("DSC0{i}.jpg")), bytes.unwrap()).unwrap();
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
    let mut ids = Vec::new();
    for i in 0..6 {
        let path = std::fs::canonicalize(media.join(format!("DSC0{i}.jpg"))).unwrap();
        let id = lib.locate(&cat, &path).unwrap().unwrap().asset_id;
        cat.write(|tx| {
            let mut a = tx.assets().require(id)?;
            a.capture = Some(CaptureTime {
                utc_ms: START + i * 200,
                utc_offset_min: Some(0),
            });
            tx.assets().update(&a)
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

fn photos(b: &bursts::Burst) -> Vec<AssetId> {
    b.photos.iter().map(|s| s.id).collect()
}

#[test]
fn duplicates_and_bursts_do_not_change_one_another() {
    let mut w = world();
    let before = bursts::find(&w.cat).unwrap();
    assert_eq!(before.len(), 1);
    assert_eq!(photos(&before[0]), w.ids);
    assert!((before[0].rate - 5.0).abs() < 0.01);

    // One is kept, the others are not, one is said to be no duplicate:
    // the burst is still all of them.
    let choice = |i: usize| match i {
        0 => DuplicateChoice::Keeper,
        5 => DuplicateChoice::NotDuplicate,
        _ => DuplicateChoice::NotKept,
    };
    let ids = w.ids.clone();
    w.cat
        .write(|tx| {
            for (i, id) in ids.iter().enumerate() {
                tx.ai().set_choice(*id, Some(choice(i)), 1)?;
            }
            Ok::<_, keepsake_core::catalog::CatalogError>(())
        })
        .unwrap();
    assert_eq!(bursts::find(&w.cat).unwrap(), before);

    // And its video leaves the choices as they were.
    if let Some(tools) = tools() {
        make(&mut w, &tools, &HashSet::new(), "v.mp4", false).unwrap();
    }
    for (i, id) in w.ids.iter().enumerate() {
        let c = w.cat.read(|tx| tx.ai().choice(*id)).unwrap();
        assert_eq!(c, Some(choice(i)), "photo {i}");
    }
}

/// Every press saved three times, by a camera that writes whole seconds: the
/// pictures tell. Two presses in these six photos are no burst.
#[test]
fn a_run_of_copies_is_not_offered_as_a_burst() {
    let mut w = world();
    let looks = |w: &mut World, of: [i8; 6]| {
        let ids = w.ids.clone();
        w.cat
            .write(|tx| {
                for (id, v) in ids.iter().zip(of) {
                    let mut a = tx.assets().require(*id)?;
                    a.capture = Some(CaptureTime {
                        utc_ms: START,
                        utc_offset_min: Some(0),
                    });
                    tx.assets().update(&a)?;
                    tx.ai().put_analysis(&AiAnalysis {
                        asset_id: *id,
                        model: "m@1".into(),
                        embedding: vec![100, v],
                        emb_scale: 0.01,
                        dhash: 0,
                        made_ms: 1,
                        tag_list: 0,
                    })?;
                }
                Ok::<_, keepsake_core::catalog::CatalogError>(())
            })
            .unwrap();
        bursts::find(&w.cat).unwrap()
    };
    assert!(looks(&mut w, [0, 1, 0, 40, 41, 40]).is_empty());
    let real = looks(&mut w, [0, 15, 30, 45, 60, 75]);
    assert_eq!(photos(&real[0]), w.ids);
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

fn make(
    w: &mut World,
    tools: &RenderTools,
    left_out: &HashSet<AssetId>,
    name: &str,
    stop: bool,
) -> Result<render::Made, FaceVideoError> {
    let b = &bursts::find(&w.cat).unwrap()[0];
    let cache = Cache::new(w.tmp.path().join("cache"));
    render::make(
        &mut w.cat,
        &w.lib,
        &cache,
        tools,
        &[bursts::inputs(b, left_out)],
        1.0,
        true,
        None,
        Quality::Hd,
        &w.tmp.path().join(name),
        &mut |_, _| {},
        &AtomicBool::new(stop),
    )
}

#[test]
fn the_video_is_whole_and_smooth_and_a_stopped_one_leaves_nothing() {
    let Some(tools) = tools() else {
        eprintln!("skipped: no ffmpeg in vendor/");
        return;
    };
    let mut w = world();
    let read = |w: &World| -> Vec<Vec<u8>> {
        (0..6)
            .map(|i| std::fs::read(w.media.join(format!("DSC0{i}.jpg"))).unwrap())
            .collect()
    };
    let originals = read(&w);
    // 6 photos, 12 frames from each to the next; one left out changes
    // nothing in the time.
    let left_out = HashSet::from([w.ids[2]]);
    for (name, out) in [("all.mp4", HashSet::new()), ("less.mp4", left_out)] {
        let made = make(&mut w, &tools, &out, name, false).unwrap();
        assert_eq!((made.skipped, made.small), (0, 0));
        assert_eq!(made.photos, 6 - out.len() as u64);
        assert!((made.seconds - 61.0 / 60.0).abs() < 0.01);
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
            .arg(&made.path)
            .output()
            .unwrap();
        // The photos' own size and shape: nothing cropped.
        assert_eq!(
            String::from_utf8_lossy(&probe.stdout).trim(),
            "video,300,200,61"
        );
    }
    assert_eq!(read(&w), originals, "the photos are not changed");

    // Twice in one video, and a third of which one photo is left: that one
    // is not in it.
    let b = bursts::inputs(&bursts::find(&w.cat).unwrap()[0], &HashSet::new());
    let mut seen = Vec::new();
    let made = render::make(
        &mut w.cat,
        &w.lib,
        &Cache::new(w.tmp.path().join("cache")),
        &tools,
        &[b.clone(), b[..1].to_vec(), b[..4].to_vec()],
        1.0,
        true,
        None,
        Quality::Hd,
        &w.tmp.path().join("both.mp4"),
        &mut |done, total| seen.push((done, total)),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!((made.bursts, made.photos, made.skipped), (2, 10, 1));
    assert!((made.seconds - (61.0 + 37.0) / 60.0).abs() < 0.01);
    assert!(seen.windows(2).all(|p| p[0].0 <= p[1].0), "{seen:?}");
    assert!(seen
        .iter()
        .all(|(done, total)| done < total && *total == 22));

    let r = make(&mut w, &tools, &HashSet::new(), "stopped.mp4", true);
    assert!(matches!(r, Err(FaceVideoError::Cancelled)), "{r:?}");
    let out = w.tmp.path().join("stopped.mp4");
    assert!(!out.exists() && !part_path(&out).exists());
}

/// An upright burst after a wide one: whole in the wide frame, black beside
/// it; and in reverse, its last photo first.
#[test]
fn an_upright_burst_is_whole_beside_wide_ones() {
    let Some(tools) = tools() else {
        eprintln!("skipped: no ffmpeg in vendor/");
        return;
    };
    let mut w = world();
    let up = world_of(200, 300);
    // The upright photos, into the first library.
    add_volume(
        &mut w.cat,
        &w.lib,
        "Upright",
        VolumeKind::External,
        &up.media,
        true,
        None,
    )
    .unwrap();
    let mut both: Vec<Vec<render::Input>> = Vec::new();
    for media in [&w.media, &up.media, &w.media] {
        let ids = (0..6).map(|i| {
            let path = std::fs::canonicalize(media.join(format!("DSC0{i}.jpg"))).unwrap();
            w.lib.locate(&w.cat, &path).unwrap().unwrap().asset_id
        });
        let burst: Vec<render::Input> = (ids.enumerate())
            .map(|(i, asset)| render::Input {
                asset,
                at_ms: i as i64 * 200,
            })
            .collect();
        both.push(bursts::reversed(&burst));
    }
    for steady in [true, false] {
        let made = render::make(
            &mut w.cat,
            &w.lib,
            &Cache::new(w.tmp.path().join("cache")),
            &tools,
            &both,
            1.0,
            steady,
            None,
            Quality::Hd,
            &w.tmp.path().join("shapes.mp4"),
            &mut |_, _| {},
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!((made.bursts, made.photos), (3, 18));
        let raw = std::process::Command::new(&tools.ffmpeg)
            .args(["-v", "error", "-i"])
            .arg(&made.path)
            .args(["-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
            .output()
            .unwrap()
            .stdout;
        let frames: Vec<RgbImage> = (raw.chunks(300 * 200 * 3))
            .map(|f| RgbImage::from_raw(300, 200, f.to_vec()).unwrap())
            .collect();
        assert_eq!(frames.len(), 183);
        let blue = |f: &RgbImage, x: u32, y: u32| f.get_pixel(x, y).0[2] > 120;
        for (i, f) in frames.iter().enumerate() {
            let upright = (61..122).contains(&i);
            assert_eq!(blue(f, 20, 10), !upright, "frame {i}, steady {steady}");
            assert!(blue(f, 150, 10), "frame {i}, steady {steady}");
        }
        if !steady {
            // The square was at the right in the last photo.
            assert!(frames[0].get_pixel(200, 90).0[0] > 150);
            assert!(frames[60].get_pixel(50, 90).0[0] > 150);
        }
    }
}

/// A sound under the video: as long as it, from a built-in recording or a
/// file of the user's; a file without one is refused before anything is made.
#[test]
fn a_sound_goes_under_the_video() {
    let Some(tools) = tools() else {
        eprintln!("skipped: no ffmpeg in vendor/");
        return;
    };
    let mut w = world();
    let burst = bursts::inputs(&bursts::find(&w.cat).unwrap()[0], &HashSet::new());
    let two = [burst.clone(), burst];
    let mut make = |source: Source, name: &str| {
        render::make(
            &mut w.cat,
            &w.lib,
            &Cache::new(w.tmp.path().join("cache")),
            &tools,
            &two,
            1.0,
            false,
            Some(&Sound {
                source,
                volume: 0.7,
            }),
            Quality::Hd,
            &w.tmp.path().join(name),
            &mut |_, _| {},
            &AtomicBool::new(false),
        )
    };
    // How long each stream is, and the loudest sample.
    let look = |path: &std::path::Path| -> (Vec<(String, f32)>, f32) {
        let probe = std::process::Command::new(&tools.ffprobe)
            .args(["-v", "error", "-show_entries", "stream=codec_name,duration"])
            .args(["-of", "csv=p=0"])
            .arg(path)
            .output()
            .unwrap();
        let streams = String::from_utf8_lossy(&probe.stdout)
            .lines()
            .map(|l| {
                let (name, s) = l.trim().split_once(',').unwrap();
                (name.to_owned(), s.parse().unwrap())
            })
            .collect();
        let raw = std::process::Command::new(&tools.ffmpeg)
            .args(["-v", "error", "-i"])
            .arg(path)
            .args(["-map", "0:a", "-f", "f32le", "-"])
            .output()
            .unwrap()
            .stdout;
        let top = raw
            .chunks(4)
            .map(|b| f32::from_le_bytes(b.try_into().unwrap()).abs())
            .fold(0.0, f32::max);
        (streams, top)
    };
    for b in &sound::BUILT_IN {
        let source = Source::built_in(b.key).unwrap();
        let made = make(source, "plane.mp4").unwrap();
        let (streams, top) = look(&made.path);
        assert_eq!(streams.len(), 2, "{streams:?}");
        assert_eq!(streams[1].0, "aac");
        for (_, s) in &streams {
            assert!((s - 122.0 / 60.0).abs() < 0.03, "{}: {streams:?}", b.key);
        }
        assert!((0.4..0.9).contains(&top), "{}: {top}", b.key);
    }
    assert_eq!(Source::built_in("train"), None);

    // The sound of a video, and a video that has none.
    let (with, out) = (w.tmp.path().join("plane.mp4"), w.tmp.path().join("own.mp4"));
    let before = std::fs::read(&with).unwrap();
    let made = make(Source::File(with.clone()), "own.mp4").unwrap();
    assert!(look(&made.path).1 > 0.4);
    assert_eq!(std::fs::read(&with).unwrap(), before, "only read");
    let silent = w.media.join("DSC00.jpg");
    for bad in [silent, w.tmp.path().join("gone.mp3")] {
        let r = make(Source::File(bad), "none.mp4");
        assert!(matches!(r, Err(FaceVideoError::NoSound(_))), "{r:?}");
    }
    assert!(!w.tmp.path().join("none.mp4").exists());
    // No part file is left of any of them.
    let left = std::fs::read_dir(w.tmp.path()).unwrap().flatten();
    let parts: Vec<_> = left
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.contains(".part"))
        .collect();
    assert!(parts.is_empty(), "{parts:?}");
    assert!(out.exists());

    // To listen to: 2 seconds, two channels of 16 bits.
    let listen = Sound {
        source: Source::built_in("airliner").unwrap(),
        volume: 1.0,
    };
    let wav = sound::sample(&tools.ffmpeg, &listen, 2).unwrap();
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(wav.len(), 44 + 2 * sound::RATE * 4);
}
