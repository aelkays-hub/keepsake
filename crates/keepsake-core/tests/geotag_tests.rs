//! Tools → Place locations (ADR-103) on a real library, with a place search
//! that is not on the internet.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use keepsake_core::ai::cloud::Http;
use keepsake_core::catalog::{AssetId, Catalog, GpsPoint, TagPath, VolumeKind};
use keepsake_core::flickr::{self, tags::TagOptions};
use keepsake_core::geotag::{self, Asked, Decision, Overview, Pace, Place, Rename, Saved, Spot};
use keepsake_core::library::Library;
use keepsake_core::metadata::{Change, MetadataService};
use keepsake_core::rebuild::{add_volume, rebuild_catalog};
use keepsake_core::xmp::{sidecar, AssetXmp};

const URL: &str = "https://places.example/search";
const TOWER: GpsPoint = GpsPoint {
    lat: 43.642566,
    lon: -79.387057,
    alt_m: None,
};
const CAMERA: GpsPoint = GpsPoint {
    lat: 1.25,
    lon: 2.5,
    alt_m: Some(10.0),
};

/// Knows the CN Tower and Toronto; keeps what it was asked.
#[derive(Default)]
struct Search {
    asked: Mutex<Vec<String>>,
    status: Option<(u16, Option<i64>)>,
}

impl Search {
    fn asked(&self) -> Vec<String> {
        self.asked.lock().unwrap().clone()
    }
}

impl Http for Search {
    fn post(&self, _: &str, _: &[(&str, &str)], _: &[u8]) -> Result<(u16, String), String> {
        Err("only asked".into())
    }

    fn get_wait(
        &self,
        url: &str,
        headers: &[(&str, &str)],
    ) -> Result<(u16, String, Option<i64>), String> {
        let agent = headers.iter().find(|h| h.0 == "User-Agent").unwrap().1;
        assert!(agent.starts_with("Keepsake/") && !agent.contains('@'));
        self.asked.lock().unwrap().push(url.to_owned());
        if let Some((status, wait)) = self.status {
            return Ok((status, "<html>".into(), wait));
        }
        let body = if url.contains("CN%20Tower") {
            r#"[{"lat":"43.6425662","lon":"-79.3870568","display_name":"CN Tower, Toronto, Canada"},
                {"lat":"999","lon":"0","display_name":"nonsense"}]"#
        } else if url.contains("?q=Toronto") {
            r#"[{"lat":"43.6534817","lon":"-79.3839347","display_name":"Toronto, Canada"}]"#
        } else {
            "[]"
        };
        Ok((200, body.into(), None))
    }
}

struct World {
    tmp: tempfile::TempDir,
    lib: Library,
    cat: Catalog,
    media: PathBuf,
    ids: Vec<AssetId>,
}

const NAMES: [&str; 7] = [
    "tower.JPG",
    "tower2.JPG",
    "camera.JPG",
    "home.JPG",
    "unknown.JPG",
    "country.JPG",
    "none.JPG",
];

fn world() -> World {
    let tmp = tempfile::tempdir().unwrap();
    let media = tmp.path().join("media");
    std::fs::create_dir_all(&media).unwrap();
    for n in NAMES {
        std::fs::write(media.join(n), format!("not a real photo {n}")).unwrap();
    }
    let lib = Library::create(&tmp.path().join("lib")).unwrap();
    let mut cat = lib.open_catalog().unwrap();
    add_volume(
        &mut cat,
        &lib,
        "Media",
        VolumeKind::External,
        &media,
        false,
        None,
    )
    .unwrap();
    let ids: Vec<AssetId> = NAMES
        .iter()
        .map(|n| lib.locate(&cat, &media.join(n)).unwrap().unwrap().asset_id)
        .collect();
    let mut w = World {
        tmp,
        lib,
        cat,
        media,
        ids,
    };
    // Before the keywords: they write its sidecar.
    let id = w.ids[2];
    w.cat
        .write(|tx| {
            let mut a = tx.assets().require(id)?;
            a.gps = Some(CAMERA);
            tx.assets().update(&a)
        })
        .unwrap();
    let toronto = ["Place|Country|Canada", "Place|City|Toronto"];
    w.place(0, &[toronto[0], toronto[1], "Place|Name|CN Tower"]);
    w.place(1, &[toronto[0], toronto[1], "Place|Name|CN Tower"]);
    w.place(2, &[toronto[0], toronto[1], "Place|Name|CN Tower"]);
    w.place(3, &[toronto[0], toronto[1], "Place|Name|Our Home"]);
    w.place(4, &[toronto[0], toronto[1], "Place|Name|Nowhere Cafe"]);
    w.place(5, &[toronto[0]]);
    w
}

impl World {
    fn place(&mut self, i: usize, tags: &[&str]) {
        let tags: Vec<TagPath> = tags
            .iter()
            .map(|t| TagPath::parse_lightroom(t).unwrap())
            .collect();
        MetadataService::new(&self.lib, &mut self.cat)
            .set_user_tags(self.ids[i], &tags)
            .unwrap();
    }

    fn overview(&self) -> Overview {
        geotag::overview(&self.lib, &self.cat).unwrap()
    }

    fn named(&self, name: &str) -> Place {
        let all = self.overview().places;
        let p = all.into_iter().find(|p| p.name.as_deref() == Some(name));
        p.unwrap()
    }

    fn every_key(&self) -> Vec<String> {
        self.overview().places.into_iter().map(|p| p.key).collect()
    }

