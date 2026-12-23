//! Pictures of pictures (ADR-080): likely ones from the camera and the
//! stored analysis, and the user's answers, with the original untouched.

mod common;

use keepsake_core::ai::prints::{self, Answers, Taken};
use keepsake_core::ai::MODEL_ID;
use keepsake_core::catalog::{AiAnalysis, AssetId, VolumeKind};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;

#[test]
fn scans_and_photographed_prints_are_offered_until_answered() {
    let tmp = tempfile::tempdir().unwrap();
    let lib = Library::create(&tmp.path().join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    let media = tmp.path().join("media");
    std::fs::create_dir_all(&media).unwrap();
    let names = ["scan.jpg", "print.jpg", "beach.jpg", "new.jpg"];
    for (i, n) in names.iter().enumerate() {
        let img = image::RgbImage::from_pixel(64, 48, image::Rgb([40 * i as u8, 90, 120]));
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
    let before: Vec<Vec<u8>> = names
        .iter()
        .map(|n| std::fs::read(media.join(n)).unwrap())
        .collect();
    let ids: Vec<AssetId> = names
        .iter()
        .map(|n| {
            let path = std::fs::canonicalize(media.join(n)).unwrap();
            lib.locate(&cat, &path).unwrap().unwrap().asset_id
        })
        .collect();
    let [scan, print, beach, _new] = ids[..] else {
        panic!("four photos");
    };
    // The scan is known by its camera alone; the print by its embedding;
    // the beach is something else; the new one is not analysed.
    let finder = prints::Finder::new().unwrap();
    cat.write(|tx| {
        for (id, camera) in [(scan, "COACH"), (print, "ILCE-7M3"), (beach, "ILCE-7M3")] {
            let mut a = tx.assets().require(id)?;
            a.camera_model = Some(camera.to_owned());
            tx.assets().update(&a)?;
        }
        for (id, e) in [
            (print, finder.example("Print").unwrap()),
            (beach, finder.example("Other").unwrap()),
        ] {
            let (embedding, emb_scale) = e.quantize();
            tx.ai().put_analysis(&AiAnalysis {
                asset_id: id,
                model: MODEL_ID.to_owned(),
                embedding,
                emb_scale,
                dhash: 0,
                made_ms: 1,
                tag_list: 0,
            })?;
        }
        Ok::<_, keepsake_core::catalog::CatalogError>(())
    })
    .unwrap();

    let none = Answers::load(&lib).unwrap();
    assert_eq!(none, Answers::default());
    let found = prints::likely(&cat, &none).unwrap();
    assert_eq!(
        found.iter().map(|l| l.photo).collect::<Vec<_>>(),
        [print, scan]
    );
    assert_eq!(found[0].scanner, None);
    assert_eq!(found[1].scanner.as_deref(), Some("COACH"));

    let today = chrono::NaiveDate::from_ymd_opt(2026, 12, 23).unwrap();
    let say = |ids: &[AssetId], print, taken| prints::answer(&lib, ids, print, &taken, today);
    say(&[print], Some(true), Taken::Set("1987-6".into())).unwrap();
    say(&[scan], Some(false), Taken::Keep).unwrap();
    // One the finder did not offer, marked by hand.
    say(&[beach], Some(true), Taken::Keep).unwrap();
    let a = Answers::load(&lib).unwrap();
    assert!(prints::likely(&cat, &a).unwrap().is_empty());
    assert_eq!(a.of(print).unwrap().taken.as_deref(), Some("1987-06"));
    assert!(!a.of(scan).unwrap().print);
    assert_eq!(a.prints().len(), 2);

    // Confirming again keeps its date; a wrong date changes nothing.
    say(&[print, beach], Some(true), Taken::Keep).unwrap();
    assert!(say(&[print], Some(true), Taken::Set("next year".into())).is_err());
    let a = Answers::load(&lib).unwrap();
    assert_eq!(a.of(print).unwrap().taken.as_deref(), Some("1987-06"));
    assert_eq!(a.of(beach).unwrap().taken, None);
    say(&[print], Some(true), Taken::Clear).unwrap();
    assert_eq!(Answers::load(&lib).unwrap().of(print).unwrap().taken, None);

    // Taken back: offered again.
    say(&[scan, print], None, Taken::Keep).unwrap();
    let found = prints::likely(&cat, &Answers::load(&lib).unwrap()).unwrap();
    assert_eq!(found.len(), 2);

    for (n, b) in names.iter().zip(&before) {
        assert_eq!(&std::fs::read(media.join(n)).unwrap(), b, "{n} changed");
    }
    assert_eq!(std::fs::read_dir(&media).unwrap().count(), names.len());
}
