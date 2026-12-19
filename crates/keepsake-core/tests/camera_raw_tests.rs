//! Send to Camera Raw (ADR-070): where the slider values go, and that
//! nothing else is touched. A RAW gets Camera Raw's `<stem>.xmp` only when
//! it is free or Keepsake's own; everything else gets the one preset. The
//! original's bytes never change.

mod common;

use std::path::Path;

use keepsake_core::ai::suggest::camera_raw::{self, BatchItem, Sent, PRESET_NAME};
use keepsake_core::ai::suggest::CameraRaw;
use keepsake_core::xmp::{ns, XmpPacket};

const RAW_BYTES: &[u8] = b"not really a raw file";

fn settings() -> CameraRaw {
    CameraRaw {
        exposure: Some(0.4),
        highlights: Some(-60),
        ..CameraRaw::default()
    }
}

fn read(path: &Path) -> XmpPacket {
    XmpPacket::parse(&std::fs::read_to_string(path).unwrap()).unwrap()
}

#[test]
fn a_raw_gets_camera_raws_own_sidecar_and_the_original_is_untouched() {
    let card = tempfile::tempdir().unwrap();
    let presets = tempfile::tempdir().unwrap();
    let raw = card.path().join("DSC00001.ARW");
    std::fs::write(&raw, RAW_BYTES).unwrap();

    let sent = camera_raw::send(&settings(), &raw, true, presets.path()).unwrap();
    let side = card.path().join("DSC00001.xmp");
    assert_eq!(sent, Sent::Sidecar(side.clone()));
    let p = read(&side);
    assert_eq!(p.simple(ns::CRS, "Exposure2012").as_deref(), Some("+0.40"));
    assert_eq!(p.simple(ns::CRS, "Highlights2012").as_deref(), Some("-60"));
    assert_eq!(p.simple(ns::CRS, "HasSettings").as_deref(), Some("True"));
    assert!(sent.line().contains("DSC00001.xmp"));

    // Sent again: Keepsake's own sidecar is replaced.
    let again = CameraRaw {
        vibrance: Some(20),
        ..CameraRaw::default()
    };
    camera_raw::send(&again, &raw, true, presets.path()).unwrap();
    let p = read(&side);
    assert_eq!(p.simple(ns::CRS, "Vibrance").as_deref(), Some("+20"));
    assert_eq!(p.simple(ns::CRS, "Exposure2012"), None);

    assert_eq!(std::fs::read(&raw).unwrap(), RAW_BYTES);
    assert!(
        std::fs::read_dir(presets.path()).unwrap().next().is_none(),
        "no preset when the sidecar was written"
    );
    let names: Vec<String> = std::fs::read_dir(card.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names.len(), 2, "no temporary file left: {names:?}");
}

#[test]
fn settings_saved_by_camera_raw_or_lightroom_are_never_overwritten() {
    let card = tempfile::tempdir().unwrap();
    let presets = tempfile::tempdir().unwrap();
    let raw = card.path().join("DSC00002.ARW");
    std::fs::write(&raw, RAW_BYTES).unwrap();
    let side = card.path().join("DSC00002.xmp");

    // Camera Raw's own file (no Keepsake mark, its own settings).
    let mut theirs = XmpPacket::new();
    theirs.set_simple(ns::CRS, "Exposure2012", "-1.00");
    theirs.set_simple(ns::CRS, "Sharpness", "40");
    std::fs::write(&side, theirs.to_xml()).unwrap();
    let before = std::fs::read(&side).unwrap();

    let sent = camera_raw::send(&settings(), &raw, true, presets.path()).unwrap();
    let Sent::Preset { path, why, .. } = &sent else {
        panic!("expected the preset: {sent:?}");
    };
    assert!(why
        .as_deref()
        .unwrap()
        .contains("DSC00002.xmp already holds"));
    assert_eq!(std::fs::read(&side).unwrap(), before);
    assert_eq!(*path, camera_raw::preset_path(presets.path()));
    let preset = read(path);
    assert_eq!(
        preset.lang_alt_default(ns::CRS, "Name").as_deref(),
        Some(PRESET_NAME)
    );
    assert_eq!(
        preset.simple(ns::CRS, "Exposure2012").as_deref(),
        Some("+0.40")
    );

    // Keepsake's sidecar after Camera Raw saved into it is Camera Raw's now.
    let raw3 = card.path().join("DSC00003.ARW");
    std::fs::write(&raw3, RAW_BYTES).unwrap();
    camera_raw::send(&settings(), &raw3, true, presets.path()).unwrap();
    let side3 = card.path().join("DSC00003.xmp");
    let mut saved = read(&side3);
    saved.set_simple(ns::CRS, "Sharpness", "40");
    std::fs::write(&side3, saved.to_xml()).unwrap();
    let before = std::fs::read(&side3).unwrap();
    let sent = camera_raw::send(&settings(), &raw3, true, presets.path()).unwrap();
    assert!(matches!(sent, Sent::Preset { why: Some(_), .. }));
    assert_eq!(std::fs::read(&side3).unwrap(), before);

    // Not XMP at all: left alone too.
    let raw4 = card.path().join("DSC00004.ARW");
    std::fs::write(&raw4, RAW_BYTES).unwrap();
    std::fs::write(card.path().join("DSC00004.xmp"), b"garbage").unwrap();
    let sent = camera_raw::send(&settings(), &raw4, true, presets.path()).unwrap();
    assert!(matches!(sent, Sent::Preset { why: Some(_), .. }));
    assert_eq!(
        std::fs::read(card.path().join("DSC00004.xmp")).unwrap(),
        b"garbage"
    );
}

