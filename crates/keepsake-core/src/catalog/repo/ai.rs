use rusqlite::{params, OptionalExtension};

use super::define_repo;
use crate::catalog::error::CatalogError;
use crate::catalog::{AiAnalysis, AssetId, DuplicateChoice, MediaKind, Rw, TagPath};

/// SQL: an aircraft read with no mark (its `candidates` list no
/// registration, airline or type, it looks like no type, and no AI was
/// asked to read it: ADR-060). It may still hold a fin.
const NO_MARK: &str = "looks_like IS NULL
    AND ifnull(json_array_length(candidates, '$.registrations'), 0) = 0
    AND ifnull(json_array_length(candidates, '$.airlines'), 0) = 0
    AND ifnull(json_array_length(candidates, '$.types'), 0) = 0
    AND json_type(candidates, '$.cloud') IS NULL";

/// SQL: an aircraft read that found nothing at all: no mark and no fin. A
/// fin alone is not nothing: the fin table may give its registration
/// (ADR-052), which only `ai::aircraft::scan::dismiss_empty` can tell.
pub(crate) const EMPTY_READ: &str = "looks_like IS NULL
    AND ifnull(json_array_length(candidates, '$.registrations'), 0) = 0
    AND ifnull(json_array_length(candidates, '$.airlines'), 0) = 0
    AND ifnull(json_array_length(candidates, '$.types'), 0) = 0
    AND ifnull(json_array_length(candidates, '$.fins'), 0) = 0
    AND json_type(candidates, '$.cloud') IS NULL";

define_repo!(
    /// On-device AI results and the user's decisions about them (ADR-035).
    Ai
);

/// One aircraft of a national register (ADR-045).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RegisterRow {
    /// `C-FJZS`, `N492AS`.
    pub registration: String,
    /// `tc` or `faa`.
    pub source: String,
    pub maker: Option<String>,
    pub model: Option<String>,
    /// As Keepsake names it (`Boeing 777-300ER`).
    pub aircraft_type: Option<String>,
    pub serial: Option<String>,
    /// `2016` or `2016-03-05`.
    pub built: Option<String>,
    /// Hex, upper case.
    pub mode_s: Option<String>,
    /// The owner when a company, and the airline it is.
    pub owner: Option<String>,
    pub airline: Option<String>,
    pub current: bool,
}

/// When a register was last downloaded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterSource {
    pub source: String,
    /// The file's date as the server gave it (`Last-Modified`).
    pub file_modified: Option<String>,
    pub imported_ms: i64,
    pub rows: i64,
}

const REGISTER_COLS: &str = "registration, source, maker, model, aircraft_type, serial, built,
    mode_s, owner, airline, current";

fn register_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<RegisterRow> {
    Ok(RegisterRow {
        registration: r.get(0)?,
        source: r.get(1)?,
        maker: r.get(2)?,
        model: r.get(3)?,
        aircraft_type: r.get(4)?,
        serial: r.get(5)?,
        built: r.get(6)?,
        mode_s: r.get(7)?,
        owner: r.get(8)?,
        airline: r.get(9)?,
        current: r.get::<_, i64>(10)? != 0,
    })
}

/// One analysed asset of a day, for finding duplicates.
#[derive(Debug, Clone, PartialEq)]
pub struct DayItem {
    pub analysis: AiAnalysis,
    pub media_kind: MediaKind,
    /// Capture time (UTC ms), if known.
    pub capture_ms: Option<i64>,
    pub rating: i64,
    /// The registrations of the aircraft in it (keywords).
    pub registrations: Vec<String>,
    pub choice: Option<DuplicateChoice>,
}

/// One asset of a date range, for "Find duplicates" and "Tag photos".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RangeItem {
    pub id: AssetId,
    /// It has a RAW file (only those are compared for duplicates).
    pub raw: bool,
    /// Analysed with the current model.
    pub analysed: bool,
    /// The tag list version its AI tags came from (0: not tagged).
    pub tag_list: u32,
}

/// How far the analysis has got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct AiCounts {
    /// Assets analysed with the current model.
    pub analysed: u64,
    /// All assets.
    pub assets: u64,
    /// `ai.analyze` jobs still to run (queued or running).
    pub pending: u64,
    /// `ai.analyze` jobs that failed for good.
    pub failed: u64,
}

/// Which registration an airline's fin (fleet number) stood for (ADR-052).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinRow {
    /// As Keepsake names it (`Air Canada`).
    pub airline: String,
    /// `147`.
    pub fin: String,
    pub registration: String,
    /// When it was so: photo times, or an imported file's dates (`None`:
    /// open).
    pub first_ms: Option<i64>,
    pub last_ms: Option<i64>,
    /// `learned` or `imported`.
    pub source: String,
    /// Photos accepted that taught it (0 for imported).
    pub seen: i64,
}

const FIN_COLS: &str = "airline, fin, registration, first_ms, last_ms, source, seen";

fn fin_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<FinRow> {
    Ok(FinRow {
        airline: r.get(0)?,
        fin: r.get(1)?,
        registration: r.get(2)?,
        first_ms: r.get(3)?,
        last_ms: r.get(4)?,
        source: r.get(5)?,
        seen: r.get(6)?,
    })
}

/// What Read aircraft found in a photo, kept for review (ADR-041).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AircraftReadRow {
    pub asset_id: AssetId,
    /// JSON written by `ai::aircraft::marks::Candidates`.
    pub candidates: String,
    pub looks_like: Option<String>,
    pub full_size: bool,
    pub made_ms: i64,
    /// `waiting`, `accepted` or `dismissed`.
    pub review: String,
    pub reviewed_ms: Option<i64>,
}

fn aircraft_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<AircraftReadRow> {
    Ok(AircraftReadRow {
        asset_id: r.get(0)?,
        candidates: r.get(1)?,
        looks_like: r.get(2)?,
        full_size: r.get::<_, i64>(3)? != 0,
        made_ms: r.get(4)?,
        review: r.get(5)?,
        reviewed_ms: r.get(6)?,
    })
}

