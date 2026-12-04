//! The aircraft report (Tools → Report → Aircraft): the photos of aircraft
//! and the airlines, types and registrations named on them (ADR-043).
//!
//! An item counts when it has the `Airplane` tag (as a keyword or an
//! on-device AI tag, or a tag below it) or a keyword under `Aircraft`
//! (`Aircraft|Airline|KLM`, `Aircraft|Type|Boeing 747`,
//! `Aircraft|Registration|PH-BFA`): what the user typed and what Read
//! aircraft found and the user accepted. Reads still waiting for review are
//! counted apart, not as marks.
//!
//! A registration's row says when the aircraft was built (ADR-044), from
//! `aircraft_built` or its photos' `Aircraft|Built|…` keywords.
//!
//! Read-only: two scans of `asset_tags` and one of the items found; no
//! media file is read.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use super::define_repo;
use super::tags::PATHS_CTE;
use crate::catalog::error::CatalogError;
use crate::catalog::AssetId;

define_repo!(
    /// Aircraft report queries (read-only).
    AircraftReportRepo
);

/// The tag that marks an aircraft photo.
pub const AIRPLANE_TAG: &str = "Airplane";
/// The parent of the aircraft keywords.
pub const AIRCRAFT_KEYWORDS: &str = "Aircraft";
/// The keyword kind that says when an aircraft was built (`Aircraft|Built|2014`).
pub const BUILT: &str = "Built";
/// How many airlines or types a row lists.
pub const TOP: usize = 3;
/// The keyword kinds Add route gives: a photo's flight information
/// (`Aircraft|Flight|KL1234`, `Aircraft|From|AMS`, …; ADR-044/050).
pub const FLIGHT_KINDS: [&str; 5] = ["From", "To", "From country", "To country", "Flight"];
/// The first day of the "registrations without flight information" tile
/// (ADR-063).
pub const NO_FLIGHT_FROM: &str = "2023-01-01";

/// The aircraft photos, as `asset_tags.tag_id IN (…)`: the Airplane tag or
/// one below it, or a keyword under Aircraft. The report and the search's
/// `aircraft` filter use this one definition.
pub(crate) fn aircraft_tag_ids_sql() -> String {
    format!(
        "{PATHS_CTE} SELECT id FROM tag_paths
          WHERE path = '{AIRPLANE_TAG}' OR path LIKE '{AIRPLANE_TAG}|%'
             OR path LIKE '{AIRCRAFT_KEYWORDS}|%|%'"
    )
}

/// The kinds of aircraft keyword, as in `Aircraft|<kind>|<name>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Kind {
    Airline,
    Type,
    Registration,
}

impl Kind {
    fn parse(s: &str) -> Option<Self> {
        match s {
            "Airline" => Some(Self::Airline),
            "Type" => Some(Self::Type),
            "Registration" => Some(Self::Registration),
            _ => None,
        }
    }
}

/// The report's totals.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AircraftTotals {
    /// Items with the Airplane tag or an aircraft keyword.
    pub photos: u64,
    /// The same, with copies of one picture in several folders counted once
    /// (same file name and capture time).
    pub shots: u64,
    /// Items with an airline, type or registration keyword.
    pub with_marks: u64,
    pub with_airline: u64,
    pub with_type: u64,
    pub with_registration: u64,
    /// Different airlines, types and registrations.
    pub airlines: u64,
    pub types: u64,
    pub registrations: u64,
    /// Read aircraft results not yet accepted or dismissed.
    pub waiting_review: u64,
    /// Aircraft photos naming no airline, type or registration (ADR-063).
    #[serde(default)]
    pub nothing_named: u64,
    /// Photos with a registration, taken on or after [`NO_FLIGHT_FROM`],
    /// with no flight information (no [`FLIGHT_KINDS`] keyword; ADR-063).
    #[serde(default)]
    pub registration_no_flight: u64,
}

