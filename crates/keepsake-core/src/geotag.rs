//! Tools → Place locations (ADR-103): coordinates for photos that have none,
//! from the country, city and place name the user gave them (ADR-092).
//!
//! Each distinct place is asked of OpenStreetMap's place search once, only
//! when the user says so, and what it found is kept in the library's
//! `recipes/place-locations.json`. Nothing is written to a photo's record
//! until the user accepted the spot for its place. A camera's own location
//! is never replaced: the locations given here are remembered as points in
//! the catalog, and marked in the sidecars.
//!
//! A place is public or private (ADR-104); one with "home" in it is private
//! until the user says otherwise. A private place is never asked about. The
//! user may give it a spot, which stays in the library: it is not written to
//! the sidecars, and the place is not offered as a Flickr tag. A place can
//! have an address, asked about instead of its name, and can be renamed on
//! everything that uses it.
//!
//! A place can have spots within it (ADR-106): a list the user makes, one of
//! which goes on a photo as the keyword `Place|Spot|…` beside its place.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::ai::cloud::Http;
use crate::catalog::{
    name_key, AssetId, AssetTag, Catalog, CatalogError, GpsPoint, PlacedItem, TagPath, TagSource,
    WriteTx,
};
use crate::library::{write_json_atomic, Library, LibraryError};
use crate::metadata::{Change, MetadataService, PLACE_KINDS, PLACE_SPOT, PLACE_TAG};

/// OpenStreetMap's own place search. Its rules (at most one question a
/// second, answers kept, a name of our own, credit shown):
/// <https://operations.osmfoundation.org/policies/nominatim/>.
pub const SERVICE: &str = "https://nominatim.openstreetmap.org/search";

/// Between two questions: a little more than the second asked for.
pub const EVERY: Duration = Duration::from_millis(1200);

/// Where the catalog keeps the points given by place name.
const POINTS_KEY: &str = "geotag.points";
/// Those of them that are private: not for the sidecars.
const PRIVATE_KEY: &str = "geotag.private";
/// Points that became private or public by a save that has not ended: the
/// sidecars of their items may be from before.
const UNSETTLED_KEY: &str = "geotag.unsettled";

/// How many answers are offered for a place.
const OFFERED: usize = 3;

/// Photos written between two looks at Stop.
const STEP: usize = 32;

/// A spot on the map, and what it is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Spot {
    pub lat: f64,
    pub lon: f64,
    pub label: String,
}

/// What the user said of a place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Use(Spot),
    /// No location for its photos.
    Skip,
    /// Its address is right, says the user, though the search does not know
    /// it (ADR-107): no location for its photos until it has a spot.
    Confirmed,
}

/// `place-locations.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// By question: what was found (nothing is an answer too).
    answers: BTreeMap<String, Vec<Spot>>,
    /// By [`key`].
    decisions: BTreeMap<String, Decision>,
    /// By [`key`]: what to look for instead of the names.
    addresses: BTreeMap<String, String>,
    /// By [`key`], where it is not as [`is_home`] has it.
    private: BTreeMap<String, bool>,
    /// By [`key`]: the spots within it, as the user listed them.
    spots: BTreeMap<String, Vec<String>>,
    /// In a file of its own: a version from before it leaves it as it is.
    #[serde(skip)]
    points: SpotPoints,
    /// By [`key`]: what a private place is called outside the library, where
    /// it is not as [`called`] has it; empty: nothing. In a file of its own
    /// too.
    #[serde(skip)]
    labels: BTreeMap<String, String>,
}

/// `spot-locations.json` (ADR-108).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct SpotPoints {
    /// By the [`key`] of the place and the [`name_key`] of the spot.
    at: BTreeMap<String, BTreeMap<String, (f64, f64)>>,
    /// Every point a spot has or had: photos still there whose spot has
    /// another now, or none, are moved by the next save.
    given: Vec<(f64, f64)>,
}

impl SpotPoints {
    /// These are the points of the spots within the place `key`.
    fn put(&mut self, key: &str, of: BTreeMap<String, (f64, f64)>) {
        for p in of.values() {
            if !self.given.contains(p) {
                self.given.push(*p);
            }
        }
        if of.is_empty() {
            self.at.remove(key);
        } else {
            self.at.insert(key.to_owned(), of);
        }
    }
}

impl Kept {
    fn called(&self, key: &str, name: Option<&str>) -> String {
        let own = self.labels.get(key).cloned();
        own.unwrap_or_else(|| called(name))
    }

    fn private(&self, key: &str, home: bool) -> bool {
        self.private.get(key).copied().unwrap_or(home)
    }

    fn set_private(&mut self, key: &str, home: bool, private: bool) {
        if private == home {
            self.private.remove(key);
        } else {
            self.private.insert(key.to_owned(), private);
        }
    }
}

fn path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("place-locations.json")
}

/// Held while the file is read, changed and written: the screen's choices
/// and a running search both change it.
static FILE: Mutex<()> = Mutex::new(());

fn points_path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("spot-locations.json")
}

fn labels_path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("place-labels.json")
}

fn load(lib: &Library) -> Result<Kept, LibraryError> {
    let mut kept: Kept = read(&path(lib))?;
    kept.points = read(&points_path(lib))?;
    kept.labels = read(&labels_path(lib))?;
    // Spots listed with a `/` before it became a `-`.
    for of in kept.spots.values_mut() {
        *of = tidy_spots(std::mem::take(of));
    }
    for of in kept.points.at.values_mut() {
        *of = std::mem::take(of)
            .into_iter()
            .map(|(name, p)| (plain(&name), p))
            .collect();
    }
    Ok(kept)
}

/// `name` as a keyword can have it: no `|`, and `Runway 23/5` is
/// `Runway 23-5`, as in the names of aircraft.
fn plain(name: &str) -> String {
    name.replace('|', " ").replace('/', "-")
}

fn read<T: Default + serde::de::DeserializeOwned>(at: &Path) -> Result<T, LibraryError> {
    match std::fs::read(at) {
        Ok(b) => Ok(serde_json::from_slice(&b)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.into()),
    }
}

fn change(lib: &Library, f: impl FnOnce(&mut Kept)) -> Result<(), LibraryError> {
    let _one = FILE.lock().unwrap_or_else(|p| p.into_inner());
    let mut k = load(lib)?;
    let (points, labels) = (k.points.clone(), k.labels.clone());
    f(&mut k);
    if k.points != points {
        write_json_atomic(&points_path(lib), &k.points)?;
    }
    if k.labels != labels {
        write_json_atomic(&labels_path(lib), &k.labels)?;
    }
    write_json_atomic(&path(lib), &k)
}

/// One place, however it is capitalised.
pub fn key(country: Option<&str>, city: Option<&str>, name: Option<&str>) -> String {
    [country, city, name]
        .map(|v| v.map(name_key).unwrap_or_default())
        .join("|")
}

