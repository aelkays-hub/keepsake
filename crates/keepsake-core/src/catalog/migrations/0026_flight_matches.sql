-- Keepsake catalog schema v26: flight matches (ADR-075). A process outside
-- Keepsake matches the exported photos against historical flight data and
-- sends back a CSV keyed by photo id. Each photo's result is kept here, in
-- fields of its own: the user's keywords and comment are never changed by
-- an import. Nothing here is written to the sidecars: the CSV file can be
-- imported again after a rebuild.

-- One row per file imported (the dry run writes nothing).
CREATE TABLE flight_match_imports (
  id          INTEGER PRIMARY KEY,
  file_name   TEXT NOT NULL,
  file_blake3 BLOB NOT NULL CHECK (length(file_blake3) = 32),
  -- Rows in the file, and rows written (known photos, valid rows).
  rows        INTEGER NOT NULL CHECK (rows >= 0),
  applied     INTEGER NOT NULL CHECK (applied >= 0),
  -- The catalog copy made just before writing.
  backup_path TEXT,
  made_ms     INTEGER NOT NULL
) STRICT;

CREATE TABLE flight_matches (
  asset_id         BLOB NOT NULL PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
  -- As imported.
  match_status     TEXT NOT NULL
                   CHECK (match_status IN ('confirmed', 'likely', 'candidate', 'none')),
  registration     TEXT,
  flight_number    TEXT,
  callsign         TEXT,
  airline          TEXT,
  aircraft_type    TEXT,
  origin_icao      TEXT,
  destination_icao TEXT,
  event            TEXT CHECK (event IS NULL OR event IN ('arrival', 'departure', 'overflight')),
  -- ISO 8601 text as the file gave it.
  event_time_utc   TEXT,
  camera_offset_applied_minutes REAL,
  confidence       REAL CHECK (confidence IS NULL OR confidence BETWEEN 0 AND 1),
  -- The candidates as the file gave them (a JSON array), else NULL.
  candidates_json  TEXT,
  notes            TEXT,
  -- BLAKE3 of the imported row: the same row imported again keeps the
  -- review below.
  row_hash         BLOB NOT NULL CHECK (length(row_hash) = 32),
  -- Why this disagrees with what the user entered (NULL: it does not).
  conflict         TEXT,
  -- The user's decision.
  review           TEXT NOT NULL DEFAULT 'pending'
                   CHECK (review IN ('pending', 'accepted', 'rejected')),
  -- Which candidate was accepted (0-based); NULL: the row's own values.
  accepted_index   INTEGER CHECK (accepted_index IS NULL OR accepted_index >= 0),
  -- The confirmed flight: the row's values for a confirmed match, or the
  -- candidate the user accepted.
  confirmed_registration     TEXT,
  confirmed_flight_number    TEXT,
  confirmed_callsign         TEXT,
  confirmed_airline          TEXT,
  confirmed_aircraft_type    TEXT,
  confirmed_origin_icao      TEXT,
  confirmed_destination_icao TEXT,
  confirmed_event            TEXT,
  confirmed_event_time_utc   TEXT,
  -- Route keywords were added from the confirmed flight.
  keywords_added   INTEGER NOT NULL DEFAULT 0 CHECK (keywords_added IN (0, 1)),
  import_id        INTEGER NOT NULL REFERENCES flight_match_imports(id),
  imported_ms      INTEGER NOT NULL,
  reviewed_ms      INTEGER
) STRICT, WITHOUT ROWID;

CREATE INDEX flight_matches_status ON flight_matches(match_status);
CREATE INDEX flight_matches_review ON flight_matches(review);