/// One airline, type or registration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AircraftRow {
    /// As in the keyword (`KLM`, `Boeing 747`, `PH-BFA`).
    pub name: String,
    /// The keyword path, for showing its items (`Aircraft|Airline|KLM`).
    pub path: String,
    pub photos: u64,
    /// Different registrations on these photos (0 in the registrations
    /// table).
    pub registrations: u64,
    /// The airlines and types on these photos, most photos first, at most
    /// [`TOP`] each (empty for the row's own kind).
    pub airlines: Vec<String>,
    pub types: Vec<String>,
    /// The first and last capture day (`YYYY-MM-DD`, local), when dated.
    pub first: Option<String>,
    pub last: Option<String>,
    /// When the aircraft was built (`2014` or `2014-03-05`; registrations
    /// only, ADR-044): as kept for the registration, else the year its
    /// photos' `Aircraft|Built|…` keywords say. Its age is worked out where
    /// it is shown.
    #[serde(default)]
    pub built: Option<String>,
}

/// One year.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AircraftYear {
    /// `None` for undated items.
    pub year: Option<String>,
    pub photos: u64,
    pub with_marks: u64,
}

/// One step of the drill-down: an airline, a type under it or a
/// registration under that, with its photos.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AircraftGroup {
    /// `None`: the photos that name none at this step (no airline, no
    /// type, no registration).
    pub name: Option<String>,
    /// Photos here; one naming two registrations counts once in their
    /// type, and once under each of them.
    pub photos: u64,
    /// The next step down, most photos first (empty for a registration).
    pub children: Vec<AircraftGroup>,
}

/// The whole aircraft report.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AircraftReport {
    pub totals: AircraftTotals,
    /// Most photos first, then by name.
    pub airlines: Vec<AircraftRow>,
    pub types: Vec<AircraftRow>,
    pub registrations: Vec<AircraftRow>,
    /// Oldest first; undated last.
    pub years: Vec<AircraftYear>,
    /// The drill-down, for the photos that name an airline, type or
    /// registration: airline › type › registration. Most photos first,
    /// then by name; the unnamed last.
    pub by_airline: Vec<AircraftGroup>,
}

/// A step of the drill-down while it is counted.
#[derive(Default)]
struct Node {
    photos: HashSet<AssetId>,
    children: HashMap<Option<String>, Node>,
}