#[test]
fn a_jpeg_gets_the_preset_and_nothing_is_written_beside_it() {
    let card = tempfile::tempdir().unwrap();
    let presets = tempfile::tempdir().unwrap();
    let jpg = card.path().join("DSC00005.JPG");
    std::fs::write(&jpg, b"jpeg bytes").unwrap();

    let sent = camera_raw::send(&settings(), &jpg, false, presets.path()).unwrap();
    assert!(matches!(sent, Sent::Preset { why: None, .. }));
    assert!(sent.line().contains("Keepsake > Keepsake suggestion"));
    assert_eq!(std::fs::read(&jpg).unwrap(), b"jpeg bytes");
    assert_eq!(std::fs::read_dir(card.path()).unwrap().count(), 1);

    // The preset is replaced, not added to.
    let second = CameraRaw {
        contrast: Some(20),
        ..CameraRaw::default()
    };
    camera_raw::send(&second, &jpg, false, presets.path()).unwrap();
    let p = read(&camera_raw::preset_path(presets.path()));
    assert_eq!(p.simple(ns::CRS, "Contrast2012").as_deref(), Some("+20"));
    assert_eq!(p.simple(ns::CRS, "Exposure2012"), None);
    let files = walk(presets.path());
    assert_eq!(files.len(), 1, "{files:?}");
}

#[test]
fn a_raw_on_a_card_that_cannot_be_written_gets_the_preset() {
    let card = tempfile::tempdir().unwrap();
    let presets = tempfile::tempdir().unwrap();
    let raw = card.path().join("DSC00006.ARW");
    std::fs::write(&raw, RAW_BYTES).unwrap();
    let guard = common::readonly::deny_writes(card.path());

    let sent = camera_raw::send(&settings(), &raw, true, presets.path()).unwrap();
    drop(guard);
    let Sent::Preset { why: Some(why), .. } = &sent else {
        panic!("expected the preset: {sent:?}");
    };
    assert!(why.contains("could not be written"), "{why}");
    assert!(!card.path().join("DSC00006.xmp").exists());
    assert_eq!(std::fs::read(&raw).unwrap(), RAW_BYTES);
}

fn walk(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else {
            out.push(p.display().to_string());
        }
    }
    out
}

fn item(file: &Path, is_raw: bool, exposure: f32) -> BatchItem {
    BatchItem {
        settings: CameraRaw {
            exposure: Some(exposure),
            ..CameraRaw::default()
        },
        file: file.to_path_buf(),
        is_raw,
    }
}

