//! Import flight matches (ADR-075): the CSV the matching process sends
//! back, keyed by `photo_id`.
//!
//! [`preview`] reads the file and the catalog and writes nothing (the dry
//! run). [`apply`] writes: it checks the file is the one previewed, copies
//! the catalog first, then replaces the kept match of each photo in the
//! file, in one transaction. Photos not in the file keep theirs.
//!
//! The results go to `flight_matches` only. A registration or flight the
//! user entered as a keyword is never changed: when the match says
//! otherwise the row is marked as a conflict for review.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::catalog::{AssetId, AssetTag, Catalog, FlightFields, FlightMatch, TagSource};

use super::{csv, FlightsError};

/// The columns the file must have.
pub const REQUIRED: [&str; 2] = ["photo_id", "match_status"];
/// Every column read (others are ignored).
pub const COLUMNS: [&str; 15] = [
    "photo_id",
    "match_status",
    "registration",
    "flight_number",
    "callsign",
    "airline",
    "aircraft_type",
    "origin_icao",
    "destination_icao",
    "event",
    "event_time_utc",
    "camera_offset_applied_minutes",
    "confidence",
    "candidates_json",
    "notes",
];
pub const STATUSES: [&str; 4] = ["confirmed", "likely", "candidate", "none"];
pub const EVENTS: [&str; 3] = ["arrival", "departure", "overflight"];

/// One valid row of the file.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportRow {
    pub line: usize,
    pub asset_id: AssetId,
    pub match_status: String,
    pub fields: FlightFields,
    pub camera_offset_applied_minutes: Option<f64>,
    pub confidence: Option<f64>,
    pub candidates_json: Option<String>,
    pub notes: Option<String>,
    /// BLAKE3 of the row's values (not its line), to know it again.
    pub row_hash: [u8; 32],
}

/// The file read: its valid rows, and what is wrong with the others.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parsed {
    /// Rows in the file (not counting the header).
    pub rows_in_file: u64,
    pub rows: Vec<ImportRow>,
    /// Rows not kept, and why (`line 4: …`).
    pub problems: Vec<String>,
    /// Kept, with something left out (`line 5: candidates_json …`).
    pub warnings: Vec<String>,
}

fn blank(s: &str) -> Option<String> {
    Some(s.trim().to_owned()).filter(|s| !s.is_empty())
}

/// An ISO 8601 time: `2019-06-01T18:02:33Z`, `…+00:00`, or without the
/// zone (`2019-06-01 18:02:33`, taken as UTC as the column says).
pub fn valid_time(s: &str) -> bool {
    let s = s.trim();
    chrono::DateTime::parse_from_rfc3339(s).is_ok()
        || [
            "%Y-%m-%dT%H:%M:%S",
            "%Y-%m-%d %H:%M:%S",
            "%Y-%m-%dT%H:%M",
            "%Y-%m-%d %H:%M",
        ]
        .iter()
        .any(|f| chrono::NaiveDateTime::parse_from_str(s.trim_end_matches('Z'), f).is_ok())
}

