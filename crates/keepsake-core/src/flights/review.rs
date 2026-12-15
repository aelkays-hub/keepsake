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

/// Whether the file says "On the ground" for the photo: no movement at the
/// time it was taken ("On the ground at Toronto Pearson: arrived 2022-12-04
/// 14:09Z as UAE30Y"). Its flight in the row is then the one before (or
/// after) the photo, hours away, not the one photographed (the owner,
/// 2026-12-14: "a departure to DXB not an arrival from DXB").
pub fn on_the_ground(notes: Option<&str>) -> bool {
    Caveats::of(notes).on_the_ground
}

/// What the file's notes say against its own row (the matching process
/// writes them; ADR-075 update 2026-12-14).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Caveats {
    /// "On the ground at ...": the file found no movement at the photo's
    /// time; the row's flight is the plane's one before or after the photo,
    /// and the photo most likely the one in between (not in the data).
    pub on_the_ground: bool,
    /// "... don't fit a Toronto timeline - photos may be from elsewhere".
    pub maybe_elsewhere: bool,
    /// "OpenSky origin 'X' looks like a mis-assigned small field".
    pub bad_origin: Option<String>,
    /// "OpenSky destination 'X' looks like a mis-assigned small field".
    pub bad_destination: Option<String>,
}

impl Caveats {
    pub fn of(notes: Option<&str>) -> Self {
        let n = notes.unwrap_or("").to_ascii_lowercase();
        let bad = |end: &str| -> Option<String> {
            let key = format!("opensky {end} '");
            let at = n.find(&key)? + key.len();
            let rest = &n[at..];
            let code = &rest[..rest.find('\'')?];
            rest[code.len()..]
                .contains("mis-assigned")
                .then(|| code.to_uppercase())
        };
        Caveats {
            on_the_ground: n.trim_start().starts_with("on the ground"),
            maybe_elsewhere: n.contains("may be from elsewhere")
                || n.contains("don't fit a toronto timeline"),
            bad_origin: bad("origin"),
            bad_destination: bad("destination"),
        }
    }

    /// Whether a confirmed row may be accepted at import without a look.
    pub fn sure(&self) -> bool {
        !self.on_the_ground && !self.maybe_elsewhere
    }
}

