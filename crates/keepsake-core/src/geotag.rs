//! Tools → Place locations (ADR-103): coordinates for photos that have none,
//! from the country, city and place name the user gave them (ADR-092).
//!
//! Each distinct place is asked of OpenStreetMap's place search once, only
//! when the user says so, and what it found is kept in the library's
//! `recipes/place-locations.json`. Nothing is written to a photo's record
//! until the user accepted the spot for its place. A place with "home" in it
//! is never asked about and never given a location. A camera's own location
//! is never replaced: the locations given here are remembered as points in
//! the catalog, and marked in the sidecars.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::ai::cloud::Http;
use crate::catalog::{name_key, AssetId, Catalog, CatalogError, GpsPoint, PlacedItem, WriteTx};
use crate::library::{write_json_atomic, Library, LibraryError};
use crate::metadata::{Change, MetadataService};

/// OpenStreetMap's own place search. Its rules (at most one question a
/// second, answers kept, a name of our own, credit shown):
/// <https://operations.osmfoundation.org/policies/nominatim/>.
pub const SERVICE: &str = "https://nominatim.openstreetmap.org/search";

/// Between two questions: a little more than the second asked for.
pub const EVERY: Duration = Duration::from_millis(1200);

/// Where the catalog keeps the points given by place name.
const POINTS_KEY: &str = "geotag.points";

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
}

/// `place-locations.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    /// By question: what was found (nothing is an answer too).
    answers: BTreeMap<String, Vec<Spot>>,
    /// By [`key`].
    decisions: BTreeMap<String, Decision>,
}

fn path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("place-locations.json")
}

/// Held while the file is read, changed and written: the screen's choices
/// and a running search both change it.
static FILE: Mutex<()> = Mutex::new(());

fn load(lib: &Library) -> Result<Kept, LibraryError> {
    match std::fs::read(path(lib)) {
        Ok(b) => Ok(serde_json::from_slice(&b)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Kept::default()),
        Err(e) => Err(e.into()),
    }
}

fn change(lib: &Library, f: impl FnOnce(&mut Kept)) -> Result<(), LibraryError> {
    let _one = FILE.lock().unwrap_or_else(|p| p.into_inner());
    let mut k = load(lib)?;
    f(&mut k);
    write_json_atomic(&path(lib), &k)
}

/// One place, however it is capitalised.
pub fn key(country: Option<&str>, city: Option<&str>, name: Option<&str>) -> String {
    [country, city, name]
        .map(|v| v.map(name_key).unwrap_or_default())
        .join("|")
}

/// "My home", "Home of …": never looked up, never sent, never located.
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
    /// Its photos and videos whose camera gave no location.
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

struct Group {
    country: Option<String>,
    city: Option<String>,
    name: Option<String>,
    items: Vec<(AssetId, Option<GpsPoint>)>,
}

/// The places by [`key`], with the items whose camera gave no location.
fn groups(cat: &Catalog) -> Result<(BTreeMap<String, Group>, u64, u64), LibraryError> {
    let (items, points) = cat.read(|tx| {
        Ok::<_, CatalogError>((
            tx.place_report().placed()?,
            points_of(tx.meta().get(POINTS_KEY)?),
        ))
    })?;
    let mut out: BTreeMap<String, Group> = BTreeMap::new();
    let (mut country_only, mut camera) = (0, 0);
    for PlacedItem {
        id,
        country,
        city,
        name,
        gps,
    } in items
    {
        if gps.is_some_and(|g| !is_one_of(&points, g)) {
            camera += 1;
            continue;
        }
        if city.is_none() && name.is_none() {
            country_only += 1;
            continue;
        }
        out.entry(key(country.as_deref(), city.as_deref(), name.as_deref()))
            .or_insert_with(|| Group {
                country,
                city,
                name,
                items: Vec::new(),
            })
            .items
            .push((id, gps));
    }
    Ok((out, country_only, camera))
}

impl Group {
    fn home(&self) -> bool {
        is_home(&[
            self.country.as_deref(),
            self.city.as_deref(),
            self.name.as_deref(),
        ])
    }

