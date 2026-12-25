//! Burst videos (ADR-082): found by capture time, made whole and smooth
//! (when ffmpeg is in `vendor/`), and apart from Duplicates.

mod common;

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::bursts::{self, render};
use keepsake_core::catalog::{AssetId, CaptureTime, Catalog, DuplicateChoice, VolumeKind};
use keepsake_core::face_video::{render::part_path, FaceVideoError};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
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
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().to_path_buf();
    let lib = Library::create(&root.join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    let media = root.join("media");
    std::fs::create_dir_all(&media).unwrap();
    for i in 0..6u32 {
        let at = 20 + i * 30;
        let img = RgbImage::from_fn(300, 200, |x, y| {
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
        &bursts::inputs(b, left_out),
        b.interval_s(),
        1.0,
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
    // 6 photos, 6 frames from each to the next; one left out changes
    // nothing in the time.
    let left_out = HashSet::from([w.ids[2]]);
    for (name, out) in [("all.mp4", HashSet::new()), ("less.mp4", left_out)] {
        let made = make(&mut w, &tools, &out, name, false).unwrap();
        assert_eq!((made.skipped, made.small), (0, 0));
        assert_eq!(made.photos, 6 - out.len() as u64);
        assert!((made.seconds - 31.0 / 30.0).abs() < 0.01);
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
            "video,300,200,31"
        );
    }
    assert_eq!(read(&w), originals, "the photos are not changed");

    let r = make(&mut w, &tools, &HashSet::new(), "stopped.mp4", true);
    assert!(matches!(r, Err(FaceVideoError::Cancelled)), "{r:?}");
    let out = w.tmp.path().join("stopped.mp4");
    assert!(!out.exists() && !part_path(&out).exists());
}