/// "My home", "Home of …": private until the user says otherwise.
fn is_home(values: &[Option<&str>]) -> bool {
    values
        .iter()
        .flatten()
        .any(|v| v.to_lowercase().contains("home"))
}

/// A place of the library.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub key: String,
    pub country: Option<String>,
    pub city: Option<String>,
    pub name: Option<String>,
    pub home: bool,
    /// Never looked up; its location and name stay in the library.
    pub private: bool,
    /// What it is called outside the library while it is private; empty:
    /// only its city is told.
    pub called: String,
    /// What is looked for instead of its names.
    pub address: Option<String>,
    /// All its photos and videos.
    pub all: u64,
    /// Those whose camera gave no location; none for a country alone.
    pub items: u64,
    /// Those of them that have a location from their place's name.
    pub located: u64,
    /// Those that saving would change now.
    pub waiting: u64,
    /// What the search found by its name (by city when it has no name);
    /// `None`: not asked yet.
    pub found: Option<Vec<Spot>>,
    /// What it found of its city, when the name was not found.
    pub city_found: Option<Vec<Spot>>,
    pub decision: Option<Decision>,
    /// The spots within it, listed or used, by name.
    pub spots: Vec<PlaceSpot>,
}

/// A spot within a place.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceSpot {
    pub name: String,
    /// The photos and videos of the place that are there.
    pub items: u64,
    /// Its own coordinates (ADR-108); `None`: its photos have the place's.
    pub at: Option<(f64, f64)>,
}

/// What the screen shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Overview {
    /// By country, city and name.
    pub places: Vec<Place>,
    /// Items with a country alone: too wide for a location.
    pub country_only: u64,
    /// Items with a place and their camera's own location: left alone.
    pub camera: u64,
}

struct Item {
    id: AssetId,
    gps: Option<GpsPoint>,
    /// The [`name_key`] of its spot.
    spot: Option<String>,
}

struct Group {
    country: Option<String>,
    city: Option<String>,
    name: Option<String>,
    home: bool,
    private: bool,
    address: Option<String>,
    /// Without a location of their camera's own.
    items: Vec<Item>,
    /// With one.
    camera: Vec<AssetId>,
    /// By [`name_key`]: each spot, as spelled, and those of its items there.
    spots: BTreeMap<String, (String, Vec<AssetId>)>,
    /// The coordinates of those that have their own.
    points: BTreeMap<String, (f64, f64)>,
}

/// The places by [`key`], and what the user said of them.
struct Groups {
    by_key: BTreeMap<String, Group>,
    kept: Kept,
    /// The private points as the catalog has them, and as they are to be.
    private: Vec<(f64, f64)>,
    to_be_private: Vec<(f64, f64)>,
    /// Points whose items need their sidecars written again.
    unsettled: Vec<(f64, f64)>,
}

fn groups(lib: &Library, cat: &Catalog) -> Result<Groups, LibraryError> {
    let kept = load(lib)?;
    let (items, points, private, mut unsettled) = cat.read(|tx| {
        let points = |k| Ok::<_, CatalogError>(points_of(tx.meta().get(k)?));
        Ok::<_, CatalogError>((
            tx.place_report().placed()?,
            points(POINTS_KEY)?,
            points(PRIVATE_KEY)?,
            points(UNSETTLED_KEY)?,
        ))
    })?;
    let mut out: BTreeMap<String, Group> = BTreeMap::new();
    for PlacedItem {
        id,
        country,
        city,
        name,
        spot,
        gps,
    } in items
    {
        let k = key(country.as_deref(), city.as_deref(), name.as_deref());
        let g = out.entry(k).or_insert_with_key(|k| {
            let home = is_home(&[country.as_deref(), city.as_deref(), name.as_deref()]);
            Group {
                private: kept.private(k, home),
                address: kept.addresses.get(k).cloned(),
                home,
                country,
                city,
                name,
                items: Vec::new(),
                camera: Vec::new(),
                points: kept.points.at.get(k).cloned().unwrap_or_default(),
                spots: kept
                    .spots
                    .get(k)
                    .into_iter()
                    .flatten()
                    .map(|s| (name_key(s), (s.clone(), Vec::new())))
                    .collect(),
            }
        });
        let at = spot.as_deref().map(name_key);
        if let (Some(s), Some(k)) = (spot, &at) {
            // Spelled as on the photos, so its name finds them.
            let e = g.spots.entry(k.clone()).or_default();
            e.0 = s;
            e.1.push(id);
        }
        if gps.is_some_and(|g| !is_one_of(&points, g)) {
            g.camera.push(id);
        } else {
            g.items.push(Item { id, gps, spot: at });
        }
    }
    let mut to_be_private: Vec<(f64, f64)> = Vec::new();
    for (k, g) in out.iter().filter(|(_, g)| g.private) {
        let own = g.target(kept.decisions.get(k)).map(|p| (p.lat, p.lon));
        for (lat, lon) in own.into_iter().chain(g.points.values().copied()) {
            if !is_one_of(&to_be_private, point(lat, lon)) {
                to_be_private.push((lat, lon));
            }
        }
    }
    for (some, other) in [(&private, &to_be_private), (&to_be_private, &private)] {
        unsettled.extend(some.iter().filter(|p| !other.contains(p)));
    }
    Ok(Groups {
        by_key: out,
        kept,
        private,
        to_be_private,
        unsettled,
    })
}

impl Group {
    /// Whether it says enough for a spot: a country alone does not.
    fn locatable(&self, decision: Option<&Decision>) -> bool {
        self.city.is_some()
            || self.name.is_some()
            || self.address.is_some()
            || decision.is_some()
            || !self.points.is_empty()
            || self.items.iter().any(|i| i.gps.is_some())
    }