    /// Its question, and its city's when it has a name and a city.
    fn questions(&self) -> (String, Option<String>) {
        let ask = |parts: &[&Option<String>]| {
            parts
                .iter()
                .filter_map(|p| p.as_deref())
                .map(str::trim)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let city =
            (self.name.is_some() && self.city.is_some()).then(|| ask(&[&self.city, &self.country]));
        (ask(&[&self.name, &self.city, &self.country]), city)
    }

    /// The location its items are to have; `None`: none from here.
    fn target(&self, decision: Option<&Decision>) -> Option<GpsPoint> {
        match decision {
            Some(Decision::Use(s)) if !self.home() => Some(GpsPoint {
                lat: s.lat,
                lon: s.lon,
                alt_m: None,
            }),
            _ => None,
        }
    }

    /// The items whose location is not the one they are to have. With no
    /// decision there is nothing to do.
    fn waiting<'a>(&'a self, decision: Option<&'a Decision>) -> impl Iterator<Item = AssetId> + 'a {
        let decided = decision.is_some() || self.home();
        let target = self.target(decision);
        self.items
            .iter()
            .filter(move |(_, gps)| {
                decided
                    && match (gps, target) {
                        (Some(a), Some(b)) => !same(*a, (b.lat, b.lon)),
                        (None, None) => false,
                        _ => true,
                    }
            })
            .map(|(id, _)| *id)
    }
}

/// Every place of the library, what was found for it and what was decided.
pub fn overview(lib: &Library, cat: &Catalog) -> Result<Overview, LibraryError> {
    let (groups, country_only, camera) = groups(cat)?;
    let kept = load(lib)?;
    let places = groups
        .into_iter()
        .map(|(key, g)| {
            let home = g.home();
            let (own, city) = g.questions();
            let decision = kept.decisions.get(&key).filter(|_| !home).cloned();
            let found = |q: &str| kept.answers.get(q).filter(|_| !home).cloned();
            Place {
                home,
                items: g.items.len() as u64,
                located: g.items.iter().filter(|(_, gps)| gps.is_some()).count() as u64,
                waiting: g.waiting(decision.as_ref()).count() as u64,
                found: found(&own),
                city_found: city.and_then(|q| found(&q)),
                decision,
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
    let (groups, _, _) = groups(cat)?;
    let wanted: Vec<&Group> = keys
        .iter()
        .filter_map(|k| groups.get(k))
        .filter(|g| !g.home())
        .collect();
    let mut answers = load(lib)?.answers;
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

/// Give the items of each accepted place its location, and take a location
/// given here off those of a place skipped or called home since. The catalog
/// is copied to `backup` first; then catalog and sidecars, a few items at a
/// time. Never the photo, and never a camera's own location.
pub fn save(
    lib: &Library,
    cat: &mut Catalog,
    backup: &std::path::Path,
    progress: &mut dyn FnMut(u64, u64),
    stop: &AtomicBool,
) -> Result<Saved, LibraryError> {
    let (groups, _, _) = groups(cat)?;
    let kept = load(lib)?;
    let work: Vec<(Option<GpsPoint>, Vec<AssetId>)> = groups
        .iter()
        .map(|(key, g)| {
            let d = kept.decisions.get(key);
            (g.target(d), g.waiting(d).collect::<Vec<_>>())
        })
        .filter(|(_, ids)| !ids.is_empty())
        .collect();
    let total = work.iter().map(|(_, ids)| ids.len() as u64).sum();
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
            let failed =
                MetadataService::new(lib, cat).edit_many(chunk, &Change::PlaceLocation(point));
            out.items += (chunk.len() - failed.len()) as u64;
            out.failed
                .extend(failed.into_iter().map(|(id, e)| (id, e.to_string())));
            done += chunk.len() as u64;
            progress(done, total);
        }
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
    let text = serde_json::to_string(&all).map_err(|e| CatalogError::Invalid(e.to_string()))?;
    tx.meta().set(POINTS_KEY, &text)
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
