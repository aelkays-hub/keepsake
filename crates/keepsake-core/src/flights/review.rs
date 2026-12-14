//! Review imported flight matches (ADR-075): accept one candidate (or the
//! row's own flight), reject them all, or reopen; then, on request, give
//! accepted matches the route keywords Add route gives
//! (`Aircraft|Flight|AC856`, `Aircraft|From|YYZ`, `Aircraft|To|CDG`, with
//! countries), which the Flickr description and the flight report use.
//!
//! A keyword the user has is never replaced: a photo that already has
//! route keywords of another flight is left as it is, and a registration
//! keyword is added only to a photo that has none.

use serde_json::Value;

use crate::ai::aircraft::route::{self, Airports, Flight};
use crate::ai::aircraft::scan::TAG_PARENT;
use crate::catalog::{
    AssetId, Catalog, FlightFields, FlightMatch, FlightMatchListed, MatchFilter, TagPath,
};
use crate::library::Library;
use crate::metadata::MetadataService;

use super::import::{conflict, same_mark, Entered};
use super::FlightsError;

/// The kept matches of `filter`, each with the registrations and flights
/// the user entered on the photo, so the review can say where a match
/// agrees with them and where it differs.
pub fn list(
    cat: &Catalog,
    filter: &MatchFilter,
) -> Result<Vec<(FlightMatchListed, Entered)>, FlightsError> {
    Ok(cat.read(|tx| {
        let rows = tx.flight_match().list(filter)?;
        let mut out = Vec::with_capacity(rows.len());
        for l in rows {
            let tags = tx.tags().for_asset(l.m.asset_id)?;
            out.push((l, Entered::of(&tags)));
        }
        Ok::<_, crate::catalog::CatalogError>(out)
    })?)
}

/// One candidate flight of a `likely` or `candidate` row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Candidate {
    pub fields: FlightFields,
    pub confidence: Option<f64>,
}

fn text(o: &serde_json::Map<String, Value>, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| match o.get(*k)? {
        Value::String(s) => Some(s.trim().to_owned()).filter(|s| !s.is_empty()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    })
}

/// The candidates in a row's `candidates_json`: an array of objects with
/// the row's own column names (`registration`, `flight_number`, `callsign`,
/// `airline`, `aircraft_type`, `origin_icao`, `destination_icao`, `event`,
/// `event_time_utc`, `confidence`); `flight`, `type`, `origin`,
/// `destination` and `time` are read too. Other keys are ignored.
pub fn candidates(json: &str) -> Result<Vec<Candidate>, String> {
    let v: Value = serde_json::from_str(json).map_err(|e| format!("not JSON ({e})"))?;
    let Value::Array(items) = v else {
        return Err("not a JSON array".into());
    };
    let mut out = Vec::with_capacity(items.len());
    for (i, item) in items.iter().enumerate() {
        let Value::Object(o) = item else {
            return Err(format!("item {} is not an object", i + 1));
        };
        let up = |s: Option<String>| s.map(|s| s.to_uppercase());
        let confidence = match o.get("confidence") {
            Some(Value::Number(n)) => n.as_f64(),
            Some(Value::String(s)) => s.trim().parse().ok(),
            _ => None,
        };
        out.push(Candidate {
            fields: FlightFields {
                registration: up(text(o, &["registration"])),
                flight_number: up(text(o, &["flight_number", "flight"])),
                callsign: up(text(o, &["callsign"])),
                airline: text(o, &["airline"]),
                aircraft_type: text(o, &["aircraft_type", "type"]),
                origin_icao: up(text(o, &["origin_icao", "origin"])),
                destination_icao: up(text(o, &["destination_icao", "destination"])),
                event: text(o, &["event"]).map(|s| s.to_ascii_lowercase()),
                event_time_utc: text(o, &["event_time_utc", "time"]),
            },
            confidence: confidence.filter(|c| (0.0..=1.0).contains(c)),
        });
    }
    Ok(out)
}

/// The candidates of a kept match (none when it has none).
pub fn candidates_of(m: &FlightMatch) -> Vec<Candidate> {
    m.candidates_json
        .as_deref()
        .and_then(|j| candidates(j).ok())
        .unwrap_or_default()
}

fn kept(cat: &Catalog, asset: AssetId) -> Result<FlightMatch, FlightsError> {
    cat.read(|tx| tx.flight_match().get(asset))?
        .ok_or_else(|| FlightsError::Invalid(format!("photo {asset} has no flight match")))
}

fn put(cat: &mut Catalog, m: &FlightMatch) -> Result<(), FlightsError> {
    cat.write(|tx| tx.flight_match().put(m))?;
    Ok(())
}