    /// Its question, and its city's when it has a name or address and a city.
    fn questions(&self) -> (String, Option<String>) {
        let ask = |parts: &[&Option<String>]| {
            parts
                .iter()
                .filter_map(|p| p.as_deref())
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let more = self.name.is_some() || self.address.is_some();
        let city = (more && self.city.is_some()).then(|| ask(&[&self.city, &self.country]));
        let own = match &self.address {
            Some(a) => a.clone(),
            None => ask(&[&self.name, &self.city, &self.country]),
        };
        (own, city)
    }

    /// The location its items are to have, but for those at a spot with its
    /// own; `None`: none from here.
    fn target(&self, decision: Option<&Decision>) -> Option<GpsPoint> {
        match decision {
            Some(Decision::Use(s)) => Some(point(s.lat, s.lon)),
            _ => None,
        }
    }

    /// The items whose location is not the one they are to have, or whose
    /// sidecars say too much or too little of it; and that location: their
    /// spot's, or else the place's. With no decision and no coordinates of a
    /// spot there is nothing to do, but to take a location off a private
    /// place's, or one that a spot gave and the item is not at any more.
    fn waiting(&self, kept: &Kept, key: &str, unsettled: &[(f64, f64)]) -> Vec<Waiting> {
        let decision = kept.decisions.get(key);
        let of_place = self.target(decision);
        self.items
            .iter()
            .filter_map(|i| {
                let own = i.spot.as_ref().and_then(|s| self.points.get(s));
                let target = own.map(|&(lat, lon)| point(lat, lon)).or(of_place);
                let decided = decision.is_some()
                    || self.private
                    || own.is_some()
                    || i.gps.is_some_and(|g| is_one_of(&kept.points.given, g));
                let wrong = match (i.gps, target) {
                    (Some(a), Some(b)) => !same(a, (b.lat, b.lon)) || is_one_of(unsettled, a),
                    (None, None) => false,
                    _ => true,
                };
                (decided && wrong).then_some((i.id, target))
            })
            .collect()
    }
}

/// An item, and the location it is to have.
type Waiting = (AssetId, Option<GpsPoint>);

fn point(lat: f64, lon: f64) -> GpsPoint {
    GpsPoint {
        lat,
        lon,
        alt_m: None,
    }
}

/// Every place of the library, what was found for it and what was decided.
pub fn overview(lib: &Library, cat: &Catalog) -> Result<Overview, LibraryError> {
    let Groups {
        by_key,
        kept,
        unsettled,
        ..
    } = groups(lib, cat)?;
    let (mut country_only, mut camera) = (0, 0);
    let places = by_key
        .into_iter()
        .map(|(key, g)| {
            let (own, city) = g.questions();
            let decision = kept.decisions.get(&key).cloned();
            let found = |q: &str| kept.answers.get(q).filter(|_| !g.private).cloned();
            let count = g.items.len() as u64;
            let locatable = g.locatable(decision.as_ref());
            camera += g.camera.len() as u64;
            if !locatable {
                country_only += count;
            }
            Place {
                home: g.home,
                private: g.private,
                all: count + g.camera.len() as u64,
                items: if locatable { count } else { 0 },
                located: g.items.iter().filter(|i| i.gps.is_some()).count() as u64,
                waiting: g.waiting(&kept, &key, &unsettled).len() as u64,
                found: found(&own),
                city_found: city.and_then(|q| found(&q)),
                decision,
                spots: g
                    .spots
                    .into_iter()
                    .map(|(k, (name, ids))| PlaceSpot {
                        at: g.points.get(&k).copied(),
                        items: ids.len() as u64,
                        name,
                    })
                    .collect(),
                called: kept.called(&key, g.name.as_deref()),
                address: g.address,
                country: g.country,
                city: g.city,
                name: g.name,
                key,
            }
        })
        .collect();
    Ok(Overview {
        places,
        country_only,
        camera,
    })
}

/// To the tenth of a metre, as a point is kept.
fn rounded(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

fn checked(s: Spot) -> Result<Spot, LibraryError> {
    let ok = (-90.0..=90.0).contains(&s.lat)
        && (-180.0..=180.0).contains(&s.lon)
        && !(s.lat == 0.0 && s.lon == 0.0);
    if !ok {
        return Err(LibraryError::Invalid(format!(
            "{}, {} is not a place on the map",
            s.lat, s.lon
        )));
    }
    Ok(Spot {
        lat: rounded(s.lat),
        lon: rounded(s.lon),
        label: s.label.trim().to_owned(),
    })
}

/// Keep what the user said of these places (`None`: nothing any more). No
/// photo's record changes until [`save`].
pub fn decide(lib: &Library, said: Vec<(String, Option<Decision>)>) -> Result<(), LibraryError> {
    let said = said
        .into_iter()
        .map(|(k, d)| {
            let d = match d {
                Some(Decision::Use(s)) => Some(Decision::Use(checked(s)?)),
                other => other,
            };
            Ok((k, d))
        })
        .collect::<Result<Vec<_>, LibraryError>>()?;
    change(lib, |kept| {
        for (k, d) in said {
            match d {
                Some(d) => kept.decisions.insert(k, d),
                None => kept.decisions.remove(&k),
            };
        }
    })
}

/// The user's word that `address` is this place's, whatever the search knows
/// (ADR-107); `at`: its coordinates, for its photos. Whether it is private
/// stays. No photo's record changes until [`save`].
pub fn confirm(
    lib: &Library,
    key: &str,
    address: &str,
    at: Option<(f64, f64)>,
) -> Result<(), LibraryError> {
    let address =
        tidy(address).ok_or_else(|| LibraryError::Invalid("type the address first".into()))?;
    let decision = match at {
        Some((lat, lon)) => Decision::Use(checked(Spot {
            lat,
            lon,
            label: address.clone(),
        })?),
        None => Decision::Confirmed,
    };
    change(lib, |kept| {
        kept.addresses.insert(key.to_owned(), address);
        kept.decisions.insert(key.to_owned(), decision);
    })
}

/// Keep a place's address (none: its names are looked for) and whether it is
/// private; and with a `label`, what it is called outside the library while
/// it is. With another address a public place is looked up anew: what was
/// decided for the old one is forgotten. No photo's record changes until
/// [`save`].
pub fn describe(
    lib: &Library,
    key: &str,
    address: Option<&str>,
    private: bool,
    label: Option<&str>,
) -> Result<(), LibraryError> {
    let address = address.and_then(tidy);
    let home = is_home(&[Some(key)]);
    change(lib, |kept| {
        if kept.addresses.get(key) != address.as_ref() {
            match address {
                Some(a) => kept.addresses.insert(key.to_owned(), a),
                None => kept.addresses.remove(key),
            };
            if !private {
                kept.decisions.remove(key);
            }
        }
        kept.set_private(key, home, private);
        if let Some(l) = label {
            let l = tidy(l).unwrap_or_default();
            if l == called(key.split('|').nth(2)) {
                kept.labels.remove(key);
            } else {
                kept.labels.insert(key.to_owned(), l);
            }
        }
    })
}

/// As typed, on one line; `None` when that is nothing.
fn tidy(typed: &str) -> Option<String> {
    let s = typed.split_whitespace().collect::<Vec<_>>().join(" ");
    (!s.is_empty()).then_some(s)
}

/// A place to rename: on all its items, its camera's locations or not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rename {
    /// Its [`key`].
    pub key: String,
    pub country: Option<String>,
    pub city: Option<String>,
    pub name: Option<String>,
    /// The other places of its city get its new country and city too.
    pub whole_city: bool,
}

/// Rename a place on every photo and video that has it: catalog and
/// sidecars, never the photo. Its address, spot and privacy go with it; when
/// there is a place of the new name already, both are one from then on, with
/// that one's address and spot, and private if either was. The catalog is
/// copied to `backup` first. Stopped half way, the rest keep the old name.
pub fn rename(
    lib: &Library,
    cat: &mut Catalog,
    backup: &std::path::Path,
    r: &Rename,
    progress: &mut dyn FnMut(u64, u64),
    stop: &AtomicBool,
) -> Result<Saved, LibraryError> {
    // A `|` would start another step of the keyword.
    let clean = |v: &Option<String>| v.as_deref().and_then(|v| tidy(&plain(v)));
    let (country, city, name) = (clean(&r.country), clean(&r.city), clean(&r.name));
    if country.is_none() && city.is_none() && name.is_none() {
        return Err(LibraryError::Invalid(
            "a place needs a country, a city or a name".into(),
        ));
    }
    let Groups { by_key, .. } = groups(lib, cat)?;
    let Some(this) = by_key.get(&r.key) else {
        return Err(LibraryError::Invalid("that place is not used".into()));
    };
    let at = |g: &Group| key(g.country.as_deref(), g.city.as_deref(), None);
    let mut work = Vec::new();
    for (k, g) in &by_key {
        let to = if *k == r.key {
            [country.clone(), city.clone(), name.clone()]
        } else if r.whole_city && this.city.is_some() && at(g) == at(this) {
            [country.clone(), city.clone(), g.name.clone()]
        } else {
            continue;
        };
        let was = [&g.country, &g.city, &g.name];
        let set: Vec<(usize, Option<String>)> = (0..PLACE_KINDS.len())
            .filter(|&i| *was[i] != to[i])
            .map(|i| (i, to[i].clone()))
            .collect();
        if !set.is_empty() && to.iter().any(Option::is_some) {
            work.push((k, g, to, set));
        }
    }
    let total = work
        .iter()
        .map(|(_, g, ..)| (g.items.len() + g.camera.len()) as u64)
        .sum();
    let mut out = Saved::default();
    if total == 0 {
        return Ok(out);
    }
    if let Some(dir) = backup.parent() {
        std::fs::create_dir_all(dir)?;
    }
    cat.snapshot_to(backup)?;
    progress(0, total);
    let mut done = 0;
    for (from, g, to, set) in work {
        let to_key = key(to[0].as_deref(), to[1].as_deref(), to[2].as_deref());
        let home = is_home(&[to[0].as_deref(), to[1].as_deref(), to[2].as_deref()]);
        // First, so that no photo is of a place less private than it was.
        if *from != to_key {
            change(lib, |kept| {
                let there = by_key.contains_key(&to_key) && kept.private(&to_key, home);
                kept.set_private(&to_key, home, g.private || there);
                if let Some(a) = kept.addresses.get(from).cloned() {
                    kept.addresses.entry(to_key.clone()).or_insert(a);
                }
                if let Some(d) = kept.decisions.get(from).cloned() {
                    kept.decisions.entry(to_key.clone()).or_insert(d);
                }
                if let Some(l) = kept.labels.get(from).cloned() {
                    kept.labels.entry(to_key.clone()).or_insert(l);
                }
                if let Some(s) = kept.spots.get(from).cloned() {
                    let there = kept.spots.entry(to_key.clone()).or_default();
                    *there = tidy_spots(there.iter().cloned().chain(s));
                }
                if let Some(mut of) = kept.points.at.get(from).cloned() {
                    of.extend(kept.points.at.remove(&to_key).unwrap_or_default());
                    kept.points.put(&to_key, of);
                }
            })?;
        }
        // The same words in another case: one keyword, spelled anew.
        for (i, v) in &set {
            let was = [&g.country, &g.city, &g.name][*i];
            if let (Some(v), Some(was)) = (v, was) {
                if name_key(v) == name_key(was) {
                    let path = TagPath::new([PLACE_TAG, PLACE_KINDS[*i], v.as_str()])?;
                    cat.write(|tx| tx.tags().respell(&path))?;
                }
            }
        }
        let ids: Vec<AssetId> = g
            .items
            .iter()
            .map(|i| i.id)
            .chain(g.camera.iter().copied())
            .collect();
        let failed_before = out.failed.len();
        let to_do = Change::SetPlace(set);
        for chunk in ids.chunks(STEP) {
            if stop.load(Ordering::Relaxed) {
                out.stopped = true;
                return Ok(out);
            }
            edit(lib, cat, chunk, &to_do, &mut out);
            done += chunk.len() as u64;
            progress(done, total);
        }
        if *from != to_key && out.failed.len() == failed_before {
            change(lib, |kept| {
                kept.addresses.remove(from);
                kept.decisions.remove(from);
                kept.private.remove(from);
                kept.spots.remove(from);
                kept.labels.remove(from);
                kept.points.at.remove(from);
            })?;
        }
    }
    Ok(out)
}

/// Names of spots as they are kept: one line each, no `|` or `/`, each once.
fn tidy_spots(names: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for n in names {
        if let Some(n) = tidy(&plain(&n)) {
            out.entry(name_key(&n)).or_insert(n);
        }
    }
    out.into_values().collect()
}

/// The spots the user listed within the place `key`.
pub fn spots(lib: &Library, key: &str) -> Result<Vec<String>, LibraryError> {
    Ok(load(lib)?.spots.remove(key).unwrap_or_default())
}

/// List one more spot within the place `key`.
pub fn add_spot(lib: &Library, key: &str, name: &str) -> Result<(), LibraryError> {
    change(lib, |kept| {
        let of = kept.spots.entry(key.to_owned()).or_default();
        *of = tidy_spots(of.iter().cloned().chain([name.to_owned()]));
    })
}

/// A spot to keep: its name now (none: a new one) and the one it gets.
#[derive(Debug, Clone, PartialEq)]
pub struct SpotName {
    pub was: Option<String>,
    pub name: String,
    /// Its own coordinates (ADR-108); `None`: its photos have the place's.
    pub at: Option<(f64, f64)>,
}

/// Make these the spots within the place `key`. One with another name is
/// renamed on every photo and video that has it; one that is not among them
/// is taken off. Catalog and sidecars, never the photo. The catalog is
/// copied to `backup` first when any changes. Their coordinates go on the
/// photos with the next [`save`].
pub fn set_spots(
    lib: &Library,
    cat: &mut Catalog,
    backup: &std::path::Path,
    key: &str,
    to: &[SpotName],
    progress: &mut dyn FnMut(u64, u64),
    stop: &AtomicBool,
) -> Result<Saved, LibraryError> {
    let mut points = BTreeMap::new();
    for s in to {
        let (Some((lat, lon)), Some(name)) = (s.at, tidy_spots([s.name.clone()]).pop()) else {
            continue;
        };
        let label = String::new();
        let p = checked(Spot { lat, lon, label })?;
        points.entry(name_key(&name)).or_insert((p.lat, p.lon));
    }
    let Groups { mut by_key, .. } = groups(lib, cat)?;
    let now = by_key.remove(key).map(|g| g.spots).unwrap_or_default();
    // Two that get one name are spelled the same.
    let names = tidy_spots(to.iter().map(|s| s.name.clone()));
    let spelled = |n: &str| {
        let n = tidy_spots([n.to_owned()]).pop()?;
        names.iter().find(|x| name_key(x) == name_key(&n)).cloned()
    };
    let mut work = Vec::new();
    for (k, (was, ids)) in now {
        let goes = to
            .iter()
            .find(|s| s.was.as_deref().is_some_and(|w| name_key(w) == k))
            .and_then(|s| spelled(&s.name))
            // Taken out and typed again: it stays.
            .or_else(|| spelled(&was));
        if goes.as_deref() != Some(was.as_str()) && !ids.is_empty() {
            work.push((was, goes, ids));
        }
    }
    let total = work.iter().map(|(.., ids)| ids.len() as u64).sum();
    let mut out = Saved::default();
    if total > 0 {
        if let Some(dir) = backup.parent() {
            std::fs::create_dir_all(dir)?;
        }
        cat.snapshot_to(backup)?;
        progress(0, total);
    }
    // First, so that a name in use is always listed.
    change(lib, |kept| {
        if names.is_empty() {
            kept.spots.remove(key);
        } else {
            kept.spots.insert(key.to_owned(), names.clone());
        }
        kept.points.put(key, points);
    })?;
    let mut done = 0;
    for (was, goes, ids) in work {
        if let Some(n) = goes.as_deref().filter(|n| name_key(n) == name_key(&was)) {
            // The same words in another case: one keyword, spelled anew.
            let path = TagPath::new([PLACE_TAG, PLACE_SPOT, n])?;
            cat.write(|tx| tx.tags().respell(&path))?;
        }
        let to_do = Change::SetPlace(vec![(PLACE_KINDS.len(), goes)]);
        for chunk in ids.chunks(STEP) {
            if stop.load(Ordering::Relaxed) {
                out.stopped = true;
                return Ok(out);
            }
            edit(lib, cat, chunk, &to_do, &mut out);
            done += chunk.len() as u64;
            progress(done, total);
        }
    }
    Ok(out)
}

fn edit(lib: &Library, cat: &mut Catalog, ids: &[AssetId], c: &Change, out: &mut Saved) {
    let failed = MetadataService::new(lib, cat).edit_many(ids, c);
    out.items += (ids.len() - failed.len()) as u64;
    out.failed
        .extend(failed.into_iter().map(|(id, e)| (id, e.to_string())));
}

/// What a private place is called outside the library unless the user says
/// otherwise: a home is "Home", or "Alice's Home" for "Alice B's Apartment",
/// so no surname is told. Empty when it is not clearly someone's home: then
/// only its city is told.
fn called(name: Option<&str>) -> String {
    let words: Vec<String> = name
        .unwrap_or_default()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    let (Some(first), Some(last)) = (words.first(), words.last()) else {
        return String::new();
    };
    let last = last.to_lowercase();
    let first_low = first.to_lowercase();
    let is_dwelling = ["home", "house", "condo", "flat", "villa", "residence"]
        .contains(&last.as_str())
        || last.starts_with("apart")
        || last.starts_with("appart");
    if first_low == "home" {
        return "Home".into();
    }
    if !is_dwelling || words.len() == 1 {
        return String::new();
    }
    if ["my", "our", "the"].contains(&first_low.as_str()) {
        return if last == "home" { "Home" } else { "" }.into();
    }
    let who = first.replace('\u{2019}', "'");
    if who.ends_with("'s") || who.ends_with("s'") {
        format!("{} Home", titled(&who))
    } else {
        format!("{}'s Home", titled(&who))
    }
}

/// With its first letter large.
fn titled(word: &str) -> String {
    let mut c = word.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// A country's names, and its provinces or states with their codes.
type Regions = (
    &'static [&'static str],
    &'static [(&'static str, &'static str)],
);

/// The provinces and states that addresses are written with.
const REGIONS: [Regions; 3] = [
    (
        &["canada"],
        &[
            ("Alberta", "AB"),
            ("British Columbia", "BC"),
            ("Manitoba", "MB"),
            ("New Brunswick", "NB"),
            ("Newfoundland and Labrador", "NL"),
            ("Northwest Territories", "NT"),
            ("Nova Scotia", "NS"),
            ("Nunavut", "NU"),
            ("Ontario", "ON"),
            ("Prince Edward Island", "PE"),
            ("Quebec", "QC"),
            ("Saskatchewan", "SK"),
            ("Yukon", "YT"),
        ],
    ),
    (
        &["united states", "united states of america", "usa", "us"],
        &[
            ("Alabama", "AL"),
            ("Alaska", "AK"),
            ("Arizona", "AZ"),
            ("Arkansas", "AR"),
            ("California", "CA"),
            ("Colorado", "CO"),
            ("Connecticut", "CT"),
            ("Delaware", "DE"),
            ("District of Columbia", "DC"),
            ("Florida", "FL"),
            ("Georgia", "GA"),
            ("Hawaii", "HI"),
            ("Idaho", "ID"),
            ("Illinois", "IL"),
            ("Indiana", "IN"),
            ("Iowa", "IA"),
            ("Kansas", "KS"),
            ("Kentucky", "KY"),
            ("Louisiana", "LA"),
            ("Maine", "ME"),
            ("Maryland", "MD"),
            ("Massachusetts", "MA"),
            ("Michigan", "MI"),
            ("Minnesota", "MN"),
            ("Mississippi", "MS"),
            ("Missouri", "MO"),
            ("Montana", "MT"),
            ("Nebraska", "NE"),
            ("Nevada", "NV"),
            ("New Hampshire", "NH"),
            ("New Jersey", "NJ"),
            ("New Mexico", "NM"),
            ("New York", "NY"),
            ("North Carolina", "NC"),
            ("North Dakota", "ND"),
            ("Ohio", "OH"),
            ("Oklahoma", "OK"),
            ("Oregon", "OR"),
            ("Pennsylvania", "PA"),
            ("Rhode Island", "RI"),
            ("South Carolina", "SC"),
            ("South Dakota", "SD"),
            ("Tennessee", "TN"),
            ("Texas", "TX"),
            ("Utah", "UT"),
            ("Vermont", "VT"),
            ("Virginia", "VA"),
            ("Washington", "WA"),
            ("West Virginia", "WV"),
            ("Wisconsin", "WI"),
            ("Wyoming", "WY"),
        ],
    ),
    (
        &["australia"],
        &[
            ("Australian Capital Territory", "ACT"),
            ("New South Wales", "NSW"),
            ("Northern Territory", "NT"),
            ("Queensland", "QLD"),
            ("South Australia", "SA"),
            ("Tasmania", "TAS"),
            ("Victoria", "VIC"),
            ("Western Australia", "WA"),
        ],
    ),
];

/// The province or state of a city, from what the place search and the
/// addresses of the places there say; `None` where they do not, or where
/// addresses go without.
fn region(kept: &Kept, country: Option<&str>, city: Option<&str>) -> Option<&'static str> {
    let (country, city) = (name_key(country?), name_key(city?));
    let known = REGIONS
        .iter()
        .find(|(names, _)| names.contains(&country.as_str()))?
        .1;
    let there = format!("{country}|{city}|");
    // The last: a street or county can have a state's name too.
    let named = |text: &str| {
        text.rsplit(',').find_map(|part| {
            let part = name_key(part).replace('\u{e9}', "e");
            known.iter().find(|(n, _)| name_key(n) == part).map(|r| r.0)
        })
    };
    // "ON" of "Toronto, ON M5V 3L9": in capitals, as codes are.
    let coded = |text: &str| {
        text.rsplit([',', ' '])
            .find_map(|w| known.iter().find(|(_, c)| *c == w).map(|r| r.0))
    };
    let found = kept
        .decisions
        .iter()
        .filter(|(k, _)| k.starts_with(&there))
        .filter_map(|(_, d)| match d {
            Decision::Use(s) => named(&s.label),
            _ => None,
        });
    let typed = kept
        .addresses
        .iter()
        .filter(|(k, _)| k.starts_with(&there))
        .filter_map(|(_, a)| named(a).or_else(|| coded(a)));
    let mut votes: BTreeMap<&'static str, usize> = BTreeMap::new();
    for r in found.chain(typed) {
        *votes.entry(r).or_default() += 1;
    }
    votes.into_iter().max_by_key(|(_, n)| *n).map(|(r, _)| r)
}