/// Read the file's text.
pub fn parse(text: &str) -> Result<Parsed, FlightsError> {
    let records = csv::parse(text).map_err(|e| FlightsError::Csv(e.to_string()))?;
    let mut records = records.into_iter();
    let header = records
        .next()
        .ok_or_else(|| FlightsError::Csv("the file is empty".into()))?;
    let index: HashMap<String, usize> = header
        .fields
        .iter()
        .enumerate()
        .map(|(i, h)| (h.trim().to_ascii_lowercase(), i))
        .collect();
    let missing: Vec<&str> = REQUIRED
        .iter()
        .filter(|c| !index.contains_key(**c))
        .copied()
        .collect();
    if !missing.is_empty() {
        return Err(FlightsError::Csv(format!(
            "the header has no {} column (it needs {})",
            missing.join(", "),
            REQUIRED.join(" and ")
        )));
    }

    let mut out = Parsed::default();
    let mut seen: HashMap<AssetId, usize> = HashMap::new();
    for rec in records {
        out.rows_in_file += 1;
        let line = rec.line;
        let get = |col: &str| -> Option<String> {
            index
                .get(col)
                .and_then(|&i| rec.fields.get(i))
                .and_then(|v| blank(v))
        };
        let mut bad = |why: String| out.problems.push(format!("line {line}: {why}"));

        let Some(id_text) = get("photo_id") else {
            bad("no photo_id".into());
            continue;
        };
        let Ok(asset_id) = id_text.parse::<AssetId>() else {
            bad(format!("photo_id {id_text} is not a Keepsake photo id"));
            continue;
        };
        if let Some(first) = seen.get(&asset_id) {
            bad(format!(
                "photo_id {id_text} is also on line {first} (the first is kept)"
            ));
            continue;
        }
        let status = get("match_status")
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !STATUSES.contains(&status.as_str()) {
            bad(format!(
                "match_status \"{status}\" is not one of {}",
                STATUSES.join(", ")
            ));
            continue;
        }
        let event = get("event").map(|s| s.to_ascii_lowercase());
        if let Some(e) = &event {
            if !EVENTS.contains(&e.as_str()) {
                bad(format!("event \"{e}\" is not one of {}", EVENTS.join(", ")));
                continue;
            }
        }
        let time = get("event_time_utc");
        if let Some(t) = &time {
            if !valid_time(t) {
                bad(format!("event_time_utc \"{t}\" is not an ISO 8601 time"));
                continue;
            }
        }
        let confidence = match get("confidence") {
            None => None,
            Some(c) => match c.parse::<f64>() {
                Ok(v) if (0.0..=1.0).contains(&v) => Some(v),
                _ => {
                    bad(format!("confidence \"{c}\" is not a number from 0 to 1"));
                    continue;
                }
            },
        };
        let offset = match get("camera_offset_applied_minutes") {
            None => None,
            Some(c) => match c.parse::<f64>() {
                Ok(v) if v.is_finite() => Some(v),
                _ => {
                    bad(format!(
                        "camera_offset_applied_minutes \"{c}\" is not a number"
                    ));
                    continue;
                }
            },
        };
        let mut candidates = get("candidates_json");
        if let Some(c) = &candidates {
            if let Err(why) = super::review::candidates(c) {
                out.warnings
                    .push(format!("line {line}: candidates_json left out: {why}"));
                candidates = None;
            }
        }
        let upper = |s: Option<String>| s.map(|s| s.to_uppercase());
        let fields = FlightFields {
            registration: upper(get("registration")),
            flight_number: upper(get("flight_number")),
            callsign: upper(get("callsign")),
            airline: get("airline"),
            aircraft_type: get("aircraft_type"),
            origin_icao: upper(get("origin_icao")),
            destination_icao: upper(get("destination_icao")),
            event,
            event_time_utc: time,
        };
        let notes = get("notes");
        let mut h = blake3::Hasher::new();
        for v in [
            Some(id_text.to_ascii_lowercase()),
            Some(status.clone()),
            fields.registration.clone(),
            fields.flight_number.clone(),
            fields.callsign.clone(),
            fields.airline.clone(),
            fields.aircraft_type.clone(),
            fields.origin_icao.clone(),
            fields.destination_icao.clone(),
            fields.event.clone(),
            fields.event_time_utc.clone(),
            offset.map(|v| v.to_string()),
            confidence.map(|v| v.to_string()),
            candidates.clone(),
            notes.clone(),
        ] {
            let v = v.unwrap_or_default();
            h.update(&(v.len() as u64).to_le_bytes());
            h.update(v.as_bytes());
        }
        seen.insert(asset_id, line);
        out.rows.push(ImportRow {
            line,
            asset_id,
            match_status: status,
            fields,
            camera_offset_applied_minutes: offset,
            confidence,
            candidates_json: candidates,
            notes,
            row_hash: *h.finalize().as_bytes(),
        });
    }
    Ok(out)
}

/// `C-GKKN`, `c gkkn` and `CGKKN` are the same mark.
pub fn same_mark(a: &str, b: &str) -> bool {
    let norm = |s: &str| -> String {
        s.chars()
            .filter(char::is_ascii_alphanumeric)
            .map(|c| c.to_ascii_uppercase())
            .collect()
    };
    norm(a) == norm(b)
}

/// The registrations and flights the user entered on a photo (its own
/// `Aircraft|Registration|…` and `Aircraft|Flight|…` keywords).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entered {
    pub registrations: Vec<String>,
    pub flights: Vec<String>,
}