/// The flight accepting candidate `index` (or the row's own) would confirm.
fn fields_of(m: &FlightMatch, index: Option<u32>) -> Result<FlightFields, FlightsError> {
    let fields = match index {
        None => m.fields.clone(),
        Some(i) => candidates_of(m)
            .into_iter()
            .nth(i as usize)
            .map(|c| c.fields)
            .ok_or_else(|| FlightsError::Invalid(format!("no candidate {}", i + 1)))?,
    };
    if fields.is_empty() {
        return Err(FlightsError::Invalid("there is no flight to accept".into()));
    }
    Ok(fields)
}

fn is_registration(t: &TagPath) -> bool {
    let s = t.segments();
    s.len() == 3 && s[0] == TAG_PARENT && s[1] == "Registration"
}

/// The keywords accepting a flight that disagrees with the user's would
/// replace (asked for by the owner, 2026-12-14): when its registration
/// differs from every registration keyword, those keywords go and the
/// match's comes; when its flight differs from every flight keyword, the
/// route keywords (flight, from, to, countries) go and the match's come.
/// Nothing else is touched; a flight that agrees changes nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Replacement {
    pub removed: Vec<TagPath>,
    pub added: Vec<TagPath>,
}

impl Replacement {
    pub fn is_empty(&self) -> bool {
        self.removed.is_empty() && self.added.is_empty()
    }
}

/// What [`accept_with_keywords`] with `replace` would change in `tags` (the photo's own
/// keywords) for `f`.
pub fn replacement(
    tags: &[TagPath],
    f: &FlightFields,
    airports: &Airports,
) -> Result<Replacement, FlightsError> {
    let mut out = Replacement::default();
    let mine = |kind: &str| -> Vec<String> {
        tags.iter()
            .filter_map(|t| {
                let s = t.segments();
                (s.len() == 3 && s[0] == TAG_PARENT && s[1] == kind).then(|| s[2].clone())
            })
            .collect()
    };
    if let Some(reg) = f
        .registration
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
    {
        let regs = mine("Registration");
        if !regs.is_empty() && !regs.iter().any(|r| same_mark(r, reg)) {
            out.removed
                .extend(tags.iter().filter(|t| is_registration(t)).cloned());
            let reg = reg.to_uppercase().replace(['/', '|'], "-");
            out.added
                .push(TagPath::new([TAG_PARENT, "Registration", reg.as_str()])?);
        }
    }
    if let Some(number) = f.flight_number.as_deref().filter(|n| !n.trim().is_empty()) {
        let flights = mine("Flight");
        if !flights.is_empty() && !flights.iter().any(|x| same_mark(x, number)) {
            out.removed
                .extend(tags.iter().filter(|t| route::is_route_keyword(t)).cloned());
            out.added.extend(route_keywords(f, airports)?);
        }
    }
    Ok(out)
}

/// What accepting `f` does to the photo's own keywords `tags` (asked for
/// by the owner, 2026-12-14: "when I accept a match I expect that the tags
/// will be updated"). With `replace`, the registration and route keywords
/// it disagrees with are replaced first ([`replacement`]). Then its
/// registration is added when the photo has no registration keyword, and
/// its route keywords (as Add route writes them) when the photo has no
/// route keyword. A keyword of the user's is replaced only with `replace`.
pub fn plan(
    tags: &[TagPath],
    f: &FlightFields,
    airports: &Airports,
    replace: bool,
) -> Result<Replacement, FlightsError> {
    let mut out = if replace {
        replacement(tags, f, airports)?
    } else {
        Replacement::default()
    };
    let kept_or_added = |test: &dyn Fn(&TagPath) -> bool, out: &Replacement| {
        tags.iter()
            .filter(|t| !out.removed.contains(t))
            .chain(out.added.iter())
            .any(test)
    };
    if let Some(reg) = f
        .registration
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
    {
        if !kept_or_added(&is_registration, &out) {
            let reg = reg.to_uppercase().replace(['/', '|'], "-");
            out.added
                .push(TagPath::new([TAG_PARENT, "Registration", reg.as_str()])?);
        }
    }
    if !kept_or_added(&|t: &TagPath| route::is_route_keyword(t), &out) {
        out.added.extend(route_keywords(f, airports)?);
    }
    Ok(out)
}

/// What accepting candidate `index` (or the row's own flight) with
/// [`accept_with_keywords`] would change in the photo's keywords; nothing
/// is written.
pub fn plan_for(
    cat: &Catalog,
    asset: AssetId,
    index: Option<u32>,
    replace: bool,
) -> Result<Replacement, FlightsError> {
    let m = kept(cat, asset)?;
    let fields = fields_of(&m, index)?;
    let tags: Vec<TagPath> = cat
        .read(|tx| tx.tags().for_asset(asset))?
        .into_iter()
        .filter(|t| t.source == crate::catalog::TagSource::User)
        .map(|t| t.path)
        .collect();
    plan(&tags, &fields, &Airports::builtin(), replace)
}