/// Where a photo was taken, as it may be told outside the library.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Told {
    /// The place is private: nothing here says where in its city it is, and
    /// a file sent must not either.
    pub private: bool,
    pub spot: Option<String>,
    /// Of a private place: what it is called instead.
    pub name: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub country: Option<String>,
    /// Never of a private place.
    pub at: Option<(f64, f64)>,
}

fn is_place(t: &AssetTag) -> bool {
    let s = t.path.segments();
    s.first()
        .is_some_and(|s| name_key(s) == name_key(PLACE_TAG))
}

/// Where `asset` was taken, from its `keywords`, as it may be told.
pub fn told(
    lib: &Library,
    cat: &Catalog,
    asset: AssetId,
    keywords: &[AssetTag],
) -> Result<Told, LibraryError> {
    let all = |kind: &str| -> Vec<String> {
        keywords
            .iter()
            .filter(|t| t.source == TagSource::User && is_place(t))
            .filter(|t| t.path.segments().len() > 2)
            .filter(|t| name_key(&t.path.segments()[1]) == name_key(kind))
            .map(|t| t.path.segments()[2..].join("|"))
            .collect()
    };
    let [countries, cities, names] = PLACE_KINDS.map(all);
    let last = |v: &[String]| v.iter().max().cloned();
    let (country, city, name) = (last(&countries), last(&cities), last(&names));
    let kept = load(lib)?;
    let k = key(country.as_deref(), city.as_deref(), name.as_deref());
    // One private name is enough, should a photo have two.
    let hidden = |n: Option<&str>| {
        let k = key(country.as_deref(), city.as_deref(), n);
        kept.private(&k, is_home(&[country.as_deref(), city.as_deref(), n]))
    };
    let private = hidden(name.as_deref()) || names.iter().any(|n| hidden(Some(n)));
    let mut out = Told {
        private,
        region: region(&kept, country.as_deref(), city.as_deref()).map(str::to_owned),
        city,
        country,
        ..Told::default()
    };
    if private {
        out.name = Some(kept.called(&k, name.as_deref())).filter(|n| !n.is_empty());
        return Ok(out);
    }
    let spot = last(&all(PLACE_SPOT));
    let own = spot
        .as_deref()
        .and_then(|s| kept.points.at.get(&k)?.get(&name_key(s)).copied());
    // Not the location the catalog has from a place name: it can be from
    // before the photo got this place, and that one may be private.
    let camera = cat.read(|tx| camera_only(tx, tx.assets().require(asset)?.gps))?;
    let city_found = match (&out.city, &out.country) {
        (Some(c), Some(l)) => kept.answers.get(&format!("{}, {}", c.trim(), l.trim())),
        _ => None,
    };
    let of_city = |s: &Spot| city_found.into_iter().flatten().any(|f| f.label == s.label);
    out.at = match (camera, own, kept.decisions.get(&k)) {
        (Some(g), ..) => Some((g.lat, g.lon)),
        (_, Some(p), _) => Some(p),
        // Accepted at its city, for want of its own: not where it is.
        (.., Some(Decision::Use(s))) if name.is_none() || !of_city(s) => Some((s.lat, s.lon)),
        _ => None,
    }
    .filter(|_| out.city.is_some() || name.is_some());
    (out.spot, out.name) = (spot, name);
    Ok(out)
}

