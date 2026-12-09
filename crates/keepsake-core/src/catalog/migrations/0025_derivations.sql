-- Keepsake catalog schema v25: where a derivative's metadata came from
-- (ADR-069).
--
-- An editor (Photoshop, Topaz Photo) saves `X.jpg` beside a catalogued
-- `X.ARW`. The scan makes the JPG its own asset and copies the RAW's
-- keywords, rating, label and comment to it once. This row says it did,
-- so the inspector can show "from X.ARW" and the copy is never made again.
-- It is also written to the JPG's sidecar (`keepsake:DerivedFrom`), so a
-- rebuild restores it.

CREATE TABLE asset_derivations (
  asset_id    BLOB NOT NULL PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
  -- How: `from-raw` (keywords and the rest copied from the RAW).
  kind        TEXT NOT NULL CHECK (kind IN ('from-raw')),
  -- The RAW's file name (`A7405195.ARW`), for the inspector.
  source_name TEXT NOT NULL CHECK (length(source_name) > 0),
  -- The RAW's asset when it is known (not after a rebuild from sidecars
  -- whose RAW is gone).
  source_id   BLOB REFERENCES assets(id) ON DELETE SET NULL,
  made_ms     INTEGER NOT NULL
) STRICT, WITHOUT ROWID;