impl Entered {
    pub fn of(tags: &[AssetTag]) -> Self {
        let mut e = Self::default();
        for t in tags.iter().filter(|t| t.source == TagSource::User) {
            let s = t.path.segments();
            if s.len() != 3 || s[0] != crate::ai::aircraft::scan::TAG_PARENT {
                continue;
            }
            match s[1].as_str() {
                "Registration" => e.registrations.push(s[2].clone()),
                "Flight" => e.flights.push(s[2].clone()),
                _ => {}
            }
        }
        e
    }
}

/// Why `f` disagrees with what the user entered, if it does: a
/// registration none of theirs is, or a flight none of theirs is.
pub fn conflict(entered: &Entered, f: &FlightFields) -> Option<String> {
    let mut why = Vec::new();
    if let Some(m) = &f.registration {
        if !entered.registrations.is_empty()
            && !entered.registrations.iter().any(|r| same_mark(r, m))
        {
            why.push(format!(
                "you tagged registration {}, the match says {m}",
                entered.registrations.join(" / ")
            ));
        }
    }
    if let Some(m) = &f.flight_number {
        if !entered.flights.is_empty() && !entered.flights.iter().any(|r| same_mark(r, m)) {
            why.push(format!(
                "you tagged flight {}, the match says {m}",
                entered.flights.join(" / ")
            ));
        }
    }
    (!why.is_empty()).then(|| why.join("; "))
}

/// A conflict found by the dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConflictInfo {
    pub asset_id: AssetId,
    pub line: usize,
    pub file_name: Option<String>,
    pub why: String,
}

/// What importing the file would do (nothing is written).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Preview {
    /// BLAKE3 of the file: [`apply`] writes only this file.
    pub file_blake3: [u8; 32],
    pub rows_in_file: u64,
    /// Valid rows of photos in this library: those that would be written.
    pub to_write: u64,
    /// By match status, of the rows to write.
    pub by_status: BTreeMap<String, u64>,
    /// Photos with no match kept yet.
    pub new: u64,
    /// Photos whose kept match would be replaced (the review starts again).
    pub changed: u64,
    /// Photos whose kept match is the same (the review is kept).
    pub unchanged: u64,
    pub conflicts: Vec<ConflictInfo>,
    /// photo_ids not in this library.
    pub unknown_ids: Vec<String>,
    pub problems: Vec<String>,
    pub warnings: Vec<String>,
}

/// A row of a photo in the library, with what the catalog says of it.
struct Planned {
    row: ImportRow,
    conflict: Option<String>,
    existing: Option<FlightMatch>,
}

fn plan(cat: &Catalog, parsed: &Parsed) -> Result<(Vec<Planned>, Vec<String>), FlightsError> {
    let ids: Vec<AssetId> = parsed.rows.iter().map(|r| r.asset_id).collect();
    let known = cat.read(|tx| tx.flight_match().known_assets(&ids))?;
    let mut planned = Vec::new();
    let mut unknown = Vec::new();
    for r in &parsed.rows {
        if !known.contains(&r.asset_id) {
            unknown.push(r.asset_id.to_string());
            continue;
        }
        let tags = cat.read(|tx| tx.tags().for_asset(r.asset_id))?;
        let existing = cat.read(|tx| tx.flight_match().get(r.asset_id))?;
        let conflict = if r.match_status == "none" {
            None
        } else {
            conflict(&Entered::of(&tags), &r.fields)
        };
        planned.push(Planned {
            row: r.clone(),
            conflict,
            existing,
        });
    }
    Ok((planned, unknown))
}

/// The dry run: what importing `bytes` (the file's content) would do.
pub fn preview(cat: &Catalog, bytes: &[u8]) -> Result<Preview, FlightsError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| FlightsError::Csv("the file is not UTF-8 text".into()))?;
    let parsed = parse(text)?;
    let (planned, unknown_ids) = plan(cat, &parsed)?;
    let mut p = Preview {
        file_blake3: *blake3::hash(bytes).as_bytes(),
        rows_in_file: parsed.rows_in_file,
        to_write: planned.len() as u64,
        unknown_ids,
        problems: parsed.problems,
        warnings: parsed.warnings,
        ..Default::default()
    };
    let names: HashMap<AssetId, Option<String>> = planned
        .iter()
        .filter(|x| x.conflict.is_some())
        .map(|x| {
            let name = cat
                .read(|tx| tx.flight_match().primary_name(x.row.asset_id))
                .ok()
                .flatten();
            (x.row.asset_id, name)
        })
        .collect();
    for x in &planned {
        *p.by_status.entry(x.row.match_status.clone()).or_default() += 1;
        match &x.existing {
            None => p.new += 1,
            Some(e) if e.row_hash == x.row.row_hash => p.unchanged += 1,
            Some(_) => p.changed += 1,
        }
        if let Some(why) = &x.conflict {
            p.conflicts.push(ConflictInfo {
                asset_id: x.row.asset_id,
                line: x.row.line,
                file_name: names.get(&x.row.asset_id).cloned().flatten(),
                why: why.clone(),
            });
        }
    }
    Ok(p)
}