    fn ask(&self, http: &Search, pace: &Pace) -> Result<Asked, String> {
        geotag::look_up(
            &self.lib,
            &self.cat,
            &self.every_key(),
            http,
            URL,
            pace,
            &mut |_, _| {},
            &AtomicBool::new(false),
        )
        .map_err(|e| e.to_string())
    }

    fn accept(&self, name: &str, lat: f64, lon: f64) {
        let spot = Spot {
            lat,
            lon,
            label: "here".into(),
        };
        let key = self.named(name).key;
        geotag::decide(&self.lib, vec![(key, Some(Decision::Use(spot)))]).unwrap();
    }

    fn save(&mut self) -> Saved {
        let backup = self
            .tmp
            .path()
            .join(format!("{}.db", uuid::Uuid::new_v4().simple()));
        let r = geotag::save(
            &self.lib,
            &mut self.cat,
            &backup,
            &mut |_, _| {},
            &AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(backup.exists(), r.items > 0, "a copy only when it writes");
        r
    }

    fn gps(&self, i: usize) -> Option<GpsPoint> {
        self.cat
            .read(|tx| tx.assets().require(self.ids[i]))
            .unwrap()
            .gps
    }

    fn sidecar(&self, i: usize) -> AssetXmp {
        let rel = self
            .cat
            .read(|tx| tx.sidecars().for_asset(self.ids[i]))
            .unwrap()[0]
            .rel_path
            .clone();
        let p = rel.to_fs_path(&self.media);
        AssetXmp::read(&sidecar::read(&p).unwrap().unwrap().packet)
    }

    fn photos(&self) -> Vec<Vec<u8>> {
        NAMES
            .map(|n| std::fs::read(self.media.join(n)).unwrap())
            .to_vec()
    }
}

fn quick() -> Pace {
    Pace::new(Duration::from_millis(1))
}

#[test]
fn each_place_is_asked_once_and_home_never() {
    let w = world();
    let o = w.overview();
    // The country alone is listed, to be renamed; it needs no spot.
    assert_eq!((o.places.len(), o.country_only, o.camera), (4, 1, 1));
    let country = o.places.iter().find(|p| p.city.is_none()).unwrap();
    assert_eq!((country.all, country.items), (1, 0));
    let home = w.named("Our Home");
    assert!(home.home && home.private);
    let tower = w.named("CN Tower");
    assert_eq!((tower.all, tower.items, tower.private), (3, 2, false));
    assert_eq!(w.named("CN Tower").found, None);

    let http = Search::default();
    assert_eq!(w.ask(&http, &quick()).unwrap().sent, 3);
    // The cafe is not known: its city is asked too.
    assert_eq!(
        http.asked(),
        [
            "CN%20Tower%2C%20Toronto%2C%20Canada",
            "Nowhere%20Cafe%2C%20Toronto%2C%20Canada",
            "Toronto%2C%20Canada"
        ]
        .map(|q| format!("{URL}?q={q}&format=jsonv2&limit=3"))
    );
    let tower = w.named("CN Tower").found.unwrap();
    assert_eq!(tower.len(), 1, "an answer off the map is left out");
    assert_eq!(tower[0].label, "CN Tower, Toronto, Canada");
    let cafe = w.named("Nowhere Cafe");
    assert_eq!(cafe.found, Some(Vec::new()));
    assert_eq!(cafe.city_found.unwrap()[0].label, "Toronto, Canada");
    assert_eq!(w.named("Our Home").found, None);
    assert_eq!(w.named("Our Home").city_found, None);

    // Known now: nothing more is sent, and no photo has changed.
    assert_eq!(w.ask(&http, &quick()).unwrap().sent, 0);
    assert_eq!(http.asked().len(), 3);
    assert_eq!(w.gps(0), None);
}

#[test]
fn questions_are_spaced_and_a_refusal_ends_them() {
    let w = world();
    let pace = Pace::new(Duration::from_millis(150));
    let start = std::time::Instant::now();
    assert_eq!(w.ask(&Search::default(), &pace).unwrap().sent, 3);
    assert!(start.elapsed() >= Duration::from_millis(300));

    let w = world();
    let pace = quick();
    let http = Search {
        status: Some((429, Some(120))),
        ..Default::default()
    };
    assert!(w.ask(&http, &pace).unwrap_err().contains("429"));
    // Not asked again until it said so, even when clicked again.
    assert!(w.ask(&http, &pace).unwrap_err().contains("asked to wait"));
    assert_eq!(http.asked().len(), 1);
    assert_eq!(w.named("CN Tower").found, None);

    let stop = AtomicBool::new(true);
    let r = geotag::look_up(
        &w.lib,
        &w.cat,
        &w.every_key(),
        &http,
        URL,
        &quick(),
        &mut |_, _| {},
        &stop,
    )
    .unwrap();
    assert!(r.stopped && r.sent == 0);
    stop.store(false, Ordering::Relaxed);
}

#[test]
fn accepted_places_are_saved_marked_and_come_back_and_the_photos_stay() {
    let mut w = world();
    let before = w.photos();
    // Nothing accepted: nothing to save.
    assert_eq!(w.save(), Saved::default());

    w.accept("CN Tower", 43.6425662, -79.3870568);
    assert_eq!(w.named("CN Tower").waiting, 2);
    assert_eq!(w.save().items, 2);
    assert_eq!([w.gps(0), w.gps(1)], [Some(TOWER); 2]);
    assert_eq!(w.gps(2), Some(CAMERA), "the camera's own is kept");
    assert_eq!([w.gps(3), w.gps(4), w.gps(5), w.gps(6)], [None; 4]);
    let x = w.sidecar(0);
    assert_eq!((x.gps, x.gps_from_place), (Some(TOWER), true));
    assert!(!w.sidecar(2).gps_from_place);
    assert_eq!(w.named("CN Tower").waiting, 0);
    assert_eq!(w.save(), Saved::default());

    // It is told from a camera's: also after the catalog is made anew.
    let from = |cat: &Catalog, g| cat.read(|tx| geotag::from_place(tx, g)).unwrap();
    assert!(from(&w.cat, TOWER) && !from(&w.cat, CAMERA));
    drop(w.cat);
    Catalog::delete_files(&w.lib.catalog_path()).unwrap();
    w.cat = w.lib.open_catalog().unwrap();
    let volume = w.lib.volumes().unwrap()[0].id;
    rebuild_catalog(&mut w.cat, &w.lib, volume, &w.media).unwrap();
    assert_eq!(w.gps(0), Some(TOWER));
    assert!(from(&w.cat, TOWER));

    // Another spot for the place, then none.
    w.accept("CN Tower", 43.5, -79.5);
    assert_eq!(w.save().items, 2);
    assert_eq!(w.gps(0).map(|g| (g.lat, g.lon)), Some((43.5, -79.5)));
    // A place called home since loses it.
    w.place(1, &["Place|City|Toronto", "Place|Name|Home"]);
    assert_eq!(w.named("Home").waiting, 1);
    let key = w.named("CN Tower").key;
    geotag::decide(&w.lib, vec![(key, Some(Decision::Skip))]).unwrap();
    assert_eq!(w.save().items, 2);
    assert_eq!([w.gps(0), w.gps(1)], [None; 2]);
    assert_eq!(w.gps(2), Some(CAMERA));
    let x = w.sidecar(0);
    assert_eq!((x.gps, x.gps_from_place), (None, false));
    assert_eq!(w.photos(), before);
}

#[test]
fn an_address_is_asked_instead_of_the_name_and_a_new_one_anew() {
    let w = world();
    let http = Search::default();
    let cafe = w.named("Nowhere Cafe").key;
    geotag::describe(&w.lib, &cafe, Some("  CN Tower,  1 Front St "), false, None).unwrap();
    assert_eq!(
        w.named("Nowhere Cafe").address.as_deref(),
        Some("CN Tower, 1 Front St")
    );
    w.ask(&http, &quick()).unwrap();
    assert!(http.asked()[1].contains("q=CN%20Tower%2C%201%20Front%20St&"));
    assert_eq!(w.named("Nowhere Cafe").found.unwrap().len(), 1);

    // The same address keeps what was accepted; another one does not.
    w.accept("Nowhere Cafe", 43.0, -79.0);
    geotag::describe(&w.lib, &cafe, Some("CN Tower, 1 Front St"), false, None).unwrap();
    assert!(w.named("Nowhere Cafe").decision.is_some());
    geotag::describe(&w.lib, &cafe, Some("2 Front St"), false, None).unwrap();
    let p = w.named("Nowhere Cafe");
    assert_eq!((p.decision, p.found), (None, None));
    geotag::describe(&w.lib, &cafe, Some(" "), false, None).unwrap();
    assert_eq!(w.named("Nowhere Cafe").address, None);
}

#[test]
fn a_private_place_is_never_asked_and_its_spot_stays_in_the_library() {
    let mut w = world();
    let before = w.photos();
    let home = w.named("Our Home").key;
    let tower = w.named("CN Tower").key;
    // Home has an address and a spot, and nothing of it leaves.
    geotag::describe(&w.lib, &home, Some("1 Our Street, Toronto"), true, None).unwrap();
    geotag::describe(&w.lib, &tower, None, true, None).unwrap();
    let http = Search::default();
    w.ask(&http, &quick()).unwrap();
    assert!(http
        .asked()
        .iter()
        .all(|q| !q.contains("Our") && !q.contains("Tower")));
    w.accept("Our Home", 43.0, -79.0);
    w.accept("CN Tower", TOWER.lat, TOWER.lon);
    assert_eq!(w.save().items, 3);
    assert_eq!(w.gps(3).map(|g| g.lat), Some(43.0));
    for i in [0, 1, 3] {
        assert_eq!(
            (w.sidecar(i).gps, w.sidecar(i).gps_from_place),
            (None, false)
        );
    }
    // Another edit does not write it either.
    MetadataService::new(&w.lib, &mut w.cat)
        .edit_many(&[w.ids[3]], &Change::Label(Some("Red".into())));
    let x = w.sidecar(3);
    assert_eq!((x.label.as_deref(), x.gps), (Some("Red"), None));

    // Public: its sidecars get the spot by the next save. Private: lose it.
    geotag::describe(&w.lib, &tower, None, false, None).unwrap();
    assert_eq!(
        (w.named("CN Tower").waiting, w.named("Our Home").waiting),
        (2, 0)
    );
    assert_eq!(w.save().items, 2);
    assert_eq!([w.sidecar(0).gps, w.sidecar(1).gps], [Some(TOWER); 2]);
    assert!(w.sidecar(0).gps_from_place);
    geotag::describe(&w.lib, &tower, None, true, None).unwrap();
    assert_eq!(w.named("CN Tower").waiting, 2);
    // A save stopped at once leaves them waiting.
    let stopped = geotag::save(
        &w.lib,
        &mut w.cat,
        &w.tmp.path().join("s.db"),
        &mut |_, _| {},
        &AtomicBool::new(true),
    );
    assert!(stopped.unwrap().stopped);
    assert_eq!(w.named("CN Tower").waiting, 2);
    assert_eq!(w.save().items, 2);
    assert_eq!([w.sidecar(0).gps, w.sidecar(1).gps], [None; 2]);
    assert_eq!(w.gps(0), Some(TOWER));
    assert_eq!(w.named("CN Tower").waiting, 0);

    // A catalog made anew has no private spots: the next save gives them.
    drop(w.cat);
    Catalog::delete_files(&w.lib.catalog_path()).unwrap();
    w.cat = w.lib.open_catalog().unwrap();
    let volume = w.lib.volumes().unwrap()[0].id;
    rebuild_catalog(&mut w.cat, &w.lib, volume, &w.media).unwrap();
    assert_eq!((w.gps(0), w.named("CN Tower").waiting), (None, 2));
    assert_eq!(w.save().items, 3);
    assert_eq!((w.gps(0), w.sidecar(0).gps), (Some(TOWER), None));
    assert_eq!(w.photos(), before);
}

#[test]
fn home_can_be_public_and_private_places_are_no_flickr_tags() {
    let w = world();
    let tags = |i: usize| {
        let opts = TagOptions {
            camera: false,
            machine: true,
            parents: true,
            ..TagOptions::default()
        };
        flickr::prepare(&w.lib, &w.cat, w.ids[i], opts)
            .unwrap()
            .tags
    };
    assert!(tags(0).contains(&"CN Tower".to_owned()));
    // Of home, the city and "Home": no name, no coordinates.
    assert!(tags(3).contains(&"Home".to_owned()) && !tags(3).contains(&"Our Home".to_owned()));
    let home = w.named("Our Home").key;
    geotag::describe(&w.lib, &home, Some("CN Tower"), false, None).unwrap();
    assert!(tags(3).contains(&"Our Home".to_owned()));
    w.ask(&Search::default(), &quick()).unwrap();
    assert_eq!(w.named("Our Home").found.unwrap().len(), 1);
    geotag::describe(&w.lib, &w.named("CN Tower").key, None, true, None).unwrap();
    assert!(
        !tags(2).contains(&"CN Tower".to_owned()),
        "its camera's too"
    );
}

#[test]
fn an_upload_tells_where_and_of_a_private_place_only_its_city_and_what_it_is_called() {
    let mut w = world();
    let opts = |place, place_text| TagOptions {
        camera: false,
        place,
        place_text,
        ..TagOptions::default()
    };
    let on = opts(true, true);
    let told = |w: &World, i: usize, o| {
        let p = flickr::prepare(&w.lib, &w.cat, w.ids[i], o).unwrap();
        let mut tags = p.tags;
        assert_eq!(tags.pop().as_deref(), Some(flickr::tags::KEEPSAKE_TAG));
        (tags.join(" / "), p.description)
    };
    let both = |tags: &str, text: &str| (tags.to_owned(), text.to_owned());
    // Before anything was looked up: the names. A camera knows better.
    assert_eq!(
        told(&w, 0, on),
        both(
            "CN Tower / Toronto / Canada",
            "Taken at CN Tower, Toronto, Canada."
        )
    );
    assert_eq!(
        told(&w, 2, on).1,
        "Taken at CN Tower, Toronto, Canada (1.25000, 2.50000)."
    );
    assert_eq!(told(&w, 5, on), both("Canada", "Taken in Canada."));
    assert_eq!(told(&w, 6, on), both("", ""));
    assert_eq!(told(&w, 0, opts(false, false)), both("", ""));

    // The province is learned from a place of the city; a spot says its own
    // coordinates, and the city once.
    let tower = w.named("CN Tower").key;
    geotag::confirm(
        &w.lib,
        &tower,
        "290 Bremner Blvd, Toronto, ON M5V 3L9",
        Some((TOWER.lat, TOWER.lon)),
    )
    .unwrap();
    w.place(
        1,
        &[
            "Place|Country|Canada",
            "Place|City|Toronto",
            "Place|Name|CN Tower",
            "Place|Spot|SkyPod,upper deck, Toronto, Ontario",
            "Aircraft|Registration|C-FDUY",
        ],
    );
    assert_eq!(
        told(&w, 0, on).1,
        "Taken at CN Tower, Toronto, Ontario, Canada (43.64257, -79.38706)."
    );
    assert_eq!(
        told(&w, 1, on),
        both(
            "C-FDUY / SkyPod, upper deck / CN Tower / Toronto / Ontario / Canada",
            "Registration C-FDUY. Taken at SkyPod, upper deck, CN Tower, Toronto, Ontario, \
             Canada (43.64257, -79.38706)."
        )
    );
    assert_eq!(
        told(&w, 1, opts(false, true)).0,
        "C-FDUY",
        "in the description only"
    );

    // A place accepted at its city's location is not there itself.
    w.ask(&Search::default(), &quick()).unwrap();
    let cafe = w.named("Nowhere Cafe");
    let city = cafe.city_found.unwrap()[0].clone();
    geotag::decide(&w.lib, vec![(cafe.key, Some(Decision::Use(city)))]).unwrap();
    assert_eq!(
        told(&w, 4, on).1,
        "Taken at Nowhere Cafe, Toronto, Ontario, Canada."
    );

    // Home: no coordinates, whatever the library knows, and no spot.
    let home = w.named("Our Home").key;
    let street = "1 Our Street, Toronto, ON M1M 1M1";
    geotag::confirm(&w.lib, &home, street, Some((TOWER.lat, TOWER.lon))).unwrap();
    w.save();
    assert_eq!(w.gps(3), Some(TOWER));
    let at_home = both(
        "Home / Toronto / Ontario / Canada",
        "Taken at Home, Toronto, Ontario, Canada.",
    );
    assert_eq!(told(&w, 3, on), at_home);
    // Moved from home to a public place: not home's coordinates.
    w.place(
        3,
        &[
            "Place|Country|Canada",
            "Place|City|Toronto",
            "Place|Name|Nowhere Cafe",
        ],
    );
    assert_eq!(w.gps(3), Some(TOWER), "not saved yet");
    assert_eq!(
        told(&w, 3, on).1,
        "Taken at Nowhere Cafe, Toronto, Ontario, Canada."
    );

    // A friend's home: no surname, unless the user says what to call it.
    let friend = |w: &mut World, name: &str| {
        let tag = format!("Place|Name|{name}");
        w.place(4, &["Place|Country|Canada", "Place|City|Toronto", &tag]);
        let key = w.named(name).key;
        geotag::describe(&w.lib, &key, None, true, None).unwrap();
        key
    };
    for (name, called) in [
        ("Alice B's Apartment", "Alice's Home"),
        ("alice Brown House", "Alice's Home"),
        ("Parents' house", "Parents' Home"),
        ("Alice's Wedding", ""),
        ("Our cottage", ""),
    ] {
        friend(&mut w, name);
        assert_eq!(w.named(name).called, called, "{name}");
        let at = match called {
            "" => "in ".to_owned(),
            c => format!("at {c}, "),
        };
        assert_eq!(
            told(&w, 4, on).1,
            format!("Taken {at}Toronto, Ontario, Canada.")
        );
    }
    let key = friend(&mut w, "Alice B's Apartment");
    let say = |w: &World, l: &str| {
        geotag::describe(&w.lib, &key, None, true, Some(l)).unwrap();
        told(w, 4, on).0
    };
    assert_eq!(
        say(&w, " A  friend's "),
        "A friend's / Toronto / Ontario / Canada"
    );
    assert_eq!(say(&w, ""), "Toronto / Ontario / Canada");
    assert!(say(&w, "Alice's Home").starts_with("Alice's Home / "));
}

#[test]
fn a_place_is_renamed_on_everything_that_uses_it() {
    let mut w = world();
    let before = w.photos();
    w.accept("CN Tower", TOWER.lat, TOWER.lon);
    w.save();
    let rename = |w: &mut World, name: &str, to: [&str; 3], whole_city, stop| {
        let [country, city, new] = to.map(|v| Some(v.to_owned()));
        let r = Rename {
            key: w.named(name).key,
            country,
            city,
            name: new,
            whole_city,
        };
        let backup = w
            .tmp
            .path()
            .join(format!("{}.db", uuid::Uuid::new_v4().simple()));
        geotag::rename(
            &w.lib,
            &mut w.cat,
            &backup,
            &r,
            &mut |_, _| {},
            &AtomicBool::new(stop),
        )
        .map_err(|e| e.to_string())
    };
    let tags = |w: &World, i: usize| -> Vec<String> {
        w.sidecar(i)
            .user_tags
            .iter()
            .map(|t| t.to_string())
            .collect()
    };
    // With the camera's own location too, and its spot goes with it.
    let r = rename(
        &mut w,
        "CN Tower",
        ["Canada", "Toronto", " The | Tower "],
        false,
        false,
    );
    assert_eq!(r.unwrap().items, 3);
    for i in 0..3 {
        assert_eq!(
            tags(&w, i),
            [
                "Place|City|Toronto",
                "Place|Country|Canada",
                "Place|Name|The Tower"
            ]
        );
    }
    let p = w.named("The Tower");
    assert_eq!((p.located, p.waiting, p.decision.is_some()), (2, 0, true));
    assert_eq!((w.gps(0), w.gps(2)), (Some(TOWER), Some(CAMERA)));
    assert_eq!(tags(&w, 3)[2], "Place|Name|Our Home");

    // The city, in every place of it; the country alone is another place.
    let r = rename(
        &mut w,
        "The Tower",
        ["Canada", "York", "The Tower"],
        true,
        false,
    );
    assert_eq!(r.unwrap().items, 5);
    assert!((0..5).all(|i| tags(&w, i)[0] == "Place|City|York"));
    assert_eq!(tags(&w, 5), ["Place|Country|Canada"]);
    assert!(w.named("Our Home").private);

    // Only its letters' case.
    let r = rename(
        &mut w,
        "Nowhere Cafe",
        ["Canada", "York", "NOWHERE cafe"],
        false,
        false,
    );
    assert_eq!(r.unwrap().items, 1);
    assert_eq!(tags(&w, 4)[2], "Place|Name|NOWHERE cafe");
    assert_eq!(w.named("NOWHERE cafe").all, 1);

    // Home by another name is as private as before, also joined to another.
    let home = ["Canada", "York", "The Lake"];
    assert_eq!(
        rename(&mut w, "Our Home", home, false, false)
            .unwrap()
            .items,
        1
    );
    assert!(w.named("The Lake").private && !w.named("The Lake").home);
    let r = rename(
        &mut w,
        "The Lake",
        ["Canada", "York", "the tower"],
        false,
        false,
    );
    assert_eq!(r.unwrap().items, 1);
    let p = w.named("The Tower");
    assert_eq!((p.all, p.private, p.waiting), (4, true, 3));

    // Stopped at once: the old name stays, to be renamed again. No names: no.
    let to = ["Canada", "York", "Cafe"];
    assert!(
        rename(&mut w, "NOWHERE cafe", to, false, true)
            .unwrap()
            .stopped
    );
    assert_eq!(w.named("NOWHERE cafe").all, 1);
    assert!(rename(&mut w, "NOWHERE cafe", ["", " ", "|"], false, false).is_err());
    assert_eq!(w.photos(), before);
}

#[test]
fn a_spot_off_the_map_is_refused_and_stop_ends_a_save() {
    let mut w = world();
    let key = w.named("CN Tower").key;
    let spot = |lat, lon| {
        let label = String::new();
        vec![(key.clone(), Some(Decision::Use(Spot { lat, lon, label })))]
    };
    assert!(geotag::decide(&w.lib, spot(91.0, 0.0)).is_err());
    assert!(geotag::decide(&w.lib, spot(0.0, 0.0)).is_err());
    assert_eq!(w.named("CN Tower").decision, None);
    geotag::decide(&w.lib, spot(43.0, -79.0)).unwrap();
    let r = geotag::save(
        &w.lib,
        &mut w.cat,
        &w.tmp.path().join("b.db"),
        &mut |_, _| {},
        &AtomicBool::new(true),
    )
    .unwrap();
    assert!(r.stopped && r.items == 0);
    assert_eq!(w.gps(0), None);
    geotag::decide(&w.lib, vec![(key.clone(), None)]).unwrap();
    assert_eq!(w.named("CN Tower").decision, None);
}

#[test]
fn a_place_has_spots_within_it_renamed_and_taken_off_on_its_photos_only() {
    let mut w = world();
    let before = w.photos();
    let spot = |w: &mut World, i: usize, name: &str| {
        let id = w.ids[i];
        let to = Change::SetPlace(vec![(3, Some(name.to_owned()))]);
        assert!(MetadataService::new(&w.lib, &mut w.cat)
            .edit_many(&[id], &to)
            .is_empty());
    };
    let spots_of = |w: &World, i: usize| -> Vec<String> {
        w.sidecar(i)
            .user_tags
            .iter()
            .map(|t| t.to_string())
            .filter_map(|t| t.strip_prefix("Place|Spot|").map(str::to_owned))
            .collect()
    };
    let key = w.named("CN Tower").key;
    geotag::add_spot(&w.lib, &key, " Front | steps ").unwrap();
    geotag::add_spot(&w.lib, &key, "front steps").unwrap();
    assert_eq!(geotag::spots(&w.lib, &key).unwrap(), ["Front steps"]);
    // The camera's own location makes no difference; a used one is listed.
    spot(&mut w, 0, "Lookout");
    spot(&mut w, 2, "Lookout");
    spot(&mut w, 4, "Lookout");
    let listed = |w: &World, n: &str| -> Vec<(String, u64)> {
        let spots = w.named(n).spots;
        spots.into_iter().map(|s| (s.name, s.items)).collect()
    };
    assert_eq!(
        listed(&w, "CN Tower"),
        [("Front steps".to_owned(), 0), ("Lookout".to_owned(), 2)]
    );
    // Listed with other capitals than the photos have: the photos' spelling
    // is shown, as the link to them needs it.
    let cafe = w.named("Nowhere Cafe").key;
    geotag::add_spot(&w.lib, &cafe, "LOOKOUT").unwrap();
    assert_eq!(listed(&w, "Nowhere Cafe"), [("Lookout".to_owned(), 1)]);

    let set = |w: &mut World, key: &str, to: &[(Option<&str>, &str)], stop| {
        let to: Vec<_> = to
            .iter()
            .map(|(was, name)| geotag::SpotName {
                was: was.map(str::to_owned),
                name: (*name).to_owned(),
                at: None,
            })
            .collect();
        let backup = w.tmp.path().join("spots.db");
        let stop = AtomicBool::new(stop);
        let r = geotag::set_spots(&w.lib, &mut w.cat, &backup, key, &to, &mut |_, _| {}, &stop);
        let copied = backup.exists();
        let _ = std::fs::remove_file(backup);
        (r.unwrap(), copied)
    };
    // Nothing on photos changes: no copy of the catalog.
    let (r, copied) = set(&mut w, &key, &[(Some("Lookout"), "Lookout")], false);
    assert_eq!((r.items, copied), (0, false));
    let to = [(Some("Lookout"), "Deck"), (None, "Roof"), (None, " ")];
    let (r, copied) = set(&mut w, &key, &to, false);
    assert_eq!((r.items, r.failed.len(), copied), (2, 0, true));
    assert_eq!(
        (spots_of(&w, 0), spots_of(&w, 2)),
        (vec!["Deck".into()], vec!["Deck".into()])
    );
    assert_eq!(spots_of(&w, 4), ["Lookout"], "that is another place's");
    assert_eq!(geotag::spots(&w.lib, &key).unwrap(), ["Deck", "Roof"]);

    // They go with the place when it is renamed, and with a rebuild.
    let r = Rename {
        key: key.clone(),
        country: Some("Canada".into()),
        city: Some("Toronto".into()),
        name: Some("The Tower".into()),
        whole_city: false,
    };
    let backup = w.tmp.path().join("names.db");
    let go = AtomicBool::new(false);
    geotag::rename(&w.lib, &mut w.cat, &backup, &r, &mut |_, _| {}, &go).unwrap();
    let new = w.named("The Tower").key;
    assert!(geotag::spots(&w.lib, &key).unwrap().is_empty());
    assert_eq!(
        listed(&w, "The Tower"),
        [("Deck".to_owned(), 2), ("Roof".to_owned(), 0)]
    );
    let rows = w.cat.read(|tx| tx.place_report().places()).unwrap().rows;
    let deck = rows.iter().find(|r| r.spot.as_deref() == Some("Deck"));
    assert_eq!(
        deck.map(|r| (r.name.as_deref(), r.photos)),
        Some((Some("The Tower"), 2))
    );

    // Taken off the list, it is taken off the photos; stopped, it is not.
    let (r, _) = set(&mut w, &new, &[(Some("Roof"), "Roof")], true);
    assert!(r.stopped && spots_of(&w, 0) == ["Deck"]);
    let (r, _) = set(&mut w, &new, &[], false);
    assert_eq!(
        (r.items, spots_of(&w, 0).len(), spots_of(&w, 2).len()),
        (2, 0, 0)
    );
    assert!(w
        .sidecar(0)
        .user_tags
        .iter()
        .any(|t| t.to_string() == "Place|Name|The Tower"));
    assert!(listed(&w, "The Tower").is_empty());
    assert_eq!(w.photos(), before);
}

#[test]
fn an_address_the_search_does_not_know_is_confirmed_by_the_user() {
    let mut w = world();
    let before = w.photos();
    let cafe = w.named("Nowhere Cafe").key;
    let confirm = |w: &World, address: &str, at| geotag::confirm(&w.lib, &cafe, address, at);
    assert!(confirm(&w, "  ", None).is_err());
    assert!(confirm(&w, "5 Nowhere St", Some((95.0, 0.0))).is_err());
    assert_eq!(w.named("Nowhere Cafe").address, None);

    // Without coordinates: the address is kept, and no photo changes.
    confirm(&w, " 5  Nowhere St ", None).unwrap();
    let p = w.named("Nowhere Cafe");
    assert_eq!(p.address.as_deref(), Some("5 Nowhere St"));
    assert_eq!((p.decision, p.waiting), (Some(Decision::Confirmed), 0));
    assert_eq!(w.save().items, 0);

    // With them its photos get the location; without again, they lose it.
    confirm(&w, "5 Nowhere St", Some((43.5, -79.5))).unwrap();
    assert_eq!(w.named("Nowhere Cafe").waiting, 1);
    assert_eq!(w.save().items, 1);
    assert_eq!(w.gps(4).map(|g| (g.lat, g.lon)), Some((43.5, -79.5)));
    confirm(&w, "5 Nowhere St", None).unwrap();
    assert_eq!((w.save().items, w.gps(4)), (1, None));

    // A private place stays private.
    let home = w.named("Our Home").key;
    geotag::confirm(&w.lib, &home, "1 Quiet St", None).unwrap();
    assert!(w.named("Our Home").private);
    assert_eq!(w.photos(), before);
}

/// A spot's name, the one it gets, and its coordinates.
type NamedAt<'a> = (&'a str, &'a str, Option<(f64, f64)>);

#[test]
fn a_spot_with_its_own_coordinates_puts_its_photos_there() {
    let mut w = world();
    let before = w.photos();
    const DECK: (f64, f64) = (43.7, -79.4);
    const ROOF: (f64, f64) = (43.8, -79.5);
    let at = |w: &World, i: usize| w.gps(i).map(|g| (g.lat, g.lon));
    let place = (TOWER.lat, TOWER.lon);
    let set = |w: &mut World, key: &str, to: &[NamedAt]| {
        let to: Vec<_> = to
            .iter()
            .map(|(was, name, at)| geotag::SpotName {
                was: Some((*was).to_owned()),
                name: (*name).to_owned(),
                at: *at,
            })
            .collect();
        let backup = w.tmp.path().join("spots.db");
        let _ = std::fs::remove_file(&backup);
        let stop = AtomicBool::new(false);
        geotag::set_spots(&w.lib, &mut w.cat, &backup, key, &to, &mut |_, _| {}, &stop)
    };
    for i in [0, 2] {
        let to = Change::SetPlace(vec![(3, Some("Deck".to_owned()))]);
        let id = w.ids[i];
        assert!(MetadataService::new(&w.lib, &mut w.cat)
            .edit_many(&[id], &to)
            .is_empty());
    }
    let key = w.named("CN Tower").key;

    // Off the map: refused, and nothing is kept.
    assert!(set(&mut w, &key, &[("Deck", "Deck", Some((91.0, 0.0)))]).is_err());
    assert_eq!(w.named("CN Tower").spots[0].at, None);

    // The place has no location: only the spot's photo gets one, and never
    // the one with its camera's own.
    set(&mut w, &key, &[("Deck", "Deck", Some(DECK))]).unwrap();
    assert_eq!(w.named("CN Tower").spots[0].at, Some(DECK));
    assert_eq!((at(&w, 0), w.named("CN Tower").waiting), (None, 1));
    assert_eq!(w.save().items, 1);
    assert_eq!((at(&w, 0), at(&w, 1)), (Some(DECK), None));
    assert_eq!(w.gps(2), Some(CAMERA));
    let x = w.sidecar(0);
    assert_eq!(
        (x.gps.map(|g| (g.lat, g.lon)), x.gps_from_place),
        (Some(DECK), true)
    );

    // The place gets its own: the spot's photo stays at the spot.
    w.accept("CN Tower", TOWER.lat, TOWER.lon);
    assert_eq!(w.save().items, 1);
    assert_eq!((at(&w, 0), at(&w, 1)), (Some(DECK), Some(place)));
    assert_eq!(w.named("CN Tower").waiting, 0);

    // Corrected and renamed, its photo moves; the place renamed keeps it.
    set(&mut w, &key, &[("Deck", "Roof", Some(ROOF))]).unwrap();
    assert_eq!(w.save().items, 1);
    assert_eq!(at(&w, 0), Some(ROOF));
    let r = Rename {
        key: key.clone(),
        country: Some("Canada".into()),
        city: Some("Toronto".into()),
        name: Some("The Tower".into()),
        whole_city: false,
    };
    let backup = w.tmp.path().join("names.db");
    let stop = AtomicBool::new(false);
    geotag::rename(&w.lib, &mut w.cat, &backup, &r, &mut |_, _| {}, &stop).unwrap();
    let tower = w.named("The Tower");
    assert_eq!((tower.spots[0].at, tower.waiting), (Some(ROOF), 0));

    // Private: the spot's coordinates leave the sidecar too, and come back.
    geotag::describe(&w.lib, &tower.key, None, true, None).unwrap();
    assert_eq!(w.save().items, 2);
    assert_eq!((at(&w, 0), w.sidecar(0).gps), (Some(ROOF), None));
    geotag::describe(&w.lib, &tower.key, None, false, None).unwrap();
    assert_eq!(w.save().items, 2);
    assert!(w.sidecar(0).gps.is_some());

    // An older version writes the other file only: they are still there.
    let file = |n: &str| w.lib.recipes_dir().join(n);
    let places = std::fs::read_to_string(file("place-locations.json")).unwrap();
    assert!(!places.contains("43.8"));
    assert!(std::fs::read_to_string(file("spot-locations.json"))
        .unwrap()
        .contains("43.8"));

    // Without them its photo goes where the place is; and nowhere when the
    // place has none.
    set(&mut w, &tower.key, &[("Roof", "Roof", None)]).unwrap();
    assert_eq!(w.save().items, 1);
    assert_eq!(at(&w, 0), Some(place));
    set(&mut w, &tower.key, &[("Roof", "Roof", Some(ROOF))]).unwrap();
    w.save();
    geotag::decide(&w.lib, vec![(tower.key.clone(), None)]).unwrap();
    set(&mut w, &tower.key, &[]).unwrap();
    assert_eq!(w.named("The Tower").waiting, 1);
    assert_eq!(w.save().items, 1);
    assert_eq!(at(&w, 0), None);
    assert_eq!(w.photos(), before);
}

#[test]
fn a_spot_with_a_slash_is_listed_with_a_dash_and_keeps_its_coordinates() {
    let mut w = world();
    let key = w.named("CN Tower").key;
    // As an earlier version kept them.
    let file = |n: &str| w.lib.recipes_dir().join(n);
    geotag::add_spot(&w.lib, &key, "Deck").unwrap();
    let kept = std::fs::read_to_string(file("place-locations.json")).unwrap();
    assert!(kept.contains("\"Deck\""));
    std::fs::write(
        file("place-locations.json"),
        kept.replace("\"Deck\"", "\"Runway 23/5, Gate\""),
    )
    .unwrap();
    let at = serde_json::json!({
        "at": { key.as_str(): { "runway 23/5, gate": [43.7, -79.4] } },
        "given": [[43.7, -79.4]],
    });
    std::fs::write(file("spot-locations.json"), at.to_string()).unwrap();

    const NAME: &str = "Runway 23-5, Gate";
    assert_eq!(geotag::spots(&w.lib, &key).unwrap(), [NAME]);
    geotag::add_spot(&w.lib, &key, "Runway 23/5, Gate").unwrap();
    assert_eq!(geotag::spots(&w.lib, &key).unwrap(), [NAME]);

    // Every listed spot can be given to a photo, which is then put there.
    let id = w.ids[0];
    let to = Change::ReplaceKind(vec![TagPath::new(["Place", "Spot", NAME]).unwrap()]);
    assert!(MetadataService::new(&w.lib, &mut w.cat)
        .edit_many(&[id], &to)
        .is_empty());
    assert_eq!(w.named("CN Tower").spots[0].at, Some((43.7, -79.4)));
    w.save();
    assert_eq!(w.gps(0).map(|g| (g.lat, g.lon)), Some((43.7, -79.4)));

    // Typed with a slash in the list of spots.
    let to = [geotag::SpotName {
        was: Some(NAME.into()),
        name: "Runway 24L/R".into(),
        at: None,
    }];
    let backup = w.tmp.path().join("spots.db");
    let stop = AtomicBool::new(false);
    let done = geotag::set_spots(
        &w.lib,
        &mut w.cat,
        &backup,
        &key,
        &to,
        &mut |_, _| {},
        &stop,
    );
    assert!(done.unwrap().failed.is_empty());
    assert_eq!(w.named("CN Tower").spots[0].name, "Runway 24L-R");
}
