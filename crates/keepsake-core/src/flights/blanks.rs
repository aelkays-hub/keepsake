//! Missing flight details (ADR-099): export the aircraft photos whose
//! flight number, From, To or airline is missing, one CSV row per photo
//! with a blank for each, and fill those blanks from the file sent back.
//!
//! What a photo has is in its own `Aircraft|Flight|…`, `…|From|…`,
//! `…|To|…`, `…|Airline|…` and `…|Registration|…` keywords. Filling only
//! ever adds: a value the photo has is kept, whatever the file says. So the
//! same file can be imported again, and one stopped half-way finished.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::ai::aircraft::{fr24, marks::Airlines, route, scan::TAG_PARENT};
use crate::catalog::{name_key, AssetId, Catalog, TagPath, TagSource};
use crate::library::Library;
use crate::metadata::{Change, MetadataService};

use super::{csv, export, import, review, FlightsError};

/// The file's columns. Only [`FILLED`] are read back; `file_name`, `taken`
/// (the photo's local time) and `aircraft_type` are there to look the
/// flight up with.
pub const HEADER: [&str; 9] = [
    "photo_id",
    "file_name",
    "taken",
    "registration",
    "aircraft_type",
    "airline",
    "flight_number",
    "from",
    "to",
];

/// The columns an import fills, and the kind of keyword each one is.
pub const FILLED: [(&str, &str); 5] = [
    ("registration", "Registration"),
    ("airline", "Airline"),
    ("flight_number", "Flight"),
    ("from", "From"),
    ("to", "To"),
];

/// Photos written between two reports of progress.
const STEP: usize = 64;

/// A photo's own `Aircraft|<kind>|<value>` keywords, by kind.
type Values = HashMap<String, Vec<String>>;

/// One photo with something missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub photo: AssetId,
    pub file_name: String,
    pub taken: String,
    pub registration: String,
    pub aircraft_type: String,
    pub airline: String,
    pub flight_number: String,
    pub from: String,
    pub to: String,
}

/// How many photos have something missing, and what.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    pub photos: u64,
    pub airline: u64,
    pub flight_number: u64,
    pub from: u64,
    pub to: u64,
}

/// The photos with some of an aircraft's details (registration, airline,
/// flight number, From, To) but not all of the last four, oldest first.
/// With `started`, only those with a flight number, a From or a To.
pub fn scan(cat: &Catalog, started: bool) -> Result<Vec<Row>, FlightsError> {
    let values = cat.read(|tx| tx.flight_match().aircraft_values())?;
    let photos = cat.read(|tx| tx.flight_match().photos_named())?;
    let mut out = Vec::new();
    for p in photos {
        let Some(v) = values.get(&p.id) else {
            continue;
        };
        let get = |kind: &str| v.get(kind).map(|x| x.join("|")).unwrap_or_default();
        let row = Row {
            photo: p.id,
            taken: taken(p.capture_ts_ms, p.capture_utc_offset_min),
            file_name: p.primary_name.unwrap_or_default(),
            registration: get("Registration"),
            aircraft_type: get("Type"),
            airline: get("Airline"),
            flight_number: get("Flight"),
            from: get("From"),
            to: get("To"),
        };
        let flight = [&row.flight_number, &row.from, &row.to];
        let any_flight = flight.iter().any(|s| !s.is_empty());
        let any = any_flight || !row.airline.is_empty() || !row.registration.is_empty();
        let full = flight.iter().all(|s| !s.is_empty()) && !row.airline.is_empty();
        if !full && (any_flight || (any && !started)) {
            out.push(row);
        }
    }
    Ok(out)
}

fn taken(ts_ms: Option<i64>, offset_min: Option<i64>) -> String {
    ts_ms
        .and_then(|t| chrono::DateTime::from_timestamp_millis(t + offset_min.unwrap_or(0) * 60_000))
        .map(|d| d.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}

pub fn counts(rows: &[Row]) -> Counts {
    let blank = |f: fn(&Row) -> &String| rows.iter().filter(|r| f(r).is_empty()).count() as u64;
    Counts {
        photos: rows.len() as u64,
        airline: blank(|r| &r.airline),
        flight_number: blank(|r| &r.flight_number),
        from: blank(|r| &r.from),
        to: blank(|r| &r.to),
    }
}

/// Write `rows` to `path`. It starts with a byte order mark, so that Excel
/// reads names such as Aeroméxico as they are.
pub fn write(rows: &[Row], path: &Path) -> Result<(), FlightsError> {
    let mut out = String::from('\u{feff}');
    csv::push_record(&mut out, &HEADER);
    for r in rows {
        let id = r.photo.to_string();
        let fields: [&str; 9] = [
            &id,
            &r.file_name,
            &r.taken,
            &r.registration,
            &r.aircraft_type,
            &r.airline,
            &r.flight_number,
            &r.from,
            &r.to,
        ];
        csv::push_record(&mut out, &fields);
    }
    export::write_text(&out, path)
}

/// What importing a file would do.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    pub file_blake3: [u8; 32],
    pub rows_in_file: u64,
    /// Photos that get something.
    pub photos: u64,
    /// Values added, for each of [`FILLED`].
    pub filled: [u64; 5],
    /// The file says otherwise than the photo, which keeps its own.
    pub kept: Vec<String>,
    /// Ids of no photo in this library.
    pub unknown: u64,
    /// Values or rows left out, and why.
    pub problems: Vec<String>,
}