/// The parts of `text`, but for those that `later` say again:
/// "Runway 06R, Mississauga" within Mississauga is "Runway 06R".
fn without(text: &str, later: &[&Option<String>]) -> Option<String> {
    let said: Vec<String> = later
        .iter()
        .filter_map(|v| v.as_deref())
        .flat_map(|v| v.split(','))
        .map(name_key)
        .collect();
    let left: Vec<&str> = text
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty() && !said.contains(&name_key(p)))
        .collect();
    (!left.is_empty()).then(|| left.join(", "))
}

impl Told {
    /// From the spot to the country, each thing said once.
    fn steps(&self) -> [(&'static str, Option<String>); 5] {
        let (n, c, r, l) = (&self.name, &self.city, &self.region, &self.country);
        let step = |v: &Option<String>, later: &[&Option<String>]| {
            v.as_deref().and_then(|v| without(v, later))
        };
        [
            (PLACE_SPOT, step(&self.spot, &[n, c, r, l])),
            (PLACE_KINDS[2], step(n, &[c, r, l])),
            (PLACE_KINDS[1], step(c, &[r, l])),
            ("Region", step(r, &[l])),
            (PLACE_KINDS[0], step(l, &[])),
        ]
    }

    /// `Taken at Runway 06R, Pearson Airport, Mississauga, Ontario, Canada
    /// (43.65658, -79.62265).`; `None` with nothing to say.
    pub fn sentence(&self) -> Option<String> {
        let steps = self.steps();
        let within = steps[0].1.is_some() || steps[1].1.is_some();
        let at: Vec<String> = steps.into_iter().filter_map(|s| s.1).collect();
        if at.is_empty() {
            return None;
        }
        let point = self
            .at
            .filter(|_| !self.private)
            .map(|(lat, lon)| format!(" ({lat:.5}, {lon:.5})"))
            .unwrap_or_default();
        let at = at.join(", ");
        let how = if within { "at" } else { "in" };
        Some(format!("Taken {how} {at}{point}."))
    }

    /// `keywords` with the place as it may be told in place of their own, or
    /// without any when it is not `wanted`.
    pub fn keywords(
        &self,
        keywords: Vec<AssetTag>,
        wanted: bool,
    ) -> Result<Vec<AssetTag>, CatalogError> {
        let mut out: Vec<AssetTag> = keywords.into_iter().filter(|t| !is_place(t)).collect();
        if wanted {
            for (kind, v) in self.steps() {
                if let Some(v) = v {
                    let path = TagPath::new([PLACE_TAG, kind, &plain(&v)])?;
                    out.push(AssetTag::user(path));
                }
            }
        }
        Ok(out)
    }
}

/// When the next question may be asked.
pub struct Pace {
    every: Duration,
    next: Mutex<Option<Instant>>,
}

impl Pace {
    pub const fn new(every: Duration) -> Self {
        Self {
            every,
            next: Mutex::new(None),
        }
    }