const AIRCRAFT_COLS: &str =
    "asset_id, candidates, looks_like, full_size, made_ms, review, reviewed_ms";

/// A photo's stored edit suggestions (ADR-042): JSON kept by
/// `ai::suggest`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditAdviceRow {
    /// What was measured.
    pub measures: String,
    pub made_ms: i64,
    /// What an AI advised, once asked.
    pub ai: Option<String>,
}

fn i8_blob(v: &[i8]) -> Vec<u8> {
    v.iter().map(|b| b.to_ne_bytes()[0]).collect()
}

/// A photo's camera and image embedding (see [`Ai::each_photo`]).
#[derive(Debug, Clone, PartialEq)]
pub struct PhotoAnalysis {
    pub id: AssetId,
    pub camera: Option<String>,
    pub embedding: Option<(Vec<i8>, f32)>,
}

fn blob_i8(v: Vec<u8>) -> Vec<i8> {
    v.into_iter().map(|b| i8::from_ne_bytes([b])).collect()
}

fn analysis_row(r: &rusqlite::Row<'_>, at: usize) -> rusqlite::Result<AiAnalysis> {
    let dhash: i64 = r.get(at + 4)?;
    let scale: f64 = r.get(at + 3)?;
    Ok(AiAnalysis {
        asset_id: r.get(at)?,
        model: r.get(at + 1)?,
        embedding: blob_i8(r.get(at + 2)?),
        emb_scale: scale as f32,
        dhash: u64::from_ne_bytes(dhash.to_ne_bytes()),
        made_ms: r.get(at + 5)?,
        tag_list: r.get(at + 6)?,
    })
}

const ANALYSIS_COLS: &str =
    "x.asset_id, x.model, x.embedding, x.emb_scale, x.dhash, x.made_ms, x.tag_list";