/// Accept as [`accept`] does, and write the flight's keywords as [`plan`]
/// says (with `replace`, those it disagrees with are replaced); the
/// sidecar is rewritten, the original never.
pub fn accept_with_keywords(
    cat: &mut Catalog,
    lib: &Library,
    asset: AssetId,
    index: Option<u32>,
    replace: bool,
) -> Result<(FlightMatch, Replacement), FlightsError> {
    let m = kept(cat, asset)?;
    let fields = fields_of(&m, index)?;
    let mut svc = MetadataService::new(lib, cat);
    let had = svc.user_tags(asset)?;
    let change = plan(&had, &fields, &Airports::builtin(), replace)?;
    if !change.is_empty() {
        let mut tags: Vec<TagPath> = had
            .into_iter()
            .filter(|t| !change.removed.contains(t))
            .collect();
        for t in &change.added {
            if !tags.contains(t) {
                tags.push(t.clone());
            }
        }
        svc.set_user_tags(asset, &tags)?;
    }
    let mut m = accept(cat, asset, index)?;
    if change.added.iter().any(route::is_route_keyword) && !m.keywords_added {
        m.keywords_added = true;
        put(cat, &m)?;
    }
    Ok((m, change))
}

/// Accept candidate `index` (0-based) of a photo's match, or with `None`
/// the row's own flight: it becomes the confirmed flight. The conflict is
/// checked again against the accepted registration and flight.
pub fn accept(
    cat: &mut Catalog,
    asset: AssetId,
    index: Option<u32>,
) -> Result<FlightMatch, FlightsError> {
    let mut m = kept(cat, asset)?;
    let fields = fields_of(&m, index)?;
    let tags = cat.read(|tx| tx.tags().for_asset(asset))?;
    m.conflict = conflict(&Entered::of(&tags), &fields);
    m.review = "accepted".into();
    m.accepted_index = index;
    m.confirmed = fields;
    m.keywords_added = false;
    m.reviewed_ms = Some(crate::jobs::now_ms());
    put(cat, &m)?;
    Ok(m)
}

/// Reject every flight of a photo's match.
pub fn reject(cat: &mut Catalog, asset: AssetId) -> Result<FlightMatch, FlightsError> {
    let mut m = kept(cat, asset)?;
    m.review = "rejected".into();
    m.accepted_index = None;
    m.confirmed = FlightFields::default();
    m.keywords_added = false;
    m.reviewed_ms = Some(crate::jobs::now_ms());
    put(cat, &m)?;
    Ok(m)
}

/// Undo an accept or a reject: the match waits for review again. Keywords
/// already added stay (they are the user's now).
pub fn reopen(cat: &mut Catalog, asset: AssetId) -> Result<FlightMatch, FlightsError> {
    let mut m = kept(cat, asset)?;
    m.review = "pending".into();
    m.accepted_index = None;
    m.confirmed = FlightFields::default();
    m.keywords_added = false;
    m.reviewed_ms = Some(crate::jobs::now_ms());
    put(cat, &m)?;
    Ok(m)
}

/// The route keywords of a confirmed flight (as Add route writes them).
pub fn route_keywords(f: &FlightFields, airports: &Airports) -> Result<Vec<TagPath>, FlightsError> {
    let flight = Flight {
        departure: f.origin_icao.clone(),
        arrival: f.destination_icao.clone(),
        callsign: f.callsign.clone(),
        number: f.flight_number.clone(),
        ..Default::default()
    };
    route::keywords(&flight, airports).map_err(|e| FlightsError::Invalid(e.to_string()))
}

/// What adding keywords did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeywordsAdded {
    /// Photos given route keywords.
    pub added: u64,
    /// Photos that already had these keywords.
    pub already: u64,
    /// Photos left alone: they have route keywords of another flight.
    pub other_route: Vec<AssetId>,
    /// Accepted matches with no flight number, origin or destination.
    pub nothing_to_add: u64,
}