/// What [`apply`] did.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub preview: Preview,
    pub import_id: i64,
    /// The catalog copy made before writing.
    pub backup: PathBuf,
}

/// The match to keep for `x`: the row as imported; a confirmed match with
/// no conflict, and no note against it (on the ground, maybe elsewhere),
/// is accepted as it is, the rest wait for review. The same
/// row imported again keeps its review (its conflict is checked again).
fn to_keep(x: &Planned, import_id: i64, now: i64) -> FlightMatch {
    if let Some(e) = &x.existing {
        if e.row_hash == x.row.row_hash {
            let mut kept = e.clone();
            kept.conflict = x.conflict.clone();
            kept.import_id = import_id;
            kept.imported_ms = now;
            return kept;
        }
    }
    let r = &x.row;
    let auto = r.match_status == "confirmed"
        && x.conflict.is_none()
        && super::review::Caveats::of(r.notes.as_deref()).sure();
    FlightMatch {
        asset_id: r.asset_id,
        match_status: r.match_status.clone(),
        fields: r.fields.clone(),
        camera_offset_applied_minutes: r.camera_offset_applied_minutes,
        confidence: r.confidence,
        candidates_json: r.candidates_json.clone(),
        notes: r.notes.clone(),
        row_hash: r.row_hash,
        conflict: x.conflict.clone(),
        review: if auto { "accepted" } else { "pending" }.to_owned(),
        accepted_index: None,
        confirmed: if auto {
            r.fields.clone()
        } else {
            FlightFields::default()
        },
        keywords_added: false,
        import_id,
        imported_ms: now,
        reviewed_ms: None,
    }
}

/// Where the catalog copy goes: `<library>/backups/`.
pub fn backup_path(library_root: &Path, now: chrono::DateTime<chrono::Utc>) -> PathBuf {
    library_root.join("backups").join(format!(
        "catalog-before-flight-import-{}.db",
        now.format("%Y%m%d-%H%M%S")
    ))
}

/// Copy the catalog to `backup` before an import writes to it.
pub(crate) fn copy_catalog(cat: &Catalog, backup: &Path) -> Result<(), FlightsError> {
    if let Some(dir) = backup.parent() {
        std::fs::create_dir_all(dir)?;
    }
    Ok(cat.snapshot_to(backup)?)
}