    fn left(&self) -> Duration {
        self.next
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .map_or(Duration::ZERO, |t| {
                t.saturating_duration_since(Instant::now())
            })
    }

    fn hold(&self, for_: Duration) {
        *self.next.lock().unwrap_or_else(|p| p.into_inner()) = Instant::now().checked_add(for_);
    }
}

/// Whether `url` may be a place search: HTTPS, or this computer.
pub fn service_url(url: &str) -> Result<String, LibraryError> {
    let url = url.trim();
    let own = ["http://localhost", "http://127.0.0.1"]
        .iter()
        .any(|h| match url.strip_prefix(h) {
            Some(rest) => rest.starts_with(':') || rest.starts_with('/'),
            None => false,
        });
    let host = url.strip_prefix("https://").unwrap_or_default();
    let plain = url
        .bytes()
        .all(|b| b.is_ascii_graphic() && !matches!(b, b'?' | b'#' | b'@' | b'"' | b'\\'));
    if plain && (own || host.starts_with(|c: char| c.is_ascii_alphanumeric())) {
        Ok(url.to_owned())
    } else {
        Err(LibraryError::Invalid(
            "the address of the place search starts with https:// and has no ? or #".into(),
        ))
    }
}

/// What [`look_up`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asked {
    /// Questions sent.
    pub sent: u64,
    pub stopped: bool,
}