/// What of `f` describes the photo: on the ground, the aircraft only (the
/// flight, its callsign and its route are another flight's); an airport
/// the file calls mis-assigned is left out.
fn photographed(m: &FlightMatch, mut f: FlightFields) -> FlightFields {
    let c = Caveats::of(m.notes.as_deref());
    if c.on_the_ground {
        f.flight_number = None;
        f.callsign = None;
        f.origin_icao = None;
        f.destination_icao = None;
    }
    let same = |a: &Option<String>, b: &Option<String>| matches!((a, b), (Some(a), Some(b)) if a.eq_ignore_ascii_case(b));
    if same(&f.origin_icao, &c.bad_origin) {
        f.origin_icao = None;
    }
    if same(&f.destination_icao, &c.bad_destination) {
        f.destination_icao = None;
    }
    f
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
/// each of its route keywords (as Add route writes them) whose kind the
/// photo has none of, when the keywords it keeps agree with the flight. A keyword of the user's is replaced only with `replace`.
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
    // Each of its route keywords whose kind (Flight, From, To country…)
    // the photo has none of: a photo tagged From YYZ still gets the flight
    // (asked for by the owner, 2026-12-14: "if I am missing the flight it is
    // not being added").
    // Only where the keywords it keeps agree with this flight: a photo the
    // user tagged with another flight or aircraft gets nothing of it.
    let want = route_keywords(f, airports)?;
    let kept: Vec<&TagPath> = tags
        .iter()
        .filter(|t| !out.removed.contains(t))
        .chain(out.added.iter())
        .collect();
    let reg = f
        .registration
        .as_deref()
        .map(|r| r.trim().to_uppercase().replace(['/', '|'], "-"));
    let agrees = kept.iter().all(|t| {
        if route::is_route_keyword(t) {
            want.contains(t)
        } else if is_registration(t) {
            reg.as_deref()
                .is_none_or(|r| t.leaf().eq_ignore_ascii_case(r))
        } else {
            true
        }
    });
    if !agrees {
        return Ok(out);
    }
    let kind = |t: &TagPath| t.segments().get(1).cloned();
    for k in want {
        let same = |t: &TagPath| route::is_route_keyword(t) && kind(t) == kind(&k);
        if !kept_or_added(&same, &out) {
            out.added.push(k);
        }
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
    let fields = photographed(&m, fields_of(&m, index)?);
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
    let fields = photographed(&m, fields_of(&m, index)?);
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

/// The keywords taken out and put in across several photos, each once.
fn merge(into: &mut Replacement, one: Replacement) {
    for t in one.removed {
        if !into.removed.contains(&t) {
            into.removed.push(t);
        }
    }
    for t in one.added {
        if !into.added.contains(&t) {
            into.added.push(t);
        }
    }
}

/// [`plan_for`] for every photo of a group (the review's same flight on the
/// same day, asked for by the owner 2026-12-14: "if I accept x then all the
/// ones that have the same info on the same day should be accepted"): the
/// keywords any of them would lose or gain, each once.
pub fn plan_many(
    cat: &Catalog,
    assets: &[AssetId],
    index: Option<u32>,
    replace: bool,
) -> Result<Replacement, FlightsError> {
    let mut out = Replacement::default();
    for &a in assets {
        merge(&mut out, plan_for(cat, a, index, replace)?);
    }
    Ok(out)
}

/// What the review's Accept box proposes for the flight the user chose
/// (candidate `index`, or the row's own), across the photos of `assets`
/// (asked for by the owner, 2026-12-14: "the flight should be added based
/// on the user selection"): every keyword of that flight a photo lacks
/// (registration, flight, from, to, countries), and the keywords it
/// disagrees with to remove. The user settles it before anything is
/// written ([`accept_many_with`]). A flight the notes say is not the one
/// photographed (on the ground) or an airport they say is mis-assigned is
/// not proposed.
pub fn proposal_many(
    cat: &Catalog,
    assets: &[AssetId],
    index: Option<u32>,
) -> Result<Replacement, FlightsError> {
    let airports = Airports::builtin();
    let mut out = Replacement::default();
    for &a in assets {
        let m = kept(cat, a)?;
        let f = photographed(&m, fields_of(&m, index)?);
        let tags: Vec<TagPath> = cat
            .read(|tx| tx.tags().for_asset(a))?
            .into_iter()
            .filter(|t| t.source == crate::catalog::TagSource::User)
            .map(|t| t.path)
            .collect();
        let mut r = replacement(&tags, &f, &airports)?;
        let mut want = Vec::new();
        if let Some(reg) = f
            .registration
            .as_deref()
            .map(str::trim)
            .filter(|r| !r.is_empty())
        {
            let reg = reg.to_uppercase().replace(['/', '|'], "-");
            want.push(TagPath::new([TAG_PARENT, "Registration", reg.as_str()])?);
        }
        want.extend(route_keywords(&f, &airports)?);
        for k in want {
            if !tags.contains(&k) && !r.added.contains(&k) {
                r.added.push(k);
            }
        }
        merge(&mut out, r);
    }
    Ok(out)
}

/// [`accept_with_keywords`] for every photo of a group; each photo gets its
/// own keywords as [`plan`] says for it. Returns the keywords removed and
/// added across them, each once.
pub fn accept_many(
    cat: &mut Catalog,
    lib: &Library,
    assets: &[AssetId],
    index: Option<u32>,
    replace: bool,
) -> Result<Replacement, FlightsError> {
    let mut out = Replacement::default();
    for &a in assets {
        let (_, change) = accept_with_keywords(cat, lib, a, index, replace)?;
        merge(&mut out, change);
    }
    Ok(out)
}

/// Accept candidate `index` for every photo of `assets` and write the
/// keywords the user settled on in the review (asked for by the owner,
/// 2026-12-14: "the ability to edit the tags before I accept them for the
/// group of pictures"): each photo loses those of `remove` it has and gains
/// those of `add` it lacks; its other keywords are not touched. Returns
/// what was taken out and put in across the photos, each once.
pub fn accept_many_with(
    cat: &mut Catalog,
    lib: &Library,
    assets: &[AssetId],
    index: Option<u32>,
    add: &[TagPath],
    remove: &[TagPath],
) -> Result<Replacement, FlightsError> {
    let mut out = Replacement::default();
    for &a in assets {
        // The flight must exist before anything is written.
        fields_of(&kept(cat, a)?, index)?;
        let mut svc = MetadataService::new(lib, cat);
        let had = svc.user_tags(a)?;
        let change = Replacement {
            removed: had.iter().filter(|t| remove.contains(t)).cloned().collect(),
            added: add
                .iter()
                .filter(|t| !had.contains(t) && !remove.contains(t))
                .cloned()
                .collect(),
        };
        if !change.is_empty() {
            let mut tags: Vec<TagPath> = had.into_iter().filter(|t| !remove.contains(t)).collect();
            tags.extend(change.added.iter().cloned());
            svc.set_user_tags(a, &tags)?;
        }
        let mut m = accept(cat, a, index)?;
        if change.added.iter().any(route::is_route_keyword) {
            m.keywords_added = true;
            put(cat, &m)?;
        }
        merge(&mut out, change);
    }
    Ok(out)
}

/// [`reject`] every photo of a group.
pub fn reject_many(cat: &mut Catalog, assets: &[AssetId]) -> Result<(), FlightsError> {
    for &a in assets {
        reject(cat, a)?;
    }
    Ok(())
}

/// [`reopen`] every photo of a group.
pub fn reopen_many(cat: &mut Catalog, assets: &[AssetId]) -> Result<(), FlightsError> {
    for &a in assets {
        reopen(cat, a)?;
    }
    Ok(())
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
    m.conflict = conflict(&Entered::of(&tags), &photographed(&m, fields.clone()));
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

/// The keywords for an airport typed in the review's Accept box (`DXB` or
/// `OMDB`), as Add route writes them: `Aircraft|To|DXB` and, when the
/// airport is in the list, `Aircraft|To country|United Arab Emirates`
/// (`From` and `From country` with `to` false).
pub fn airport_keywords(code: &str, to: bool) -> Result<Vec<TagPath>, FlightsError> {
    let airports = Airports::builtin();
    let code = code.trim();
    if code.is_empty() {
        return Ok(Vec::new());
    }
    let icao = airports
        .icao_of(code)
        .unwrap_or_else(|| code.to_ascii_uppercase());
    let f = if to {
        FlightFields {
            destination_icao: Some(icao),
            ..Default::default()
        }
    } else {
        FlightFields {
            origin_icao: Some(icao),
            ..Default::default()
        }
    };
    route_keywords(&f, &airports)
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
        let shot = photographed(&m, m.confirmed.clone());
        let want = route_keywords(&shot, &airports)?;
        let mut svc = MetadataService::new(lib, cat);
        let had = svc.user_tags(m.asset_id)?;
        if want.is_empty() {
            // No route (or on the ground): the registration alone, where
            // the photo has none.
            let reg: Vec<TagPath> = plan(&had, &shot, &airports, false)?
                .added
                .into_iter()
                .filter(is_registration)
                .collect();
            if reg.is_empty() {
                out.nothing_to_add += 1;
            } else {
                let mut all = had.clone();
                all.extend(reg);
                svc.set_user_tags(m.asset_id, &all)?;
                out.added += 1;
            }
            continue;
        }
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
            let extra = plan(&all, &shot, &airports, false)?;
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
    fn an_airport_typed_gives_its_code_and_country() {
        let names = |v: Vec<TagPath>| v.iter().map(|t| t.to_lightroom()).collect::<Vec<_>>();
        assert_eq!(
            names(airport_keywords("dxb", true).unwrap()),
            [
                "Aircraft|To|DXB",
                "Aircraft|To country|United Arab Emirates"
            ]
        );
        assert_eq!(
            names(airport_keywords("CYYZ", false).unwrap()),
            ["Aircraft|From|YYZ", "Aircraft|From country|Canada"]
        );
        // Not in the list: the code as typed, no country.
        assert_eq!(
            names(airport_keywords("82fl", true).unwrap()),
            ["Aircraft|To|82FL"]
        );
        assert!(airport_keywords(" ", true).unwrap().is_empty());
    }

    #[test]
    fn caveats_are_read_from_the_file_s_notes() {
        let c = Caveats::of(Some(
            "On the ground at Toronto Pearson: arrived 2022-12-04 14:09Z as UAE30Y",
        ));
        assert!(c.on_the_ground && !c.sure());
        let c = Caveats::of(Some(
            "Tagged aircraft this day don't fit a Toronto timeline - photos may be from elsewhere",
        ));
        assert!(c.maybe_elsewhere && !c.sure());
        let c = Caveats::of(Some(
            "No registration tag; matched on time + type; OpenSky destination 'CLC2' looks like a mis-assigned small field",
        ));
        assert_eq!(c.bad_destination.as_deref(), Some("CLC2"));
        assert_eq!(c.bad_origin, None);
        assert!(c.sure());
        assert_eq!(Caveats::of(None), Caveats::default());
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