/// The keywords to add, and the photos to add them to.
type Plan = BTreeMap<Vec<TagPath>, Vec<AssetId>>;

/// The text of a file saved by a spreadsheet: UTF-8, else the Western
/// European text Excel saves a plain CSV as.
fn text_of(bytes: &[u8]) -> Result<String, FlightsError> {
    match std::str::from_utf8(bytes) {
        Ok(s) => Ok(s.to_owned()),
        Err(_) if bytes.iter().all(|b| *b < 0x80 || *b >= 0xa0) => {
            Ok(bytes.iter().map(|&b| char::from(b)).collect())
        }
        Err(_) => Err(FlightsError::Csv(
            "save the file as CSV UTF-8 and choose it again".into(),
        )),
    }
}

/// Is what the file says what the photo has? (`AC 856` is `AC856`, `CYYZ`
/// is `YYZ`.)
fn same(have: &[String], keyword: Option<&TagPath>, typed: &str) -> bool {
    let plain = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_uppercase)
            .collect::<String>()
    };
    plain(&have.join("|")) == plain(typed)
        || keyword.is_some_and(|k| have.iter().any(|h| plain(h) == plain(k.leaf())))
}

struct Names {
    /// Airlines as the library's keywords spell them.
    used: HashMap<String, String>,
    known: Airlines,
}

impl Names {
    /// The keywords for `typed` in the column of `kind` (an airport gives
    /// its country too); why not when it cannot be one.
    fn keywords(&self, kind: &str, typed: &str) -> Result<Vec<TagPath>, String> {
        let one = |v: &str| {
            TagPath::new([TAG_PARENT, kind, v])
                .map(|t| vec![t])
                .map_err(|e| e.to_string())
        };
        let compact: String = typed.split_whitespace().collect::<String>().to_uppercase();
        let alnum = compact.bytes().all(|b| b.is_ascii_alphanumeric());
        match kind {
            "Flight" => {
                let digit = compact.bytes().any(|b| b.is_ascii_digit());
                if !alnum || !digit || !(2..=8).contains(&compact.len()) {
                    return Err(format!("{typed} is not a flight number"));
                }
                one(&route::flight_number(&compact))
            }
            "From" | "To" => {
                if !alnum || !(3..=4).contains(&compact.len()) {
                    return Err(format!(
                        "{typed} is not an airport code (such as YYZ or CYYZ)"
                    ));
                }
                review::airport_keywords(&compact, kind == "To").map_err(|e| e.to_string())
            }
            "Registration" => {
                let r = fr24::clean_registration(typed);
                if !(2..=10).contains(&r.len()) {
                    return Err(format!("{typed} is not a registration"));
                }
                one(&r)
            }
            _ => {
                let name = typed.replace(['/', '|'], "-");
                let name = name.trim();
                let kept = self.used.get(&name_key(name)).map(String::as_str);
                one(kept.or_else(|| self.known.owner(name)).unwrap_or(name))
            }
        }
    }
}