/// Ask the place search at `service` about the places `keys`: each question
/// once ever, one at a time, no faster than `pace`. A name that is not found
/// is followed by its city. Every answer is kept as it comes. `progress`
/// gets the places done and how many there are.
#[allow(clippy::too_many_arguments)]
pub fn look_up(
    lib: &Library,
    cat: &Catalog,
    keys: &[String],
    http: &dyn Http,
    service: &str,
    pace: &Pace,
    progress: &mut dyn FnMut(u64, u64),
    stop: &AtomicBool,
) -> Result<Asked, LibraryError> {
    let service = service_url(service)?;
    let Groups { by_key, kept, .. } = groups(lib, cat)?;
    let wanted: Vec<&Group> = keys
        .iter()
        .filter_map(|k| by_key.get(k))
        .filter(|g| !g.private && g.locatable(None))
        .collect();
    let mut answers = kept.answers;
    let mut out = Asked::default();
    let total = wanted.len() as u64;
    progress(0, total);
    for (done, g) in wanted.into_iter().enumerate() {
        let (own, city) = g.questions();
        for q in [Some(own), city].into_iter().flatten() {
            if !answers.contains_key(&q) {
                if !wait(pace, stop)? {
                    out.stopped = true;
                    return Ok(out);
                }
                let spots = ask(http, &service, &q, pace)?;
                out.sent += 1;
                change(lib, |k| {
                    k.answers.insert(q.clone(), spots.clone());
                })?;
                answers.insert(q.clone(), spots);
            }
            if answers.get(&q).is_some_and(|a| !a.is_empty()) {
                break;
            }
        }
        progress(done as u64 + 1, total);
    }
    Ok(out)
}

/// Until the next question may be asked; `false` when stopped.
fn wait(pace: &Pace, stop: &AtomicBool) -> Result<bool, LibraryError> {
    let left = pace.left();
    if left > pace.every {
        return Err(LibraryError::Invalid(format!(
            "the place search asked to wait: try again in {} seconds",
            left.as_secs() + 1
        )));
    }
    loop {
        if stop.load(Ordering::Relaxed) {
            return Ok(false);
        }
        let left = pace.left();
        if left.is_zero() {
            return Ok(true);
        }
        std::thread::sleep(left.min(Duration::from_millis(100)));
    }
}

/// An answer of the search, in its `jsonv2` form.
#[derive(Deserialize)]
struct Answer {
    lat: String,
    lon: String,
    #[serde(default)]
    display_name: String,
}

fn ask(http: &dyn Http, service: &str, q: &str, pace: &Pace) -> Result<Vec<Spot>, LibraryError> {
    let url = format!(
        "{service}?q={}&format=jsonv2&limit={OFFERED}",
        crate::flickr::oauth::encode(q)
    );
    let agent = crate::ai::install::user_agent();
    let answer = http.get_wait(
        &url,
        &[("User-Agent", agent.as_str()), ("Accept-Language", "en")],
    );
    // Counted from the answer: never two questions in one second.
    pace.hold(pace.every);
    let (status, body, wait_s) = answer
        .map_err(|e| LibraryError::Invalid(format!("the place search was not reached: {e}")))?;
    if status != 200 {
        // It refuses, or has had enough: leave it alone for a while.
        let s = wait_s.unwrap_or(60).clamp(60, 86_400);
        pace.hold(Duration::from_secs(s.unsigned_abs()));
        return Err(LibraryError::Invalid(format!(
            "the place search answered {status}. What was found is kept; try again later"
        )));
    }
    let found: Vec<Answer> = serde_json::from_str(&body)
        .map_err(|_| LibraryError::Invalid("the place search's answer is not a list".into()))?;
    Ok(found
        .into_iter()
        .take(OFFERED)
        .filter_map(|a| {
            checked(Spot {
                lat: a.lat.trim().parse().ok()?,
                lon: a.lon.trim().parse().ok()?,
                label: a.display_name,
            })
            .ok()
        })
        .collect())
}

/// What [`save`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saved {
    pub items: u64,
    /// Items not written, with why.
    pub failed: Vec<(AssetId, String)>,
    pub stopped: bool,
}

