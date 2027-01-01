# Architecture Decision Records

---

## ADR-001 — Tauri 2 + Rust core

**Status**: Accepted

**Context**: We need a cross-platform desktop app (Windows 11 x64/ARM64, macOS 14+ Apple Silicon) with a native feel, access to low-level filesystem and device APIs, and a modern web UI. Electron was considered.

**Decision**: Use Tauri 2 with a Rust backend (`keepsake-core`) and a React/TypeScript frontend. Rust handles all I/O-intensive and CPU-intensive work; the webview renders the UI only.

**Consequences**:
- Binary is small (no bundled Chromium engine).
- Full access to Rust's async ecosystem (`tokio`) for concurrent ingest and rendering.
- Tauri commands must remain thin; business logic stays in `keepsake-core` and is testable without a GUI.
- ARM64 Windows requires Tauri 2 (Tauri 1 had partial support); confirmed supported.

**Licence**: Tauri 2 is MIT/Apache-2.0. ✓

---

## ADR-002 — Card-first ingest; native OS adapters instead of libgphoto2

**Status**: Accepted

**Context**: Most Sony cameras expose their card as a standard filesystem over USB or via a card reader. libgphoto2 provides a cross-platform MTP/PTP abstraction but introduces a large C dependency and GPL-adjacent complexity.

**Decision**: Primary ingest path reads the card filesystem directly. OS-native device-arrival events (`WM_DEVICECHANGE` on Windows, IOKit on macOS) detect the card. MTP/PTP (for cameras that do not expose a filesystem) is deferred to v1 and implemented with OS-native APIs (`WPD` on Windows, `IOUSBHost` on macOS) wrapped behind a `MtpTransport` trait in `keepsake-platform`.

**Consequences**:
- No libgphoto2 dependency; no GPL risk.
- Card filesystem reads are faster and more reliable than MTP for bulk transfer.
- MTP path is more work but keeps licencing clean.

---

## ADR-003 — SQLite catalog + XMP sidecars as dual source of truth

**Status**: Accepted

**Context**: The library must be browsable offline and must survive catalog corruption without data loss.

**Decision**: SQLite (WAL mode, FTS5) is the **query cache** for fast search, browsing, and virtual list rendering. XMP sidecars and JSON edit recipes are the **durable source of truth** for all user-authored metadata. Deleting the catalog and running `rebuild-catalog` must restore all user data.

**Consequences**:
- Library is interoperable: other tools that read XMP (Lightroom, darktable, digikam) see Keepsake's ratings, labels, and comments.
- Rebuild is a defined, tested operation.
- Every write of user metadata must update both the catalog row and the XMP sidecar.

**Licence**: `rusqlite` (bundled SQLite) is MIT. SQLite itself is public domain. ✓

---

## ADR-004 — Playback via camera proxies or app-generated H.264 proxies

**Status**: Accepted

**Context**: Modern Sony cameras record XAVC HS in 10-bit 4:2:2 or 4:2:0 HEVC, and older models record AVCHD. Neither codec is decodable by the Chromium webview embedded in Tauri without hardware decoder integration that is out of scope.

**Decision**: Video playback uses the camera-generated proxy file (`PRIVATE/M4ROOT/SUB/*.MP4`) when available **and H.264**. Otherwise (AVCHD, older MP4 cards, HEVC camera proxies), the RenderService generates an H.264 proxy via FFmpeg and caches it. *Updated 2026-10-24 (ADR-021): the proxy is 720p, the size proven in the playback spike, not 1080p; camera proxies are copied into the cache, so they play while the media drive is offline.* The webview plays the proxy via `<video>` with a `blob:` URL.

**Consequences**:
- Playback works reliably across all supported Sony formats.
- Proxy generation takes time; progress is shown in the UI.
- Storage cost for proxies: ~1–3 GB per hour of 4K footage at proxy quality.
- Original files are never read by the webview.

---

## ADR-005 — FFmpeg as LGPL sidecar process

**Status**: Accepted (updated 2026-10-15)

**Context**: FFmpeg provides the best cross-platform support for Sony video formats. Linking FFmpeg statically risks pulling in GPL components. Dynamic linking against a system FFmpeg introduces version fragility. Early versions of the setup script used gyan.dev (Windows) and evermeet.cx (macOS), both of which have URL instability issues; gyan.dev also distributes GPL builds alongside LGPL ones.

**Decision**: Ship pinned LGPL builds of `ffmpeg` and `ffprobe` as sidecar binaries in `vendor/` (excluded from the repo; downloaded by `scripts/setup.sh` / `scripts/setup.ps1`). The app locates them by path and invokes them as child processes. No FFmpeg code is linked into the Keepsake binary.

Every pinned binary (FFmpeg, ExifTool) is mirrored as a GitHub Release asset at `aelkays-hub/keepsake` tag `vendor-binaries-v1` so setup scripts are insulated from upstream URL rot. Setup scripts download exclusively from this mirror and verify SHA-256 before use. If a checksum fails the download is deleted and the script exits with a message naming the file and the mirror URL.

After installation, `setup.ps1` (and `setup.sh` once macOS FFmpeg is added) runs `ffmpeg -version` and checks the configuration string:
- **FAIL** if `--enable-gpl` or `--enable-nonfree` is present — these indicate a GPL or proprietary build.
- **PASS** otherwise; the script prints `LGPLv2.1` or `LGPLv3` depending on whether `--enable-version3` is present.

Both LGPLv2.1 and LGPLv3 builds are acceptable. `--enable-version3` enables code licensed under LGPLv3 (and GPLv3 when combined with GPL components, but only LGPL builds are accepted here), which is a looser copyleft than GPL and fully compatible with Keepsake's distribution model.

**Consequences**:
- Licence is LGPL-2.1 or LGPL-3.0 depending on the build. BtbN LGPL builds disable all GPL and nonfree components. Build provenance is documented per platform below.
- Binary size: ~170 MB (win64 ZIP) / ~118 MB (winarm64 ZIP) for the archive; extracted sidecar pair is larger.
- `vendor/` is gitignored; developers run `scripts/setup.ps1` once to populate it.

**FFmpeg build source**:
- **Windows x64**: BtbN/FFmpeg-Builds — `ffmpeg-n9.0-latest-win64-lgpl-9.0.zip`  
  SHA-256: `73950cc6d7548c08d435bfb9c65b60798b6cd59647e59bb41e9af3876c90ebef`  
  Mirror: `github.com/aelkays-hub/keepsake/releases/tag/vendor-binaries-v1`  
  Licence: LGPLv3 (corrected 2026-10-23: the build is configured with `--enable-version3`; `setup.ps1` reports "LGPLv3". No `--enable-gpl`, no `--enable-nonfree`.)

- **Windows ARM64**: BtbN/FFmpeg-Builds — `ffmpeg-n9.0-latest-winarm64-lgpl-9.0.zip`  
  SHA-256: `33cb51e1529c1d658eb814c0cd557272f35a83951d7bb8009ac6bbe7854b0cc6`  
  Mirror: `github.com/aelkays-hub/keepsake/releases/tag/vendor-binaries-v1`  
  Licence: LGPL-2.1+

- **macOS (Apple Silicon)**: built by Keepsake from FFmpeg 9.0.2's release source (ADR-056) — `ffmpeg-9.0.2-macos-arm64-lgpl.zip`  
  SHA-256: `bb6c90a4aea5dd3f578d877c97d2edd788d40140a6add3bd8d4bdbe359b75f1f`  
  Mirror: `github.com/aelkays-hub/keepsake/releases/tag/vendor-binaries-v1` (with the source, `ffmpeg-9.0.2.tar.xz`, and its signature)  
  Licence: LGPL-2.1-or-later

**ExifTool source** (not FFmpeg, documented here for completeness):
- **Windows 64-bit**: ExifTool 13.59 standalone — `exiftool-13.59_64.zip`  
  SHA-256: `44b512b25af500724ba579d0a53c8fc5851628b692dd5e5d94ae4a15c2cba9ec`  
  Original source: sourceforge.net/projects/exiftool  
  Mirror: `github.com/aelkays-hub/keepsake/releases/tag/vendor-binaries-v1`  
  Licence: Artistic / GPL (Perl; invoked as a sidecar process, never linked)

- **macOS / Linux**: ExifTool 13.59 Unix tarball — `Image-ExifTool-13.59.tar.gz`  
  SHA-256: `668ea3acececb7235fbd0f4900e72d5f12c9b07e5c778fd36cb1e9b5828fd65a`  
  Mirror: `github.com/aelkays-hub/keepsake/releases/tag/vendor-binaries-v1`

---

## ADR-007 — clap for CLI argument parsing

**Status**: Accepted (Prompt 1)

**Context**: The CLI needs subcommands (`corpus scan`, `corpus init-expected`) with typed arguments, help text, and version output. Hand-rolling this with `std::env::args()` is brittle.

**Decision**: Use `clap` v4 with the `derive` feature. It is the de facto standard for Rust CLIs and generates `--help` / `--version` automatically.

**Licence**: MIT OR Apache-2.0. ✓

---

## ADR-008 — toml for corpus/expected.toml serialisation

**Status**: Accepted (Prompt 1)

**Context**: `corpus/expected.toml` is a human-edited file (the product owner fills in capture timestamps, camera models, and confirmation flags). TOML is more readable and diff-friendly than JSON for hand-edited config.

**Decision**: Use the `toml` crate v0.8 for serialising and deserialising `Expected` in the CLI and corpus tests. `keepsake-core` itself remains format-agnostic; the TOML dependency lives only in `keepsake-cli` and as a dev-dependency in `keepsake-core`.

**Licence**: MIT. ✓

---

## ADR-006 — Sony Camera Remote SDK as optional plug-in

**Status**: Accepted

**Context**: Sony's Camera Remote SDK enables live-view tethering and remote shutter for supported camera bodies. However, it requires accepting Sony's SDK licence and is not open-source.

**Decision**: Tethering is implemented as an optional plug-in crate (`keepsake-plugin-sony-crs`) that is compiled only when the SDK headers are present and the user opts in. The plug-in communicates with `keepsake-core` through a `TetherAdapter` trait. The core product ships and is fully tested without the plug-in.

**Consequences**:
- No SDK licence burden on users who do not need tethering.
- Sony SDK is not redistributed in the repo.
- Plug-in is not part of the CI matrix; tested separately on hardware.

---

## ADR-009 — Keep Tauri + Rust; defer libmpv (Gate 1 outcome)

**Status**: Accepted (2026-10-16)

**Context**: The Prompt 2 spike tested five playback and performance items on Windows 11
to decide whether Tauri's WebView2 is sufficient or whether we need a native libmpv window
(ADR-004 fallback).

**Findings summary** (`docs/spikes/playback.md`):
- H.264 MP4 (XAVC S corpus clips and generated H.264 proxies) play with seeking in
  WebView2 via the Tauri `asset://` protocol. No extra codec installation required.
- Proxy generation (SW `h264_mf`, no discrete GPU): 5–6× real-time. Acceptable for
  background jobs; GPU path (NVENC/QSV) expected at 10–20×.
- AVCHD `DateTimeOriginal` is readable from in-stream metadata via ExifTool.
- ARW embedded preview via one-shot ExifTool averages 282 ms (target: 150 ms).
  Root cause: Perl process startup, not extraction speed. Solved by ExifTool
  `-stay_open` mode (already in architecture) or LibRaw in-process.
- TanStack Virtual grid of 1,876 items scrolls at 55–60 FPS in WebView2.

**Decision**: Continue with Tauri + WebView2. Do not add libmpv as a dependency.
The ARW timing failure is an ExifTool invocation strategy issue, not a WebView2
limitation. ExifTool stay-open mode resolves it.

**Consequences**:
- libmpv remains deferred. No GPL/LGPL dynamic linking concern from it.
- Proxy generation uses `h264_mf` (SW) on machines without a supported GPU;
  `h264_nvenc` and `h264_qsv` are tried first.
- **The webview must never receive a HEVC or MTS source URL.** Confirmed failures
  on Windows: HEVC seeks take 3 s (software decode, no HEVC Video Extensions
  required); AVCHD MTS audio drifts after 30 s (AC-3/PCR mismatch). Both are
  fixed by always playing H.264 MP4 proxies. This is a non-negotiable constraint.
- The proxy encoder must produce short-GOP H.264 (≤1 s). `h264_mf` does this by
  default (confirmed: 1.00 s avg GOP).
- ExifTool must be used in `-stay_open` mode for all thumbnail/preview extraction
  paths that must meet the 150 ms latency budget.
- HEIF/HIF corpus testing is deferred until source files are available.

---

## ADR-010 — `dirs` crate for OS-standard data directories

**Status**: Accepted (Prompt 3 — packaging)

**Context**: The application needs to store its catalog, cache, and configuration in the
OS-standard locations so the OS file-management tools, backup software, and storage
quotas work correctly. Hard-coding paths (e.g. `~\.keepsake`) is non-portable.

**Decision**: Use the `dirs` crate (v5, MIT) to resolve platform directories:

| Kind | Windows | macOS |
|---|---|---|
| Data (catalog, sidecars cache) | `%LOCALAPPDATA%\keepsake` | `~/Library/Application Support/keepsake` |
| Cache (thumbnails, proxies) | `%LOCALAPPDATA%\keepsake\cache` | `~/Library/Caches/keepsake` |
| Config | `%APPDATA%\keepsake` | `~/Library/Application Support/keepsake` |

These functions live in `keepsake_core::paths`. The Tauri app layer calls them at
startup and passes the resolved `PathBuf`s into `keepsake-core`; `keepsake-core`
itself never depends on Tauri.

**Licence**: `dirs` v5 — MIT. ✓

---

## ADR-011 — Catalog and XMP dependencies

**Status**: Accepted (Prompt 4 — catalog; approved by the product owner 2026-10-23)

| Crate | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `rusqlite` (`bundled`) | 0.40 | MIT (SQLite: public domain) | runtime | SQLite catalog (ADR-003). The bundled build enables FTS5. |
| `quick-xml` | 0.42 | MIT | runtime | XMP parsing. Keepsake builds its own small tree so foreign properties survive a rewrite. |
| `unicode-normalization` | 0.1 | MIT OR Apache-2.0 | runtime | NFC/NFD handling for paths and tags. |
| `proptest` | 1 | MIT OR Apache-2.0 | dev only | Property tests for paths and rebuild. |
| `tempfile` | 3 | MIT OR Apache-2.0 | dev only | Temporary volumes and libraries in tests. |

No GPL code is linked. Migrations use `PRAGMA user_version` instead of a migration crate.

---

## ADR-012 — Catalog design choices

**Status**: Accepted (Prompt 4)

- **Sidecar naming:** write `<name>.<ext>.xmp` (digiKam/darktable style); read Lightroom's `<stem>.xmp` as a fallback. Lightroom will not see Keepsake edits to raw files until a later option also writes `<stem>.xmp`.
- **Rating and comment are columns on `assets`**, with a `labels` lookup table and `tags` / `asset_tags`. Each is single-valued in XMP, so one-row tables would only add joins.
- **Events live in each member's sidecar** (`keepsake:Event` struct), so a rebuild needs only files and sidecars. Renaming an event rewrites its members' sidecars.
- **Import sessions are catalog-only** and are lost on rebuild (history, not user metadata).
- **Case-insensitive keys use Rust's `to_lowercase` + NFC**, not full Unicode case folding.
- **Non-UTF-8 file names are skipped** and reported by rebuild.
- **Schema:** the final v1 schema and how it differs from the reviewed draft are in ADR-013.
- **Deterministic ids:** file ids are derived from `(volume, rel_path_key)`; assets found without a Keepsake sidecar get an id derived from their original's location. Rebuilds are therefore stable.
- **Volume registry outside the catalog** (`volumes.json`): volume UUIDs must survive catalog deletion, and read-only cards cannot hold a marker file. Until the device watcher exists, `keepsake library add-volume` uses the canonical mount path as the file-system id.

---

## ADR-013 — Catalog schema v1

**Status**: Accepted (Prompt 4). The product owner reviewed and approved the draft on 2026-10-23; the changes below were made during implementation.

**Context**: The catalog is a rebuildable query cache (ADR-003). Schema v1 is the first released migration, so later schema changes must come as new migrations (`0002_*.sql`, …), never as edits to this one.

**Decision**: The schema below is `crates/keepsake-core/src/catalog/migrations/0001_init.sql`. The migration runner sets `PRAGMA user_version = 1` once the script succeeds, and `Catalog::open` sets `journal_mode=WAL`, `synchronous=NORMAL`, `foreign_keys=ON` and `busy_timeout=5000` on every connection (30,000 since 2026-11-01: see the PROGRESS entry on "database is locked").

### Changes from the reviewed draft

| # | Reviewed draft | Final | Why |
|---|---|---|---|
| 1 | `files_one_original` unique on `(asset_id)` | Unique on `(asset_id, volume_id)` | Ingest copies each original to two or more destinations, and every copy is an original on its own volume. The draft would have rejected the backup copy. |
| 2 | `xmp_sidecars` keyed by `asset_id` alone | Added `volume_id` (FK to `volumes`, `ON DELETE CASCADE`); primary key `(asset_id, volume_id)`; `WITHOUT ROWID` | Each copy has its own sidecar (beside it, or in the mirror for read-only volumes), so rebuilding one volume needs that volume's sidecar. |
| 3 | `PRAGMA user_version = 1` at the end of the SQL | Set by the migration runner after the script, in the same transaction | One place controls versioning for all future migrations. Same result. |

No other tables, columns, constraints or indexes changed.

### Related changes outside the SQL

- `volumes.json` (library registry, not the catalog) gained an optional `last_mount` hint so `keepsake library rebuild` can find volumes after the catalog is deleted. It isn't part of a volume's identity.
- CI creates empty placeholder files in `vendor/`, because `tauri-build` refuses to build when a bundle resource is missing. The release workflow still downloads the real binaries.

### Schema

```sql
-- Keepsake catalog schema v1.
--
-- Conventions: UUIDs are BLOB(16), hashes are BLAKE3 BLOB(32), *_ms columns are
-- Unix epoch milliseconds UTC. Every table is STRICT.
-- The migration runner sets PRAGMA user_version after this script succeeds.

-- ── Library ──────────────────────────────────────────────────────────────
CREATE TABLE library_meta (
  key   TEXT PRIMARY KEY,
  value TEXT NOT NULL
) STRICT, WITHOUT ROWID;

-- ── Volumes ──────────────────────────────────────────────────────────────
CREATE TABLE volumes (
  id             BLOB PRIMARY KEY CHECK (length(id) = 16),
  label          TEXT NOT NULL,
  fs_id          TEXT NOT NULL UNIQUE,
  kind           TEXT NOT NULL CHECK (kind IN ('card','internal','external','network')),
  case_sensitive INTEGER NOT NULL CHECK (case_sensitive IN (0,1)),
  read_only      INTEGER NOT NULL CHECK (read_only IN (0,1)),
  online         INTEGER NOT NULL DEFAULT 0 CHECK (online IN (0,1)),
  mount_path     TEXT,
  last_seen_ms   INTEGER,
  CHECK (online = 0 OR mount_path IS NOT NULL)
) STRICT;

-- ── Events ───────────────────────────────────────────────────────────────
CREATE TABLE events (
  id         BLOB PRIMARY KEY CHECK (length(id) = 16),
  title      TEXT NOT NULL,
  place_name TEXT,
  lat        REAL CHECK (lat BETWEEN -90 AND 90),
  lon        REAL CHECK (lon BETWEEN -180 AND 180),
  created_ms INTEGER NOT NULL
) STRICT;

-- ── Labels ───────────────────────────────────────────────────────────────
CREATE TABLE labels (
  id         INTEGER PRIMARY KEY,
  name       TEXT NOT NULL UNIQUE COLLATE NOCASE,
  color_hex  TEXT CHECK (color_hex IS NULL OR length(color_hex) = 7),
  sort_order INTEGER NOT NULL
) STRICT;
INSERT INTO labels (id, name, color_hex, sort_order) VALUES
  (1, 'Red',    '#E5484D', 1),
  (2, 'Yellow', '#F5D90A', 2),
  (3, 'Green',  '#30A46C', 3),
  (4, 'Blue',   '#0091FF', 4),
  (5, 'Purple', '#8E4EC6', 5);

-- ── Assets ───────────────────────────────────────────────────────────────
CREATE TABLE assets (
  seq                    INTEGER PRIMARY KEY,
  id                     BLOB NOT NULL UNIQUE CHECK (length(id) = 16),
  media_kind             TEXT NOT NULL CHECK (media_kind IN ('photo','video')),
  capture_ts_ms          INTEGER,
  capture_utc_offset_min INTEGER CHECK (capture_utc_offset_min BETWEEN -1080 AND 1080),
  capture_shift_s        INTEGER NOT NULL DEFAULT 0,
  capture_local_date     TEXT GENERATED ALWAYS AS (
      CASE WHEN capture_ts_ms IS NULL THEN NULL
           ELSE date(capture_ts_ms / 1000 + ifnull(capture_utc_offset_min, 0) * 60, 'unixepoch')
      END) STORED,
  duration_ms            INTEGER CHECK (duration_ms >= 0),
  camera_make            TEXT,
  camera_model           TEXT,
  lens_model             TEXT,
  event_id               BLOB REFERENCES events(id) ON DELETE SET NULL,
  rating                 INTEGER NOT NULL DEFAULT 0 CHECK (rating BETWEEN 0 AND 5),
  label_id               INTEGER REFERENCES labels(id) ON DELETE SET NULL,
  comment                TEXT,
  created_ms             INTEGER NOT NULL,
  metadata_ms            INTEGER NOT NULL
) STRICT;
CREATE INDEX assets_capture_ts ON assets(capture_ts_ms);
CREATE INDEX assets_local_date ON assets(capture_local_date);
CREATE INDEX assets_event      ON assets(event_id);
CREATE INDEX assets_rating     ON assets(rating) WHERE rating > 0;
CREATE INDEX assets_label      ON assets(label_id) WHERE label_id IS NOT NULL;

-- ── Files ────────────────────────────────────────────────────────────────
CREATE TABLE files (
  id           BLOB PRIMARY KEY CHECK (length(id) = 16),
  asset_id     BLOB NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
  volume_id    BLOB NOT NULL REFERENCES volumes(id) ON DELETE RESTRICT,
  rel_path     TEXT NOT NULL,
  rel_path_key TEXT NOT NULL,
  file_name    TEXT NOT NULL,
  role         TEXT NOT NULL CHECK (role IN
                 ('original','raw_pair','sidecar','camera_proxy','app_proxy','export')),
  size_bytes   INTEGER NOT NULL CHECK (size_bytes >= 0),
  blake3       BLOB NOT NULL CHECK (length(blake3) = 32),
  xxh3         INTEGER,
  mtime_ms     INTEGER,
  UNIQUE (volume_id, rel_path_key)
) STRICT;
CREATE INDEX files_asset  ON files(asset_id);
CREATE INDEX files_blake3 ON files(blake3);
-- One original per asset per volume (backup destinations hold their own copy).
CREATE UNIQUE INDEX files_one_original ON files(asset_id, volume_id) WHERE role = 'original';

-- ── XMP sidecar tracking ─────────────────────────────────────────────────
-- One sidecar per copy of the original: each volume carries its own.
CREATE TABLE xmp_sidecars (
  asset_id  BLOB NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
  volume_id BLOB NOT NULL REFERENCES volumes(id) ON DELETE CASCADE,
  location TEXT NOT NULL CHECK (location IN ('beside','mirror')),
  rel_path TEXT NOT NULL,
  blake3   BLOB NOT NULL CHECK (length(blake3) = 32),
  mtime_ms INTEGER NOT NULL,
  PRIMARY KEY (asset_id, volume_id)
) STRICT, WITHOUT ROWID;

-- ── Tags ─────────────────────────────────────────────────────────────────
CREATE TABLE tags (
  id        INTEGER PRIMARY KEY,
  parent_id INTEGER REFERENCES tags(id) ON DELETE CASCADE,
  name      TEXT NOT NULL,
  name_key  TEXT NOT NULL
) STRICT;
CREATE UNIQUE INDEX tags_unique ON tags(ifnull(parent_id, 0), name_key);

CREATE TABLE asset_tags (
  asset_id   BLOB NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
  tag_id     INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
  source     TEXT NOT NULL CHECK (source IN ('user','ai')),
  confidence REAL CHECK (confidence BETWEEN 0 AND 1),
  PRIMARY KEY (asset_id, tag_id, source),
  CHECK ((source = 'ai') = (confidence IS NOT NULL))
) STRICT, WITHOUT ROWID;
CREATE INDEX asset_tags_tag ON asset_tags(tag_id);

-- ── Edit recipes ─────────────────────────────────────────────────────────
CREATE TABLE edit_recipes (
  id             BLOB PRIMARY KEY CHECK (length(id) = 16),
  asset_id       BLOB NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
  kind           TEXT NOT NULL,
  schema_version INTEGER NOT NULL,
  rel_path       TEXT NOT NULL UNIQUE,
  content_hash   BLOB NOT NULL CHECK (length(content_hash) = 32),
  created_ms     INTEGER NOT NULL,
  updated_ms     INTEGER NOT NULL
) STRICT;
CREATE INDEX edit_recipes_asset ON edit_recipes(asset_id);

-- ── Renditions (cache) ───────────────────────────────────────────────────
CREATE TABLE renditions (
  id           BLOB PRIMARY KEY CHECK (length(id) = 16),
  source_hash  BLOB NOT NULL CHECK (length(source_hash) = 32),
  recipe_hash  BLOB NOT NULL CHECK (length(recipe_hash) = 32),
  kind         TEXT NOT NULL CHECK (kind IN ('thumbnail','preview','proxy','export')),
  rel_path     TEXT NOT NULL,
  size_bytes   INTEGER NOT NULL CHECK (size_bytes >= 0),
  created_ms   INTEGER NOT NULL,
  last_used_ms INTEGER NOT NULL,
  UNIQUE (source_hash, recipe_hash, kind)
) STRICT;

-- ── Import sessions ──────────────────────────────────────────────────────
CREATE TABLE import_sessions (
  id               BLOB PRIMARY KEY CHECK (length(id) = 16),
  source_volume_id BLOB NOT NULL REFERENCES volumes(id),
  started_ms       INTEGER NOT NULL,
  finished_ms      INTEGER,
  status           TEXT NOT NULL CHECK (status IN ('running','completed','failed','cancelled')),
  verified         INTEGER NOT NULL DEFAULT 0 CHECK (verified IN (0,1))
) STRICT;

CREATE TABLE import_destinations (
  session_id BLOB NOT NULL REFERENCES import_sessions(id) ON DELETE CASCADE,
  volume_id  BLOB NOT NULL REFERENCES volumes(id),
  verified   INTEGER NOT NULL DEFAULT 0 CHECK (verified IN (0,1)),
  PRIMARY KEY (session_id, volume_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE import_items (
  session_id      BLOB NOT NULL REFERENCES import_sessions(id) ON DELETE CASCADE,
  source_rel_path TEXT NOT NULL,
  dest_volume_id  BLOB NOT NULL REFERENCES volumes(id),
  file_id         BLOB REFERENCES files(id) ON DELETE SET NULL,
  blake3          BLOB CHECK (blake3 IS NULL OR length(blake3) = 32),
  status          TEXT NOT NULL CHECK (status IN ('pending','copied','verified','failed','skipped')),
  error           TEXT,
  PRIMARY KEY (session_id, source_rel_path, dest_volume_id)
) STRICT, WITHOUT ROWID;

-- ── Full-text search (rowid = assets.seq; maintained by catalog::fts) ────
CREATE VIRTUAL TABLE asset_fts USING fts5(
  names,
  comment,
  tags,
  tokenize = 'unicode61 remove_diacritics 2',
  prefix   = '2 3'
);

-- ── Derived view ─────────────────────────────────────────────────────────
CREATE VIEW event_spans AS
  SELECT event_id,
         min(capture_ts_ms) AS start_ms,
         max(capture_ts_ms) AS end_ms,
         count(*)           AS n
  FROM assets
  WHERE event_id IS NOT NULL
  GROUP BY event_id;
```

**Consequences**:
- A backup copy and the card copy of the same photo can both be originals of one asset, each with its own sidecar.
- The `seq INTEGER PRIMARY KEY` on `assets` keeps FTS rowids stable across `VACUUM`.
- Renditions and import history are in the schema but are not rebuilt from sidecars (ADR-012).

---

## ADR-014 — Probing: ExifTool stay-open worker, ffprobe, Sony XML, AVCHD

**Status**: Accepted (Prompt 5, plan approved by the product owner 2026-10-23)

**Decision**:
- **ExifTool** runs as one `-stay_open True -@ -` process owned by a worker thread (`probe::ExifTool`). Requests from any thread queue up and get their own reply (`-execute{N}` / `{readyN}`). Each request has a timeout; on timeout or crash the process is killed and the next request starts a new one (`restarts()` counts this). Common arguments: `-charset filename=utf8 -api largefilesupport=1`. `-n` is not used globally (it would turn `SubSecTimeOriginal = "05"` into `5`); numeric tags are requested with `#`. GPS uses the signed `Composite:` tags.
- **ffprobe** runs once per file with a timeout. Bit depth and chroma come from `pix_fmt`; rotation from the display matrix (reported clockwise); timecode from the `tmcd` track or format tags.
- **Sony XML** (`NonRealTimeMeta`) is parsed with the existing XML tree, matching by local name because the namespace carries a schema version. `Duration` counts frames at `formatFps` (S&Q clips record faster than they play). LTC is decoded from Sony's packed BCD (`FF SS MM HH`, drop-frame flag in bit 6 of the frames byte). GPS comes from the `ExifGPS` item group; this layout follows ExifTool's documentation and has not yet been checked against a real GPS-tagged clip (none in the corpus).
- **AVCHD**: playlists (`MPLS`) and clip info (`HDMV`) are parsed by hand. A PlayItem with connection condition 5 or 6 continues the previous one, so seamless runs are one recording. The capture date comes from ExifTool (MDPM, with its time zone); a built-in MDPM scanner is the fallback. **No real AVCHD card is in the corpus yet**: these parsers are tested with synthesized bytes only.
- **Tool location**: `ToolPaths::discover()` (env `KEEPSAKE_EXIFTOOL` / `KEEPSAKE_FFPROBE` / `KEEPSAKE_VENDOR`, else the nearest `vendor/`); the Tauri app will pass its bundled paths.
- **CI** downloads the real binaries with `scripts/setup.ps1 -VendorOnly` (checksums from ADR-005), cached by the script's hash. Tool tests fail on CI if the tools are missing, and skip locally.
- **No new dependencies.**

**Capture time** (`probe::capture`), in the order ARCHITECTURE.md documents, with a confidence:

| Situation | Confidence |
|---|---|
| Source gives local time and offset; no other source disagrees by > 2 s | high |
| Offset borrowed from the nearest asset of the same camera (±12 h), or derived from a local clock plus a UTC container time, or a high result contradicted by another source | medium |
| Offset unknown | low |

With an unknown offset, `utc_offset_min` is `None` and `utc_ms` holds the best clock reading (the camera's local clock for EXIF/MDPM, UTC for container times). The plan's table said "MDPM without a zone: medium"; it is low unless an offset can be borrowed or derived, the same rule as every other source.

**Grouping** (`grouping`): XAVC clip + `M01.XML` + `SUB/S01` proxy + `THMBNL/T01.JPG` thumbnail (role `sidecar`); stills by stem (JPG, then HEIF, then RAW as original); AVCHD recordings from playlists (first segment `original`, the rest `segment`); card bookkeeping (`AVF_INFO`, `PRIVATE/*` outside the media folders, `BDMV` indexes and playlists, `SONYCARD.IND`) belongs to no asset.

**Sequences** (`grouping::sequences`) are flagged, not merged: Sony `ReleaseMode2` (burst 1, 5, 8, 17, 19, 26, 27, 29; bracket 2, 3, 23) with `SequenceNumber` restarts; otherwise gaps under 1 s make a burst, and three or more frames at least 1 s apart and within 10 % of their median gap make an interval.

**Rebuild** probes assets that have no Keepsake sidecar. Keepsake sidecar values win over probed values (they carry user corrections); a Lightroom/digiKam date is used only when probing finds none (source `sidecar`). Probed values live in the catalog until an edit writes them into the sidecar, so a rebuild without tools (`--no-probe`) cannot restore them for assets nobody has edited.

---

## ADR-015 — Catalog schema v2 (migration 0002)

**Status**: Accepted (Prompt 5)

**Changes from the reviewed plan**:

| # | Reviewed | Final | Why |
|---|---|---|---|
| 1 | Only new columns and tables | Also rebuilds `files` to add role `segment` and a `segment_index` column | Split AVCHD recordings have several `.MTS` files per asset, and the schema allows one `original` per asset per volume. |
| 2 | Migrations run inside one transaction | Migrations that rebuild a table run with foreign keys off, then `foreign_key_check`, then on again | SQLite's documented procedure for changing a table's constraints. Tested: a v1 catalog with an import item pointing at a file upgrades and keeps the link. |

No other changes. Sequence ids are derived from the volume and the first member's original, so rebuilds are stable. The XMP sidecar now also carries `keepsake:CaptureSource`, `keepsake:CaptureConfidence`, `keepsake:Sequence`, segment positions in `keepsake:Files`, and GPS (`exif:GPSLatitude`/`GPSLongitude`/`GPSAltitude` for other apps, plus exact `keepsake:Latitude`/`Longitude`/`Altitude`).

### Schema

```sql
-- Keepsake catalog schema v2: probing results.
--
-- Runs with foreign keys switched off (see migrations.rs) because `files` is
-- rebuilt to widen its role CHECK; the runner verifies foreign keys afterwards.

-- ── Capture provenance and GPS on assets ─────────────────────────────────
ALTER TABLE assets ADD COLUMN capture_source TEXT
  CHECK (capture_source IN ('sony_xml','exif','avchd_mdpm','container','sidecar'));
ALTER TABLE assets ADD COLUMN capture_confidence TEXT
  CHECK (capture_confidence IN ('high','medium','low'));
ALTER TABLE assets ADD COLUMN gps_lat   REAL CHECK (gps_lat BETWEEN -90 AND 90);
ALTER TABLE assets ADD COLUMN gps_lon   REAL CHECK (gps_lon BETWEEN -180 AND 180);
ALTER TABLE assets ADD COLUMN gps_alt_m REAL;

-- ── files: add the 'segment' role (AVCHD split recordings) ───────────────
CREATE TABLE files_v2 (
  id            BLOB PRIMARY KEY CHECK (length(id) = 16),
  asset_id      BLOB NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
  volume_id     BLOB NOT NULL REFERENCES volumes(id) ON DELETE RESTRICT,
  rel_path      TEXT NOT NULL,
  rel_path_key  TEXT NOT NULL,
  file_name     TEXT NOT NULL,
  role          TEXT NOT NULL CHECK (role IN
                  ('original','raw_pair','sidecar','camera_proxy','app_proxy','export','segment')),
  size_bytes    INTEGER NOT NULL CHECK (size_bytes >= 0),
  blake3        BLOB NOT NULL CHECK (length(blake3) = 32),
  xxh3          INTEGER,
  mtime_ms      INTEGER,
  -- Position in the recording: 0 for the original, 1.. for segments.
  segment_index INTEGER CHECK (segment_index >= 0),
  UNIQUE (volume_id, rel_path_key),
  CHECK ((role = 'segment') = (segment_index IS NOT NULL AND segment_index > 0))
) STRICT;
INSERT INTO files_v2 (id, asset_id, volume_id, rel_path, rel_path_key, file_name, role,
                      size_bytes, blake3, xxh3, mtime_ms, segment_index)
  SELECT id, asset_id, volume_id, rel_path, rel_path_key, file_name, role,
         size_bytes, blake3, xxh3, mtime_ms, NULL
  FROM files;
DROP TABLE files;
ALTER TABLE files_v2 RENAME TO files;
CREATE INDEX files_asset  ON files(asset_id);
CREATE INDEX files_blake3 ON files(blake3);
-- One original per asset per volume (backup destinations hold their own copy).
CREATE UNIQUE INDEX files_one_original ON files(asset_id, volume_id) WHERE role = 'original';
CREATE UNIQUE INDEX files_segment_order ON files(asset_id, volume_id, segment_index)
  WHERE segment_index IS NOT NULL;

-- ── Bursts, brackets and interval runs ───────────────────────────────────
CREATE TABLE sequences (
  id        BLOB PRIMARY KEY CHECK (length(id) = 16),
  volume_id BLOB NOT NULL REFERENCES volumes(id) ON DELETE CASCADE,
  kind      TEXT NOT NULL CHECK (kind IN ('burst','interval','bracket'))
) STRICT;

CREATE TABLE asset_sequences (
  asset_id    BLOB PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
  sequence_id BLOB NOT NULL REFERENCES sequences(id) ON DELETE CASCADE,
  position    INTEGER NOT NULL CHECK (position >= 0),
  UNIQUE (sequence_id, position)
) STRICT, WITHOUT ROWID;
CREATE INDEX asset_sequences_seq ON asset_sequences(sequence_id);
```

---

## ADR-016 — `twox-hash` for the quick-diff hash

**Status**: Accepted (Prompt 6, approved by the product owner 2026-10-23)

**Decision**: `twox-hash` 2 (features `xxhash3_64`, `std`), **MIT**, computes xxh3 over a file's length plus its first and last MiB. It is only a quick filter: a match is confirmed with full BLAKE3 before it counts. `xxhash-rust` (Boost licence) was the alternative.

---

## ADR-017 — Ingest engine

**Status**: Accepted (Prompt 6)

**Decision**:
- **State machine per asset**, stored in `import_assets`: `discovered → selected → copying → copied → verified → catalogued`, plus `failed` and `skipped`. Per file × destination, `import_items` goes `pending → copying → copied → verified` (or `reused`, `failed`). `ingest::run` resumes any session.
- **Copy**: the source is read once (BLAKE3 inline) and fanned out to one writer thread per destination. Each writer creates `.<name>.keepsake-partial-<session>` with `create_new` and flushes it (`sync_all`). Then:
  1. The temporary file is re-read past the OS cache (Windows `FILE_FLAG_NO_BUFFERING`; macOS goes through the cache for now) and compared.
  2. The stream hash is recorded.
  3. The file is renamed to its final name, refusing to replace anything, with up to 5 retries when the file is busy.
  4. A separate pass re-reads every final file before the item becomes `verified`.

  A final file that fails that pass is moved to a hidden `.<name>.keepsake-bad-<session>` name, so a bad copy is never left under its final name.
- **Resume**:
  - Temporary files are deleted and those files are copied again from the start.
  - A final file found with a recorded stream hash (crash after the rename) is re-hashed and kept only if it matches; otherwise it's moved aside and copied again.
  - A final file without a recorded hash is reused only if it equals the source. **Amended 2026-12-22** (owner: "why is the import so slow"): with one destination, files of assets that are not being copied are no longer read for this. Every import used to read all photos imported before, on the card and on the drive (177 photos, 6.4 GB, 2 min 10 s of a 3 min 35 s import), only to count towards safe to format, which one destination never gives. With two destinations they are still read; the import window now says "Checking files already copied: 12 of 177", and Stop works during it.
  - Cataloguing is simply redone (it is idempotent).
- **Source**: only reachable through `SourceVolume`, which can open files for reading and nothing else. The card is registered as a read-only volume, so no sidecar is ever written there.
- **Destinations** are refused when they are inside the source, overlap each other, are on the same file system as the source, or are both on one file system (`GetVolumePathNameW` / `st_dev`). A testing-only flag (`allow_same_filesystem`, CLI `--unsafe-allow-same-disk`, hidden) relaxes this; "safe to format" then counts volumes, not disks. Free space is checked before copying: what's left plus 5 % + 16 MiB (`GetDiskFreeSpaceExW` / `df -Pk`). These two Windows calls are declared directly, so no crate is needed.
- **Quick-diff**: an asset is `already_imported` when its original's size + quick hash match a library file off the card. It is copied only with `--all`. It counts toward safe-to-format only after a full BLAKE3 of every one of its card files matches library files on **two** different volumes. `modified` means an earlier session copied the same card path with a different quick hash. Rebuild now records the quick hash too.
- **Names**: the template engine (`ingest::template`) works as follows:
  - Tokens: `{yyyy} {mm} {dd} {hh} {event} {camera} {lens} {seq} {orig}`; the default is `{yyyy}/{yyyy}-{mm}-{dd}/{orig}`.
  - Missing values: an undated asset goes under `0000-undated`, and missing text becomes `unknown`.
  - Sanitising: names are made safe for Windows and macOS (invalid characters, reserved names, trailing dots/spaces, 200-byte components, NFC).
  - `{seq}` counts per rendered folder, in capture-time order then source path.
  - Companions keep the original's new base name plus their Sony suffix (`M01`, `S01`, `T01`), siblings share it, and AVCHD segments get `_02`, `_03`, ….
  - Collisions are decided while planning, using the destination's case and Unicode rules. An identical existing file is reused; a different one makes the whole asset take ` (2)`, ` (3)` ….
- **Safe to format**, as the prompt defines it: every *selected* asset is catalogued, and each of its files is verified (or reused) on two different destination volumes. Already-imported assets need the BLAKE3 confirmation above. Assets that were not selected are reported prominently ("formatting the card loses them") but don't block the flag, per the prompt's wording.
- **Fault injection**: `ingest::fault::FaultPlan` is passed in explicitly; there are no environment variables in production code. Faults cover source read errors, the source changing mid-read, write errors, corrupted writes, corrupted re-reads, corrupted finals, rename errors and catalog failures. Crashes at three points can either be simulated (return without cleanup) or real (`abort()`); the real-kill test re-runs the test binary as a child process.
- **Read-only proof (Windows)**:
  - The test applies an ACL denying Everyone `WD,AD,WA,WEA,DC` on the tree, plus the specific `DE` right on files.
  - icacls's generic `W` and `D` include SYNCHRONIZE and block reading as well, so they can't be used.
  - The read-only file attribute doesn't help either: Rust's `remove_file` deletes read-only files on Windows.
  - On Unix the test uses `chmod -R a-w`. macOS should use a read-only DMG once macOS CI returns.
- **Known limit**: the final rename checks that the target doesn't exist, then renames (`MoveFileEx` replaces existing files). Another process creating the same name in that instant could be overwritten. Destinations are folders Keepsake owns, and a no-replace rename is a follow-up.

### Changes from the reviewed plan
| # | Reviewed | Final | Why |
|---|---|---|---|
| 1 | `import_items` without segment information | Adds `segment_index` | Cataloguing after a resume must restore AVCHD segment order without the card. |
| 2 | — | `UNIQUE (dest_volume_id, dest_rel_path, session_id)` on `import_items` | A guard against two files of one session being planned onto one name. |
| 3 | Re-read, then rename | Re-read the temporary file, rename, **and** re-read the final file | Covers both points: the temporary copy before it gets its final name, and the final file as it is on disk. |

### Schema (migration 0003)

```sql
-- Keepsake catalog schema v3: resumable ingest.
--
-- Runs with foreign keys switched off (see migrations.rs) because
-- `import_items` is rebuilt; the runner verifies foreign keys afterwards.

-- ── Session settings ─────────────────────────────────────────────────────
ALTER TABLE import_sessions ADD COLUMN template TEXT;
ALTER TABLE import_sessions ADD COLUMN safe_to_format INTEGER NOT NULL DEFAULT 0
  CHECK (safe_to_format IN (0,1));

-- ── One row per asset of a session: the ingest state machine ────────────
CREATE TABLE import_assets (
  session_id  BLOB NOT NULL REFERENCES import_sessions(id) ON DELETE CASCADE,
  source_key  TEXT NOT NULL,              -- rel_path_key of the source original
  asset_id    BLOB NOT NULL CHECK (length(asset_id) = 16),
  diff        TEXT NOT NULL CHECK (diff IN ('new','already_imported','modified')),
  state       TEXT NOT NULL CHECK (state IN ('discovered','selected','copying','copied',
                                             'verified','catalogued','failed','skipped')),
  error       TEXT,
  attempts    INTEGER NOT NULL DEFAULT 0,
  updated_ms  INTEGER NOT NULL,
  PRIMARY KEY (session_id, source_key)
) STRICT, WITHOUT ROWID;

-- Older rows (none are written by released code) become one asset each.
INSERT INTO import_assets (session_id, source_key, asset_id, diff, state, updated_ms)
  SELECT DISTINCT session_id, lower(source_rel_path), zeroblob(16), 'new',
         CASE WHEN status = 'verified' THEN 'verified' ELSE 'failed' END, 0
  FROM import_items;

-- ── import_items rebuilt: wider status list and copy bookkeeping ────────
CREATE TABLE import_items_v2 (
  session_id      BLOB NOT NULL REFERENCES import_sessions(id) ON DELETE CASCADE,
  source_rel_path TEXT NOT NULL,
  dest_volume_id  BLOB NOT NULL REFERENCES volumes(id),
  source_key      TEXT NOT NULL,
  role            TEXT NOT NULL CHECK (role IN
                    ('original','raw_pair','sidecar','camera_proxy','app_proxy','export','segment')),
  segment_index   INTEGER CHECK (segment_index > 0),
  size_bytes      INTEGER NOT NULL CHECK (size_bytes >= 0),
  quick_hash      INTEGER NOT NULL,
  dest_rel_path   TEXT NOT NULL,
  file_id         BLOB REFERENCES files(id) ON DELETE SET NULL,
  blake3          BLOB CHECK (blake3 IS NULL OR length(blake3) = 32),
  verified_blake3 BLOB CHECK (verified_blake3 IS NULL OR length(verified_blake3) = 32),
  status          TEXT NOT NULL CHECK (status IN
                    ('pending','copying','copied','verified','failed','skipped','reused')),
  error           TEXT,
  PRIMARY KEY (session_id, source_rel_path, dest_volume_id),
  FOREIGN KEY (session_id, source_key) REFERENCES import_assets(session_id, source_key)
    ON DELETE CASCADE,
  UNIQUE (dest_volume_id, dest_rel_path, session_id)
) STRICT, WITHOUT ROWID;
INSERT INTO import_items_v2 (session_id, source_rel_path, dest_volume_id, source_key, role,
                             size_bytes, quick_hash, dest_rel_path, file_id, blake3,
                             verified_blake3, status, error)
  SELECT session_id, source_rel_path, dest_volume_id, lower(source_rel_path), 'original',
         0, 0, source_rel_path, file_id, blake3,
         CASE WHEN status = 'verified' THEN blake3 END, status, error
  FROM import_items;
DROP TABLE import_items;
ALTER TABLE import_items_v2 RENAME TO import_items;
CREATE INDEX import_items_asset ON import_items(session_id, source_key);
```

---

## ADR-018 — `indicatif` and `ctrlc` for the CLI

**Status**: Accepted (Prompt 7, approved by the product owner 2026-10-24)

| Crate | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `indicatif` | 0.18 | MIT | `keepsake-cli` | Progress bars (stderr, terminals only, never with `--json`) |
| `ctrlc` | 3 | MIT / Apache-2.0 | `keepsake-cli` | Ctrl-C on macOS and Ctrl-C / Ctrl-Break / console close on Windows |

Neither is linked into `keepsake-core`. The CLI also uses the existing workspace crates `serde` (config) and `chrono`.

---

## ADR-019 — CLI behaviour

**Status**: Accepted (Prompt 7)

- **Commands**: `init`, `ingest` (`--dry-run`, `--resume`, `--status`, `--list`), `verify`, `search`, `shift-time`, `backup`, `rebuild-catalog`, `probe` (`corpus` is hidden, for developers). The earlier `library …` group and the `ingest start|resume|status|list` subcommands are gone; this supersedes the `library add-volume` mention in ADR-012.
- **Library selection**: `--library`, then `KEEPSAKE_LIBRARY`, then `default_library` in `config.toml` (written by `init`; folder overridable with `KEEPSAKE_CONFIG_DIR`).
- **Output**: plain text with the verdict first; `--json` prints one document on stdout, errors as `{"error": …}` on stderr.
- **Exit status**:

  | Code | Meaning |
  |---|---|
  | 0 | OK |
  | 1 | Error |
  | 2 | Finished with problems: verify found issues, ingest not safe to format, backup failures or unavailable assets, rebuild problems |
  | 130 | Cancelled |
- **Ctrl-C** finishes the current file and stops (exit 130); a second press exits immediately. This changes ingest, which previously aborted mid-file on cancel. The copy engine no longer looks at the cancel flag inside a file; callers check between files.
- **Ingest dry run** uses the same planning code as a real import, but writes nothing. Destinations are described without being registered or created (`ingest::preview_destination`), and the same-disk rules still apply.
- **Cards are not library storage**: `rebuild-catalog` skips volumes of kind `card`, and `verify` lists only volumes that hold catalogued files. This fixes a bug the new CLI exposed: a full rebuild had catalogued the ingest source card.
- **Backup**:
  - Every asset is copied from the mounted volume holding most of its files, keeping relative paths, through the ingest copy path (temporary file, fsync, cache-bypassing read-back, rename without replacing, final re-read). A collision gets ` (2)`.
  - A copy is made only if the source's BLAKE3 equals the catalog's, so damage is never propagated.
  - A file is skipped when the backup already holds a catalogued copy with the same role, content and name.
  - Leftover backup temporaries (`.keepsake-partial-backup`) are removed at the start of the next run.
  - The library goes to `<dest>/.keepsake-library/`: a `VACUUM INTO` catalog snapshot, the registry, recipes and mirrored sidecars, swapped in atomically.
  - The backup folder may not overlap a library volume or the library folder.
- **`shift-time`** selection is paths (files, or folders meaning "everything inside") and/or the search filters; an empty selection or an unknown path is an error. The shift is written to the sidecars of every copy and to the catalog; originals are untouched.
- **Ctrl-C test on Windows** starts the CLI in its own process group and sends `CTRL_BREAK_EVENT` with `GenerateConsoleCtrlEvent` (test code only). If the console cannot deliver it, the test says so and skips; the cancel rule is also covered by core ingest tests.

---

## ADR-020 — Device detection and card memory

**Status**: Accepted (Prompt 8, approved by the product owner 2026-10-24). Supersedes the `WM_DEVICECHANGE` / IOKit wording in ADR-002.

**OS bindings: none added.**
- Windows calls `cfgmgr32` and `kernel32` directly: `CM_Register_Notification`, `GetVolumeInformationW`, `GetVolumeNameForVolumeMountPointW`, `GetDiskFreeSpaceExW`, `DeviceIoControl(IOCTL_STORAGE_QUERY_PROPERTY)`.
- macOS calls the DiskArbitration and CoreFoundation frameworks directly.
- The declarations are hand-written in `keepsake-platform/src/{windows,macos}.rs`, as `keepsake-core` already does for disk space and cache-bypassing reads. Every `unsafe` block has a `SAFETY` comment.
- `CM_NOTIFY_FILTER`'s size is checked by a test.

**Notifications wake a scanner; they are not trusted for details.**
- One thread lists the mounted volumes (drive letters or `/Volumes`) and diffs the result against the last listing.
- Notifications make it list every 0.5 s for 6 s, which covers the delay before a drive letter or mount point appears. Otherwise it lists every 3 s.
- So a missed notification, a card swapped in a reader, or a letter change is still seen. A swap at the same mount appears as a removal followed by an arrival.
- Volumes mounted in folders instead of drive letters (Windows) are not watched.

**Card identity.**
- `card:<fs type>:<fs serial>:<capacity>`. The serial is the FAT/exFAT volume ID on Windows, and the volume UUID on macOS (derived from that serial).
- The hardware serial is recorded but never used to identify a card, because a card reader reports its own serial for every card put in it.
- Consequences:
  - A card reformatted in the camera is a new card. It has nothing old to import.
  - The same card has different keys on Windows and macOS, so a library moved between them meets its cards as new.
  - Without a serial, a card is remembered by its mount path.
- Ingest registers the card's source volume by this key (`PlanOptions::source_id`), so E: today and F: tomorrow are one volume.

**Sony card** means any of `PRIVATE/M4ROOT`, `PRIVATE/AVCHD`, `MP_ROOT`, or `DCIM/nnnMSDCF`, ignoring case. Other volumes are reported as ignored.

**New since last import.**
- After every import or resume of a remembered card, `cards/<id>.json` records the originals now in the library (catalogued, or found already imported) with their path, size and modified time.
- An item is new if it is not in that list or its size or time changed. Counting is a directory listing, with no hashing.
- Failed or unselected items stay new.

**Card memory and presets are files in the library folder** (`cards.json`, `cards/`, `presets.json`):
- written atomically;
- copied into backups' `.keepsake-library`;
- untouched by `rebuild-catalog --fresh`, because they are user state that cannot be rebuilt from the media.

**Automatic import** happens only when all of these hold:
- `keepsake watch --auto-ingest` is running;
- the card is trusted and has an existing preset;
- the card has new items;
- every preset destination folder exists.

Otherwise the watcher emits `auto_ingest_skipped` with the reason. When an import does run:
- It uses the normal ingest path: new items only, verified copies, the same-disk rules, and the card is never written.
- Imports run one at a time; device events wait meanwhile.
- Ctrl-C finishes the current file. `ingest --resume` continues.
- A card pulled mid-import leaves failed assets, which are still counted as new.

**`watch --json`** prints JSON Lines: one event per line, flushed. It starts with `watching` and ends with `stopped`.

**CI.** A `macos-14` job runs clippy and the tests for the whole workspace except the Tauri app. With no LGPL FFmpeg for macOS yet (ADR-005), it sets `KEEPSAKE_SKIP_MEDIA_TOOLS`, so tests that need ExifTool, ffprobe or ffmpeg skip there instead of failing.

---

## ADR-021 — Renditions and the job queue

**Status**: Accepted (Prompt 9, approved by the product owner 2026-10-24)

**Dependencies**

| Crate | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `image` | 0.25 (features `jpeg`, `png`, `tiff` only; no rayon) | MIT / Apache-2.0 | `keepsake-core` | Decode JPEG/PNG/TIFF with EXIF orientation; encode JPEG |
| `fast_image_resize` | 6 (feature `image`) | MIT / Apache-2.0 | `keepsake-core` | SIMD Lanczos3 resizing, several times faster than `image`'s |

Their own dependencies are all permissive: `zune-jpeg`/`zune-core` (MIT/Apache/Zlib), `png`, `tiff`, `fdeflate`, `weezl`, `bytemuck` (MIT/Apache). `tempfile` (already approved) is now also used by the CLI binary, for `renders bench`.

**Minimum Rust raised from 1.77 to 1.90.** The old value was already untrue: `uuid` needs 1.89 and Tauri 1.90. Both new crates need 1.88.

**HEIF goes through the FFmpeg sidecar, not libheif.** This needs no native LGPL libraries linked or shipped, and no vcpkg or Homebrew builds; FFmpeg is already shipped as an LGPL sidecar (ADR-005). It is untested on real `.HIF` files because the corpus has none, and our LGPL FFmpeg cannot write HEIF test files.

**Stills**
- One job (`render.stills`) decodes the source once and makes the 2560 px preview, then the 1024 px thumbnail from the preview, then the 256 px thumbnail from that. Images are never enlarged. Output is JPEG q82 with orientation baked in.
- For a RAW + JPEG pair, the JPEG is decoded.
- RAW-only assets use the largest embedded JPEG (`PreviewImage`, `JpgFromRaw`, `OtherImage`). ExifTool stay-open gives the offset and length, and the bytes are read directly. Sony ARWs carry a 1616×1080 preview, so their previews are 1616 px until a LibRaw decode is added (CLAUDE.md stack; not part of this prompt).
- Videos use the frame at 10 % of the duration, with FFmpeg's display rotation applied and AVCHD segments joined.

**Proxies**
- The spike's settings (ADR-009): `scale=-2:720` (never enlarged), AAC 128 kb/s (stereo), `+faststart`.
- Plus `-g <frame rate>` on every encoder, so the GOP is one second by construction rather than by encoder default. Tests check it with ffprobe.
- Interlaced sources are deinterlaced with `yadif`.
- Encoder order: NVENC (`-preset p4 -b:v 4M`), QSV (`-global_quality 25`), AMF (`-quality balanced -b:v 4M`), Media Foundation (`-q:v 20`), then OpenH264 (`-b:v 4M`), which is always in the LGPL build. VideoToolbox (`-b:v 4M`) is used on macOS.
- The first encoder that passes a 10-frame test encode is used for the rest of the process. `--encoder` or `forced_encoder` overrides it.
- A camera SUB proxy is copied as-is **only if it is H.264** (an A7 IV can record HEVC proxies). The webview never gets HEVC.

**Cache**
- `<cache>/<kind>/<aa>/<source>-<recipe>.<ext>`. The source is the original's BLAKE3 from the catalog, so lookups work offline and identical files share renditions. The recipe is the BLAKE3 of canonical JSON with a version.
- Files are written to `.tmp` and renamed. A row whose file vanished is dropped on lookup, and `set_visible` queues it again.
- Eviction is least recently used first (since ADR-031: previews and proxies before thumbnails). Last-use times are written at most every 10 minutes per rendition.
- A rendition is evictable only if one of its originals is on a mounted volume. Renditions of offline media stay even above the limit, and `renders status` shows them.

**Queue** (catalog schema v4, `jobs` table, generic over `kind`)
- Classes: visible (0), recent (1), backlog (2). Visible is temporary: `set_visible` replaces the set, and jobs fall back to their class.
- Within a class: rank (stills before proxies), then newest capture.
- Retries back off 30 s, then 60 s, then the job fails for good. `Unsupported` (an unrenderable format) fails at once.
- Offline media is deferred 10 minutes without counting an attempt. Running jobs are recovered on start.

**Pauses**
- On battery: Windows `GetSystemPowerStatus`, macOS `IOPSGetProvidingPowerSourceType`, hand-written bindings in `keepsake-platform::power`.
- During an ingest: `ingest::run` keeps `ingest_heartbeat_ms` fresh in `library_meta` every 2 s from its own connection. Workers wait while it is under 10 s old. This works across processes and cannot get stuck after a crash, unlike a lock file.
- Workers finish their current job before pausing or stopping.

**Settings**: `config.toml` moves from the CLI into `keepsake_core::settings`, shared with the app. The `[render]` section has `cache_dir`, `max_bytes` (default 20 GiB), `workers` (default half the threads, 1–4), `proxy_workers` (1) and `pause_on_battery` (true).

**App**: thin Tauri commands `render_status`, `render_set_visible`, `render_lookup`, `render_start` and `render_stop`. `render_start` runs the service on its own thread and emits `render://progress`.

---

## ADR-022 — The main app UI

**Status**: Accepted (Prompt 10, approved by the product owner 2026-10-25)

**Dependencies**

| Dependency | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `ts-rs` | 12 | MIT | `keepsake-app` | TypeScript types generated from the Rust command types |
| `tauri-plugin-dialog` + `@tauri-apps/plugin-dialog` | 2 | MIT / Apache-2.0 | app | Native folder picker (library, destinations) |
| `@playwright/test` | 1.x | Apache-2.0 | UI dev | UI tests, in the browser and against the real app |
| `vitest` | 3.2 | MIT | UI dev | Unit tests. 3.x because Vitest 4+ needs Vite 6.4+, and the UI is on Vite 5 |

The dialog plugin's 3.0 alphas target future Tauri; we pin 2.x.

**Typed bridge.**
- Every command and event type is a Rust type in `src-tauri/src/api.rs`, with `#[derive(TS)]`.
- `cargo test -p keepsake-app` writes `app/ui/src/bindings/*.ts`. These files are checked in, and CI fails if they change.
- The UI calls the app only through `src/api.ts`.
- Commands stay thin: they validate, call core and convert the result. The work is in core.

**Views are snapshots.**
- `view_open(query, sort)` runs one sorted id scan in core (`Browse::ordered_ids`), keeps the ids in app state and returns `{view, count}`. At 300,000 items this takes 0.16–0.27 s in release.
- `view_rows(view, offset, limit)` looks up the ids it needs, so any page, however deep, takes 4–6 ms.
- Selections are index ranges into the snapshot: select-all is `[[0, 300000]]`, not 300,000 ids. Edits resolve the ranges in the app.
- `LIMIT/OFFSET` paging was rejected: missing-values-last ordering cannot use an index, so every deep page re-sorted the whole library (0.4–0.55 s).

**Schema v5** adds to `assets`:
- `primary_name`, `size_bytes` and `is_raw`, kept current by triggers on `files`, so name, size and type sort from an index;
- indexes for every sort and filter.

`SearchQuery` gains lens, minimum rating, RAW, label, event, volume, import session and undated. The calendar uses date ranges rather than `LIKE`, so it can use the date index.

**Connections.**
- Reads share one connection.
- Commands that write (edits, "these are on screen", status polling) open their own. With WAL, reads then never wait behind a slow write. Before this, the status bar's poll blocked grid scrolling for seconds at 300,000 items.
- Core queues the render backlog 2,000 jobs per transaction.
- Cache stats are two indexed SQL queries rather than a scan of every file.

**Edits.**
- Rating, label and keywords apply to the selection; the comment applies to one item. All go through `MetadataService`, which writes the XMP.
- Selections over 50 items run on a background thread and report `edit://progress`.

**Import window.**
- The app runs the device watcher (prompt 8). A Sony card with new items opens or focuses an `import` window.
- `ingest::scan_card` lists the card from the card memory first and quick-hashes only unknown items.
- The pre-check (`check_destinations_for`, plus an example name) writes nothing.
- The import runs on a thread and reports `import://progress` and `import://done`.
- Thumbnails of items still on the card go to `<cache>/card/`, outside the catalog, and are swept after a week. They are never written to the card.

**Security.** The asset protocol's static scope is empty. At runtime the app allows only the rendition cache, so the webview cannot load arbitrary files.

**Dev builds** optimise dependencies (`[profile.dev.package."*"] opt-level = 2`), so the debug app and UI tests are usable on large libraries. Keepsake's own crates stay unoptimised.

**Tests.**
- **Mocked:** Playwright drives the UI in Chromium against `src/mock/backend.ts` (Tauri's `mockIPC`, 300,000 synthetic items). This runs on Windows and macOS; WKWebView cannot be automated, so it is the macOS UI coverage.
- **Real app:** on Windows, Playwright attaches to the app's WebView2 over its debugging port, using a temporary library, real media, fake device events (`KEEPSAKE_FAKE_EVENTS`) and `KEEPSAKE_UI_TEST=1`. That setting allows test destinations on one disk; nothing in the UI can set it.
- **Seeding:** a hidden `keepsake dev seed` fills an empty library with synthetic assets that share 64 cached pictures.

**The spike page is gone.** Its results are in `docs/spikes/playback.md`.

---

## ADR-023 — Viewer, LibRaw sidecar, backup history, Open in

**Status**: Accepted (Prompt 11, approved by the product owner 2026-10-25)

**LibRaw as a sidecar, not a library.**

| Dependency | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| LibRaw `dcraw_emu` (official build) | 0.22.2 | LGPL-2.1 or CDDL-1.0 | sidecar binary in `vendor/libraw` | Full-size RAW decoding for the viewer's 100% zoom |

- Like FFmpeg (ADR-005), it is run as a separate process and never linked, so the LGPL has no effect on Keepsake's binary. Its licence files are shipped beside it.
- The official Windows (x64) and macOS (universal) zips are mirrored unchanged in the `vendor-binaries-v1` release and checked by SHA-256 in the setup scripts:
  - `LibRaw-0.22.2-Win64.zip`: `ac64fa12bb00a7581332d4c6ab918c0533fb3f119d6b668d47a6875410dca948`
  - `LibRaw-0.22.2-macOS.zip`: `46e9cec8798419775df1411cc4554bb023e003509ff44b4057fd3b84eb55a517`
- Windows ARM64 runs the x64 build under emulation; LibRaw publishes no ARM64 binary.
- The command is `dcraw_emu -w -o 1 -q 3 -Z - <file>`: camera white balance, sRGB, AHD demosaic, a PPM on stdout. A 12 MP ARW decodes in about 1.3 s.
- Thumbnails and previews still come from the RAW's embedded JPEG (prompt 9). LibRaw runs only when someone zooms to 100% or picks RAW in the JPEG | RAW toggle.
- Rust bindings to LibRaw (`libraw-rs` and similar) were rejected: they link LibRaw into the binary, and need a C++ toolchain on every build machine.

**Full-size renditions.**
- `Variant::Full` (JPEG, PNG, TIFF, HEIF) and `Variant::FullRaw` (LibRaw) are renditions like any other: content-addressed in the cache, JPEG quality 92, orientation applied, evicted by the same LRU.
- They are made on demand by `render::full::full_image`, never in the background queue.
- HEIF is decoded by the FFmpeg sidecar at full resolution.

**Video in the viewer.**
- The viewer plays the proxy.
- `video_info` (ffprobe) gives the frame rate and start timecode. The timecode on screen is the start timecode plus the frame on screen, drop-frame aware (`;` before the frames).
- Frame stepping seeks to the middle of the next frame, so rounding never lands on the wrong one.

**Time shift.**
- `select::shift_for(reference, correct)` gives the offset that makes the reference read the correct time. It compares whole seconds, as people see times: a photo at 13:02:11.6 told it was 14:02:11 moves by exactly one hour.
- `MetadataService::shift_capture_time` applies the offset; the dialog previews it first. Only the catalog and XMP sidecars change.

**Backup and verify history: `<library>/history.json`.**
- A library file, not a catalog table: it cannot be rebuilt from media, so it must survive `rebuild-catalog --fresh`, and it is included in backups.
- The newest 500 runs are kept. The CLI's `backup` and `verify` record there too.
- "Last verified" for a destination is the newest verify of its volume that had no problems and was not stopped.

**Open in, without a dependency.**
- `[open.apps]` in `config.toml` maps a lower-case extension to a program, for example `arw = 'C:\Program Files\…\Editor.exe'`. Types not listed use the system default: `explorer <file>` on Windows, `open <file>` on macOS (`open -a <App>` for an `.app` name).
- The `opener` crate and `tauri-plugin-opener` were not needed for this.
- The file is only handed over; Keepsake does not watch or change it.

**Settings.**
- Cache folder, size limit, image and video workers, and pause-on-battery are saved to `config.toml`. The render service then restarts.
- Each service run has its own stop flag, so the new service starts while the old one finishes its current job; claiming jobs is atomic, so two running briefly is safe.
- After the cache moves, `Cache::remove_files` can delete the old folder's thumbnails, previews, proxies, card thumbnails and temporaries. It touches only those sub-folders, never anything else in that folder.

---

## ADR-024 — Hardening for 0.1.0: tools, logs, safety audit, scale, accessibility

**Status**: Accepted (Prompt 12, approved by the product owner 2026-10-26)

**Dependency**

| Dependency | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `@axe-core/playwright` | 4.x | MPL-2.0 | UI tests only (not shipped) | Automated WCAG 2.1 A/AA checks (contrast, labels, roles) on every screen |

**The installed app finds its tools.**
- Before this, the app looked for ExifTool, FFmpeg and LibRaw only in a `vendor/` folder near the source, so an installed copy found none.
- The installer now lays its resources out like `vendor/` (`tauri.windows.conf.json`), and the app registers its resource folder with core at start-up (`probe::tools::set_bundled`).
- `keepsake-app --self-check <file>` finds and runs every tool. The release smoke test runs it on the installed app.
- LibRaw and the FFmpeg licence are bundled. The release jobs use the setup script (`-Arch ARM64` for the cross build).
- The release is created as a **draft**, so a person checks it before publishing.

**Logs and crash reports stay local.**
- One log file per run in the OS log folder (`%LOCALAPPDATA%\keepsake\logs`, `~/Library/Logs/keepsake`): the newest 10 kept, 10 MB each at most. Written by a `tracing` layer over a plain file, with no new dependency.
- A panic hook writes `crash-<time>-<pid>.txt` with a backtrace. The app shows a one-time notice at the next start.
- UI errors (render failures, uncaught exceptions, unhandled promises) go to the same log, and render failures show an error screen.
- "Copy diagnostic report" puts a plain-text report on the clipboard: version, OS, tools, library counts, settings, the last crash and 200 log lines, with the home folder shown as `~`.
- Nothing is ever sent anywhere; there is no telemetry.

**The safety audit is a test.** `docs/SAFETY.md` lists every code path that writes to disk. `safety_audit_tests.rs` scans the code for anything that can write and fails on a write in a function SAFETY.md does not name. Two tests lock a card and a read-only volume at the OS level and run every reading path against them.

**Scale: 300,000 items** (release build, AMD Ryzen 7 7735HS; `docs/PERFORMANCE.md`).
- The sidebar's per-volume count now uses a partial index (schema v6): 1.9 s → 31 ms.
- The calendar computes counts and covers in one pass: with a word filter, 1.8 s → 63 ms.
- Camera and lens lists are fetched once, not with every view; they had held up the next search.
- Reads use a small pool of connections (WAL lets readers run side by side), so a 300,000-item view never holds up the calendar.
- The years calendar uses index range counts and seeks; browsing word filters are `seq IN (matches)`.
- Typing pause 80 ms (was 250); a new view opens on the next turn of the event loop (was 120 ms).

**Accessibility.**
- Lists use roving focus: the focused tile or row has keyboard focus and a spoken description.
- Dialogs keep Tab inside and return focus when they close.
- The calendar keeps focus when moving between levels. Enter on a cell opens one level, not two.
- Tests use the keyboard alone for every MVP flow; axe checks every screen in both themes.


## ADR-025 — Folders already on disk are added in place, read-only

**Status**: Accepted (2026-10-28). No new dependency.

**Context.** A first-time user with years of photos already sorted on a drive (`E:\Pictures\2025`, about 10,000 files and 246 GB) created a library and saw nothing. A library filled only through a card import, which copies files to another drive. There was no way to add a folder without copying it.

**Decision.**
- **Add, don't copy.** `rebuild::add_folder` registers the folder as a volume and catalogues it with the rebuild path, which already reads Lightroom and digiKam `.xmp` and probes dates. The UI is a Folders screen (under Tools), plus "Add a folder…" on the empty library. The CLI has `keepsake add-folder`.
- **Read-only, always.** A folder added in place is recorded `read_only`, so every edit's sidecar goes to the library's mirror and nothing is written into the folder. That includes the hidden writability probe file. Case sensitivity is found by looking the folder up with its name's case swapped. Users' own folders, often managed by Lightroom, stay exactly as they were.
- **No double counting.** A folder inside, or holding, a folder already in the library is refused. A folder inside the library folder is refused. Adding the same folder again scans it again under the same volume, keeping its edits.
- **Keepsake's own files are left out.** A library made inside the photo folder (as in the case above) has its `catalog.db`, `sidecars/`, `recipes/` and so on skipped by name (`library::LIBRARY_ENTRIES`), wherever such a library is found, but not the photos beside them. In the cache folder only Keepsake's own sub-folders (`thumbnail`, `preview`, `proxy`, `export`, `card`, `.tmp`) are left out: a cache folder set to a photo folder still has its photos added. The app, `add-folder` and `rebuild-catalog` pass the cache folder.
- **All or nothing.** The scan reads and hashes everything first, and is stoppable between files. It saves in one transaction, and registers the volume only after that. A stopped scan leaves the library unchanged. *Superseded by ADR-028: adding a folder now saves as it goes and resumes.*
- **One long job at a time.** The app runs it as the maintenance job (shared with backup and verify) and reports on `maint://progress` (kind `folder`), then `folder://done`. Thumbnails are queued afterwards.

**Not done.**
- No watching of added folders for changes; "Scan again" is manual.
- A volume cannot be removed from the library yet.
- A rescan hashes every file again, even when nothing changed.

## ADR-026 — Open in: several applications per file type, and a menu

**Status**: Accepted (2026-10-29). No new dependency.

**Context.** A user edits photos in both Photoshop and Topaz Photo. "Open in" (ADR-023) allowed one application per file type, used by Ctrl+O and the Open in… button.

**Decision.**
- `[open.apps]` values may be a list: `arw = ['…\Photoshop.exe', '…\Topaz Photo.exe']`. The first is the default (Ctrl+O). One application is still written as a plain string, so earlier files read and write unchanged (`settings::OpenApps`, untagged).
- **Open in…** in the inspector and the viewer is a menu: the applications set for the item's type, then "System default". The menu is a WAI-ARIA menu button: arrows, Home/End, Enter, Escape (which does not close the viewer).
- `open_choices(id, member)` lists them; `open_external(id, member, app)` takes `None` (the default), `""` (the system default) or one of the applications set for the type. Any other program is refused, so the UI cannot start an arbitrary program.
- Settings keeps one row per application. Several rows for a type make its list, in order. A row may name several types (`arw, jpg, dng`).

**Not done.** Reordering rows in Settings (remove and add again); a per-item "remember my choice".

## ADR-027 — Every card imports by itself, into year › month › day

**Status**: Accepted (2026-10-30, product owner: one destination, `E:\Pictures`; every camera card). No new dependency.

**Context.** The owner keeps photos in `E:\Pictures\<year>\<Month>\<year-month-day>\` and wants an inserted card copied there with no questions, making folders as needed.

**Decision.**
- **Setting** `[import] auto, destination, template` (Settings → When a card is inserted). The default layout is `{yyyy}/{month}/{yyyy}-{mm}-{dd}/{orig}`, using a new template token, `{month}` (English month name).
- **The import window does it.** When a card with new items arrives and the setting is on, the window opens in automatic mode. It takes the destination and layout from Settings and selects every new item. It starts as soon as the usual pre-check passes (space, same-disk rule). If the check fails (the drive is not connected, say), it stops and says why. The user sees progress and the result as for any import; nothing runs unseen.
- **Into a folder added in place.** `destination_volume` reuses the volume already in the library for that folder. It keeps its id, name and read-only flag, so the files join the same folder tree and new sidecars go to the library's mirror. The import only adds new files and folders. This changes ADR-025's "never written": a folder added in place is written to only when it is chosen as an import destination. A destination inside, or holding, a folder already in the library is refused, so nothing is catalogued twice.
- **One copy.** With one destination the card is never reported safe to format. The owner chose this; a second destination remains possible in the import window.

**Not done.** Choosing a second automatic destination in Settings; a notification outside the app window.

## ADR-028 — Adding a folder saves as it goes, 20 files at a time, and resumes

**Status**: Accepted (2026-10-31, product owner: "batch every 20 files", "update the UI immediately and keep on updating as files are added"). No new dependency. Supersedes ADR-025's "all or nothing".

**Context.** The owner added `\\MYCLOUD-92LNT0\aelkays\Photos-OldAcer\2010` (about 10,600 files on a network drive). The scan read every file over the network, then probed them all, and saved only at the very end in one transaction. When it did not finish, nothing at all was kept: the folder never appeared in the tree, and each new try started from the first file. Smaller folders from the same drive (1 and 218 items) went in fine.

**Decision.**
- **Registered first.** `add_folder` registers the folder (`volumes.json` and the catalog's volume row) before it reads any file, so it is in the library, the tree and the Folders screen at once, and stays there if the scan stops.
- **Saved in batches.** `RebuildOptions::batch_files` (`BATCH_FILES` = 20, used by the app and `keepsake add-folder`): items are hashed and probed one batch at a time, and each batch is written in its own short transaction (other writers, such as the thumbnail service, wait at most one batch). A batch holds whole items, so a RAW + JPEG pair or a clip's files are never split. Stopping keeps the batch in hand.
- **Resume by comparing.** No separate checkpoint file: a file already in the catalog for this folder with the same size and modification time (and the same sidecar) is not read again. Running the add again therefore carries on where it stopped, and "Scan again" re-reads only new and changed files. Files no longer in the folder are removed at the end, once every file was seen.
- **Live views.** The app sends `folder://saved` (items and files saved so far) on registration and after every batch. The tree, counts and Folders screen refresh on each; the grid's view is re-opened at most every 3 s, and not while something is selected or the viewer is open (that would lose the selection), so it catches up at the end.
- **Sequences.** Bursts and brackets are found once at the end across the whole folder, from what each batch's probe saw (`ProbeReport::frames`). Time-zone borrowing between neighbouring photos (`capture::borrow_offsets`) works within a batch.
- **Rebuilding the catalog** (`rebuild-catalog`, `rebuild_library`) keeps one transaction and reads every file: it is a recovery tool and must not trust the rows it is replacing.

**Trade-off.** A scan that stops leaves the folder partly catalogued. The Folders screen and the CLI say so and that adding it again carries on.

**Not done.** Resuming without listing the folder again (the listing is quick next to reading); a batch size setting.

## ADR-029 — Folders added in place are fingerprinted in the background

**Status**: Accepted (2026-10-31, product owner: "Yes, do it here" to "make adding a folder skip the full read and make the full fingerprints later in the background"). No new dependency.

**Context.** The NAS folder `2019` holds 13,587 RAW files, 598 GB. Adding a folder read every byte to make each file's BLAKE3, which at the 25-30 MB/s the drive gives is 5-6 hours before the folder is fully in the library, even with batches (ADR-028).

**Decision.**
- **Quick read on add.** A batched add (`RebuildOptions::batch_files`: the app and `keepsake add-folder`) reads only each file's quick hash (xxh3 of its size, first MiB and last MiB), about 27 GB for `2019`. The file is saved with a stand-in key, `FileHash::Pending`, made from its volume, path, size and quick hash, so it is unique and never equals a real BLAKE3.
- **Schema v7.** `files.fingerprinted` (0 or 1, default 1, so every existing row is unchanged); `blake3` holds the stand-in key while it is 0. In code `File::hash` is a `FileHash` (`Full` or `Pending`): `key()` names renditions, and anything that checks content must use `full()`, so the compiler finds every such place.
- **Background job.** `fingerprint::JOB_FINGERPRINT`, one job per asset on the persistent job queue, run by one extra worker in the render service (the same pauses: on battery, during an import). It checks the file is still the catalogued one (size, modification time, quick hash; before and after reading), reads it in full and stores its BLAKE3 (`Files::set_fingerprint`). A changed file is reported and left for a rescan; a disconnected drive defers the job. `render::enqueue_backlog` (app start, after every add) queues the jobs.
- **Thumbnails.** Renditions are cached under the stand-in key from the start, and move to the real key when the fingerprint is stored (one `UPDATE` of `renditions.source_hash`). If the same content was already rendered under the real key, that one wins. *Amended by ADR-034:* the files are renamed to the new key as well, and the losers removed.
- **Content checks.** Duplicate detection (`by_hash`, "already in the library" for card imports) only matches real fingerprints. Verify checks an unfingerprinted file by size and quick hash and reports it as "changed since added" if they differ; its report counts such files. Backup copies an unfingerprinted file only if its quick hash still matches, and stores the fingerprint it computed while copying, for the source and the copy.
- **Unchanged:** card ingest, `rebuild-catalog` and an add without batches still read every file in full.

**Trade-off.** Until its fingerprint is made, a file's middle is unchecked: damage there between adding and fingerprinting would go into the fingerprint. The window is the background pass (hours for a big NAS folder); the quick hash and size are checked throughout.

**Not done.** Several fingerprint workers (one is enough for one network drive); a setting to fingerprint on add.

---

## ADR-030 — Library report: what counts, and per-asset file totals in the catalog

**Status**: Accepted (2026-11-01, product owner: "under tools I would like to add a report on the total number of pictures … by date, year, camera type, lens, file type … amount of total storage they take on disk"). No new dependency; the app's capability now also allows the dialog plugin's save dialog (`dialog:allow-save`), for Export to CSV.

**Context.** The library is large (one year of RAW on the network drive is about 600 GB, hundreds of thousands of files overall). The report must come from the catalog, never the media, and stay quick. A first version joined `files` to `assets` in SQL; at 300,000 items it took 12 s, because every row needed a random lookup (a 300 MB catalog against SQLite's 2 MB page cache).

**Decision.**
- **Counting.** An item is an asset, so a RAW+JPEG pair is one photo. Files and bytes count every file of the item (both halves, sidecars, segments), one copy each: copies on other drives share the BLAKE3 key and count once. A file not fingerprinted yet (ADR-029) has a stand-in key unique to its place, so it counts on its own until its fingerprint is known. Files on unplugged drives count. The **Drive** table is the exception: every copy on each drive.
- **Schema v8.** `assets.file_count` and `assets.file_bytes`, kept by three triggers on `files` (insert, delete, update of size, key or asset), like `assets.size_bytes` (v6), and filled for existing assets by the migration. Date, camera and lens breakdowns are then one scan of `assets` (summed per day, camera and lens, then rolled up).
- **File types and drives** are one scan of `files` each, with no join to `assets`, so they give items (distinct assets) without the photo/video split. A pair counts under both of its extensions.
- **Unknown.** A missing date, camera, lens (blank counts as missing) or extension is `None` in core and `Unknown` on screen and in the CSV, listed last.
- **CSV.** One file, a `Breakdown` column naming each table, raw bytes and a readable size, UTF-8 with a byte-order mark for Excel, CRLF line ends. A group starting with `=`, `+`, `-` or `@` gets a `'` so a spreadsheet does not read it as a formula.

**Measured** (300,000 items, release, `scale_tests.rs`): see `docs/PERFORMANCE.md`.

**Not done.** Filters on the report (it covers the whole library); charts; lens make. The photo/video split for file types and drives would need the join (about 1.3 s more each at 300,000).

---

## ADR-031 — A full cache keeps the thumbnails

**Status**: Accepted (2026-11-01, product owner: "Yes, fix it", after Keepsake showed no pictures and no folder tree on a 129,000-item library).

**Context.** The 20 GiB default cache cannot hold a large library's renditions. Measured on the product owner's library (129,127 items): 3.4 GB of thumbnails for 75,000 items, 9.5 GB of previews for 37,600, 7.5 GB of proxies for 131 videos, with 58,000 items still queued. Background work made every rendition of every item, and pure least-recently-used eviction then removed the oldest ones, the thumbnails of the newest photos, which the grid shows first. The grid queued them again and the cycle repeated. Each eviction pass held the catalog for 2–7 s on the USB hard disk, and every new catalog connection wrote a version stamp that waited behind it, so the window took 63 s to start and the sidebar and grid stayed empty.

**Decision.**
- **Eviction order.** Previews and proxies first, then thumbnails, each least recently used first. Thumbnails are small (about 46 KB) and the grid needs every one; previews and proxies are large and made again when the item is opened.
- **Room after a trim.** Once the cache is over its limit, the render service trims it to 90% of the limit (`EVICT_TO_PCT`), so a pass is not due again after one more file. `keepsake renders evict` still trims to the limit itself.
- **Full cache, thumbnails only.** While the cache is above 80% of its limit (`FULL_PCT`, checked at each trim), jobs not on screen make the two thumbnails and no preview or proxy. The job counts as done.
- **Opening makes the rest.** The viewer asks for a missing photo preview the way it already asked for a missing video proxy (`render_set_visible`, on-screen priority, then it looks again every 2 s). On-screen jobs always make every rendition.
- **No write to open a connection.** `Library::open_catalog` writes the library stamp only when it is missing or from another version. The app opens a connection for most reads, and the write had to wait for the background work's writes.

**Not done.** A smarter default limit (from the library's size or the free space); eviction that reads only the rows it needs instead of all of them.

---

## ADR-032 — Thumbnails before fingerprints, and from a camera JPEG's built-in preview

**Status**: Accepted (2026-11-02, product owner: "Yes, do both", after asking how to speed up thumbnails that would take days).

**Context.** On the product owner's library, kept on a network drive (a MyCloud NAS, about 36 MB/s), the app made about 29 thumbnails a minute, with 57,000 photos still to do (about 33 hours). `keepsake renders bench` on the same files copied to the local disk made 323 JPEGs or 527 RAWs a minute with 4 workers, so the CPU was not the limit. The fingerprint worker (ADR-029) was reading 52,000 files in full at the same time, a 48 MB RAW taking 1.4 s, and took the drive from the thumbnail workers; listing one folder took over two minutes. Camera JPEGs were also read in full (an 18.6 MB A7 IV JPEG) to make two thumbnails, though they carry a 1616×1080 preview of 185 KB.

**Decision.**
- **Fingerprints wait.** The fingerprint worker claims a job only while no thumbnail or preview job is ready to run (`jobs().next(["render.stills"])`); otherwise it looks again every 5 s. Fingerprints serve duplicate checks and backups, which can wait; the grid cannot. Jobs deferred for an offline drive are not ready, so they never hold fingerprints back.
- **Built-in preview for thumbnails alone.** When a job makes only thumbnails (a full cache, ADR-031) and the photo is a JPEG with an MPF preview (CIPA DC-007, written by Sony and most other cameras) of at least 1024 px, the thumbnails are made from it: the first 256 KB of the file and the preview are read, not the whole file. The main picture's EXIF orientation is applied. Anything unusual (no MPF, a preview too small, an index past the end, a preview that does not decode) falls back to the whole file. The viewer's preview is still made from the whole picture. Parsed in-house (about 80 lines); no dependency.

**Measured.** Corpus: 59 of 1,010 JPEGs have a built-in preview (camera originals; edited exports have none), and every one matches the whole picture in shape, orientation and content (`corpus_jpeg_built_in_previews_match_the_picture`).

**Not done.** More workers would not help on a single-disk network drive. Edited JPEGs (no built-in preview) are still read in full.

---

## ADR-033 — A headless thumbnail backfill in saved batches

**Status**: Accepted (2026-11-05, product owner asked for a program with no UI that makes every missing thumbnail in batches of 100, commits each batch, and resumes after a crash or a bad file).

**Context.** The app's render queue (ADR-021) already makes thumbnails in the background, but only while the app runs, one job per asset with a write per job, and every `render.stills` job also makes a 2560 px preview. On the product owner's network-share library many files fail (ARWs with no embedded preview, files that do not decode), and the logs show "slow catalog write" warnings while the app works.

**Decision.**
- **A `keepsake renders thumbnails` subcommand**, not a new binary: the CLI already resolves the library and settings, finds the tools, handles Ctrl-C and exit codes, and ships with the app. The logic is in `keepsake_core::render::backfill`.
- **Its own walk, not the job queue.** It follows `assets.seq` from a position saved in `library_meta` (`render.backfill.cursor`). The queue's claims and completions are one write per job, and its order (on screen, recent, newest first) changes as the app runs; a seq walk is stable and its position is one number.
- **One transaction per batch.** Thumbnails are written to the cache first; then a single write records the batch's rendition rows and the new position. A killed run loses at most one batch, whose files are replaced next time (the cache is content-addressed).
- **Thumbnails only** (`Thumb1024`, `Thumb256`), using a camera JPEG's built-in preview (ADR-032); previews are left to the app.
- **Bad files are passed** and reported; a batch where every asset is offline stops the run before its position is saved (a share that dropped would otherwise be walked past in seconds), unless `--skip-offline`. At the end the position stays put; `--restart` walks again to retry failures.

**Not done.** It does not evict: the app's render service trims the cache to its limit as usual. It does not mark the app's queued `render.stills` jobs done; they find the thumbnails and make only the preview.

---

## ADR-034 — A re-keyed rendition's file moves with its row

**Status**: Accepted (2026-11-06, bug fix; amends the Thumbnails bullet of ADR-029). No new dependency, no schema change.

**Context.** ADR-029 moved a source's renditions to its real BLAKE3 with one `UPDATE` of `renditions.source_hash`, and each row kept its file path. But the cache is content-addressed: a rendition's file is named `<kind>/<aa>/<source hash>-<recipe hash>.<ext>`. The grid builds that name from the item's hash without asking the catalog (`convert::cached`, so a 300,000-item grid needs no per-tile query), so after fingerprinting it looked for a file that was never there and showed a blank tile. `Cache::find` trusted the row's `rel_path`, so it reported the thumbnail as present and nothing made it again. On the product owner's library 100,857 thumbnail rows (50,430 photos) were misnamed, with 11,919 files still to fingerprint.

**Decision.**
- **The file follows the row.** After `Files::set_fingerprint` (the catalog cannot see the cache folder), the fingerprint job calls `Cache::move_source(old, new)`: each rendition now under the new key is renamed to its content-addressed name and its row updated. If a file already has that name (the same content made under the real key), the old-named file is removed and the row points at the existing one. Rows left under the stand-in key (the `UPDATE OR IGNORE` losers) are removed with their files; before, they were never evicted (no original has the stand-in key, so they counted as offline media).
- **Crash order.** File first, then row. A crash between the two leaves a row whose `rel_path` is not its content-addressed name, which the two checks below put right. A failed move does not fail the fingerprint.
- **Repair.** `Cache::repair_names` finds rows whose `rel_path` is not `<kind>/<aa>/<source>-<recipe>.*` (one SQL scan), in batches of 500 by id, renames each file (or drops the row when the file is gone) and writes each batch in one short transaction, so the app keeps working meanwhile. The render service runs it before its workers start (app start, `keepsake renders run`), and `keepsake renders repair` runs it on demand. When it renamed anything the app reloads every grid page on screen (`render://thumbs` with `all: true`); a finished fingerprint job reloads its item's tiles.
- **`find` checks the name.** A row whose `rel_path` is not the name computed from the source and recipe is moved first; if that fails it counts as missing, so the item is rendered again.
- **Never someone else's file.** A misnamed row whose `rel_path` is another row's correctly named file is dropped without touching that file.

**Trade-off.** One scan of `renditions` at each service start (milliseconds for a few hundred thousand rows when nothing is misnamed); a first repair of 100,000 files takes as long as 100,000 renames on that disk.

## ADR-035 — On-device AI: content tags and same-day duplicates

**Status**: Accepted (2026-11-07, product owner: chose "SigLIP 2 base", "ort + ONNX Runtime", "Fixed list for now" and "Mark 'not kept'", then "Yes, download all" for the development downloads). ADR-033 and ADR-034 are taken by open pull requests.

**Context.** The product owner wants a small model running on their own computer (no cloud) to (1) find exact and near-identical photos taken on the same day (bursts, re-shoots, a shot saved twice) and pick one to keep, and (2) tag photos by what they show, searchable and removable. SPEC v2 lists on-device tagging; schema v1 already had `asset_tags.source = 'ai'` with a confidence, and the XMP writer a `keepsake:AITags` bag.

**Decision.**
- **One model for both: SigLIP 2 base, patch 16, 224 px** (google/siglip2-base-patch16-224, **Apache-2.0**), the ONNX image encoder from onnx-community/siglip2-base-patch16-224-ONNX at revision `ba1f3b08` (`vision_model.onnx`, fp32, 371,807,752 bytes, SHA-256 `c0573e3f…bcad`, BLAKE3 `2bc84d1b…856b`). Its 768-number image vectors give near-duplicate similarity, and zero-shot scores against a tag list give tags. OpenAI CLIP was not chosen: the licence of its weights is unconfirmed (the MIT licence covers the code). Apple MobileCLIP weights are for research only.
- **fp32, not int8.** Measured per photo on the product owner's laptop (Ryzen 7 7735HS, integrated Radeon): fp32 takes 80 ms on the GPU (DirectML) and 120 ms on the CPU; int8 takes 300 ms on the GPU and 72 ms on the CPU. fp32 on the GPU leaves the CPU to the thumbnail workers, so 100,000 photos are about 2.2 hours of one-off background work. The download is 372 MB, twice the 190 MB estimated in the proposal (that figure was fp16).
- **Runtime: ONNX Runtime, loaded at run time, never linked**, through the `ort` crate's `load-dynamic` feature. Windows (x64, ARM64): Microsoft.ML.OnnxRuntime.DirectML **1.24.4** and Microsoft.AI.DirectML **1.15.4** (NuGet). DirectML is used when it works; otherwise the CPU, with half the cores. macOS (Apple Silicon): ONNX Runtime **1.31.1**, whose CoreML provider is tried first. `ort` 2.0.0-rc.15 needs ONNX Runtime 1.17 or later. Microsoft stopped the DirectML build at 1.24 (Windows ML replaces it), so a later update may move Windows to Windows ML.
- **Where the files come from.** ONNX Runtime goes in `vendor/onnxruntime/` (setup scripts, pinned by SHA-256) and in the Windows installer's resources. The model is **never committed or bundled**: Settings → On-device AI (or `keepsake ai install`) downloads it into the user's cache folder (`%LOCALAPPDATA%\keepsake\models\siglip2-b16-224\`, `~/Library/Caches/keepsake/models/…`) with the operating system's own `curl` (in Windows 10+ and macOS), so no HTTP crate is added, and keeps it only if its BLAKE3 matches. Developers get it in `vendor/models/` with `setup.ps1 -WithAi` / `setup.sh --with-ai`. These downloads come from their upstream hosts (NuGet, GitHub, Hugging Face) pinned by checksum. They are **not yet on the `vendor-binaries` mirror** (ADR-005): mirroring them needs the product owner's go-ahead to upload release assets.
- **Tags: a fixed list.** `ai/labels.tsv` (102 tags, each with one or more English phrases). Its text vectors were made once with the model's text half by `scripts/make-label-vectors.py`, a developer tool run in a throwaway Python environment, and are committed as `labels-siglip2-b16-224.bin` (82 KB, int8). The app therefore needs neither the 1.1 GB text model nor a tokenizer. The vector file carries a copy of the list it was made from, and loading refuses a mismatch. A tag's probability is SigLIP's own `sigmoid(112.67·cos − 16.77)` (the model's trained `logit_scale` and `logit_bias`, read from the original weights). A photo gets at most 6 tags, each at 0.02 or above: on a sample of the library the right tag scored 0.02–0.6 and the rest below 0.01. Changing the list or the cut-off re-scores the stored vectors (`keepsake ai retag`) without running the model again.
- **Whole folders, a progress window, and batched saves** (product owner, 7 Nov 2026: "I want to speed the duplicate and tagging processes so in addition to running them for one day at a time, I want to be able to run it at a top level folder tree and it traverses the tree and tags, I would like to see a window showing progress").
  - The folder tree's right-click menu has **Find duplicates** and **Tag photos** too. They cover the folder and every folder below it (the drive itself: all of it). `ai::Target` is a date range or a folder, and both are a library search (`SearchQuery` with dates, or volume and folder). `Ai::matching` and `Jobs::pending_matching` count over it.
  - A window in the corner shows "Tagging Photos A › 2016", a progress bar and "n of m done…". It has **Stop** (drops the folder's queued jobs; what was done stays) and **Hide** (a small button in the corner brings it back). When done it shows **Close**, and **Show duplicates** after Find duplicates. The library stays usable meanwhile.
  - **Speed:** each AI job used to take three catalog writes: claim, save, mark done. On the USB drive a write waited 2–12 s behind thumbnail and proxy writes. The AI worker now claims up to 32 jobs in one write, works them out (`ai::analyze::prepare`), then saves the results and marks the jobs done in one more write (`ai::analyze::save`). That is two writes per 32 photos instead of 96. A job that cannot finish (no thumbnail yet, drive offline) is deferred or failed one by one, as before.
- **A bigger model was tried and not adopted; best guesses instead** (product owner, 7 Nov 2026: "tagging is still very poor we need a stronger AI to perform this tagging...I am getting less than 50% of pics tagged"). The product owner chose to try SigLIP 2 Large and switch only if it scored clearly better, and agreed to best-guess tags.
  - **Tried:** google/siglip2-large-patch16-256 (Apache-2.0), the fp16 ONNX image encoder from onnx-community/siglip2-large-patch16-256-ONNX at revision `c03fb63d` (632,433,061 bytes, SHA-256 `f7f71938…fd1a`), with its own `logit_scale` 108.05 and `logit_bias` −16.35. It was downloaded only into a developer's scratch folder, never into the app.
  - **Measured on 300 random photos of the library** (CPU):
    - At the 0.02 cut-off, Large gave a sure tag to 233 photos and the base model to 247.
    - On 24 photos neither tagged, the best guess was right about 20 times with Large and 21 with base.
    - Large took 0.65 s per photo against 0.22 s.
    - So Large is not clearly better on this library, and it is three times slower. The model is unchanged, and so are the dependencies.
  - **What was wrong:** the cut-off. SigLIP's probabilities for short phrases are low, and the right tag often ranked first just under 0.02.
  - **Best guesses:** a photo with no tag at 0.02 now gets its best guess, plus the second when it is at least half as likely, down to 0.002 (`labels::GUESS_MIN_PROB`).
    - Coverage of the 300 rose from 247 to 296.
    - The 24 that had none all get a tag, and 23 of those are right.
    - The inspector shows how sure each tag is, and ✕ removes a wrong guess for good.
  - **New tags** the sample showed were missing: Moon, Mosque, Helicopter and Squirrel, for 110 in all. Tag list version 3, so earlier tagged photos are re-tagged from their stored analysis.
- **A tag list in the toolbar** (same day: "would be good to have a dropdown of tags at top of screen"). "Any tag" lists every keyword and AI tag in the library, most used first, with its count. Choosing one shows only the items with it or a tag below it (`SearchQuery.tag`, `Tags::counts`; `Facets.tags`).
- **People were missed; tags now score their best phrase** (product owner, 7 Nov 2026: "a simple picture contains a person or face and your AI model is failing maybe we need to change the model with a better one").
  - **Found:** the model sees people well, but the scoring hid it. Each tag averaged its phrases into one vector and short phrases such as "a photo of people." score low with SigLIP. On 48 photos from the library (15 with people), no photo got People, and 8 of the 15 got no tag at all. A woman posing in a studio scored 0.0015 for People against "a woman posing for a photo shoot" at 0.55.
  - **Changed:**
    - A tag now scores its best-matching phrase, and the people tags have many more phrases (a man, a woman, a girl, a family, a newborn baby, a headshot, …).
    - An optional third column in `labels.tsv` names a tag it also gives: Portrait, Group photo, Selfie, Baby, Child, Crowd and Police give People.
    - 4 new tags (Climbing, Cave, Coin, Police), for 106 in all.
    - The vector file is format 2 (`KSLV2`): one int8 vector per phrase, 189 KB.
  - **Result on the same 48 photos:** 12 of the 15 people photos get People. The other 3 get Birthday, Wedding or Climbing. None of the 33 others gets People, and planes, cats, dogs and buildings keep their tags. The cut-off (0.02) and the 6-tag limit are unchanged.
  - **The model is kept:** no new download or dependency. A face detector (needed later for face clustering) would make People surer still; it is a separate decision.
  - **Re-tagging:** schema v11 (migration 0011) adds `ai_analysis.tag_list`, the tag-list version the tags came from (`labels::LIST_VERSION`, now 2; rows tagged before are 1). Tag photos counts a photo tagged with an older list as not done and re-tags it from its stored analysis (no thumbnail, no model run); `keepsake ai retag` re-tags every tagged photo.
  - `keepsake ai explain <picture>` prints every tag's score for one picture, to check why a tag was or was not given.
- **Tag photos answers at once** (same request: "when menu is selected, there is no indication of anything happening"). Queueing a range waited on the catalog, which takes seconds on the USB drive, with nothing on screen. Now the menu closes at once and the status bar shows "July 2026: Getting ready to tag…" with a spinner, then "Tagging: n of m done…". A failure (AI off, say) stays in the status bar until dismissed. Find duplicates, which still waits to open the Duplicates screen, shows "Working…" in the menu.
- **Finding duplicates and tagging are separate** (product owner, same day: "let us separate finding duplicates from tags, they should be separate functions runs separately").
  - The date's right-click menu has **Find duplicates** and **Tag photos**.
  - **Find duplicates** queues `ai.analyze` jobs for the range's RAW photos. They store the embedding and hash and give no tags; then the Duplicates screen opens on the range.
  - **Tag photos** queues `ai.tag` jobs for every item of the range and stays in the library. The status bar shows "July 2026: Tagging: n of m done…", and the inspector refreshes when it ends.
  - An item already analysed is not analysed again: tagging it scores its stored embedding (no thumbnail, no model run), and finding duplicates for a tagged item does nothing more.
  - Schema v10 (migration 0010) adds `ai_analysis.tagged`; rows from v9 were tagged. `ai::analyze::Purpose` names the two tasks. `keepsake ai run` finds duplicates, and `--tags` tags.
- **Duplicates: RAW photos only** (product owner, same day: "Only determine duplicates in RAW format, a picture that has the same name as a raw file with a jpg extension is not a duplicate, it is an edited copy"). Only items with a RAW file (`assets.is_raw`) are compared, so JPEG-only photos, including edited JPEGs named like their RAW, are never grouped, and neither are videos. A RAW + JPEG pair is one item. AI tags are still given to every photo. (`duplicates::Scope::Raw`; `Scope::All` is kept for tests.)
- **Duplicates: found on demand, per calendar day** (`capture_local_date`), from the stored vectors; nothing about the groups is stored. Two items of the same kind are linked when their 64-bit difference hashes (from the thumbnail) differ in 6 bits or fewer, or their vectors' cosine is 0.93 or more. In the same burst run, or within 15 s of each other, 0.88 is enough. Linked items join into groups. Days with more than 1,500 items compare only items within 2 hours of each other. The suggested keeper is the best rated, then the earliest.
- **Input is the thumbnail**, the 1024 px one (else 256 px), never the original: no network drive is read again, and videos use their thumbnail frame. The `ai.analyze` job (one per asset, on the persistent queue) runs on one extra worker in the render service when AI is on. Like the fingerprint worker it pauses on battery and during imports, and it waits while thumbnail jobs are ready or running. An item without a thumbnail queues its thumbnail at the same priority and is tried again after 15 s.
- **On demand, by date (product owner, same day: "it should not try to seek the whole catalogue… I should be able to go to a specific date and right click to select find duplicates and tag").** Turning AI on analyses nothing by itself. Right-click a year, month or day in the sidebar's calendar tree (or press the Menu key or Shift+F10) and choose **Find duplicates and tags** (`ai::analyze::enqueue_range`). That date's unanalysed items get `ai.analyze` jobs, and their thumbnails get jobs ahead of the backlog (no video proxies). The Duplicates screen then opens on those dates, showing "Analysing: n of m done…".
  - On start, the AI worker drops queued background-class AI jobs (an earlier build of this feature had queued all 129,000).
  - The AI worker waits only for thumbnail jobs that were asked for (on screen, or a requested date), not the backlog.
  - `keepsake ai run [--from D --to D]` is the one way to do the whole library.
  - Why: the first build swept the whole library, and on the product owner's library each result waited 2–3.5 s for the catalog on the USB drive while thumbnails and proxies were also writing. A single save measured under 1 ms on a copy of that catalog.
- **Schema v9 (migration 0009).** `ai_analysis` (asset, model id `siglip2-b16-224@1`, int8 vector + scale, difference hash) is a cache. `ai_tag_rejections` (by tag path, so pruning unused tags never drops them) and `duplicate_choices` (`keeper`, `not_kept`, `not_duplicate`) are the user's decisions. Changing the model id re-runs every analysis.
- **What is written where.** AI tags go to the catalog only (`asset_tags`, source `ai`); the background job does not rewrite 100,000 sidecars. They reach the XMP when the asset's sidecar is next written for another reason. Removed tags (`keepsake:AITagsRejected`) and duplicate decisions (`keepsake:DuplicateChoice`) are written to the XMP at once, so a rebuild keeps them. **No original is ever read beyond what thumbnails already did, and none is moved, changed or deleted.** "Not kept" only hides an item when the toolbar's **Hide not kept** is on.
- **UI.** Sidebar → Duplicates: days, then groups. Click an item to keep it; the rest become "not kept". Not duplicates and Undo per group; keys K, N, U and the arrows. Settings → On-device AI: on/off (downloads the model), use the graphics card, progress, delete the model. The inspector shows AI tags: ✕ removes one for good, ✓ makes it your own keyword. Search finds AI tags like keywords.

**Dependencies** (approved 2026-11-07):

| Dependency | Version | Licence | Kind | Why |
|---|---|---|---|---|
| `ort` (`load-dynamic`, `directml` on Windows, `coreml` on macOS; no default features) | =2.0.0-rc.15 | MIT OR Apache-2.0 | runtime | Rust bindings for ONNX Runtime. Pulls in `ort-sys` (MIT OR Apache-2.0), `libloading` (ISC) and `smallvec` (MIT OR Apache-2.0). |
| ONNX Runtime (`onnxruntime.dll`, `onnxruntime_providers_shared.dll`; `libonnxruntime.dylib`) | 1.24.4 (Windows), 1.31.1 (macOS) | MIT | sidecar library, loaded at run time | Runs the model. |
| DirectML (`DirectML.dll`) | 1.15.4 | Microsoft DirectML licence (redistributable with an application) | sidecar library (Windows) | GPU inference on Windows. |
| SigLIP 2 base p16-224 image encoder (ONNX) | onnx-community rev `ba1f3b08` | Apache-2.0 | model, downloaded by the user | Embeddings for tags and duplicates. |
| onnxruntime, numpy, tokenizers (Python) | 1.31.1, 2.5.4, 0.23.3 | MIT, BSD-3-Clause, Apache-2.0 | developer tool only, never shipped | `scripts/make-label-vectors.py`. |

Nothing GPL is linked; ONNX Runtime and DirectML are not linked at all.

**Not done.** Faces and semantic search; the text model would make semantic search a small step. Your own tag words (that needs the text model and a tokenizer). A sharpness score for the suggested keeper. Video frames other than the thumbnail's. Mirroring the new downloads. ONNX Runtime in the Windows ARM64 installer is untested (the setup step for ARM64 was run, not the installer), and on macOS it is not exercised (no macOS machine in this session). Per-tag cut-offs tuned on a labelled sample of the library.


## ADR-036 — Tag with Claude: an optional cloud tagger for the photos the user picks

**Status**: Accepted, extended by ADR-038 (ChatGPT and Gemini too) (2026-11-08, product owner: "for individual photos, I would like to add another tagging option using the best external LLM that can do it"; then chose "Choice in Settings" for the model, "ureq + keyring" for the dependencies, "List + new tags" and "Right-click a photo").

**Context.** On-device tagging (ADR-035) covers 110 fixed tags and is sometimes wrong. The product owner wants a stronger tagger for single photos, accepting that the photo leaves the computer and that it costs money. Keepsake is local-first, so this must be opt-in, per photo, and never touch originals.

**Decision.**
- **Provider: Anthropic's Claude Messages API**, called over HTTPS with the user's own API key (`POST https://api.anthropic.com/v1/messages`, `anthropic-version: 2026-10-21`). Rust has no official Anthropic SDK, so the request is plain JSON (`keepsake_core::ai::cloud`).
- **Model: chosen in Settings → Tag with Claude.**
  - Claude Opus 5.5 (`claude-opus-5-5`): the default, about 2¢ a photo.
  - Claude Fable 5.1 (`claude-fable-5-1`): Anthropic's most capable, about 6¢.
  - Claude Haiku 5.5 (`claude-haiku-5-5`): about 0.1¢, less accurate.
  - The estimates assume about 3,000 tokens in and a few hundred out, at list prices.
  - Effort is `low`, since this is a classification. Opus and Fable ask for the API's fallback model if they decline (`fallbacks: "default"`).
- **What is sent: only the photos the user picks.** First a window says how many photos, to which model, and roughly what it costs, and the user presses **Send**.
  - Each photo's 1024 px thumbnail from the render cache is re-encoded as JPEG and sent. The original is never read or sent.
  - Nothing is sent in the background, or for a whole date or folder.
- **What comes back: structured output** (`output_config.format`, a JSON schema).
  - `tags` must be names from the built-in list.
  - `new_tags` are up to 5 of Claude's own: Title Case, at most 3 words and 40 characters.
  - The prompt forbids naming people or tagging personal traits (age, ethnicity, religion, health).
  - Unknown list names are dropped, and a "new" tag that is on the list counts as a list tag.
- **Where the tags go: the user's keywords**, through `MetadataService`, so they are in the catalog and the XMP sidecars and survive a rebuild.
  - List tags keep their names (Portrait also gives People, as on-device). New tags go under **AI** (`AI|Eiffel Tower`).
  - Keywords the photo already has stay. The user removes these like any keyword.
  - They are not stored as on-device AI tags: they cost money, and the on-device tagger would replace them.
- **How it runs: an `ai.claude` job per photo** on the persistent job queue, run by its own worker in the render service (`RenderService::with_claude`), never on a command thread.
  - A photo without a thumbnail queues one and waits for it.
  - A refused key, a refusal or a bad request fails the photo for good (`RenderError::Refused`).
  - Busy answers (429, 529), server errors and network errors are retried with the usual back-off.
  - The window follows the photos (`ai_claude_status`), with Stop and Hide, and shows the latest problem.
- **The API key is kept in the operating system's credential store**: Windows Credential Manager, the macOS Keychain. It is stored under service "Keepsake", account `claude-api-key`, by `keepsake_platform::secrets`.
  - It is never written to `config.toml`, a log or the catalog, and the UI never shows it again once saved.
  - `KEEPSAKE_CLAUDE_KEY` overrides it (for the CLI and tests).
  - The model id is in `config.toml` (`[ai] claude_model`).
- **UI.**
  - Right-click a photo or a selection in the grid (or press the Menu key or Shift+F10) and choose **Tag with Claude…**.
  - The viewer has a **Tag with Claude** button.
  - Settings → Tag with Claude has the model, Save key and Remove key.

**Dependencies** (approved 2026-11-08):

| Dependency | Version | Licence | Kind | Why |
|---|---|---|---|---|
| `ureq` (feature `rustls` only; no gzip) | 3.5 | MIT OR Apache-2.0 | runtime, keepsake-core | HTTPS client for the Claude API. Pulls in `rustls` (Apache-2.0 OR ISC OR MIT), `ring` (Apache-2.0 AND ISC), `webpki-roots` (CDLA-Permissive-2.0, Mozilla's root certificates), and `rustls-pki-types`, `http`, `httparse`, `log`, `percent-encoding`, `utf-8` (MIT and/or Apache-2.0). No OpenSSL. |
| `keyring` (features `windows-native`, `apple-native`) | 3.6 | MIT OR Apache-2.0 | runtime, keepsake-platform | Keeps the API key in Windows Credential Manager / the macOS Keychain. Pulls in `windows-sys` / `security-framework` (MIT OR Apache-2.0). |

- Nothing GPL.
- `ring` builds C and assembly with the platform's compiler: MSVC on Windows. The ARM64 cross-build needs clang, which the GitHub Windows runners have.
- Base64 is a 20-line function, not another crate.
- The model download (ADR-035) still uses the system `curl`; it could move to `ureq` later.

**Not done.**
- Tagging a whole date or folder with Claude, on purpose (cost and privacy).
- A spending limit, captions, and other providers.
- A real API call is not in CI, since there is no key there. The request and the answer handling are tested with a stand-in.


## ADR-037 — Helper processes end with the app

**Status**: Accepted (2026-11-08, product owner: "got an error on install", then "Yes, fix it").

**Context.** The installer stopped with "Error opening file for writing: …\Keepsake\exiftool\exiftool.exe". Two ExifTool processes from earlier sessions were still running, though Keepsake was closed. Three things caused it:
- A `-stay_open` ExifTool does not end when its input closes; it keeps waiting for more arguments (checked on Windows; `ReadStayOpen` in `exiftool.pl` polls a closed input every 10 ms forever, so macOS too).
- Closing Keepsake's window ends the process without running destructors, so the render service's ExifTool was never told to stop.
- The import code keeps its ExifTool in a `static`, which is never dropped.

**Decision.**
- **On exit, stop the helpers (both OSes).** On `RunEvent::Exit` the app:
  - asks the render service (restarted ones too), a running import, a backup or verify and an AI model download to stop, and waits up to 5 s for them (`shutdown::on_exit`); the render service's ExifTool stops with it;
  - stops the import ExifTool (`import::stop_exiftool`).
- **`ExifTool::shutdown(&self)`** stops the process (asked to finish, killed after 2 s) and waits for it. It works on one kept in a `static`; `Drop` calls it. `ExifTool::pid()` gives the running process's id, for tests.
- **Windows: a job object as a safety net** (`keepsake_platform::close_helpers_with_app`, hand-written Win32 declarations as in ADR-020).
  - At start-up the app puts itself in an unnamed job with `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Everything it starts afterwards joins the job: ExifTool, FFmpeg, ffprobe, dcraw, curl and the WebView2 processes.
  - When the app's process ends in any way (closed, crashed, killed in Task Manager), Windows ends them all.
  - Programs the user opens from Keepsake ("Open in", a folder in Explorer) must stay open. `external::launch` starts them with `CREATE_BREAKAWAY_FROM_JOB`, which the job allows (`JOB_OBJECT_LIMIT_BREAKAWAY_OK`). If an outer job refuses the breakaway, it starts them plainly.
- **macOS has no job objects.** There, the exit handling above is what stops the helpers. After a crash an ExifTool can still be left behind, until the next restart of the Mac.

No new dependencies.

**Not done.** A macOS safety net for crashes (e.g. ExifTool watching for its parent). A render job running at exit (a long video proxy) is not cut short: after 5 s the app exits anyway; on Windows the job then ends its FFmpeg.


## ADR-038 — Tag with AI: Claude, ChatGPT or Gemini

**Status**: Accepted (2026-11-08, product owner: "give the user the ability to select which AI to use when tagging a single picture, Gemini, ChatGPT, CoPilot,..."; then chose "Yes, those three": Claude, ChatGPT and Gemini, without Copilot). Extends ADR-036.

**Context.** ADR-036 sends the photos the user picks to Claude. The product owner wants to choose the AI. Copilot was left out: Microsoft has no public API for consumer Copilot, and GitHub Copilot is for code. The nearest option, Azure OpenAI, needs an Azure subscription, a deployment and an endpoint.

**Decision.**
- **Three providers, each with the user's own API key**, called over HTTPS with plain JSON (no SDKs), in `keepsake_core::ai::cloud`:
  - **Claude (Anthropic)**: the Messages API, unchanged from ADR-036.
  - **ChatGPT (OpenAI)**: the Responses API, `POST https://api.openai.com/v1/responses`, key as `Authorization: Bearer`.
    - The photo is an `input_image` data URL (`detail: auto`).
    - The answer is held to the schema with Structured Outputs (`text.format`, `json_schema`, `strict: true`).
    - `reasoning.effort: low`, `store: false`.
  - **Gemini (Google)**: `generateContent`, `POST https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent`, key in `x-goog-api-key`, never in the URL.
    - The photo is `inlineData`, the prompt a `systemInstruction`.
    - The answer is held to the schema with `responseMimeType: application/json` and `responseJsonSchema` (without `additionalProperties`, which Google's docs do not list for answers).
    - The tag list is not an `enum` in that schema: Gemini refuses it ("Request contains an invalid argument", found with a real key on 2026-11-08). The list goes with the question instead, one name a line, and `tidy` keeps only tags on it.
    - `thinkingConfig.thinkingLevel: LOW`.
    - Google recommends its newer Interactions API for new work, but says `generateContent` "remains fully supported". It is the documented, stable one; moving later only touches `gemini.rs`.
- **Models, chosen per provider in Settings** (prices checked on the providers' pages, November 2026):

| Provider | Model (default first) | About a photo |
|---|---|---|
| Claude | Claude Opus 5.5, Claude Fable 5.1, Claude Haiku 5.5 | 2¢, 6¢, 0.1¢ |
| ChatGPT | GPT-6.1 Sol (`gpt-6.1-sol`), GPT-6 Astra (`gpt-6-astra`), GPT-6 Luna (`gpt-6-luna`) | 1¢, 5¢, 0.05¢ |
| Gemini | Gemini 3.6 Flash (`gemini-3.6-flash`), Gemini 4 Argon (`gemini-4-argon`), Gemini 3.5 Flash-Lite (`gemini-3.5-flash-lite`) | 0.8¢, 2¢, 0.2¢ |

  - The defaults are each provider's middle tier.
  - Gemini's estimates use the prices from 1 December 2026 (Argon) and 1 January 2027 (Flash), when the introductory prices end.
- **The same prompt, schema and tidying for all**: tags from the list, up to 5 new ones under `AI`, never naming people. Each provider's module only builds its request and reads its answer (`call`, `parse_response`).
- **Errors mean the same everywhere** (`http_error`): a refused key (401, 403, or Gemini's 400 `API_KEY_INVALID`), a refusal (Claude `stop_reason: refusal`, OpenAI `refusal` or `content_filter`, Gemini `blockReason` or a safety `finishReason`) and other 4xx fail the photo for good. 429, 529, 5xx, a cut-short answer and network errors are retried. An OpenAI 429 for an empty or over-limit account (`insufficient_quota` and the like) is not retried.
- **Choosing the AI.** The grid's right-click menu and the viewer say **Tag with AI…**. The window that asks first has an **AI** list of the providers with a saved key (none listed when only one has a key). Sending makes that provider the one offered first next time (`[ai] cloud_provider`). With no key at all it points to Settings.
- **Jobs: one kind per provider**, `ai.claude` (as before, so queued jobs keep working), `ai.openai`, `ai.gemini`. One worker in the render service claims all three (`RenderService::with_cloud`); a photo can be sent to two providers and each is followed on its own.
- **Keys: one credential-store entry per provider**, account `<id>-api-key` under service "Keepsake" (`claude-api-key` stays), with `KEEPSAKE_<ID>_KEY` overriding it. `keepsake_platform::secrets::{api_key, set_api_key}`. Pasting a Claude key in the ChatGPT box (or the other way round) is caught.
- **Privacy, said where the user chooses.**
  - OpenAI does not train on API data; it keeps it up to 30 days for abuse checks.
  - On Gemini's free tier, Google may use what is sent, and people may review it, to improve its products, except in the European Economic Area, Switzerland and the UK. Paid (billing on) it does not. Settings and the ask-first window say to use a key from a project with billing.

**Dependencies.** None new: `ureq` and `keyring` (ADR-036) cover it.

**Not done.**
- Copilot / Azure OpenAI.
- Sending one photo to several AIs at once and comparing (done in ADR-039).
- A real call to OpenAI or Google is not in CI (no keys there); requests and answers are tested with a stand-in, against the documented shapes.

## ADR-039 — Which AI gave each tag; Tag with AI to All; tags in the search bar

**Status**: Accepted (2026-11-08, product owner: "keep track of AI tags and indicate which AI tagged them... visible in the sidebar", "an additional option in the dropdown for tag with AI to allow to tag with all", and "add tags to search"). Chosen in answers: show it in the **Inspector**; when two AIs give the same tag, **keep them separate**; tag search as **tag chips in the search bar**. Extends ADR-035 and ADR-038.

**Context.** Tag with AI adds the AI's tags to a photo's keywords, the same as tags the user types, so nothing recorded which AI gave a keyword. The on-device AI's tags are already apart (`asset_tags.source = 'ai'`). The window that asks first sends to one AI. Search took words (names, comments, keywords) and one tag from the Tag list.

**Decision.**
- **A record per AI and keyword**: table `ai_tag_sources (asset_id, provider, tag_path)` (schema v12), provider `claude`, `openai` or `gemini`.
  - `MetadataService::add_ai_keywords(asset, provider, given)` adds the keywords the photo lacks and records **every** keyword the AI gave, also those it had already (the user's own, or another AI's). The cloud worker uses it.
  - Two AIs that give the same keyword each have a row; the keyword is still added once.
  - Removing a keyword (`set_user_tags`) forgets who gave it.
  - **Written to the XMP sidecar** as `keepsake:AITagSources` (a bag of `Name`, `By`), so a rebuild restores it. An AI this version does not know is left out when read.
- **Inspector**: under the on-device AI tags (now labelled *On-device*), **Tagged with AI** lists one row per AI (Claude, ChatGPT, Gemini, in that order) with the keywords it gave that the photo still has. `ai_tags` returns them as `byAi`.
- **All**: the AI list in the ask-first window ends with **All (Claude, ChatGPT and Gemini)**, the AIs with a key, when more than one has one.
  - The photos are queued for each AI in turn (`ai_cloud_tag` once per AI); the window follows all of them and Stop stops all of them.
  - It says what it costs in all and who charges, shows each AI's privacy note, and at the end how many each AI tagged.
  - All is remembered like one AI (`[ai] cloud_provider = "all"`); with only one key left, that AI is offered.
- **Tags in the search bar**: typing suggests up to 8 tags whose name contains the words (those whose name, or a part of it, starts with them first, then the most used). Picking one (click, or ↓ and Enter) adds it as a chip and clears the words; ✕ or Backspace in the empty box removes one.
  - The items shown have **every** chip's tag, or a tag below it, as the Tag list does for one (`SearchQuery::tags`, `Query.tags`). The Tag list stays.

**Dependencies.** None.

**Not done.**
- Searching by which AI gave a tag (offered, not chosen).
- The on-device AI's tags are not in the per-AI rows: they are already apart, under On-device.
- Keywords tagged by an AI before this change have no record of which AI gave them.

## ADR-040 — People: name a face and find that person, on this computer

**Status**: Accepted (2026-11-08, product owner: "tag a person's picture with a name and … use on machine AI if possible to tag all the pictures this person is in regardless of age", then "add a right click, name and find to enable this feature", then "Approve, start step 1": the five choices below as proposed). Steps 1–5 built, matching tuned; step 6 (the People screen) to come. Extends ADR-035.

**Context.** SPEC v2 lists face detection and clustering with names. On-device AI (ADR-035) already runs ONNX Runtime on the graphics card, from the 1024 px thumbnails, on the job queue. Faces are personal data, and in some laws biometric data, so this stays on the computer: no face, crop or embedding is ever sent to Claude, ChatGPT or Gemini (their prompt already forbids naming people, ADR-036).

**How it works.**
1. **Find faces.** A face detector marks each face in a photo: a box, 5 landmarks (eyes, nose, mouth corners) and a score.
2. **Describe each face.** The face is straightened with its 5 landmarks to the recogniser's 112×112 template, and a face recogniser turns it into an embedding. Faces of one person have embeddings close together (cosine similarity).
3. **Name one face** (right-click → **Name and find…**).
4. **Find the others.** Faces close to the named one are **suggested**; the user confirms or rejects them. Each confirmed face is another reference for that person.

**Different ages.** One average face per person fails across decades. So:
- A person keeps **every confirmed face** as a reference; a face's score is its best similarity to **any** of them (nearest neighbour), not to an average.
- Suggestions are found **out from the dates of the confirmed faces**, a few years at a time: confirming faces from 2015 lets **Find more** reach 2012, then 2009. This is how a child's photos are reached from an adult's.
- Adults across years match well. Young children change fast: expect to confirm more of them by hand. Babies under about two are often not matched; they can still be named one by one.

**Decision (proposed).**

- **Models — To approve (dependency rule):** both from OpenCV Zoo, run with the ONNX Runtime the app already has (no new crates), downloaded on first use like SigLIP (pinned URL and BLAKE3, into the models folder).

| Job | Model | Licence | Notes |
|---|---|---|---|
| Find faces | YuNet (`face_detection_yunet_2023mar.onnx`) | MIT ("All files in this directory are licensed under MIT License") | Tiny; faces about 10–300 px; WIDER Face AP easy/medium/hard 0.88 / 0.87 / 0.75 |
| Describe faces | SFace (`face_recognition_sface_2021dec.onnx`) | Apache-2.0 | MobileFaceNet trained with the SFace loss; OpenCV Zoo lists accuracy 0.994 (the benchmark is not named); input size and embedding length to be read from its `sface.py` before building |

  - **Not chosen:** InsightFace's models (`buffalo_l`, `antelopev2`) are more accurate but licensed for **non-commercial research only**; their code is MIT, their weights are not. Others (FaceNet weights trained on research-only data sets) have the same problem.
  - The matcher only sees embeddings, so a better permissively licensed recogniser can replace SFace later: faces are scanned again, names and confirmations stay (they are on the face boxes, not the embeddings).

- **Off until turned on**: Settings → On-device AI → **Recognise faces** (needs On-device AI on). Turning it off stops scanning; **Delete all face data** removes faces, embeddings and people from the catalog and the face regions from the sidecars.

- **Right-click → Name and find…** (the photo menu in the grid, the viewer and the Inspector; Shift+F10 too):
  1. The window shows the **faces in that photo** as small crops (found then if the photo was not scanned yet). One face: it is picked.
  2. Type the **name**; names already used are suggested, so a second photo of Sara adds to the same person.
  3. **Where to look**: All photos (default — **To approve**), or the dates or folder you are in.
  4. **Find.** Photos not scanned yet are scanned in the background (job `ai.faces`, after thumbnails, paused on battery like other AI work). The window shows how far it has got, with Stop and Hide.
  5. **Review**: the suggested faces, best first, grouped by year, each a crop with its photo's date. Click to reject one; **Confirm** confirms the rest. **Find more** looks again with the newly confirmed faces (the step through the years).
- **Never named without the user — To approve.** Suggestions are always confirmed by the user, never applied by themselves. (Alternative: confirm very close matches automatically, as Google Photos does. Faster, but sometimes wrong in a way that is hard to notice.)
- **In the Inspector and viewer:** a **People** section lists the named people in the photo. In the viewer, **Faces** (key F) draws the boxes with names; right-clicking a box gives Name…, Not this person, Not a face.
- **Search:** each confirmed name is also a keyword `People|Sara` (**To approve**), so the Tag list and the search bar's tag chips (ADR-039) find a person, and other apps that read keywords see them.
- **People screen (second step — To approve):** Sidebar → People: every named person with a face and a count; unnamed faces grouped by likeness, to name a group at once; rename, merge two people.

- **Stored:**
  - Catalog (schema v13): `faces` (asset, box and landmarks in 0–1 units of the picture, detector score, embedding as int8 with a scale, model, person, state `suggested` / `confirmed` / `rejected`), `people` (id, name), and the faces each person was rejected for.
  - Embeddings and unconfirmed faces are a cache, like `ai_analysis`: rebuilt by scanning again.
  - **The user's decisions are in the XMP sidecar**, so a rebuild keeps them and other apps see the names: confirmed faces as standard **MWG face regions** (`mwg-rs:Regions`: `Type` Face, `Name`, `Area` x/y/w/h, normalised, with the picture's size), which Lightroom, digiKam and Windows Photos read; rejections under `keepsake:`. The XMP writer needs nested structures for this (a region's `Area` inside the region list inside `Regions`); today it writes one level.
  - Originals are never changed.
- **What it scans:** photos and RAW photos (their preview), from the 1024 px thumbnail. A face smaller than about 40 px there (a far-away face in a group photo) is skipped at first; reading it from the full-size preview is a later step. Videos are not scanned in the first version.
- **Speed (estimate, to measure):** YuNet and SFace are small (MobileFaceNet); a photo should take tens of milliseconds on the graphics card. All 129,000 items of the product owner's library: roughly an hour or two the first time, once. Finding a person afterwards compares embeddings only: seconds.

**Plan.** Each step is its own branch and pull request, with its tests, green on Windows and macOS.
1. **Models and face pipeline (core):** download and check the two models; `ai::faces` with the detector, the 5-point alignment (a similarity transform written here, no OpenCV) and the recogniser; unit tests for alignment, decoding the detector's output and the embedding.
2. **Scan and store:** schema v13, `ai.faces` jobs in the render service, the setting, Delete all face data; catalog tests; worker tests with a stand-in detector and recogniser.
3. **Name and find:** people, matching (nearest neighbour, thresholds, out from the confirmed dates), the commands and the window with Review and Find more; the menu item; mocked UI tests.
4. **Sidecars and search:** MWG regions (nested XMP structures), `People|Name` keywords, rebuild; XMP round-trip and rebuild tests.
5. **Inspector and viewer:** the People section, face boxes, right-click on a box; mocked UI tests.
6. **People screen** (if approved for now).

- **Thresholds** are set from the product owner's own photos: corpus tests (`KEEPSAKE_CORPUS`, skipped without it) with a few people named by hand, measuring how many suggestions are right and how many faces are missed, across years.

**Limits.** Faces in profile, with sunglasses or masks, very small or blurred are often not found or not matched. Identical twins and close siblings may be suggested for each other. These are why every suggestion is reviewed.

**Dependencies (approved).** No new crates. Two model files, downloaded at run time into the user's cache folder (`models/yunet-2023mar/`, `models/sface-2021dec/`), kept only if the BLAKE3 matches; developers get them with `setup -WithAi` / `--with-ai`.

| File | Licence | Source (pinned) | Bytes | BLAKE3 | SHA-256 (setup scripts) |
|---|---|---|---|---|---|
| `face_detection_yunet_2023mar.onnx` | MIT (Shiqi Yu, OpenCV Zoo) | `huggingface.co/opencv/face_detection_yunet` @ `3cc26e7f1014a5ee5d74a42acee58bafc9d0a310` | 232,589 | `3d5938c4…87e63431` | `8f2383e4…d2552fa4` |
| `face_recognition_sface_2021dec.onnx` | Apache-2.0 (OpenCV Zoo) | `huggingface.co/opencv/face_recognition_sface` @ `3d7082438a6e4551e840c9b2bb60b71e8da4b524` | 38,696,353 | `584d0f57…6592b512` | `0ba9fbfa…087c34e79` |

- Read from the files: YuNet's input is fixed at 1 × 3 × 640 × 640 (blue, green, red, 0–255) with 12 outputs (`cls_`, `obj_`, `bbox_`, `kps_` for grids 8, 16, 32); SFace's is 1 × 3 × 112 × 112 (red, green, blue, 0–255) giving `fc1`, 128 numbers. Decoding, the alignment template and the 0.363 threshold follow OpenCV's `FaceDetectorYN`, `FaceRecognizerSF` and OpenCV Zoo's `sface.py`.

**Approved** (2026-11-08): (1) YuNet and SFace. (2) Suggestions always confirmed by the user. (3) Find looks in all photos by default. (4) Names also as `People|Name` keywords. (5) The People screen in a second step, after Name and find.

**Step 1, as built** (`keepsake_core::ai::faces`): `FaceModels::{load, load_installed, find, describe, find_and_describe}`; `detect` (fitting the picture into 640 × 640, decoding the three grids, merging overlapping faces at IoU 0.3, faces kept from a score of 0.8); `align` (the closed-form least-squares similarity, no mirroring, bilinear, black outside); `install` (the pins, `install`, `remove`, `KEEPSAKE_FACE_DETECTOR` / `KEEPSAKE_FACE_RECOGNIZER`). The image encoder and the face models share `model::open_session` (graphics card, else processor).

**Step 2, as built** (searching and storing):
- **Schema v13**: `people` (one per name, any case), `face_scans` (each photo searched, with the models and the thumbnail's size, so a photo with no faces is remembered), `faces` (box and landmarks in 0–1 units, score, int8 embedding, person and state `unknown` / `suggested` / `confirmed`), `face_rejections`. A person is removed only after their faces are made `unknown` (no cascading reset, which would break the state check).
- **Jobs `ai.faces`**, one per photo, run by a face worker in the render service when On-device AI and Recognise faces are both on (`[ai] faces`). Like the AI worker it loads its models once, claims 32 jobs, saves them in one write, waits for thumbnails and pauses on battery. A photo already searched with these models is skipped. Faces narrower than 40 px in the 1024 px thumbnail are not kept.
- **Searching again keeps the user's decisions**: faces with no person are replaced; a named or suggested face stays, and a new face over it (IoU above 0.5) is the same face, not a second one.
- **Workers that wait for thumbnails** (AI and faces) wait only while a thumbnail worker is still running: when the service stops at an empty queue (CLI, tests), a thumbnail queued after the thumbnail workers ended would otherwise be waited for forever. Searching every photo queues the thumbnails it needs first.
- **Settings → Recognise faces**: on (downloads the two models, 39 MB, with progress; needs On-device AI), Search all N photos / Stop, Delete all face data (asked first: faces, people and decisions; queued searches dropped), Delete the downloaded face models. CLI: `keepsake ai faces install | scan | status | delete-all --yes`.
- **After an import** (amended 2026-12-22, owner: "make Keepsake search new photos for faces by itself"): with On-device AI and Recognise faces on, the photos an import brought in are queued for a face search (`scan::enqueue_imported`), whatever the import's outcome. Only that import's photos, never the rest of the library, and nothing is named or suggested. Not for folders added to the library or the CLI's `ingest`: Search all does those.
- Not yet: names in the sidecars (step 4: Delete all face data will then also clear the face regions it wrote).

**Step 3, as built** (Name and find, `faces::people`):
- **Right-click a photo → Name and find…** (grid; also a **Name and find** button in the viewer; not for videos). The window shows the photo's faces cut out of its thumbnail; a photo not searched yet is searched first, ahead of everything else (`scan::search_now`), and the window waits for it.
- **Naming** a face confirms it as that person (one person per name, any case; names used before are offered). Then every photo not searched yet is searched in the background (the window shows the count; it can be closed, or **Show matches so far**), then the person's faces are suggested.
- **Matching** (`people::suggest`): every face with no person, not rejected for this person, gets the best cosine similarity to **any** of the person's confirmed faces; from 0.363 it is suggested (`faces.state = 'suggested'`, `faces.likeness`). At most one face a photo (the best), none in a photo where the person is confirmed or already suggested.
- **Out from the dates** (`YEARS_STEP` = 3): only faces in photos within 3 years of a confirmed face's photo (or with no date) are looked at. **Find more** after confirming reaches 3 years further each time; this is how a child's photos are reached from an adult's.
- **Review**: the suggestions by year, newest first, best first within it. A click marks one "not them"; **Confirm N faces** confirms the rest and records the rejections (never suggested for that person again). Nothing is named without the user.
- Schema v13 also has `faces.likeness` (the suggestion's score); v13 had not been released.

**Step 4, as built** (names in the sidecars and search; approved by the product owner, 2026-11-08):
- **Face regions.** Each confirmed face is written to the photo's XMP sidecar as a standard MWG region: `mwg-rs:Regions` (`AppliedToDimensions` with the searched picture's size, `stDim:unit` pixel) and a `RegionList` bag of `Type` Face, `Name`, `Area` (`stArea:x`/`y` the box's **centre**, `w`, `h`, `unit` normalized, as MWG requires). The XMP writer and reader gained nested values (`xmp::Value`: text, struct, array, any depth) and read every RDF form (`parseType="Resource"`, `rdf:Description`, fields as attributes).
- **Other apps' regions stay.** Keepsake writes the regions of its people; a region that is not a named face (a pet, an unnamed face), or a named face of someone Keepsake does not manage, is kept. Keepsake records the names it wrote (`keepsake:FaceNames`) so it can take its own regions off later.
- **Reading.** Every named face region in a sidecar becomes that person's confirmed face when a photo is added or the catalog rebuilt, Lightroom's and digiKam's too. "Not this person" is under `keepsake:FaceRejections` (person, box).
- **Keywords.** Each confirmed person's name is a keyword `People|<name>` on the photo (`MetadataService::sync_faces`), taken off when none of their faces is left there; a `People|…` keyword of a name that is not one of the people is the user's and left alone. So the Tag list and the search bar's tag chips find people.
- **Rebuild.** People, confirmed faces and rejections come back from the sidecars. A restored face has no description (`faces.model = 'sidecar'`) and is never used to find others; the next search of its photo finds the face again and gives it one, keeping the name (`save_scan`). A rejection whose face is not found yet waits by its box (`face_rejections_pending`, schema v13) and is applied when a search finds a face there.
- **Delete all face data** first takes every name off and writes the photos' sidecars and keywords again (while the people are known), then empties the tables. The user's own `People|…` keywords stay.
- Originals are never changed: only sidecars (or their mirror for read-only drives) and the catalog.

**Matching, tuned (2026-11-09, product owner: "it is matching a bald man with glasses to a woman wearing a headscarf … what can we do", then "Yes, build them").** Measured on the product owner's library (four people; 9,000 confirmed faces, 16,000 suggestions, 2,900 rejections): scoring a face by its *nearest* confirmed face with OpenCV's 1:1 threshold (0.363) let one wrong confirmation pull in look-alikes of a stranger, and with thousands of references nearly anything found a close enough one; most suggestions scored 0.4–0.5. Re-scored against the user's own answers (confirmed vs rejected), the person's *average* face did best: at 0.55 it kept 92–99% of confirmed faces and let through 9–43% of the rejected ones, against 51–82% for the nearest face. Changes:
1. A face is scored against the person's **average face from around the same years** (the confirmed faces within 3 years of its photo, kept as sums per year; undated: all of them), so matching still steps through the years.
2. The cut-off is **0.55** by default; **Looser / Stricter** in Review (0.40–0.75, `[ai] face_match_pct`, kept).
3. A face that looks **more like a face rejected for that person** than like their average face is not suggested.
4. Faces narrower than **60 px** in the searched picture are not used (neither as references nor as suggestions).
5. Each Find (and opening Name and find) **scores the waiting suggestions again** with the current cut-off: on that library about 16,000 become about 900. **Check <name>'s faces** lists a person's confirmed faces least like the others first, to take mistakes off (from the Name and find window, or a name in the Inspector's People).
A stronger recogniser than SFace would help more; most are not licensed for this use, so that is left for later.

**Step 5, as built** (the Inspector and the viewer; approved by the product owner, 2026-11-08):
- **Inspector → People** (one photo, not a video): the people confirmed in it, how many faces have no name, and **Name and find…**. It never starts a search: a photo not searched yet says so (`faces_of_photo` with `search: false`).
- **Viewer → Faces** (button, or **P**: F is already full screen) draws the photo's faces over it, at its size and zoom: named faces with their name (a suggestion with "?"), faces with no name dashed. A click or right-click on a box opens its menu: **Name…** (Name and find with that face picked), **Not <name>** (`people::not_this_person`: the name and keyword come off; never suggested for them again), **Not a face** (`people::not_a_face`: hidden for good).
- **"Not a face"** is a face state, `hidden` (schema v13): not shown, not counted, never suggested, and a new search does not add it again. A new search also keeps a face that has a "not this person", so that decision is not lost. Not written to the sidecar (not kept by a rebuild): a small limit, noted in TEST_ME.

## ADR-041 — Read aircraft: registration, airline and type, on this computer

**Status**: Accepted (2026-11-11, product owner: "a local model that can look at airplane pictures and try to extract the visible text from the planes like airline name, registration number and attempt to identify the type of aircraft"). Chosen in answers: **PP-OCR + SigLIP** (over one small vision-language model, or a larger one with a new runtime); results **as AI tags** (keywords, over dedicated Aircraft fields); "Yes, download all three" (both detectors and the recogniser, to compare them); test on "My library's Airplane photos"; "Yes, download and install" for the type vectors' developer tools. Extends ADR-035 and ADR-039.

**Context.** On-device AI (ADR-035) tags a photo "Airplane" but cannot say which aircraft. The ONNX Runtime it loads (DirectML / Core ML, else the processor) and the pinned, BLAKE3-checked model downloads are there to build on. The owner's library has several hundred aircraft photos, most of them 24-megapixel RAW files on a network drive.

**How it works.**
1. **Find the text** (`ai::aircraft::ocr`): PP-OCRv5's server detector marks where text is; each region becomes the smallest rectangle around it, at any angle.
2. **Read it**: each rectangle is cut out of the picture, straightened, and read by PP-OCRv5's English recogniser.
3. **Say what it is** (`ai::aircraft::marks`):
   - a **registration** is a word shaped like one country's marks (`C-FJZS`, `D-AIKR`, `N863NN`, `JA801A`); about 150 prefixes are known. The hyphen is required where a country writes one, so ordinary words are not taken for marks;
   - an **airline** is a line that is a name in `airlines.tsv` (nearly 300 airlines, as painted): the whole line, or a name of several words inside it; a long name may have one character wrong (`ufthansa`). A title split by a wing (`AIR` … `CANADA`) is joined;
   - a **painted type** is what some airlines write by the door (`BOEING 777-300ER`, `AIRBUS A220-300`, `DREAMLINER`), with misread digits put right (`30DER`).
4. **The type from the look** (`ai::aircraft::types`), only without a painted one: the photo's SigLIP 2 embedding against the text vectors of 73 types (`aircraft-types.tsv`; airliners as families). Given only when one type stands out (probability at least 0.3 and 3 times the second).
5. **Keywords.** What was found is added to the photo's keywords: `Aircraft|Registration|C-FJZS`, `Aircraft|Airline|Air Canada`, `Aircraft|Type|Boeing 777-300ER`. They are in the catalog and the XMP sidecar like typed ones, and who gave them is recorded (source `aircraft`, shown as **Aircraft reader** under Tagged with AI; ADR-039). Keywords the photo has stay; reading again adds nothing twice.

**Decisions.**
- **Photos are read at full size, from their file.** Measured on 25 of the owner's photos: from the 1024 px thumbnails one registration was read; from the full pictures, most of those that can be read by eye. A registration is about 5 px high in a thumbnail and 30 px in the original. So the job decodes the photo (the JPEG of a pair, else the RAW through LibRaw), finds text with the picture's long side at 2560 px, and reads each line from the full picture. Nothing is added to the cache, and **the original is only read**. If the file cannot be reached (drive not connected) the thumbnail is read instead; a video is read from its thumbnail frame.
- **The server detector, not the small one.** Both were run on the same photos at 1920 and 2560 px. The small one (PP-OCRv4 mobile, 4.7 MB) missed or cut registrations the server one (88 MB) read (`C-GUPG`, `C-FLQZ` → `-FLQZ`, the painted types). It is not shipped. The download is 96 MB, not the 20 MB first estimated: the owner was asked before it was downloaded.
- **The recogniser runs on the processor**: it is small, and every line has another width, which a graphics card plans anew each time. The detector runs on the graphics card when it can.
- **Only for the photos picked** (right-click → Read aircraft; a button in the viewer). It takes seconds a photo and reads the original, so it never runs by itself. `[ai] aircraft` turns the worker on; it does not need On-device AI, except for the type from the look.
- **One job at a time** (`ai.aircraft`), not batches: each takes seconds and saves through `MetadataService`, which writes the sidecar.
- **Schema v14.** `ai_tag_sources.provider` was limited in the schema to the three cloud AIs. The table is made again without the list (rows kept); the code decides which sources it knows (`ai::tag_source_id`). A sidecar's `keepsake:AITagSources` row with `By` `aircraft` is read back.

**What it found** (40 of the owner's Airplane-tagged photos, full size, a development build): a registration in 8, an airline in 11, a painted type in 3. The rest have no readable text (air shows, aircraft far away, bare metal). About 5 s to read a photo on the graphics card, plus 2.5 s to load a RAW.

**The type from the look is a rough guess.** On the same photos the best-scoring type was right for narrow-bodies (four Boeing 737s, the two whose type is known from the registration both right) and for the Snowbirds, but often wrong between wide-bodies: an A330 scored as an A320, a 787 as a 757, an A380 as a 777. With the thresholds above only the 737s are given. A type painted on the aircraft is always preferred.

**Dependencies** (approved 2026-11-11). No new crate.

| Dependency | Version | Licence | Kind | Why |
|---|---|---|---|---|
| PP-OCRv5 server text detector (ONNX, 88.0 MB) | `monkt/paddleocr-onnx` rev `7b02d0a3`, `detection/v5/det.onnx` | Apache-2.0 | model, downloaded by the user | Finds text. |
| PP-OCRv5 English mobile recogniser (ONNX, 7.8 MB) | same, `languages/english/rec.onnx` | Apache-2.0 | model, downloaded by the user | Reads text. |
| `ppocrv5_en_dict.txt` (1.4 KB) | same, `languages/english/dict.txt` | Apache-2.0 | committed (`ai/aircraft/`) | The recogniser's characters. |
| YOLOX-s aircraft finder (ONNX, 35.9 MB) | `Megvii-BaseDetection/YOLOX` release `0.1.1rc0`, `yolox_s.onnx` (BLAKE3 `9d9759d4…`) | Apache-2.0 | model, downloaded by the user | Finds the aircraft, so only the text on them is read (added 2026-11-16, product owner chose "Add an aircraft finder"). |
| SigLIP 2 text tower and tokenizer (`text_model.onnx`, 1.13 GB; `tokenizer.json`) | onnx-community rev `ba1f3b08` | Apache-2.0 | developer tool only, never shipped | `scripts/make-label-vectors.py … aircraft-types` makes the 77 KB type vectors, which are committed. |
| onnxruntime (Python) | 1.31.1 | MIT | developer tool only, never shipped | The same script (as in ADR-035). |

Nothing GPL is linked. Tried and not kept: PP-OCRv4 mobile detector (`SWHL/RapidOCR`, Apache-2.0), downloaded into a developer's `vendor/` only.

**Not done.**
- **The type from the registration.** Looking a registration up gives the exact type and operator, but needs a registry database (a new data dependency, to be approved) or the network.
- A better type guess: cutting the aircraft out of the frame first, or a model trained on aircraft.
- Reading aircraft photos by itself as they are tagged (it is asked for: a folder, dates or picked photos).
- Removing a wrong keyword does not stop it being given again when the photo is read again.
- Two airlines for one aircraft when both names are painted (`American Airlines` and `American Eagle`).
- Military serials, marks without a hyphen where the country writes one, text in other scripts.
- macOS: built and tested in CI only (no model there, so the model test skips), like the other AI features.

**A folder or dates at once** (2026-11-11, product owner: "I want to be able to batch the Read Aircraft function, I want the click to be enables at the folder level also, and the task will scan all the folder for any pictures with Aircraft tag and do the read function").
- **Right-click a folder** (By folder) **→ Read aircraft**, and the same on a year, month or day of the calendar. The progress window is the one Tag photos uses, with Stop and Hide.
- **Which photos.** Those in the folder and the folders in it (or on the dates) that carry **Airplane, Helicopter or Airport** (`scan::AIRCRAFT_TAGS`), as an on-device AI tag or as a keyword, or a tag below one of them. Airport is included because its photos are mostly aircraft at the gate. A photo with none of these is not read, so **Tag photos comes first**; a folder with none says so.
- **Each once.** A photo already read is left alone (its `ai.aircraft` job is done), so asking again for a folder reads only what is new. Picking photos and choosing Read aircraft still reads them again.
- Built on what was there: `scan::{target_items, enqueue_target, target_status, stop_target}` over `ai::Target`; the app's folder and date commands take `what` = `aircraft` beside `duplicates` and `tags`. No new command, dependency or schema change.
- Not done: the calendar's No date; a count of aircraft photos before starting; failed photos are not listed in the window (they are neither read nor waiting).

**Reading more of what is painted** (2026-11-12, product owner: "there are pictures that are very clear with registration type and aircraft type that are not being recognized", with DSC05834 and DSC05972 of 24 December 2017, a Jet Airways Boeing 777-300ER, VT-JEX).
- **Text upside down.** A registration painted under the wing runs along it; in a photo from below it is upright and reads bottom to top. A straightened line is always cut out top to bottom, so it reached the recogniser upside down and came back as `a000000`. A line read with less than 0.95 confidence (`ocr::TURN_BELOW`) is now read again turned half a turn (`ocr::turned`), and the more confident reading is kept. PP-OCR's own answer is a third model that tells which way up a line is; reading twice needs no new download.
- **A painted type from 0.7 confidence** (`marks::TYPE_MIN`), not 0.85 as for an airline: `BoeinG 777-300eR` was read at 0.81 and dropped. A type has to have a close shape (`BOEING`, a model `7x7`, a known variant), so a less clear line cannot make one up.
- **Airlines that no longer fly**, for older photos: Jet Airways, Kingfisher, Air Berlin, Germanwings, Monarch, Thomas Cook, Virgin America, US Airways, Continental, Northwest.
- **Checked** on the two photos (now VT-JEX on both; Jet Airways and Boeing 777-300ER on the second) and on 30 of the owner's Airplane-tagged photos against what 0.5.0 stored: 18 marks kept, none lost, Air Berlin gained, nothing new from the 15 that had none. Same speed.
- Photos already read are not read again by themselves (a folder or dates reads each once): to read them with this version, pick them and choose Read aircraft.
- Not done (seen in the sample): an airline's web address on the fuselage (`www.egyptair.com`, `flysunwing.com`), older painted names (`SAUDI ARABIAN`), badly misread names (`AIRGANAE`).

**The user decides what is kept: a review window** (2026-11-13, product owner: "how about we make the confidence something that the user sets, and even when doing batch, create a new window in middle of screen and allow the user to play with the confidence and this will rerun the read aircraft and the user will decide what to accept"). Chosen in answers: **instant, from saved reads** (over reading again at each change), **only what I accept** becomes keywords (over adding sure ones at once, or adding all and removing), **every Read aircraft** opens the window (over batches only), **one slider per kind** (over one for all).
- **Reading keeps, it does not add.** The text reader does not depend on the confidence: it reads each line once and gives it a score. So a read keeps every possible registration, airline and painted type with the confidence of the line it came from (`marks::candidates`, `Candidates`), and the type the picture looks like, in `aircraft_reads` (schema v16), waiting for review. `Candidates::at(Confidence)` keeps those sure enough, so a slider re-sorts hundreds of photos at once; nothing is read again.
- **The window** (`AircraftReviewWindow`), in the middle of the screen, opens from the photo menu, the viewer, a folder and dates. Reading starts and photos appear as they are read (Stop). Three sliders (registration, airline, type; 50–100 %, defaults 80, 85, 70) are kept in the settings (`ai.aircraft_*_pct`) and shown in Settings → Read aircraft. Each photo shows what is offered, ticked, with its confidence (the type from the look says so), and what was read below the levels ("also read"). Accept adds the ticked ones as keywords (`scan::accept`, through `MetadataService`, recorded as given by the aircraft reader); Dismiss, or accepting nothing, adds none; Accept all shown does every photo waiting. Only `Aircraft|Registration|…`, `…|Airline|…` and `…|Type|…` can be accepted.
- **Photos read before this version** have no kept read: a folder or dates read them again; picked photos are always read again.
- **The command line** `keepsake ai aircraft scan` keeps reads for review; `--accept` accepts them at the saved levels.
- Not done: an `ai.aircraft` job's lines themselves (their text and position) are not kept, only the marks they give, so a new airline added to the list needs the photo read again; a filter by what was found (all Jet Airways photos).

**Online registration lookup, the same aircraft's other photos, and its burst** (2026-11-13, product owner: "once an aircraft registration is recognized use online resources to query the registration and get back the relevant information that can be used to tag the picture … other pictures that also have the same registration but not the other tags should be tagged as well with that info … look at the pictures before and after within a 10 second window on both sides and apply the same tags as long as the pictures are identical"). Chosen in answers: **adsbdb.com, turned on in Settings** (over hexdb.io, or both); its answer **offered in the review window** (over trusted and added with the registration); the same plane's other photos **suggested in the window** (over added automatically); neighbours **near-identical by On-device AI** (over any photo within 10 s).
- **The lookup** (`ai::aircraft::lookup`): `GET https://api.adsbdb.com/v0/aircraft/<REGISTRATION>`, open source (MIT), no key, aircraft data from PlaneBase. Only the registration's text is sent. Off until turned on (Settings → Read aircraft, `ai.aircraft_lookup`); then the aircraft worker looks up the registrations a read gives (read at least 60 % surely, at most three a photo), one request at least 1.1 s apart, as adsbdb publishes neither terms nor rate limits. Every answer, found or not, is kept (`aircraft_lookups`, **schema v17**), so a registration is asked about once. A failed lookup is logged; the read stands.
  - The type is named from the ICAO type designator (`icao-types.tsv`, about 75 airliners and regional types: `B77L` → `Boeing 777-200LR`), else the manufacturer and the model (`Boeing 777`). The registered owner is the airline only when it is in the airline list (owners are often leasing companies).
  - In the window the registry's type and airline are offered beside what was read, marked "(adsbdb)", ticked; a painted type it disagrees with is offered unticked; the type from the look is not offered then. A line says what the registry knows ("C-FIUJ: Boeing 777-200LR, Air Canada, Canada"; "adsbdb does not know VT-JEX").
  - Checked against the live service: C-FIUJ answers with type `777 233LR`, `icao_type` `B77L`, owner Air Canada; VT-JEX (Jet Airways, no longer flying) is unknown (404).
- **The same aircraft's other photos** (`scan::same_registration`, `add_to`): after a photo is accepted with a registration and an airline or type, the window lists the library's other photos with that registration that lack them, with one **Add to N photos** (or Not now).
- **Its burst** (`scan::neighbours`): the photos taken by the same camera within 10 seconds either side (`Ai::taken_near`), each with how alike it is by On-device AI's image comparison; those at least as alike as Duplicates' bar for photos moments apart (`COSINE_BURST`, 0.88) are ticked. Accept gives the ticked ones the same keywords. Photos not analysed by On-device AI are listed, "not compared yet", unticked.
- **Dependencies:** no new crate. adsbdb.com is a new external data service (no code linked); `Http` gains `get` on the existing ureq client.
- Not done: hexdb.io or other registries as a fallback; looking up a registration again later (an unknown one stays unknown); the operator's ICAO code to name the airline when the owner is a lessor.

**Registrations misread as digits, and the same-shot window** (2026-11-14, product owner: "the aircraft registration is very clear and visible in the picture in two locations at tail and under wing. OO-SFO!", "add one variable slider under read aircraft which is the +/- seconds to look for, we will start by 10", "for using tag with AI … the tags that were generated by it to be applied to identical pictures in the + 10 -10 second range with same camera same lens").
- **`0O-SFO` is OO-SFO.** A7202143.jpg's tail registration was read (88 %) as `0O-SFO`: the zero kept it from being Belgium's `OO-`. A dashed word that fits no country is tried again with digits that look like letters read as letters (0→O, 1→I, 5→S, 8→B) in the prefix, the rest, or both, and kept when it then fits a country; only in a part that already has a letter, so a row of zeros (`00-000`) is not made into `OO-OOO`. The second OO-SFO, small and slanted on the wingtip, is not found by the text detector.
- **The same-shot window** (`ai.same_shot_s`, 1–60 s, 10 at first): a fourth slider in the review window, kept with the others. A same shot is now the same camera **and lens**, within the window, alike by On-device AI's comparison (`COSINE_BURST`).
- **Tag with AI gives its tags to the same shot**: after a photo is tagged, the alike photos of its same shot get the same tags, recorded as given by that AI (`cloud::tag_asset`, the render service's `with_same_shot`).
- **`00-SFO` too, and the Dreamliner, and a window that kept asking** (2026-11-14, product owner: "it worked on the jpg but not on the raw file"; "A7202202.arw … has registration C-FVLU and it reads as a dreamliner and nothing was picked"; "the read aircraft window is returning nothing"). The RAW of A7202143 reads both of OO's letters as zeros (`00-SFO`): digits are now read as letters in either part when the word has a letter anywhere (a word of digits only, `00-000`, still gives nothing). A painted type that says the registry's type less exactly ("Boeing 787 Dreamliner" for adsbdb's "Boeing 787-9") agrees with it and stays ticked; a different variant ("777-300ER" for "777-200LR") is still unticked. The window was stuck on "Reading…": each answer looked for every waiting photo's neighbours and thumbnails (1,150 photos, 16,688 neighbours: over 20 s of queries alone), and once reading had finished it asked again 150 ms after every answer, without end. Now thumbnails and neighbours come only for the photos on screen (`aircraft_review`'s `shown`); it asks again only while reading goes on, when a slider moves or when more photos are shown; Accept all, for a photo whose neighbours were not shown, gives the keywords to the alike ones as they would have been ticked.
- **Aer Lingus' EI-EWR** (2026-11-14, product owner: "A7202769.jpg reads air Lingus but the read aircraft does not pick it up"). Its title, in Aer Lingus' curly letters, is not read by the text model, but the registration was read as `El-EWR` and the type as `CA330-200`. A small l in a word otherwise in capitals is read as a capital I (a word in small letters, a signature such as `el-kays`, is still not a registration); an Airbus model with its variant written alone (`A330-200`) is its type, also with one stray letter before it. With the online lookup, EI-EWR then names the airline.
- **A closer look** (2026-11-14, product owner: "A7202535.arw, read airlines name, Registration is there and clear could nor pick it up"). The photo is 4,519 px across and the aircraft fills a third of it; the detector sees it at most 2,560 px across, so the registration (XA-MBA, 15 px high) shrank to 8 px and was not found. When an airline's name is read but no registration, and the photo was shrunk by more than a quarter, the part around the name (five times its width to either side, half that above and below) is read again at full size. Those lines are added to the rest. On the 30-photo sample nothing was lost, one more registration was found (G-ZZZA, British Airways), and the time was about the same (212 s against 207 s): only photos with a name and no registration are read twice, and only a part of them.
- **Neighbours accepted with a photo, and the order** (2026-11-15, product owner: "if I accept a picture and all the pictures within its vicinity, then automatically it should not present them again as I already accepted and confirmed"; "the list should be displayed in the order of higher confidence and more tags then the dismiss ones"). The neighbours ticked when a photo is accepted (its same shot) get its keywords, as before, and now also count as accepted: they leave the list at once and are not asked about again. One not read yet is kept as accepted (an empty read made at 0, `accept_aircraft_unread`); when its read comes, it stays accepted (only a photo read before goes back to waiting when read again). A neighbour already accepted or dismissed keeps its review (it still gets the keywords). Accept all shown skips a photo accepted as an earlier one's neighbour. The list puts the photos waiting for review first, those offering more marks first, then those read more surely (the mean of the offered marks' percentages); accepted ones next; dismissed ones last. After Stop the window keeps saying "Stopped" while photos are left unread (a refresh after stopping showed "0 of 1 photos read.").
- **Only what can be accepted is listed** (2026-11-16, product owner: "with read aircraft it should only display the ones that need to be accepted, why are we displaying the dismissed and we can do nothing with?"). The owner's library had 3,158 reads waiting for review that had found nothing at all (no registration, airline or type, and no look), against 10 with something to accept: the window was mostly photos whose only button was "Nothing to keep". Now a read that finds nothing is set aside as dismissed when it is read; those read before are set aside when the window first opens on them (`dismiss_empty`); and the report's "Waiting for review" leaves them out. The window lists only the photos waiting with something to accept at its levels; those whose marks are all below the levels are counted apart ("N more photos with marks below these levels") and come back when a slider is lowered. A photo offering only the type it looks like still has that to accept. "Show accepted and dismissed too" shows everything, as before. A photo accepted as a neighbour before it was read stays accepted.
- **Only the text on the aircraft** (2026-11-16, product owner: "it looks like the model reads everything that is on the picture; we need to narrow the reading of the airline name and registration to just what is on the plane"; chosen: "Add an aircraft finder"). On the 30-photo sample the text reader also read restaurant signs ("Wendy's", "HAMBURGERS"), taxiway and stand signs ("D7 06L-24R", "PAD 3", "STOP"), a building ("CBRE"), alliance boards and the photographer's signature; an airline's name on a terminal or a vehicle would have been taken for the plane's. Now YOLOX-s (Apache-2.0, 35.9 MB, downloaded with the text models; `ai::aircraft::planes`) finds the aircraft first (COCO's airplane, at least 0.3 sure, at 640 px), and only the text on them is kept: an aircraft taking 60 % or more of the picture's long side is read in the whole picture, keeping the text whose centre is inside its box grown by 8 %; a smaller one is cut out with that margin and read at full size (distant aircraft read better). With no aircraft found (a close-up of a tail) or no finder installed, the whole picture is read as before; at most four aircraft per picture. Sample: an aircraft found in all 30; nothing lost, one registration more (C-GSWJ); the background text gone; time about the same (66 s against 72 s). Cutting out a big aircraft was tried first: the reader then lost SAUDIA beside its Arabic (DSC03440), so big ones are read whole. Settings offers the finder alone (35.9 MB) to those who already have the text models; without it Read aircraft reads the whole picture.

## ADR-042 — Edit suggestions for Photoshop and Topaz Photo

**Status**: Accepted (2026-11-11, product owner: "I want a new right click option that will analyze the image and give edit suggestions using Photoshop or Topaz"). Chosen in answers: **both** (measured on this computer first, then an AI when asked; over cloud only or this computer only), **kept in Keepsake** (over only shown, or also a note in the sidecar), **one photo at a time** (over a selection).

**Context.** The owner edits in Photoshop 2026 and Topaz Photo, both already in their Open in list (`[open.apps]`). Tag with AI (ADR-036, ADR-038) already sends a 1024 px thumbnail to Claude, ChatGPT or Gemini with keys in the OS credential store, on the render service's queue.

**How it works.**
1. **Right-click a photo → Edit suggestions…** (or **Edit suggestions** in the viewer) opens a window for that photo.
2. **Measured here** (`ai::suggest::measure`), from the 1024 px thumbnail: the middle, darkest 5% and brightest 5% tones; the share blown out (every channel 250 or more) and pure black (4 or less); a colour cast from the near-grey pixels (saturation under 0.2, mid tones; only judged when at least 3% of the photo is near-grey); grain (Immerkær's noise estimate, the 20th percentile of 16 px blocks, so detail does not count); sharpness (the strongest 1% of Laplacian edges); a tilted horizon (the commonest angle of strong edges within 15° of level, believed only when 40% of their weight is within a degree of it, and reported between 0.7° and 10°). Plain arithmetic; well under a second.
3. **Rules** (`ai::suggest::rules`) turn the measurements into suggestions, each with what was found and how to do it in **Photoshop** (Camera Raw panel and slider, with a value to start from; Smart Sharpen; the Crop tool's Straighten) and in **Topaz Photo** (Adjust Lighting, Balance Color, Denoise, Sharpen, Super Focus), or nothing for a program that has no tool for it (Topaz cannot bring back blown highlights). The rules cannot see what the photo is of, so each says what it measured ("unless it is meant to be dark"), and a black-and-white photo is not told to add colour.
4. **Ask an AI** (when the user presses Ask Claude / ChatGPT / Gemini): the thumbnail, re-encoded as JPEG, and the measurements in words go to the provider picked, with the same keys and models as Tag with AI. The answer is held to a JSON schema: a summary and up to 6 suggestions, each with a title, why, Photoshop steps and Topaz Photo steps (kept: at most 8, text cut at 700 characters). It is told never to name or guess who a person is. One job (`ai.suggest.claude`, `ai.suggest.openai`, `ai.suggest.gemini`) on the cloud worker that already sends Tag with AI's photos; asking one AI drops a question still waiting for another. The window says what it sends and roughly what it costs before the button is pressed (the same cost per photo as tagging: about 2¢ with Claude Opus 5.5).
5. **Open in Photoshop / Open in Topaz Photo** open the original with the program set up for that file type in Settings → Open in (`open_external`). Keepsake never changes the original; edits saved there are the program's.

**Decisions.**
- **Kept in the catalog, not the sidecar.** Schema v15 adds `edit_suggestions` (asset, the measurements as JSON, when, the AI's answer as JSON). Opening the window again shows them at once and costs nothing. **Measure again** measures anew and drops the AI's answer to the old measurements; **Ask … again** replaces the answer. They are advice, not metadata, so nothing is written next to the original and a rebuilt catalog does not have them.
- **The three providers share one request path.** `cloud::Task` (what the AI is told, the question, the schema) is what each provider module now takes; `cloud::send` asks the key and model and reads the answer. Tagging is a `Task` too (`tag_task`), so its requests are unchanged (its tests pass as they were). Gemini's schema has `additionalProperties` taken out at every depth.
- **Measuring runs in the command**, not on the queue: it is a fraction of a second on a cached thumbnail and the user is waiting for it. With no thumbnail yet, one is queued first and the window looks again every 1.5 s. The AI question, which takes seconds and the network, is a job.
- **One photo.** A selection would cost money per photo and needs a way to step through the answers; not built.
- **Noise and focus are rough.** The thumbnail is a small JPEG, which averages grain away and hides missed focus, so the thresholds are low and the window says so. The AI is told the same.

**Dependencies.** None new (no crate, model or tool).

**Not done.**
- A selection or a folder at once.
- Measuring the full-size picture (better noise and focus), or reading ISO from the file's metadata.
- Turning a suggestion into a Camera Raw preset or an XMP develop setting the program would apply by itself.
- Saving the suggestions to the sidecar (offered, not chosen).
- Subject-aware rules on this computer (faces are found by ADR-040, but not used here yet).
- macOS: built and tested in CI only.

---

## ADR-043 — Aircraft report

**Status**: Accepted (2026-11-14, product owner: "I want to have the airlines, aircraft type, registration and then the total number of photos I have"; then "I want this report in the application under reports").

**Context.** Read aircraft (ADR-041) and the owner's own keywords put `Aircraft|Airline|…`, `Aircraft|Type|…` and `Aircraft|Registration|…` on their photos, and on-device AI tags aircraft photos `Airplane`. The owner wanted one page of what that adds up to. A first version was a separate web page made from the catalog; this puts it in the app.

**Decision.**
- Tools → **Report** has two reports: **Library** (as before) and **Aircraft**. The one shown last is shown again.
- **Which photos count:** an item with the `Airplane` tag (keyword or AI tag, or a tag below it) or any keyword under `Aircraft`. Airlines, types and registrations come only from those keywords: typed, or found by Read aircraft and accepted. Reads still waiting for review are counted apart ("Waiting for review") and named nowhere else, so the report never shows a guess as a fact.
- **Totals:** aircraft photos; distinct shots (copies of one picture in several folders, same file name and capture time, counted once: the owner's library keeps the same picture in, for example, 2019/January and Edited/WebSite); how many name an airline, a type, a registration; how many different airlines, types and registrations; reads waiting.
- **By year:** aircraft photos per capture year, and how many of them name something (oldest first, undated last).
- **Airlines, Types, Registrations:** one table at a time, most photos first, with Find (name, airline or type). Each row: photos, different registrations, up to three airlines and types (most photos first), first and last capture day. A row's name opens its photos in the library (the keyword as the tag filter), and **Report** goes back to the same table.
- **Export to CSV…** writes the totals and all three tables to one file (UTF-8 with a byte-order mark, like the library report).
- From the catalog alone (`AircraftReportRepo::aircraft`): two scans of `asset_tags` and one of the items found; no media file is read. Counted on the owner's library: 46,491 aircraft photos, 41,790 distinct shots.

**Not done.** A chart of airlines over time; counting the type the picture looks like (it is only offered, never a keyword unless accepted).

**Addition: the Waiting for review tile opens them** (2026-12-03, product owner: "make the waiting tile open the review window"; 2,634 were waiting with no way to reach them all but year by year). The tile is a button: it opens the Read aircraft review window (job `{ waiting: true }`) on exactly the photos it counts, every read waiting for review that is not empty (`Ai::waiting_aircraft_ids`, the same filter as the count), the latest taken first. Nothing is read; Stop has nothing to stop. Accepting or dismissing there is as anywhere else. Tests: integration (`aircraft_tests`: the ids are those counted, latest first, an empty or accepted read left out); mocked Playwright (`report.spec.ts`: the tile opens the window on the waiting photos, no read started).

## ADR-044 — Aircraft age and route

**Status**: Accepted and built (2026-11-18): part 1 (age) and part 2 (route).

**Context.** The product owner asked: "go through each aircraft registration and get information around age of aircraft that is dynamic, so today it is one year next year it will be 2 and so on … dynamically calculated when the picture is selected", and for the route: "use the time and date of the photo combined with the registration and figure out the point of departure and point of arrival … maybe we can add an add route right click". adsbdb.com (ADR-041, addition) gives no build date, so a second source was needed.

### Part 1 — the aircraft's age

**Sources checked** (2026-11-18, measured on the downloads):

| Source | Field | Coverage | Terms | How | Size |
|---|---|---|---|---|---|
| OpenSky `/api/metadata/aircraft/icao/<icao24>` | — | gone (HTTP 410) | — | — | — |
| OpenSky aircraft database, snapshot 2024-04 | `built` (97% `YYYY-01-01`, so a year); `firstflightdate` almost empty | 49% of all aircraft; 25% of airliner types; 3 of 10 sample registrations | OpenSky Terms of Use: limited, non-transferable, non-commercial; credit OpenSky. Bundling is not clearly allowed; downloading on the user's computer is | downloaded once, looked up here | 94.5 MB CSV → 4.8 MB kept |
| OpenSky "complete" snapshot 2025-08 | `built` | 10% of airliner types | as above | — | 108 MB |
| ADS-B Exchange `basic-ac-db.json.gz` | `year` | 22% of airliner types | no published licence; no redistribution; commercial use needs written permission | — | 16 MB |
| hexdb.io, adsbdb | none | — | — | — | — |
| Typed by the user | year or date | always | — | — | — |

**Decision** (the owner: "go with your recommendations"):
- **Typing it is always possible**: the inspector's **Aircraft built** field (a year, `2014`, or a date, `2014-03-05`), once per registration. **Forget** removes what was typed.
- **OpenSky's database, optional**: with **Look registrations up online** on, Settings → Read aircraft → **Build years (OpenSky)** → **Download it (94.5 MB)**. It is downloaded from `https://s3.opensky-network.org/data-samples/metadata/aircraftDatabase-2024-04.csv`, pinned by size and BLAKE3, cut down to `aircraft-built.tsv` (256,567 aircraft with a date; transponder code, registration, built) in the user's cache folder, and the CSV deleted. Its build years are looked up on this computer: **nothing more is sent**, and nothing about a photo. **Delete it** removes the file; years already kept stay. ADS-B Exchange was not used (no licence).
- **Stored: the fact, never the age.** When a registration's aircraft was built is kept in the catalog (`aircraft_built`, **schema v18**: registration, `YYYY` or `YYYY-MM-DD`, source `opensky` or `typed`; typed wins over OpenSky), and as a keyword on photos: `Aircraft|Built|2014` (accepted in the review window, marked "(OpenSky)", like the registry's type; typed: put on every photo of that registration, in place of another year). A stored age would be wrong a year later, and keywords go into the XMP sidecars, so the age is not stored.
- **Worked out when shown** (`aircraftAge.ts`): the inspector and the viewer's information panel show, for a photo with an `Aircraft|Registration|…` keyword, **Aircraft age** (to today: "about 12 years (built 2014)") and **Age in this photo** ("about 9 years (built 2014, photographed 2023)"; none for an undated photo or one dated before the aircraft was built). With a date: whole years, a birthday not yet reached not counted. With only a year (most of OpenSky's): the years between, said "about", as it may be one less. Tools → Report → Aircraft, Registrations: **Built** and **Age** columns, both sortable; Age counted to the day the report opened. The CSV has Built (not Age, which would date).
- **Getting it**: `lookup::Found` keeps `mode_s` (adsbdb's transponder code, which stays with the airframe), `built`, and `version` (2). OpenSky's year is found by transponder code, else by registration. Answers kept before version 2 are asked again once, in the background: the aircraft worker, when it has nothing to read, asks about one (the longest ago first) every 1.1 s (`MIN_GAP`), and waits ten minutes after a failure or when none is left. Downloading the database gives the registrations already looked up their year at once (no network).
- **Off until turned on**, under the existing lookup setting, whose explanation now names OpenSky and says nothing more is sent.

**Failure behaviour.** No database and nothing typed: "When C-FJZS was built is not known", with the field to type it. A download that fails, is cancelled or does not match is deleted and said in Settings. An old lookup that cannot be asked again (offline) stays as it was and is tried again ten minutes later.

**Dependencies.** No new crate. OpenSky's aircraft database is a new **data** dependency: crowd-sourced, provided "as is", OpenSky Network Terms of Use (non-commercial; credit "The OpenSky Network, https://opensky-network.org"). It is never bundled or committed: each user downloads it.

**Not done (part 1).** An `age` search filter; a newer snapshot (the 2025-08 one has fewer build dates); the age in exported files.

### Part 2 — the flight's route (Add route)

**History checked first** (2026-11-18, the owner's API client, `GET /api/flights/aircraft`, photo time ± 12 h): without an account every request is refused (403 "You cannot access historical flights"). With it, every photo from September 2023 on found its flight (6 of 6: C-GBIJ 31 May 2026, ROU2000 leaving YYZ 15 min before the photo; C-FSBV June 2025, ACA91 landing at YYZ; C-GEKZ November 2024, ACA443 YOW → YYZ; D-ABVZ May 2024, DLH470 FRA → YYZ; D-AIXI September 2023, DLH494 MUC → YYZ); August 2022 and March 2018 found nothing (404). The owner's catalog has about 1,150 photographed registrations from 2018–2022 and 75 from 2023 on. Told this, the owner said: "Build it", approving the `aircraft_flights` table.

**Decision.**
- **Right-click photos → Add route…** (beside Read aircraft; disabled, with a tooltip, until the setting is on and an OpenSky client is saved). A window lists the photos; for each with an accepted `Aircraft|Registration|…` keyword, the flight is found in the background and offered: **from and to** (IATA code, country; ICAO code when the airport has no IATA one; "Not known" when OpenSky did not see it), the **flight number**, and where the photo is in it ("Taken 15 min before take-off (12:16 UTC)"). The keywords offered, each ticked and untickable: `Aircraft|From|YYZ`, `Aircraft|From country|Canada`, `Aircraft|To|LHR`, `Aircraft|To country|United Kingdom`, `Aircraft|Flight|AC856`. Only what is accepted becomes keywords (catalog and sidecars), recorded as from the aircraft reader.
- **The flight number** (the owner, while it was built: "maybe we should include the flight number as a tag"): the callsign's airline code becomes the code the flight is sold with, `ACA856` → `AC856`, `DLH470` → `LH470`, from `airline-codes.tsv` (80 airlines, hand-made from the airlines' published codes). A callsign of an airline not listed, or one that is not code and number (`BAW12AB`), is kept as it is. The window shows both ("Flight AC856 (callsign ACA856)").
- **Which flight** (`route::pick`): the one that took off or landed nearest the photo, within 3 hours; in the air at the photo's time counts as nearest, and the nearer end says departure or arrival. Flights within 10 minutes of each other are as near: the photo's GPS picks the one whose airport is clearly nearest (by 5 km), otherwise both are offered and the user chooses. Never a silent guess. Flights that day but none within 3 hours: "No flight near this time", pointing to **Shift time** (a camera on the wrong time zone gives the wrong flight). No flights at all: OpenSky's history (back to about 2023) and coverage are said.
- **What is sent**: to opensky-network.org, the transponder code (from the registration lookup's `mode_s`; looked up first if not kept) and a UTC day: `begin` = the day's start, `end` = 23:59:59 (under 24 hours, 4 credits). The photo's ± 3 hours decide the days asked (one, or two near midnight); the prompt's ± 12 hours window was changed to whole UTC days so the answer can be kept per day. No photo is sent. Explained beside the setting: "Sends the aircraft's transponder code and the day and time the photo was taken (within 12 hours) to opensky-network.org to find the flight. This tells OpenSky when you photographed that aircraft. No photo is sent."
- **Kept**: every answer, by transponder code and UTC day (`aircraft_flights`, **schema v19**), empty answers too, so an aircraft and day is asked once and the photos taken beside it use the same answer.
- **Account**: Settings → Read aircraft → **Find the route online (OpenSky)**, off at first; then the **OpenSky API client** (client ID and secret) is saved in Windows Credential Manager / the macOS Keychain (`keyring`, as the AI keys; `opensky-client-id`, `opensky-client-secret`), never in `config.toml` or the log, with **Test** (asks for a token) and **Remove**. The token is kept for its 30 minutes and renewed a minute before it runs out; a 401 asks for a new one once.
- **Work**: `ai.route` jobs, one at a time, 1.1 s apart, in a route worker of the render service (not the aircraft worker the prompt named: that one stops when the text models cannot be loaded, and Add route needs none).

**Failure behaviour.** Credentials refused: "OpenSky refused the client ID and secret: check them in Settings → Read aircraft" (not tried again). 429: "OpenSky's daily limit is reached; Add route goes on tomorrow", and the job is tried again later. Offline or 5xx: tried again later with the usual back-off. Nothing is written until the user accepts.

**Dependencies.** No new crate. New data: **`airports.tsv`** (8,337 airports with an IATA code, 487 KB, built in) from OurAirports `airports.csv` and `countries.csv` (https://ourairports.com/data/; the data repository is under **The Unlicense**, public domain), made by `scripts/make-airports.py`; **`airline-codes.tsv`** (hand-made facts). New service: **OpenSky Network REST API** (free account; OpenSky Terms of Use, research and non-commercial use; about 4,000 credits a day).

**Addition (2026-11-19): look up aircraft on Flightradar24 (one batch job).** Asked: use the Flightradar24 API "just to get some extra data about the aircrafts … by passing the registration", as an option in Settings, "one batch job". Flightradar24 has no aircraft endpoint, so the job asks Flight summary (light) for each accepted registration's latest flight (`limit=1&sort=desc`) in the last two weeks, then the two before for those not found (14 days is its limit per question): its type, operating airline, livery and transponder code. 2 credits per aircraft found, none otherwise; [`GAP`] 6.5 s between questions (Explorer: 10 a minute); [`BATCH`] 25 registrations per job, queued again while some are left (Stop drops the queued one). Kept with the registration's lookup (`Found.fr24`, in the JSON already kept: no schema change) and deleted 30 days after it was asked (FR24's storage rules; `fr24::forget_expired`, run with the flights' deletion). While kept: its code is used for OpenSky (`icao24_of`: typed, then adsbdb, then Flightradar24), and Read aircraft offers its type (`icao-types.tsv`) and airline (`airline-codes.tsv` gains a name column, as `airlines.tsv` names it) where adsbdb knows nothing; what the user accepts stays. No build year, owner or serial. No new dependency.

**Addition (2026-11-19): Flightradar24 as a source (the owner's API subscription).** Asked: "use the flight radar 24 api to get the historical flight information … related to the registrations I have"; the owner has an FR24 API plan (fr24api.flightradar24.com, separate from the website plans). Settings → Read aircraft → Flights from: OpenSky (default) or Flightradar24. Flightradar24's Flight summary (light) is asked by **registration** (`registrations=PH-BKO`, one UTC day per request, `Accept-Version: v1`, Bearer token), so no transponder code is needed; flight summaries start 2022-06-01, but how far back depends on the plan (the owner's gives the last 30 days only: older photos are not found with it); it costs 3 credits per historical flight returned (more than 30 days old), none for an empty answer, so Test asks for a registration that does not exist. The token is kept in the OS's credential store (`flightradar-api-key`), never in a file. **Licence:** FR24's storage rules say data from the API "should not be stored for more than 30 days" and must then be deleted. The owner chose: keep the answers 30 days, and keep the keywords they choose to accept on their photos. So a new table (migration 0020, approved by the owner) `aircraft_flights_fr24 (registration, day, flights, asked_ms)`, apart from OpenSky's answers (kept for good): an answer older than 30 days is not used and is deleted (`route::forget_expired`) when the render service starts and before each Flightradar24 job. The flight number is FR24's (`flight`) when it gives one; the destination is where it landed when diverted. No new dependency.

**Addition (2026-11-19): a transponder code typed, a photo's time zone.** PH-BKO joined KLM after OpenSky's April 2024 snapshot and adsbdb does not know it, so no source gives its code. The owner chose to type it: the Add route window offers a field when the code is not known (and Change when it is). It is kept with the registration's lookup (`Found.typed_mode_s`, in the JSON already kept: no schema change), used before adsbdb's or OpenSky's, kept when the registration is asked again, and not forgotten by Ask again. **Set time zone** (asked for: "set the timezone for a specific picture by +/- UTC"): `MetadataService::set_capture_offset` keeps the time the camera's clock showed and changes its offset from UTC (−12:00 to +14:00), in the catalog and the XMP sidecar like Shift time; the original is not written. Its capture source becomes `sidecar` (where the time is now kept; a new `user` source would need a schema change, as `capture_source` has a CHECK of its values), and the Eastern clock setting leaves a time from a sidecar as it is. Offered per photo in the Add route window.

**Addition (2026-11-19): the camera's clock, Ask again, the window.** The owner's A7 III marks every photo UTC−05:00, in summer too (72,000 photos; none at −04:00), though its clock is put forward for daylight saving, so Add route looked an hour late from March to November. A setting (Settings → Read aircraft, and in the Add route window), off by default: *Camera clock on Eastern time, changed for daylight saving*. With it on, a photo marked UTC−05:00, or with no time zone, is read as Eastern time with daylight saving by its date (Canada and US rules: from 2007, second Sunday of March to first Sunday of November; 1987–2006, first Sunday of April to last Sunday of October; 02:00 local), written in `route::eastern_offset` rather than a time-zone library (no new dependency). Other offsets are kept. Only Add route reads it: the catalog's capture times and the photos are not changed (Shift time remains the way to correct those). **Ask again** forgets the flights kept for the photo's aircraft and days (and a registration lookup that did not know the aircraft) and asks once more; before, a photo's answer was kept for good, so running Add route again changed nothing. The window was laid out with Read aircraft's 96 px grid, and its 160 px picture ran over the text: it has its own layout now.

**Addition (2026-11-18): transponder codes adsbdb does not know.** Add route needs the aircraft's transponder code, and adsbdb did not know PH-BKO (a KLM 787-10). The owner chose two fixes: (1) OpenSky's aircraft database (already approved above) is now cut down to every aircraft's code and registration, not only those with a build date (`aircraft-built.tsv` starts with `#keepsake-aircraft\t2`; a file kept before is offered again in Settings), and its code is used when adsbdb gives none; (2) an answer adsbdb did not know is asked again after 30 days, in the idle background sweep, as adsbdb learns of new aircraft. No new dependency, service or schema change. The snapshot is from April 2024: aircraft registered later are found only once adsbdb knows them.

**Not done (part 2).** A folder or dates at once; a paid provider with older history (FlightAware AeroAPI and the like); airports without receiver coverage; the same-shot neighbours accepted with a photo (each photo is accepted on its own; they reuse the kept answer); the viewer's menu.

## ADR-045 — National aircraft registers; Flightradar24 for new registrations

**Status**: Accepted (2026-11-20, product owner: "download aircraft register option with and on demand update, incorporate in schema and figure out how to use it to identify and tag aircrafts", then "add the FAA register to the plan"; chose the `zip` crate over the system's `tar`; asked "I want to modify the process for flight radar to run on demand for new registrations that have not been processed" and "add a call to get the flight radar information if I tag a photo with a new registration").

**Context.** Transport Canada publishes the Canadian Civil Aircraft Register (`ccarcsdb.zip`, about 4.5 MB, daily; Open Government Licence – Canada) and the FAA the Releasable Aircraft Database (`ReleasableAircraft.zip`, about 73 MB, daily; US government work). Both give, per registration, the maker and model, serial, build date (Transport Canada a date, the FAA a year), transponder code and owner. 616 of the owner's 1,465 registrations are Canadian (515 in the register) and 156 US (133 in it). No other country's register is a free bulk download that matches the library (the UK's G-INFO is paid; Australia's, New Zealand's and Brazil's are free but hardly used here).

**Decision.**
- Settings → Read aircraft → **National aircraft registers**: Download, **Update now** and Remove for each. Update now sends `If-Modified-Since` with the date of the file imported (`curl --time-cond`): unchanged, nothing is downloaded. Downloaded with the system `curl` (as the models), named `Keepsake/<version>` (the FAA refuses curl's own name and one with a web address), into `<user cache>/keepsake/models/registers/`, read, and deleted. Runs in a background thread with progress (`aircraft://register`), like the OpenSky database.
- Imported into the catalog (migration 0021, approved with the feature): `aircraft_register` (registration, source, maker, model, the type as Keepsake names it, serial, build date, transponder code, the owner when a company and the airline it is, registered or not) and `aircraft_register_sources` (the file's date, when imported, rows). Transport Canada imports in about 2 s, the FAA in about 20 s (320,000 aircraft); together about 39 MB.
- **Privacy:** only owners that are companies are kept (Transport Canada `Entity`; FAA registrant types 3, 5, 7, 8); no owner who is a person, and no address, is kept. The airline is the owner only when it matches the airline list (a bank or lessor is none; `LP`, `LLP` added to the company words; FedEx's `FEDERAL EXPRESS`).
- **Type names:** a register's model becomes Keepsake's type through ICAO designators (`737-990ER` → Boeing 737-900ER, `737-8` → Boeing 737 MAX 8, `737-8CT` → Boeing 737-800, `CL-600-2D24` → Bombardier CRJ900, `A320-251N` → Airbus A320neo, `BD-500-1A11` → Airbus A220-300, `ERJ 190-400` → Embraer E195-E2); other aircraft keep the maker and model (`Cessna 172S`).
- **Use:** the build year (typed, then a register, then OpenSky's database); the transponder code for Add route (typed, adsbdb, a register, then Flightradar24); Read aircraft's type, airline and build year where adsbdb knows nothing (`register::with_register` in `scan::found_for`); the inspector shows the register's entry. **Identification:** a registration read that no register lists but that exactly one registered aircraft matches with one character text recognition confuses (2/Z, 0/O/D/Q, 1/I/L, 5/S, 8/B, 6/G, 7/T, 4/A, U/V) is offered as that aircraft, the one read beside it unticked (`register::near`, `scan::offer_for`); with any one character the near marks were nearly always several. The registered marks are kept in memory until the register is imported again.
- **Flightradar24:** a registration is asked about once, when new (never asked): after the 30 days its answer is deleted but when it was asked is kept (`Fr24Aircraft.expired`), so it is not asked again unasked. **Look up N new registrations** in Settings; and, on by default (`ai.fr24_auto`), new registrations are looked up on their own: the Flightradar24 worker looks for some every minute while idle (`fr24::AUTO_EVERY`), so a registration tagged by hand or accepted in Read aircraft is asked about within a minute.

**Dependencies.**

| Crate | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `zip` (default features off; `deflate`) | 9.8 | MIT | runtime, keepsake-core | Reads the registers' ZIP files. Pulls in `flate2`, `miniz_oxide`, `zlib-rs` (already in the tree; MIT/Apache-2.0/Zlib), `crc32fast`, `indexmap`, `memchr`, `getrandom` (MIT OR Apache-2.0), `typed-path` (MIT OR Apache-2.0), `constant_time_eq` (CC0-1.0 OR MIT-0 OR Apache-2.0). None GPL. |

**Not done.** Other countries' registers; the FAA's deregistered aircraft (`DEREG.txt`, 278 MB); a registration read with two characters wrong.

### ADR-044 addition — the flight in or out the source did not see; ends from the callsign (2026-11-20)

**Context.** A7402578.ARW: CN-RGY photographed at 00:00 UTC landing at Toronto from Casablanca. OpenSky saw only RAM211B leave YYZ at 02:30 UTC, and not where it went (over the Atlantic); it never saw the flight in. With no landing seen before the photo, the missing leg (between a landing and a take-off) could not be worked out, and the take-off, 150 minutes after the photo, was offered alone.

**Decision.**
- `route::missing_end`: when nothing was seen before the photo and the first take-off seen is 40 minutes to 6 hours after it, the flight in is offered (to where that take-off left from; from where it went, most likely, as aircraft fly out and back); the same way round for the flight out (nothing seen after the photo, the last landing 40 minutes to 6 hours before it). Offered beside the flight seen, never alone in its place: the user chooses ("Flight in not seen (worked out from the next take-off)").
- `route::fill_ends`: with Look registrations up online on, each flight with one end not seen is completed from where its callsign usually flies (adsbdb's flight routes, `https://api.adsbdb.com/v0/callsign/<callsign>`; the service already used for registrations, nothing else sent), only when the end seen is the route's. Asked once per flight (`route_asked`, kept with the flights); also for days already kept, so Add route run again fills them.

**Not done.** The flight number of the flight in (RAM210): adsbdb gives routes by callsign, not the callsign of a route.

### ADR-044 addition — OpenSky's limit: wait until it allows more (2026-11-20)

**Context.** At its limit OpenSky answers 429 with `X-Rate-Limit-Retry-After-Seconds` (61,899 s on 2026-11-20 at 17:58 UTC: not midnight). Keepsake retried every minute, and after a few tries failed the photo (55 that day); the window said "Asking OpenSky…".

**Decision.** `Http::get_wait` returns the wait a response asks for; `OpenSky` keeps it and asks nothing before (`AiError::Later`, `route::limit_reached`: "OpenSky's limit is reached (it allows more at …); Add route goes on by itself then"; an hour when it does not say). The route worker defers the job and every queued route job until then (`JobsRepo::defer_kind`), attempts not counted, never failed; the window's `later` state says so.

### ADR-044 addition — Fill in route keywords; the flight report (2026-11-20)

**Context.** The owner asked for "an api call that takes either flight number and/or to and/or from and return the missing information as tags to the photo", and "a flight report that lists all the flights that we have captured, from, to, airline, date". adsbdb's callsign routes (already used, ADR-044 addition above) take a flight number (`AT210`) or a callsign (`RAM210`) and give its usual airports; no open source gives a flight number from a pair of airports.

**Decision.**
- Right-click photos → **Fill in route keywords** (`ai::aircraft::complete`, job `ai.route.fill`, on the job queue). From the photo's route keywords: a flight number gives its airports (adsbdb; needs Look registrations up online); From and/or To without a flight number give it from the aircraft's flights kept that day (OpenSky or Flightradar24, nothing asked; the one fitting, nearest the photo within three hours, unless two are as near), else from the flight the other way that day: the numbers one away from its callsign (RAM211 out of YYZ: RAM210, RAM212), kept when adsbdb says exactly one flies the photo's airports (`complete::paired`); when several do (QK893 and QK895 both fly YYZ → IND), the window offers them and the one clicked is tagged (`complete::choose`); a leg not seen between two flights with the same callsign has that number (DAL8885 landed at PHL, next left YYZ: `complete::through`); every airport gives its country (the airport list). Only kinds the photo lacks are added, as the user's keywords (catalog and sidecar); nothing it has is changed; a flight whose route contradicts the photo's From or To adds nothing and says so. A window shows what each photo got, or why not.
- Tools → Report → **Flights** (`FlightReportRepo`): one row per flight photographed (the photos of one camera day with the same registration, flight number, from and to), newest first: date and time, flight, from and to with countries, airline, registration, type, photos; find, sort, open its photos, Export to CSV (`report::flights_to_csv`). Photos with a registration but no route are counted beside it. Read-only.


## ADR-046 — Upload to Flickr

**Status**: Accepted and built (2026-11-21), on `feat/flickr-upload`. Catalog migration 0022 approved by the owner ("yes, approved"). Roadmap item 19.

**Context.** The owner asked to select one or several photos and upload them to their own Flickr account, choosing public or private for each upload. They wanted to see and adjust the tags each photo goes with: its keywords (Lightroom-style `Aircraft|Registration|C-FEJC`, flattened for Flickr, with machine tags as an option), plus the camera make and model and the lens by default. Uploads should run on the job queue with progress and an explained result for each photo, and the Flickr photo id should be kept in the catalog so a photo is never uploaded twice without the owner knowing. Flickr's API uses OAuth 1.0a (not the OAuth 2.0 that SPEC.md first said). Each user registers their own app in Flickr's App Garden; a non-commercial key is free.

**Decision.**
- **The account.** In Settings → **Flickr** the user pastes their own API key and secret. **Sign in to Flickr…** gets a request token (`oauth_callback=oob`) and opens Flickr's page in the browser (`external::open_url`, which opens `https://www.flickr.com/` pages only). There the user allows Keepsake to upload (`perms=write`) and types the code Flickr shows back into Keepsake, which then gets the access token. The card also has **Test the sign-in** (`flickr.test.login`), **Sign out** and **Remove key**. The key, the secret and the sign-in (token, token secret, account id and name) are kept in the OS's credential store under service `Keepsake`, in entries `flickr-api-key`, `flickr-api-secret` and `flickr-oauth`. The request token is kept in memory only. None of these is written to a file, the log or a reply to the UI, or put in an error message (`client::scrub`), and `Debug` output hides them.
- **Signing.** OAuth 1.0a HMAC-SHA1 (`flickr::oauth`). SHA-1, HMAC and Base64 are written in Keepsake (about 80 lines) and checked against the FIPS 180 / RFC 3174, RFC 2202 and RFC 4648 test vectors and the OAuth specification's own signature example, so **no dependency is added**. (`ring`, already built into Keepsake through rustls, also has HMAC-SHA1, but using it directly would make it a new direct dependency.) A GET carries the signed parameters in its query. The upload signs every form field except the photo, as Flickr's upload API requires. Requests use the User-Agent `Keepsake/0.7` (major.minor only; no address or personal detail).
- **The window.** Right-click photos → **Upload to Flickr…**. The user chooses who may see the photos: Public, Friends and family, Friends, Family or Private (Flickr's `is_public`, `is_friend` and `is_family` flags). **Private** is selected until the user chooses another. Each photo shows its title (the file name) and tags. A photo is ticked unless it is on Flickr already, in which case the window says "On Flickr already (public, 2026-11-01): open it. Tick it to upload it again." Videos are not uploaded.
- **Tags** (`flickr::tags`). Only the user's own keywords are used, not the on-device AI's suggestions. Each keyword becomes its last part (`C-FEJC`). The window offers three options:
  - **Machine tags too**: `aircraft:registration=C-FEJC` for keywords of three parts or more.
  - **Parent keywords too**: `Aircraft`, `Registration`.
  - **Camera and lens as tags** (on by default): `Sony`, `Sony ILCE-7RM5`, `FE 200-600mm F5.6-6.3 G OSS`. Maker names are tidied (`NIKON CORPORATION` → `Nikon`).

  Each tag appears once (ignoring case), at most 75 per photo (Flickr's limit), with any `"` removed. A tag can be removed (×), or added for one photo or for every ticked photo.
- **The upload** (`flickr::enqueue`, job `flickr.upload`, run by one worker in the render service, `RenderService::with_flickr`). What the user chose waits in `flickr_queue`. The worker sends a JPEG, PNG, GIF or TIFF original as it is (read only); a RAW or HEIF photo is sent as the viewer's full-size JPEG (`render::full`). Files over 200 MB are refused. The photo id in Flickr's answer goes to `flickr_uploads`, together with the photo's page (`https://www.flickr.com/photos/<nsid>/<id>/`), privacy, tags and time. The window checks each photo's state repeatedly and shows one of: waiting, uploading, trying again (with the reason), uploaded (with **Open on Flickr**) or not uploaded (with the reason). **Stop** removes the uploads not yet started.
- **Errors.** Flickr's error codes are explained in plain words:
  - 5: Flickr does not take this file type.
  - 6: the account's limit is reached (a free account keeps 1,000 photos).
  - 8: the file is too large.
  - 96–100: sign in again, or check the key.
  - 105–106, and network failures: tried again later, with the queue's backoff.

  Other errors are final. With no key saved or no sign-in, the job fails at once and nothing is sent.
- **Report → Flickr** (`flickr::account`): what is on the Flickr account, read from Flickr itself, so photos uploaded outside Keepsake are included. It is a tree by Flickr upload date in this computer's time zone: year › month › day, each with its count, newest first, with the newest year, month and day open. A day shows Flickr's own 150-pixel thumbnails (`url_q`, loaded from Flickr; nothing is downloaded), each opening its Flickr page, and those uploaded with Keepsake carry a small K (matched by photo id in `flickr_uploads`). The account is read with `flickr.people.getPhotos` (`user_id=me`, `extras=date_upload,date_taken,url_q`, 500 photos a page, every page) on a background thread, never a command thread. The signed-in token (`perms=write`) sees private photos too. 10,000 photos is 20 requests, against Flickr's limit of 3,600 an hour. Owner's choices: **memory only**, with no catalog cache. The account is read on the first open after start and on **Refresh from Flickr**, and forgotten on sign-out or a new key. No "under way" list: the upload window shows progress.
- **Catalog** (migration 0022). `flickr_uploads` has one row per upload: asset, account, photo id, page, privacy, tags and time. `flickr_queue` holds the waiting uploads: asset, privacy, title, description, tags and time. The original is never changed, and nothing is written to the sidecars.

**Not done.** Albums (photosets), groups, videos, replacing a photo on Flickr, and Flickr's asynchronous upload. If the connection drops after Flickr has received a photo, trying again uploads it a second time, because Flickr gives no way to ask whether it arrived. In that case the window still shows the photo as already on Flickr.

**Addition (2026-12-08): aircraft title and description, and the Keepsake tag.** The product owner asked for a description field, a description "flight XXX from Z to Y on Airline using Aircraft Type with registration ZZZZ", the title "airline - registration" for aircraft photos, and a tag "processed by Keepsake" on every picture.
- **Description field.** Each photo in the window has an editable **Description** box under its title. What the user leaves there is sent as Flickr's `description`.
- **Suggested description** (`flickr::text`). It is built from the photo's own aircraft keywords (`Aircraft|Flight`, `From`, `To`, `Airline`, `Type`, `Registration`), leaving out what the photo lacks:
  - `Flight AC409 from YUL to YYZ on Air Canada using Airbus A220-300 with registration C-FDUY.`
  - without a flight: `Air Canada Airbus A220-300, registration C-FDUY.`
  - with a registration alone: `Registration C-FDUY.`

  The photo's comment follows after a blank line. Airports stay as their codes, as the keywords hold them: `airports.tsv` has full airport names, not cities, which would make the sentence long.
- **Suggested title.** For a photo with a registration keyword it is `Air Canada - C-FDUY`, or the registration alone without an airline. Other photos keep their file name. A registration keyword means the photo is of an aircraft, so the `Airplane` tag is not checked as well.
- **What counts.** As for the tags, only the user's own keywords are used (typed, imported or accepted), not suggestions. Where a photo has two keywords of a kind, the first is used.
- **`processed by Keepsake`.** It is added to every photo's suggested tags, quoted when sent because it has spaces. It is kept even when the photo already has Flickr's 75 tags, taking the last one's place. The user can remove it for a photo (×) like any tag. There is no Settings switch.

## ADR-047 — Third-party notices in the installer

**Status**: Accepted (2026-11-21, product owner: "add the missing third-party notices to the installer", after the licence audit for a subscription version).

**Context.** The installer shipped the licence files of FFmpeg, LibRaw, ONNX Runtime, DirectML and ExifTool (inside `exiftool/exiftool_files/`), but not those of the Rust crates and npm packages built into the app. MIT, Apache-2.0, BSD, Zlib and MPL-2.0 all ask for their licence text or notice to go with copies of the software, binaries included.

**Decision.**
- `scripts/make-notices.py` writes `app/ui/src-tauri/licenses/THIRD-PARTY-NOTICES.txt`, which the installer puts at `licenses/THIRD-PARTY-NOTICES.txt` on both OSes (`bundle.resources` in `tauri.conf.json`).
- **Rust:** the normal and build dependencies of `keepsake-app`, for Windows x64, Windows ARM64 and macOS Apple Silicon together (`cargo metadata --locked --filter-platform`; 364 crates). Dev-only crates and the CLI are not shipped, so they are not listed.
- **npm:** the UI's production packages (`pnpm licenses list --prod`; 9).
- **Texts:** every `LICENSE*`, `LICENCE*`, `COPYING*`, `COPYRIGHT*`, `NOTICE*` and `UNLICENSE*` file each package carries, plus its `license-file`. Identical texts are printed once, with the packages that use them. A package that carries no licence file (20, such as `objc2`, `ts-rs` and `webview2-com`) gets the standard text of the licence it declares, marked as such. The MIT and BSD-3-Clause templates name "the authors of <crate>" rather than inventing a copyright line.
- **Programs beside the app** (section 1): FFmpeg, ExifTool (the same terms as Perl, with Strawberry Perl), LibRaw, ONNX Runtime and DirectML are named with their licences, their sources and where their own licence files are in the installer.
- The output has no machine paths and LF line endings, so it is the same on every computer. CI runs `python scripts/make-notices.py --check`, which fails when `Cargo.lock` or the UI's dependencies change without the file being regenerated. The CI resource check and the release smoke test also check the file is in the installer.

**Dependencies.** None added. The script uses Python's standard library, `cargo` and `pnpm`, which the build already needs. `cargo-about` was considered and not used, because it would be a new tool to approve.

**Not done.** An About → Licences page in the app; the attribution lines the online services ask for (Flickr, OpenSky, Open Government Licence – Canada); a link to FFmpeg's exact source for the LGPL. These are listed in `docs/LICENCE_AUDIT.md`.

### ADR-047 addition — Tools → About: credits and licences (2026-11-21)

Asked: "add the About → Licences page".
- **Tools → About** (`AboutScreen`, the last entry under Tools) shows:
  - the version;
  - **Data and services**: the credit each source asks for, each with a link to its page. Flickr's required line ("not endorsed or certified by SmugMug, Inc."), The OpenSky Network, the Open Government Licence – Canada (Transport Canada's register), the FAA register, OurAirports, adsbdb (PlaneBase) and Flightradar24;
  - **Licences**: the programs shipped beside Keepsake, then every crate and npm package built into it (name, version, licence, Rust or JavaScript), with Find (name or licence) and **Show licence** for its text(s). A package without a licence file says its text is the standard one.
- The notices are built into the app (`include_str!` of `licenses/THIRD-PARTY-NOTICES.txt`, `third_party_notices`), so the page works in development and does not depend on the installer's copy, which stays for people looking in the install folder. About 0.8 MB more in the binary.
- `about_open` opens only the credits' own pages (`about::LINKS`); a unit test checks that every credit's URL in the UI (`CREDITS`) is on that list.
- Parsing is in `licences.ts` (`parseNotices`, `findPackages`), tested against a sample and against the real file (every package has its licence text).
- No new dependency.

## ADR-048 — HTTPS trusts the operating system's certificates

**Status**: Accepted (2026-11-21, product owner: "fix it in code", after Add route failed with "could not reach OpenSky: io: invalid peer certificate: UnknownIssuer").

**Context.** Every online call (Tag with AI, edit suggestions, adsbdb, OpenSky, Flightradar24, Flickr, the aircraft registers' sign-in-free calls) goes through `ai::cloud::UreqHttp`, which used ureq's default: Mozilla's root certificates built into Keepsake (`webpki-roots`, ADR-036). On the owner's computer Avast's Web/Mail Shield inspects HTTPS and re-signs every site with "Avast Web/Mail Shield Root", which it adds to Windows' certificate store. Windows and browsers trust it; Keepsake did not, so every online feature failed with `UnknownIssuer`. Company proxies that inspect HTTPS do the same.

**Decision.** `UreqHttp` checks certificates with the operating system's verifier (`RootCerts::PlatformVerifier`): Windows' certificate store (CryptoAPI) and the macOS Keychain (Security framework), as browsers do. A site is trusted when the computer trusts it; revocation and the system's own policies apply. Nothing else changes: the same hosts, the same requests, rustls for the connection.

| Dependency | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `rustls-platform-verifier` (through ureq's `platform-verifier` feature) | 0.7.1 | MIT OR Apache-2.0 | runtime, keepsake-core | Verifies certificates with the operating system. On Windows and macOS it adds only `windows_x86_64_msvc` 0.52 (MIT OR Apache-2.0); `security-framework` and `windows-sys` were already in. Its Android (`jni`, `rustls-platform-verifier-android`) and Linux (`rustls-native-certs`, `openssl-probe`, `webpki-root-certs`) parts are in `Cargo.lock` but not built for Keepsake's targets. |

Nothing GPL. The third-party notices are regenerated (366 crates).

**Tests.** A unit test checks `UreqHttp` uses the platform verifier; an ignored test (`https_reaches_a_real_site`, run by hand) makes real HTTPS calls to OpenSky and adsbdb. Run on the owner's computer with Avast's HTTPS scanning on: it passed, where the app had failed with `UnknownIssuer`.

**Not done.** Downloads made with `curl` (models, registers) already use the system's TLS (Schannel on Windows) and are unchanged.

## ADR-049 — Add route: one OpenSky question per aircraft; routes typed by hand

**Status**: Accepted (2026-11-22, product owner's request; one day per question chosen by the owner the same day to save credits).

**Context.** Add route (ADR-044) asked OpenSky once per aircraft and UTC day, and kept each answer (`aircraft_flights`). Photos of one aircraft on one day already shared one question, but a photo within three hours of midnight needed two (one per day), and a selection over consecutive days needed one per day. The owner asked: when many photos share a transponder code and registration, ask once for the time they cover and match each photo from that one answer. Separately, when a route is typed by hand, the flight number alone should offer the from and to that other photos of that flight already have.

**Decision 1: one question per aircraft.**
- A route job, before asking, gathers the days not kept yet of its own photo and of every other queued Add route photo (up to 1,000) whose registration has the same transponder code (`route::peer_days`), and asks for them together, **one question per UTC day** (`route::windows`, `MAX_WINDOW_DAYS = 1`): every photo of that aircraft on that day shares it. OpenSky would allow two days per question (the interval "must not be larger than 2 days"; `windows_up_to` joins consecutive days up to a maximum), but see Cost.
- The answer is kept under **each** day it covers (no schema change), so each photo still reads its own days; the same flight read from two days is one (`merge_flights`, the copy with its ends filled in wins). The callsigns' routes (`fill_ends`) are asked once per answer, before it is kept.
- The other photos' jobs then find their days kept and ask nothing.
- OpenSky's limit: unchanged. A 429 defers this job and the queued ones until the time OpenSky says (`AiError::Later`); nothing is kept for the question that failed, and the next job asks it again.
- Flightradar24 (by registration, charged per flight returned) is unchanged: one day per question.

**Cost.** OpenSky charges `/flights/*` by the calendar days a question crosses: under 24 hours (one day) 4 credits; 1–2 days 30 credits (its credit table, checked 2026-11-22). A two-day question would be one request instead of two but 30 credits instead of 8, and standard accounts have 4,000 credits a day. The owner chose **one day per question** (`MAX_WINDOW_DAYS = 1`): photos across midnight make two 4-credit questions. Setting it to 2 joins two days into one 30-credit question.

**Decision 2: routes from photos already tagged.** In the Add route window, each photo has **Type the flight number**. As the user types, `aircraft_route_suggest` (thin) calls `complete::suggest`: the photos (other than this one) whose user keyword `Aircraft|Flight|…` is that flight (compared as sold: `ac 856`, `AC856` and `ACA856` are one, `complete::flight_key`), grouped by their `From` and `To` keywords, with their countries (as written on the photos, else from the airport list), **most photos first, then the most recent**. Each is a button; one click accepts its keywords (`Aircraft|From|…`, `From country`, `To`, `To country`, `Flight`) through the existing `aircraft_route_accept`. **Add only Flight …** adds the number alone and keeps the airports the photo has. Nothing is added before a click; nothing is asked online.

**Dependencies.** None. No schema change; a new read in the job repository (`queued_assets`).

**Tests.** Integration (fake OpenSky counting questions): 30 photos of one aircraft in one afternoon make 1 request, from 22:00 to 01:50 UTC 2 (one per day); two aircraft make 2; days 1, 2, 3 and 10 make 4; at the limit the job waits and then one question covers all five photos; the suggestions' order, countries, flight-number matching, and that nothing is changed. Unit: `windows` (one day) and `windows_up_to` (two), `merge_flights`. Vitest: the window's helpers. Mocked Playwright: suggestions offered, accepted with one click, nothing sent before; a flight no other photo has.

## ADR-050 — Add route chooses OpenSky or Flightradar24 by the photo's date

**Status**: Accepted (2026-11-22, product owner: "the application will determine automatically which api to use … based on the timestamp of the picture", and "this also has to align to how much history I am allowed to access in flight radar"; the rule, fallback and setting below were chosen by the owner).

**Context.** Add route had one source at a time (Settings → Flights from: OpenSky or Flightradar24, ADR-044). Each has a reach: OpenSky's flight history is free, goes back to about 2023, and has a day's flights only from the next day on; the owner's Flightradar24 plan gives only the last 30 days, and charges credits per flight returned. A selection mixing recent and older photos needed the setting changed between them.

**Decision.**
- **Flights from: Automatic** (new default, `ai.aircraft_route_source = "auto"`; `route::Mode::Auto`). For each photo, `route::Choose::source`: **Flightradar24** when its plan covers every UTC day asked about for the photo (`fr24_covers`: the first day starts at least a day after the plan's first day); else **OpenSky**. **OpenSky only** and **Flightradar24 only** stay (`Mode::Only`).
- **The plan's reach is learnt.** Until Flightradar24 says otherwise, 30 days (`ai.fr24_history_days`, `route::FR24_DAYS`). When it refuses a date ("… Your plan provides data from '2026-10-20 13:51:39' onward."), the client keeps that time once (`Flights::take_history_from`, `route::plan_from`); the job works out the plan's whole days back from now (`Sources::learn`), uses them for the next photos, and the app saves them in the settings, so a bigger or smaller plan is followed without a setting to type. Settings shows "Photos from the last N days go to Flightradar24".
- **Fallback.** Automatic: a photo Flightradar24 refuses as before the plan is asked of OpenSky in the same job (not failed); a recent photo with no Flightradar24 token goes to OpenSky; an older photo with no OpenSky client fails with "older than your Flightradar24 plan's N days: add an OpenSky client …". Forced: only that source, as before.
- **The window.** Each photo reads the chosen source's answers kept, else the other's (`route::review_with`), so an answer kept before the choice changed (the photo's date left the plan, or the setting changed) stays; each photo shows **Flights from OpenSky / Flightradar24** when automatic (`RouteItemDto.source`). Ask again forgets both sources' answers for the photo.
- The render service takes `route::Sources` (both clients, those saved, the mode and the plan's days) and runs `route::run_job_auto`; `with_flights` (one client) stays for tests.

**Not done.** Flightradar24's "Look up aircraft" batch (ADR-045 addition) is unchanged; it asks the last 14 days only.

**Dependencies.** None. No schema change; one new setting (`ai.fr24_history_days`). A setting saved before keeps its value: a user who had `opensky` saved keeps OpenSky only until they choose Automatic.

**Tests.** Unit: the rule (dates, what is set up, forced), `plan_from`, the real Flightradar24 client keeping the plan's start once from a refusal. Integration (fake OpenSky and a fake Flightradar24 with a plan): recent photo → Flightradar24, older → OpenSky, the window says which; a plan of 5 days learnt from the refusal (kept through `on_learn`), that photo answered by OpenSky, the next older one straight to OpenSky, a 2-day-old one still Flightradar24; forced Flightradar24 fails as before; only one set up; neither. An existing test now expects a photo with Flightradar24's answer kept to show it when OpenSky is chosen. Vitest: the names, the photo's own source in the window's lines, the Settings line. Mocked Playwright: Automatic by default with the plan's days, forcing one and back, the window's per-photo source.


## ADR-051 — Read aircraft: a burst is one shot, and a registration one letter off is checked against known aircraft

**Status**: Accepted (2026-11-22, product owner chose "Burst + near-miss check", then "Yes, add Flightradar24" once adsbdb turned out not to know JA02WJ, after A7405080–A7405100, 21 photos of JA02WJ under the wing, gave one wrong registration and 18 nothing).

**Context.** Read aircraft reads each photo on its own. A registration 8 px high is read at best partly or one letter off (`JA02NJ` for JA02WJ: the W read as N), and most frames of a burst read nothing. The same shot (photos within `ai.same_shot_s` of a read one, same camera and lens, alike) was measured from that one photo only: 10 s either side of A7405081 missed the end of a 13 s burst. A registration one character off was only fixed against the national registers (Canada, US: `register::near`).

**Decision.**
- **The same shot follows a burst** (`scan::neighbours`): photos taken one after another by the same camera and lens, each at most `same_shot_s` after the one before, reaching `SHOT_REACH_MS` (30 s, or the gap when longer) either side at most, so continuous shooting is not one endless shot. Accept gives the ticked photos the keywords as before; Tag with AI's same shot follows the same rule.
- **What the shot read is offered together** (`scan::with_shot`): in the review window a photo's marks are joined by those of the alike photos of its shot (each at the surest it was read); registrations read on more of them come first. The window says "Registration read on 3 of 21 photos (JA02NJ) of this shot."
- **A registration one look-alike letter off a known aircraft** (`near`): `near::variants` gives the marks one look-alike character away that keep a country's shape (the country and the digits after JA stay); N, W, M and H join the look-alikes. After a read, when adsbdb does not know what was read and no register has it, the aircraft worker asks adsbdb about those variants (`near::ask_variants`, at most `MAX_ASKS` = 6; none when there are more), one a second, each answer kept like any lookup. In the window (`near::fix`, through `scan::offer_full`), a known variant is offered ticked in place of what was read, which is offered beside it unticked ("read JA02NJ 95%; adsbdb knows JA02WJ"); the lookup line shows the known one. When more than one variant is known, the one whose type or airline agrees with what the photo shows (painted, read, or its look) is offered; otherwise none. The registers' check stays first.
- **Then Flightradar24.** adsbdb does not know every aircraft (JA02WJ, JA02MJ, JA02HJ and JA02NJ: all "unknown aircraft"). When adsbdb knows neither what was read nor any of its variants, Flightradar24's registration lookup (ADR-044 addition) asks about them all (`fr24::near_due`, part of `fr24::due`, so the automatic lookup and **Look up aircraft on Flightradar24** both take them; the read photo anchors the job when no registration is accepted yet). An aircraft it saw fly in the last four weeks counts as known (`fr24::with_fr24`), with its type and airline; the window says "Flightradar24 knows JA02WJ". Each is asked once, like any registration. A mark it does not find costs nothing; one it finds costs 2 credits (JA02NJ: 4 questions of two weeks, about 2 credits).

**Not done.** Letter-by-letter voting over the raw text of each frame (only registration-shaped reads are kept); asking which aircraft were above the photo's place and time (needs GPS and Flightradar24 credits); a larger text recogniser (a new model download, to be approved).

**Dependencies.** None. No schema change, no new setting. The same-shot setting keeps its value; it now means the longest gap between one photo and the next.

**Tests.** Unit: `variants` (one look-alike, the country and JA digits kept, at most `MAX_ASKS` for JA02NJ), the shot followed one photo to the next and stopped by a longer gap. Integration (fake adsbdb knowing JA02WJ, an A350-1000, and JA02MJ, a 787-9): the worker asks about JA02NJ then its variants, once; with two known and nothing to go by none is offered, with the photo looking like an A350-1000 JA02WJ is offered ticked and JA02NJ unticked, with adsbdb's details; a 10.2 s burst 2.8 s apart at most is one shot from either end and a shorter gap cuts it; the shot's reads joined and ordered by how many photos read each. Vitest: the labels and the shot's line. A fake Flightradar24 that saw JA02WJ fly, adsbdb knowing none: what was read and its variants are due (anchored on the read photo), JA02WJ is offered with its type, each asked once. Mocked Playwright: the review window offering JA02WJ for JA02NJ, the shot's line, Accept sends the known one.

## ADR-052 — Read aircraft: fin (fleet) numbers and the registration they stood for

**Status**: Accepted (2026-11-24, product owner: "Yes, plan it", then "start part 1", "Start Part 2" and "Start Part 3", then "Yes, add it" for Read aircraft again; asked whether the table is filled from the registrations already known: yes, **Learn from tagged photos**).

**Context.** Many airlines paint a fleet number ("fin") on each aircraft: Air Canada at the top of the tail and on the nose gear doors, US airlines ("ship numbers") at the top of the tail and under the cockpit windows. It is big and clear where the registration is small or grey (A7_08117, 08118 and 08120 read Air Canada but not C-GJYI), and unique within one airline at one time. No free source gives fin to registration: adsbdb, Flightradar24 and AirLabs look aircraft up by registration or transponder code; OAG and ch-aviation have fleet numbers but are paid and may not be redistributed.

**Decision.** Three parts.
- **Part 1, fins read** (`marks::fin`): a line on the aircraft that is a number alone, 2 to 4 digits, is kept in the read's candidates (`Candidates::fins`, JSON, `#[serde(default)]`: older reads have none). Fins are never keywords. The burst joins its photos' fins (`scan::with_shot`). The review window lists "Fin 147" under also read, only when an airline was read on the photo or its shot.
- **Part 2, the fin table** (`aircraft_fins`, schema v23; `fins`): airline (as Keepsake names it), fin, registration, first and last time (`NULL`: open), source `learned` or `imported`, photos that taught it.
  - **Learned** (`fins::learn`, from `scan::accept` and `accept_neighbours`): a photo accepted with one registration and one airline, whose read gave one fin at least `LEARN_MIN` (0.9) surely, teaches the pair; its dates stretch to the photo's time.
  - **From photos already tagged** (`fins::learn_from_library`; Settings → Read aircraft → Fin numbers → **Learn from tagged photos**): every read that kept a sure fin, on a photo with one registration and one airline keyword (accepted, typed or from its burst). Gone over again, nothing is counted twice. Photos read before part 1 have no fin: **Read again** first.
  - **Imported** (`fins::parse_csv`, `fins::import`; **Import CSV…**): `airline,fin,registration[,from][,to]`, comma, semicolon or tab, a header line skipped; dates as `2016`, `2016-03` or `2016-03-05`. The airline must be one Keepsake knows and the registration a real mark's shape; other lines are reported, not kept. A row already imported has its dates replaced. No file is shipped with Keepsake.
  - **Export to CSV…** writes the table in the same columns (it imports back); **Remove** deletes one row.
  - **Conflicts** (`fins::conflicts`): two registrations for one airline's fin at overlapping times are marked "(two at once)". A fin reused after its aircraft left has dates that do not overlap.
- **Part 3, offered in review** (`fins::offer`, `fins::pick`, through `scan::offer_full`): when no registration is read at the window's confidence, the surest fin read at least as surely as a registration must be, with an airline read at the window's confidence (on the photo or its shot), is looked up in the table. `pick`: the registration whose time holds the photo's is offered ticked; two at once, none; none holding it, the nearest, ticked only when the fin never stood for another (a learned row spans only the photos that taught it); the photo's time unknown, only a fin with one registration. The registration is then looked up like one read (adsbdb, the registers, Flightradar24; its type and airline offered beside it) and offered unticked when its looked-up type is not one the photo shows (painted, or its look). The window labels it "(from Air Canada fin 147, 97%)" (`AircraftReviewItemDto.fromFin`).
- **Read aircraft again** (right-click a folder, or a year, month or day → **Read aircraft again**; `scan::reread_target`, `what` = `aircraft-again`): the folder's or dates' aircraft photos are read again, those read before too, to give them their fins. A photo accepted or dismissed keeps that (`aircraft_reads.keep_review`, set before and cleared when its new read is kept); one waiting still waits; keywords stay. Picking photos and Read aircraft (or Read again in the window) clears it: those wait for review. After each read with a fin, a photo tagged with one registration and one airline teaches it (`fins::learn_tagged`), so a folder read again fills the table by itself. Schema v23 also adds `keep_review`.

**Not done.** Fins with letters (some airlines use them); fin to type rules per airline (6xx = 767 at Air Canada): the registration lookup gives the type. A shipped fin list.

**Dependencies.** None. Schema v23 (one table): a library opened by this build cannot be opened by an older one. The table is not in the XMP sidecars: rebuilding the catalog loses it (learned fins come back with **Learn from tagged photos**; imported ones need the file again, or an export kept).

**Tests.** Unit: `fin` (a number alone, 2 to 4 digits), fins kept but not marks, old reads without fins; CSV reading (separators, header, BOM, dates, each problem by line), export reading back, conflicts (reused fin, open end, learned and imported alike), one sure fin, one registration and one airline accepted (a keyword twice counts once). Integration: accepting photos teaches the table (an unsure fin, or no airline, teaches nothing; dates stretch; a burst's photo without a fin teaches nothing), import adds then updates, remove; the library gone over (no fin, no airline, nothing tagged: nothing; again: not counted twice). Vitest: the block's lines, fins shown in review only with an airline. Mocked Playwright: learn, import with a problem line, show, export, remove. Part 3, unit: `pick` (one registration, a reused fin, between learned times, two at once, no time). Integration: an empty table offers nothing; the table's registration offered ticked; a looked-up 777 for a photo that looks like an A220 unticked, an A220-300 ticked; a registration read offers nothing from the fin; two at once offer none. Vitest: the label. Read aircraft again, integration: a folder read before, one photo accepted (tagged), one dismissed, one waiting; read again: all read, reviews kept, the accepted one teaches its fin, the waiting one is then offered it; picked and read, a photo waits again. Mocked Playwright: the folder's and the year's Read aircraft again.


### ADR-052 addition — A fin with no airline read: the photo's airline keyword, then the fin table (2026-11-29)

**Context.** The owner: "the read aircraft does not seem to work with the fin very visible" (A7_08170.ARW and A7_08043.ARW, 2021, Air Canada A220-300s), then "I have added the airline for these fins before I read". Both reads had the fin (116, 114) at 99% and the type painted by the door, but not the airline's title (out of the picture). The fin was only looked up with an airline read on the photo, so nothing was offered, although the fin table knew both fins (Air Canada 116 = C-GNAM, 114 = C-GMZY) and both photos had the keyword `Aircraft|Airline|Air Canada`.

**Decision.** `fins::offer` takes the airline, in order, from:
1. **Read** on the photo at the window's confidence (as before).
2. **The photo's own `Aircraft|Airline|…` keywords** (typed, or accepted before): offered as sure as one read, ticked under the usual rules.
3. **The fin table alone**: the fin at every airline (`Ai::fins_any_airline`); offered when the airlines that have that fin give one registration for the photo's time, and none when two airlines' fins of that number are different aircraft. Offered **unticked unless the lookup's (or register's) type is what the photo shows** (painted or looked like).

`FromFin::airline_by` (`read`, `keyword`, `table`) goes to the review window, whose mark says "(from Air Canada fin 116, 100%; airline from its keywords)" or "(fin 116, 100%: Air Canada's in your fin table; airline not read)". The offer is made when the window shows the read, so photos read before get it without being read again.

**Tests.** Integration `aircraft_tests::a_fin_read_with_no_airline_uses_the_photos_airline_keyword_then_every_airline` (a keyword: ticked; none: unticked, then ticked when the lookup says an A220-300 and unticked when it says a 777; another airline's fin 116 makes it no answer without the keyword, not with it); Vitest `aircraftReview.test.ts` (the marks' wording).

### ADR-052 addition — A fin at two airlines, told apart by the photo's type (2026-12-02)

**Context.** The owner: "fins that are very clear and that are in the fin table are being misread". A7401763.ARW (2026-05-31, a 737 seen from below): fin 545 read at 84%, no airline read or tagged, the photo tagged `Aircraft|Type|Boeing 737` and looking like a 737. The fin table has **Air Canada 545** (C-GMLZ, a Boeing 737 MAX 8 by the register) and **Air Canada Express 545** (C-FXJF, an Embraer E175). With no airline, the fin was looked up at every airline, and two airlines' 545s being different aircraft gave no answer, so nothing was offered. 54 fins in the owner's table are at more than one airline.

**Decision.** `fins::any_airline`: when the airlines give different registrations, keep those whose **type** (the national register, else the kept lookup) is one the photo shows: painted and read at the window's confidence (the AI's named type among them), the type it looks like, or its own `Aircraft|Type|…` keywords (`same_type` either way, so "Boeing 737" fits a "Boeing 737 MAX 8"). One registration left: offered as from the fin table (`AirlineBy::Table`), ticked under the usual rule (its looked-up type is what the photo shows). None, or two of that type: no answer, as before. One airline's own conflict ("two at once") is still no answer.

**Also found, not changed.** A7S09744.ARW (2018-11-18): fin 516 is painted on the open nose gear door, turned sideways, about 15 px across and seen nearly edge-on. Run on the full-size picture, the text detector finds nothing there, cut out or enlarged three times; turned upright and enlarged it reads "56". A guessed fin could match the wrong aircraft, so the reader is not pushed further; Read aircraft with AI (ADR-061) reports fins with where they are painted, and its fin goes through the fin table.

**Tests.** Integration (`aircraft_tests::a_fin_at_two_airlines_is_told_apart_by_the_type_the_photo_shows`): types unknown, no answer; the 737 MAX 8's registration for a photo that looks like a 737 (ticked) and for one tagged Boeing 737; no type shown, no answer; both of that type, no answer. The earlier test (another airline's fin 116, no airline) still gives none.

## ADR-053 — The sidebar's trees by aircraft and by face

**Status**: Accepted (2026-11-25, product owner: "Yes, build it", on the plan with a "None named" node and counts that ignore the filters; then "I want to add another tree, by face/year/month this should include untagged faces also", and "Yes, face tree"; then "I wanted the tree to show me by airline, type, registration … it can be later" and "plus what about sorting them alphabetically").

**Context.** The aircraft report (ADR-043) groups the photos by airline › type › registration in its drill-down, but it is a screen of its own. The user wants that grouping as a sidebar tree beside By date and By folder, and a tree of the people named in the photos, untagged faces included.

**By aircraft.**
- A third button, **By aircraft**: the tree is **airline › type › registration**, the aircraft report's drill-down (`aircraft_report`'s `byAirline`), each line with its photo count. **No airline named** (No type named, No registration named) for the photos with aircraft keywords that name none at that step. Under each registration line (a No registration named line too), its **years**, newest first with **No date** last, and under a year its **months**, loaded when the line is opened: the calendar's counts (`calendar`) for the line's own search, so each count is what opening it shows. (The first build had airline, type and registration as three separate trees by year and month; the product owner asked for the drill-down instead, then "now add year and month under registration".)
- **A to Z** at every step (any case), the unnamed last. (The report itself keeps most photos first.)
- **Each line opens exactly its photos**, as the report's lines do: the keywords of the steps named down to it in `tags`, the kinds unnamed in `withoutTags` (`Aircraft` alone when nothing is named), as a report section (`dispatch open`); its heading is the line's place (`KLM › Boeing 747 › PH-BFA`) with no Report › link (`fromTree`). Opening clears the filters, so the counts are of the whole library.
- No new core query: the UI builds the tree from the report (`nameTree.ts` `aircraftTreeNodes`, with the report's `drillRows`).

**By face.**
- A fourth button, **By face** (the four now two by two, so each label stays on one line).
- **Person › year › month**, from the `People|<name>` keywords a confirmed face writes (ADR-040), or another app wrote; the bare `People` (an AI label) names no one. People **A to Z**; years newest first, **No date** last.
- **Unnamed faces**, last: the photos with a face that has no name (found, or only suggested and not yet confirmed); a face marked "not a face" is none. A photo with a named face and an unnamed one is under both. **One node, not one per look-alike group**: unnamed faces are not grouped yet (the People screen, ADR-040 step 6); its groups can become nodes here later.
- Opening: a person, `tags` with `People|<name>`; the unnamed, a new search filter **`unnamedFaces`** (core `SearchQuery::unnamed_faces`: a face of the photo in state `unknown` or `suggested`); `from`/`to` for a year or month, `undated` for No date.
- **Core** `Faces::tree()` (`catalog/repo/face_tree.rs`, nodes in `name_tree.rs`). **Tauri** `faces_tree`.

**Both.** The tree shown and each tree's open lines and scroll place are remembered (`keepsake.sidebarTree`; `treeMemory` trees `aircraft`, `face`). The UI: `nameTree.ts` (pure), `useNameTree.ts`.

**Not done.** Days under a month; the filters narrowing the counts; a right-click menu on these lines; unnamed faces in look-alike groups.

**Dependencies.** None. No catalog change (one search filter added).

**Tests.** Integration (`report_tests`): every drill-down line, at every step, named or not, finds exactly its count with the search the tree opens; the face tree's shape (two people A to Z, an undated photo, a photo with a named and an unnamed face, a suggested face counted as unnamed, "not a face" and the AI's `People` left out) and every face node finds exactly its count. Vitest (`nameTree.test.ts`): A to Z at every step with the unnamed last, the visible lines as they open (a registration's years and a year's months, and what each asks to load), each line's search (named, unnamed, a leap February, undated). Mocked Playwright (`aircraft-tree.spec.ts`, `face-tree.spec.ts`): the airlines, types and registrations A to Z and the searches they open; a registration's years and a year's months opening exactly their counts; By face's people, No date, Unnamed faces and a year and month; open lines remembered after a reload; each empty tree's hint.


## ADR-054 — Copyright and licensing: source visible under FSL, paid signed builds

**Status**: Accepted (2026-11-26, product owner: "let us start thinking of a copyright model and licensing model", then chose "Paid, source visible", with the copyright owned by "Me personally"). The end-user licence is a draft until a lawyer has read it.

**Context.** The repository has been public on GitHub with no licence (`license = "UNLICENSED"`, authors "Keepsake Contributors"). With no licence, the law reserves every right: readers could see the code but had no right to use it, and nobody was told so. The owner wants to sell Keepsake while the source stays visible.

**Copyright.**
- Owned by **Ahmad Elkays** personally: `Copyright 2026 Ahmad Elkays` in `LICENSE.md`, the workspace `authors`, the installers (`bundle.copyright`, `bundle.publisher`) and the About screen. It can be assigned to a company later.
- **Much of the code was written with an AI assistant, directed by the owner.** Copyright protects human authorship; the owner's are the requirements, the specs and ADRs, the design choices, and the selection and arrangement of the code. `docs/PROGRESS.md` and these ADRs record that direction, prompt by prompt, and are kept. Because the code's own copyright may be thin, the licence's terms, the product name and selling the signed builds carry more of the protection.
- **Outside contributions** are not merged until a contributor licence agreement is adopted (`CONTRIBUTING.md`), so the owner can always license and sell the whole.

**Licence: source visible.** The source is under the **Functional Source License 1.1, Apache 2.0 future licence (FSL-1.1-ALv2)**, Sentry's template filled in, unchanged (`LICENSE.md`; SPDX `FSL-1.1-ALv2` in `Cargo.toml` and both `package.json`):
- Anyone may read, use, change and share it for any purpose **except a Competing Use**: offering it, or something substantially like it, to others in a commercial product or service.
- Each version also becomes **Apache-2.0 two years after it is released**.
- Versions published before this ADR had no licence; this one applies from the commit that adds it.

**Selling.** What is sold is the **signed, ready-to-run builds and their updates** (and later the macOS build), under an end-user licence (`docs/EULA.md`, draft). Anyone may still build the source for their own use under the FSL; that is accepted, as most buyers pay for the convenience.

Other options weighed: closed source and paid (would mean making the repository private; nothing gained over FSL now that the code has been public); a permissive open-source licence (lets anyone sell Keepsake).

**Third-party parts.** Unchanged, and compatible with selling:
- FFmpeg and LibRaw (LGPL) stay separate programs beside Keepsake (ADR-005), replaceable, with their licences in `THIRD-PARTY-NOTICES.txt` (ADR-047).
- The AI models are MIT or Apache-2.0 (ADR-035, ADR-040, ADR-041).
- No GPL code is linked (CLAUDE.md).

**Online data services: check before selling.** Their terms, not the code's licences, are the main limit on a paid version. Read on 2026-11-26:

| Service | Commercial use | Before selling |
|---|---|---|
| OpenSky Network (Add route, build years) | Its API documentation says the API is for "research and non-commercial purposes"; for commercial use, contact OpenSky. The formal terms page could not be read (HTTP 403). | Ask OpenSky for permission, or leave Add route's OpenSky source out of the paid build. |
| Flickr (Upload to Flickr) | An app whose users pay is "a commercial application" and needs a commercial API key, which may carry fees. The attribution line is required (already on About). | Apply for a commercial key, or have each user enter their own key. |
| Flightradar24 | The user's own API key, under the user's own Flightradar24 plan. The page could not be read. | Check that a user's own key may be used from a paid app. |
| adsbdb | The page could not be read. | Ask the maintainer. |
| Transport Canada register | Open Government Licence – Canada allows commercial use with the attribution line (on About). The licence gives no right to personal information. | Check that no owner's name or address is kept. |
| FAA register, OurAirports | Public domain. | None. |

**Still to do.**
- A trademark search for "Keepsake" as software.
- Sony and PlayMemories are named only to describe what Keepsake replaces, never as branding.
- A lawyer's reading of `docs/EULA.md`, then shown by the installer (`bundle.windows.nsis` licence page) and accepted on first run.

**Dependencies.** None.

## ADR-055 — The Windows installer finds the old install when the publisher changes

**Status**: Accepted (2026-11-27, product owner: "fix the installer so upgrades don't fail").

**Context.** Upgrading 0.11.7 to 0.12.0 with "Uninstall before installing" (the default choice) stopped with NSIS's "Error launching installer"; "Do not uninstall" worked. The cause is in Tauri's NSIS template (tauri-cli 2.12.2):
- Before running the old uninstaller, it reads the old install folder from `HKCU\Software\<publisher>\<product>` and runs `uninstall.exe _?=<folder>`.
- 0.12.0 changed the publisher from the default (`keepsake`, from the identifier) to `Ahmad Elkays` (ADR-054). The old install had written `Software\keepsake\Keepsake`, so the new installer read an empty folder, ran `uninstall.exe _?=`, and NSIS cannot start an uninstaller with an empty `_?=`.
- It was not the antivirus and not the missing signature. Upgrades from 0.12.0 on find the key, as long as the publisher stays the same.

**Then, with the folder found** (tested 2026-11-27 with a 0.12.1 build), the old uninstaller opened but the upgrade stopped with "Unable to uninstall": the uninstaller gives up when Keepsake is open, or the installer finds `keepsake-app.exe` still there afterwards. Running the old uninstaller is not needed for an upgrade; Tauri's own updater installs over the top (`/UPDATE`).

**Decision.** Ship a copy of Tauri's template (`app/ui/src-tauri/nsis/installer.nsi`, set by `bundle.windows.nsis.template` in `tauri.windows.conf.json`) with two changes, marked `KEEPSAKE`:
1. **An upgrade installs over the old version.** The "Already Installed" page is skipped when the installed version is older, so the old uninstaller is never run. The installer still closes a running Keepsake first (upstream's check in the install section). Reinstalling the same version and downgrading still show the page.
2. **The old folder is found without the publisher key.** `ReadPreviousInstallDir` reads the publisher key as before and, if it is empty, `InstallLocation` from the Windows uninstall entry (`...\Uninstall\Keepsake`), which does not depend on the publisher. Both places that read the old folder (the install folder and the uninstall step) call it.

Files that a newer version no longer ships stay in the install folder until Keepsake is uninstalled. The uninstaller removes only what it installed, so the library, models and thumbnails are never touched either way.

**Keeping it current.** The copy names the CLI version it came from. A unit test (`installerTemplate.test.ts`) fails when the installed `@tauri-apps/cli` is a different version, or when the fix is lost; then copy the new upstream template and apply the change again. Hooks (`installerHooks`) could not do this: they run after the reinstall page.

Other options weighed:
- Changing the publisher back: it would break the upgrade from 0.12.0 the same way.
- Telling users to pick "Do not uninstall": it works, but the default choice fails.
- Waiting for Tauri: its newer template is restructured, and the fix is not known to be in it.

**Dependencies.** None.

## ADR-056 — FFmpeg for macOS, built from source in CI

**Status**: Accepted (2026-11-27, product owner: "start step 1 here", the first step of building Keepsake for the Mac, with signing left for later).

**Context.** ADR-005 ships FFmpeg and FFprobe as LGPL helper programs. Windows uses BtbN's LGPL builds; for Apple Silicon there is no maintained LGPL build (the usual Mac downloads are GPL builds), so the Mac app had no FFmpeg.

**Decision.** Build them ourselves from FFmpeg's release source, in GitHub Actions (`.github/workflows/ffmpeg-macos.yml`, on `macos-15`):
- **Source:** `ffmpeg-9.0.2.tar.xz`, the same 9.0 series as the Windows builds. Its signature was checked against FFmpeg's release signing key (`FCF9 86EA 15E6 E293 A564 4F10 B432 2F04 D676 58D8`), and the workflow pins its SHA-256.
- **Options:** LGPL only (no `--enable-gpl`, no `--enable-nonfree`), static FFmpeg libraries, `--disable-autodetect` so nothing on the runner gets in, then only Apple's VideoToolbox and AudioToolbox, and zlib, bzip2 and iconv from macOS. No network code, no ffplay. Built for arm64, macOS 14 and later.
- **Keepsake's needs, all covered:** `h264_videotoolbox` for proxies and MP4 (the first choice on macOS in `render/video.rs`), the built-in AAC encoder, the PNG, PPM and MJPEG encoders for frame grabs and thumbnails, the built-in decoders for Sony H.264, H.265, AVCHD and audio, and `lavfi` for the encoder probe.
- **Not included:** `libopenh264`, the software fallback on Windows. VideoToolbox is on every Apple Silicon Mac; add OpenH264 (BSD) later if a Mac without it turns up.
- **Checks in the workflow:** the programs are arm64, link only `/usr/lib` and `/System/Library`, target macOS 14, report no GPL or nonfree option, have every encoder above, and encode, read back and grab a PNG frame. The H.264 VideoToolbox encode worked on the runner.
- **Mirror:** the zip (both programs, `LICENSE-ffmpeg.txt`, `BUILD-INFO.txt` with the configure line and the run), the source tarball and its signature are on `vendor-binaries-v1`, which the LGPL's offer of source needs. `scripts/setup.sh` downloads the zip on an Apple Silicon Mac, checks its SHA-256 and the licence, and puts `ffmpeg` and `ffprobe` in `vendor/`, where the app already looks (`probe/tools.rs`).
- **Updating:** change `FFMPEG_VERSION` and `FFMPEG_SHA256` in the workflow, run it, upload its zip, and change the name and SHA-256 in `setup.sh` and here.

**Licence.** LGPL-2.1-or-later, separate programs beside Keepsake, as on Windows. When they are bundled into the Mac app, their notice goes into `THIRD-PARTY-NOTICES.txt` like the Windows ones.

**Dependencies.** None new: FFmpeg is already approved (ADR-005). The build uses only Apple's own tools on the runner.

## ADR-057 — The macOS app bundles its helpers; macOS CI tests with them

**Status**: Accepted (2026-11-27, product owner: "Start step 2", building Keepsake for the Mac, unsigned for now).

**Context.** The Mac build had no helpers inside the app, and macOS CI skipped every test that needs ExifTool, ffprobe or ffmpeg (`KEEPSAKE_SKIP_MEDIA_TOOLS`), because there was no LGPL FFmpeg for the Mac (now ADR-056).

**Decision.**
- **`tauri.macos.conf.json`** puts the helpers in `Keepsake.app/Contents/Resources`, laid out like `vendor/`, where the app already looks (`resource_dir`, `probe::tools::set_bundled`), the same as the Windows installer (ADR-024):
  - `ffmpeg` and `ffprobe` (ADR-056);
  - ExifTool's script and its `lib/` (it runs on the Perl that ships with macOS 14 and later);
  - LibRaw's `dcraw_emu`;
  - ONNX Runtime's `libonnxruntime.dylib`;
  - their licences under `licenses/` and `libraw/`.
  
  It also sets the minimum macOS to 14.0.
- **`scripts/setup.sh --vendor-only`** fills `vendor/` without installing Rust, Node or pnpm, for CI. `setup.sh` is now executable in git.
- **ONNX Runtime for the Mac comes from the mirror.** Microsoft's GitHub release that `setup.sh` used returns 404, so `onnxruntime-1.31.1-osx-arm64.zip` was built from Microsoft's NuGet package `Microsoft.ML.OnnxRuntime` 1.31.1 (SHA-256 `6871ccbc…c679a`), with the library, licence and notices unchanged. It is on `vendor-binaries-v1` (SHA-256 `6346855d…cc46`).
- **macOS CI (`macos-15 (Rust)`)** now runs `setup.sh --vendor-only`, then:
  1. clippy and tests for the whole workspace, including the app, with the real tools; `KEEPSAKE_SKIP_MEDIA_TOOLS` is no longer set;
  2. the UI tests;
  3. `pnpm tauri build --bundles app`;
  4. a check that every helper and licence is inside `Keepsake.app` and runs from there;
  5. the probe and render tests again with `KEEPSAKE_VENDOR` pointing at the app's `Contents/Resources`.
  
  The built `Keepsake.app` is kept as a workflow artifact for 7 days.
- **Test media on the Mac** is made with `h264_videotoolbox` and `hevc_videotoolbox`; Windows keeps `libopenh264` and `libkvazaar`, which Keepsake's Mac FFmpeg does not have. The app itself already tries VideoToolbox first on the Mac. OpenH264 is not added to the Mac build, so no new dependency is needed.

**Not yet.** A DMG in the releases (step 3), signing and notarization (deferred by the product owner), and real-app UI tests on the Mac (WKWebView cannot be driven by Playwright).

**Dependencies.** None new.

## ADR-058 — An unsigned macOS DMG in each release

**Status**: Accepted (2026-11-27, product owner: "Start step 3"; Developer ID signing was considered first, then "let us skip the signing for now").

**Decision.**
- **`release.yml` has a `build-macos-arm64` job** on `macos-15`. It runs `setup.sh --vendor-only` and then `pnpm tauri build --bundles dmg`, giving `Keepsake_X.Y.Z_aarch64.dmg` with the helpers inside (ADR-057).
- **Ad-hoc signed, not Developer ID.** `tauri.macos.conf.json` sets `signingIdentity` to `"-"`, so the bundle's signature is intact and `codesign --verify --deep --strict` passes. It is not notarized, so a downloaded copy is quarantined:
  - macOS asks before opening it. Use System Settings → Privacy & Security → **Open Anyway**, or run `xattr -dr com.apple.quarantine /Applications/Keepsake.app`.
  - An unsigned bundle would instead be called "damaged".
  - The release notes say so.
- **A `smoke-test-macos` job**:
  1. mounts the DMG, checks it holds `Keepsake.app`, and copies the app out;
  2. checks its version, its minimum macOS (14), its signature and its helpers;
  3. runs `keepsake-app --self-check`, which must find and run every tool inside `Contents/Resources`, the same check as on Windows.
- **Tool discovery knows the Mac layout.** When the program is in a `Contents/MacOS` folder, `probe::tools` also looks in the sibling `Contents/Resources`. The GUI already registered that folder through Tauri; now `--self-check` and anything else that runs before Tauri starts finds it too.
- **The GitHub Release job runs only for a version tag.** It now needs the macOS jobs too. A `workflow_dispatch` run is a dry run: it builds and smoke-tests every installer, and makes no release.

**Later.** A Developer ID certificate and notarization: the six `APPLE_*` secrets, which Tauri reads at build time, then `xcrun stapler validate` in the smoke test. Also Intel Macs, which are not supported (ADR-001).

**Dependencies.** None new.


## ADR-059 — Drop photos on a line of the aircraft or face tree to tag them

**Status**: Accepted (2026-11-29, product owner: "for aircrafts I want the ability to drag and drop a single or multiple pictures on a tag and then it should tag the dropped pictures with that tag and remove the other tags specifically registration, airline and type", and "for faces I want to drag a set of pictures, 1 or more, on to a name and the picture should tag the pictures with that name and drop the others"; then, on how: "Keep them" for the deeper aircraft tags and "Name the face" for faces).

**Context.** The sidebar's trees by aircraft and by face (ADR-053) show which photos carry which airline, type, registration or person. Correcting a photo meant editing its keywords in the inspector, one kind at a time, or naming its face in the viewer.

**Dragging.** A press on a **selected** tile and a drag carries the selection (one tile or many). A label follows the pointer ("3 photos", or "Tag 3 photos: Air Canada › Boeing 787-9" over a line that takes them), and the line under it is outlined. Releasing on such a line tags the photos; releasing anywhere else, or **Esc**, does nothing. A press on an unselected tile, or with Ctrl, Shift or in Select mode, still selects (and a drag from it draws the selection rectangle); a click on a selected tile without moving still selects just that tile. The drag is drawn with mouse events, not the browser's drag and drop, which the app's file drop takes over on Windows.

**Aircraft lines.** Named airlines, types and registrations take a drop; "No … named" lines, years and months do not. Each keyword the line names (`Aircraft|Airline|Air Canada`, then `Aircraft|Type|…`, `Aircraft|Registration|…` down to the line) **replaces the photos' other keywords of that kind**. Kinds the line does not name are kept: a drop on an airline changes only the airline; a drop on a registration sets all three. Other keywords (`Aircraft|From|…`, holidays, people) stay. Core: `metadata::Change::ReplaceKind` (the keywords with the same parent, names compared as the catalog does, ignoring case), through `MetadataService::edit_many` (16 items per catalog write, sidecars four at a time); Tauri `edit_replace_keywords`.

**Face lines.** A named person takes a drop (Unnamed faces, years and months do not). The photos become **that person's and nobody else's**: a photo with **one** face (not counting "not a face") has it confirmed as the person, any "not this person" for it forgotten; on a photo with several faces, those confirmed as **someone else lose their name** (they become unnamed faces; they are not marked "not this person"). Then each photo gets `People|<name>` in place of its other `People|…` keywords. On a photo with no face or several, the keyword is all that says it: names follow confirmed faces (ADR-040), so it is taken off again if that photo's faces change later and none is the person. A new name adds a person. Core: `people::tag_person`; Tauri `faces_tag_person` (up to 50 photos before it returns, more on a thread with `edit://progress`).

**Both.** The catalog and the sidecars change, never the originals. The tree, the grid and the inspector refresh after a drop; the selection stays.

**Not done.** Dropping from the details view or the viewer; dropping on a year or month line; naming one of several faces by dropping (a photo with several faces gets the keyword only).

**Dependencies.** None. No catalog change.

**Tests.** Integration: `batch_edit_tests::dropped_on_an_aircraft_line_the_named_kinds_are_replaced` (a registration line sets all three and keeps From and Trips, in the catalog and the sidecar; an airline line changes only the airline; already so: not written; a keyword with no kind refused); `face_store_tests::photos_dropped_on_a_name_are_that_persons_only` (one face confirmed, another person's face unnamed on a two-face photo, a photo with no face given the keyword, a photo not dropped untouched, the keyword kept after the faces sync again, originals unchanged). Vitest (`nameTree.test.ts`): which lines take a drop and what each sets; the drag label. Mocked Playwright (`drop-to-tag.spec.ts`): three photos dragged on an aircraft line and on a person, the label and outline while dragging, the keywords after, the selection kept; a "No type named" line takes nothing; Esc and a plain click drop nothing.

---

## ADR-060 — Read registration with AI: one hard photo to Claude, ChatGPT or Gemini

**Status**: Accepted (2026-11-29, product owner: a right-click option for one photo that sends a full-size copy, not the thumbnail, to one of the cloud AIs already set up, to read the aircraft registration, offered through the Read aircraft review; then "but also include some of the reasoning on why it came up with this answer"). Chosen in answers: **pick the AI in the menu** (over the Settings default or one fixed AI), **crop to the aircraft** (over the whole photo shrunk, or not resized), **offered for review** (over added straight away).

**Context.** Read aircraft (ADR-041) reads registrations on this computer with PP-OCR. Some photos defeat it: a distant aircraft, letters at an angle, in shadow or half hidden by an engine. Tag with AI (ADR-036, ADR-038) and Edit suggestions (ADR-042) already send one photo to Claude, ChatGPT or Gemini with keys in the OS credential store, on the render service's cloud worker; both send the 1024 px thumbnail, on which a registration is a few pixels high.

**How it works.**
1. **Right-click one photo → Read registration with Claude / ChatGPT / Gemini**: one entry per AI with a key in Settings → Tag with AI, its tooltip naming the model from Settings. With none, one greyed-out **Read registration with AI** says where to add a key. With several items selected, the entries are greyed out with the tooltip **One photo only**; on a video, **Photos only: this is a video** (these reasons come before the key's).
2. **The picture** (`ai::aircraft::cloud_read`): the full-size one from the file, read as Read aircraft reads it (`scan::picture`: the JPEG of a RAW + JPEG pair, else the RAW through LibRaw). If only the thumbnail can be had (the drive is away), the job fails for good and says why: a thumbnail is no use for this. When the aircraft finder of Read aircraft is installed (`cloud_read::installed_finder`, loaded for the one photo), the picture is **cropped to the surest aircraft** (score 0.35 or more; since 0.13.9 the aircraft the photo is of, see the addition at the end) with a 6% margin, at full resolution; a box of nearly the whole photo, or of a few pixels, is not cropped to. Then the long side is shrunk to **3000 px** at most and the JPEG kept to **3.5 MB** at most (shrunk by a quarter until it fits: Claude takes about 3.75 MB of JPEG). The original is only read; nothing is cached.
3. **The question** (`cloud::Task`, the request path of ADR-042): what a registration looks like and where it is painted, not to confuse it with a flight or fin number, never to guess one from the livery, and to answer to a schema: `registration`, `confidence` (high, medium, low, none), `airline`, `aircraft_type` and **`reasoning`** (where on the aircraft it read the letters, which were hard and why it read them so). One job (`ai.aircraft.claude`, `.openai`, `.gemini`) on the cloud worker; asking one AI drops a question still waiting for another.
4. **Checked**: the registration against the shape of real ones (`marks::registration`, the text reader's rules, so `c–fjzs` becomes `C-FJZS` and `AC 871` is no registration); the airline against the airline list. Then the registration is **looked up** like any read one (adsbdb, and the one-letter-off variants of ADR-051) when the lookup is on; the national registers (ADR-045) and the lookup's type and airline are offered beside it in the review window as for any read.
5. **Review, never straight in.** What it read is kept with the photo's read in `aircraft_reads` (`Candidates::cloud`; the registration among the marks at the confidence it gave: high 95%, medium 80%, low 55%; an airline on the list at 90%), and the read **waits for review again**, whatever was decided before. The review window opens on the photo and shows "Claude read JA02WJ (medium, 80%)", the model, the airline and type it named, its reasoning ("Why: …") and what was sent ("a 2400 × 1100 crop of the aircraft"); its marks say "(Claude, 80%)". Only what the user ticks and accepts becomes a keyword. An answer with no registration is still listed (its reasoning is there to read), not set aside as an empty read.
6. A later read on this computer keeps the AI's answer (`scan::read_asset` carries `cloud` over); asking an AI again replaces the previous AI's answer and its marks.

**Decisions.**
- **Cropped, not shrunk.** The providers shrink big pictures themselves (Claude to about 1600 px on the long side), so a 60 MP photo sent whole would cost upload time and lose the letters anyway. A crop keeps the registration's pixels. Without the finder, or with no aircraft found, the whole photo goes, shrunk to 3000 px.
- **The AI's confidence goes through the sliders.** "Low" is below the default registration level (80%), so it is listed but not offered until the slider is lowered: the same rule as a text read.
- **The reasoning is kept, not only shown.** It is part of the read (JSON in `aircraft_reads.candidates`), so reopening the window shows it again without asking (and paying) again. No schema change: a new field inside an existing JSON column, which an older version ignores.
- **No on-device model needed.** The job runs without Read aircraft's text models; the review window and the lookup work as for any read.
- **Cost.** As one photo of Tag with AI with the chosen model (Settings shows the price per photo); a crop is usually smaller.

**Dependencies.** None new (no crate, model or tool).

**Addition: every greyed-out entry says why** (2026-11-29, product owner: "add the disabled-menu tooltips to the other entries too"). A greyed-out entry of the grid's item menu shows the reason as its tooltip in place of what it does (`menuReasons.ts`): **Photos only: this is a video** on Add route, Fill in route keywords, Upload to Flickr, Name and find, Edit suggestions and Read registration with AI; Add route on a photo without its setting says where to turn it on (a video's reason comes first, since the setting would not help). Asked for after Name and find, greyed out on a video, looked broken. Tests: Vitest `menuReasons.test.ts`; mocked Playwright `menu-reasons.spec.ts` (every photo-only entry on a video, and on a photo).

**Addition: in the details view and the viewer too** (2026-11-29, product owner: "add it to the viewer and details view menus too"). The details view's and the viewer's right-click menus (also the Menu key and Shift+F10) have the same Read registration entries, greyed out for the same reasons: in the details view, several rows selected or a video; in the viewer, its item when it is a video. One hook, `useCloudRead`, serves all three menus (the keys asked again as each opens). Those two menus had no other actions; only this one was added to them. Tests: mocked Playwright `aircraft-cloud.spec.ts` (the details view: a photo, a video, two rows; the viewer: a photo, a video).

**Addition: a Read registration button in the viewer's toolbar** (2026-11-29, product owner: "add a Read registration button to the viewer toolbar"). Beside Read aircraft. On a video it is greyed out with the tooltip **Photos only: this is a video** (asked for: "show it greyed out for videos instead" of hiding it). The viewer's **Name and find** and **Edit suggestions** buttons, hidden on a video until then, are greyed out the same way ("grey out Name and find and Edit suggestions in the viewer too"), and so is the **Faces** toggle ("grey out the Faces toggle too"). It opens a small menu of the same entries as the right-click menus (one per AI with a key, or the greyed-out entry saying where to add one), so the toolbar holds one button whatever the number of AIs. Escape closes that menu, not the viewer. Tests: mocked Playwright `aircraft-cloud.spec.ts` (the choice of AIs, Escape, Gemini picked; it, Name and find and Edit suggestions greyed out with their reason for a video; no key).

**Addition: the photographer's hint** (2026-11-30, product owner: give the AI "hints or suggestions" about what to look for, such as "this is a WestJet 737", "the registration is on the nose gear door", "ignore the aircraft in the background" or "Canadian registrations start with C-". Chosen in answers: **"a free format from the photographer to be entered before the API call is made"**, so a per-photo hint only, with no standing hint in Settings; and **a dialog every time** rather than a separate "with a hint…" entry).
- **The dialog.** Every Read registration entry (grid, details view, viewer menu and the viewer's button) opens **Read registration with Claude** (or ChatGPT, Gemini) before anything is sent: a short explanation, a free-text box (several lines, optional) that starts from the last hint sent, with the text selected so typing replaces it, a character count, and **Clear**, **Cancel** and **Send to Claude**. Enter sends and Shift+Enter starts a new line; Escape or Cancel sends nothing (in the viewer, Escape closes only the box). One app-level dialog (`CloudHintDialog`, UI state `cloudHint`) serves every entry point; the last hint is kept in the UI's local storage, not in the library.
- **Placement in the prompt.** The system prompt gains one paragraph: the photographer may send a note on where the registration is painted, which aircraft to read and what the airline or country's registrations look like; use it to know where to look and what to expect, but it is never the answer: read only what the photo shows, and if the photo disagrees, go by the photo and say so in the reasoning. The hint itself follows the question in the user turn, set apart as `<note>…</note>` and followed by the same reminder. The schema is unchanged, and the system prompt is the same with or without a hint, so "never guess a registration from the airline or livery" still holds. Without a hint the question is exactly as before.
- **Length.** At most **1,000 characters** (`cloud_read::MAX_HINT`; the box stops there too). Line breaks are kept; other control characters become spaces, line ends are trimmed and runs of blank lines become one (`tidy_hint`). The limit is generous for free text and is still a small part of the request next to the picture.
- **From the click to the job.** Jobs carry only a photo and a kind, so the hint waits in `library_meta` under `aircraft.ai_hint.<asset id>` from the moment the read is queued (`cloud_read::enqueue(…, hint)`; a blank hint removes it). The job reads it just before sending and removes it once the answer is kept; **Stop** removes it for a question not yet being sent. It survives a restart with the queue. No migration.
- **Kept with the read.** `CloudRead::hint` (inside `Candidates.cloud`, JSON in `aircraft_reads.candidates`; omitted when empty, so older reads and older versions are unaffected). The review window shows **Your hint: …** under the AI's reasoning, so it is clear which hint led to the answer; asking again without a hint shows none.
- Tests: unit (`cloud_read`): the question unchanged without a hint (blank counts as none); with one, the question first, then the marked note, then the reminder that the photo wins, with the system prompt and schema unchanged; tidying and the 1,000-character cut; the hint in every provider's request body. Integration (`aircraft_cloud_tests`): each photo's own hint reaches the reader, kept with the read and then removed from `library_meta`; asked again without a hint, none is sent or shown; Stop removes a waiting hint. Vitest (`aircraftCloud.test.ts`): the last hint kept and forgotten, no storage, the count. Mocked Playwright (`aircraft-cloud.spec.ts`): Cancel sends nothing; a two-line hint sent with Enter reaches `aircraft_cloud_read` and shows as **Your hint** in the review; the next read starts from it; Clear sends none; Escape in the viewer closes only the box; every earlier flow goes through the dialog.

**Not done.**
- A selection: one photo at a time (a hard photo is the use).
- A second crop when there are several aircraft.
- macOS: built and tested in CI only.

**Tests.** Unit (`cloud_read`): the registration checked and the airline matched, unsure and empty answers, a flight number refused; cropping to the surest aircraft at full resolution, no crop for a near-whole or unsure box, shrinking to 3000 px; a big JPEG shrunk under the limit; every provider gets the picture, the question and the schema (Gemini without `additionalProperties`) and answers through its own API; a refusal and a missing key. Integration (`aircraft_cloud_tests`, a stand-in provider and finder, no network): the full-size picture sent cropped, the job done, the read waiting for review with the answer and reasoning, nothing added until accepted, then the keywords; asked again with another AI, its answer replaces the first; no finder, the whole photo; an answer with no registration listed, not set aside; one AI's question drops another's, Stop stops it; a later on-device read keeps the answer; the registration looked up. Vitest (`aircraftCloud.test.ts`): the entries per AI with a key, greyed out with each reason, the no-key entry; the window's lines; marks labelled with the AI; an answer with nothing found still listed. Mocked Playwright (`aircraft-cloud.spec.ts`): the entries and their tooltips for one photo, two selected, a video and no key; picking Claude opens the review with the answer and reasoning, nothing accepted until Accept.


## ADR-061 — Read aircraft with AI: every marking, the registration worked out, and a search online

**Status**: Accepted (2026-12-01, product owner: make Read registration with AI "more of the equivalent of read aircraft reading everything it can and in addition analyzing the picture to see if it can figure out the registration", looking for the fin at the top of the tail, the registration on the sides and under the wings, the type, the aircraft's name, the airline, and the fin or the last two or three characters of the registration on the nose gear door; "the way it is right now does not seem to be very useful"). Chosen in answers: the AI **may name a registration it works out, labelled and checked** (over only what is painted); the aircraft's name is **offered as a keyword, and also used to find the registration**; a partial registration is **completed from what Keepsake knows, and also matched online**; the entries are renamed **Read aircraft with Claude** (and ChatGPT, Gemini).

**Context.** ADR-060 asked the AI for the registration alone and told it to ignore fins. Many photos have no readable registration but do have a big fin at the top of the tail, the last characters of the registration on the nose gear door, or a name by the nose. The AI's answer did not feed the fin table (ADR-052) and its type was shown but never offered.

**How it works.**
1. **The question** (`cloud_read::SYSTEM`, `schema`, `task`): report every marking and where it was read: `registration` and `registration_where` (sides, tail, under or on top of the wings, gear doors), `fin`, `fin_where`, `fin_confidence`, `partial_registration` and `partial_where`, `aircraft_name`, `airline`, `aircraft_type`; then, when no full registration is read, `worked_out_registration` and `worked_out_why`: the AI may use what it knows of fleets, but this is kept apart from what it read, never in `registration`, and it is told never to make one up or give one from the livery, type or airport alone. The photographer's note (ADR-060 addition) is unchanged.
2. **Checked** (`check`): the fin as a fin is (`marks::fin`, 2 to 4 digits, a leading `#` dropped) at the confidence the AI gave; the partial registration as letters and digits, 2 to 4 of them; the name tidied; the worked-out registration shaped like a real one (`marks::registration`), else dropped with its reason. All kept in `CloudRead` (`Candidates.cloud`, JSON; new fields default when absent, so older reads and older versions are unaffected).
3. **Into the read's marks** (`Candidates::set_cloud`): as before the registration and airline, and now the **type** (when Keepsake knows it, `marks::painted_type`) at **80%** (`CLOUD_TYPE_SCORE`: above the type slider's 70% default, below a type painted and read) and the **fin** among the read's fins, so the fin table offers its registration exactly as for a fin read on this computer (ADR-052, with the airline read, the photo's keyword or the table alone).
4. **Worked out** (`worked_out::offers`, only when no registration is read at the window's confidence; recomputed each time the window shows the read, so a fin table or tags added later count):
   - **The AI's own** (`ai`).
   - **A partial registration** (`partial`): the registrations ending in those characters that Keepsake knows for the airline (read, named by the AI, or the photo's keywords): the fin table, the national registers' current aircraft owned by that airline (`Ai::register_ending`), and photos tagged with that airline. None without an airline. Five at most; more: none.
   - **The aircraft's name** (`name`): the registrations of photos tagged `Aircraft|Name|<name>`. Five at most.
   - **The web search's** (`online`), below.
   Each is looked up like a read registration (adsbdb, registers, Flightradar24). **Ticked only** when it is the only registration offered (worked out or from the fin), every way that gave it gave no other, and its looked-up **airline and type are what the photo shows** (an airline read, named or tagged; a type painted, named or looked like). Otherwise it is offered unticked, and so are the airline, type and build year that only its lookup gave.
5. **The name** is offered as **`Aircraft|Name|<name>`** (ticked; `scan::is_aircraft_keyword` accepts `Name`). Accepted, it is the photo's keyword like any other, so later photos named alike find their registration from it.
6. **Search online** (a check box in the hint dialog, **on unless turned off**, remembered in the UI's local storage; per question in `library_meta` `aircraft.ai_search.<asset>`, removed when the answer is kept or on Stop): when the photo's read gives no registration surely (none, or `low`), and there is a fin, a partial registration or a name, the same AI is asked a **second, text-only question** with its web search tool: the markings read (airline, fin and where, partial and where, name, type) and the photo's year and month (fleets change), **never the photo**. It answers in sentences ending with one line of JSON (registration, source page, why); it is told to give a registration only when a page it found ties it to the markings. A search's answer comes with citations, which the providers do not combine with a schema, so this answer is free text and Keepsake reads its last JSON object (`parse_search`). Kept as `CloudRead::online` with what was asked; a failed search is kept with its reason and the read still waits for review.
   - Claude: `web_search_20250305` (every model takes it, Haiku too), at most 4 searches (`MAX_SEARCHES`); ChatGPT: the Responses API's `web_search` tool; Gemini: `google_search` grounding. `cloud::Task::web_search` drops the picture and the schema.
7. **The review window** shows under the AI's line each marking with where it was read ("Fin: 116 (top of the tail), 95%", "Part of the registration: AM (nose gear door)", "Name: …", "Worked out, not read: C-GNAM: …"), the search's result ("Found online: C-GNAM: … (page)", "Searched the web: nothing found for these markings", or why it failed), and labels each registration worked out ("worked out by Claude, not read", "AM read on its own fits it", "photos named … have it", "found online by Claude", with ", one of several" when it is not alone).
8. **Renamed**: every entry is **Read aircraft with Claude / ChatGPT / Gemini** (no key: **Read aircraft with AI**); the viewer's button is **Read with AI** (beside Read aircraft); the dialog says what it reads.

**Decisions.**
- **Worked out is never read.** A registration from the AI's knowledge or from a search is a lead, not a reading: it is labelled as such, checked by the lookup, and ticked only when the lookup agrees with what the photo shows. The AI is never asked to put a guess in `registration`.
- **The search sends text, not the photo.** Only what was read on it, and the year and month. It costs a search or a few with the chosen model (Claude: $10 per 1,000 searches plus the tokens of the results); it is made only when nothing is read surely and there is something to search with.
- **Free text for the search.** Schemas and citations do not mix at the providers; the last JSON object of the answer is enough, and an answer without one finds nothing.
- **Partial matches need an airline.** Two characters alone fit too many aircraft.
- **No new table or migration.** The new fields live in the existing JSON; the name is an ordinary keyword.

**Dependencies.** None new.

**Not done.** Partial matches against the registers of countries other than Canada and the USA (only TC and the FAA are imported, ADR-045); a fin with letters; matching a name against a list (no free one).

**Tests.** Unit (`cloud_read`): every marking checked and where it was read kept (a fin with `#`, a partial cut to letters and digits, a worked-out answer shaped like a registration or dropped); the schema and question for every provider; the search's clues (none without a fin, partial or name) and the photo's month, its last JSON read, text alone sent with the web search tool and no schema, and each provider's answer read through citations. Integration (`aircraft_cloud_tests`): the fin and type join the read and the fin table's registration is offered; the name offered and accepted; a partial registration matched to the airline's tagged aircraft only, and a name to its photos (two answers unticked; the name alone ticked once its lookup says Air Canada A220-300); asked to search, the markings (not the photo) searched and the find offered unticked; read surely, no search; a failed search kept with its reason. Vitest (`aircraftCloud.test.ts`): the marking lines, the search line, the labels, Search online kept. Mocked Playwright (`aircraft-cloud.spec.ts`): Search online on and sent, every marking shown, the worked-out registration unticked and labelled, the name accepted, turned off and remembered; every earlier flow with the new names.


### ADR-060 addition — Cropped to the aircraft the photo is of, not the surest one (2026-12-01)

**Context.** The owner: "why are the three models insisting that a Lufthansa A350 clearly marked is an Air Canada A350? A7_06425". The photo (A7_06425.ARW, 2021-06-13) is a Lufthansa A350-900's nose filling half the frame and running off its left edge ("…nsa", "Airbus A350-900 Stuttgart", XB on the nose gear door), with Air Canada 787s small and soft at the terminal behind. The picture was cropped to the **surest** aircraft: the finder gave a background 787 0.827 and the Lufthansa 0.802 (cut off by the frame), so Claude, ChatGPT and Gemini were each sent a 2034 × 758 crop of the 787 alone. Claude's reasoning said so: "a blurred Air Canada aircraft with the red maple leaf on the tail". The on-device read, which reads every aircraft in the frame, had Air Canada (99%) from the 787s' titles and the A350-900 from the Lufthansa's, so the review offered an Air Canada A350.

**Decision.** `cloud_read::subject`: of the aircraft found at least `CROP_MIN_SCORE` (0.35) surely, the one with the **biggest box for how sure** the finder is (area × score). On this photo that is the Lufthansa (about seven times the 787's). Two aircraft of about the same size: the surer one, as before. Everything else is unchanged: the 6% margin, no crop for a box of nearly the whole picture, the 3000 px and 3.5 MB limits. The photographer's hint ("ignore the aircraft in the background") now also helps here, since the subject is the one sent.

**Tests.** Unit (`cloud_read`): this photo's four boxes as the finder found them pick the Lufthansa and crop to it (1052 × 921 of the 1616 × 1080 preview); an unsure box does not count however big; alike in size, the surer one.

## ADR-062 — Show its day and Back to aircraft: from a photo in the aircraft tree to its day, and back

**Status**: Accepted (2026-12-01, product owner: "in the sidebar's aircraft tree, when I click a picture I want a fast toggle that takes me to that photo's date in the date tree, and another toggle that takes me back to the aircraft tree in the position I was in"). Chosen in answers: the toggles go in the **photo's right-click menu**; the shortcut is **Ctrl+D (⌘D)**, the same key both ways.

**Context.** The owner browses by aircraft (ADR-053) and wants to see what else was shot the day a photo was taken, then return to the aircraft tree where they left it. Switching trees by hand lost the line and the photo, and the date tree had to be opened by hand to the day.

**How it works.**
1. **Show its day** (grid and details right-click menu, under Open; only while the sidebar shows By aircraft): the sidebar switches to By date at the photo's **year › month › day** (opened, the day's line scrolled into view and active), the grid shows **everything shot that day** (the filters cleared; grid or details as before) and the photo is **selected and focused**. A photo with no date has the entry greyed out ("This photo has no date").
2. **Back to aircraft** (the same menu, in its place, while the date tree is shown after a Show its day): the aircraft tree comes back with its open lines and scroll position, the same line open with the same filters, sort and view, and the photo selected again. Looking at other days or folders first does not lose it; showing another tree (By folder, By face, or By aircraft by hand) does.
3. **Ctrl+D (⌘D)** does whichever applies: in the aircraft tree, Show its day for the focused photo; in the date tree after a jump, Back to aircraft.

**Implementation.** The sidebar's tree (`TreeName`) moved from the Sidebar's own state into the UI state (`UiState.tree`, kept with `treeMemory.rememberedTree` / `keepTree` under the same key as before), so the menu and the shortcut can change it. `toDay` keeps the way back (`UiState.dayJump`: section, filters, sort, view and photo) and `backFromDay` puts it back; the tree's open lines and scroll already come back from `treeMemory` (the sidebar sets the remembered scroll before painting, `useLayoutEffect`). `UiState.pick` names the photo to select: once the view for the new query is open (not the one before it), `state.tsx` asks `view_index_of` for its place and selects it, and the grid scrolls it into view as for a keyboard move. `dayJump.ts` holds the menu entries and what Ctrl+D does (pure).

**Decisions.**
- **Everything that day.** The day is shown with no filters, the point being what else was shot; the filters come back with Back to aircraft.
- **Only from the aircraft tree.** The owner asked for the aircraft tree; the entry is not offered from other trees, so "Back to aircraft" always means what it says.
- **No new backend.** The photo's place in a view uses the existing `view_index_of`.

**Dependencies.** None new.

**Not done.** The same from the face tree or the folder tree; the viewer's menu (close the viewer first).

**Tests.** Vitest (`dayJump.test.ts`): the day of a capture time; Show its day sets the date tree, the day, no filters and the photo to pick, keeping the view; Back to aircraft restores the section, filters, sort and view; nothing for an undated photo or outside the aircraft tree; the way back lost with another tree; Ctrl+D's way and the menu entries. `treeMemory.test.ts`: the shown tree remembered. Mocked Playwright (`day-jump.spec.ts`): from the menu to the day (year and month opened, the day active, the day's query without the aircraft keywords, the photo selected) and back (the same line, opened, the photo selected); Ctrl+D both ways; the aircraft tree's scroll position restored and the day's line in view.

## ADR-063 — Aircraft photos still to fill in: Nothing named and No flight tiles in the aircraft report

**Status**: Accepted (2026-12-04, product owner: find the aircraft photos still missing names, and recent registrations missing their flight, to fill them in). Chosen in answers: **two tiles in Report → Aircraft** (not their own report entries); **Show its day works from every grid opened from the aircraft report**, not only the two new ones.

**Context.** The aircraft report (ADR-043) said how many aircraft photos name an airline, type or registration, but the rest could only be found by hand, and nothing listed the registrations whose flight (Add route, ADR-044/050) was never added.

**How it works.**
1. **To fill in** (a box in Report → Aircraft, under the totals, when there are aircraft photos): two tiles with their counts.
   - **Nothing named**: aircraft photos (the `Airplane` tag as a keyword or on-device AI tag, or one below it, or a keyword under `Aircraft`: the report's own definition) with no `Aircraft|Airline|…`, `Aircraft|Type|…` or `Aircraft|Registration|…` keyword. Reads waiting for review do not count as names (as in ADR-043).
   - **No flight**: photos with an `Aircraft|Registration|…` keyword, captured on or after **2023-01-01** (local day), with **no flight information**: none of Add route's keywords (`Aircraft|Flight|…`, `…|From|…`, `…|To|…`, `…|From country|…`, `…|To country|…`; `route::KINDS`, now defined once as `FLIGHT_KINDS` in the aircraft report). A route waiting in Add route's review is not flight information until accepted. Undated photos are left out.
2. A tile opens its photos in the library as a report section (the normal grid, sorted by date as the library is, the heading's Report button back to the report).
3. **Show its day / Back to aircraft** (ADR-062) work from the photos of any grid opened from the aircraft report (rows, drill-down lines, the two tiles), whatever tree the sidebar shows. Back to aircraft comes back to that grid (same heading, filters, sort and view, the photo selected) and to the tree the sidebar showed; its tooltip names the grid. Opening other photos (another report line) drops the way back.

**Implementation.** keepsake-core: `SearchQuery.aircraft` (only aircraft photos, the SQL shared with the report through `aircraft_tag_ids_sql`); `AircraftTotals.nothing_named` and `registration_no_flight` (with `NO_FLIGHT_FROM`, `FLIGHT_KINDS`). The tiles' queries are in `aircraftReport.ts` (`FILL_IN`): `{aircraft, withoutTags}` and `{tags, from, withoutTags}`; nothing else in the search changed. UI: the report section's `aircraft` flag; `uiModel.canShowDay`; `DayJump.tree` (the tree to go back to); `open` clears `dayJump`.

**Decisions.**
- **Tiles, not new reports.** They are about the aircraft photos, so they sit with the aircraft report's totals.
- **Flight information is Add route's keywords**, any of the five kinds: a photo with only `Aircraft|To country|…` (typed by hand) already has some, and is not listed.
- **The counts and the grids agree**: a Rust test opens each tile's query and checks it finds exactly the counted photos.
- **The 2023 start is fixed** (the owner's ask); not a setting.

**Dependencies.** None new.

**Not done.** The two counts in the CSV export; choosing the start year.

**Tests.** Rust (`report_tests.rs`): the counts (fleet and a set with registrations before and from 2023, undated, with a flight, a From or only a To country; aircraft photos with only a built year, only a flight, the AI's Airplane tag, a tag below Airplane; not aircraft: Landscape, a bare `Aircraft` keyword); each tile's query finds exactly its counted photos, and the `aircraft` filter all the report's photos; the photos in date order. Vitest: `aircraftReport.test.ts` (the tiles' queries), `dayJump.test.ts` (Show its day offered on the aircraft report's photos in any tree, not on other reports'; Back to the grid and the tree; the tooltip; the way back lost on opening other photos). Mocked Playwright (`aircraft-fill-in.spec.ts`): the tiles' counts and queries, the six photos naming nothing in a grid; Show its day, Back to aircraft and Ctrl+D both ways from a tile's photos.

## ADR-064 — Ask in plain English: a question becomes a catalogue search

**Status**: Accepted (2026-12-04, product owner: "the ability to query the catalogue using plain English language. The results should be displayed in a grid and the user should be able to do the go to day and back feature"). Chosen in answers: understood **on this computer first, then by the user's AI** when words are left over ("Both"); typed in an **Ask button beside the search box** (not a screen of its own).

**Context.** The search bar finds words, tags and filters, but a question such as "KLM 747s from summer 2024 without a registration" had to be built by hand from the date boxes, tag chips and report tiles.

**How it works.**
1. Type a question in the search box and click **Ask** (or press **Ctrl+Enter**, ⌘↩ on a Mac). Enter alone still searches the words, as before.
2. The question is understood by the rules on this computer (`keepsake_core::ask::understand`): years, months, seasons (northern, by whole months; winter is December to February), single days, "between/from … to/and …", "since/after/before/until", "from 2023 on", "last year/month/week", "last N days/weeks/months/years", "today/yesterday"; videos; "N stars", "rated N or more"; "aircraft/planes/jets" (aircraft photos, ADR-063); "registrations" (with a registration); "without/no/missing" a registration, airline, type, flight/route, name(s) ("nothing named", "unnamed"), or any of the library's names; "undated"/"no date"; and the library's own keyword and tag names (the full path or its last part, longest first: "Air Canada", "Boeing 747", "C-FVLU", "Lake"), "from/to <airport>" (`Aircraft|From|YYZ`), camera models. A name under several parents (YYZ from and to) is searched as words, which find any of them. Ignorable words ("show me the photos of …") are skipped.
3. Words left over: if an AI has a key (Settings → On-device AI → Tag with AI; the one offered first, else the first with a key), the question goes to it with today's date and the library's tag paths (at most 3,000, shortest first), camera and lens names, **never a photo**. Its answer is held to a JSON schema with the same fields and checked (`AskQuery::checked`): tags the library does not have are dropped, days put in order, ratings 1–5, cameras and lenses only if the library has them. Without an AI, or if it fails, the rules' answer is used and the leftover words are searched as words; the heading says so.
4. The photos open in the library grid (the filters cleared, sorted by date as the library is) under **Ask › “question”**, with **Understood by this computer as: …** (or by Claude, ChatGPT or Gemini) and any note.
5. **Show its day / Back** (ADR-062/063) work from them: right-click → Show its day (Ctrl+D) shows the photo's day in the date tree; **Back to your question** (or Ctrl+D) comes back to the question's photos, the photo selected, the sidebar on the tree it showed.

**Implementation.** keepsake-core `ask` (new module): `Vocab::from_catalog` (tag paths, cameras, lenses), `understand`, `ask`, `describe`, `Translator` / `CloudTranslator` (the Tag with AI providers' requests, `cloud::send` with no picture), `AskQuery` → `SearchQuery`. Tauri: `ask` command (`AskAnswer`: query, understood, by, note). UI: `ask.ts` (`askSection`, `understoodLine`), the Toolbar's Ask button, the heading, the report section's `ask` field, `canShowDay` and the Back label.

**Decisions.**
- **No new kind of search.** A question becomes the existing `SearchQuery`, so its results are exactly what the search bar, date boxes and tags would find, and every view (grid, details, calendar) works on them.
- **This computer first.** Most questions about dates, names and what is missing are understood here: free, private, instant, offline. The AI only sees questions with words the rules do not know.
- **What the AI is sent.** The question, today's date and the library's names (tags, cameras, lenses). Tag names can include people's names (`People|…`): the owner accepted sending tag names when choosing "Both". No photo, file name or comment is sent.
- **Not on the job queue.** One short request answered while the user waits (as the window does for other quick lookups): an async command off the UI thread. Nothing is written.
- **No OR.** The search has no "either"; a name under several parents is searched as words, and the AI is told to do the same.

**Dependencies.** None new.

**Addition (2026-12-04, the owner: "the natural language query does not seem to be working" — a question gave no results).** Tried on a copy of the owner's library (129,263 items), everyday questions came back empty. Changed:
- "from/to <place>" that is not an airport the library has ("from Toronto", "to London") no longer asks for any From/To keyword; the place is a word. An airport named only the other way (from LHR when only flights to LHR are named) is searched as words.
- A keyword that is only a number ("777", a fin number or a bare keyword) or a small word ("From", "To") is not taken when said alone: "Air Canada 777 in 2024" found 0, now 377.
- A name that begins others ("Boeing 737" before "Boeing 737-800", "Lufthansa" before "Lufthansa Cargo") is searched as words, which find them all (237 → 2,465 for Boeing 737).
- "last/this spring, summer, autumn, winter" (last summer: the last one over; this winter: the one under way or coming).
- "flight(s)" is ignored as a word; "best", "favourite(s)", "top" mean 4 stars or more.
- A question with no photos says what to try ("Try fewer words, a name as it is in your keywords, or a wider date"), not "import a card".

**Not done.** A history of questions; questions about places on the map or faces' positions; "either … or …"; the CLI.

**Tests.** Rust unit (`ask.rs`, 8): years, months, seasons, spans, relative dates; the library's names as tags, ambiguous names as words, cameras; "without" (nothing named, flight, registration, a name), undated; stars, videos, unknown words; the AI asked only when words are left, its answer checked, no AI or a failing AI falling back to words; the search in words; the AI's request carries the question, names and schema and no photo; the cloud answer read. Rust catalog (`report_tests.rs`, 2): questions find the same photos as the ADR-063 tiles and the report; the library's own names and dates. Vitest (`ask.test.ts`, 4). Mocked Playwright (`ask.spec.ts`, 2): Ask and Ctrl+Enter, the heading and understood line, the query, the words cleared; Show its day, Back to your question and Ctrl+D both ways.

## ADR-065 — Report grids follow tagging

**Status**: Accepted (2026-12-04, product owner: "we need to update the count immediately once tagging is done and the pictures should disappear from the grid if they get tagged"). Chosen in answers: a tagged photo leaves **when you move on** (not at once).

**Context.** A grid is a snapshot (`View`) opened for its query. Tagging redrew the tiles but did not open the view again, so a photo named from **Nothing named** (ADR-063) stayed, and so did the count. Leaving at once was not chosen: the inspector adds one keyword at a time, and the next keyword would go to the next photo.

**How it works.**
1. After any edit while a report grid (a report row, a To fill in tile, an Ask question) is shown, the app asks `view_recount`: how many items the query matches now and which places in the open view it no longer matches. The view itself is kept.
2. The status bar shows the new count at once; the photos no longer matched are dimmed with **✓ done**.
3. While a done photo is selected (or the viewer is open), it stays, so more keywords can be added to it.
4. When the selection moves off the done photos (another photo clicked, arrows, nothing selected) or the viewer closes, the view is opened again: the done photos leave and the photo moved to is selected.
5. Report → Aircraft reloads its counts after an edit (it also loads whenever it is opened).

**Decisions.**
- **Report grids only.** The library's own grids (date, folder, aircraft and face trees) are unchanged: their photos are where they are, not a to-do list.
- **Every report grid**, not only the two tiles: the same rule for a report row and an Ask question, so photos leaving a question's answer after an edit behave alike.
- **Counted in the backend** (one query, as opening the view), so the count is the catalog's, not a guess in the UI. Opening a second view was not used: views are capped at eight and the grid's could be dropped.
- A photo that comes to match (a keyword taken off) is counted at once and appears when the view is opened again.

**Dependencies.** None new.

**Not done.** A done mark in the details table (the count is shown); leaving from the viewer while it stays open.

**Tests.** Rust (`state.rs`): `gone` lists the places no longer matched. Vitest (`leaving.test.ts`, 3): the count and the done places; kept while selected or in the viewer; reopened when the selection moves or the viewer closes. Mocked Playwright (`aircraft-fill-in.spec.ts`): a photo named from Nothing named is counted out at once, marked done, takes a second keyword, and leaves when another photo is clicked, that photo selected.

## ADR-066 — Add route: one accept for the same aircraft

**Status**: Accepted (2026-12-04, product owner: "when doing an add route of multiple pictures for the same registration, the first one accepted should force an accept on all the others in the batch with the same registration/transponder code").

**Context.** Add route (ADR-044, ADR-049) asks once per aircraft and day, so a burst of one aircraft offers the same flight on every photo, each accepted with its own click.

**How it works.** Accepting a flight for a photo also accepts it for the window's other photos that are:
- of the **same aircraft**: the same registration (case and spaces ignored) or the same transponder code;
- **offered the same flight** among their choices (the same callsign, flight number, from, to and times seen), whether as their only flight or one of several;
- **not accepted already** and with **no other route keywords** (only some of that flight's).

Each gets the flight's keywords less those unticked on the photo accepted. The window says "Also added to N other photos of C-FJZS on this flight." A failure on one photo is shown; the others stay added.

**Decisions.**
- **Same flight, not only the same registration.** A batch can hold the aircraft on several days or legs; a photo of it on another flight is left to choose, so one accept never puts a wrong route on it.
- **Other route keywords win.** A photo already named with another route is not changed.
- **Routes typed by hand** (ADR-049) are not spread: they name no flight seen, so nothing says the other photos were on it.
- **In the window only**, through the existing `aircraft_route_accept` per photo: no new command or schema.

**Dependencies.** None new.

**Tests.** Vitest (`aircraftRoute.test.ts`, 3): the same aircraft by registration or code; the photos accepted together (same flight among several choices, the keywords ticked) and those left (another flight, another aircraft, waiting, already accepted, other route keywords); the line. Mocked Playwright (`aircraft.spec.ts`): one accept adds the flight to every photo of that aircraft on it, with the keywords ticked on the first; a photo of it on another flight is left.

## ADR-067 — Aircraft report By year: the photos naming nothing, by year, month and day

**Status**: Accepted (2026-12-05, product owner: "when I click the year it takes me to all the photos that are tagged aircraft but not named, typed or have a registration. I want to have a display by year/month/... of unnamed photos").

**Context.** By year showed each year's aircraft photos and those naming something, but opened nothing. The To fill in tile **Aircraft photos with nothing named** (ADR-063) opens all of them at once, too many to work through on a large library.

**How it works.**
- By year gains a **Not named** column: the year's photos less those naming an airline, type or registration (sortable, as the others).
- A year's name, and its Not named count, open its aircraft photos naming nothing: the To fill in tile's search (aircraft photos without `Aircraft|Airline`, `Aircraft|Type` or `Aircraft|Registration`) limited to that year. **Undated** opens those with no date.
- ▸ beside a year shows its months, and beside a month its days, indented below it, each with its count of photos naming nothing and opening them. The counts come from the calendar command run on the same search, so a line and the photos it opens always agree; months and days with none are not shown.
- Opened photos are a report grid: they are counted out and leave as they are named (ADR-065), and Show its day / Back to aircraft work (ADR-063). The lines shown count again after tagging.

**Decisions.**
- **The existing calendar command**, not a new report query: no new command, schema or Rust code.
- **Years from the report, months and days on demand**: nothing extra is counted until a year is opened.

**Dependencies.** None new.

**Tests.** Vitest (`aircraftReport.test.ts`): a year, month or day key's label, its date span (months of 28 to 31 days, leap years) and the search and title it opens. Mocked Playwright (`aircraft-fill-in.spec.ts`): the Not named counts; a year opens its photos naming nothing; ▸ shows its months and a month its days, and each opens exactly its photos. `report.spec.ts` updated for the new column.

## ADR-068 — Face report: named people, unnamed faces, and naming a look-alike group at once

**Status**: Accepted (2026-12-05, product owner: "a face report: show me the identified faces and the numbers of pictures they are in, also want to see unnamed faces and do a batch naming function"). Chosen in answers: **look-alike groups** rather than one grid ticked by hand, and a **Not a face** button beside Name. (ADR-067 is the aircraft report's By year, on another branch.)

**Context.** Faces (ADR-040) are found and described on this computer; a face has a person only once named. Name and find suggests faces like someone **already named**; nothing grouped faces with no name. The face tree (ADR-053) counts a person's photos from their `People|<name>` keywords and lists the photos with an unnamed face.

**How it works.**
1. Tools → Report → **Faces**: every person in a `People|<name>` keyword with their photos (the face tree's own count, so a row opens exactly those photos, `tags: [People|<name>]`) and their confirmed faces. Sortable (`tableSort.ts`).
2. **Faces with no name** (`unknown` or `suggested`, not `hidden`): how many, in how many photos; **Show these photos** opens the `unnamedFaces` grid, which follows tagging (ADR-065).
3. **Look-alike groups** (`ai::faces::report::group_unnamed`): the unnamed faces big enough to compare (Name and find's `MIN_MATCH_PX`), biggest first, each joins the group whose average face it is most like (cosine at least Name and find's cut-off, the user's Stricter/Looser setting) and that has no face of its photo yet, or starts a group; then every face is placed again against the groups' final averages, most alike first. A group of one is no group. At most `GROUP_MAX` (8,000) faces are grouped at once; the rest wait under Not grouped.
4. **Name**: the ticked faces (a group starts all ticked) are confirmed as the name typed (`people::name_faces`; a new name adds a person; "not this person" for it forgotten), one face a photo, 50 faces a call; each photo's sidecar and keywords follow (`MetadataService::sync_faces`), as naming one face does. **Not a face** (`people::not_faces`) hides the ticked faces for good.

**Decisions.**
- **Groups, not one big grid**: one person's faces come together, so a group is named with a few unticks; faces in no group can still be ticked by hand.
- **Computed when asked, not stored**: no schema change; grouping again after naming uses what is left. Read-only until Name or Not a face.
- **The person's own cut-off**: the same likeness the user tuned for Name and find, so "alike" means one thing in the app.
- **Confirmed, not suggested**: the user looked at the crops and named them; a wrong one is undone with Not this person in the viewer, or from Check in Name and find.
- **Short calls**: the UI sends 50 faces at a time (the sidecars of up to 50 photos), as drop-to-tag does inline.

**Dependencies.** None new.

**Not done.** Merging two people; a CSV export; grouping more than 30,000 faces at once.

**Tests.** Rust (`face_store_tests.rs`, 3): the report's people, photos, faces and unnamed counts (a keyword-only person included); groups of look-alikes, biggest first, one face a photo, small and lone faces left out; naming a group (one face a photo, any case is the same person, a blank name refused), Not a face (twice is a no-op, the name taken off), originals untouched. Vitest (`faceReport.test.ts`, 4). Mocked Playwright (`face-report.spec.ts`, 2): the table, sorting, a name and Unnamed faces opening their photos, back to the face report; a group named with one face unticked, the counts and table after, the leftover face joining the rest, Not a face, the unnamed grid after.

**Amended 2026-12-21** (owner: "For the faces with no name report O want you to use bigger thumbnails and use the whole screen"): Report → Faces uses the whole width of the window, and the faces with no name show at 128 px (were 64). Then ("face report should sort the pictures by date with the no date first"): inside each group and Not grouped, the faces are in the order their photos were taken, those with no date first (`byDate`); the groups stay biggest first. **Amended 2026-12-22** (owner: "can we order the pictures that are non grouped faces by date desc?"): Not grouped runs newest first, those with no date last (`byDateNewest`); inside a group nothing changes. Then ("for the non grouped faces I would like to have the name entry box after two lines of photos"): Not grouped has its name box after two lines of faces, however many fit on a line, and the box stays at the top of the view while the faces after it scroll.

**Amended 2026-12-22** (owner: "in the face report want to add show picture where that face is and back to report"): **Show picture** under each face with no name shows its whole photo over the report, the face outlined (`FacePicture.tsx`), with **Back to report**. It is drawn over the report rather than opened in the library, because leaving the report loses the ticks and groups the faces again. A button of its own, because a click on the face ticks it. Then ("befor I commit a face I need a 2 seconds wait to be able to undo"): Name and Not a face save after 2 seconds, with **Undo**. Waiting, rather than saving and reversing, means that an undone name never reaches a sidecar or keyword. Leaving the report within the 2 seconds saves at once, since the user did ask for it.

**Amended 2026-12-29** (owner: "it recognizes a hand as a face...we should have an option to say this is not a face"): **Not a face** in Name and find too, for the picked face, and for those clicked while reviewing or checking what was found. It waits 2 seconds with Undo, as here (`useSaveSoon.ts`, shared).

**Amended 2026-12-22, small faces grouped** (owner: "how can we regroup the 16207 faces that are not grouped?"): 15,552 of the owner's 16,244 unnamed faces were under Name and find's 60 px minimum (`MIN_MATCH_PX`), so they were never compared. Points 3 and "The person's own cut-off" above change:
- **Every face kept is grouped** (they are at least 40 px wide, `MIN_FACE_PX`), up to 30,000 at once (was 8,000). Name and find keeps its 60 px minimum.
- **Groups are at least 60% alike** (`GROUP_MIN_MATCH`), or Name and find's setting when stricter. At the owner's 45%, two people run together.
- **Not chosen: reading the small faces again from the original photos.** Tried on 250 named and 250 unnamed small faces: the right person came first for 247 of 250 named faces instead of 246, and at 45% 145 of 240 unnamed faces grouped instead of 141 of 250. Not worth reading 6,290 originals.
- Measured on the owner's library (read-only): 14,015 of 16,244 faces in 1,759 groups, 2.6 s in a release build. On 1,496 small named faces, 96% were grouped, 99% of those with their own person; on 1,495 bigger ones, 84% and 94%. The small named faces are mostly a few people, so expect more mixing than that among strangers.

## ADR-069 — An edited JPG beside its RAW: noticed by itself, its own asset, the RAW's keywords

**Status**: Accepted (2026-12-09, product owner: "When I edit a raw picture and generate a jpg, it does not show automatically in the folder and I have to scan that folder again. How can we get it to show up? Also the jpg will have the same file name as the raw and once scanned should inherit the tags."). The `notify` crate approved by the product owner in the session that built it.

**Context.** The user opens `A7405195.ARW` in Photoshop or Topaz Photo (Settings → Open in); the editor saves `A7405195.jpg` beside it. Until now the JPG appeared only after **Scan again**. Worse, the scan grouped it with the RAW the way it groups a camera's RAW+JPEG pair (`grouping::assign`: same folder and stem, the JPEG the original, the RAW its `raw_pair`), under a new asset id taken from the JPG's path: the RAW's own asset lost its file and was dropped, and with it any keywords not yet in a Keepsake sidecar listing the RAW's files.

**How it works.**
1. **Noticed.** `keepsake-platform::folder_watch` watches the folders of the library's volumes (folders added in place and import destinations; not camera cards) through `notify` (`ReadDirectoryChangesW` on Windows, FSEvents on macOS), behind the `FolderWatcher` trait with a `FakeFolderWatcher` for tests. Paths created or written go to `keepsake-core::folder_watch::Debouncer`, which drops non-media names (sidecars, `~`/`.` temporary files) and holds each file until its size has not changed for 2 s (editors write in steps), then gives its folder once. Watching starts 15 s after the library opens and leaves out volumes inside the library folder, so it costs nothing at start-up (CI's 300,000-item first launch went from about 4 s to 5.3–7.2 s with it starting at once).
2. **Scanned as Scan again.** The app's `folder-watcher` thread (`src-tauri/src/folder_watch.rs`) starts `rescan_folder` for that folder as the one maintenance job (the same code as Scan again), never on its own thread or a command thread. While an import, a backup, a verification or another scan runs, the folder waits and is tried again. The scan sends `folder://saved` and `folder://done` with `auto: true`: the Folders screen does not announce it, and the grid opens the view again only when nothing is selected, the viewer is closed and no right-click menu is open (`menuOpen.ts`; see PR #127), catching up once the user is done.
3. **Its own asset.** During a scan, a JPEG, HEIF, PNG or TIFF with the same stem as a RAW in the same folder is split off into an asset of its own (`grouping::split_off`) when the RAW is **already in the library** and the still is **not already in the RAW's asset** (`rebuild::edited_beside_raw`). A RAW and JPEG that are both new are the camera's pair and grouped as before; a pair already catalogued together stays together.
4. **The RAW's keywords.** After the scan, `rebuild::inherit_derived` calls `MetadataService::inherit_from_raw` for each new derivative: every `asset_tags` row of the RAW, user and AI (aircraft, `People|<name>` and route keywords included), with which AI gave which and the AI tags turned down, joined to the JPG's own; and the RAW's rating, label and comment where the JPG has none (from a Lightroom sidecar, say). It is one metadata edit, so the JPG's sidecar is written (in the library's mirror tree for a folder added in place). The copy is made once.
5. **Where they came from.** `asset_derivations` (schema v25: asset, kind `from-raw`, the RAW's file name, the RAW's asset) records it, and the sidecar carries `keepsake:DerivedFrom` (`A7405195.ARW`). The inspector shows "Keywords from A7405195.ARW".

**Decisions.**
- **A derivative, not a pair member.** A member of the RAW's asset could not be rated, uploaded to Flickr or exported apart from the RAW, and Photoshop's JPG is a different picture (cropped, toned). As its own asset it is.
- **"Already in the library" tells an edit from the camera's pair**, not file times: a card copied with its RAW+JPEG pairs has both new at once; an edit always comes after the RAW was catalogued. File times would misjudge cards copied later or clocks set wrong.
- **Stable after.** The JPG's sidecar has its own asset id and file list, so a later scan or a rebuild of the catalog claims it as its own asset before grouping; a rebuild restores `from-raw` from `keepsake:DerivedFrom`. A RAW with no sidecar is grouped alone.
- **Once, not kept in step.** Keywords added to the RAW later are not copied again, and a keyword taken off the JPG stays off: after the first copy they are two photos. *(Superseded by ADR-072: the RAW's later edits are passed on.)*
- **Same stem only.** `A7405195-Edit.jpg` (Lightroom's naming) is a photo of its own with no keywords copied; it still shows up by itself. (In an edited photos folder, ADR-071, such a suffix is matched.)
- **Never modifies the RAW or the JPG** (CLAUDE.md rule a): only catalog rows and sidecars are written.

**Dependencies.**

| Crate | Version | Licence | Scope | Reason |
|---|---|---|---|---|
| `notify` (default features: `macos_fsevent`) | 8.2 | CC0-1.0 | runtime, keepsake-platform | The OS's file notifications. Pulls in `notify-types` (MIT OR Apache-2.0), `objc2-core-services` (Zlib OR Apache-2.0 OR MIT, macOS), `windows-sys` (already in the tree), and on Linux/BSD only `inotify`, `inotify-sys` (ISC), `kqueue`, `kqueue-sys` (MIT). None GPL. 8.2 rather than 9.0: 9.0 needs Rust 1.91, above the workspace's 1.90. |

**Not done.** Watching folders on network drives that do not send notifications (they still need Scan again); copying face regions (the names come as `People|` keywords). (The RAW's later edits are passed on since ADR-072.)

**Tests.** Rust: `edited_jpg_tests.rs` (3: an edited JPG beside a catalogued RAW is its own asset with every keyword, the rating, label and comment, `from-raw` in the catalog and the sidecar, the folder untouched, not copied twice, kept apart by a rebuild; a JPG's own rating wins; a camera RAW+JPEG stays one asset), `grouping` (split_off), `folder_watch` unit tests (4), `folder_watch_tests.rs` in keepsake-platform (3: a created file leads to one catalogue job after the debounce, behind the fake; a job that cannot start is tried again; the OS watcher reports a new file). Mocked Playwright (`edited-jpg.spec.ts`, 2): a `folder://saved` for a new JPG shows it in the grid without Scan again, with the RAW's keywords and "from …ARW"; the grid waits while a right-click menu is open and while the photo is selected, then catches up.

## ADR-070 — Send to Camera Raw: the ticked suggestions' sliders, set for Photoshop

**Status**: Accepted (2026-12-10, product owner: "would it be possible to take the edit suggestions that are generated by Keepsake or the LLMs and then pass on these edits automatically to Photoshop Camera Raw or Topaz?"). Chosen in answers: **Camera Raw first** (over Topaz Photo too, whose command line mostly runs its own Autopilot); **both, by file type** (Camera Raw's own sidecar for a RAW, a preset for everything else; over a preset only).

**Context.** Edit suggestions (ADR-042) said "Camera Raw > Light: Highlights -60" in words; nothing could apply it. Camera Raw reads a RAW's settings from `<stem>.xmp` beside it (`DSC00001.xmp`), not Keepsake's `<name>.<ext>.xmp`. A JPEG's, HEIC's or TIFF's settings it keeps **inside the file**, which Keepsake never changes (CLAUDE.md rule a).

**How it works.**
1. **Values with the words.** Each `Suggestion` carries a `CameraRaw` (`ai::suggest::camera_raw`): Exposure (stops), Contrast, Highlights, Shadows, Whites, Blacks, Dehaze, Vibrance (-100 to +100), Luminance and Color noise reduction (0 to 100); empty when the edit is not a Camera Raw slider. The rules set the values their Photoshop steps name. The AI's schema has a `camera_raw` object with every slider, null when not moved; values of the wrong type are dropped, not the answer, and every value is kept within Camera Raw's range. Answers kept before have none (serde default).
2. **Ticked.** In the Edit suggestions window each suggestion with values has a tick box, "Send to Camera Raw: Exposure +0.40, Shadows +20", for Keepsake's and the AI's alike. **Send to Camera Raw** (greyed out until one is ticked) sends them together: two moving the same slider, the bigger move wins, not their sum.
3. **Where they go** (`camera_raw::send`; command `edit_suggestions_camera_raw`). The file Photoshop is to open is the photo's RAW when it has one, else its still.
   - **A RAW:** `<stem>.xmp` beside it, with `crs:` settings (process 11.0, White Balance As Shot, `HasSettings`), marked `keepsake:CameraRawFrom`. Written only when no such file is there, or the one there is Keepsake's and untouched since: it has the mark and no `crs:` property Keepsake does not write (Camera Raw writes dozens when it saves). Anything else (Camera Raw's or Lightroom's settings, a file that is not XMP) is left alone.
   - **Everything else, and a RAW whose `<stem>.xmp` is someone else's or that cannot be written beside (a read-only card):** one preset, **Keepsake › Keepsake suggestion**, at `Adobe/CameraRaw/Settings/Keepsake/Keepsake suggestion.xmp` under the user's config folder (`%APPDATA%` on Windows, `~/Library/Application Support` on macOS; `paths::camera_raw_presets_dir`). Same name and UUID every time, so it is one preset, replaced. A preset moves only the sliders it names. The window says why the preset was used.
4. **Then Photoshop.** If Photoshop is set up for the file's type in Settings → Open in, the file is opened with it (`external::open`); else the line says where to add it.

**Decisions.**
- **`<stem>.xmp` is now written, for this only.** `xmp::sidecar` reads Lightroom's `<stem>.xmp` but never wrote it; Keepsake's own sidecar stays `<name>.<ext>.xmp`. Camera Raw reads no other name, so without it a RAW could not open with the settings. It is a new file beside the original; the original is never opened for writing.
- **Never overwrite someone else's settings.** The mark-and-only-our-properties test needs no catalog row and sees Camera Raw's own save.
- **A preset, not a copy of the JPEG.** A copy would be a second photo to catalogue; the preset is one click in Camera Raw and changes nothing beside the photo.
- **Starting points.** The values come from the 1024 px preview (and what the AI sees of it), so they are where to start, not a correction to trust; Camera Raw opens with them to adjust.
- **Left out:** white balance (Camera Raw wants a temperature in kelvin for a RAW, and Keepsake knows only "too warm"), straightening (Camera Raw needs crop edges with the angle), Denoise (it makes a new DNG) and Smart Sharpen (a Photoshop filter). Their steps stay in words.
- **A rebuild of the catalog** may match `<stem>.xmp` as a Lightroom fallback sidecar for a RAW with no sidecar of its own: harmless, it carries no keywords, rating or other metadata.
- **No new dependency.** The XMP is written by Keepsake's own `xmp` module.

**To check by hand** (TEST_ME.md): that Camera Raw leaves the sliders not named at their defaults when it reads Keepsake's `<stem>.xmp`, and whether a new preset is listed without restarting Photoshop (the window says to restart it if not).

**Tests.** Rust: `camera_raw` unit tests (6: values as Camera Raw writes them, clamped, merged, own sidecar recognised until Camera Raw saves into it, the preset names only the sliders set, the path), `camera_raw_tests.rs` (4: a RAW gets `<stem>.xmp`, replaced when Keepsake's, the RAW's bytes unchanged; Camera Raw's or Lightroom's file, Keepsake's after Camera Raw saved into it, and a file that is not XMP are left alone and the preset used; a JPEG gets the preset and nothing beside it; a read-only folder gets the preset), `rules` (the values match the Photoshop steps), `ask` (values read, clamped, a bad value or an old answer leaves none, the schema). Mocked Playwright (`edit-advice.spec.ts`, 1 new): tick boxes only on slider edits, Keepsake's and the AI's ticked together, the values sent, the button greyed out with nothing ticked.

## ADR-071 — Edited photos folders: a JPG saved away from its RAW takes the RAW's keywords

**Status**: Accepted (2026-12-10, product owner: "my jpg get produced in a different folder than the raw. What we can do is add a setting that tells keepsake what is the folder to monitor … and cross check the file name/date with the raw and apply the tags to the jpg"; "camera raw is the file name .jpg, topaz adds the treatment it applied to the file name").

**Context.** ADR-069 links an edited JPG to its RAW only when the editor saves it **beside** the RAW. The owner's Camera Raw and Topaz Photo save into a separate folder, so the JPG either was not noticed (not in the library) or was scanned with no RAW beside it, and took no keywords.

**How it works.**
1. **Settings → Edited photos folders** (`[edited] folders` in `config.toml`, `settings::EditedSettings`). **Add folder…** saves the folder and scans it: in place (`rebuild::folder_in_library`, then `rescan_folder` of that folder only) when it is inside a folder already in the library, as the owner's `E:\Pictures\Edited JPEG` is inside `E:\Pictures`; otherwise with `folder_add` (added to the library in place), so the folder watcher (ADR-069) watches it from then on and the JPGs already there are matched at once. **Match now** scans it again; **Remove** stops matching (its photos stay, with the keywords they took).
2. **Matched during the scan.** `RebuildOptions::edited_folders` carries the folders into every batched scan the app runs (Add folder, Scan again, the watcher). After the scan saves its batches, `rebuild::edited_elsewhere` takes each edited still (JPEG, HEIF, PNG, TIFF) that is alone in its asset, lies in one of the folders, has no RAW beside it and has no `from-raw` derivation yet, and looks for the RAW it was made from **anywhere in the library**, every volume. The library's RAWs are read once per scan into an index by name (`Files::names`), and every JPG is looked up in it, in one read.
3. **By name** (`edited_folder::candidate_stems`): the JPG's stem, then that stem cut at each `-`, `_`, space or `(` from the right, longest first: `A7405195.jpg` (Camera Raw) and `A7405195-denoise-sharpen.jpg` (Topaz Photo) both find `A7405195.ARW`. The first, longest name that some RAW has is the one used; cuts shorter than 4 characters are not tried.
4. **By moment and camera** (`edited_folder::choose`): camera file numbers repeat (a new card, a second body), so when the JPG has a capture time (the editors keep EXIF) only RAWs taken within **2 s** of it (the RAW's camera time: its capture less any time-shift the user gave it) by the **same camera model** when both name one are kept. A JPG with no capture time matches only a name exactly one RAW in the library has.
5. **One RAW left:** it is added to `report.derived` and `inherit_derived` copies the keywords, rating, label and comment exactly as for ADR-069 (`MetadataService::inherit_from_raw`, `asset_derivations` `from-raw`, sidecar `keepsake:DerivedFrom`, "Keywords from A7405195.ARW" in the inspector). **None or several:** nothing is copied and the scan's problems say why ("2 RAW photos fit it equally"; "a RAW has its name but was taken at another moment or by another camera").

**Decisions.**
- **Only in the folders the user names.** Matching every stray JPG in the library by name would also tie camera JPGs and other people's photos with the same number to the user's RAWs. The folder is the user saying "these are my edits".
- **Name and moment, not name alone.** Sony numbers wrap at 9999 and restart on a new card; the capture time and camera tell two `A7405195.ARW` apart. When they cannot, Keepsake does not guess.
- **The longest name wins.** `A7405195-2.jpg` matches a RAW `A7405195-2.ARW` before `A7405195.ARW`.
- **Once, not kept in step**, as ADR-069: later keyword edits on the RAW are not copied again. *(Superseded by ADR-072.)*
- **Never modifies a RAW or a JPG** (CLAUDE.md rule a): catalog rows and sidecars only. No new dependency.
- **Fix (2026-12-10, after the owner's first try).** The owner's edits folder is inside `E:\Pictures`, already in the library, so **Add folder…** and **Match now** were refused ("already in the library") and matched nothing; the first JPG saved there then matched the 2,097 JPGs already in it at once, with one catalog query per JPG over 130,000 files: about 100 s before the new JPG took its keywords and the grid caught up. Now a folder inside a library folder is scanned in place, and the RAWs are looked up in an index built once.

**Not done.** Matching by picture content (a JPG with its EXIF stripped and a renamed file); names an editor puts **before** the camera's (`Edited_A7405195.jpg`).

**Tests.** Rust: `edited_folder` unit tests (4: the names tried, the moment and camera, a shifted RAW, two RAWs not guessed, no capture time, inside a folder), `settings` (edited folders kept once and saved), `edited_jpg_tests.rs` (2 more: a Topaz and a Camera Raw JPG in another folder take the RAW's keywords, not twice, nothing on disk changed; outside the folders nothing, two RAWs with the name nothing and the reason; and an edits folder inside a library folder found by `folder_in_library` and scanned in place, the JPG already there and a new Topaz one matched). Mocked Playwright `edited-folders.spec.ts` (add, Match now, Remove).

## ADR-072 — A RAW's later edits are passed on to the JPGs made from it

**Status**: Accepted (2026-12-10, product owner: "yes, keep the jpg in sync with later raw edits"). Supersedes "Once, not kept in step" in ADR-069 and ADR-071.

**Context.** ADR-069 and ADR-071 copy a RAW's keywords, rating, label and comment to an edited JPG once, when the JPG is matched. After that, a keyword the owner added to the RAW (an aircraft read, a person named, a route) did not reach the JPG, which is the photo they share.

**How it works.** `MetadataService` passes every edit of an asset on to the assets made from it (`asset_derivations` `from-raw` with this `source_id`; `Derivations::made_from`), inside the same catalog write:
1. Before the edit, the RAW's user keywords, rating, label and comment are noted (`metadata::Carry::start`); nothing is read when no JPG was made from it.
2. After it, each JPG gets the **same change**, not a copy (`pass_on`): the keywords added to the RAW are added; those taken off the RAW are taken off; the JPG's own keywords stay; a rating, label or comment the edit changed is set. Which AI gave a keyword added (ADR-039) comes along. The JPG's `metadata_ms` is bumped and its sidecar rewritten.
3. Both edit paths do it: one item (`edit`: keywords, faces' `People|` keywords, Tag with AI, keep an AI tag, rating, label, comment) and a selection (`edit_many`). Rebuilds from sidecars, the background AI analysis (the JPG has its own) and time shifts are not edits of keywords and are not passed on.
4. Each JPG is done in its own savepoint with its sidecar: one that fails (its sidecar cannot be written) is left as it was, with a warning in the log, and the RAW's edit stands.

**Decisions.**
- **The change, not the RAW's whole set.** A keyword the user added to the JPG alone stays, and one they took off the JPG is not put back by an unrelated edit of the RAW.
- **One way.** The JPG's own edits are never passed back to the RAW: the RAW is the source the owner tags.
- **Not on-device AI tags.** The JPG is analysed itself; its AI tags are its own.
- **No index on `source_id`.** Finding a RAW's JPGs reads `asset_derivations`, a few thousand rows; no schema change.
- **Never modifies a RAW or a JPG** (CLAUDE.md rule a): catalog rows and sidecars only. No new dependency.

**Not done.** Passing on to JPGs whose RAW link was lost by a rebuild from sidecars with the RAW gone (`source_id` empty); copying face regions.

**Tests.** Rust: `edited_jpg_tests::later_edits_of_the_raw_are_passed_on_to_its_jpg` (a keyword added and one taken off on the RAW reach the JPG, the JPG's own kept, one taken off the JPG not put back; rating, label and comment; a selection edit; the JPG's edits not passed back; its sidecar follows; no photo file changed). Existing batch edit, keyword edit, face, safety and source-safety tests pass.

## ADR-073 — Read aircraft on one photo finds its flight too

**Status**: Accepted (2026-12-10, product owner: "for any pictures that are 1-1-2023 and after when I do a read aircraft … we should also display the flight information for the one picture. An accept will add all the tags"; "I do not want this to be a batch operation").

**Context.** After a photo session the owner reads aircraft one photo at a time. Getting the route took a second step: accept the registration, then run Add route on the photo and accept again.

**How it works.**
1. **Only a read of one photo** (the photo menu, Ctrl+R, the viewer's Read aircraft, Read with AI): once it is read and a registration is ticked, the review window asks for that registration's flight (`aircraft_read_flight`). Reads of a folder, dates or several photos ask for none, so no credits go unexpectedly.
2. **Only when it can:** Find the route online is on and its source is set up (as Add route), and the photo was taken on or after 1 January 2023 in its own time zone (`route::flight_wanted`; OpenSky's history starts about then). Otherwise nothing is asked and nothing is shown.
3. **The registration offered, not yet accepted:** it is kept in `library_meta` (`aircraft.route_registration.<asset>`, `route::ask_for`) and Add route's job is queued for the photo. While it is there, `route::photo` uses it instead of the photo's registration keyword, so the lookup, its saved answers per aircraft and day, the choice of OpenSky or Flightradar24 and the review are Add route's own. The HTTP stays on the job queue.
4. **The review window** shows the flight under the marks: from → to, flight number, when the photo was taken in it, and its route keywords, ticked. Two flights as near: the owner picks one. Unticking the registration hides the flight; ticking another registration asks for that one's.
5. **Accept** sends the marks and the flight's keywords ticked together (`aircraft_accept`): the route keywords replace those the photo had (as Add route's Accept), and the photos of the same shot ticked get them too. Accept or Dismiss forgets the registration asked for and drops a question not yet sent.

**Decisions.**
- **No schema change:** one `library_meta` key per photo asked about, removed on Accept or Dismiss.
- **The cut-off is the photo's local date** (1 January 2023), as the owner said it; a photo with no capture time is not asked about.
- **The same shot gets the flight** when its photos are ticked, as they get the aircraft's keywords: a burst is one flight.
- **No new dependency.**

**Not done.** Asking for flights while reading a folder or dates (by choice); asking again from the review window (Add route's window has Ask again).

**Tests.** Rust: `aircraft_tests::one_photo_read_finds_the_flight_of_the_registration_offered` (no keyword yet: no registration; asked for: queued, the fake OpenSky asked with its transponder code, the flight found; forgotten: back to the keyword, nothing queued; the 2023 cut-off in local time). UI unit: the flight shown only for the registration ticked, its keywords left ticked of the one picked, its state line. Browser (mocked): a one-photo read shows the flight and Accept sends its keywords with the aircraft's (one unticked left out); two flights as near, the one picked; none with Find the route online off or for two photos.

## ADR-074 — Remove several on-device AI tags at once

**Status**: Accepted (2026-12-11, product owner: "if I have tags that are AI generated on device and they are wrong I do not have a way to do a multi select delete of the tag, have to do it one by 1").

**Context.** Each on-device AI tag in the inspector had its own ✕ for one item only. A wrong tag (a Dog on 40 photos of a runway) meant 40 clicks, and the inspector showed no AI tags at all with several items selected.

**How it works.**
1. **One item:** clicking a tag's name picks it (click again to unpick; **Pick all**, **Clear**). **Remove N AI tags** removes the picked ones in one edit. ✓ and ✕ per tag stay.
2. **Several items:** the inspector shows **AI tags** for the selection, each with how many items carry it ("Dog (12 of 40)"), most common first. Pick and **Remove … from all**, or ✕ one tag from all.
3. **One edit path:** `Change::RejectAiTags(paths)` in `MetadataService::edit_many`, called by `edit_reject_ai_tags` like the other batch edits (inline up to 50 items, else in the background with `edit://progress`). For each item it takes off only the AI tags it carries, adds them to its rejections (so re-tagging does not give them again, as with the single ✕) and rewrites its sidecar. Items that carry none are not touched.

**Decisions.**
- **Keywords stay:** only AI tags go; a keyword of the same name is the user's.
- **No undo, no confirm:** the same as the single ✕; the tags can be added back as keywords.
- **No schema change, no new dependency.**

**Tests.** Rust: `ai_tests::ai_tags_are_removed_from_many_items_at_once` (summary counts; only carriers changed and rejected; keyword kept; not given again by re-tagging; originals unchanged). Browser (mocked): pick all on one item and remove; on six items, pick two tags and remove from all, then ✕ one more.


## ADR-075 — Flight matching: export the aviation photos, import the matches

**Status**: Accepted (2026-12-13, product owner: two features "to support a one-time (but repeatable) batch job that identifies the flight behind each of my aviation photos. An external process will match photos against historical flight data (OpenSky flight lists, 2019–2022 initially) and send results back"). Plan approved as proposed ("Approve as proposed"), with the recommended answers to its seven questions: undated aviation photos exported with a blank time; edited JPGs that took their RAW's metadata left out; confirmed matches give route keywords (not caption text) on request; a matched registration becomes a keyword only by a button, and only on a photo with none; fin from an accepted Read aircraft only; CSV read by Keepsake's own code (no new dependency); Sony's InternalSerialNumber when the EXIF serial is missing.

**Context.** Add route (ADR-044/050) finds flights from 2023 on. For older photos the owner matches them outside Keepsake against OpenSky's flight lists, which needs each photo's capture time exactly as the camera's clock read it, and the camera body (bodies of one model drift differently). The catalog cannot give that back: it keeps a UTC instant with an offset that may be borrowed from a nearby photo (`capture_confidence = medium`) and any user time shift.

**How it works.**
1. **Export** (Tools → Flight matching → Export, or `keepsake flights export`; `flights::export`). Photos (not videos) whose catalog date is on or after 2010-01-01, or that have none; edited JPGs in `asset_derivations` are left out. With **Only aviation photos** (on by default) the aircraft report's rule applies (`aircraft_tag_ids_sql`: the Airplane tag or one below it, or an `Aircraft|…|…` keyword). For each photo ExifTool reads, from the original on its drive (`verify::mount_of`), DateTimeOriginal, SubSecTimeOriginal, OffsetTimeOriginal, Make, Model, SerialNumber (EXIF BodySerialNumber; else Sony's InternalSerialNumber), LensModel, FocalLength and GPS; the RAW companion fills what the JPEG lacks (the time and its sub-seconds and offset come from one file). `capture_datetime_raw` is DateTimeOriginal with only `:` → `-` in the date; nothing is converted. On an unplugged drive the catalog's values are used: the camera's clock rebuilt as instant − shift + offset, `metadata_source = catalog`. Runs on a thread of its own (the UI polls `flight_export_status`); written to `<name>.csv.part`, then renamed.
2. **Columns**: the 19 asked for, in that order, then `metadata_source` (`exif` / `catalog`) and `capture_source_note` (why a time is blank or from the catalog). `registration`, `airline_tag`, `aircraft_type_tag`: the user's own `Aircraft|Registration|…`, `…|Airline|…`, `…|Type|…` keywords (registrations uppercase; several joined with `|`). `keywords`: every user keyword written `A/B/C` (digiKam's form, since `|` separates them), joined with `|`. `fin_or_fleet_number`: the one sure fin (`fins::sure_fin`) of an accepted Read aircraft. `caption`: the comment. AI suggestions are not keywords and are left out. RFC 4180, UTF-8 without BOM, CRLF; values are written as they are (no `'` before a leading `-`, unlike the reports' CSV). Summary: rows, with a registration, missing a capture time, from the catalog, first and last day, rows by camera (`SONY ILCE-7M3 #serial`).
3. **Import** (`flights::import`). Columns found by header name (any order, extra ones ignored; `photo_id` and `match_status` required). A row is refused (and listed) for a bad id, a repeated id (the first is kept), a status not `confirmed | likely | candidate | none`, an event not `arrival | departure | overflight`, a time that is not ISO 8601, a confidence outside 0–1 or an offset that is not a number. A `candidates_json` that is not a JSON array of objects is left out with a warning. **Dry run** (`preview`): counts by status, new / changed / unchanged, conflicts, photo_ids not in this library, problems; nothing written. **Import** (`apply`): only the file previewed (its BLAKE3), then `Catalog::snapshot_to` → `<library>/backups/catalog-before-flight-import-<UTC time>.db`, then one transaction.
4. **Storage** (schema v26): `flight_matches`, one row per photo: the imported fields, its row hash, the conflict, the review (`pending | accepted | rejected`), the accepted candidate and the `confirmed_*` flight, whether route keywords were added; `flight_match_imports` logs each import. **Never** the user's keywords, comment or sidecar.
5. **Conflicts**: a matched registration none of the photo's registration keywords is (compared on letters and digits), or a matched flight none of its `Aircraft|Flight|…` keywords is. Kept for review, with both sides named.
6. **Importing again** replaces the match of each photo in the file only. The same row (same hash) keeps its review, its conflict checked again; a changed row is reviewed again. A `confirmed` row without conflict is accepted as it is; the rest wait.
7. **Review** (`flights::review`): filter by status, decision and conflicts; accept the row's flight or one candidate (it becomes the confirmed flight; the conflict is checked against it), reject all, or review again. **Add route keywords to accepted** gives `Aircraft|Flight|…`, `…|From|…`, `…|To|…` (and countries) exactly as Add route does (`route::keywords`): the Flickr description and Report → Flights use them. A photo with route keywords of another flight is left as it is. **Add registration keyword** only where the photo has none. **Show its day** (as in ADR-062) shows the photo's day in the date tree with it selected; **← Back to flight matching** (or Ctrl+D) returns to the review as left, that match highlighted.

**Update (2026-12-14, product owner): replace on accept, plain words, the photo beside the list.** "if there is a mismatch and it was accepted then the old tags should be removed and replaced by the new ones." This reverses, for this one case, the rule that a match never replaces the user's registration: accepting a flight that disagrees with the photo's keywords now asks first, listing exactly which keywords go and which come (**Accept and replace**, **Accept, keep my keywords**, **Cancel**). Replaced: every `Aircraft|Registration|…` keyword when the flight's registration is none of them; the route keywords (Flight, From, To, countries) when its flight number is none of the user's, given back as Add route writes them. Nothing else (airline, type, caption, other keywords) is touched, and the original file never (`review::{replacement, replacement_for, accept_replacing}`, command `flight_match_replacement`, `flight_match_accept` with `replace`). The review also says where a flight agrees (✓) and differs (⚠) with the photo's keywords (`FlightMatchDto.yourRegistrations` / `yourFlights`, from `review::list`), uses plain words for statuses and decisions, and shows the photo of the match in focus beside the list. The conflict text is now "you tagged registration C-GKKN, the match says C-GKKM".

**Update (2026-12-14, product owner): accepting writes the keywords.** "when I accept a match I expect that the tags will be updated." This reverses answer 4 of the approved plan (a matched registration only by a button): Accept now adds the flight's registration where the photo has none and its route keywords where it has none (`review::plan`, `accept_with_keywords`), and with the confirm box replaces those it disagrees with. A keyword of the user's is never replaced without that confirm. The review also has a year › month › day tree of the matches shown.

**Update (2026-12-14): the notes column is read.** The matching process says in `notes` when its own row is not the photographed movement. "On the ground at <airport>: arrived/departed <time> as <callsign>" means the file found no movement at the photo's time, only the plane's flight before or after it; the photo is most likely the flight in between, which the data does not have (the owner: A6-EUT was a departure to DXB after the 14:09Z arrival; C-GWSB an arrival before its 19:51Z departure). The row is shown as "not this flight", with how long before or after the photo it was, and accepting writes the registration only (no Flight/From/To). "... photos may be from elsewhere" (or "don't fit a Toronto timeline") keeps a confirmed row from being accepted at import. "OpenSky origin/destination 'X' looks like a mis-assigned small field" leaves that airport out of the keywords. Other notes are shown as they are.

**Update (2026-12-14): groups.** The review groups photos of the same local day whose match is identical (status, flight, candidates, notes, confidence, decision; not the photo's own keywords) and decides them at once; each photo is accepted on its own (`accept_with_keywords`), so keywords stay per photo. Grouping can be turned off.

**Update (2026-12-14): the keywords are shown before Accept writes them**, for one photo or a group, and can be changed: removals unticked, additions dropped, changed or added (`Aircraft|<kind>|<value>` or any keyword). What is accepted is written as settled on (`accept_many_with`): per photo, only the removals it has and the additions it lacks.

**`candidates_json` format** (for the matching process): a JSON array of objects with the row's own column names: `registration`, `flight_number`, `callsign`, `airline`, `aircraft_type`, `origin_icao`, `destination_icao`, `event`, `event_time_utc`, `confidence` (0–1). Other keys are ignored.

**Decisions.**
- No capture time is changed anywhere; the camera's clock correction is the matching process's, kept per match (`camera_offset_applied_minutes`).
- Matches are in the catalog only, not in sidecars: a catalog rebuild loses them until the file is imported again (the route keywords added are the user's, in the sidecars).
- **No new dependency**: CSV is read and written by `flights::csv`.

**Tests.** Rust `flight_match_tests.rs` (8, recorded ExifTool answers incl. a Sony ARW and an ILCE-6000 JPEG): capture time as the camera wrote it, RAW fills the JPEG, aviation filter, 2009 left out, undated last, originals unchanged; an unplugged drive; CSV round trip and summary; dry run writes nothing; backup first and the user's keyword and comment unchanged, another file refused; importing again (same file keeps the review, an updated file replaces only its photos); accept / reject / reopen; route and registration keywords never replace the user's. One ignored test reads a real ARW from `KEEPSAKE_CORPUS` with ExifTool. Unit tests in `flights::csv`, `exif`, `import`, `review` (21). Vitest `flightMatching.test.ts` (4); Playwright mocked `flight-matching.spec.ts` (2) and the screen in `a11y.spec.ts`.

## ADR-076 — Edit suggestions and Send to Camera Raw for up to 10 photos at once

**Status**: Accepted (2026-12-19, product owner: "when doing edit in camera raw for pictures I would like to get the edit suggestions functionality for up to 10 pictures at a time and then select all those edit suggestions and send to Cameraraw and get the applied there").

**Context.** Edit suggestions (ADR-042) and Send to Camera Raw (ADR-070) worked on one photo. Every JPEG, HEIC or TIFF shared the one preset **Keepsake suggestion**, replaced each time, so a second photo's values overwrote the first's.

**How it works.**
1. **Up to 10.** Right-click a selection of 2 to 10 items → **Edit suggestions…**. Videos are left out (command `edit_suggestions_photos`, which resolves the selection in the order shown). More than 10 selected: the entry is greyed out and says "Edit suggestions take up to 10 photos at a time: select fewer" (`camera_raw::MAX_PHOTOS`, `MAX_EDIT_PHOTOS` in the UI). One photo works as before.
2. **The window** has a tab per photo (its name, a spinner while it is measured or asked about, ✓n for the ticks). Every photo is measured when the window opens; kept suggestions come back at once. **Ask \<AI\>** asks about the photo shown; **Ask \<AI\> for all n** asks about each photo not already being asked (one question, and its cost, per photo). Open in and Measure again are for the photo shown.
3. **Tick all / Untick all** ticks every suggestion with Camera Raw values, Keepsake's and the AI's, on every photo; single ticks still work.
4. **Send n to Camera Raw** (command `edit_suggestions_camera_raw_many`; `camera_raw::send_many`) sends each photo's own ticked sliders (merged as in ADR-070: the bigger move wins), never one photo's values to another:
   - a **RAW** gets its `<stem>.xmp` exactly as in ADR-070;
   - every other photo (and a RAW whose `<stem>.xmp` is someone else's or cannot be written) gets **its own preset, Keepsake › Keepsake - <file name>** (`Keepsake - DSC00011.JPG`; `(2)` after a name already used in the batch), with a UUID derived from its name so sending it again replaces it in Camera Raw;
   - the presets of the previous batch (`Keepsake - *.xmp` in the Keepsake group, which only Keepsake writes) are removed first, so the group holds the latest batch. **Keepsake suggestion** and any other preset there are left alone;
   - a photo whose drive is unplugged is listed as not sent; the others are sent.
   Then Photoshop is launched **once with every file** (`external::open_many`; `Photoshop.exe a.ARW b.ARW`, `open -a … a b` on macOS), as selecting several in Bridge does, so the RAWs open together in one Camera Raw window with its filmstrip, each with its own settings, not one window after another. (The first version launched Photoshop once per file: the owner saw the photos open one at a time.) A photo whose type has no Photoshop in Open in is not opened, and the line says where to add it.
5. A batch of one is sent exactly as ADR-070 sends one photo (the shared preset).

**Decisions.**
- **A preset per photo, not one for all**: the values differ per photo, and a preset is the only place Camera Raw reads a JPEG's settings without Keepsake writing into the file (CLAUDE.md rule a).
- **Old batch presets are deleted**, Keepsake's own files in Adobe's folder, so the list does not grow with every send. No photo, sidecar or user preset is ever deleted.
- **Ten**, as asked: it also bounds the AI cost of Ask for all and the windows Photoshop opens.
- **No new dependency.** The preset UUID uses BLAKE3, already a dependency.

**Tests.** Rust `camera_raw_tests.rs` (4 new: a batch gives each RAW its sidecar and each other photo its own preset, names repeated across folders kept apart, originals untouched, the summary line; a new batch replaces the last batch's presets and keeps the shared one and a user's own; a batch of one is sent as one photo; preset file names are safe). Vitest `editAdvice.test.ts` (3 new: which suggestions Tick all ticks, all ticked, each photo's picks in order). Playwright mocked `edit-advice.spec.ts` (2 new: several photos with tabs, Tick all, untick one, one send with each photo's values; more than 10 greys the entry out).

## ADR-077 — The face video: a person's best photo of each day, lined up, as a video

**Status**: Accepted (2026-12-20, product owner: "a new functionality that looks at the identified faces, uses some kind of AI preferably on the local machine, picks a picture of the identified face from everyday it has had a picture, determine which is the best picture to use for the day, better to have a picture with that one face not multiple faces, then put it in order from oldest to newest and generate a video that shows how the person has changed. I want the ability to pick the face, then edit the pictures to be included (add or remove) then generate the video. for the time being it would be with no soundtrack, but in the future I want to be able to add one"; then the four choices below; then "Build it").

**Context.** Faces are found, described and named on this computer (ADR-040): each face has a box, 5 landmarks (eyes, nose, mouth corners) and a detector score, and the user confirms who it is. Capture days are known (`capture_local_date`). FFmpeg encodes H.264 on the graphics card where it can (ADR-021).

**How it works.**
1. **Pick the person.** Right-click a person in the sidebar's **By face** tree → **Make a face video…**, or **Face video…** on their row in Tools → Report → Faces. The window can switch to another person with confirmed faces.
2. **Their photos.** Only their **confirmed** faces, in photos (not videos) (`Faces::person_photos`).
   **Photos with no date** (owner: "if there are photos for a face with no date, can you make a judgment and order those photos? keeping in mind that these photos are older than the first dated photo", then "and include them in the video") are each a "day" of their own (`undated-<photo id>`), **before the first dated day**, included by default. **Dated days in the user's order** (owner: "I want to be able also to change the order of the dated photos by drag and drop"): a dated day's tile is dragged to another place among the dated days (before or after a tile by which half); the whole order is saved (`Picks::day_order`, empty for date order) and the video follows it. A day not in the saved order (photographed since) goes in just after the last earlier day in it. **Back to date order** clears it. A dated day can't go in the film strip. **Photos with no date in between the dated days** (owner, 2026-12-23: "when making the video I should be able to insert the no date photos in between the dated photos"): dragged there from the panel or the strip, such a photo is in `Picks::day_order` by its `undated-<photo id>` key (`Day::between`). It is in the video when the dated day before it is inside From and To, is used even where the person is not the primary face, and stays after that day on Back to date order. Versions up to 0.16.6 skip these keys. A drag held at the top or bottom edge of the days scrolls them.

**The film strip** (owner: "you do not seem to understand what I am trying to do, for the nodate photos, I want a separate panel for those where I drag one by one in to a plain panel in the order I want. Make the screen bigger, give me like a film strip and I drag pics and put them in the order I want"): the window is nearly the whole screen; the photos with no date are in a panel of their own, and **only those the user drags into the film strip beside it go in the video**, in the strip's order (oldest first), before the first dated day (`Day::placed`; `Picks::undated_order` is the strip). The strip is empty to start. A photo is dragged from the panel to a place in the strip (before or after a frame by which half, or last on the strip's empty part), moved within the strip, and dragged back to the panel or taken out with its ×; a click opens it (its copies; **Add it to the end of the film strip** / **Take it out** for the keyboard). Earlier / Later and Leave this photo out are gone. Keepsake does not guess their order (see "Not guessing the order" below). **Copies of one picture show once** (owner: "for the no dates photos, I do not want you to put an order, but rather allow me to drag the pictures to an order, also I would like you to eliminates duplicates, just show me one"): two photos with no date are copies when their difference hashes are `dhash::NEAR` bits apart or closer (copies, resized or re-saved; from the AI analysis, else made from the thumbnail), or when both were analysed and their image embeddings reach the duplicate finder's `COSINE_SAME` (cropped or edited copies) (`face_video::same_picture`, `copies`). The copies are one tile keyed by the copy first by file name; the best copy shows, the others are its alternatives in the day's detail ("N copies of this photo, shown once"), and a saved order or choice naming any copy still applies. Dated days need no such step: one photo is shown per day anyway. **Earlier** / **Later**, or **dragging its tile** onto another photo with no date (owner: "the moving of pictures around the grid should be made easier by draging and dropping"; dropped on the left half it goes before, on the right half after; dated days are placed by their date, so they neither drag nor take a drop; drawn with mouse events and a label that follows the pointer, as the drag to tag, because the app's file drop takes over the browser's drag and drop on Windows: the first version used it and did nothing in the app; Esc drops nothing), move a photo among the undated, and the user's order is saved (`Picks::undated_order`; new undated photos keep their guessed place, `apply_saved`). A **From** date leaves out every photo with no date (they are older than any date); **Leave this photo out** works as for a day. 
   **Not guessing the order.** Two guesses were built and tried on the owner's photos, and both were dropped. (1) A chain of the faces' descriptions (SFace) back from the person's 5 earliest dated days, oldest first: "the no date photos do not seem to be in any specific order...we want the younger face first...". (2) An age model, tinylens `age-classifier-base` (Apache-2.0; FairFace CC BY 4.0, Open Images CC BY), approved after a licence check that ruled out MiVOLO v2 (CC BY-NC 4.0 upstream), InsightFace genderage (non-commercial), UTKFace-trained models and Intel's (adults only). It sorted them by estimated age, youngest first. The owner: "the nodate photos need a way that me as the user I will drag and drop them to order rather than you sugget the order cuase the model does not seem to work". So the photos with no date start in file-name order and the owner drags them, and **the age model was removed**: its code, its pin, its download, its setup-script entry, its credit in the notices and its row in the licence audit. It is no longer a dependency.
3. **The best of each day** (`face_video::score`), from what is already stored plus the thumbnail; no new model:
   - **alone in the picture** weighs most (3 of 8): another face at least 40 % as wide (not "not a face") is company; much smaller faces are far off in the background and do not count;
   - **facing the camera** (1.5): the nose half-way between the eyes;
   - **upright** (0.5): the eyes level;
   - **big** (1): the face's width in the thumbnail, full at 160 px;
   - **sure** (0.5): the detector's score;
   - **sharp** (1) and **well lit** (0.5): from the face straightened out of the thumbnail (variance of the Laplacian; brightness away from mid-grey). Read only for days with a choice, and only for each such day's 3 best by the other parts; kept in memory while the app runs.
   So a photo of the person alone wins unless it is much worse in every other way, as asked.
4. **The window** shows one tile per day, oldest first, with the chosen photo's face. Click a day: its photos, best first (alone or with others, and the score); **Use** another photo, **Use the best**, **Leave this day out** / **Put this day back**. **From** / **To** limit the dates; a slider sets the time per day (0.05–2 s, default 1 s); the summary says how many days and how long the video is.
5. **Picks are saved per person** (`face_video::Picks`) in the library's `recipes/face-videos/<name>-<hash>.json`: only the user's changes (days left out, photos chosen, dates, time per day), so new photos of the person appear by themselves and a rebuild keeps them. A chosen photo no longer the person's falls back to the best. A `music` field is kept for the soundtrack to come, unused.
6. **Make video** asks where to save (suggesting `<Name> 2014–2026.mp4`) and makes it in the background with progress and **Stop** (`face_video::render::make`):
   - each day's photo is read (its 2560 px preview when the face is big enough in it, else the full-size picture), turned, scaled and cropped so the 5 landmarks land on the template's places in a **1080 × 1080** frame: the eyes 18 % of the width apart, centred, 42 % down. A big picture is made smaller with a good filter first; outside the picture is black;
   - **30 frames a second**; each day holds for its time, the first 35 % of it **blending** in from the day before;
   - raw frames go to FFmpeg's standard input (the graphics card's H.264 encoder where it works, as for proxies), one keyframe a second, `+faststart`, **no sound**, into `<name>.mp4.part`, renamed to the chosen name when complete; stopped or failed, the part file is deleted;
   - a photo that cannot be read is left out and counted.
7. Nothing is sent anywhere; originals are never changed; the video is a new file and is not added to the library.

**Decisions.**
- **On this computer, no new model or dependency**: the face finder's landmarks and score, and a little image arithmetic, do the picking. A model for open eyes or a smile would be a new dependency (to approve) and can be added later; the score is a weighted sum, so a part can be added without changing the rest.
- **Face lined up, square 1080, a time per day adjustable, quick blend**: the owner's four choices (the recommended ones). The default was 0.2 s a day; after trying it the owner found it too fast ("slower"), so it is **1 s**. A person's time is saved only once the slider is moved off the default (`Picks::seconds_per_day` is `None` until then), so a later default reaches everyone else. Black, not a blurred fill, outside the picture: simplest, and rare with the face at this size.
- **Confirmed faces only**: a suggested face may be someone else.
- **Choosing and making run on threads of their own**, one at a time, as the flight export does (ADR-075), not on the per-photo job queue: one job, not one per photo, and the UI polls its progress.

**Tests.** Rust unit tests in `face_video` (pose, the weights: alone wins unless much worse, sharpness and light, the time per day) and `face_video::render` (where the eyes land, a tilted face in a big photo lined up, the blend between days and a skipped day, the length, FFmpeg's arguments). `face_video::apply_saved` (the user's order in the places they hold) and `same_picture` (near hashes; embeddings for cropped copies; nothing to go by). `face_video_tests::copies_of_a_photo_with_no_date_show_once` (two copies one tile, keyed by the first by name, another copy chosen, the order saved by either copy). `face_video_tests.rs`: the best photo of each day with alone first and an undated photo first, thumbnails read only where a day has a choice; three undated photos by file name, the user's order kept with the others in place, left out, and all left out by a From date; picks saved, found whatever the name's case, applied (removed, chosen, range) and a stale choice falling back, originals untouched; a real 3-day video (when FFmpeg is in `vendor/`): 1080 × 1080, 18 frames, no sound, no part file left, and a stopped one leaving nothing. App: file names made safe. Vitest `faceVideo.test.ts` (moving an undated photo, labels); Playwright mocked `face-video.spec.ts` (from By face: days, leave one out, time per day, kept on reopening, make; from the Face report: dates limit the days; photos with no date first, Earlier / Later, kept, left out, and by a From date).

---

## ADR-078 — The primary face: who a photo is mostly of

**Status**: Accepted (2026-12-23, product owner: "can we add a feature to classify a face in a picture as primary or secondary?", then "One per photo").

**Context.** Every face has a box, 5 landmarks and a name or none (ADR-040). By face lists every photo a person is in, however small they are in it.

**First plan, dropped before building.** Primary: the biggest face and every other face close to it in size; secondary: those much smaller. Counted on the owner's library (59,725 faces in 29,802 photos), about 1 % of the faces were secondary: people photographed together have faces of about one size.

**Decision.** At most **one primary face a photo**; every other face is secondary (`ai::faces::primary`).
- **Prominence**: the face's height in the picture, up to 35 % less towards the edges and up to 20 % less when turned away. Sharpness is not used: it would mean reading a thumbnail for every photo.
- The most prominent face is primary when it is at least **1.2 times** as prominent as the next. Otherwise the photo is too close to call and **nobody** is primary, as in a posed group. A face alone in its photo is primary. "Not a face" is left out; faces with no name count.
- On the owner's library, of the 12,913 photos with two or more faces, 4,182 (32 %) have a primary face at 1.2; 57 % would at 1.1 and 20 % at 1.3. These are counts, not a check of whether the choice is right; the owner then tried it on their own photos and said it looks right (2026-12-23).
- **The user's choice wins**: in the viewer, a face's menu has **Make primary**, **Make secondary** (nobody is primary) and **Choose the primary face automatically**.
- **Worked out when asked, never stored**, so a new rule applies to every photo at once.
- **Choices are in `recipes/primary-faces.json`**, not the catalog: no schema change (still v26), so older versions open the library, and a rebuild or a backup keeps them. A choice is kept by photo id and the face's box, as a face's id changes when its photo is searched again. Delete all face data deletes the file.
- **Used in**: the viewer (★ on the primary face) and By face (right-click a person → **Show where they are the primary face**), a search over the photo ids worked out from that person's photos (`SearchQuery::only`).
- **The face video** uses only the photos in which the person is the primary face, by default (amended 2026-12-23, owner: "give me the option to only show where they are the primary face or all, default generate video with primary face"). **All photos** takes the rest too; the choice is kept with the person's other picks (`Picks::all_photos`). A photo chosen for its day by hand, or put in the film strip, stays either way. The window says how many days have no such photo.

**Tests.** `ai::faces::primary` (alone, bigger, too close, middle over edge, turned away, not a face, the user's choice), `face_store_tests::a_persons_photos_are_told_apart_by_the_primary_face`, `people.spec.ts` (Playwright).

## ADR-079 — "Don't know them": strangers off the faces with no name

**Status**: Accepted (2026-12-23, product owner: "add the Don't know them button").

**Context.** The Face report (ADR-068) lists every face with no name. Strangers could only be taken off it with **Not a face**, which is not true of them: they then no longer counted as faces of their photo for the primary face (ADR-078) and the face video (ADR-077).

**Decision.** **Don't know them** beside Name and Not a face in the report (2 seconds to undo, as those), and in the menu of a face with no confirmed name in the viewer.
- **In the catalog such a face is `hidden`**, as "not a face" is: not listed, grouped, counted, suggested or found again, with no change to any of those queries. **Which hidden faces are people** is in the library's `recipes/strangers.json`, by photo id and the face's box. No schema change (still v26): older versions open the library and simply show them as hidden.
- **They are still faces of their photo**: the viewer draws them (grey, dotted), the primary face weighs them, and the face video counts them as someone beside the person.
- **Taken back** in the viewer: the face's menu → **Put back with the faces with no name**.
- The file is written before the faces are hidden: if hiding fails, a face is still listed, not lost as "not a face". If the file is lost, they are "not a face". A rebuilt catalog finds them again as faces with no name.
- Delete all face data deletes the file.

**Tests.** `face_store_tests::people_the_user_does_not_know_leave_the_list_and_can_come_back`, `face-report.spec.ts`, `people.spec.ts` (Playwright).

## ADR-080 — Pictures of pictures, and when the original was taken

**Status**: Accepted (2026-12-23, product owner: "There are some pictures of pictures, can we identify those? and I want to add a date that tell me the actual date of the picture", "add this as a new report option").

**Context.** Scans and photographed prints have the date of the scan or none, not the original's. 95 % or more of the owner's photos already have a stored image embedding (ADR-035).

**Decision.** A report, **Pictures of pictures**, offers likely ones; the user confirms or dismisses them and may date the original (`ai::prints`).
- **Scanners** are known by the camera name: COACH (a chip in film and photo scanners) or a name with "scan". They are offered whatever they look like.
- **Other photos** are scored by their stored embedding against 16 phrases for prints, frames and album pages and 16 for ordinary photos (`prints.tsv`, vectors made once by `scripts/make-label-vectors.py`). One is offered when a print phrase is at least 1 % likely and beats every ordinary one. SigLIP's probabilities are low for such phrases; the user decides, so the cut-off favours finding more.
- On the owner's library (124,190 analysed photos) that offers 115 photos not from a scanner, and 2,045 scans. These are counts, not a check of how many are right or missed. The inspector marks a missed one by hand.
- **The date is a year, a month or a day**, as typed, since often only the year is known. Not after today.
- **Kept in `recipes/pictures-of-pictures.json`**, by photo id: no schema change (still v26). The photo, its sidecar and its capture date are not changed, so the calendar and the face video still go by the photo's own date.
- No new dependency; the model file is only needed to remake the vectors.

**Tests.** `ai::prints` (dates, scanner names, the vectors), `prints_tests.rs`, `prints.spec.ts` (Playwright).

## ADR-081 — Photos with no date, sorted by who and how old

**Status**: Accepted (2026-12-23, product owner: "could I use AI to somehow sort the pictures with no date? so they are in clusters or groups based on what or who is in them?", then "most of the ones with people have a name already..you can sort them by primary face then by another attribute like which face AI thinks in younger or older").

**Context.** The owner's library has 2,394 photos with no date, 2,021 of them scans. 1,408 have a face, and every face in them is named. An age model was tried for the face video and removed (ADR-077): the exact order it gave was not good enough.

**Measured first** (read-only, on 616 dated faces of 22 people, 8 years or more apart per person): how often the later of two photos of a person is said to be older.
- The removed age model: 72 % when 3 years or more apart, 75 % when 8 or more.
- The image model Keepsake already has (SigLIP 2), given the face and phrases for 12 ages: 73 % and 76 %. No better, but nothing to add.
- In 6 broad bands, of two photos in different bands the later is in the later band 76 % of the time. People who grew up in those years do best, adults worst.
- A direction learned from the dated faces scored 78 % and 86 %, but it may have learned how cameras changed over those years rather than age, which would mean nothing for scans. Not used.

**Decision.** A report, **No date** (`ai::undated`, `ai::faces::age`).
- **By primary face** (ADR-078), then **by age band**, youngest first. Bands and not years, as the measurement allows no more. Inside a band the photos are in the order of the estimate.
- **The user corrects it**: ticked photos are put in another band, which stays; or dated, which puts them first, by date. The date is the one of ADR-080, now also for photos that are not pictures of pictures.
- **Photos of named people with no primary face** are together by who is in them. **The rest** are in groups that look alike (k-means on the stored embeddings, always the same for the same photos), named after the built-in tag nearest the group's average; groups with the same name are put together.
- **Editing** (owner: "I want to be able to edit tags/names/...."): beside the opened photo, and for the ticked ones together, through the same commands as the inspector and the Faces report. The report is sorted again on coming back, not while editing. A name is saved with Enter or Save, never by leaving the box.
- **Ages are looked at once**, when the report is opened, from the thumbnail, on this computer, in the background with Stop.
- **Kept in `recipes/face-ages.json`**, by photo and face box: no schema change (still v26). Delete all face data deletes it.
- The face video does not use the ages: there the user sets the order (ADR-077).
- No new dependency and no new model file.

**Tests.** `ai::faces::age`, `ai::undated` (unit), `undated_tests.rs`, `undated.spec.ts` (Playwright).

## ADR-082 — A person's video by year, and smooth videos of bursts

**Status**: Accepted (2026-12-24, product owner: "want to change the video generation to give users options. The first option is a picture per year per person ... Second is pictures over a year ... when we have a burst : 1- identify the burst, 2- generate a video of the whole sequence to be smooth enough to actually transform the burst into smooth running video. here there should not be any crop of pictures"; and "the two features should not impact each other", of bursts and duplicates).

**Decision: the person's video** (`face_video::plan`) has a choice, **Pictures**: one a day (as before, the default), one a year, or every day of one year.
- **One a year** takes the best photo from the same time of year: a month and its two neighbours, by itself the month that the most years have, or one the user picks. A year with none there gives its best photo. The score is the one of ADR-077, and quality is now read for the best 3 of each month as well as of each day.
- **Dates the user typed** (ADR-080, ADR-081) win over the capture date in the two new videos. A year alone is enough. Photos with neither are counted and not used. The video of a photo a day is unchanged: there photos with no date are placed by hand.
  **Amended 2026-12-25** (owner: "THE photos with no date, should be sorted when displayed for making a video with the date I have entered and that date should be visible and displayed"): in the video of a photo a day, the panel of photos with no date goes by the typed date, oldest first, those with none last, and each shows its date wherever it is. The film strip and the dated days stay in the order the user gave them.
- The choices are saved with the person's other picks; files saved before read as one a day.

**Decision: bursts** (`bursts`).
- **Found by capture time each time the screen opens**: one camera, at most 1 second between photos, at least 5 photos and 2 a second. The runs flagged on import (`sequences`) missed about three quarters of the longer bursts of the owner's library. No schema change (still v26).
- **A shot kept as RAW and JPEG, or copied, counts once**, and the RAW is used, as its JPEG may be cropped.
- **Aircraft** when half the photos or more had an aircraft read, else **people** when a third or more have a face, else other.
- **The pictures in between are made here** (`bursts::motion`): the movement between two photos is found on small grey copies, from coarse to fine, and both photos are moved to the moment in between and mixed. What only one photo shows is taken from it. Measured on 148 real pairs, read-only, against plain fading: the double image left fell from a median error of 18.7 to 6.6 (aircraft) and 23.1 to 8.7 (people), and was worse in none.
- FFmpeg's `minterpolate` was not used, and an AI model for this would be a new dependency: neither was needed.
- **Whole photos**: the video has the shape of the first photo, long side up to 1,920; a photo of another shape gets bars. Nothing is cropped.
- **Photos are spaced evenly**, since most cameras record whole seconds only. A photo left out leaves its time as it was.

**Bursts and duplicates are apart.** Finding a burst does not look at duplicate choices, so photos marked "not kept" or hidden are in it, and neither the screen nor the video writes a choice. **Hide duplicates** (before: Hide not kept) is in the toolbar and on the Duplicates screen, and only filters what the library shows.

No new dependency.

**Tests.** `bursts` and `bursts::motion` (unit), `burst_tests.rs` (`duplicates_and_bursts_do_not_change_one_another`, whole and uncropped video), `face_video_tests.rs`, `bursts.spec.ts` and `face-video.spec.ts` (Playwright).

## ADR-083 — Duplicates: the same moment, every photo like every other, and the user decides

**Status**: Accepted (2026-12-25, product owner: "it is identifying all those pictures as duplicates though they definitely are not", of aircraft photos over half an hour; "allow me to decide after you recommend what are duplicates, i should be able to keep multiple not just one"; "add a slider like the planes to say determine duplicates with in 10 seconds"). Replaces the grouping rule of ADR-035.

**Context.** Two photos of a day were linked at a cosine of 0.93 whatever the time between them, or when their difference hashes were close, and links were chained. Photos of aircraft against the sky are all much alike to the model. Measured on the owner's library (read-only): the 71 RAW photos of 21 December 2026 made 2 groups, one over 26 minutes; 320 of 323 of 21 December 2019 made one. Among pairs whose registrations are known, more than 2 minutes apart, 227,062 of different aircraft reached 0.93; under a second apart, none.

**Decision** (`ai::duplicates`).
- **Same shot**: taken within 3 seconds and a cosine of at least 0.98. Two photos with different registration keywords never are. The difference hash no longer links photos: a plain sky gives nearly the same hash for anything.
- **No chains**: each photo of a group is the same shot as every other.
- **A slider, Taken within, 1 to 60 seconds**, remembered on the computer. The bar for likeness stays.
- **Keepsake suggests, the user decides**: photos are ticked to keep, one or more, and saved with a button. Clicking a photo only shows it; before, it also marked all the others not kept.
- **Marks left over**: a photo "not kept" with no kept photo like it within 60 seconds (as from the old groups) is pointed out on its day, with a button that takes the marks off. They are not taken off unasked, as they are the user's.
- With this rule: 21 December 2026 has no groups at 3 seconds and 2 pairs at 10; 12 September 2026 has 3 pairs of 109 photos; the library has about 10,900 groups, at 60 seconds about 12,300.
- The bar is strict on purpose, so some near-identical shots are not offered: of pairs of one aircraft under a second apart, about half reach it.
- "Copies of one picture" in the face video and "the same shot" in Read aircraft keep their own bars (0.93 and 0.88). No schema change.

**Tests.** `ai::duplicates` (unit), `ai_tests.rs`, `duplicates.test.ts`, `ai.spec.ts` (Playwright).

## ADR-084 — Burst videos: one press is one photo, and the subject is held steady

**Status**: Accepted (2026-12-25, product owner: "the video I just generated does not seem smooth at all"). Adds to ADR-082.

**Context**, measured on the owner's video and photos (read-only, numbers only).
- The video was of A7402874 to A7402888: 15 files, but DRO bracketing saves each press of the shutter as three files with the same time to the thousandth. It was 5 photos about a second apart, taken for a burst of 4.4 a second: the picture stood still for 14 frames, then changed in 7. 5 of the 576 bursts found were like this.
- In real bursts the pictures in between fit, but the plane jumps in the frame by up to 17% of its width from one photo to the next, back and forth, as the camera follows it by hand. The video showed each jump.

**Decision.**
- **Files of one camera with the same time to the thousandth of a second are one photo.** Times in whole seconds say nothing about this and are left as they were.
- **Exact times are used** where the camera wrote them, instead of even spacing.
- **Hold it steady** (`bursts::steady`), on unless unticked: the subject's way through the frame is evened out over about a second to each side, and each photo moved by the difference. A steady move across the frame stays as it is.
- **Still nothing cropped**: the photos are made smaller by as much as they are moved (8 to 19% in the four bursts measured, 30% at most), so each is whole. Beside a photo its edge is carried on, softer with the distance: sky goes on as sky.
- Measured with a separate tracker on four real bursts, the biggest change of speed (pixels a frame, at 1,920 wide): 49.7 to 4.1, 13.6 to 0.8, 8.5 to 4.9, 9.7 to 2.4.

**Not done.** A subject in front of a detailed background moves apart from it and can still smear; changes of zoom and tilt between photos are not evened out. No new dependency, no schema change.

**Tests.** `bursts`, `bursts::steady`, `bursts::motion`, `bursts::render` (unit; `a_plane_that_jumps_about_runs_smoothly`), `burst_tests.rs`, `bursts.spec.ts`.

## ADR-085 — Burst videos: the plane and what is behind it move apart, a little closer

**Status**: Accepted (2026-12-25, product owner: "the generated video seems so un natural"; of two trials: "B, slight crop"). Changes ADR-082 and ADR-084.

**Context.** The owner named three faults in a video of 7 June 2026 and let us look at stills of it: the plane bends, the edges look fake, it pulses. The plane hardly moved in the frame while the town behind it moved by a fifth of the width from photo to photo; one sheet bent to suit both bent the plane and showed signs twice. The edges were blurred streaks. Light and zoom (up to 18%) changed from photo to photo.

**Decision**, with **Hold it steady** ticked:
- **Two layers** (`bursts::layers`), when a burst has two movements. Corners found in both photos (`bursts::points`) fall into groups that move together, each as a move, turn and zoom. What reaches the sides of the picture is what is behind; the other is the subject. It is cut out where a photo differs from the others at the same place of the scenery, and the photos agree on its shape. Each layer is moved as a stiff thing, with a small smooth rest (1.2% of the width at most) for a plane that turns.
- What the subject hides, or a photo does not reach, comes from up to three photos to each side. What none shows is filled very softly.
- **The frame is a little closer than the photos**, by as much as it takes to show only what was photographed, never less than 70% of the width, and not cutting the subject. This replaces "nothing cropped" for steady videos. **Unticked, every photo is still whole.**
- The light of the photos, the darker corners of the lens and the zoom are evened out.
- **It checks itself**: when more than 3% of the picture is not where the layers put it, or a movement can not be found, the burst is made as before (`bursts::motion`), now closer too (80% at least) instead of with carried on edges.

**Measured** by hiding every second photo and making it again from the others (22 real bursts, numbers only). Detail that came out wrong, before and after, in the three bursts where the layers could be tried and passed the check: 19% to 15%, 34% to 10%, 37% to 16%. The check gave 0.02 or less for splits that were right, 0.07 and more for one that was wrong.

**Tried and dropped**: moving a burst with one movement (a plane in a plain sky) as one stiff sheet. It was worse than ADR-082's way in each of the bursts tried.

**Changed 2026-12-25** (owner: "part of the front of plane is going invisible", burst A7402559): next to a plane that flies along, no photo shows what is behind it clear of the room left around it. There the subject was taken to end at the box of its points, and a smooth white nose has none, so the nose was left behind. Now the subject is cut out in three looks, each using the shape found before to see more of what is behind; a place still never seen without the subject belongs to it when it stays the same on it from photo to photo, and what is behind has not spread to it from beside by its colour. Of the plane, 2 to 3% was missing half way between the photos of that burst, now 0.2 to 0.3%. In the 7 other bursts made in layers of 43 tried, no more was missing than before.

**Not done.** Bursts not made in layers keep their differences in light. A mast in front of the plane moves along with it for a moment. Something only one photo shows, just uncovered, is a soft patch for a few frames. No new dependency, no schema change.

**Tests.** `bursts::points`, `bursts::layers` (`a_plane_before_a_town_is_one_stiff_plane`), `bursts::steady`, `bursts::render` (unit), `burst_tests.rs`, `bursts.spec.ts`.

---

## ADR-086 — Burst videos: several bursts in one video, and in reverse

**Status**: Accepted (2026-12-25, product owner: "I want to be able to select multiple busts and generate a video"; "add a reverse video...get the pictures used in reverse orde"). Adds to ADR-082.

**Decision**
- Bursts ticked in the list go one after the other in one video, oldest first until the user drags them into another order. Photos left out are left out per burst; the speed, Hold it steady and Play in reverse count for the whole video.
- **A clean cut between bursts**, no blend: each is a scene of its own, and a blend would freeze or double its first and last pictures.
- Each burst is held steady and evened out on its own (ADR-085), never across a cut.
- **The frame** has the shape most of the bursts have (of two as common the bigger, then the first). A burst of another shape is whole in it, black beside it. One burst alone keeps its own shape.
- A burst of which fewer than two photos can be read is left out of the video and its photos are counted as skipped.
- **In reverse** the photos of each burst run from the last to the first, at the times they had, and the last burst comes first: the whole video backwards. The numbers in the strip show when each plays, and Play in reverse is there too. (Changed 2026-12-25: at first the bursts stayed in the order the user gave. Owner: "the reverse order does not appear to be for the multiple burst".)
- **Speed** is beside Make one video of these too, and has 1.5× and 2× (2026-12-25, owner: "need to add options for speed for the multiple burst and include the 1.5x and 2.0x"). A burst with more photos than the faster video has frames (30 a second) goes without the ones in between, so that it runs as fast as asked.
- The choice is not saved: it is gone when the screen is left. No new dependency, no schema change; it only reads the catalog, as before.

**Tests.** `bursts` and `bursts::render` (unit), `burst_tests.rs` (`an_upright_burst_is_whole_beside_wide_ones`), `bursts.test.ts`, `bursts.spec.ts`.

## ADR-087 — Burst videos: a sound under them

**Status**: Accepted (2026-12-25, product owner: "can we add sound effects to airplane videos"; of the choices offered, "Built-in and my own"). Adds to ADR-082 and ADR-086.

**Decision**
- **Sound** is a choice for the whole video, none at first: one of five built-in recordings, or a sound file or video of the user's from a file dialog. It has a volume and a Listen.
- Each burst has a pass of its own: the loudest half second of the sound is in the middle, with a short fade at both ends. A built-in one also comes nearer and goes away. A sound shorter than the burst goes round, blended into itself. Only the first 3 minutes of a file are looked at.
- It runs forwards at its own speed whatever the video does: a reversed or slowed engine sounds wrong.
- It is an effect, not the sound of that plane. Help says so.
- The video is made first, then written once more with the sound (AAC, 192 kbit/s), its pictures untouched. The sound is read before anything is made, so that a file without any is told at once.

**The recordings** (approved by the owner before download, 2026-12-25), all **CC0 1.0** on their pages at freesound.org. From the site's MP3 copies, cut to 24 s around the loudest moment, 128 kbit/s, 1.9 MB together, built into the app:

| Sound | Freesound | By |
|---|---|---|
| Airliner passing | 315661, Boeing 777-200 at 300 m | Hoscalegeek |
| Jet landing close by | 262753 | bigpickle51 |
| Air show jet | 40625, Chicago 2007 | xyzr_kx |
| Propeller airliner | 315660, ATR 72 at 300 m | Hoscalegeek |
| Propeller plane | 251971, near LAX | clif_creates |

CC0 asks for no credit; it is given in the third-party notices all the same. No new program or library: the FFmpeg already used does it. No schema change; the choice is not saved.

**Tests.** `bursts::sound` (unit), `burst_tests.rs` (`a_sound_goes_under_the_video`), `burst_video` (app), `bursts.spec.ts`.

---

## ADR-088 — Database backups: the library alone, by themselves, and back again

**Status**: Accepted (2026-12-27, product owner: "What I need a backup for my database"; then "Build it with those starting values").

**Context.** The Backup screen copies every original with the library: about 3.7 TB here, more than any drive has free. The owner's photos are backed up elsewhere. What exists nowhere else is the library: names, tags, typed dates, ratings and edits, under 1 GB.

**Decision.**
- **What.** `keepsake_core::library_backup` makes `<folder>/<YYYY-MM-DD HH-MM-SS>/`: `catalog.db` (`VACUUM INTO`, consistent while the app writes), the library's JSON files, `recipes/`, `cards/`, `sidecars.zip` and `backup.json`. The sidecars are one zip because there are 80,000 of them: 11 backups would be 880,000 small files. The `zip` crate was already a dependency, so there is no new one.
- **Checked, then named.** It is built under a `.partial` name. The catalog copy is read through (`quick_check`) and every file in the zip is read back before the rename. A folder without `.partial` is whole.
- **When.** Once a day (or 7 days after the last) while the app is open, two minutes after the library opens at the earliest; never during an import, another backup or a scan, nor on battery when Settings say to pause then. **Starting values:** on once there is a folder, daily, 7 days, then one a week for 4 weeks: at most 11. Made weekly, the same two numbers count weeks, then months (owner, 2026-12-27): 7 weeks, then one a month for 4 months, about half a year.
- **What goes.** Only after a new one is in place, only this library's (`backup.json` names it), and only the files Keepsake made. The newest always stays.
- **A missing folder means the drive is not connected.** It is made only while the user chooses it, never later: otherwise it would be made on whichever drive has the letter then. The app says so once and tries again.
- **Restore** unpacks and checks the backup in `<library>/.restore/` while the app runs, then restarts. The swap happens before the catalog is opened: renames within the library folder, each done at most once, so a swap cut short is finished at the next start. What was there moves whole to `<library>/backups/before-restore-<time>/`. A backup of another library, from a newer schema, or with anything missing is refused before anything changes.

- **The restart is Keepsake's own** (`restart.rs`), not Tauri's: on Windows a restarted app would be in the old one's job and end with it. It is started outside the job at exit, and waits for the old process to be gone (its standard input ends) before it opens anything.

**Measured** on the owner's library (130,133 items, 80,543 sidecars): 726 MB (the library is about 950 MB), made and checked in 108 s to a USB SSD; unpacked and checked in 119 s, swapped in 0.2 s; every file and count the same.

**Consequences.** `before-restore-…` folders are never removed by Keepsake. XMP sidecars beside originals are not part of a backup and are not changed by a restore; an edit made after one writes them again from the restored catalog.

---

## ADR-089 — Sharper videos: the photo itself, read well, in the right colours

**Status**: Accepted (2026-12-27, product owner: "I do not like the way they render and quality right now"; then "Yes, start there", of the first step of the plan). Changes ADR-077 and ADR-082.

**Context**, measured read-only, numbers only.
- **The source was small.** The picture a Sony A7 III puts in its RAW has 1,616 pixels, of a photo of 6,000. Its bursts were made from that. The RAW developed has 3.4 to 4.8 times the fine detail at 1,920.
- **Pixels were read from the four nearest**, which leaves about 65% of the fine detail each time. All face videos and the bursts not made in layers did this.
- **Colours were converted for standard definition and not labelled**: read as HD, (200, 40, 40) came back as (212, 54, 36).
- **The encoder had the settings of a quick preview**, 4 Mbit/s.

**Decision** (`render::film`, shared by both videos).
- **Which picture:** the 2560 px preview when it is as big as the video needs; else the photo itself; of a RAW the camera's own picture in it when that is big enough, else the RAW developed by LibRaw. A developed RAW gets the light and colours of the camera's picture, by a smooth curve for each colour, as LibRaw lights each photo by its own rule and that would flicker. When the photo cannot be read, what there is of it, as before.
- **Pixels from the sixteen nearest**, and burst photos kept 1.2 times bigger than the frame, steady or not.
- **BT.709, and labelled so.** (200, 40, 40) comes back as (199, 39, 40).
- **Encoder:** the same order of encoders, tried at the video's own size, with their settings for quality and 0.2 bits a pixel, 12 to 60 Mbit/s.
- **Size, HD (at first) or 4K:** 1080 or 2160 square for faces; for bursts up to 1,920 long, or what fits 3,840 × 2,160. Never bigger than the photo.
- **Bursts at 60 a second**, faces still 30.
- Developed pictures are not kept in the cache: 10 MB each.

**Measured**, old and new made from the same photos: fine detail (spread of the Laplacian, all frames at one size) 32 to 62 for 12 faces over the years, 1 to 2 for a dark A7 III burst, 111 to 133 and 22 to 35 for two A7 IV bursts, 178 in 4K for the first. Making the bursts takes 1.4 to 3.3 times as long, 12 faces 6 s instead of 29. Files are about 3 to 16 times bigger, 3 to 8 MB for a burst of 2 to 3 seconds.

**Not done.** The light from day to day in a face video is not evened out; a face smaller than its place in the video is still enlarged; the pictures in between are still mixed from two photos. No new dependency, no schema change.

**Tests.** `render::film`, `bursts::render`, `face_video::render` (unit), `burst_tests.rs`, `face_video_tests.rs`, `bursts.spec.ts`, `face-video.spec.ts`.

---

## ADR-090 — Aircraft videos over the years

**Status**: Accepted (2026-12-27, product owner: "pictures of a single registration over the years", "AI to decide which is the best picture to use from a single day", "a video of all registrations I have for an airline or for a type for the airline"; then "Yes, start").

**Decision** (`aircraft_video`, Tools → Aircraft videos).
- **Four levels:** one registration, an airline, a type in an airline, a type. One picture a day or year of one aircraft; of the others one of each aircraft, or of each a year or a day.
- **Which photos:** by the keywords on the photo itself. A photo with no date, or that names two registrations, is not used: which aircraft is which is not known. The screen counts both, each with a link to those photos in the library, to correct them, and a way back.
- **The best one** of each: up to 6 photos are looked at, those with stars first, else spread over the time. The aircraft finder already used by Read aircraft gives the box; the score is of how whole, side-on, sharp and well lit the aircraft is, and that it is alone. Thumbnails are read, not the photos. No new model.
- **Lined up** by the box: at most 74% of the width or 62% of the height, in the middle, never cut, never enlarged more than 1.6 times. The view stays inside the photo, so no edge shows unless the photo is too small; then plain black.
- **Never mirrored:** a registration would read backwards. So some aircraft face left and some right.
- **The user decides:** another photo, left out, dragged to another place, by date or by type and registration. Kept in `recipes/aircraft-videos/`.
- **A line of text**, on at first: registration, airline, type, date. Drawn by FFmpeg's subtitle filter, so no font or text library is added. The FFmpeg we ship for macOS (ADR-056) has no such filter: there macOS draws the text itself (CoreText, part of the system, called through hand-written declarations as in ADR-020). If neither can, the video is made without and the screen says so.

**Measured** on the owner's library, read-only, numbers only: an airline's 9,581 photos fall into 348 aircraft in 0.6 s; looking at 142 photos took 5.8 s on the graphics card, 91 took 10 s without it. An aircraft was found in all 233; the photo chosen had the whole aircraft in it for 46 of 46. 16 pictures of 1.5 s in HD took 37 s to make, 33 MB.

**Not done.** Aircraft are not turned or lined up by nose and tail, only by the box. A photo with a wrong registration is used as it is named. No sound. No new dependency, no schema change.

**Tests.** `aircraft_video` (unit), `aircraft_video_tests.rs`, `aircraftVideo.test.ts`, `aircraft-videos.spec.ts`.

## ADR-091 — The sidebar tree by subject

**Status**: Accepted (2026-12-28, product owner: "for non aircraft, non people/faces pictures, I want to be able to have a tree to explore them"; then "Build it").

**Decision** (`Tags::subject_tree`, `catalog/repo/subject_tree.rs`; a fifth button, **By subject**).
- **Which items:** photos and videos with no aircraft (as the aircraft report counts them) and no people: no face, no `People` keyword, and no on-device AI tag for people that is sure. Those have trees of their own.
- **Group › subject › year › month.** Eleven groups hold every tag of the built-in list; a test fails when a new tag has no group. An item is under each of its subjects, and counts once in a group.
- **The user's own keywords win:** an item with a subject as keyword is only under that, also when the AI saw a face or an aircraft. Else the subjects the AI is sure of (`MIN_PROB`).
- **An animal named like a person** (`People|monkey`, `People|Dog`; added 2026-12-29, product owner: "it should be under wildlife") counts as that animal, not as people: under its own subject when the list has one, else Wildlife. This goes by a fixed list of words hardly used as somebody's name; the keyword itself stays, and so does the name in By face. A photo with a person as well stays out.
- **Not sure:** items the AI only guessed at, by the guess, also a guess at people where no face was found. **No subject yet:** nothing known. **My keywords:** the user's other top keywords.
- **Drop to correct:** photos dropped on a subject get it as keyword, in place of their own others of that group. The AI's tags stay on the photo but no longer place it. A group, My keywords and People take no drop.
- **One definition:** the search filter `subject` (`Animals|Cat`) and the tree use the same SQL, so a line's count is what it opens. The search looks at the subject's own items first, not at the whole library.

**Measured** on a copy of the owner's library, numbers only: 46,897 of 130,215 items; 13,774 under Not sure, 3,663 under No subject yet. In a debug build the tree takes 3.4 s, a line 0.05 to 0.4 s, Not sure 0.9 s; checking every item for each line took 2.3 s.

**Not done.** Photos the AI is sure show people, but where no face was found, are in neither this tree nor By face. No bird species. No new dependency, no schema change.

**Tests.** `subject_tree` (unit), `report_tests.rs`, `nameTree.test.ts`, `subject-tree.spec.ts`.

## ADR-092 — Country, city and place name

**Status**: Accepted (2026-12-28, product owner: "we need to have a country, city, place name as part of the attributes to tag the pictures").

**Decision** (`places.ts`, `PlaceBlock.tsx`).
- **Three fields in the inspector:** Country, City, Place name, for one photo or the whole selection. Enter or leaving a field saves it; emptying it clears it. Where the photos differ it says Mixed, and what is typed then replaces all. Places already used are suggested.
- **Kept as keywords:** `Place|Country|Canada`, `Place|City|Toronto`, `Place|Name|CN Tower`, one of each per photo (`edit_replace_keywords`, as for aircraft). So they are in the sidecar, in the search's Tag filter, and need no schema change.
- **Not a subject:** `Place` is no line of the tree by subject, and a photo with only a place is still under No subject yet.

**Not done.** Filling places in from GPS: that needs a map service, which would be sent the photos' positions, or place data added to Keepsake. Either is the owner's decision. The standard XMP place fields (`photoshop:City` and others) are neither read nor written. No tree by place.

**Tests.** `places.test.ts`, `places.spec.ts`; `report_tests.rs` for the tree.

## ADR-093 — A better choice of face for the face video

**Status**: Accepted (2026-12-28, product owner: the second step of the video plan, "start on the next video plan step").

**Decision** (`face_video/look.rs`, `like.rs`, `light.rs`).
- **Sharpness is judged on the face itself,** straightened and as big as the thumbnail has it, after a slight blur so that grain does not pass for detail.
- **A face too small for the video is marked.** Enlarged more than 1.5 times for an HD video, it will look soft: it scores lower, has a mark, and **Leave them out** takes all such days out. The photo's size is worked out from its preview, or else from the size of its file (a RAW counts as big). It is an estimate that rather calls a photo big than small.
- **Like poses next to each other.** Of a day's photos nearly as good as its best (within 1 of 8 points, at most 8), the one whose head is turned, tilted and smiling most like the pictures beside it is used. The user's own choices and the photos with no date stay as they are.
- **Even light,** on unless unticked: each face is brought most of the way to the brightness and colour usual in this video's photos, never all the way, and by a limited amount. Black and white photos keep their lack of colour. Only the video is changed.
- **Soft photos are shown smaller** (`small.rs`), on unless unticked (product owner, 2026-12-29: "Older ones smaller", chosen from samples of their own video). A photo enlarged more than 1.5 times fills only the share of the frame it can, 45% at the least, over a blurred and darker copy of itself; the eyes stay in place. Evening out the sharpness instead was tried: it cost the good photos about a quarter of their detail, and did next to nothing for faces enlarged 8 to 10 times. AI enlarging makes up a face, and is not used.
- **A photo a year leaves the time of year rather than show a blur.** If all of a year's photos from that time are too small, one from another month is used, if its face is known to be big enough.
- **Only this computer's thumbnails are read for it.** Asking for the size of a photo on a network drive took a third of a second each: over two minutes for the most photographed person, now about two seconds.

**Not done.** Closed eyes and expressions other than the smile's width: they need another model, whose licence and download are the owner's decision.

**Tests.** `face_video_tests.rs`, unit tests of the four modules, `faceVideo.test.ts`, `face-video.spec.ts`.

## ADR-094 — When the graphics card hangs, go on with the processor

**Status**: Accepted (2026-12-29, product owner: "aircraft read failed twice with a GPU error msg").

**What happened.** The graphics card stopped responding while a photo was read (`887A0006`, and Windows' LiveKernelEvent 141). ONNX Runtime's models on that card are then dead (`887A0005` for every later call), and Keepsake went on asking them: each photo after it failed until Keepsake was restarted.

**Decision** (`ai/model.rs`, `render/service.rs`, the app's `undated.rs`).
- **Its own error,** `AiError::GpuLost`, for DirectX's codes for a removed, hung or reset device.
- **The worker loads its models again on the processor** and does the same photo again, once. So neither that photo nor those after it fail. This holds for Read aircraft, faces, tags and duplicates, and the ages of the photos with no date.
- **The card is not used again until Keepsake is restarted.** ONNX Runtime keeps the dead device while any model is on it, so trying the card again could not be relied on, and a card that hung once often hangs again.
- Settings shows where it runs, as before: processor (CPU).

**Not done.** Keepsake cannot stop a card or its driver from hanging. **Use the graphics card when possible** in Settings turns it off for good.

**Tests.** `aircraft_tests.rs` and `face_store_tests.rs` with stand-ins that hang; the codes in `model.rs`. Not tried with a real hang.

## ADR-095 — A location report

**Status**: Accepted (2026-12-29, product owner: "I want to add a location report by country, city, place").

**Decision** (`place_report.rs`, `placeReport.ts`, `PlaceReportView.tsx`). Report → Location.
- **A tree, not three tables:** countries, under each its cities, under those the places, with photos, videos, and the first and last day. The same city name in two countries is two cities. Find opens the way to what it finds.
- **From the place keywords of ADR-092,** so nothing new is stored and the sidecars need nothing.
- **What is not given has its own line** (No country, No city, No place name), last on its level, so that the lines of a level add up. The items with no location at all are counted above the table. Each line and that count open exactly their items.
- **Export to CSV…** has a line for each country, city and place name together.

**Not done.** Filling in places from GPS (see ADR-092), and a tree by place in the sidebar.

**Tests.** `report_tests.rs`, `placeReport.test.ts`, `place-report.spec.ts`.

## ADR-096 — Match faces: new photos against everyone named

**Status**: Accepted (2026-12-29, product owner: "why can't it just go through all the unnamed pictures and figure out if the face exists").

**Before.** New photos were searched for faces after an import, but a face was only compared with a person when Name and find was run for that person.

**Decision** (`ai/faces/known.rs`, `MatchFacesScreen.tsx`, `KnownFacesBanner.tsx`). Tools → Match faces.
- **Every face with no name is compared with everyone named,** in the way Name and find does: with the person's average face from around the same years, and not where the user said it is not them.
- **One person or none.** A face goes to the person it is most like, if it is at least the cut-off alike (Name and find's, but never looser than 0.55) and 0.05 more like them than like anyone else. A person is in a photo once.
- **Still confirmed by the user** (ADR-040). Measured on the product owner's library with faces already named, each left out of its own person's average: of the faces large enough to compare, with that lead, 86–88% were offered and 98% of the offers were right. Two wrong names in a hundred are hard to find later, so nothing is named by itself. One button confirms everyone.
- **Nothing is stored by looking.** A face clicked as wrong is stored as not that person, as in Name and find, and in the sidecar.
- **Said after an import:** once the search for faces ends, a notice says how many look like someone named.

**Not done.** Faces narrower than 60 pixels in the searched picture are not compared: they stay in Report → Faces.

**Tests.** `face_store_tests.rs`, `matchFaces.test.ts`, `match-faces.spec.ts`.

## ADR-097 — Names: correct a name in every photo

**Status**: Accepted (2026-12-29, product owner: "a name adjustment utility, where I get a list of all names and text box to update, this should reflect in all tags").

**Decision** (`ai/faces/names.rs`, the app's `names.rs`, `NamesScreen.tsx`). Tools → Names lists everyone named, each name in a box; several can be changed and saved together.
- **Changed everywhere:** the person their faces belong to, the `People|<name>` keyword of each photo, its sidecar (the keyword, the names of the face boxes, and "not this person"), and the person's face video choices. The photos themselves are never written.
- **The same person.** Their faces, and what was said not to be them, stay theirs, so matching works as before.
- **A name someone else has joins the two,** only once the user ticks that they are the same person, because it cannot be taken apart again. The screen says in how many photos both are: two names on one photo are most likely two people.
- **In the background,** a few photos at a time. What is under way is in `recipes/name-changes.json` until every photo is done, and a change cut short is finished the next time the library is open.

**Only people.** Other tags are changed in the inspector.

**Measured** on a copy of the product owner's library: 502 photos in 5 seconds (development build).

**Tests.** `face_store_tests.rs`, `names.test.ts`, `names.spec.ts`.

## ADR-098 — Add route keeps to Flightradar24's pace, and waits for today's flights

**Status**: Accepted (2026-12-29, product owner, after "Flightradar24 asks to slow down; Add route goes on later": "Yes, include it").

**Before.** Add route sent a question about every 1.3 seconds. When Flightradar24 answered 429, each photo was tried three times by itself and then failed for good, while the others went on asking. A photo from the last 3 hours of a UTC day also needs the next day; asked before that day had begun, Flightradar24 refused ("must be a date before tomorrow") and the photo failed.

**Decision** (`ai/aircraft/route.rs`, the route worker in `render/service.rs`).
- **One question each 6.5 seconds,** the gap the aircraft lookup already keeps (10 a minute). Photos whose flights are kept already do not wait. The client says how long (`Flights::wait`), so a photo that needed two days counts twice.
- **Asked to slow down, all of Add route waits,** for as long as Flightradar24 says and at least a minute, as at OpenSky's limit: no photo fails, and no attempt is counted.
- **A photo too new waits by itself** until 3 hours after it was taken (`AiError::NotYet`), and nothing is asked for it before. The other photos go on. This is for OpenSky too, where an empty answer for a day not begun would have been kept.
- **A capture time more than a day ahead** is said to be wrong instead.

**Not done.** Photos that failed before are not tried again by themselves: run Add route on them again.

**Tests.** `route.rs` (the pace, the pause, the day not begun), `aircraft_tests.rs::a_photo_too_new_for_its_flights_waits_while_the_others_go_on`.

## ADR-099 — Missing flight details: export the blanks, fill them from the file

**Status**: Accepted (2026-12-29, product owner: "find all flights that have flight numbers, to, from airline and some of these values are missing, I want an export with the picture id and the information that is there, if it is missing then I want a blank, then we will need an import of this file to fill in the blanks").

**Decision** (`flights/blanks.rs`, the app's `flight_blanks.rs`, `MissingDetailsTab.tsx`). Flight matching has a fourth tab, Missing details.
- **Which photos.** Those with an airline, registration, flight number, From or To of the user's, but not all of airline, flight number, From and To. A tick box keeps only those with a flight number, From or To. AI suggestions do not count as known.
- **The file.** `photo_id`, `file_name`, `taken` (local time), `registration`, `aircraft_type`, `airline`, `flight_number`, `from`, `to`. It starts with a byte order mark so Excel shows accents. Several values of one kind are joined with `|`.
- **Only blanks are filled**, unlike accepting a match (ADR-075), which can replace. A value the photo has stays, and a file that says otherwise is listed in the preview. A blank registration is filled too; the type is only there to look flights up with.
- **Values are checked and written as Add route writes them:** `ACA856` is `AC856`, `CYYZ` is `YYZ` with its country, an airline as the library already spells it. What cannot be a flight number, airport or registration is listed and left out. An airport code not in Keepsake's list is kept as typed, without a country.
- **Columns by name, in any order.** A CSV saved by Excel as plain Windows text is read too.
- **A copy of the catalog first,** then a few photos at a time in the background, with Stop. No journal: the same file again fills what is left.

**Not the matching export** (ADR-075): that one is for finding flights from exact camera times, and its import never writes keywords by itself.

**Measured** on a copy of the product owner's catalog (development build): 35,459 photos found in 1.2 seconds, and a file of all of them checked in 4.6.

**Tests.** `flight_match_tests.rs` (`missing_details`), `flightMatching.test.ts`, `flight-matching.spec.ts`.

## ADR-100 — Split one name into several people

**Status**: Accepted (2026-12-30, product owner: faces of several children were named together, "now I want to go back and give the right names").

**Before.** A named face could be renamed one at a time in the viewer. Names changes everyone under a name together, and Name and find and Match faces only look at faces with no name, so the others under the shared name were never offered.

**Decision** (`ai/faces/split.rs`, `SplitFacesScreen.tsx`, `FaceBatch.tsx`). Tools → Names → Split…, or Split into people… on a person in the sidebar.
- **First, the faces that look like someone else already named,** by Match faces' rules (ADR-096), with that name filled in. So naming a few of a person and sorting again finds more of them.
- **Then look-alike groups,** as in Report → Faces, at least 65% alike (0.60 there), as people named together are often brothers and sisters. A slider goes from 55 to 90%. Measured on the product owner's library: 1,415 faces of 12 people pooled together were 99% grouped with their own person's. Brothers and sisters may do worse, so nothing is named by itself.
- **Only the faces named move** (`people::name_faces`): other people in the photos keep their names, unlike dropping photos on a name (ADR-053). The keyword and sidecar of each photo follow; the photos are never written.
- **Take the name off** puts faces back with the faces with no name.
- **Named by the keyword only:** photos that have the name with no face behind it are left, and the screen links to them once no face is left.

**Tests.** `face_store_tests.rs`, `split-faces.spec.ts`.

## ADR-101 — Burst videos: every photo at its own time, not on the nearest frame

**Status**: Accepted (2026-12-30, product owner: of four bursts, "the westjet one is a bit jittery the others are good"; the new sample approved).

**Before.** Each photo was put on the nearest of the 60 frames a second. At 9 photos a second the steps lasted 7, 7 and 6 frames, so every third one ran 17% faster. The smoothest of the four had steps of exactly 8.

**Decision** (`places` in `bursts/render.rs`). Held steady, a photo is at its exact time, mostly between two frames, and each frame is worked out for its own. The video lasts as long as before. As before, photos closer together than the frames get one each, and with Hold it steady off every photo is on a frame of its own, shown as it is.

**Measured** in the finished video: what is behind the aircraft now speeds up evenly (12, 13, 14, 15, 16, 18 thousandths of the width each 1/30 s; before 12, 15, 13, 15, 18, 17).

**Not this:** a video that stands still, then jumps, is of copies (ADR-102).

**Tests.** `a_steady_pace_stays_steady_whatever_the_rate`, `burst_tests.rs`.

## ADR-102 — Bursts: a press saved three times is one photo, told by the pictures

**Status**: Accepted (2026-12-30, product owner: one aircraft's video was "very shifty"; "Fix repeated copies").

**Before.** With DRO or white balance bracketing a camera saves every press three times. ADR-082 counts those once when their times are the same to the thousandth of a second. Cameras that write whole seconds only (A7 III and older) can not be told that way: 12 files of 4 presses in 4 seconds were a burst of 3 a second, and its video stood still, then jumped.

**Decision** (`presses` in `bursts/mod.rs`). Only for runs with whole seconds and a multiple of three photos in every second, what On-device AI keeps of each photo is compared. They are copies when the three of each press are at least 99.3% alike, and the next press at least 2.5 times further off. One of each three is kept, and what is then under 5 photos or 2 a second is no burst. No photo is read, changed or hidden.
- The second rule keeps bursts of something that hardly moves, where every photo is as alike as the next.
- Photos not looked at by On-device AI yet are left as they were.
- The files say it for certain (Sony's `ShutterCount`, `ReleaseMode2`), but the catalog does not have it, and reading it means a schema change and every file again.

**Measured** on a copy of the product owner's library: 15 of 1,006 bursts went, all from one day; the pictures themselves had shown the same 15 aircraft bursts to be copies. The other 991 are as they were. Finding them all takes 2.3 seconds (development build).

**Tests.** `copies_of_a_press_are_told_by_their_pictures`, `a_run_of_copies_is_not_offered_as_a_burst`.

## ADR-103 — Locations from place names, looked up at OpenStreetMap

**Status**: Accepted (2026-12-30, product owner: "I am entering country, city place, can we use these 3 to find the long/lat and tag the photo? Photos that have a home in the place should be excluded"; "online map as long as it is free!"; "Yes, build it" once told the service's rules).

**Decision** (`geotag.rs`, Tools → Place locations).
- Each distinct place (ADR-092) is asked of OpenStreetMap's Nominatim once, as "name, city, country". A name that is not found is followed by its city, shown as such.
- Nothing is saved until the user accepted the spot, or pasted coordinates. A place can be left without a location.
- A place with "home" in its country, city or name, in any case, is never sent and never located (since ADR-104: private until the user says otherwise). The screen lists them. Any other place can be unticked first.
- A camera's own location is never replaced. Items with a country alone are left out: a country is no spot.
- A location given here is told from a camera's: its point is kept in the catalog (`library_meta`, no schema change) and the sidecar says `keepsake:LocationFrom="place name"`, so it survives a rebuild. The inspector says "(from the place)". Add route and the flight matching export go on using the camera's locations only.
- Saving again gives new photos of an accepted place their location, moves those of a corrected place, and takes it off those of a place left out or called home since. The catalog is copied first.

**The service's rules** ([usage policy](https://operations.osmfoundation.org/policies/nominatim/)) and how they are kept: at most one question a second (1.2 s after each answer, one thread for the whole program); a User-Agent naming the application (`Keepsake/<version>`, no address); every answer kept and never asked again; only on the user's click, no typing suggestions; "© OpenStreetMap contributors" on the screen; it can be turned off or changed for another address without a new version (`[places]` in `config.toml`, Place search settings). A refusal ends the run and nothing is sent for at least a minute, or as long as it asks. The data is under the ODbL.

**What is sent**: the words of the places looked up, and nothing else. Show on map opens the spot on openstreetmap.org in the browser.

**Not this**: a place list shipped with Keepsake (cities only, and large); paid map services; filling place names from locations.

**Tests.** `geotag_tests.rs` (with a place search that is not on the internet), `geotag.test.ts`, `place-locations.spec.ts`.

## ADR-104 — Places: an address, public or private, and renaming

**Status**: Accepted (2026-12-31, product owner: "give me the ability to edit the address of a place and an option to make it public or private including the home address"; "also the ability to change a place name and appy it globably to anything using it").

**Decision** (`geotag.rs`, Edit… in Tools → Place locations).
- **Address.** A place can have one. It is asked of the place search instead of its names. With another address a public place is looked up anew and what was accepted before is forgotten. It is kept in the library's `recipes/place-locations.json` only, never as a keyword.
- **Public or private.** A place with "home" in it is private until the user chooses Public; any other is public until the user chooses Private. This replaces ADR-103's rule that home never gets a location.
- **What private means.** It is never sent to the place search. The user may paste its coordinates; they go in the catalog, not in the sidecars, which travel with the photos and which Camera Raw copies into the pictures it makes. None of its `Place|…` keywords is among the tags suggested for Flickr (since ADR-109: only its city, and what it is called). Show on map is not offered, as it opens the spot on a web site.
- **What it does not cover.** A location the camera wrote in the photo file: originals are never changed. The place's names stay in the sidecars, as any keyword.
- **Renaming** changes the `Place|Country|…`, `Place|City|…` and `Place|Name|…` keywords on every item that has the place, also those with their camera's own location. When the country or city changes, the other places of the city can change with it. That is off until ticked (since 0.22.0: it was ticked at first, and correcting one place's city moved all the others). The address, spot and privacy go with the place. Renamed to a place that exists, the two are one, with that one's address and spot, and private if either was. The catalog is copied first. Stopped half way, the rest keep the old name and can be renamed again.
- Items with a country alone, or their camera's location, are listed too, to be renamed.

**How it is kept.** Which points are private is in the catalog (`library_meta`, no schema change). When a place changes from one to the other, its items wait for Save, which writes their sidecars again; a save cut short leaves them waiting. A catalog made anew from the sidecars has no private spots: the next Save gives them again from `place-locations.json`.

**Tests.** `geotag_tests.rs`, `geotag.test.ts`, `place-locations.spec.ts`.

## ADR-105 — Flickr groups: downloaded, and suggested at upload

**Status**: Accepted (2026-12-31, product owner: "add tab to download the groups that I own or groups that I am member of. I want you then to have a smart way to figure out where a picture should be added to a group"; "this suggestion should be part of the upload functionality"; "I want suggestions only when I try to upload a photo"; "the photos that are already in the account that are in groups could be used to train you").

**Decision** (`flickr/groups.rs`; Report → Flickr → Groups; the Upload to Flickr window).
- **Download** on a click only: the list of groups, then for each its limits, the tags of its latest 500 photos, and the user's own photos in it with title and tags. Go on reads those a stop or an error left. Of other people's photos only how often each tag occurs is kept: no photo, no name, no id.
- **Suggestions** are worked out on this computer, in the upload window only, for the photos in it. The user's photos already in a group are the examples; they count more the more there are, up to half, next to the tags of the group's latest photos and its name. A tag counts by how much it sets the group apart from the user's other groups and from their photos outside it, so a camera's or a general tag puts nothing in a group. Each suggestion shows the tags that made it. Photos already on the account get no suggestions.
- **Adding.** Nothing is ticked beforehand. Only public photos go in groups. After the upload the worker puts the photo in the groups ticked, one request at a time. Flickr's answers are shown for each: added, waiting for the group's admin, or why not. A group that takes no more is not asked for the other photos. When Flickr is not reached, the photo waits and is tried again every two minutes, also after a restart. Stop ends it.

**Flickr's rules**: at most 3,600 requests an hour for a key. Requests are 0.4 s apart, and 1.1 s apart after 2,500 in one download. A group takes three requests, more when the user has over 500 photos in it.

**Kept** in the library: `recipes/flickr-groups.json` (for the account signed in) and `recipes/flickr-group-adds.json`. No schema change, no new dependency.

**Not this**: a trained model (too few examples a group, and no reasons to show); looking at the pictures; removing photos from groups.

**Tests.** `flickr/groups.rs`, `flickr_tests.rs::the_groups_are_read_kept_and_gone_on_with`, `flickr_tests.rs::an_uploaded_photo_goes_in_the_groups_ticked_for_it`, `flickr-groups.test.ts`, `flickr.spec.ts`.

## ADR-106 — Spots within a place

**Status**: Accepted (2026-12-31, product owner: "Pearson Airport I want to be able to split to multiple spotting locations … we add a set of locations for Pearson airport and add an extra tag that says where in Pearson airport, I like this better that actually splitting").

**Decision** (`geotag.rs`; the inspector; Tools → Place locations → Spots…).
- **The tag.** A photo may have one spot beside its country, city and place name: the keyword `Place|Spot|<name>`. The place itself stays one place. It is searched, kept in sidecars and rebuilt as any keyword.
- **The list.** Each place has its own list of spots, in the library's `recipes/place-locations.json`. The inspector shows a Spot field once the photos have one place name, and offers that place's list only. A new name typed there joins the list. A spot in use is always listed.
- **Spots…** adds, renames and removes. A new name goes on every photo and video of that place with the spot; another place's spot of the same name is not touched. Removing one takes it off its photos. The catalog is copied first when photos change.
- A photo given another place name loses its spot, which was in the old place. A renamed place keeps its spots; two places that become one have the spots of both.
- Report → Location shows the spots under their place, and the CSV has a Spot column.
- A private place's spots are left out of the Flickr tags, as the rest of the place (ADR-104).

**Not this**: coordinates for each spot (added since, ADR-108); guessing the spot from a camera's location.

No schema change, no new dependency.

**Tests.** `geotag_tests.rs::a_place_has_spots_within_it_renamed_and_taken_off_on_its_photos_only`, `geotag.test.ts`, `places.test.ts`, `placeReport.test.ts`, `places.spec.ts`, `place-locations.spec.ts`.

## ADR-107 — An address the user confirms

**Status**: Accepted (2026-12-31, product owner: "for addresses that open maps can not find I want to be able to confirm the address myself").

**Decision** (`geotag.rs` `confirm`; Tools → Place locations → Confirm address…).
- Offered where the place search found nothing, or only the city. The user checks or types the address and says it is right. The place then leaves Not found for **Address confirmed by you**, and is not looked up again.
- An address is no spot on a map: without coordinates its photos get no location. Coordinates can be given with it, or later, and then it is an accepted place like any other, with the address as its label.
- The address is kept in `recipes/place-locations.json`, as other addresses (ADR-104): never in a keyword or sidecar, and nothing is sent. Undo takes the confirmation back and keeps the address.

**Not this**: placing the photos at the city on their own (Accept does that when the user wants it); sending the address to another map service.

**Tests.** `geotag_tests.rs::an_address_the_search_does_not_know_is_confirmed_by_the_user`, `geotag.test.ts`, `place-locations.spec.ts`.

## ADR-108 — A spot's own coordinates

**Status**: Accepted (2026-12-31, product owner: "I want to add coordinates to spots").

**Decision** (`geotag.rs`; Tools → Place locations → Spots…).
- A spot within a place (ADR-106) can have its own coordinates, pasted beside its name. The next Save puts its photos there; the place's other photos, and spots without coordinates, have the place's location. A place needs no location of its own for it.
- As with places, a camera's own location is never replaced, the location is marked as from the place, and it is taken from the sidecars of a private place's photos (ADR-104).
- Changed or cleared, or the photo given another spot, its photos move with the next Save: to the new point, the place's, or none. For that every point a spot ever had is remembered.
- They go with the spot and the place when renamed. Two places that become one keep those of the place that was there.

**How it is kept.** In a file of its own, the library's `recipes/spot-locations.json`: a version from before it would drop them from `place-locations.json` when it writes that. Such a version offers to move the spots' photos to the place's location; saving again in this one moves them back.

**Not this**: looking a spot up online (its name alone says too little).

No schema change, no new dependency.

**Tests.** `geotag_tests.rs::a_spot_with_its_own_coordinates_puts_its_photos_there`, `geotag.test.ts`, `place-locations.spec.ts`.

## ADR-109 — Where a photo was taken, on Flickr

**Status**: Accepted (2026-12-31, product owner: "add the option to include the location as tags, and in the description where it makes sense, for private addresses these can say Home … an airplane picture taken from my home, should not include any tags for location other than [its city, province and country] and Home. While an airplane picture taken at another spotting location can include a description of the flight and where it is taken plus the geo coordinates"; "add these as an option in the flickr upload screen").

**Decision** (`geotag.rs` `told`; `flickr/no_location.rs`; the Upload to Flickr window).
- Two options, ticked at first: **Location as tags** and **Location in the description**. The window shows the result for each photo, to be changed, before anything is sent.
- **Tags**: the spot, place name, city, province or state, and country, each said once.
- **Description**: after the sentence about the aircraft, "Taken at Runway 23, Pearson Airport, Mississauga, Ontario, Canada (43.67672, -79.63058)."
- **A private place** (ADR-104) gives its city, province and country, and what it is called: no name, spot, address or coordinates. What it is called is the user's to say (Edit… → Called on Flickr). Until then a home is "Home", or "Alice's Home" for "Alice B's Apartment", so no surname is told, and a place that is not clearly someone's home is not called anything. This replaces ADR-104's rule that none of a private place's keywords is suggested.
- **The file.** A photo of a private place is sent without the location its camera wrote: the GPS data, and the XMP and IPTC blocks naming an exact location, are taken out of the copy in memory. The rest is sent as it is, and the original is not touched. Where Keepsake cannot tell or take it out, the photo is refused, with the reason.
- **Coordinates** are the camera's, or the spot's or place's as accepted. Not the location the catalog has from a place name, which can be from before the photo got its present place, home included; nor those of the city, for a place accepted at its city because it was not found itself.
- **Province or state** for Canada, the United States and Australia, where addresses have one: learned from what was found for, or typed as the address of, the city's places. A city with neither goes without.

**How it is kept.** What private places are called, where the user changed it, is in `recipes/place-labels.json`: a file of its own, so an older version does not drop it. No schema change, no new dependency.

**Not this**: putting the photo on Flickr's map (since then ADR-110); changing the text of photos already uploaded; photos with no place name, which are sent as before.

**Tests.** `geotag_tests.rs::an_upload_tells_where_and_of_a_private_place_only_its_city_and_what_it_is_called`, `flickr_tests.rs::a_photo_of_a_private_place_is_sent_without_its_location`, `no_location.rs`, `flickr.spec.ts`, `place-locations.spec.ts`.

## ADR-110 — Uploaded photos on Flickr's map

**Status**: Accepted (2026-12-31, product owner: "programmatically add the coordinates to show on the flicker page map, right now it just has the coordinates in the description"; "Yes, build it").

**Decision** (`flickr/map.rs`; the Upload to Flickr window; Report → Flickr).
- After an upload, `flickr.photos.geo.setLocation` gives the photo its coordinates (accuracy 16, street). The `write` permission uploads have is enough. Writing them into the file instead would depend on the account's setting to import them, and could not reach photos uploaded before.
- **Show on Flickr's map** in the window, ticked at first. **Put photos on the map** in Report → Flickr does the same for photos uploaded with Keepsake before, on a click only, and moves those whose place was corrected since.
- The coordinates are those the description gives (ADR-109), looked up when they are sent. A photo of a **private place** has none and never goes there, also when the place became private while it waited.
- **Who sees them** is the account's own setting on Flickr. Keepsake does not change it; until the user has made it Flickr refuses, and Keepsake says so with a link.
- When Flickr is not reached the location is tried again; the photo is not uploaded twice.

**How it is kept.** `recipes/flickr-map.json`: by photo, how it stands and where Flickr has it. No schema change, no new dependency.

**Not this**: taking a photo off the map when its place becomes private later (it is done on Flickr); photos not uploaded with Keepsake; photos with no place name.

**Tests.** `flickr_tests.rs::an_uploaded_photo_goes_on_the_map_and_one_of_a_private_place_never`, `flickr.spec.ts`. Tried by the owner on a real account; the method and its errors are from Flickr's published SDK.