#[test]
fn a_batch_gives_each_raw_its_sidecar_and_each_other_photo_its_own_preset() {
    let card = tempfile::tempdir().unwrap();
    let other = tempfile::tempdir().unwrap();
    let presets = tempfile::tempdir().unwrap();
    let raw = card.path().join("DSC00010.ARW");
    let jpg = card.path().join("DSC00011.JPG");
    // The same file name from another camera.
    let jpg2 = other.path().join("DSC00011.JPG");
    std::fs::write(&raw, RAW_BYTES).unwrap();
    std::fs::write(&jpg, b"jpeg one").unwrap();
    std::fs::write(&jpg2, b"jpeg two").unwrap();

    let sent = camera_raw::send_many(
        &[
            item(&raw, true, 0.5),
            item(&jpg, false, 1.0),
            item(&jpg2, false, -0.5),
        ],
        presets.path(),
    )
    .unwrap();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[0], Sent::Sidecar(card.path().join("DSC00010.xmp")));
    let Sent::Preset { path, name, .. } = &sent[1] else {
        panic!("{:?}", sent[1]);
    };
    assert_eq!(name, "Keepsake - DSC00011.JPG");
    let p = read(path);
    assert_eq!(p.simple(ns::CRS, "Exposure2012").as_deref(), Some("+1.00"));
    assert_eq!(
        p.lang_alt_default(ns::CRS, "Name").as_deref(),
        Some("Keepsake - DSC00011.JPG")
    );
    let Sent::Preset {
        path: path2,
        name: name2,
        ..
    } = &sent[2]
    else {
        panic!("{:?}", sent[2]);
    };
    assert_eq!(name2, "Keepsake - DSC00011.JPG (2)");
    let p2 = read(path2);
    assert_eq!(p2.simple(ns::CRS, "Exposure2012").as_deref(), Some("-0.50"));
    assert_ne!(
        p.simple(ns::CRS, "UUID"),
        p2.simple(ns::CRS, "UUID"),
        "each preset is its own in Camera Raw"
    );

    // The originals are untouched and nothing new sits beside the JPEGs.
    assert_eq!(std::fs::read(&raw).unwrap(), RAW_BYTES);
    assert_eq!(std::fs::read(&jpg).unwrap(), b"jpeg one");
    assert_eq!(std::fs::read(&jpg2).unwrap(), b"jpeg two");
    assert_eq!(std::fs::read_dir(card.path()).unwrap().count(), 3);
    assert_eq!(std::fs::read_dir(other.path()).unwrap().count(), 1);

    let line = camera_raw::batch_line(&sent);
    assert!(line.contains("1 RAW has its Camera Raw settings"), "{line}");
    assert!(line.contains("2 photos have their own preset"), "{line}");
}

#[test]
fn a_new_batch_replaces_the_last_batchs_presets_and_keeps_the_rest() {
    let card = tempfile::tempdir().unwrap();
    let presets = tempfile::tempdir().unwrap();
    let a = card.path().join("A.JPG");
    let b = card.path().join("B.JPG");
    let c = card.path().join("C.JPG");
    for f in [&a, &b, &c] {
        std::fs::write(f, b"jpeg").unwrap();
    }
    // The single-photo preset, and one the user made in the same group.
    camera_raw::send(&settings(), &a, false, presets.path()).unwrap();
    let theirs = presets.path().join("Keepsake").join("Mine.xmp");
    std::fs::write(&theirs, XmpPacket::new().to_xml()).unwrap();

    camera_raw::send_many(
        &[item(&a, false, 0.1), item(&b, false, 0.2)],
        presets.path(),
    )
    .unwrap();
    camera_raw::send_many(
        &[item(&b, false, 0.3), item(&c, false, 0.4)],
        presets.path(),
    )
    .unwrap();

    let mut names: Vec<String> = std::fs::read_dir(presets.path().join("Keepsake"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Keepsake - B.JPG.xmp",
            "Keepsake - C.JPG.xmp",
            "Keepsake suggestion.xmp",
            "Mine.xmp"
        ]
    );
    let b_preset = read(&camera_raw::batch_preset_path(
        presets.path(),
        "Keepsake - B.JPG",
    ));
    assert_eq!(
        b_preset.simple(ns::CRS, "Exposure2012").as_deref(),
        Some("+0.30")
    );
}

#[test]
fn a_batch_of_one_is_sent_as_one_photo_is() {
    let card = tempfile::tempdir().unwrap();
    let presets = tempfile::tempdir().unwrap();
    let jpg = card.path().join("ONE.JPG");
    std::fs::write(&jpg, b"jpeg").unwrap();
    let sent = camera_raw::send_many(&[item(&jpg, false, 0.7)], presets.path()).unwrap();
    assert!(matches!(&sent[..], [Sent::Preset { name, .. }] if name == PRESET_NAME));
    assert!(camera_raw::preset_path(presets.path()).exists());
}

#[test]
fn a_batch_preset_name_never_makes_an_unsafe_file_name() {
    let p = camera_raw::batch_preset_path(Path::new("/presets"), "Keepsake - a:b?.JPG");
    assert_eq!(
        p,
        Path::new("/presets")
            .join("Keepsake")
            .join("Keepsake - a_b_.JPG.xmp")
    );
    assert_eq!(camera_raw::MAX_PHOTOS, 10);
}
