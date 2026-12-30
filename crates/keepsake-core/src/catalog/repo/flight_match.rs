//! Flight matching (ADR-075): the photos the export reads, and the results
//! an import brings back (`flight_matches`, `flight_match_imports`).
//!
//! The domain rules (what conflicts, what the review keeps) are in
//! `crate::flights`; this is the SQL.

use std::collections::{HashMap, HashSet};

use rusqlite::{params, OptionalExtension};

use super::aircraft_report::aircraft_tag_ids_sql;
use super::define_repo;
use crate::catalog::error::CatalogError;
use crate::catalog::{AssetId, Rw, VolumeId};

define_repo!(
    /// Flight-matching queries.
    FlightMatchRepo
);

/// A photo, its file name and when it was taken.
#[derive(Debug, Clone, PartialEq)]
pub struct NamedPhoto {
    pub id: AssetId,
    pub primary_name: Option<String>,
    pub capture_ts_ms: Option<i64>,
    pub capture_utc_offset_min: Option<i64>,
}

/// A photo the export lists: what the catalog knows of it.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportAsset {
    pub id: AssetId,
    pub primary_name: Option<String>,
    /// UTC instant, with any user shift applied (the catalog's time).
    pub capture_ts_ms: Option<i64>,
    pub capture_utc_offset_min: Option<i64>,
    pub capture_shift_s: i64,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
    pub gps_lat: Option<f64>,
    pub gps_lon: Option<f64>,
    pub comment: Option<String>,
}

/// One of a photo's files (a copy on each volume that holds it).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportFile {
    /// `original` or `raw_pair`.
    pub role: String,
    pub file_name: String,
    /// As stored (`/`-separated, relative to the volume).
    pub rel_path: String,
    pub volume_id: VolumeId,
}

/// The flight fields of an imported row, a candidate, or the confirmed
/// flight. Blank fields are `None`.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FlightFields {
    pub registration: Option<String>,
    pub flight_number: Option<String>,
    pub callsign: Option<String>,
    pub airline: Option<String>,
    pub aircraft_type: Option<String>,
    pub origin_icao: Option<String>,
    pub destination_icao: Option<String>,
    pub event: Option<String>,
    pub event_time_utc: Option<String>,
}

impl FlightFields {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

/// One photo's flight match, as kept.
#[derive(Debug, Clone, PartialEq)]
pub struct FlightMatch {
    pub asset_id: AssetId,
    /// `confirmed`, `likely`, `candidate` or `none`.
    pub match_status: String,
    pub fields: FlightFields,
    pub camera_offset_applied_minutes: Option<f64>,
    pub confidence: Option<f64>,
    pub candidates_json: Option<String>,
    pub notes: Option<String>,
    pub row_hash: [u8; 32],
    pub conflict: Option<String>,
    /// `pending`, `accepted` or `rejected`.
    pub review: String,
    pub accepted_index: Option<u32>,
    /// Empty until confirmed.
    pub confirmed: FlightFields,
    pub keywords_added: bool,
    pub import_id: i64,
    pub imported_ms: i64,
    pub reviewed_ms: Option<i64>,
}

/// A kept match with what the review list shows of its photo.
#[derive(Debug, Clone, PartialEq)]
pub struct FlightMatchListed {
    pub m: FlightMatch,
    pub primary_name: Option<String>,
    pub capture_ts_ms: Option<i64>,
    pub capture_utc_offset_min: Option<i64>,
}

/// Which matches the review lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatchFilter {
    /// Statuses to show (empty: all).
    pub statuses: Vec<String>,
    /// Reviews to show (empty: all).
    pub reviews: Vec<String>,
    /// Only those with a conflict.
    pub conflicts_only: bool,
}

/// Counts of kept matches, by status and review.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatchCounts {
    pub by_status: Vec<(String, u64)>,
    pub by_review: Vec<(String, u64)>,
    pub conflicts: u64,
}

const MATCH_COLS: &str = "fm.asset_id, fm.match_status, fm.registration, fm.flight_number,
    fm.callsign, fm.airline, fm.aircraft_type, fm.origin_icao, fm.destination_icao, fm.event,
    fm.event_time_utc, fm.camera_offset_applied_minutes, fm.confidence, fm.candidates_json,
    fm.notes, fm.row_hash, fm.conflict, fm.review, fm.accepted_index,
    fm.confirmed_registration, fm.confirmed_flight_number, fm.confirmed_callsign,
    fm.confirmed_airline, fm.confirmed_aircraft_type, fm.confirmed_origin_icao,
    fm.confirmed_destination_icao, fm.confirmed_event, fm.confirmed_event_time_utc,
    fm.keywords_added, fm.import_id, fm.imported_ms, fm.reviewed_ms";