/// Give the items of each accepted place its location, those at a spot with
/// its own coordinates these (ADR-108), and take a location given here off
/// those of a place skipped, or private without a spot. The
/// catalog is copied to `backup` first; then catalog and sidecars, a few
/// items at a time; the sidecars of a private place's items get no location.
/// Never the photo, and never a camera's own location.
pub fn save(
    lib: &Library,
    cat: &mut Catalog,
    backup: &std::path::Path,
    progress: &mut dyn FnMut(u64, u64),
    stop: &AtomicBool,
) -> Result<Saved, LibraryError> {
    let Groups {
        by_key,
        kept,
        mut private,
        to_be_private,
        unsettled,
    } = groups(lib, cat)?;
    // Those of a place that get one location, together.
    let mut work: Vec<(Option<GpsPoint>, Vec<AssetId>)> = Vec::new();
    for (key, g) in &by_key {
        let first = work.len();
        for (id, to) in g.waiting(&kept, key, &unsettled) {
            match work[first..].iter_mut().find(|(t, _)| *t == to) {
                Some((_, ids)) => ids.push(id),
                None => work.push((to, vec![id])),
            }
        }
    }
    let total = work.iter().map(|(_, ids)| ids.len() as u64).sum();
    let mut out = Saved::default();
    if total == 0 {
        return Ok(out);
    }
    if let Some(dir) = backup.parent() {
        std::fs::create_dir_all(dir)?;
    }
    cat.snapshot_to(backup)?;
    // Before any sidecar is written: which points they may have. A private
    // point that no place has any more stays private until its items moved.
    private.retain(|p| {
        !work
            .iter()
            .any(|(t, _)| t.is_some_and(|t| same(t, *p) && !is_one_of(&to_be_private, t)))
    });
    private.extend(&to_be_private);
    cat.write(|tx| {
        put_points(tx, UNSETTLED_KEY, &unsettled)?;
        put_points(tx, PRIVATE_KEY, &private)
    })?;
    progress(0, total);
    let mut done = 0;
    for (point, ids) in work {
        // First, so that the sidecars say where the location is from.
        if let Some(p) = point {
            cat.write(|tx| remember(tx, p))?;
        }
        for chunk in ids.chunks(STEP) {
            if stop.load(Ordering::Relaxed) {
                out.stopped = true;
                return Ok(out);
            }
            edit(lib, cat, chunk, &Change::PlaceLocation(point), &mut out);
            done += chunk.len() as u64;
            progress(done, total);
        }
    }
    if out.failed.is_empty() {
        cat.write(|tx| {
            put_points(tx, UNSETTLED_KEY, &[])?;
            put_points(tx, PRIVATE_KEY, &to_be_private)
        })?;
    }
    Ok(out)
}

fn same(g: GpsPoint, p: (f64, f64)) -> bool {
    (g.lat - p.0).abs() < 1e-7 && (g.lon - p.1).abs() < 1e-7
}

fn is_one_of(points: &[(f64, f64)], g: GpsPoint) -> bool {
    points.iter().any(|p| same(g, *p))
}

fn points_of(value: Option<String>) -> Vec<(f64, f64)> {
    value
        .and_then(|v| serde_json::from_str(&v).ok())
        .unwrap_or_default()
}

/// Whether the location `g` was given by place name, not by a camera.
pub fn from_place<M>(tx: &crate::catalog::Tx<'_, M>, g: GpsPoint) -> Result<bool, CatalogError> {
    Ok(is_one_of(&points_of(tx.meta().get(POINTS_KEY)?), g))
}

/// The location `g`, unless it was given by place name.
pub fn camera_only<M>(
    tx: &crate::catalog::Tx<'_, M>,
    g: Option<GpsPoint>,
) -> Result<Option<GpsPoint>, CatalogError> {
    Ok(match g {
        Some(p) if from_place(tx, p)? => None,
        other => other,
    })
}

/// Remember `g` as a location given by place name.
pub(crate) fn remember(tx: &WriteTx<'_>, g: GpsPoint) -> Result<(), CatalogError> {
    let mut all = points_of(tx.meta().get(POINTS_KEY)?);
    if is_one_of(&all, g) {
        return Ok(());
    }
    all.push((g.lat, g.lon));
    put_points(tx, POINTS_KEY, &all)
}

fn put_points(tx: &WriteTx<'_>, key: &str, points: &[(f64, f64)]) -> Result<(), CatalogError> {
    let text = serde_json::to_string(points).map_err(|e| CatalogError::Invalid(e.to_string()))?;
    tx.meta().set(key, &text)
}

/// Whether `g` is a private place's spot: known to the library only.
pub(crate) fn is_private<M>(
    tx: &crate::catalog::Tx<'_, M>,
    g: GpsPoint,
) -> Result<bool, CatalogError> {
    Ok(is_one_of(&points_of(tx.meta().get(PRIVATE_KEY)?), g))
}

/// The spots found for `question`s, for tests and tools.
#[doc(hidden)]
pub fn answers(lib: &Library) -> Result<HashMap<String, Vec<Spot>>, LibraryError> {
    Ok(load(lib)?.answers.into_iter().collect())
}

/// A page showing the spot on OpenStreetMap.
pub fn map_page(lat: f64, lon: f64) -> Result<String, LibraryError> {
    let s = checked(Spot {
        lat,
        lon,
        label: String::new(),
    })?;
    Ok(format!(
        "https://www.openstreetmap.org/?mlat={0}&mlon={1}#map=14/{0}/{1}",
        s.lat, s.lon
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_is_told_in_any_case_and_any_field() {
        assert!(is_home(&[Some("Canada"), Some("Toronto"), Some("My HOME")]));
        assert!(is_home(&[None, Some("Home"), None]));
        assert!(!is_home(&[Some("Canada"), Some("Rome"), Some("CN Tower")]));
    }

    #[test]
    fn only_https_or_this_computer_is_asked() {
        assert!(service_url(SERVICE).is_ok());
        assert!(service_url(" http://localhost:8080/search ").is_ok());
        for bad in [
            "",
            "https://",
            "http://example.org/search",
            "http://localhost.example.org/",
            "https://example.org/?x=1",
            "https://user@example.org/",
            "ftp://example.org",
        ] {
            assert!(service_url(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn the_map_page_has_the_spot() {
        assert_eq!(
            map_page(43.6425662, -79.3870568).unwrap(),
            "https://www.openstreetmap.org/?mlat=43.642566&mlon=-79.387057#map=14/43.642566/-79.387057"
        );
        assert!(crate::external::openable_url(&map_page(1.0, 2.0).unwrap()));
        assert!(map_page(0.0, 0.0).is_err());
        assert!(map_page(91.0, 0.0).is_err());
    }
}