fn groups(map: HashMap<Option<String>, Node>) -> Vec<AircraftGroup> {
    let mut out: Vec<AircraftGroup> = map
        .into_iter()
        .map(|(name, n)| AircraftGroup {
            name,
            photos: n.photos.len() as u64,
            children: groups(n.children),
        })
        .collect();
    out.sort_by(|a, b| {
        a.name
            .is_none()
            .cmp(&b.name.is_none())
            .then_with(|| b.photos.cmp(&a.photos))
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

#[derive(Default)]
struct Acc {
    path: String,
    photos: HashSet<AssetId>,
    regs: HashSet<String>,
    airlines: HashMap<String, u64>,
    types: HashMap<String, u64>,
    first: Option<String>,
    last: Option<String>,
}

fn top(counts: HashMap<String, u64>) -> Vec<String> {
    let mut v: Vec<(String, u64)> = counts.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    v.into_iter().take(TOP).map(|(n, _)| n).collect()
}

fn rows(map: HashMap<String, Acc>, kind: Kind) -> Vec<AircraftRow> {
    let mut out: Vec<AircraftRow> = map
        .into_iter()
        .map(|(name, a)| AircraftRow {
            name,
            path: a.path,
            photos: a.photos.len() as u64,
            registrations: if kind == Kind::Registration {
                0
            } else {
                a.regs.len() as u64
            },
            airlines: if kind == Kind::Airline {
                Vec::new()
            } else {
                top(a.airlines)
            },
            types: if kind == Kind::Type {
                Vec::new()
            } else {
                top(a.types)
            },
            first: a.first,
            last: a.last,
            built: None,
        })
        .collect();
    out.sort_by(|a, b| b.photos.cmp(&a.photos).then_with(|| a.name.cmp(&b.name)));
    out
}

/// An item in the report.
struct Item {
    day: Option<String>,
    shot: (Option<String>, Option<i64>, Option<AssetId>),
}

impl<M> AircraftReportRepo<'_, M> {
    /// Build the aircraft report.
    pub fn aircraft(&self) -> Result<AircraftReport, CatalogError> {
        // Every aircraft keyword on every item.
        let mut st = self.conn.prepare(&format!(
            "{PATHS_CTE}
             SELECT DISTINCT at.asset_id, tp.path
               FROM asset_tags at JOIN tag_paths tp ON tp.id = at.tag_id
              WHERE tp.path LIKE '{AIRCRAFT_KEYWORDS}|%|%'"
        ))?;
        let mut marks: HashMap<AssetId, Vec<(Kind, String, String)>> = HashMap::new();
        // `Aircraft|Built|<year>` on an item (ADR-044).
        let mut built_kw: HashMap<AssetId, String> = HashMap::new();
        // Items with flight information (an Add route keyword).
        let mut flown: HashSet<AssetId> = HashSet::new();
        let mut q = st.query([])?;
        while let Some(r) = q.next()? {
            let id: AssetId = r.get(0)?;
            let path: String = r.get(1)?;
            let mut parts = path.splitn(3, '|');
            let (_, Some(kind), Some(name)) = (parts.next(), parts.next(), parts.next()) else {
                continue;
            };
            if kind == BUILT {
                built_kw.insert(id, name.to_owned());
                continue;
            }
            if FLIGHT_KINDS.contains(&kind) {
                flown.insert(id);
                continue;
            }
            let Some(kind) = Kind::parse(kind) else {
                continue;
            };
            let e = marks.entry(id).or_default();
            if !e.iter().any(|(k, n, _)| *k == kind && n == name) {
                e.push((kind, name.to_owned(), path.clone()));
            }
        }
        drop(q);

        // The items: tagged Airplane (or below), or with a keyword above.
        let mut st = self.conn.prepare(&format!(
            "SELECT a.id, a.capture_local_date, a.primary_name, a.capture_ts_ms
               FROM assets a
              WHERE a.id IN (SELECT at.asset_id FROM asset_tags at
                              WHERE at.tag_id IN ({}))",
            aircraft_tag_ids_sql()
        ))?;
        let mut items: HashMap<AssetId, Item> = HashMap::new();
        let mut q = st.query([])?;
        while let Some(r) = q.next()? {
            let id: AssetId = r.get(0)?;
            let name: Option<String> = r.get(2)?;
            let ts: Option<i64> = r.get(3)?;
            // A copy is the same picture: same name without its extension,
            // same capture time. An undated or nameless item is its own.
            let stem = name.map(|n| match n.rsplit_once('.') {
                Some((s, _)) => s.to_uppercase(),
                None => n.to_uppercase(),
            });
            let shot = match (&stem, ts) {
                (Some(_), Some(_)) => (stem, ts, None),
                _ => (None, None, Some(id)),
            };
            items.insert(
                id,
                Item {
                    day: r.get(1)?,
                    shot,
                },
            );
        }
        drop(q);

        let waiting: i64 = self.conn.query_row(
            &format!(
                "SELECT count(*) FROM aircraft_reads WHERE review = 'waiting' AND NOT ({})",
                super::ai::EMPTY_READ
            ),
            [],
            |r| r.get(0),
        )?;

        let mut by: HashMap<Kind, HashMap<String, Acc>> = HashMap::new();
        let mut with = HashMap::<Kind, u64>::new();
        for (id, ms) in &marks {
            let day = items.get(id).and_then(|i| i.day.clone());
            for k in [Kind::Airline, Kind::Type, Kind::Registration] {
                if ms.iter().any(|(kind, _, _)| *kind == k) {
                    *with.entry(k).or_default() += 1;
                }
            }
            for (kind, name, path) in ms {
                let a = by
                    .entry(*kind)
                    .or_default()
                    .entry(name.clone())
                    .or_default();
                a.path.clone_from(path);
                a.photos.insert(*id);
                for (k2, n2, _) in ms {
                    match k2 {
                        Kind::Registration => {
                            a.regs.insert(n2.clone());
                        }
                        Kind::Airline => *a.airlines.entry(n2.clone()).or_default() += 1,
                        Kind::Type => *a.types.entry(n2.clone()).or_default() += 1,
                    }
                }
                if let Some(d) = &day {
                    if a.first.as_ref().is_none_or(|f| d < f) {
                        a.first = Some(d.clone());
                    }
                    if a.last.as_ref().is_none_or(|l| d > l) {
                        a.last = Some(d.clone());
                    }
                }
            }
        }

        // The drill-down: a photo is under each airline it names, there
        // under each of its types, there under each of its registrations.
        let mut tree: HashMap<Option<String>, Node> = HashMap::new();
        for (id, ms) in &marks {
            let named = |k: Kind| -> Vec<Option<String>> {
                let v: Vec<Option<String>> = ms
                    .iter()
                    .filter(|(kind, _, _)| *kind == k)
                    .map(|(_, name, _)| Some(name.clone()))
                    .collect();
                if v.is_empty() {
                    vec![None]
                } else {
                    v
                }
            };
            let (types, regs) = (named(Kind::Type), named(Kind::Registration));
            for airline in named(Kind::Airline) {
                let a = tree.entry(airline).or_default();
                a.photos.insert(*id);
                for ty in &types {
                    let t = a.children.entry(ty.clone()).or_default();
                    t.photos.insert(*id);
                    for reg in &regs {
                        let r = t.children.entry(reg.clone()).or_default();
                        r.photos.insert(*id);
                    }
                }
            }
        }

        let mut years: BTreeMap<Option<String>, (u64, u64)> = BTreeMap::new();
        for (id, it) in &items {
            let y = it
                .day
                .as_ref()
                .map(|d| d.chars().take(4).collect::<String>());
            let e = years.entry(y).or_default();
            e.0 += 1;
            if marks.contains_key(id) {
                e.1 += 1;
            }
        }
        let mut years: Vec<AircraftYear> = years
            .into_iter()
            .map(|(year, (photos, with_marks))| AircraftYear {
                year,
                photos,
                with_marks,
            })
            .collect();
        // BTreeMap puts None first; undated goes last.
        if years.first().is_some_and(|y| y.year.is_none()) {
            years.rotate_left(1);
        }

        // When each registration was built: as kept, else the year most of
        // its photos' keywords say.
        let kept: HashMap<String, String> = {
            let mut st = self
                .conn
                .prepare("SELECT registration, built FROM aircraft_built")?;
            let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<_, _>>()?
        };
        let mut said: HashMap<String, HashMap<String, u64>> = HashMap::new();
        for (id, year) in &built_kw {
            for (kind, name, _) in marks.get(id).into_iter().flatten() {
                if *kind == Kind::Registration {
                    *said
                        .entry(name.clone())
                        .or_default()
                        .entry(year.clone())
                        .or_default() += 1;
                }
            }
        }

        let mut take = |k: Kind| rows(by.remove(&k).unwrap_or_default(), k);
        let airlines = take(Kind::Airline);
        let types = take(Kind::Type);
        let mut registrations = take(Kind::Registration);
        for r in &mut registrations {
            r.built = kept
                .get(&r.name)
                .cloned()
                .or_else(|| said.remove(&r.name).and_then(|c| top(c).into_iter().next()));
        }
        let shots: HashSet<_> = items.values().map(|i| &i.shot).collect();
        let registration_no_flight = marks
            .iter()
            .filter(|(id, ms)| {
                ms.iter().any(|(k, _, _)| *k == Kind::Registration)
                    && !flown.contains(*id)
                    && items
                        .get(*id)
                        .and_then(|i| i.day.as_deref())
                        .is_some_and(|d| d >= NO_FLIGHT_FROM)
            })
            .count() as u64;
        Ok(AircraftReport {
            totals: AircraftTotals {
                photos: items.len() as u64,
                shots: shots.len() as u64,
                with_marks: marks.len() as u64,
                with_airline: with.get(&Kind::Airline).copied().unwrap_or(0),
                with_type: with.get(&Kind::Type).copied().unwrap_or(0),
                with_registration: with.get(&Kind::Registration).copied().unwrap_or(0),
                airlines: airlines.len() as u64,
                types: types.len() as u64,
                registrations: registrations.len() as u64,
                waiting_review: u64::try_from(waiting).unwrap_or(0),
                nothing_named: (items.len() - marks.len()) as u64,
                registration_no_flight,
            },
            airlines,
            types,
            registrations,
            years,
            by_airline: groups(tree),
        })
    }
}