fn match_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<FlightMatch> {
    let hash: Vec<u8> = r.get(15)?;
    let row_hash: [u8; 32] = hash.as_slice().try_into().map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            15,
            rusqlite::types::Type::Blob,
            "row_hash is not 32 bytes".into(),
        )
    })?;
    let accepted: Option<i64> = r.get(18)?;
    Ok(FlightMatch {
        asset_id: r.get(0)?,
        match_status: r.get(1)?,
        fields: FlightFields {
            registration: r.get(2)?,
            flight_number: r.get(3)?,
            callsign: r.get(4)?,
            airline: r.get(5)?,
            aircraft_type: r.get(6)?,
            origin_icao: r.get(7)?,
            destination_icao: r.get(8)?,
            event: r.get(9)?,
            event_time_utc: r.get(10)?,
        },
        camera_offset_applied_minutes: r.get(11)?,
        confidence: r.get(12)?,
        candidates_json: r.get(13)?,
        notes: r.get(14)?,
        row_hash,
        conflict: r.get(16)?,
        review: r.get(17)?,
        accepted_index: accepted.and_then(|i| u32::try_from(i).ok()),
        confirmed: FlightFields {
            registration: r.get(19)?,
            flight_number: r.get(20)?,
            callsign: r.get(21)?,
            airline: r.get(22)?,
            aircraft_type: r.get(23)?,
            origin_icao: r.get(24)?,
            destination_icao: r.get(25)?,
            event: r.get(26)?,
            event_time_utc: r.get(27)?,
        },
        keywords_added: r.get::<_, i64>(28)? != 0,
        import_id: r.get(29)?,
        imported_ms: r.get(30)?,
        reviewed_ms: r.get(31)?,
    })
}

