//! The dated photos of one aircraft, an airline's, a type's or a type's in
//! one airline (ADR-090), by the keywords on each photo itself: an aircraft
//! can have had more than one airline. Read-only.

use std::collections::HashMap;

use super::aircraft_report::{AircraftReportRepo, AIRCRAFT_KEYWORDS};
use super::tags::PATHS_CTE;
use crate::catalog::error::CatalogError;
use crate::catalog::AssetId;

/// Which aircraft: every part given must be named on the photo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct AircraftOf {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub registration: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub airline: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aircraft_type: Option<String>,
}

/// A photo of one aircraft.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AircraftPhoto {
    pub asset: AssetId,
    pub registration: String,
    /// As named on the photo; when it names several, the one asked for.
    pub airline: Option<String>,
    pub aircraft_type: Option<String>,
    /// `YYYY-MM-DD`, local to where it was taken.
    pub day: String,
    pub time_ms: i64,
    pub name: String,
    pub rating: u8,
}

/// How many photos of the aircraft asked for cannot be used. One can be in
/// both.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Unused {
    /// With no date.
    pub undated: u64,
    /// Naming two registrations or more: which aircraft is which is not
    /// known.
    pub two_registrations: u64,
}

#[derive(Default)]
struct Named {
    registrations: Vec<String>,
    airlines: Vec<String>,
    types: Vec<String>,
}

/// The name asked for, else the longest: `Boeing 737-800` says more than
/// `Boeing 737`.
fn best(names: &[String], asked: Option<&String>) -> Option<String> {
    asked
        .or_else(|| names.iter().max_by_key(|n| (n.len(), n.as_str())))
        .cloned()
}

impl<M> AircraftReportRepo<'_, M> {
    /// The photos of `of`, oldest first, and how many cannot be used.
    pub fn photos_of(&self, of: &AircraftOf) -> Result<(Vec<AircraftPhoto>, Unused), CatalogError> {
        let mut st = self.conn.prepare(&format!(
            "{PATHS_CTE}
             SELECT DISTINCT at.asset_id, tp.path
               FROM asset_tags at JOIN tag_paths tp ON tp.id = at.tag_id
              WHERE tp.path LIKE '{AIRCRAFT_KEYWORDS}|%|%'"
        ))?;
        let mut named: HashMap<AssetId, Named> = HashMap::new();
        let mut q = st.query([])?;
        while let Some(r) = q.next()? {
            let id: AssetId = r.get(0)?;
            let path: String = r.get(1)?;
            let mut parts = path.splitn(3, '|').skip(1);
            let (Some(kind), Some(name)) = (parts.next(), parts.next()) else {
                continue;
            };
            let n = named.entry(id).or_default();
            let list = match kind {
                "Registration" => &mut n.registrations,
                "Airline" => &mut n.airlines,
                "Type" => &mut n.types,
                _ => continue,
            };
            if !list.iter().any(|x| x == name) {
                list.push(name.to_owned());
            }
        }
        drop(q);
        let has = |list: &[String], asked: &Option<String>| {
            asked.as_ref().is_none_or(|a| list.contains(a))
        };
        named.retain(|_, n| {
            !n.registrations.is_empty()
                && has(&n.registrations, &of.registration)
                && has(&n.airlines, &of.airline)
                && has(&n.types, &of.aircraft_type)
        });

        let mut st = self.conn.prepare(
            "SELECT capture_local_date, capture_ts_ms, ifnull(primary_name, ''), rating
               FROM assets WHERE id = ?1 AND media_kind = 'photo'",
        )?;
        let (mut out, mut unused) = (Vec::with_capacity(named.len()), Unused::default());
        for (asset, n) in named {
            let mut q = st.query([asset])?;
            let Some(r) = q.next()? else {
                continue;
            };
            let (day, time): (Option<String>, Option<i64>) = (r.get(0)?, r.get(1)?);
            unused.undated += u64::from(time.is_none());
            unused.two_registrations += u64::from(n.registrations.len() > 1);
            let ([registration], Some(day), Some(time_ms)) =
                (n.registrations.as_slice(), day, time)
            else {
                continue;
            };
            out.push(AircraftPhoto {
                asset,
                registration: registration.clone(),
                airline: best(&n.airlines, of.airline.as_ref()),
                aircraft_type: best(&n.types, of.aircraft_type.as_ref()),
                day,
                time_ms,
                name: r.get(2)?,
                rating: r.get(3)?,
            });
        }
        out.sort_by(|a, b| (a.time_ms, &a.name, a.asset).cmp(&(b.time_ms, &b.name, b.asset)));
        Ok((out, unused))
    }
}