fn plan(cat: &Catalog, bytes: &[u8]) -> Result<(Preview, Plan), FlightsError> {
    let records = csv::parse(&text_of(bytes)?).map_err(|e| FlightsError::Csv(e.to_string()))?;
    let mut records = records.into_iter();
    let header = records
        .next()
        .ok_or_else(|| FlightsError::Csv("the file is empty".into()))?;
    let at = |name: &str| {
        header
            .fields
            .iter()
            .position(|h| h.trim().eq_ignore_ascii_case(name))
    };
    let id_at = at("photo_id")
        .ok_or_else(|| FlightsError::Csv("the first line has no photo_id column".into()))?;
    let columns = FILLED.map(|(name, _)| at(name));
    if columns.iter().all(Option::is_none) {
        return Err(FlightsError::Csv(
            "the first line has none of registration, airline, flight_number, from and to".into(),
        ));
    }

    let mut p = Preview {
        file_blake3: *blake3::hash(bytes).as_bytes(),
        ..Default::default()
    };
    let values = cat.read(|tx| tx.flight_match().aircraft_values())?;
    let photos: HashMap<AssetId, Option<String>> = cat
        .read(|tx| tx.flight_match().photos_named())?
        .into_iter()
        .map(|p| (p.id, p.primary_name))
        .collect();
    let names = Names {
        used: values
            .values()
            .filter_map(|v| v.get("Airline"))
            .flatten()
            .map(|n| (name_key(n), n.clone()))
            .collect(),
        known: Airlines::builtin(),
    };
    let none = Values::new();
    let mut seen: HashMap<AssetId, usize> = HashMap::new();
    let mut plan = Plan::new();
    // The same few airports and airlines come again on thousands of lines.
    let mut looked_up: HashMap<(usize, String), Result<Vec<TagPath>, String>> = HashMap::new();
    for rec in records {
        let get = |i: usize| rec.fields.get(i).map_or("", |s| s.trim());
        // An empty line of a spreadsheet: only commas.
        if rec.fields.iter().all(|f| f.trim().is_empty()) {
            continue;
        }
        p.rows_in_file += 1;
        let line = rec.line;
        let Ok(id) = get(id_at).parse::<AssetId>() else {
            p.problems.push(format!(
                "line {line}: the photo_id is not one of Keepsake's"
            ));
            continue;
        };
        let Some(name) = photos.get(&id) else {
            p.unknown += 1;
            continue;
        };
        if let Some(first) = seen.insert(id, line) {
            p.problems.push(format!(
                "line {line}: the photo of line {first} again (the first is used)"
            ));
            seen.insert(id, first);
            continue;
        }
        let name = name.as_deref().unwrap_or("photo");
        let has = values.get(&id).unwrap_or(&none);
        let mut add = Vec::new();
        for (i, (_, kind)) in FILLED.iter().enumerate() {
            let typed = columns[i].map_or("", get);
            if typed.is_empty() {
                continue;
            }
            let have = has.get(*kind).map(Vec::as_slice).unwrap_or_default();
            let keywords = looked_up
                .entry((i, typed.to_owned()))
                .or_insert_with(|| names.keywords(kind, typed))
                .clone();
            match keywords {
                // What the photo has already may be anything.
                Err(_) if !have.is_empty() && same(have, None, typed) => {}
                Err(why) => p.problems.push(format!("line {line}, {name}: {why}")),
                Ok(k) if have.is_empty() => {
                    p.filled[i] += 1;
                    // The country only where there is none.
                    add.extend(
                        k.into_iter()
                            .filter(|t| !has.contains_key(t.segments()[1].as_str())),
                    );
                }
                Ok(k) => {
                    if !same(have, k.first(), typed) {
                        p.kept.push(format!(
                            "line {line}, {name}: {kind} stays {}, not {typed}",
                            have.join(", ")
                        ));
                    }
                }
            }
        }
        if !add.is_empty() {
            p.photos += 1;
            plan.entry(add).or_default().push(id);
        }
    }
    Ok((p, plan))
}

/// The dry run: nothing is written.
pub fn preview(cat: &Catalog, bytes: &[u8]) -> Result<Preview, FlightsError> {
    Ok(plan(cat, bytes)?.0)
}

/// What [`fill`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Outcome {
    pub photos: u64,
    /// Photos not written, with why.
    pub failed: Vec<(AssetId, String)>,
    pub stopped: bool,
}

/// Fill the blanks from `bytes`, which must be the file previewed: copy the
/// catalog to `backup`, then add the keywords, a few photos at a time
/// (catalog and sidecar; never the photo). `progress` gets the photos done
/// and how many there are; `stop` ends it between two steps.
pub fn fill(
    lib: &Library,
    cat: &mut Catalog,
    bytes: &[u8],
    expected_blake3: &[u8; 32],
    backup: &Path,
    progress: &mut dyn FnMut(u64, u64),
    stop: &AtomicBool,
) -> Result<Outcome, FlightsError> {
    if blake3::hash(bytes).as_bytes() != expected_blake3 {
        return Err(FlightsError::Changed);
    }
    let (p, plan) = plan(cat, bytes)?;
    let mut out = Outcome::default();
    if plan.is_empty() {
        return Ok(out);
    }
    import::copy_catalog(cat, backup)?;
    progress(0, p.photos);
    let mut done = 0;
    for (add, ids) in plan {
        for chunk in ids.chunks(STEP) {
            if stop.load(Ordering::Relaxed) {
                out.stopped = true;
                return Ok(out);
            }
            // Given a value meanwhile (Add route, the user): kept.
            let mut still = Vec::with_capacity(chunk.len());
            for &id in chunk {
                let tags = cat.read(|tx| tx.tags().for_asset(id))?;
                let taken = tags.iter().any(|t| {
                    t.source == TagSource::User
                        && add.iter().any(|a| {
                            let (a, b) = (a.segments(), t.path.segments());
                            b.len() == 3 && a[..2] == b[..2]
                        })
                });
                if !taken {
                    still.push(id);
                }
            }
            let failed = MetadataService::new(lib, cat).edit_many(
                &still,
                &Change::Keywords {
                    add: add.clone(),
                    remove: Vec::new(),
                },
            );
            out.photos += (still.len() - failed.len()) as u64;
            out.failed
                .extend(failed.into_iter().map(|(id, e)| (id, e.to_string())));
            done += chunk.len() as u64;
            progress(done, p.photos);
        }
    }
    Ok(out)
}