impl<M> Ai<'_, M> {
    /// Every fin kept (ADR-052): by airline, then fin in number order.
    pub fn fins_all(&self) -> Result<Vec<FinRow>, CatalogError> {
        let mut st = self.conn.prepare_cached(&format!(
            "SELECT {FIN_COLS} FROM aircraft_fins
              ORDER BY airline, CAST(fin AS INTEGER), fin, registration, source"
        ))?;
        let rows = st.query_map([], fin_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// What `airline`'s `fin` stood for, every registration kept.
    pub fn fins_for(&self, airline: &str, fin: &str) -> Result<Vec<FinRow>, CatalogError> {
        let mut st = self.conn.prepare_cached(&format!(
            "SELECT {FIN_COLS} FROM aircraft_fins WHERE airline = ?1 AND fin = ?2
              ORDER BY registration, source"
        ))?;
        let rows = st.query_map(params![airline, fin], fin_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// What `fin` stood for at every airline (a fin read with no airline
    /// read beside it, ADR-052 addition).
    pub fn fins_any_airline(&self, fin: &str) -> Result<Vec<FinRow>, CatalogError> {
        let mut st = self.conn.prepare_cached(&format!(
            "SELECT {FIN_COLS} FROM aircraft_fins WHERE fin = ?1
              ORDER BY airline, registration, source"
        ))?;
        let rows = st.query_map(params![fin], fin_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// When `asset` was taken, if known.
    pub fn taken_ms(&self, asset: AssetId) -> Result<Option<i64>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT capture_ts_ms FROM assets WHERE id = ?1",
                [asset],
                |r| r.get(0),
            )
            .optional()?
            .flatten())
    }

    /// The register's entry for `registration`, if any (ADR-045).
    pub fn register_get(&self, registration: &str) -> Result<Option<RegisterRow>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {REGISTER_COLS} FROM aircraft_register WHERE registration = ?1"),
                [registration],
                register_row,
            )
            .optional()?)
    }

    /// The registrations matching `pattern` (SQL `LIKE`: `C-FJ_S`), at most
    /// `limit`.
    pub fn register_like(&self, pattern: &str, limit: i64) -> Result<Vec<String>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT registration FROM aircraft_register WHERE registration LIKE ?1 LIMIT ?2",
        )?;
        let rows = st.query_map(params![pattern, limit], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The registrations registered now to `airline` (the airline the
    /// owner is) whose letters and digits end with `ending` (`ZS`: `C-FJZS`),
    /// at most `limit`.
    pub fn register_ending(
        &self,
        airline: &str,
        ending: &str,
        limit: i64,
    ) -> Result<Vec<String>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT registration FROM aircraft_register
             WHERE airline = ?1 AND current = 1
               AND REPLACE(registration, '-', '') LIKE '%' || ?2
             ORDER BY registration LIMIT ?3",
        )?;
        let rows = st.query_map(params![airline, ending, limit], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The registrations of `source` that are registered now.
    pub fn register_current(&self, source: &str) -> Result<Vec<String>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT registration FROM aircraft_register WHERE source = ?1 AND current = 1",
        )?;
        let rows = st.query_map([source], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// When each register was last downloaded.
    pub fn register_sources(&self) -> Result<Vec<RegisterSource>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT source, file_modified, imported_ms, rows FROM aircraft_register_sources
             ORDER BY source",
        )?;
        let rows = st.query_map([], |r| {
            Ok(RegisterSource {
                source: r.get(0)?,
                file_modified: r.get(1)?,
                imported_ms: r.get(2)?,
                rows: r.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Every read that kept a fin (ADR-052): photo and candidates (JSON).
    pub fn aircraft_reads_with_fins(&self) -> Result<Vec<(AssetId, String)>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT asset_id, candidates FROM aircraft_reads
              WHERE ifnull(json_array_length(candidates, '$.fins'), 0) > 0",
        )?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The reads waiting for review that found a registration: each photo
    /// and what it read (JSON), the newest read first.
    pub fn waiting_aircraft_reads(&self) -> Result<Vec<(AssetId, String)>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT asset_id, candidates FROM aircraft_reads
              WHERE review = 'waiting' AND candidates LIKE '%\"registrations\":[[%'
              ORDER BY made_ms DESC",
        )?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The photos whose read waits for review with something in it (an
    /// empty read is not counted), as the aircraft report counts them, the
    /// latest taken first (those with no date last).
    pub fn waiting_aircraft_ids(&self) -> Result<Vec<AssetId>, CatalogError> {
        let mut st = self.conn.prepare_cached(&format!(
            "SELECT r.asset_id FROM aircraft_reads r JOIN assets a ON a.id = r.asset_id
              WHERE r.review = 'waiting' AND NOT ({EMPTY_READ})
              ORDER BY a.capture_ts_ms IS NULL, a.capture_ts_ms DESC"
        ))?;
        let rows = st.query_map([], |r| r.get(0))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Every registration looked up and what was said (JSON), the longest
    /// ago first.
    pub fn aircraft_lookups(&self) -> Result<Vec<(String, String, i64)>, CatalogError> {
        let mut st = self.conn.prepare_cached(
            "SELECT registration, found, looked_ms FROM aircraft_lookups
             ORDER BY looked_ms, registration",
        )?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// When `registration` was built, and where that came from (ADR-044).
    pub fn aircraft_built(
        &self,
        registration: &str,
    ) -> Result<Option<(String, String)>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT built, source FROM aircraft_built WHERE registration = ?1",
                [registration],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?)
    }

    /// What OpenSky said `icao24` flew on `day` (`YYYY-MM-DD`, UTC; JSON),
    /// if asked (ADR-044).
    pub fn aircraft_flights(
        &self,
        icao24: &str,
        day: &str,
    ) -> Result<Option<String>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT flights FROM aircraft_flights WHERE icao24 = ?1 AND day = ?2",
                [icao24, day],
                |r| r.get(0),
            )
            .optional()?)
    }

    /// The kept Flightradar24 flights of `registration` on `day`, and when
    /// they were asked (Unix ms).
    pub fn fr24_flights(
        &self,
        registration: &str,
        day: &str,
    ) -> Result<Option<(String, i64)>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT flights, asked_ms FROM aircraft_flights_fr24
                 WHERE registration = ?1 AND day = ?2",
                [registration, day],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?)
    }

    /// Every registration's build date, as `(registration, built)`.
    pub fn aircraft_built_all(&self) -> Result<Vec<(String, String)>, CatalogError> {
        let mut st = self
            .conn
            .prepare_cached("SELECT registration, built FROM aircraft_built")?;
        let rows = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// What an online lookup said about `registration` (JSON), if asked.
    pub fn aircraft_lookup(
        &self,
        registration: &str,
    ) -> Result<Option<(String, i64)>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT found, looked_ms FROM aircraft_lookups WHERE registration = ?1",
                [registration],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?)
    }

    /// The other items taken by the same camera (make and model) and lens within
    /// `window_ms` of `asset`, as `(id, milliseconds after it)`; nearest
    /// first. None when `asset` has no capture time.
    pub fn taken_near(
        &self,
        asset: AssetId,
        window_ms: i64,
    ) -> Result<Vec<(AssetId, i64)>, CatalogError> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT o.id, o.capture_ts_ms - a.capture_ts_ms FROM assets a
               JOIN assets o ON o.capture_ts_ms BETWEEN a.capture_ts_ms - ?2
                                                    AND a.capture_ts_ms + ?2
                AND o.id <> a.id
                AND o.camera_make IS a.camera_make AND o.camera_model IS a.camera_model
                AND o.lens_model IS a.lens_model
              WHERE a.id = ?1 AND a.capture_ts_ms IS NOT NULL
              ORDER BY abs(o.capture_ts_ms - a.capture_ts_ms), o.capture_ts_ms",
        )?;
        let rows = stmt.query_map(params![asset, window_ms], |r| Ok((r.get(0)?, r.get(1)?)))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The reads of `ids` that wait for review with a fin and no mark:
    /// dismissed only when the fin table gives them no registration.
    pub fn fin_only_aircraft_reads(&self, ids: &[AssetId]) -> Result<Vec<AssetId>, CatalogError> {
        let mut st = self.conn.prepare_cached(&format!(
            "SELECT asset_id FROM aircraft_reads
              WHERE asset_id = ?1 AND review = 'waiting' AND {NO_MARK}
                AND ifnull(json_array_length(candidates, '$.fins'), 0) > 0"
        ))?;
        let mut out = Vec::new();
        for id in ids {
            if let Some(a) = st.query_row(params![id], |r| r.get(0)).optional()? {
                out.push(a);
            }
        }
        Ok(out)
    }

    /// What Read aircraft found in `asset`, if it has been read with this
    /// version.
    pub fn aircraft_read(&self, asset: AssetId) -> Result<Option<AircraftReadRow>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {AIRCRAFT_COLS} FROM aircraft_reads WHERE asset_id = ?1"),
                [asset],
                aircraft_row,
            )
            .optional()?)
    }

    /// The asset's stored edit suggestions.
    pub fn edit_advice(&self, asset: AssetId) -> Result<Option<EditAdviceRow>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT measures, made_ms, ai FROM edit_suggestions WHERE asset_id = ?1",
                [asset],
                |r| {
                    Ok(EditAdviceRow {
                        measures: r.get(0)?,
                        made_ms: r.get(1)?,
                        ai: r.get(2)?,
                    })
                },
            )
            .optional()?)
    }

    pub fn analysis(&self, asset: AssetId) -> Result<Option<AiAnalysis>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {ANALYSIS_COLS} FROM ai_analysis x WHERE x.asset_id = ?1"),
                [asset],
                |r| analysis_row(r, 0),
            )
            .optional()?)
    }

    /// Analysed assets captured on `date` (`YYYY-MM-DD`, local time) with
    /// `model`, in capture order; with `raw_only`, only those with a RAW file.
    pub fn day_items(
        &self,
        date: &str,
        model: &str,
        raw_only: bool,
    ) -> Result<Vec<DayItem>, CatalogError> {
        let mut st = self.conn.prepare(&format!(
            "SELECT {ANALYSIS_COLS}, a.media_kind, a.capture_ts_ms, a.rating,
                    (SELECT group_concat(t.name_key, '|') FROM asset_tags g
                       JOIN tags t ON t.id = g.tag_id
                       JOIN tags p ON p.id = t.parent_id AND p.name_key = 'registration'
                       JOIN tags r ON r.id = p.parent_id AND r.name_key = 'aircraft'
                      WHERE g.asset_id = a.id),
                    c.choice
               FROM assets a
               JOIN ai_analysis x ON x.asset_id = a.id
               LEFT JOIN duplicate_choices c ON c.asset_id = a.id
              WHERE a.capture_local_date = ?1 AND x.model = ?2 AND (?3 = 0 OR a.is_raw = 1)
              ORDER BY a.capture_ts_ms, a.id"
        ))?;
        let rows = st
            .query_map(params![date, model, raw_only], |r| {
                Ok(DayItem {
                    analysis: analysis_row(r, 0)?,
                    media_kind: r.get(7)?,
                    capture_ms: r.get(8)?,
                    rating: r.get(9)?,
                    registrations: r
                        .get::<_, Option<String>>(10)?
                        .map(|v| v.split('|').map(str::to_owned).collect())
                        .unwrap_or_default(),
                    choice: r.get(11)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Days (`YYYY-MM-DD`) from `from` to `to` (inclusive; `None`: no
    /// bound) with at least two assets analysed with `model` (with a RAW
    /// file, if `raw_only`), newest first.
    pub fn days_with_pairs(
        &self,
        model: &str,
        from: Option<&str>,
        to: Option<&str>,
        raw_only: bool,
    ) -> Result<Vec<String>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT a.capture_local_date
               FROM assets a JOIN ai_analysis x ON x.asset_id = a.id
              WHERE a.capture_local_date IS NOT NULL AND x.model = ?1
                AND a.capture_local_date >= ifnull(?2, '')
                AND a.capture_local_date <= ifnull(?3, '9999')
                AND (?4 = 0 OR a.is_raw = 1)
              GROUP BY a.capture_local_date HAVING count(*) >= 2
              ORDER BY a.capture_local_date DESC",
        )?;
        let rows = st
            .query_map(params![model, from, to, raw_only], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Assets captured from `from` to `to` (`YYYY-MM-DD`, local,
    /// inclusive), newest first.
    pub fn in_dates(
        &self,
        from: &str,
        to: &str,
        model: &str,
    ) -> Result<Vec<RangeItem>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT a.id, a.is_raw, x.tag_list
               FROM assets a
               LEFT JOIN ai_analysis x ON x.asset_id = a.id AND x.model = ?3
              WHERE a.capture_local_date BETWEEN ?1 AND ?2
              ORDER BY a.capture_ts_ms DESC, a.id",
        )?;
        let rows = st
            .query_map(params![from, to, model], |r| {
                let list: Option<u32> = r.get(2)?;
                Ok(RangeItem {
                    id: r.get(0)?,
                    raw: r.get(1)?,
                    analysed: list.is_some(),
                    tag_list: list.unwrap_or(0),
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Assets matching `q` (a date range, a folder, …), newest first.
    pub fn matching(
        &self,
        q: &crate::catalog::SearchQuery,
        model: &str,
    ) -> Result<Vec<RangeItem>, CatalogError> {
        let mut f = super::search::filter_sql_in(q)?;
        if f.empty {
            return Ok(Vec::new());
        }
        let sql = format!(
            "SELECT a.id, a.is_raw, x.tag_list
               FROM assets a
               LEFT JOIN ai_analysis x ON x.asset_id = a.id AND x.model = ?{}{}
              ORDER BY a.capture_ts_ms DESC, a.id",
            f.joins,
            f.where_sql()
        );
        f.args.insert(0, Box::new(model.to_owned()));
        let mut st = self.conn.prepare(&sql)?;
        let rows = st
            .query_map(rusqlite::params_from_iter(f.args.iter()), |r| {
                let list: Option<u32> = r.get(2)?;
                Ok(RangeItem {
                    id: r.get(0)?,
                    raw: r.get(1)?,
                    analysed: list.is_some(),
                    tag_list: list.unwrap_or(0),
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// The file name an asset is shown by.
    pub fn photo_name(&self, asset: AssetId) -> Result<Option<String>, CatalogError> {
        Ok(self
            .conn
            .prepare_cached("SELECT primary_name FROM assets WHERE id = ?1")?
            .query_row([asset], |r| r.get(0))
            .optional()?
            .flatten())
    }

    /// Every photo, newest first, with its analysis by `model` if it has
    /// one, given to `each` in turn (they are not kept: a big library's
    /// analyses are some 100 MB).
    pub fn each_photo(
        &self,
        model: &str,
        mut each: impl FnMut(PhotoAnalysis),
    ) -> Result<(), CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT a.id, a.camera_model, x.embedding, x.emb_scale
               FROM assets a
               LEFT JOIN ai_analysis x ON x.asset_id = a.id AND x.model = ?1
              WHERE a.media_kind = 'photo'
              ORDER BY a.capture_ts_ms DESC, a.id",
        )?;
        let mut rows = st.query([model])?;
        while let Some(r) = rows.next()? {
            let e: Option<Vec<u8>> = r.get(2)?;
            let scale: Option<f64> = r.get(3)?;
            each(PhotoAnalysis {
                id: r.get(0)?,
                camera: r.get(1)?,
                embedding: e.zip(scale).map(|(e, s)| (blob_i8(e), s as f32)),
            });
        }
        Ok(())
    }

    /// The photos with no date, by file name, with their analysis by
    /// `model` if they have one.
    pub fn undated_photos(
        &self,
        model: &str,
    ) -> Result<Vec<(PhotoAnalysis, Option<String>)>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT a.id, a.camera_model, x.embedding, x.emb_scale, a.primary_name
               FROM assets a
               LEFT JOIN ai_analysis x ON x.asset_id = a.id AND x.model = ?1
              WHERE a.media_kind = 'photo' AND a.capture_ts_ms IS NULL
              ORDER BY a.primary_name, a.id",
        )?;
        let v = st
            .query_map([model], |r| {
                let e: Option<Vec<u8>> = r.get(2)?;
                let scale: Option<f64> = r.get(3)?;
                Ok((
                    PhotoAnalysis {
                        id: r.get(0)?,
                        camera: r.get(1)?,
                        embedding: e.zip(scale).map(|(e, s)| (blob_i8(e), s as f32)),
                    },
                    r.get(4)?,
                ))
            })?
            .collect::<Result<_, _>>()?;
        Ok(v)
    }

    /// Assets not yet analysed with `model`.
    pub fn without_analysis(&self, model: &str) -> Result<Vec<AssetId>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT a.id FROM assets a
              WHERE NOT EXISTS (SELECT 1 FROM ai_analysis x
                                 WHERE x.asset_id = a.id AND x.model = ?1)
              ORDER BY a.capture_ts_ms DESC, a.id",
        )?;
        let rows = st
            .query_map([model], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Assets analysed with `model` and tagged from it.
    pub fn analysed(&self, model: &str) -> Result<Vec<AssetId>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT asset_id FROM ai_analysis WHERE model = ?1 AND tag_list > 0 ORDER BY asset_id",
        )?;
        let rows = st
            .query_map([model], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    pub fn counts(&self, model: &str, job_kind: &str) -> Result<AiCounts, CatalogError> {
        let analysed: i64 = self.conn.query_row(
            "SELECT count(*) FROM ai_analysis WHERE model = ?1",
            [model],
            |r| r.get(0),
        )?;
        let assets: i64 = self
            .conn
            .query_row("SELECT count(*) FROM assets", [], |r| r.get(0))?;
        let (pending, failed): (i64, i64) = self.conn.query_row(
            "SELECT coalesce(sum(state IN ('queued','running')), 0),
                    coalesce(sum(state = 'failed'), 0)
               FROM jobs WHERE kind = ?1",
            [job_kind],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok(AiCounts {
            analysed: super::to_u64(analysed, "count")?,
            assets: super::to_u64(assets, "count")?,
            pending: super::to_u64(pending, "count")?,
            failed: super::to_u64(failed, "count")?,
        })
    }

    /// The keywords each AI gave an asset with Tag with AI, as (provider
    /// id, keyword), sorted by provider then keyword (ADR-039).
    pub fn tag_sources(&self, asset: AssetId) -> Result<Vec<(String, TagPath)>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT provider, tag_path FROM ai_tag_sources WHERE asset_id = ?1
              ORDER BY provider, tag_path",
        )?;
        let raw: Vec<(String, String)> = st
            .query_map([asset], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<_, _>>()?;
        raw.into_iter()
            .map(|(p, t)| TagPath::parse_lightroom(&t).map(|t| (p, t)))
            .collect()
    }

    /// AI tags the user removed from an asset, sorted.
    pub fn rejections(&self, asset: AssetId) -> Result<Vec<TagPath>, CatalogError> {
        let mut st = self.conn.prepare(
            "SELECT tag_path FROM ai_tag_rejections WHERE asset_id = ?1 ORDER BY tag_path",
        )?;
        let raw: Vec<String> = st
            .query_map([asset], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        raw.iter().map(|p| TagPath::parse_lightroom(p)).collect()
    }

    pub fn choice(&self, asset: AssetId) -> Result<Option<DuplicateChoice>, CatalogError> {
        Ok(self
            .conn
            .query_row(
                "SELECT choice FROM duplicate_choices WHERE asset_id = ?1",
                [asset],
                |r| r.get(0),
            )
            .optional()?)
    }
}

impl Ai<'_, Rw> {
    /// A photo accepted with `airline`, its `fin` and `registration` read
    /// (ADR-052), taken at `at_ms`: kept, or its dates stretched to it.
    /// `counted`: one more photo taught it (not when the library is gone
    /// over again).
    pub fn learn_fin(
        &self,
        airline: &str,
        fin: &str,
        registration: &str,
        at_ms: Option<i64>,
        counted: bool,
        now_ms: i64,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO aircraft_fins
               (airline, fin, registration, first_ms, last_ms, source, seen, made_ms)
             VALUES (?1, ?2, ?3, ?4, ?4, 'learned', 1, ?5)
             ON CONFLICT(airline, fin, registration, source) DO UPDATE SET
               first_ms = CASE WHEN excluded.first_ms IS NULL THEN first_ms
                               WHEN first_ms IS NULL THEN excluded.first_ms
                               ELSE min(first_ms, excluded.first_ms) END,
               last_ms = CASE WHEN excluded.last_ms IS NULL THEN last_ms
                              WHEN last_ms IS NULL THEN excluded.last_ms
                              ELSE max(last_ms, excluded.last_ms) END,
               seen = seen + ?6,
               made_ms = excluded.made_ms",
            params![
                airline,
                fin,
                registration,
                at_ms,
                now_ms,
                i64::from(counted)
            ],
        )?;
        Ok(())
    }

    /// An imported row: added, or its dates replaced. True when new.
    pub fn import_fin(&self, row: &FinRow, now_ms: i64) -> Result<bool, CatalogError> {
        let had: bool = self.conn.query_row(
            "SELECT count(*) > 0 FROM aircraft_fins
              WHERE airline = ?1 AND fin = ?2 AND registration = ?3 AND source = 'imported'",
            params![row.airline, row.fin, row.registration],
            |r| r.get(0),
        )?;
        self.conn.execute(
            "INSERT INTO aircraft_fins
               (airline, fin, registration, first_ms, last_ms, source, seen, made_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, 'imported', 0, ?6)
             ON CONFLICT(airline, fin, registration, source) DO UPDATE SET
               first_ms = excluded.first_ms, last_ms = excluded.last_ms,
               made_ms = excluded.made_ms",
            params![
                row.airline,
                row.fin,
                row.registration,
                row.first_ms,
                row.last_ms,
                now_ms
            ],
        )?;
        Ok(!had)
    }

    /// Delete one fin row. True when there was one.
    pub fn forget_fin(
        &self,
        airline: &str,
        fin: &str,
        registration: &str,
        source: &str,
    ) -> Result<bool, CatalogError> {
        Ok(self.conn.execute(
            "DELETE FROM aircraft_fins
              WHERE airline = ?1 AND fin = ?2 AND registration = ?3 AND source = ?4",
            params![airline, fin, registration, source],
        )? > 0)
    }

    /// Replace `source`'s register with `rows` (ADR-045).
    pub fn register_replace(
        &self,
        source: &str,
        rows: &[RegisterRow],
        file_modified: Option<&str>,
        now_ms: i64,
    ) -> Result<(), CatalogError> {
        self.conn
            .execute("DELETE FROM aircraft_register WHERE source = ?1", [source])?;
        {
            let mut st = self.conn.prepare_cached(&format!(
                "INSERT OR REPLACE INTO aircraft_register ({REGISTER_COLS})
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)"
            ))?;
            for r in rows {
                st.execute(params![
                    r.registration,
                    source,
                    r.maker,
                    r.model,
                    r.aircraft_type,
                    r.serial,
                    r.built,
                    r.mode_s,
                    r.owner,
                    r.airline,
                    i64::from(r.current),
                ])?;
            }
        }
        self.conn.execute(
            "INSERT INTO aircraft_register_sources (source, file_modified, imported_ms, rows)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(source) DO UPDATE SET file_modified = excluded.file_modified,
               imported_ms = excluded.imported_ms, rows = excluded.rows",
            params![source, file_modified, now_ms, rows.len() as i64],
        )?;
        Ok(())
    }

    /// Delete `source`'s register.
    pub fn register_remove(&self, source: &str) -> Result<(), CatalogError> {
        self.conn
            .execute("DELETE FROM aircraft_register WHERE source = ?1", [source])?;
        self.conn.execute(
            "DELETE FROM aircraft_register_sources WHERE source = ?1",
            [source],
        )?;
        Ok(())
    }

    /// Keep when `registration` was built. One the user typed is kept over
    /// one from OpenSky (`source` = `opensky` does not replace it).
    pub fn put_aircraft_built(
        &self,
        registration: &str,
        built: &str,
        source: &str,
        at_ms: i64,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO aircraft_built (registration, built, source, set_ms) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(registration) DO UPDATE SET built = excluded.built,
               source = excluded.source, set_ms = excluded.set_ms
             WHERE aircraft_built.source <> 'typed' OR excluded.source = 'typed'",
            params![registration, built, source, at_ms],
        )?;
        Ok(())
    }

    /// Keep what OpenSky said `icao24` flew on `day`.
    pub fn put_aircraft_flights(
        &self,
        icao24: &str,
        day: &str,
        flights: &str,
        at_ms: i64,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO aircraft_flights (icao24, day, flights, asked_ms) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(icao24, day) DO UPDATE SET flights = excluded.flights,
               asked_ms = excluded.asked_ms",
            params![icao24, day, flights, at_ms],
        )?;
        Ok(())
    }

    /// Forget when `registration` was built.
    pub fn forget_aircraft_built(&self, registration: &str) -> Result<(), CatalogError> {
        self.conn.execute(
            "DELETE FROM aircraft_built WHERE registration = ?1",
            [registration],
        )?;
        Ok(())
    }

    /// Forget the flights kept of `icao24` on `day` (Add route → Ask again).
    pub fn forget_aircraft_flights(&self, icao24: &str, day: &str) -> Result<(), CatalogError> {
        self.conn.execute(
            "DELETE FROM aircraft_flights WHERE icao24 = ?1 AND day = ?2",
            [icao24, day],
        )?;
        Ok(())
    }

    /// Keep what Flightradar24 said `registration` flew on `day`.
    pub fn put_fr24_flights(
        &self,
        registration: &str,
        day: &str,
        flights: &str,
        at_ms: i64,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO aircraft_flights_fr24 (registration, day, flights, asked_ms)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(registration, day) DO UPDATE SET flights = excluded.flights,
               asked_ms = excluded.asked_ms",
            params![registration, day, flights, at_ms],
        )?;
        Ok(())
    }

    /// Forget the Flightradar24 flights kept of `registration` on `day`.
    pub fn forget_fr24_flights(&self, registration: &str, day: &str) -> Result<(), CatalogError> {
        self.conn.execute(
            "DELETE FROM aircraft_flights_fr24 WHERE registration = ?1 AND day = ?2",
            [registration, day],
        )?;
        Ok(())
    }

    /// Delete the Flightradar24 flights asked before `before_ms`. Returns
    /// how many days were deleted.
    pub fn forget_fr24_flights_before(&self, before_ms: i64) -> Result<u64, CatalogError> {
        let n = self.conn.execute(
            "DELETE FROM aircraft_flights_fr24 WHERE asked_ms < ?1",
            [before_ms],
        )?;
        Ok(u64::try_from(n).unwrap_or(0))
    }

    /// Forget what the online lookup said about `registration`.
    pub fn forget_aircraft_lookup(&self, registration: &str) -> Result<(), CatalogError> {
        self.conn.execute(
            "DELETE FROM aircraft_lookups WHERE registration = ?1",
            [registration],
        )?;
        Ok(())
    }

    /// Keep what an online lookup said about `registration`.
    pub fn put_aircraft_lookup(
        &self,
        registration: &str,
        found: &str,
        at_ms: i64,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO aircraft_lookups (registration, found, looked_ms) VALUES (?1, ?2, ?3)
             ON CONFLICT(registration) DO UPDATE SET found = excluded.found,
               looked_ms = excluded.looked_ms",
            params![registration, found, at_ms],
        )?;
        Ok(())
    }

    /// Keep what Read aircraft found in `asset`, waiting for review (a
    /// read before is replaced). A photo accepted with the photo it was
    /// taken beside before it was read itself ([`Self::accept_aircraft_unread`])
    /// stays accepted.
    pub fn put_aircraft_read(
        &self,
        asset: AssetId,
        candidates: &str,
        looks_like: Option<&str>,
        full_size: bool,
        made_ms: i64,
    ) -> Result<(), CatalogError> {
        // A review is kept (read again for its fins) unless it was the
        // dismissal of a read that found nothing: that was not the user's.
        // Unqualified columns here are the read before.
        let keep = format!(
            "(aircraft_reads.made_ms = 0 OR (aircraft_reads.keep_review = 1
               AND NOT (aircraft_reads.review = 'dismissed' AND {EMPTY_READ})))"
        );
        self.conn.execute(
            &format!(
                "INSERT INTO aircraft_reads (asset_id, candidates, looks_like, full_size, made_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(asset_id) DO UPDATE SET candidates = excluded.candidates,
                   looks_like = excluded.looks_like, full_size = excluded.full_size,
                   made_ms = excluded.made_ms,
                   review = CASE WHEN {keep} THEN aircraft_reads.review ELSE 'waiting' END,
                   reviewed_ms = CASE WHEN {keep} THEN aircraft_reads.reviewed_ms END,
                   keep_review = 0"
            ),
            params![asset, candidates, looks_like, i64::from(full_size), made_ms],
        )?;
        Ok(())
    }

    /// Mark `asset`'s read accepted when it waits for review, or, when it
    /// has not been read yet, keep that it is accepted (an empty read made
    /// at 0) so that reading it later does not ask for its review again. A
    /// read already accepted or dismissed is left as it is. Returns whether
    /// it is now accepted by this.
    pub fn accept_aircraft_unread(
        &self,
        asset: AssetId,
        empty: &str,
        at_ms: i64,
    ) -> Result<bool, CatalogError> {
        Ok(self.conn.execute(
            "INSERT INTO aircraft_reads (asset_id, candidates, full_size, made_ms, review, reviewed_ms)
             VALUES (?1, ?2, 0, 0, 'accepted', ?3)
             ON CONFLICT(asset_id) DO UPDATE SET review = 'accepted', reviewed_ms = ?3
             WHERE aircraft_reads.review = 'waiting'",
            params![asset, empty, at_ms],
        )? > 0)
    }

    /// `keep`: `ids` are to be read again keeping their review (ADR-052):
    /// those accepted or dismissed stay so when their new read is kept.
    /// Not `keep`: their next read waits for review again (the user picked
    /// them). Returns how many changed.
    pub fn keep_aircraft_reviews(&self, ids: &[AssetId], keep: bool) -> Result<u64, CatalogError> {
        let mut n = 0;
        let mut st = self.conn.prepare_cached(if keep {
            "UPDATE aircraft_reads SET keep_review = 1
              WHERE asset_id = ?1 AND review IN ('accepted', 'dismissed') AND keep_review = 0"
        } else {
            "UPDATE aircraft_reads SET keep_review = 0 WHERE asset_id = ?1 AND keep_review = 1"
        })?;
        for id in ids {
            n += st.execute(params![id])? as u64;
        }
        Ok(n)
    }

    /// Forget that `ids` were accepted before they were read
    /// ([`Self::accept_aircraft_unread`]): read next, they wait for review
    /// like any other. Their keywords stay. Returns how many.
    pub fn forget_aircraft_accepted_unread(&self, ids: &[AssetId]) -> Result<u64, CatalogError> {
        let mut n = 0;
        let mut st = self
            .conn
            .prepare_cached("DELETE FROM aircraft_reads WHERE asset_id = ?1 AND made_ms = 0")?;
        for id in ids {
            n += st.execute(params![id])? as u64;
        }
        Ok(n)
    }

    /// Have `asset`'s read wait for review again, whatever was decided about
    /// it before (an AI was asked to read it: ADR-060). Its keywords stay.
    pub fn reopen_aircraft_read(&self, asset: AssetId) -> Result<(), CatalogError> {
        self.conn.execute(
            "UPDATE aircraft_reads SET review = 'waiting', reviewed_ms = NULL, keep_review = 0
              WHERE asset_id = ?1",
            params![asset],
        )?;
        Ok(())
    }

    /// Set aside the reads of `ids` that wait for review but found nothing
    /// at all (no registration, airline or type, and no look): there is
    /// nothing to accept, so they are dismissed. Returns how many.
    pub fn dismiss_empty_aircraft_reads(
        &self,
        ids: &[AssetId],
        at_ms: i64,
    ) -> Result<u64, CatalogError> {
        let mut n = 0;
        let mut st = self.conn.prepare_cached(&format!(
            "UPDATE aircraft_reads SET review = 'dismissed', reviewed_ms = ?2
              WHERE asset_id = ?1 AND review = 'waiting' AND {EMPTY_READ}"
        ))?;
        for id in ids {
            n += st.execute(params![id, at_ms])? as u64;
        }
        Ok(n)
    }

    /// Reads of `ids` with a fin and no mark that were dismissed as they
    /// were read (`reviewed_ms = made_ms`), before a fin counted (0.13.7):
    /// they wait for review again. Those the user dismissed stay so.
    /// Returns how many.
    pub fn restore_fin_aircraft_reads(&self, ids: &[AssetId]) -> Result<u64, CatalogError> {
        let mut n = 0;
        let mut st = self.conn.prepare_cached(&format!(
            "UPDATE aircraft_reads SET review = 'waiting', reviewed_ms = NULL
              WHERE asset_id = ?1 AND review = 'dismissed' AND reviewed_ms = made_ms
                AND {NO_MARK}
                AND ifnull(json_array_length(candidates, '$.fins'), 0) > 0"
        ))?;
        for id in ids {
            n += st.execute(params![id])? as u64;
        }
        Ok(n)
    }

    /// Mark a read accepted or dismissed. Returns whether there was one.
    pub fn set_aircraft_review(
        &self,
        asset: AssetId,
        review: &str,
        at_ms: i64,
    ) -> Result<bool, CatalogError> {
        Ok(self.conn.execute(
            "UPDATE aircraft_reads SET review = ?2, reviewed_ms = ?3 WHERE asset_id = ?1",
            params![asset, review, at_ms],
        )? > 0)
    }

    /// Store an asset's measurements; with `keep_ai` false, the AI's advice
    /// for the old ones is dropped.
    pub fn put_edit_measures(
        &self,
        asset: AssetId,
        measures: &str,
        made_ms: i64,
        keep_ai: bool,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO edit_suggestions (asset_id, measures, made_ms) VALUES (?1, ?2, ?3)
             ON CONFLICT(asset_id) DO UPDATE SET measures = excluded.measures,
               made_ms = excluded.made_ms, ai = CASE WHEN ?4 THEN ai ELSE NULL END",
            params![asset, measures, made_ms, keep_ai],
        )?;
        Ok(())
    }

    /// Store what an AI advised for an asset that has measurements.
    /// Returns whether there was a row to put it in.
    pub fn put_edit_ai(&self, asset: AssetId, ai: &str) -> Result<bool, CatalogError> {
        Ok(self.conn.execute(
            "UPDATE edit_suggestions SET ai = ?2 WHERE asset_id = ?1",
            params![asset, ai],
        )? > 0)
    }

    /// Store (or replace) an asset's analysis.
    pub fn put_analysis(&self, a: &AiAnalysis) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO ai_analysis
               (asset_id, model, embedding, emb_scale, dhash, made_ms, tagged, tag_list)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7 > 0, ?7)
             ON CONFLICT(asset_id) DO UPDATE SET model = excluded.model,
               embedding = excluded.embedding, emb_scale = excluded.emb_scale,
               dhash = excluded.dhash, made_ms = excluded.made_ms,
               tagged = excluded.tagged, tag_list = excluded.tag_list",
            params![
                a.asset_id,
                a.model,
                i8_blob(&a.embedding),
                f64::from(a.emb_scale),
                i64::from_ne_bytes(a.dhash.to_ne_bytes()),
                a.made_ms,
                a.tag_list
            ],
        )?;
        Ok(())
    }

    /// Record that an asset's AI tags now come from tag list `list`.
    pub fn set_tag_list(&self, asset: AssetId, list: u32) -> Result<(), CatalogError> {
        self.conn.execute(
            "UPDATE ai_analysis SET tagged = ?2 > 0, tag_list = ?2 WHERE asset_id = ?1",
            params![asset, list],
        )?;
        Ok(())
    }

    /// Record that `provider` gave an asset `paths` (those recorded stay).
    pub fn add_tag_sources(
        &self,
        asset: AssetId,
        provider: &str,
        paths: &[TagPath],
    ) -> Result<(), CatalogError> {
        for p in paths {
            self.conn.execute(
                "INSERT OR IGNORE INTO ai_tag_sources (asset_id, provider, tag_path)
                 VALUES (?1, ?2, ?3)",
                params![asset, provider, p.to_lightroom()],
            )?;
        }
        Ok(())
    }

    /// Replace which AI gave which keyword of an asset.
    pub fn set_tag_sources(
        &self,
        asset: AssetId,
        sources: &[(String, TagPath)],
    ) -> Result<(), CatalogError> {
        self.conn
            .execute("DELETE FROM ai_tag_sources WHERE asset_id = ?1", [asset])?;
        for (provider, p) in sources {
            self.add_tag_sources(asset, provider, std::slice::from_ref(p))?;
        }
        Ok(())
    }

    /// Forget the sources of keywords the asset no longer has (`keywords`:
    /// those it has).
    pub fn prune_tag_sources(
        &self,
        asset: AssetId,
        keywords: &[TagPath],
    ) -> Result<(), CatalogError> {
        let kept: Vec<(String, TagPath)> = self
            .tag_sources(asset)?
            .into_iter()
            .filter(|(_, p)| keywords.contains(p))
            .collect();
        self.set_tag_sources(asset, &kept)
    }

    /// Replace the AI tags the user removed from an asset.
    pub fn set_rejections(&self, asset: AssetId, paths: &[TagPath]) -> Result<(), CatalogError> {
        self.conn
            .execute("DELETE FROM ai_tag_rejections WHERE asset_id = ?1", [asset])?;
        for p in paths {
            self.conn.execute(
                "INSERT OR IGNORE INTO ai_tag_rejections (asset_id, tag_path) VALUES (?1, ?2)",
                params![asset, p.to_lightroom()],
            )?;
        }
        Ok(())
    }

    /// Record (or clear, with `None`) the user's duplicate decision.
    pub fn set_choice(
        &self,
        asset: AssetId,
        choice: Option<DuplicateChoice>,
        now_ms: i64,
    ) -> Result<(), CatalogError> {
        match choice {
            Some(c) => self.conn.execute(
                "INSERT INTO duplicate_choices (asset_id, choice, made_ms) VALUES (?1, ?2, ?3)
                 ON CONFLICT(asset_id) DO UPDATE SET choice = excluded.choice,
                   made_ms = excluded.made_ms",
                params![asset, c, now_ms],
            )?,
            None => self
                .conn
                .execute("DELETE FROM duplicate_choices WHERE asset_id = ?1", [asset])?,
        };
        Ok(())
    }
}