impl<M> FlightMatchRepo<'_, M> {
    /// The photos to export: photos (not videos) captured on or after
    /// `since` (the catalog's local date, `2010-01-01`) or with no capture
    /// time; edited JPGs that took their RAW's metadata are left out (the
    /// RAW stands for them). With `aviation_only`, only aircraft photos
    /// (the Airplane tag or one below it, or an `Aircraft|…|…` keyword).
    /// Oldest first; undated last.
    pub fn export_assets(
        &self,
        since: &str,
        aviation_only: bool,
    ) -> Result<Vec<ExportAsset>, CatalogError> {
        let aviation = if aviation_only {
            format!(
                "AND a.id IN (SELECT asset_id FROM asset_tags WHERE tag_id IN ({}))",
                aircraft_tag_ids_sql()
            )
        } else {
            String::new()
        };
        let sql = format!(
            "SELECT a.id, a.primary_name, a.capture_ts_ms, a.capture_utc_offset_min,
                    a.capture_shift_s, a.camera_make, a.camera_model, a.lens_model,
                    a.gps_lat, a.gps_lon, a.comment
               FROM assets a
              WHERE a.media_kind = 'photo'
                AND (a.capture_local_date >= ?1 OR a.capture_ts_ms IS NULL)
                AND a.id NOT IN (SELECT asset_id FROM asset_derivations)
                {aviation}
              ORDER BY a.capture_ts_ms IS NULL, a.capture_ts_ms, a.primary_name"
        );
        let mut st = self.conn.prepare(&sql)?;
        let rows = st.query_map([since], |r| {
            Ok(ExportAsset {
                id: r.get(0)?,
                primary_name: r.get(1)?,
                capture_ts_ms: r.get(2)?,
                capture_utc_offset_min: r.get(3)?,
                capture_shift_s: r.get(4)?,
                camera_make: r.get(5)?,
                camera_model: r.get(6)?,
                lens_model: r.get(7)?,
                gps_lat: r.get(8)?,
                gps_lon: r.get(9)?,
                comment: r.get(10)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Each photo's name and time, oldest first; undated last.
    pub fn photos_named(&self) -> Result<Vec<NamedPhoto>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT id, primary_name, capture_ts_ms, capture_utc_offset_min
               FROM assets WHERE media_kind = 'photo'
              ORDER BY capture_ts_ms IS NULL, capture_ts_ms, primary_name",
        )?;
        let rows = st.query_map([], |r| {
            Ok(NamedPhoto {
                id: r.get(0)?,
                primary_name: r.get(1)?,
                capture_ts_ms: r.get(2)?,
                capture_utc_offset_min: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The user's `Aircraft|<kind>|<value>` keywords of every item, by kind.
    pub fn aircraft_values(
        &self,
    ) -> Result<HashMap<AssetId, HashMap<String, Vec<String>>>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT x.asset_id, k.name, t.name
               FROM tags r
               JOIN tags k ON k.parent_id = r.id
               JOIN tags t ON t.parent_id = k.id
               JOIN asset_tags x ON x.tag_id = t.id
              WHERE r.parent_id IS NULL AND r.name = ?1 AND x.source = 'user'
              ORDER BY t.name",
        )?;
        let mut rows = st.query([crate::ai::aircraft::scan::TAG_PARENT])?;
        let mut out: HashMap<AssetId, HashMap<String, Vec<String>>> = HashMap::new();
        while let Some(r) = rows.next()? {
            out.entry(r.get(0)?)
                .or_default()
                .entry(r.get(1)?)
                .or_default()
                .push(r.get(2)?);
        }
        Ok(out)
    }

    /// A photo's original and RAW companion files, on every volume that
    /// holds them (originals first).
    pub fn export_files(&self, asset: AssetId) -> Result<Vec<ExportFile>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT role, file_name, rel_path, volume_id FROM files
              WHERE asset_id = ?1 AND role IN ('original', 'raw_pair')
              ORDER BY role = 'raw_pair', rel_path",
        )?;
        let rows = st.query_map([asset], |r| {
            Ok(ExportFile {
                role: r.get(0)?,
                file_name: r.get(1)?,
                rel_path: r.get(2)?,
                volume_id: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The Read aircraft results the user accepted: each photo and what
    /// was read (JSON).
    pub fn accepted_reads(&self) -> Result<HashMap<AssetId, String>, CatalogError> {
        let mut st = self
            .conn
            .prepare("SELECT asset_id, candidates FROM aircraft_reads WHERE review = 'accepted'")?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Which of `ids` are photos in the catalog.
    pub fn known_assets(&self, ids: &[AssetId]) -> Result<HashSet<AssetId>, CatalogError> {
        let mut st = self
            .conn
            .prepare_cached("SELECT 1 FROM assets WHERE id = ?1")?;
        let mut out = HashSet::new();
        for id in ids {
            if st.exists([id])? {
                out.insert(*id);
            }
        }
        Ok(out)
    }

    /// A photo's file name as the catalog shows it.
    pub fn primary_name(&self, asset: AssetId) -> Result<Option<String>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT primary_name FROM assets WHERE id = ?1",
                [asset],
                |r| r.get(0),
            )
            .optional()?
            .flatten())
    }

    /// One photo's kept match.
    pub fn get(&self, asset: AssetId) -> Result<Option<FlightMatch>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {MATCH_COLS} FROM flight_matches fm WHERE fm.asset_id = ?1"),
                [asset],
                match_row,
            )
            .optional()?)
    }

    /// The kept matches `filter` lets through, oldest photo first.
    pub fn list(&self, filter: &MatchFilter) -> Result<Vec<FlightMatchListed>, CatalogError> {
        let mut where_: Vec<String> = Vec::new();
        let mut args: Vec<String> = Vec::new();
        let mut in_list = |col: &str, vals: &[String], where_: &mut Vec<String>| {
            if vals.is_empty() {
                return;
            }
            let marks: Vec<String> = vals
                .iter()
                .map(|v| {
                    args.push(v.clone());
                    format!("?{}", args.len())
                })
                .collect();
            where_.push(format!("{col} IN ({})", marks.join(", ")));
        };
        in_list("fm.match_status", &filter.statuses, &mut where_);
        in_list("fm.review", &filter.reviews, &mut where_);
        if filter.conflicts_only {
            where_.push("fm.conflict IS NOT NULL".into());
        }
        let cond = if where_.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_.join(" AND "))
        };
        let sql = format!(
            "SELECT {MATCH_COLS}, a.primary_name, a.capture_ts_ms, a.capture_utc_offset_min
               FROM flight_matches fm JOIN assets a ON a.id = fm.asset_id
               {cond}
              ORDER BY a.capture_ts_ms IS NULL, a.capture_ts_ms, a.primary_name"
        );
        let mut st = self.conn.prepare(&sql)?;
        let rows = st.query_map(rusqlite::params_from_iter(args.iter()), |r| {
            Ok(FlightMatchListed {
                m: match_row(r)?,
                primary_name: r.get(32)?,
                capture_ts_ms: r.get(33)?,
                capture_utc_offset_min: r.get(34)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// How many matches are kept, by status and review, and how many
    /// conflict.
    pub fn counts(&self) -> Result<MatchCounts, CatalogError> {
        let group = |col: &str| -> Result<Vec<(String, u64)>, CatalogError> {
            let mut st = self.conn.prepare(&format!(
                "SELECT {col}, count(*) FROM flight_matches GROUP BY {col} ORDER BY {col}"
            ))?;
            let rows = st.query_map([], |r| Ok((r.get(0)?, super::u64_col(r, 1)?)))?;
            Ok(rows.collect::<Result<_, _>>()?)
        };
        let conflicts: i64 = self.conn.query_row(
            "SELECT count(*) FROM flight_matches WHERE conflict IS NOT NULL",
            [],
            |r| r.get(0),
        )?;
        Ok(MatchCounts {
            by_status: group("match_status")?,
            by_review: group("review")?,
            conflicts: super::to_u64(conflicts, "conflicts")?,
        })
    }
}

impl FlightMatchRepo<'_, Rw> {
    /// Record an import; returns its id.
    pub fn add_import(
        &self,
        file_name: &str,
        file_blake3: &[u8; 32],
        rows: u64,
        applied: u64,
        backup_path: Option<&str>,
        made_ms: i64,
    ) -> Result<i64, CatalogError> {
        self.conn.execute(
            "INSERT INTO flight_match_imports
               (file_name, file_blake3, rows, applied, backup_path, made_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                file_name,
                file_blake3.as_slice(),
                super::to_i64(rows, "rows")?,
                super::to_i64(applied, "applied")?,
                backup_path,
                made_ms
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Write `m` in place of the photo's kept match, if any.
    pub fn put(&self, m: &FlightMatch) -> Result<(), CatalogError> {
        let f = &m.fields;
        let c = &m.confirmed;
        self.conn.execute(
            "INSERT OR REPLACE INTO flight_matches (
               asset_id, match_status, registration, flight_number, callsign, airline,
               aircraft_type, origin_icao, destination_icao, event, event_time_utc,
               camera_offset_applied_minutes, confidence, candidates_json, notes, row_hash,
               conflict, review, accepted_index,
               confirmed_registration, confirmed_flight_number, confirmed_callsign,
               confirmed_airline, confirmed_aircraft_type, confirmed_origin_icao,
               confirmed_destination_icao, confirmed_event, confirmed_event_time_utc,
               keywords_added, import_id, imported_ms, reviewed_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16,
                     ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30,
                     ?31, ?32)",
            params![
                m.asset_id,
                m.match_status,
                f.registration,
                f.flight_number,
                f.callsign,
                f.airline,
                f.aircraft_type,
                f.origin_icao,
                f.destination_icao,
                f.event,
                f.event_time_utc,
                m.camera_offset_applied_minutes,
                m.confidence,
                m.candidates_json,
                m.notes,
                m.row_hash.as_slice(),
                m.conflict,
                m.review,
                m.accepted_index.map(i64::from),
                c.registration,
                c.flight_number,
                c.callsign,
                c.airline,
                c.aircraft_type,
                c.origin_icao,
                c.destination_icao,
                c.event,
                c.event_time_utc,
                i64::from(m.keywords_added),
                m.import_id,
                m.imported_ms,
                m.reviewed_ms,
            ],
        )?;
        Ok(())
    }

    /// The same row imported again: only which import last gave it changes.
    pub fn touch(&self, asset: AssetId, import_id: i64, at_ms: i64) -> Result<(), CatalogError> {
        self.conn.execute(
            "UPDATE flight_matches SET import_id = ?2, imported_ms = ?3 WHERE asset_id = ?1",
            params![asset, import_id, at_ms],
        )?;
        Ok(())
    }
}