/// Import `bytes` (the file's content, named `file_name`), which must be
/// the file previewed (`expected_blake3`): copy the catalog to `backup`,
/// then write each known photo's match.
pub fn apply(
    cat: &mut Catalog,
    bytes: &[u8],
    file_name: &str,
    expected_blake3: &[u8; 32],
    backup: &Path,
) -> Result<Applied, FlightsError> {
    if blake3::hash(bytes).as_bytes() != expected_blake3 {
        return Err(FlightsError::Changed);
    }
    let preview = preview(cat, bytes)?;
    let text = std::str::from_utf8(bytes)
        .map_err(|_| FlightsError::Csv("the file is not UTF-8 text".into()))?;
    let parsed = parse(text)?;
    let (planned, _) = plan(cat, &parsed)?;

    copy_catalog(cat, backup)?;

    let now = crate::jobs::now_ms();
    let backup_text = backup.display().to_string();
    let import_id = cat.write(|tx| {
        let repo = tx.flight_match();
        let id = repo.add_import(
            file_name,
            expected_blake3,
            preview.rows_in_file,
            planned.len() as u64,
            Some(&backup_text),
            now,
        )?;
        let mut done = HashSet::new();
        for x in &planned {
            if done.insert(x.row.asset_id) {
                repo.put(&to_keep(x, id, now))?;
            }
        }
        Ok::<_, crate::catalog::CatalogError>(id)
    })?;
    Ok(Applied {
        preview,
        import_id,
        backup: backup.to_path_buf(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::TagPath;

    const ID: &str = "0f3c8a52-6a0e-4b44-9a53-2f7c6d1e9b11";

    fn header() -> String {
        COLUMNS.join(",")
    }

    #[test]
    fn rows_are_read_and_checked() {
        let text = format!(
            "{}\n\
             {ID},confirmed,c-gkkn,ac856,ACA856,Air Canada,B789,CYYZ,LFPG,departure,2019-06-01T18:02:33Z,-3.5,0.97,,\n\
             not-an-id,likely,,,,,,,,,,,,,\n\
             {ID},likely,,,,,,,,,,,,,\n\
             2b1d0c55-1f4e-4c3a-8e3b-6c0a1d2e3f40,maybe,,,,,,,,,,,,,\n\
             3c2e1d66-2a5f-4d4b-9f4c-7d1b2e3f4a51,candidate,,,,,,,,landing,,,,,\n\
             4d3f2e77-3b6a-4e5c-8a5d-8e2c3f4a5b62,candidate,,,,,,,,,,,1.5,,\n\
             5e4a3f88-4c7b-4f6d-9b6e-9f3d4a5b6c73,candidate,,,,,,,,,,,,not json,note\n",
            header()
        );
        let p = parse(&text).unwrap();
        assert_eq!(p.rows_in_file, 7);
        assert_eq!(p.rows.len(), 2);
        let r = &p.rows[0];
        assert_eq!(
            r.fields.registration.as_deref(),
            Some("C-GKKN"),
            "uppercased"
        );
        assert_eq!(r.fields.flight_number.as_deref(), Some("AC856"));
        assert_eq!(r.camera_offset_applied_minutes, Some(-3.5));
        assert_eq!(p.problems.len(), 5, "{:?}", p.problems);
        assert!(p.problems[0].starts_with("line 3:"));
        assert!(p.problems[1].contains("also on line 2"));
        assert_eq!(p.rows[1].candidates_json, None);
        assert_eq!(p.warnings.len(), 1);
    }

    #[test]
    fn columns_in_any_order_and_extra_ones() {
        let text = format!("extra,Match_Status,photo_id\nx,None,{ID}\n");
        let p = parse(&text).unwrap();
        assert_eq!(p.rows[0].match_status, "none");
    }

    #[test]
    fn a_header_without_photo_id_is_refused() {
        assert!(parse("id,match_status\n1,none\n").is_err());
    }

    #[test]
    fn same_values_same_hash() {
        let a = parse(&format!("photo_id,match_status,notes\n{ID},likely,x\n")).unwrap();
        let b = parse(&format!(
            "notes,photo_id,match_status,extra\nx,{ID},LIKELY,ignored\n"
        ))
        .unwrap();
        assert_eq!(a.rows[0].row_hash, b.rows[0].row_hash);
        let c = parse(&format!("photo_id,match_status,notes\n{ID},likely,y\n")).unwrap();
        assert_ne!(a.rows[0].row_hash, c.rows[0].row_hash);
    }

    #[test]
    fn times() {
        assert!(valid_time("2019-06-01T18:02:33Z"));
        assert!(valid_time("2019-06-01T18:02:33+00:00"));
        assert!(valid_time("2019-06-01 18:02:33"));
        assert!(!valid_time("01/06/2019 18:02"));
    }

    fn user(path: &[&str]) -> AssetTag {
        AssetTag::user(TagPath::new(path.iter().copied()).unwrap())
    }

    #[test]
    fn conflicts_with_what_the_user_entered() {
        let entered = Entered::of(&[
            user(&["Aircraft", "Registration", "C-GKKN"]),
            user(&["Aircraft", "Flight", "AC856"]),
        ]);
        let same = FlightFields {
            registration: Some("CGKKN".into()),
            flight_number: Some("ac 856".into()),
            ..Default::default()
        };
        assert_eq!(conflict(&entered, &same), None);
        let other = FlightFields {
            registration: Some("C-GKKM".into()),
            ..Default::default()
        };
        assert_eq!(
            conflict(&entered, &other).as_deref(),
            Some("you tagged registration C-GKKN, the match says C-GKKM")
        );
        // Nothing entered: nothing to conflict with.
        assert_eq!(conflict(&Entered::default(), &other), None);
    }
}