/// Give the accepted matches of `ids` (all accepted matches with `None`)
/// their route keywords. Their other keywords and comment are not
/// touched, and a photo with route keywords of another flight is left as
/// it is.
pub fn add_route_keywords(
    cat: &mut Catalog,
    lib: &Library,
    ids: Option<&[AssetId]>,
) -> Result<KeywordsAdded, FlightsError> {
    let filter = crate::catalog::MatchFilter {
        reviews: vec!["accepted".into()],
        ..Default::default()
    };
    let mut todo: Vec<FlightMatch> = cat
        .read(|tx| tx.flight_match().list(&filter))?
        .into_iter()
        .map(|l| l.m)
        .collect();
    if let Some(ids) = ids {
        todo.retain(|m| ids.contains(&m.asset_id));
    }
    let airports = Airports::builtin();
    let mut out = KeywordsAdded::default();
    for mut m in todo {
        let want = route_keywords(&m.confirmed, &airports)?;
        if want.is_empty() {
            out.nothing_to_add += 1;
            continue;
        }
        let mut svc = MetadataService::new(lib, cat);
        let had = svc.user_tags(m.asset_id)?;
        let mut route_had: Vec<&TagPath> =
            had.iter().filter(|t| route::is_route_keyword(t)).collect();
        route_had.sort();
        let mut want_sorted: Vec<&TagPath> = want.iter().collect();
        want_sorted.sort();
        if route_had == want_sorted {
            out.already += 1;
        } else if !route_had.is_empty() {
            out.other_route.push(m.asset_id);
            continue;
        } else {
            let mut all = had.clone();
            all.extend(want.iter().cloned());
            // The registration too, where the photo has none.
            let extra = plan(&all, &m.confirmed, &airports, false)?;
            all.extend(extra.added.into_iter().filter(is_registration));
            svc.set_user_tags(m.asset_id, &all)?;
            out.added += 1;
        }
        if !m.keywords_added {
            m.keywords_added = true;
            put(cat, &m)?;
        }
    }
    Ok(out)
}

/// Add the confirmed registration of a photo's accepted match as its
/// `Aircraft|Registration|…` keyword. Refused when the photo has a
/// registration keyword already (the user's is never replaced). Returns
/// the keyword added.
pub fn add_registration(
    cat: &mut Catalog,
    lib: &Library,
    asset: AssetId,
) -> Result<TagPath, FlightsError> {
    let m = kept(cat, asset)?;
    if m.review != "accepted" {
        return Err(FlightsError::Invalid("accept a flight first".into()));
    }
    let reg = m
        .confirmed
        .registration
        .as_deref()
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .ok_or_else(|| FlightsError::Invalid("the accepted flight has no registration".into()))?
        .to_uppercase()
        .replace(['/', '|'], "-");
    let mut svc = MetadataService::new(lib, cat);
    let mut tags = svc.user_tags(asset)?;
    let has = tags.iter().any(is_registration);
    if has {
        return Err(FlightsError::Invalid(
            "the photo has a registration keyword already; it is not replaced".into(),
        ));
    }
    let path = TagPath::new([TAG_PARENT, "Registration", reg.as_str()])?;
    tags.push(path.clone());
    svc.set_user_tags(asset, &tags)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidates_are_read_leniently() {
        let c = candidates(
            r#"[{"registration":"c-gkkn","flight_number":"AC856","origin_icao":"cyyz",
                 "destination_icao":"LFPG","event":"Departure","confidence":0.6,"x":1},
                {"flight":"AC857","origin":"LFPG","destination":"CYYZ","confidence":"0.3"}]"#,
        )
        .unwrap();
        assert_eq!(c.len(), 2);
        assert_eq!(c[0].fields.registration.as_deref(), Some("C-GKKN"));
        assert_eq!(c[0].fields.origin_icao.as_deref(), Some("CYYZ"));
        assert_eq!(c[0].fields.event.as_deref(), Some("departure"));
        assert_eq!(c[0].confidence, Some(0.6));
        assert_eq!(c[1].fields.flight_number.as_deref(), Some("AC857"));
        assert_eq!(c[1].confidence, Some(0.3));
    }

    #[test]
    fn bad_candidates() {
        assert!(candidates("{}").is_err());
        assert!(candidates("[1]").is_err());
        assert!(candidates("nope").is_err());
        assert_eq!(candidates("[]").unwrap(), vec![]);
    }

    #[test]
    fn route_keywords_as_add_route_gives_them() {
        let f = FlightFields {
            flight_number: Some("AC856".into()),
            origin_icao: Some("CYYZ".into()),
            destination_icao: Some("EGLL".into()),
            ..Default::default()
        };
        let k: Vec<String> = route_keywords(&f, &Airports::builtin())
            .unwrap()
            .iter()
            .map(TagPath::to_lightroom)
            .collect();
        assert!(k.contains(&"Aircraft|Flight|AC856".to_owned()), "{k:?}");
        assert!(k.contains(&"Aircraft|From|YYZ".to_owned()), "{k:?}");
        assert!(k.contains(&"Aircraft|To|LHR".to_owned()), "{k:?}");
    }
}
