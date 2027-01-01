# Keepsake — Progress Log

| Prompt | Description | Status |
|--------|-------------|--------|
| 0 | Repository bootstrap: CLAUDE.md, docs, workspace scaffold, setup scripts, CI, TEST_ME.md | ✅ Done |
| 1 | Test corpus: `keepsake corpus scan/init-expected`, fixtures, test harness | ✅ Done |
| 2 (spike) | Playback Gate 1: Tauri asset protocol, proxy timing, AVCHD date, grid scroll | ✅ Done |
| 3 | Packaging: release CI (Windows x64 + ARM64 installers), OS data dirs, release.md | ✅ Done |
| 4 | Catalog: SQLite + migrations, typed repositories, XMP sidecars, rebuild, path property tests | ✅ Done (Windows CI; macOS CI still deferred) |
| 5 | Probing: ExifTool stay-open, ffprobe, Sony XML, AVCHD, grouping, capture-time confidence | ✅ Done (corpus entries still to be confirmed; no AVCHD media in corpus) |
| 6 | Ingest engine: resumable state machine, verified copies to two drives, templates, safe-to-format, fault injection | ✅ Done (Windows; macOS read-only proof via DMG pending macOS CI) |
| 7 | CLI: init, ingest, verify, search, shift-time, backup, rebuild-catalog; --json, progress, Ctrl-C | ✅ Done (Windows; macOS CI pending) |
| 8 | Device detection: Windows CM notifications + macOS DiskArbitration, card memory, `keepsake watch` with trusted auto-ingest | ✅ Done (Windows; macOS backend in CI only) |
| 9 | Renditions: persistent priority job queue, thumbnails/previews/proxies, content-addressed LRU cache, `keepsake renders`, benchmarks | ✅ Done (Windows; macOS video needs FFmpeg) |
| 10 | Main app UI: calendar, 300k-item grid, details, inspector (XMP edits), search, import window; typed Tauri API; Playwright | ✅ Done (real-app tests Windows; macOS mocked) |
| 11 | Viewer (100% zoom, LibRaw RAW, video frame stepping and timecode), batch time shift, Open in, Backup screen with history, Settings | ✅ Done (real-app tests Windows; macOS mocked) |
| 12 | Hardening and release 0.1.0: installed-app tools, scale at 300,000, data-safety audit, local logs and crash reports, accessibility | ✅ Done (release Windows only; macOS later) |
| — | Thumbnails stay visible after background fingerprinting (cache files renamed with their rows; repair for existing libraries, `keepsake renders repair`) | ✅ Done (Windows; macOS via CI) |
| — | Select many to edit: tick-box on tiles, Select mode, drag a rectangle; inspector shows what the selection shares; comment for all | ✅ Done (Windows; macOS via CI) |
| — | Library report (Tools → Report, `keepsake report`): photos, videos, files and size by year, month, day, camera, lens, file type and drive; Export to CSV | ✅ Done (Windows; macOS via CI) |
| — | Report rows open their photos in the library (Report › Year 2024, back to the report) | ✅ Done (Windows; macOS via CI) |
| — | Headless thumbnail backfill (`keepsake renders thumbnails`): every missing thumbnail, 100 per saved batch, resumes after a kill, passes bad files | ✅ Done (Windows; macOS via CI) |
| — | Faster thumbnails on a network drive: fingerprints wait for thumbnails; camera JPEG thumbnails from the built-in preview | ✅ Done (Windows; macOS via CI) |
| — | Thumbnail sizes (Small, Medium, Large) in the grid, and a zoom slider in the viewer | ✅ Done (Windows; macOS via CI) |
| — | Adding a folder saves 20 files at a time, shows it at once and resumes where it stopped | ✅ Done (Windows; macOS via CI) |
| — | Adding a folder reads only the start and end of each file; full fingerprints are made in the background | ✅ Done (Windows; macOS via CI) |
| — | Information panel in the viewer: key facts and every metadata tag (Info button, I) | ✅ Done (Windows; macOS via CI) |
| — | Calendar view shows only the months and days that have pictures | ✅ Done (Windows; macOS via CI) |
| — | Faster viewer zoom: full size made in the background, upright JPEGs copied, transform-based zoom; labelled thumbnail sizes | ✅ Done (Windows; macOS via CI) |
| — | Every card imports by itself into year › month › day (Settings → When a card is inserted) | ✅ Done (Windows; macOS via CI) |
| — | Sidebar tree by folder (By date / By folder switch) | ✅ Done (Windows; macOS via CI) |
| — | All metadata in the inspector: every ExifTool tag, grouped, filter, Copy, JPEG/RAW | ✅ Done (Windows; macOS via CI) |
| — | Add a folder in place: existing photos catalogued where they are, read-only (Folders screen, `keepsake add-folder`) | ✅ Done (Windows; macOS via CI) |
| — | Show in Explorer / Finder: an item's right-click menu (grid, details, viewer) opens its original's folder with the file selected | ✅ Done (Windows; macOS via CI) |
| — | Open in: several applications per file type, and an Open in… menu (inspector, viewer) | ✅ Done (Windows; macOS via CI) |
| — | Calendar tree in the sidebar: years, months, days with counts | ✅ Done (Windows; macOS via CI) |
| — | Read aircraft: the registration, airline and type of the aircraft in the photos you pick, read on this computer (ADR-041) | 🟡 Built and tested on Windows; CI not run yet |
| — | Edit suggestions: right-click a photo for steps to improve it in Photoshop and Topaz Photo, measured here and, if asked, from an AI (ADR-042) | 🟡 Built and tested on Windows; CI not run yet |
| — | The sidebar tree keeps its place after right-click actions, and after a restart | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft reads upside-down registrations, less clear painted types and airlines that no longer fly | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft review window: you set how sure each kind must be and accept what is kept | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: online registration lookup (adsbdb), the same plane's other photos, and its burst | 🟡 Built and tested on Windows; CI not run yet |
| — | The aircraft's age: build year from OpenSky's database or typed, age worked out when shown (ADR-044, part 1) | 🟡 Built and tested on Windows; CI not run yet |
| — | Add route: the flight a photo shows, from OpenSky's flight history (from, to, countries, flight number; ADR-044, part 2) | 🟡 Built and tested on Windows; CI not run yet |
| — | Add route: one OpenSky question per aircraft; a typed flight number offers the routes other photos of it have (ADR-049) | 🟡 Built and tested on Windows; CI not run yet |
| — | Add route chooses OpenSky or Flightradar24 by each photo's date, following how far back the Flightradar24 plan goes (ADR-050) | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: registrations read unsurely are read again with a longer box (a letter was dropped); O read for zero in Japanese and Korean marks | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: a burst is one shot whose reads are offered together; a registration one look-alike letter off a known aircraft is offered as that one (ADR-051) | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: fin numbers (fleet numbers) read and kept, shown beside the marks with their airline; part 1 of 3 | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: the fin table (ADR-052): learned on accept, filled from tagged photos, imported and exported as CSV (Settings → Read aircraft → Fin numbers); schema v23; part 2 of 3 | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: a registration offered from the airline's fin read (ADR-052), by the photo's date, unticked when its type disagrees; part 3 of 3 | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft again for a folder or dates: photos read before are read again for their fins, keeping their review; their fins learned as read (ADR-052) | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: a big aircraft in a large photo is also read cut out, so small registrations on it are found | 🟡 Built and tested on Windows; CI not run yet |
| — | Read registration with AI: one hard photo sent full size, cropped to the aircraft, to Claude, ChatGPT or Gemini; its answer and reasoning offered for review (ADR-060) | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: a fin with no airline read uses the photo's airline keyword, then the fin table (ADR-052 addition) | 🟡 Built and tested on Windows; CI not run yet |
| — | Read aircraft: a read with only a fin is no longer dismissed when the fin table gives its registration | 🟡 Built and tested on Windows; CI not run yet |
| — | Read registration with AI: the photographer's free-form hint, typed before the photo is sent, guides the AI and shows in the review (ADR-060 addition) | ✅ Done (CI green on Windows and macOS, PR #104; shipped in 0.13.8) |
| — | Read aircraft with AI: every marking (registration, fin, partial registration, name, airline, type) and where it is; the registration worked out from them, from the fin table, known aircraft and an optional web search (ADR-061) | ✅ Done (CI green on Windows and macOS, PR #106; shipped in 0.13.9) |
| — | Read aircraft with AI: the picture is cropped to the aircraft the photo is of, not a surer small one behind it (ADR-060 addition) | ✅ Done (CI green on Windows and macOS, PR #108; shipped in 0.13.9) |
| — | Show its day: from a photo in the aircraft tree to its day in the date tree, and Back to aircraft as it was (right-click menu, Ctrl+D) (ADR-062) | ✅ Done (CI green on Windows and macOS, PR #109; shipped in 0.13.9) |
| — | Read aircraft: a fin at two airlines is told apart by the type the photo shows (ADR-052 addition) | ✅ Done (CI green on Windows and macOS, PR #110; shipped in 0.13.10) |
| — | Aircraft report: the Waiting for review tile opens the review window on every photo waiting (ADR-043 addition) | ✅ Done (CI green on Windows and macOS, PR #112; shipped in 0.14.0) |
| — | Report → Aircraft, To fill in: Nothing named and No flight (registrations from 2023 on) tiles open their photos; Show its day and Back from any aircraft report grid (ADR-063) | ✅ Done (CI green on Windows and macOS, PR #113; shipped in 0.13.11) |
| — | Ask in plain English: a question in the search bar becomes a catalogue search, understood on this computer first and by the user's AI for words left over; its photos in the grid with Show its day and Back (ADR-064) | ✅ Done (CI green on Windows and macOS, PRs #115 and #118; shipped in 0.13.12) |
| — | Report grids follow tagging: a tagged photo is counted out at once, marked done, and leaves when you move on; the To fill in tiles count again (ADR-065) | ✅ Done (CI green on Windows and macOS, PR #116; shipped in 0.13.12) |
| — | Add route: accepting a flight for one photo accepts it for the window's other photos of the same aircraft on that flight (ADR-066) | ✅ Done (CI green on Windows and macOS, PR #117; shipped in 0.13.12) |
| — | Report → Faces: everyone named and the photos they are in, the faces with no name, and naming a look-alike group of them at once (or Not a face) (ADR-068) | ✅ Done (CI green on Windows and macOS, PR #121; shipped in 0.13.13) |
| — | Aircraft report By year: a Not named column; a year, month or day opens its aircraft photos naming nothing, and ▸ opens a year into months and a month into days (ADR-067) | ✅ Done (CI green on Windows and macOS, PR #120; shipped in 0.13.14) |
| 2 | Device watcher — card/camera detection on Windows and macOS | ✅ Done in prompt 8 (MTP cameras: v1) |
| 2 | Sony card layout parser and asset grouper | ✅ Done in prompt 5 |
| 3 | Probe: ExifTool integration and Sony XML sidecar reader | ✅ Done in prompt 5 |
| 4 | Ingest engine: copy with streaming BLAKE3 and verification | ✅ Done in prompt 6 |
| 5 | Catalog: SQLite schema, migrations, WAL/FTS5 setup | ✅ Done in prompt 4 |
| 6 | XMP sidecar read/write (ratings, labels, comments, date shift) | ✅ Done in prompt 4 |
| 7 | Thumbnail and preview generation via FFmpeg/LibRaw | ✅ Done in prompts 9 and 11 (LibRaw full-size decode) |
| 8 | Tauri command layer: ingest, catalog queries, progress events | ✅ Done in prompt 10 |
| 9 | UI: calendar view | ✅ Done in prompt 10 |
| 10 | UI: grid view with TanStack Virtual | ✅ Done in prompt 10 |
| 11 | UI: details view and metadata panel | ✅ Done in prompt 10 |
| 12 | UI: ingest wizard (preview, destination, confirm) | ✅ Done in prompt 10 (import window) |
| 13 | Search: date, camera, lens, type, text (FTS5) | ✅ Done in prompts 7 and 10 |
| 14 | Video proxy generation and playback | ✅ Done in prompts 9 and 11 |
| 15 | Backup verification command (CLI + UI) | ✅ Done in prompts 7 and 11 |
| 16 | Lossless trim (keyframe-cut and smart-cut) | ⬜ Pending |
| 17 | Combine, rotate, frame grab, MP4 conversion | ⬜ Pending |
| 18 | Image adjustments (crop, resize, red-eye, auto-levels) | ⬜ Pending |
| 19 | Flickr export connector | 🟡 Upload built (ADR-046): sign-in, privacy, tags, job queue; albums pending |
| 20 | Map view (OpenStreetMap + GPX) | ⬜ Pending |
| 21 | On-device AI: tagging, face clustering, semantic search | 🟡 Tagging and same-day duplicates done (ADR-035); faces and semantic search pending |
| 22 | Multi-view player and time-lapse | ⬜ Pending |
| — | The grid fills the window after an empty view (it stayed at two or three columns until restarted) | ✅ Done (CI green on Windows and macOS, PR #124; shipped in 0.13.15) |
| — | The card Import window says why Import is greyed out (beside the button and as its tooltip), and an older, slower destination check no longer overwrites a newer one | ✅ Done (CI green on Windows and macOS, PR #126; shipped in 0.14.0) |
| — | A photo's right-click menu acts on that photo even when the list is opened again under it (Read aircraft showed an older photo's saved reading) | ✅ Done (CI green on Windows and macOS, PR #127; shipped in 0.14.0) |
| — | Right-click menus stay inside the window: the photo menu on the last row was cut off at the bottom | ✅ Done (CI green on Windows and macOS, PR #128; shipped in 0.14.0) |
| — | Upload to Flickr: a Description box; aircraft photos titled `Airline - Registration` and described from their flight keywords; a `processed by Keepsake` tag (ADR-046 addition) | ✅ Done (CI green on Windows and macOS, PR #129; shipped in 0.14.0) |
| — | An edited JPG saved beside its RAW shows up by itself (folder watcher), as its own item with the RAW's keywords, rating, label and comment (ADR-069) | ✅ Done (CI green on Windows and macOS, PR #130; shipped in 0.14.0) |
| — | Send to Camera Raw: the ticked edit suggestions' sliders set for Photoshop (Camera Raw's `<stem>.xmp` for a RAW, a preset otherwise) (ADR-070) | ✅ Done (CI green on Windows and macOS, PR #132; checked in Photoshop by the owner; shipped in 0.14.1) |
| — | Edited photos folders: a JPG Camera Raw or Topaz Photo saves in another folder takes the keywords of its RAW, matched by name and capture moment (ADR-071) | ✅ Done (CI green on Windows and macOS, PR #133; shipped in 0.14.1) |
| — | Edited photos folders inside a library folder are scanned in place; JPGs matched with one RAW index per scan, not a query each (ADR-071 fix) | ✅ Done (CI green on Windows and macOS, PR #134; checked by the owner; shipped in 0.14.1) |
| — | A RAW's later edits (keywords, rating, label, comment) are passed on to the JPGs made from it (ADR-072) | ✅ Done (CI green on Windows and macOS, PR #135; shipped in 0.14.1) |
| — | Read aircraft on one photo finds its flight too; Accept adds the route keywords with the aircraft's (ADR-073) | ✅ Done (CI green on Windows and macOS, PR #137; checked by the owner; shipped in 0.14.2) |
| — | Remove several on-device AI tags at once: pick them on one item, or remove them from every selected item (ADR-074) | ✅ Done (CI green on Windows and macOS, PR #139; checked by the owner; shipped in 0.14.3) |
| — | Flight matching: export aviation photos with the camera's own capture time for matching outside Keepsake, import the matches with a dry run and a catalog backup, review them (ADR-075) | ✅ Done (CI green on Windows and macOS, PR #141; shipped in 0.15.0) |
| — | Flight matching review: Show its day and back, plain words, the photo beside the list, Accept writes the flight's keywords (replace on request), the file's notes read (on the ground, maybe elsewhere, bad airport), a year › month › day tree, most sure first, one decision for the same flight on the same day (ADR-075 updates) | ✅ Done (CI green on Windows and macOS, PR #143; shipped in 0.15.1) |
| — | Flightradar24 lookups: a registration with stray characters is cleaned before asking; one Flightradar24 says is not a registration is not asked again every minute | ✅ Done (CI green on Windows and macOS, PR #144; shipped in 0.15.1) |
| — | Flight matching: change the keywords before accepting: the photos' keywords with ✕, the chosen flight's missing keywords proposed in full, your own (any kind; an airport brings its country), written as settled (ADR-075 update) | ✅ Done (CI green on Windows and macOS, PR #146; shipped in 0.15.2) |
| — | Flight matching: a group's photos as a grid at Accept (thumbnails with the time to the ms; click to open and back; right-click to accept or reject; the main button applies both) | ✅ Done (CI green on Windows and macOS, PR #148; shipped in 0.15.3) |
| — | Edit suggestions for up to 10 photos at once: a tab each, Tick all, Ask for all, and one Send to Camera Raw with each photo's own values (a preset per non-RAW photo) (ADR-076) | ✅ Done (CI green on Windows and macOS, PR #150; shipped in 0.15.4; the owner found in Photoshop that the photos opened one at a time; fixed to open them together in one Camera Raw window, confirmed by the owner in Photoshop on 2026-12-20) |
| — | Face video: a person's best photo of each day (alone first), lined up on the eyes, oldest to newest, as a 1080 square MP4; pick the person, leave days out, pick a day's photo, dates, time per day; photos with no date in a panel of their own, dragged into a film strip in the owner's order (only those go in); 1 s a day by default; dated days drag into the owner's order (ADR-077) | ✅ Done (CI green on Windows and macOS, PR #153; shipped in 0.16.0; the owner has used the window on a real library, a finished video not yet confirmed) |
| — | Report → Faces: the whole width, faces with no name at 128 px, by date with no date first (ADR-068) | ✅ Done (CI green on Windows and macOS, PR #153; shipped in 0.16.0) |
| — | Report → Faces: Show picture (the whole photo a face is from, the face outlined) and Back to report; Name and Not a face wait 2 seconds, with Undo (ADR-068) | ✅ Done (CI green on Windows and macOS, PR #155; shipped in 0.16.1; not yet confirmed by the owner on a real library) |
| — | Burst videos (Tools): a smooth, uncropped video of a burst; the person's video with a photo a year or one year's days, by typed dates too (ADR-082); Duplicates: lists scroll apart, the picture big and editable, Hide duplicates | 🟡 Built and tested on Windows; CI not run yet; no real burst made into a video yet |
| — | Duplicates: only photos of one moment (a slider, 3 seconds at first), no chains, never two known aircraft; tick one or more to keep; marks left over can be taken off (ADR-083) | 🟡 Built and tested on Windows; CI not run yet |
| — | Burst videos: one press saved as several files is one photo, exact times, and the subject held steady without cropping (ADR-084) | 🟡 Built and tested on Windows; CI not run yet |
| — | Burst videos: a plane and the scenery behind it moved apart, light and zoom evened, the frame a little closer (ADR-085) | 🟡 Built and tested on Windows; CI not run yet |

---

## Flightradar24: a refused registration is not asked again every minute (2026-12-14)

- The dev log showed the render service failing `ai.fr24.aircraft` every minute for ever: `Flightradar24 did not accept the question: The provided aircraft registration 'CS-TXE\' is not a valid aircraft registration code`. The refusal was already not retried, but the registration stayed "never asked", so the automatic check (`ai.fr24_auto`, every minute) queued the batch again, and the batch failed on it before the registrations after it.
- `fr24::clean_registration`: letters, digits and hyphens only, upper case, outer hyphens off (`CS-TXE\` → `CS-TXE`). `run_batch` asks with it; the user's keyword is not changed. The answer is kept under the keyword and under the cleaned registration. Nothing left after cleaning: kept as not found, not asked.
- `fr24::is_not_a_registration`: Flightradar24's "is not a valid aircraft registration" refusal is final: the registration is kept as asked and not found (not asked about the weeks before either), a warning is logged, and the batch goes on. A slow-down (429) and network errors are still retried as before.
- Tests: `aircraft_tests.rs` +1 (`a_registration_flightradar24_refuses_is_cleaned_first_and_never_asked_again`, 57 pass). clippy and fmt clean.

## A RAW's later edits are passed on to its JPGs (ADR-072) (2026-12-10)

- The owner asked for an edited JPG to stay in step with later edits of its RAW (it took the RAW's keywords only once, ADR-069/071).
- `MetadataService::edit` and `edit_many` note the RAW's keywords, rating, label and comment before an edit and pass the change on to every asset made from it (`Derivations::made_from`), in the same write: keywords added or taken off, the JPG's own kept; rating, label, comment set when changed; the JPG's sidecar rewritten. One way; each JPG in its own savepoint, so one that fails leaves the RAW's edit standing.
- Tests: `edited_jpg_tests.rs` +1 (7 in all). Batch edit, keyword edit, face, safety audit and source-safety tests pass; clippy and fmt clean.

## Edited photos folders inside a library folder (ADR-071 fix) (2026-12-10)

- **Found in the owner's first try:** the edits folder `E:\Pictures\Edited JPEG\JPEG\JPEG` is inside `E:\Pictures`, already in the library, so **Add folder…** and **Match now** were refused ("already in the library") and none of its 2,103 JPGs were matched. The first JPG saved there then matched them all in one scan, with a catalog query per JPG over 130,000 files: about 100 s before the new JPG had its keywords and the grid caught up.
- `rebuild::folder_in_library` finds the volume holding a folder and its path on it; `edited_folder_add` (Add folder…, Match now) scans such a folder in place with `rescan_folder`, and adds it with `folder_add` only when no volume holds it.
- `rebuild::edited_elsewhere` reads the library's RAW names once (`Files::names`) into an index and looks every JPG up in it, in one read; `edited_folder::Roots` resolves the folders once instead of per file.
- Tests: `edited_jpg_tests.rs` +1 (an edits folder inside a library folder: found in place, the JPG there and a new Topaz JPG matched). The 6 edited-JPG tests and the 5 `edited_folder` unit tests pass; clippy and fmt clean.

## Edited photos folders (ADR-071) (2026-12-10)

- **Asked:** the edited JPGs are saved in another folder than the RAW, so ADR-069 did not copy their keywords. A setting naming the folder to watch, and matching by file name and date. Camera Raw saves `A7405195.jpg`; Topaz Photo adds what it applied (`A7405195-denoise.jpg`).
- **Built:**
  - Setting `[edited] folders` (`settings::EditedSettings`); commands `edited_folders`, `edited_folder_add` (saves it and scans it with `folder_add`), `edited_folder_remove`; Settings → **Edited photos folders** with Add folder…, Match now and Remove.
  - `RebuildOptions::edited_folders`, filled by the app for every folder scan; `rebuild::edited_elsewhere` matches each edited still in those folders with its RAW anywhere in the library (`Files::named_stem`, `edited_folder::candidate_stems` and `choose`: same name or name plus a suffix, taken within 2 s by the same camera model), then ADR-069's `inherit_derived` copies the keywords once. None or several RAWs: nothing copied, and the scan's problems say why.
- **Tests, run here (Windows):** `edited_folder` unit tests (4), `settings` (10 in the filter), `edited_jpg_tests.rs` (5, 2 new); mocked Playwright `edited-folders.spec.ts` (1) and `a11y.spec.ts` (2). fmt, clippy `-D warnings` (workspace, all targets), tsc, ESLint, Prettier clean. CI not run yet.
- **Not checked:** with real Topaz Photo and Camera Raw exports (that the JPGs keep the capture time and camera model) — see TEST_ME.md.

---

## An edited JPG shows up by itself and takes its RAW's keywords (ADR-069) (2026-12-09)

- **Asked:** a JPG saved by Photoshop or Topaz Photo beside its RAW (`A7405195.ARW` → `A7405195.jpg`) appeared only after Scan again, and should take the RAW's keywords.
- **Found:** scanning again grouped the JPG with the RAW as if the camera had shot the pair: the JPG became the original of a new asset, the RAW its `raw_pair`, and the RAW's own asset (with any keywords not in a Keepsake sidecar listing its files) was dropped.
- **Built:**
  - Folder watcher: `keepsake-platform::folder_watch` (the `notify` crate, approved by the product owner; CC0-1.0; 8.2 for the workspace's Rust 1.90) watches the library's volumes; `keepsake-core::folder_watch::Debouncer` waits until a new file's size settles (2 s); the app's `folder-watcher` thread scans the folder again as the maintenance job (the same `rescan_folder` as Scan again), waiting while an import or another job runs. `folder://done` carries `auto`.
  - Derivatives: `rebuild::edited_beside_raw` + `grouping::split_off` make a still beside a RAW already catalogued (and not in its asset) an asset of its own; a camera's new RAW+JPEG pair is grouped as before.
  - Keywords: `MetadataService::inherit_from_raw` copies every keyword (user and AI, AI sources and rejections), and the rating, label and comment where the JPG has none, once, writing its sidecar. Schema v25 `asset_derivations` and sidecar `keepsake:DerivedFrom` record `from-raw`; the inspector shows "Keywords from A7405195.ARW".
  - UI: an automatic scan is not announced on the Folders screen; the grid waits while something is selected, the viewer is open or a right-click menu is open (`menuOpen.ts`), then catches up.
- **Tests, run here (Windows):** `edited_jpg_tests.rs` (3), `folder_watch` unit tests (4), `grouping` split test, keepsake-platform `folder_watch_tests.rs` (3, one with the real OS watcher), the existing add-folder, rebuild, xmp, batch-edit and migration tests; mocked Playwright `edited-jpg.spec.ts` (2), and the whole mocked suite (224 passed). fmt, clippy `-D warnings`, tsc, ESLint, Prettier clean. CI (Windows and macOS) not run yet.

---

## Upload to Flickr: aircraft title and description, and the Keepsake tag (ADR-046 addition) (2026-12-08)

- **Asked:** a description field in the upload window; a generated description "flight XXX from Z to Y on Airline using Aircraft Type with registration ZZZZ"; the title "airline - registration" for aircraft photos; a tag "processed by Keepsake" on every picture.
- **Core:** new `flickr::text` (`Aircraft::of`, `title`, `description`) builds both from the photo's own aircraft keywords and leaves out what it lacks. `flickr::prepare` now suggests them; the photo's comment follows the sentence. `flickr::tags::KEEPSAKE_TAG` is added to every suggestion, kept even at Flickr's 75 tags.
- **UI:** `FlickrWindow` has an editable Description box per photo; the edited text is what is sent. The mock backend suggests the same.
- **Choices made (ADR):** airports stay as codes (the airport table has full airport names, not cities); a registration keyword is what makes a photo an aircraft photo; no Settings switch for the tag (it can be removed per photo).
- **Tests:** unit tests in `flickr::text` and `flickr::tags`; `flickr_tests.rs` checks the suggested title, description and tag and that the description is sent to Flickr; Playwright (mocked) `flickr.spec.ts`: the suggestions show and edits are sent as typed.

---

## Right-click menus stay inside the window (2026-12-08)

- **Reported:** "Right click menu on last row of pictures is not visible fully and I can not access the options I want."
- **Cause:** `ContextMenu` guessed its height as 32 px per action (`items.length`), and the item menu's entries are drawn as `children`, so it counted 4. With Read aircraft, an AI per provider, Add route and the rest, the real menu is far taller, and on the bottom rows it ran off the window. Its width was guessed as 260 px.
- **Fix:** the menu measures itself before it is painted (`useLayoutEffect`). It opens below and right of the pointer when it fits, else above or left, always 4 px inside the window. Taller than the window, it is capped at the window's height and scrolls; arrow keys, Home and End scroll the focused entry into view (the menu, never the grid). Every menu built on `ContextMenu` (photo, sidebar date and folder, viewer) gets this.
- **Tests:** Playwright (mocked) `menu-edge.spec.ts`: the bottom-right tile's menu lies inside a 700 px window with its last entry visible; in a 330 px window the menu scrolls and End reaches the last entry. Both failed before the fix (the menu ended at 865 px and 509 px).

---

## The photo menu acts on the photo right-clicked (2026-12-07)

- **Reported:** Read aircraft on a photo taken today (A7405195.ARW) came back with an old EgyptAir reading, several times over a few days.
- **Cause:** the grid and details item menu kept the right-clicked **row number** and built its actions (Read aircraft, Tag with AI, Read aircraft with AI, Add route…) from the view open at each render. When the view was opened again while the menu was open, the rows shifted and that row held another photo, so the action went to it. This happens after an import or a folder scan finishes, and in a report grid when the right-click itself moves the selection off photos an edit took out of the report. Read aircraft then listed that other photo, which had been read before, and showed its saved reading at once, reading nothing new. The user's library confirmed it: A7405195's only read (13:40) found an A220 with fin 135 (Air Canada C-FDUY, correct), no read logged since 5 December produced EgyptAir, and the EgyptAir readings belong to photos from 19 and 28 November.
- **Not the cause (checked):** saved readings are keyed by the photo's own id (random for imports, never by file name); the quick fingerprint covers the first MiB (EXIF date) so it did not match an older file; the same-shot neighbours and the fin table held nothing from EgyptAir.
- **Fix:** `useItemMenu` keeps the view it was opened in. In a new view it hides, finds its photo's row again by id (`view_index_of`) and shows again there, or closes if the photo is no longer listed.
- **Saved data:** nothing wrong was saved for the new photo; it simply was not read. Anything accepted in such a window went to the photo it showed, whose own reading it was. To redo a photo, use Read again in the review window.
- **Tests:** Playwright (mocked) `the photo menu reads the photo right-clicked, even when the list is opened again under it`: fails before (reads `a990` instead of the photo right-clicked), passes after. Mock test hooks `hide` and `emit`.

---






## Version 0.13.12 (2026-12-04)

- Version 0.13.12 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: Ask in plain English (PR #115) and its fix (PR #118), report grids follow tagging (PR #116), Add route's one accept for the same aircraft (PR #117). No schema change.

## Ask: everyday questions no longer come back empty (ADR-064 addition) (2026-12-04)

- **Reported:** "the natural language query does not seem to be working": a question gave no results.
- **Found** on a copy of the owner's library (no AI): "from Toronto" / "to London" asked for any From/To keyword; "777" matched a keyword named 777; "Boeing 737" matched only that exact type; "last summer" was not understood; "flights" and "best" were searched as words.
- **Fixed** in `keepsake_core::ask` (see ADR-064's addition) and the empty grid for a question (`GridView.tsx`).
- **Tests, run here (Windows):** `ask::` unit tests (1 new, 1 changed); `report_tests`; mocked `ask.spec.ts` (the empty answer); 50 typical questions on the library copy. fmt, clippy, tsc, ESLint, Prettier clean.

## Version 0.13.13 (2026-12-05)

- Version 0.13.13 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the face report (PR #121). No schema change.

## Face report: named people, unnamed faces and naming a group at once (ADR-068) (2026-12-05)

- **Asked:** "a face report: show me the identified faces and the numbers of pictures they are in, also want to see unnamed faces and do a batch naming function." Answers: **look-alike groups** (untick the wrong ones, name the rest), and a **Not a face** button for the ticked crops.
- **Found:** faces have a person only once named; Name and find looks for faces like someone already named. Nothing grouped the unnamed faces, so grouping is new.
- **Built:**
  - keepsake-core: `Faces::unnamed`, `Faces::confirmed_counts`; `ai::faces::report` (`report`, `group_unnamed`, `unnamed_groups`, `GROUP_MAX`); `people::name_faces` and `people::not_faces` (the sidecars follow, as `name_face` and `not_a_face`).
  - Tauri: `faces_report`, `faces_unnamed_groups`, `faces_name_many`, `faces_not_faces`; `FaceReportDto`, `FaceReportPersonDto`, `FaceGroupsDto`, `NameFacesDto`.
  - UI: Report → **Faces** (`FaceReportView.tsx`, `faceReport.ts`); the face crop from `NameFindWindow.tsx`; batches of 50 faces a call. Mock backend: the four commands.
- **Tests, run here (Windows):** `face_store_tests` (3 new: the counts, the groups, naming a group and Not a face with the originals untouched); `cargo test -p keepsake-app` bindings; Vitest `faceReport.test.ts` (4 new); Playwright mocked `face-report.spec.ts` (2 new) and the face-tree, name-find, people and report specs. cargo fmt, clippy, tsc, ESLint, Prettier clean.
- **Not run:** the real app on a library with faces; macOS (CI).

## Add route: one accept for the same aircraft (ADR-066) (2026-12-04)

- **Asked:** in Add route with several photos of one registration, the first accepted forces the accept on the others in the batch with the same registration or transponder code.
- **Built:** `aircraftRoute.ts` `sameAircraft`, `sameFlight`, `acceptedWith`, `alsoLine`; `RouteWindow.tsx` accepts them together and says how many more were added. UI only; no new command.
- **Tests, run here (Windows):** Vitest `aircraftRoute.test.ts` (3 new); Playwright mocked `aircraft.spec.ts` (1 new) and the Add route specs. tsc, ESLint, Prettier clean.
- **Not run:** the real app with OpenSky or Flightradar24 (would send questions with the owner's keys); macOS (CI).

## Report grids follow tagging (ADR-065) (2026-12-04)

- **Asked:** the To fill in reports' counts update as soon as tagging is done, and tagged photos leave the grid. Answer: a photo leaves **when you move on** (another photo selected or the viewer closed), so a second keyword can still be added to it.
- **Built:**
  - Tauri: `view_recount` (the count now and the places in the open view no longer matched; the view is kept) and `ViewRecount`; `state::gone`.
  - UI: `leaving.ts` (`leavingOf`, `mustReopen`); `state.tsx` counts again after every edit in a report grid (any report or Ask grid), opens the view again when the selection moves off the done photos or the viewer closes, and selects the photo moved to (`repick`); the status bar's count; the grid's **✓ done** badge; the aircraft report reloads after an edit. Mock: `view_recount`.
- **Tests, run here (Windows):** `cargo test -p keepsake-app` (1 new); Vitest (`leaving.test.ts`, 3 new); Playwright mocked all (1 new in `aircraft-fill-in.spec.ts`). cargo fmt, clippy, tsc, ESLint, Prettier clean.
- **Not run:** macOS (CI).

## Ask in plain English (ADR-064) (2026-12-04)

- **Asked:** query the catalogue in plain English, results in a grid, with Show its day and back. Answers: understood **on this computer first, then by the user's AI** for words left over; an **Ask button beside the search box**.
- **Built:**
  - keepsake-core `ask`: `Vocab::from_catalog`, the rules (`understand`), `ask` (rules, AI, or words), `describe`, `CloudTranslator` (the Tag with AI providers, no picture), `AskQuery::checked`.
  - Tauri: `ask` command and `AskAnswer`.
  - UI: Ask button and Ctrl+Enter in `Toolbar.tsx`; `ask.ts`; the heading with "Understood by … as: …" in `App.tsx`; the report section's `ask`; Show its day and "Back to your question" (`uiModel.canShowDay`, `dayJump.ts`). Mock: `ask`.
- **Tests, run here (Windows):** keepsake-core `ask::` unit tests (8 new) and `report_tests` (2 new); `cargo test -p keepsake-app`; Vitest all (4 new); Playwright mocked `ask.spec.ts` (2 new) and the day-jump, fill-in, a11y, keyboard, library and drop specs. cargo fmt, clippy, tsc, ESLint, Prettier clean.
- **Not run:** a question to a real AI (needs a key; the request is checked against the providers' formats in the unit tests); macOS (CI).

## Version 0.13.11 (2026-12-04)

- Version 0.13.11 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the To fill in tiles in the aircraft report, Show its day from its photos (PR #113). No schema change.

## Aircraft report: the Waiting for review tile opens them (ADR-043 addition) (2026-12-03)

- **Asked:** what the 2,634 waiting for review are and how to get to them; then "make the waiting tile open the review window".
- **Built:** core `Ai::waiting_aircraft_ids` (the reads the tile counts, latest taken first); Tauri `aircraft_waiting_ids`; UI job `{ waiting: true }` in the review window (nothing read, Stop does nothing), the tile a button with a title, the report's hint line updated; mock backend.
- **Tests, run here (Windows):** `aircraft_tests` (56, 1 new); mocked Playwright `report.spec.ts` (13, 1 new); tsc, ESLint, Prettier, cargo fmt and clippy clean.
- **Not run:** the app window.

## Aircraft photos still to fill in (ADR-063) (2026-12-04)

- **Asked:** two reports under Tools → Report: aircraft photos with nothing named, and registrations from 2023 on without flight information, as date-ordered grids, with Show its day / Back to aircraft working from them. Answers: **tiles in the Aircraft report**; Show its day from **every** grid the aircraft report opens.
- **Built:**
  - keepsake-core: `SearchQuery.aircraft` (the aircraft report's photos, one SQL for both); `AircraftTotals.nothing_named`, `registration_no_flight`; `FLIGHT_KINDS` (Add route's `route::KINDS` now points to it), `NO_FLIGHT_FROM`.
  - Tauri: `Query.aircraft`, the two totals.
  - UI: the **To fill in** box in `AircraftReportView.tsx` (`FILL_IN` in `aircraftReport.ts`); report sections from the aircraft report flagged `aircraft`; `canShowDay`, `DayJump.tree` and `open` dropping the way back in `uiModel.ts`; `dayJump.ts` offers Show its day there and names the grid Back goes to. Mock: the `aircraft` filter and the totals.
- **Tests, run here (Windows):** `report_tests` (3 new); Vitest `dayJump.test.ts` and `aircraftReport.test.ts` (7 new); Playwright mocked `aircraft-fill-in.spec.ts` (2 new) and `day-jump.spec.ts`. cargo fmt, clippy, tsc, ESLint, Prettier clean.
- **Not run:** the app window; macOS (CI).

## Version 0.13.10 (2026-12-02)

- Version 0.13.10 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: a fin at two airlines told apart by the photo's type (PR #110). No schema change.

## Read aircraft: a fin at two airlines, told apart by the photo's type (ADR-052 addition) (2026-12-02)

- **Asked:** "fins that are very clear and that are in the fin table are being misread": A7S09744.ARW (fin 516) and A7401763.ARW (a tail fin read that "was working and now it does not").
- **Found:** nothing recent broke it; in the November backups neither photo had a fin read at all (fin reading came later). A7401763 reads 545 at 84%, but no airline is read or tagged and the fin table has 545 at Air Canada (C-GMLZ, a 737 MAX 8) and at Air Canada Express (C-FXJF, an E175), so the fin alone gave no answer. 54 of the table's fins are at more than one airline. A7S09744's 516 is on the open nose gear door, turned sideways, about 15 px across and nearly edge-on: run on the full-size picture, the detector finds nothing there, enlarged three times and turned upright it reads "56" (not changed: a guessed fin can match the wrong aircraft; Read aircraft with AI reports fins).
- **Built:** `fins::any_airline` keeps, of the airlines' registrations, those whose type (register, else lookup) is one the photo shows (`shown_types`: read and the AI's, its look, its `Aircraft|Type|…` keywords); one left is offered.
- **Tests, run here (Windows):** `aircraft_tests` (55, 1 new), `aircraft_cloud_tests` (9), the aircraft unit tests (107); cargo fmt and clippy (`--workspace --all-targets -D warnings`) clean.
- **Not run:** the app window (see TEST_ME).

## Version 0.13.9 (2026-12-01)

- Version 0.13.9 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: Read aircraft with AI reads every marking and works out the registration (PR #106), is sent the aircraft the photo is of (PR #108); Show its day and Back to aircraft (PR #109). No schema change.

## Show its day and Back to aircraft (ADR-062) (2026-12-01)

- **Asked:** from a photo in the aircraft tree, a fast toggle to that photo's date in the date tree, and another back to the aircraft tree where it was. Answers: in the **photo's right-click menu**; **Ctrl+D (⌘D)**, the same key both ways.
- **Built (UI only):**
  - `uiModel.ts`: the sidebar's tree is UI state (`tree`, message `tree`); `toDay` (the photo's day, no filters, the way back kept in `dayJump`) and `backFromDay` (section, filters, sort and view back); `pick` (the photo to select) and `picked`; `dayOf`.
  - `state.tsx`: starts on the remembered tree and keeps it; selects `pick` through `view_index_of` once the view for the new query is open.
  - `Sidebar.tsx`: follows `s.tree`; on another tree, its remembered scroll set before painting and the keyboard put on its open line; after Show its day, the day's line scrolled into view once its month is loaded.
  - `dayJump.ts`: the menu entries (Show its day, greyed out with no date; Back to aircraft) and what Ctrl+D does; used by the `GridView` and `DetailsView` menus and `App.tsx`'s shortcut. `treeMemory.ts`: `rememberedTree` / `keepTree`.
- **Tests, run here (Windows):** Vitest all 169 (12 new: `dayJump.test.ts` 11, `treeMemory.test.ts` 1); Playwright mocked `day-jump.spec.ts` (3 new) and the tree, drop, keyboard, calendar, menu and a11y specs that touch the sidebar. tsc, ESLint, Prettier clean.
- **Not run:** the app window; macOS (CI).

## Read aircraft with AI: cropped to the aircraft the photo is of (ADR-060 addition) (2026-12-01)

- **Asked:** why Claude, ChatGPT and Gemini all called a clearly marked Lufthansa A350 (A7_06425.ARW, 2021-06-13) an Air Canada aircraft.
- **Found:** the picture is cropped to the surest aircraft before it is sent. Run on the photo, the installed finder gave a background Air Canada 787 0.827 and the Lufthansa, which fills half the frame but runs off its edge, 0.802; so all three AIs were sent only the blurred 787 (Claude: "a blurred Air Canada aircraft with the red maple leaf on the tail").
- **Built:** `cloud_read::subject` picks the biggest box for how sure (area × score) instead; `prepare` crops to it. Nothing else changes.
- **Tests, run here (Windows):** `cloud_read` unit tests (13, 1 new with this photo's boxes) and `aircraft_cloud_tests` (9); cargo fmt and clippy (`--workspace --all-targets -D warnings`) clean.
- **Not run:** a real request for this photo (needs a key; see TEST_ME).

## Read aircraft with AI: every marking, the registration worked out, a search online (ADR-061) (2026-12-01)

- **Asked:** make the AI read "more of the equivalent of read aircraft reading everything it can" and work out the registration: the fin at the top of the tail, the registration on the sides and under the wings, the type, the aircraft's name, the airline, and the fin or last characters of the registration on the nose gear door. Answers: the AI may name a registration it works out, labelled and checked; the name becomes a keyword and is used to find the registration; a partial registration is completed from what Keepsake knows and also matched online; renamed **Read aircraft with Claude**.
- **Built:**
  - Core: `cloud_read` asks for every marking and where (schema `aircraft_markings`), checks the fin, partial registration, name and worked-out registration (`CloudRead` gains them, JSON with defaults), and with `enqueue(…, search)` searches the web when nothing is read surely (`clues`, `search_task`, `parse_search`, `check_search`; `RegistrationReader::search`; meta key `aircraft.ai_search.<asset>`). `Candidates::set_cloud` adds the AI's type (80%) and fin. New `worked_out` module: the AI's own, a partial registration matched to the airline's known aircraft (fin table, registers via `Ai::register_ending`, tagged photos), a name matched to tagged photos, the search's find; `scan::offer_full` offers them, ticked only when alone and the lookup's airline and type match the photo, and offers `Aircraft|Name|…` (accepted by `is_aircraft_keyword`). `cloud::Task::web_search`: no picture, no schema, the provider's web search tool (Claude `web_search_20250305`, OpenAI `web_search`, Gemini `google_search`), answer text joined across citations.
  - Tauri: `aircraft_cloud_read(…, search)`; `AircraftCloudReadDto` gains the markings and `online`; `AircraftReviewItemDto.workedOut`.
  - UI: renamed entries and the viewer's **Read with AI** button; **Search online** in the hint dialog (on unless turned off, remembered); the review window lists each marking and where, the search's result, and labels worked-out registrations; help text.
- **Tests, run here (Windows):** `cloud_read` unit tests (12, 3 new) and `aircraft_cloud_tests` (9, 3 new); all `ai::` unit tests (189) and `aircraft_tests` (53); `keepsake-app` (154, bindings regenerated); Vitest `aircraftCloud` and `aircraftReview` (23, 4 new); Playwright mocked `aircraft-cloud.spec.ts` (10, 1 new) and `menu-reasons` (2). tsc, ESLint, Prettier, cargo fmt and clippy (`--workspace --all-targets -D warnings`) clean. Checked by eye in the mocked UI (`?aircraftmarks=on`): the dialog with Search online, then the review window's lines and labels.
- **Not run:** a real request with web search to Claude, ChatGPT or Gemini (needs a key; see TEST_ME); the app window.

## Version 0.13.8 (2026-11-30)

- Version 0.13.8 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the photographer's hint for Read registration with AI (PR #104). No schema change.

## Read registration with AI: the photographer's hint (ADR-060 addition) (2026-11-30)

- **Asked:** let the photographer steer the AI read with hints ("this is a WestJet 737", "the registration is on the nose gear door", "ignore the aircraft in the background", "Canadian registrations start with C-"). Answers: "a free format from the photographer to be entered before the API call is made" (per photo only, nothing in Settings), and a dialog every time.
- **Built:**
  - Core (`ai::aircraft::cloud_read`): `task(cropped, hint)` puts the hint after the question as a `<note>` with a reminder that the photo wins; the system prompt gains one paragraph saying the same; with no hint the question is unchanged. `tidy_hint` keeps line breaks, tidies the rest and cuts at `MAX_HINT` (1,000 characters). `enqueue(…, hint)` keeps it in `library_meta` (`aircraft.ai_hint.<asset>`) until the job sends it; `stop` removes a waiting one. `CloudRead::hint` keeps it with the read (`Candidates.cloud`). `RegistrationReader::read` takes the hint. `Meta::remove` added.
  - Tauri: `aircraft_cloud_read` takes an optional `hint`; `AircraftCloudReadDto.hint`.
  - UI: `CloudHintDialog` (one app-level dialog, state `cloudHint`) opens from every Read registration entry (grid, details, viewer menu and button): free text that starts from the last hint (local storage), a count, Clear, Cancel, Send; Enter sends, Shift+Enter is a new line. The review window shows **Your hint: …** under the reasoning.
- **Tests, run here (Windows):** `cloud_read` unit tests (9, 3 new) and `aircraft_cloud_tests` (6, 1 new); Vitest all 153 (3 new); Playwright mocked `aircraft-cloud.spec.ts` (9, 2 new; the others now send through the dialog) and `menu-reasons` (11 passed). `keepsake-app` tests (152; the bindings regenerate unchanged). tsc, ESLint, Prettier, cargo fmt and clippy (`--workspace --all-targets -D warnings`) clean. Checked by eye in the mocked UI: the dialog, then **Your hint** in the review window.
- **CI:** the first run failed on macOS: two of the new e2e tests lost keyboard focus to the tile behind the box (the closing menu and the grid hand focus back, at times after the box took it). Fixed: focus going behind the box returns to the hint, and Escape closes it from a window listener; the tests now send focus away on purpose. Green on Windows and macOS (PR #104). The release PR's macOS run then showed what was typed being replaced: on macOS a text box focused again selects all its text, so the next key replaced the hint. Fixed in the release PR (#105): the caret is kept when the hint loses focus and put back when focus returns, and the box selects its text once, as it opens, not on a timer. The test makes the box select all on focus, as macOS does, and steals focus twice, once between lines and once mid-line.
- **Not run:** a real request to Claude, ChatGPT or Gemini with a hint (needs a key; see TEST_ME); the app window.

## Version 0.13.7 (2026-11-30)

- Version 0.13.7 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: small and widely spaced letters read enlarged and joined (PR #101), and a read with only a fin no longer dismissed (PR #102). No schema change.

## Read aircraft: a read with only a fin is not set aside (2026-11-30)

- **Asked:** A7_00829.JPG: the review window offers the right registration from its fin, yet the photo shows as Dismissed.
- **Found:** a read that found nothing is set aside as it is read and again when the review window opens (`EMPTY_READ`). That test looked at registrations, airlines, types and the look, not at fins. So a read with only a fin (its airline from the photo's keyword or the fin table, ADR-052 addition) was dismissed at once. Reading a folder again for its fins kept that earlier automatic dismissal too.
- **Built:**
  - `EMPTY_READ` also needs no fin, so such a read is kept waiting as it is read.
  - `scan::dismiss_empty` (the window's first ask) sets aside a fin-only read only when the fin table gives it no registration at any confidence.
  - Fin-only reads dismissed as they were read (`reviewed_ms = made_ms`) wait for review again the next time the window opens. Those the user dismissed stay dismissed.
  - `put_aircraft_read`: reading again while keeping the review no longer keeps the automatic dismissal of a read that found nothing.
- **Tests, run here (Windows):** `a_read_with_only_a_fin_is_set_aside_only_when_the_fin_gives_nothing`; `aircraft_tests` and `aircraft_cloud_tests`; `ai::aircraft` unit tests; clippy and fmt. **Not run:** CI, and in the app window.

## Read aircraft: small and widely spaced letters read enlarged (2026-11-30)

- **Asked:** A7_06124, 06125 and 06126 (2021-06-09) show a clear AIR CANADA, fin 455 and C-GIUF, yet were read as ANA with no registration.
- **Found:** the text detector saw the A321 at its own size. Air Canada's widely spaced title came out in pieces (`CAN`, `A`, `VA`), none of them a name, and C-GIUF (about 12 px high) was not found at all. ANA was a piece of CANADA read alone (on the edited JPEG).
- **Built:**
  - `ocr::joined`: boxes on one line (leaning alike, about as high, gaps at most 1.5 × their height) are also read as one line: `AIR` `CAN` `AD` give `AIRCANAD`, which is Air Canada.
  - `scan::read_enlarged`: when nothing read on an aircraft is a registration, the aircraft cut out (at most 3600 px long) is read again twice as big, in overlapping pieces of 1280 px so that the detector sees each one whole.
- **Result on the three photos:** 06126 now reads C-GIUF and Air Canada. 06125 reads CANADA, GIUF and fin 455; 06124 reads fin 455 (its title, at 30° as it climbs, is still not read). The fin table and the burst (all three within 3 s) give C-GIUF for both.
- **Checked on the owner's photos (read only):** 22 ARW files with earlier reads: the same 14 registrations, no new wrong ones. A photo with no registration read takes longer (2–36 s instead of 1–6 s).
- **Tests, run here (Windows):** unit `pieces_of_one_line_are_joined`, `an_aircraft_with_no_registration_read_is_read_again_enlarged`; all `ai::aircraft` unit tests (99), `aircraft_tests` (52); clippy and fmt.
- **CI:** green on Windows and macOS (PR #101). **Not run:** in the app window.

## Version 0.13.6 (2026-11-30)

- Version 0.13.6 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: Read registration with AI (PR #98) and a fin with no airline read (PR #99). No schema change.

## The viewer greys out Name and find and Edit suggestions on a video (2026-11-29)

- **Asked:** grey out Name and find and Edit suggestions in the viewer too (they were hidden on a video).
- **Built:** `Viewer.tsx`: both buttons are shown for every item, greyed out on a video with the tooltip **Photos only: this is a video** (`menuReasons.photosOnly`), like Read registration. The Faces toggle (P) is greyed out the same way ("grey out the Faces toggle too"); P still does nothing on a video.
- **Tests, run here (Windows):** Playwright mocked `aircraft-cloud.spec.ts` (all three buttons on a video), `name-find.spec.ts` (looks for an enabled button; all four buttons on a video), `edit-advice`, `viewer`, `a11y`, `people` (40 passed). tsc, ESLint, Prettier clean.
- **CI:** green on Windows and macOS (PR #98).

## A Read registration button in the viewer (ADR-060 addition) (2026-11-29)

- **Asked:** add a Read registration button to the viewer toolbar.
- **Built:** `Viewer.tsx`: **Read registration** beside Read aircraft, greyed out on a video with the tooltip **Photos only: this is a video** (first hidden for videos; changed on request); it opens a small menu (`ContextMenu`, `viewer-cloud-read-menu`) of `useCloudRead`'s entries for the photo.
- **Tests, run here (Windows):** Playwright mocked `aircraft-cloud.spec.ts` (7, 2 new), `viewer`, `a11y`, `keyboard` (36 passed). tsc, ESLint, Prettier clean.
- **CI:** green on Windows and macOS (PR #98).

## Read registration with AI in the details view and the viewer (ADR-060 addition) (2026-11-29)

- **Asked:** add Read registration with AI to the viewer's and the details view's right-click menus too.
- **Built:** `components/useCloudRead.ts` (which AIs have a key, asked again as a menu opens, and the menu items), used by the grid, the details view (`useItemMenu` actions, greyed out for several rows or a video) and the viewer (`ItemMenu` actions for its item). Only this entry was added to those two menus.
- **Tests, run here (Windows):** Vitest all 150; Playwright mocked `aircraft-cloud.spec.ts` (5, 3 new), `show-in-folder`, `viewer`, `keyboard`, `open-in`, `a11y`, `menu-reasons`, `edit-advice`, `name-find` (51 passed). tsc, ESLint, Prettier clean.
- **CI:** green on Windows and macOS (PR #98).

## Greyed-out menu entries say why (ADR-060 addition) (2026-11-29)

- **Asked:** add the disabled-menu tooltips to the other entries too (queued since 0.13.0: Name and find, greyed out on a video, looked broken).
- **Built:** `menuReasons.ts` (`photosOnly`, `routeReason`, the shared reasons); the grid's item menu uses them for Add route, Fill in route keywords, Upload to Flickr, Name and find and Edit suggestions, and Read registration with AI shares them. The tooltip of a greyed-out entry is its reason; an enabled one still says what it does.
- **Tests, run here (Windows):** Vitest all 150 (new `menuReasons.test.ts`); Playwright mocked `menu-reasons.spec.ts` (new), `aircraft-cloud`, `aircraft`, `flickr`, `name-find`, `edit-advice` (52 passed). tsc, ESLint, Prettier clean.
- **CI:** green on Windows and macOS (PR #98).

## Read registration with AI (ADR-060) (2026-11-29)

- **Asked:** a right-click option for exactly one photo that sends a full-size copy (not the thumbnail) to Claude, ChatGPT or Gemini to read the aircraft registration, offered through the Read aircraft review and checked against the registration lists and lookup; greyed out with the reason for several items or a video; and the AI's reasoning shown with its answer. Chosen: the AI picked in the menu; cropped to the aircraft; offered for review.
- **Built:**
  - Core: `ai::aircraft::cloud_read` (jobs `ai.aircraft.claude/openai/gemini`; `prepare` crops to the surest aircraft and shrinks to 3000 px, `fit_jpeg` keeps it under 3.5 MB; the question and schema with `reasoning`; `check` against `marks::registration` and the airline list; `store` keeps it in `Candidates::cloud` and reopens the review; `CloudReader` over `cloud::send`; `installed_finder`). `Candidates::set_cloud`; `scan::read_asset` keeps an AI's answer; `EMPTY_READ` never counts a read with an AI's answer as empty; `reopen_aircraft_read`. Render service: `with_registration_reader`; the cloud worker takes the new jobs and looks the registration up.
  - Tauri: `aircraft_cloud_read` (key and photo checked, then queued); `aircraft_read_stop` also stops it; the review's status counts it; `AircraftCloudReadDto` on each review item.
  - UI: `aircraftCloud.ts` (the entries and their reasons, the window's lines); the grid's item menu (keys asked again each time it opens); the review window's AI block (answer, model, airline, type, **Why**, what was sent) and marks labelled "(Claude, 80%)"; Help → Read aircraft. Mock: `aircraft_cloud_read` and an AI answer in `aircraft_review`.
- **Tests, run here (Windows):** core `cloud_read` unit tests, `aircraft_cloud_tests` (new), `aircraft_tests`, `suggest_tests`, the aircraft unit tests, `keepsake-app` (bindings regenerated); Vitest `aircraftCloud` (new), `aircraftReview`, `help`; Playwright mocked `aircraft-cloud.spec.ts` (new), `aircraft.spec.ts`, `edit-advice.spec.ts`. fmt, clippy `-D warnings`, tsc, ESLint, Prettier clean.
- **CI:** green on Windows and macOS (PR #98). **Not run:** against a real provider (no key was used here) or in the installed app.

## Read aircraft: a fin with no airline read (ADR-052 addition) (2026-11-29)

- **Asked:** Read aircraft offered nothing for photos with the fin very visible (A7_08170.ARW, A7_08043.ARW), whose airline the owner had tagged before reading.
- **Found (in the catalog, read only):** both reads had the fin (116, 114) at 99% and the type painted, but no airline read; the fin table had Air Canada 116 = C-GNAM and 114 = C-GMZY; both photos had the keyword `Aircraft|Airline|Air Canada`. The fin was only looked up with an airline read on the photo.
- **Built:** `fins::offer` takes the airline from the read, else the photo's `Aircraft|Airline|…` keywords, else every airline in the table (`Ai::fins_any_airline`; one registration or none; unticked unless the type agrees); `FromFin::airline_by`, `AircraftFromFinDto::airline_by`; the window's mark says where the airline came from. No re-read needed: the offer is made when the window opens.
- **Tests, run here (Windows):** core `aircraft_tests` (52, 1 new), `fins` unit tests, `keepsake-app` (bindings); Vitest all 142; Playwright mocked `aircraft.spec.ts` (31). fmt, clippy `-D warnings`, tsc, ESLint, Prettier clean.
- **CI:** green on Windows and macOS (PR #99).

## Version 0.13.5 (2026-11-29)

- Version 0.13.5 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC’s example) and its release notes: a render run no longer hangs when a thumbnail is queued after the thumbnail worker stopped (PR #96). No catalog change.

## A render run no longer hangs when a thumbnail is queued late (2026-11-29)

- **Asked:** Windows CI on main (run 46305299979, 0.13.4) hung for 100 minutes in `aircraft_tests::a_photo_whose_file_is_away_is_read_from_its_thumbnail_or_waits` until cancelled; find the cause, fix it in core, and stop a hang from running for 6 hours.
- **Cause:** the fingerprint worker gives way while a thumbnail job is ready (`stills_waiting`), but unlike the AI, face and aircraft workers it did not check that a thumbnail worker was still running (`Shared::stills_live`). With `until_empty`, the thumbnail worker stops at once on an empty queue. When the aircraft worker then found no thumbnail for b and queued one (`wait_for_thumb`), that job stayed ready with nobody to make it. If the fingerprint worker had not yet made its first check, it then waited 5 s at a time for ever, and `run()` never joined it. It only happened when the fingerprint thread started late (a busy runner), which is why the same code passed an hour earlier.
- **Built:** `RenderService::fingerprint_wait` (a thumbnail is ready **and** a thumbnail worker is still running), used by the fingerprint worker. CI: `timeout-minutes: 90` on the Windows job (normally about 50 minutes) and `60` on the macOS job (about 20).
- **Tests, run here (Windows):** reproduced by delaying the fingerprint worker's start by 2 s (local only, not committed): the test hung until killed after 60 s; with the fix it passed in 2.4 s with the same delay. New unit test `render::service::tests::the_fingerprint_worker_waits_for_thumbnails_only_while_a_thumbnail_worker_runs`; `aircraft_tests` `a_photo_whose_file_is_away…`. fmt, clippy `-D warnings` (keepsake-core) clean.
- **CI:** green on Windows and macOS (PR #96).

## Version 0.13.4 (2026-11-29)

- Version 0.13.4 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC’s example) and its release notes: drop photos on the aircraft or face tree to tag them (ADR-059, PR #94). No catalog change.

## Drop photos on the aircraft or face tree to tag them (ADR-059) (2026-11-29)

- **Asked:** drag one or more photos onto a line of the aircraft tree to give them that airline, type and registration in place of their others; drag them onto a name in the face tree to make them that person's and drop the other names. Chosen: on an airline or type line, the deeper tags are kept; on a name, a photo's single face is confirmed as that person.
- **Built:**
  - Core: `metadata::Change::ReplaceKind` (each keyword replaces the item's others with the same parent; names compared ignoring case; a keyword with no parent is refused; items already so are not written). `people::tag_person` (one face: confirmed as the person, "not this person" forgotten; several faces: other people's confirmed faces unnamed; then `People|<name>` in place of other `People|…` keywords via `edit_many`).
  - Tauri: `edit_replace_keywords` (through `edit::apply`), `faces_tag_person` (inline up to 50, then a thread with `edit://progress`).
  - UI: a press on a selected tile and a drag carries the selection (`GridView` `startCarry`, mouse events, not HTML drag and drop); the label `drag-carry`; lines with `data-drop` (`nameTree.ts` `TreeDrop`: named airlines, types, registrations and people), outlined while over them (`drop-over`); `treeDrop.ts`. Esc cancels; a click without moving still selects one tile. Mock: `edit_replace_keywords`, `faces_tag_person`, and `shown` for tests.
- **Tests, run here (Windows):** core `batch_edit_tests` (new: `dropped_on_an_aircraft_line_the_named_kinds_are_replaced`), `face_store_tests` (new: `photos_dropped_on_a_name_are_that_persons_only`), `safety_audit_tests`, `tag_edit_tests`, `selection_summary_tests`, `ai_tests`, `report_tests`; Vitest all 142 (new cases in `nameTree.test.ts`); Playwright mocked all 195 (new `drop-to-tag.spec.ts`). fmt, clippy `-D warnings` (keepsake-core, keepsake-app), tsc, ESLint, Prettier clean. Checked in the browser preview (mock): the label and outline while dragging, the keywords after.
- **CI:** green on Windows and macOS (PR #94). **Not run:** in the installed app.

## Version 0.13.3 (2026-11-29)

- Version 0.13.3 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC’s example) and its release notes: fast keyword edits (PR #92). **Catalog change:** schema v24 (an index on `tags(parent_id)`); 0.13.2 and older cannot open a library after 0.13.3 has opened it.

## Faster keyword edits (2026-11-29)

- **Asked:** adding and removing keywords is slow, for one item and for many.
- **Found (timed on a copy of the real catalog: 129,263 items, 2,656 tags, 367,245 tag assignments; sidecars sent to a scratch folder, nothing written to the library or the network drive):**
  - After every edit the toolbar reloads its tag list (`facets` → `Tags::counts`). That query matched every tag's path against every other's with `LIKE` and then joined all assignments: **123 s** (119 s on a second run), so one CPU core was busy for two minutes after each edit, and edits made in that time started more of them. This was the main cause.
  - Each item's edit read its tags twice through a recursive query over the whole tag tree (`Tags::for_asset`, 7 ms each), and removed unused tags by checking all 2,656 of them (`prune_unused`, 8 ms; `tags.parent_id` had no index, so each check scanned the table). The edit took about 30 ms per item: 36 ms add and 53 ms remove for one item, 6.0 s add and 6.6 s remove for 200.
  - Sidecars: every volume in this library is read-only, NAS ones included, so Keepsake writes its sidecars to the library's mirror on the local disk (`C:\Keepsake\Library\sidecars`, 56,162 rows), never beside the photos. The 13,212 `beside` rows are older sidecars from other programs, found when the folders were added (the newest is from 2026-09-27). The harness's scratch mirror is on the same local disk, so its timings match what the app does.
- **Built:**
  - Schema v24 (`0024_tags_parent.sql`): an index on `tags(parent_id)`. As with every schema change, a library opened by this build cannot then be opened by an older one.
  - `Tags::counts` counts in one pass over `asset_tags` in asset order, with each tag's parents known (`TagTree`). The results are the same: a test checks it against a plain count, and the old code gave the same list.
  - `Tags::for_asset` walks up from the item's own tags.
  - `MetadataService::set_user_tags` removes only the keywords it took off, and then their parents while unused (`Tags::prune_paths`). Before, it checked the whole table. Other unused tags are left for `prune_unused` (rebuild, AI tags).
- **After (same copy):** tag list 123 s → **0.53 s**. One item's tags 7 ms → 0.4 ms. Edits: 25 ms add and 12 ms remove for one item, 2.3 s add and 2.0 s remove for 200 (about 11 ms per item, mostly the sidecar's flush to disk and rename).
- **Tests, run here (Windows):** new `tag_edit_tests`: keyword edits reach the sidecar, only unused tags are removed (an AI's copy keeps it), originals unchanged, and the tag list at 3,000 tags and 33,000 assignments matches a plain count. Against the old code this last test failed (16 s). Also run: `catalog_tests`, `selection_summary_tests`, `ai_tests`, `face_store_tests`, `aircraft_tests`, `rebuild_tests`, `flickr_tests`, `browse_tests`, the lib `migrations` tests; fmt; clippy `-D warnings` on keepsake-core. No UI or Tauri change.
- **Then, sidecars side by side (asked: look into it):**
  - On the NAS (`\MYCLOUD-92LNT0`), reading 60 sidecars not read before took 85 ms each one at a time, 28 ms each with 4 at once, and 32 and 34 ms with 8 and 16 (read only; nothing was written there). This matters only for a writable volume on the NAS; this library has none.
  - `MetadataService::edit_many(ids, &Change)`: 16 items per catalog write. Each item is in a savepoint, so one that fails (for example, gone from the catalog) leaves no trace. Their sidecars are then written 4 at a time (`std::thread::scope`, no new dependency), and the write commits only once every one is written, as before. If one cannot be written, the write rolls back and those 16 are edited one at a time, so the failure is reported for its own item. An item the change leaves as it was (a keyword taken off items of which only some have it) is no longer written. `metadata::Change` covers rating, label, comment, keywords, time shift and time zone. The single-item methods use it too.
  - Tauri `edit::apply` calls `edit_many`: inline up to 50 items as before, then in the background 200 at a time with progress after each 200.
  - On the catalog copy with a local disk, 200 items went from 3.0 s to 1.7 s (about 15 ms to 8.5 ms per item). That is what this library gets, since all its sidecars are on the local disk. A writable volume on a NAS would gain more; that was not measured.
  - Tests: new `batch_edit_tests` (24 items across batches reach their sidecars; untouched items are not rewritten; an unknown item fails alone; a sidecar that cannot be written fails only its item, which keeps its old rating). Also run: `add_folder_tests`, `ai_tests`, `aircraft_tests`, `face_store_tests`, `rebuild_tests`, `selection_summary_tests`, `source_safety_tests`, `tag_edit_tests`, `catalog_tests`, keepsake-cli `shift`; fmt; clippy `-D warnings` on keepsake-core and keepsake-app.
- **Not done:** sidecar writes on a NAS were not timed. Asked and allowed, but skipped once it was clear this library never writes sidecars there. The sidebar's count of files not yet fingerprinted (555 ms, every 15 s and after each edit) is also left.
- **CI:** green on Windows and macOS (PR #92). **Not run:** in the installed app.

## Version 0.13.2 (2026-11-29)

- Version 0.13.2 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC’s example) and its release notes: a US registration with a letter read for a digit (FedEx's N319FE, PR #90). Also on main since 0.13.1: the aviation website page (PR #89), not part of the app. No catalog change.

## Read aircraft: a US registration with a letter read for a digit (2026-11-29)

- **Asked:** A7_04866, A7_04867 and A7_04868.ARW (2020-04-02, FedEx) have very clear registrations, yet none was read. Thought to be like Porter's flag, with the US flag before the mark.
- **Found:** not the flag. The mark is read plainly, but as `N3I9FE` (99 %), a capital I for the 1 of FedEx's N319FE. A US mark is digits and then at most two letters, never I or O, so it was dropped. Two of the three (A7_04867, A7_04868) had also been read from their thumbnails (`full_size` 0), likely while the network drive was away; at full size A7_04868 reads N319FE as it is.
- **Built:** `marks::us_digits_again`, the US counterpart of the Japanese and Korean fix (`JAO2WJ` → `JA02WJ`): in a word `N…` that fails as it is, I and L before its last digit are read as 1 and O as 0, kept only when it is then a US mark. The closing letters are never changed (they are never I or O), and a leading zero is still not a mark.
- **Checked on the photos (a throwaway probe on copies in the scratchpad):** before, A7_04866 and A7_04867 read no registration; after, all three read N319FE beside FedEx.
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (US cases added to `registrations_are_recognised_by_their_shape`; 1 new: `a_us_mark_with_a_letter_read_for_a_digit_is_read`, from the lines read from A7_04866, no media); `aircraft_tests`; fmt, clippy.
- **Not run:** in the installed app; CI; macOS. Photos read before need Read aircraft again.

## Version 0.13.1 (2026-11-28)

- Version 0.13.1 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC’s example) and its release notes: Chinese registrations with a letter between digits read (B-20C6, PR #87). No catalog change.
## Read aircraft: Chinese registrations with a letter between digits (2026-11-28)

- **Asked:** A7_09829.ARW (2020-11-27, China Southern's Boeing 787-9 B-20C6) shows the registration plainly under the wing and on the fuselage, yet no registration was read.
- **Found:** the text was read well: `B-20C6` at 99 % and 100 % from the whole photo and again from the aircraft cut out. But `marks::registration` dropped it. China's marks were allowed only as `B-####`, `B-###@` and `B-##@@` (`#` digit, `@` letter), and `B-20C6` is digit, digit, letter, digit. The type, the airline and the fin were found as before.
- **Built:** the three mainland shapes are now one, `B-##**`: two digits, then two letters or digits in any order. Taiwan's `B-#####` and Hong Kong's and Macau's `B-@@@` are unchanged. A letter in the first two places (`B-2C06`) is still not a mark.
- **Checked on the photo (a throwaway probe on a copy in the scratchpad):** before, `registrations: []`; after, `B-20C6`, beside China Southern and Boeing 787-9.
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (shape cases added to `registrations_are_recognised_by_their_shape`, among them other countries' mixed marks HZ-AK28, VN-A861, EW-457PA and 4K-AZ81; 1 new: `a_chinese_mark_with_a_letter_between_digits_is_read`, from the lines read from that photo, no media); `aircraft_tests`; fmt, clippy.
- **Not run:** in the installed app; CI; macOS. Photos read before need Read aircraft again.

## Version 0.13.0 (2026-11-27)

- Version 0.13.0 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC’s example) and its release notes: the first release with the unsigned macOS DMG (ADR-056 to ADR-058, PRs #83 to #85). No catalog change.

## An unsigned macOS DMG in each release (ADR-058) (2026-11-27)

- **Asked:** step 3 of building for the Mac: a DMG in each release (signing skipped for now).
- **Built:**
  - `release.yml` builds `Keepsake_X.Y.Z_aarch64.dmg` on `macos-15`, ad-hoc signed (`signingIdentity: "-"`).
  - A macOS smoke test mounts the DMG, copies the app out, checks its signature, version, minimum macOS and helpers, and runs `keepsake-app --self-check`.
  - `probe::tools` finds a Mac app's `Contents/Resources` beside `Contents/MacOS`, so the self-check works before Tauri starts.
  - The GitHub Release job runs only for a version tag. `workflow_dispatch` is a dry run.
- **Tests:** a trial run of the release workflow on this branch (run 46025794317, with no release made). The DMG built (47 MB). The smoke test found the app intact and ad-hoc signed, at version 0.12.1, and `--self-check` found and ran ExifTool 13.59, ffprobe and ffmpeg 9.0.2, and dcraw_emu, all inside `Contents/Resources`. Here (Windows): the new `probe::tools` unit test, clippy, fmt.
- **Not done:** opening the DMG on a real Mac; Developer ID signing and notarization (deferred).

## The macOS app bundles its helpers (ADR-057) (2026-11-27)

- **Asked:** step 2 of building for the Mac: put the helpers in the app, and test with them on macOS.
- **Built:** `tauri.macos.conf.json` puts FFmpeg, FFprobe, ExifTool, dcraw_emu, ONNX Runtime and their licences in `Keepsake.app/Contents/Resources`, laid out like `vendor/`. `setup.sh --vendor-only` fills `vendor/` for CI. macOS CI now:
  - runs every test with the real tools (849 passed);
  - builds `Keepsake.app` (131 MB);
  - checks that its helpers run from inside it, and reruns the probe and render tests against the app's copies.
- **Fixed on the way:**
  - `setup.sh` was not executable in git.
  - Microsoft's GitHub download for ONNX Runtime on macOS is gone (404). The same 1.31.1 build, from its NuGet package, is now on the mirror.
  - Mac test media is made with VideoToolbox, because the Mac FFmpeg has no OpenH264 or Kvazaar.
- **Tests:** macOS CI as above (run 46012023323). Here (Windows): `render_tests` (29), the CLI render tests (4), `probe_tests` (14), clippy, fmt.
- **Not done:** running the app on a real Mac (its artifact can be downloaded from the run); the DMG release job (step 3).

## FFmpeg for macOS (ADR-056) (2026-11-27)

- **Asked:** start building Keepsake for the Mac, step 1 (signing later): an LGPL FFmpeg for Apple Silicon.
- **Built:** `.github/workflows/ffmpeg-macos.yml` compiles FFmpeg 9.0.2 from its signed release source on `macos-15`: LGPL only, VideoToolbox, nothing from outside macOS, arm64, macOS 14+. It checks the result and keeps it as an artifact. The zip (SHA-256 `bb6c90a4…5f1f`), the source and its signature are on the `vendor-binaries-v1` mirror. `scripts/setup.sh` now downloads it on an Apple Silicon Mac, checks it, and puts `ffmpeg` and `ffprobe` in `vendor/`.
- **Tests:** the workflow's checks passed on GitHub (run 45991709188), including an H.264 VideoToolbox encode. The mirror's files were downloaded again and match their SHA-256. `setup.sh`'s new step was run here with macOS faked (download, check, install, licence files); `bash -n`.
- **Not done:** run on a real Mac (`scripts/setup.sh`); bundling into the app (step 2); the macOS CI job still skips media-tool tests (step 2).

## Version 0.12.1 (2026-11-27)

- Version 0.12.1 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: Windows upgrades install over the old version (ADR-055, PR #81). No catalog change.

## Installer upgrades from an older publisher (ADR-055) (2026-11-27)

- **Asked:** fix the installer so upgrades don't fail. Upgrading 0.11.7 to 0.12.0 with "Uninstall before installing" stopped with "Error launching installer".
- **Cause:** Tauri's installer looks for the old install folder under a registry key named after the publisher. 0.12.0 changed the publisher, so it found nothing and started the old uninstaller with an empty folder.
- **Then:** with the folder found, the old uninstaller opened but the upgrade stopped with "Unable to uninstall" (Keepsake was open).
- **Fixed:** the Windows build uses a copy of Tauri's NSIS template (`app/ui/src-tauri/nsis/installer.nsi`). An upgrade now installs over the old version without running its uninstaller, as Tauri's updater does, and the old folder is found from the uninstall entry's `InstallLocation` when the publisher key is missing. A Vitest check (`installerTemplate.test.ts`) fails if `@tauri-apps/cli` changes version or the fix is lost.
- **Tests, run here (Windows):** Vitest `installerTemplate.test.ts` (4 new), ESLint, Prettier. Built test installers here and ran them on the owner's laptop with the publisher key's folder cleared (the 0.11.7 state): the old uninstaller with an empty `_?=` gives "NSIS Error", with the found folder it opens normally; 0.12.1 (folder fix only) then stopped with "Unable to uninstall" while Keepsake was open; 0.12.2 (both fixes) installed over 0.12.1 with Keepsake open, into the old folder, with no error.
- **Not run:** the ARM64 installer; macOS (not affected, it has no NSIS installer).

## Version 0.12.0 (2026-11-26)

- Version 0.12.0 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the first release under a licence, FSL-1.1-ALv2, copyright Ahmad Elkays (ADR-054, PR #78). The owner first asked for 1.0.0, then 0.5.0; 0.12.0 was chosen because 0.5.0 sorts below 0.11.7 and would not install over it. No catalog change.

## Copyright and licensing (ADR-054) (2026-11-26)

- **Asked:** a copyright and licensing model; chose "Paid, source visible", copyright owned personally.
- **Added:** `LICENSE.md`, Sentry's FSL-1.1-ALv2 template unchanged, with "Copyright 2026 Ahmad Elkays". The licence and author are set in `Cargo.toml` and both `package.json`, the installers carry the copyright and publisher (`tauri.conf.json`), and About shows the copyright and licence. `CONTRIBUTING.md` says no outside code is merged until a CLA is adopted. `docs/EULA.md` is a draft end-user licence for the paid builds, not in force until a lawyer reads it. ADR-054 lists the online services whose terms must be checked before selling (OpenSky, Flickr, Flightradar24, adsbdb, the Canadian register).
- **Tests, run here (Windows):** mocked Playwright `about.spec.ts` (the copyright line); cargo metadata; Prettier.
- **Not done:** trademark search; lawyer review; asking OpenSky, Flickr and adsbdb; the installer's licence page.

## Version 0.11.7 (2026-11-26)

- Version 0.11.7 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: the Help screen and the version in Settings (PR #76), and the system requirements in SPEC (PR #75). No catalog change.

## Help screen and the version in Settings (2026-11-26)

- **Asked:** a How to and Help section after Settings, and the version number in Settings.
- **Built:** Tools → **Help**, right after Settings in the sidebar: How to topics (15, each a few numbered steps, with Find), the keyboard shortcuts, and Get help (the version and Copy diagnostic report). The topics are data in `help.ts` (pure, `findTopics`). Settings shows `Keepsake <version>` under its heading. UI only; no core or Tauri change.
- **Tests, run here (Windows):** Vitest `help.test.ts` (3 new); mocked Playwright `help.spec.ts` (3 new: Help after Settings; Find, steps, shortcuts and copying the report; the version in Settings), `about`, `a11y`, `diagnostics`; looked at in the mocked app; tsc, ESLint, Prettier.
- **Not run:** in the installed app; macOS.

## System requirements in SPEC (2026-11-26)

- **Asked:** the minimum hardware for Windows and macOS, in SPEC.md, then a test on this machine.
- **Added:** SPEC → System requirements: the supported systems (from ADR-001 and the setup), the hardware (estimated), and what was measured on the product owner's laptop with the installed 0.11.5 and a 129,263-item library: 390–590 MB for Keepsake, 1.5–2.5 GB with the web view and helpers, 1.15 GB installed, a 618 MB catalog.
- **Not measured:** a modest machine (4 cores, 8 GB); macOS (no installer yet).

## Version 0.11.6 (2026-11-26)

- Version 0.11.6 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: the sidebar trees By aircraft and By face (ADR-053, PR #73), and faster keyword searches. No catalog change.

## The aircraft tree: years and months under each registration (ADR-053) (2026-11-26)

- **Asked:** "now add year and month under registration".
- **Built:** a registration line (No registration named too) opens to its years, newest first (as asked: "sort the years newest first", the face tree's too), **No date** last, and a year to its months, each with its count; clicking one opens exactly those photos (`KLM › Boeing 747 › PH-BFA › 2019 › June`). They load when opened, from the calendar's counts for the line's own search (`calendar`), again when the library changes; open lines are remembered. UI only (`nameTree.ts`, `useNameTree.ts`).
- **Tests, run here (Windows):** Vitest `nameTree.test.ts` (8, 1 new); mocked Playwright `aircraft-tree.spec.ts` (4, 1 new: a registration's years add up to its photos, a year and a month open exactly their counts) with `face-tree`, `folder-tree`, `tree-place`, `a11y`, `report` (31 in all); tsc, ESLint, Prettier.
- **Not run:** in the installed app; CI; macOS.

## Searching by keyword: a line naming none no longer takes a minute (2026-11-26)

- **Asked:** "there seems to be issues in performance"; Porter › No type named › No registration named showed no pictures though there are 67.
- **Found:** the app's log had `slow view_open` up to 156 s. A search with a "has none of these keywords" part (`withoutTags`, the tree's and the report's unnamed lines) checked every item of the library against the whole keyword tree again: 59 s for that Porter line on a copy of the 129,263-item catalog, with the app's own SQLite. The grid stayed empty while it ran.
- **Changed:** `tags` and `withoutTags` are `a.id IN (…)` / `a.id NOT IN (…)`, so each keyword's items are found once. On the same copy: 59 s → 0.11 s (67 photos), and 0.09 s → 0.01 s for a plain keyword.
- **Tests, run here (Windows):** `catalog_tests`, `report_tests` (the searches with and without keywords find the same items as before); clippy, fmt.
- **Not run:** in the installed app; CI; macOS.

## The sidebar tree by aircraft: airline › type › registration, A to Z (ADR-053) (2026-11-25)

- **Asked:** "I wanted the tree to show me by airline, type, registration … it can be later" (the years and months), and "what about sorting them alphabetically".
- **Changed:** By aircraft is now one tree, **airline › type › registration**, the aircraft report's drill-down, with **No … named** lines for the photos naming none at a step; the Airline / Type / Registration row and the three name › year › month trees are gone (core `aircraft_tree.rs`, Tauri `aircraft_tree`, `AircraftKindDto` removed). Every step is **A to Z** (any case), the unnamed last; the people of By face too. Each line opens exactly its photos with the report's search (`tags`, `withoutTags`).
- **Tests, run here (Windows):** `report_tests` (all 18; new: every drill-down line at every step finds exactly its count with the tree's search); Vitest `nameTree.test.ts` (7), `treeMemory`, `uiModel`, `aircraftReport` (18 in all); mocked Playwright `aircraft-tree.spec.ts` (rewritten, 3), `face-tree`, `folder-tree`, `tree-place`, `a11y`, `report` (30 in all); tsc, ESLint, Prettier, cargo fmt, clippy `-D warnings`.
- **Not run:** in the installed app; CI; macOS.

## The sidebar tree by face (ADR-053) (2026-11-25)

- **Asked:** "another tree, by face/year/month this should include untagged faces also".
- **Built:** a fourth button, **By face** (the four buttons now two by two so each label fits). Person › year › month from the `People|<name>` keywords of confirmed faces; **Unnamed faces** last: the photos with a face that has no name (found, or only suggested; "not a face" left out). One node for all unnamed faces: they are not grouped by likeness anywhere yet (that is the People screen, ADR-040 step 6). Each node opens exactly its photos: `tags` `People|<name>`, or the new search filter `unnamedFaces` (core `SearchQuery::unnamed_faces`). Core `Faces::tree()` in `face_tree.rs`; the shared node building moved to `name_tree.rs` (`NameTreeNode`, also used by the aircraft trees). Tauri `faces_tree`. UI `aircraftTree.ts` renamed `nameTree.ts` with the kind `face`.
- **Tests, run here (Windows):** `report_tests` (all 19, 2 new: the face tree's shape; every face node finds exactly its count); Vitest `nameTree.test.ts` (6, 1 new), `treeMemory`, `uiModel`; mocked Playwright `face-tree.spec.ts` (3 new), `aircraft-tree`, `folder-tree`, `tree-place`, `a11y`, `report` (30 in all); looked at in the mocked app; tsc, ESLint, Prettier (3 e2e files this branch does not touch were already unformatted), cargo fmt, clippy `-D warnings` (keepsake-core, keepsake-app).
- **Not run:** in the installed app with real faces; CI; macOS.

## The sidebar tree by aircraft (ADR-053) (2026-11-25)

- **Asked:** the aircraft report's Airline › Type › Registration grouping in the sidebar's tree, by year and month.
- **Built:** a third button, **By aircraft**, beside By date and By folder, with **Airline / Type / Registration** under it (remembered, with each kind's open nodes and scroll place). The tree is name › year › month with photo counts; **No airline named** (type, registration) last for the photos with other aircraft keywords; **No date** last among a name's years. Each node opens exactly its photos as a report section (`tags`, `withoutTags`, `from`/`to`, `undated`); the counts are of the whole library, since a report section clears the filters. Core `AircraftReportRepo::tree` (one scan of the aircraft keywords), thin Tauri command `aircraft_tree`, pure UI tree code (`aircraftTree.ts`, `useNameTree.ts`) written so a tree by face can reuse it.
- **Tests, run here (Windows):** `report_tests` (all 17, 2 new: the three trees' shape; every node of every kind finds exactly its count); Vitest `aircraftTree.test.ts` (5 new), `treeMemory`, `uiModel`; mocked Playwright `aircraft-tree.spec.ts` (3 new), `folder-tree`, `tree-place`, `a11y`, `report`; tsc, ESLint, Prettier, cargo fmt, clippy `-D warnings` (keepsake-core, keepsake-app). The headings of nodes opened from the tree have no Report › link (`fromTree`).
- **Not run:** in the installed app; CI; macOS.

## Version 0.11.5 (2026-11-25)

- Version 0.11.5 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: a Canadian registration read with the flag painted after it (Porter, PR #71), and the aircraft report's lines with no airline open their photos (PR #70). No catalog change.

## Read aircraft: the flag after a Canadian registration (2026-11-25)

- **Asked:** A7_08885.ARW (2024-05-18) has Porter's registration in black on white after the back door, very plain, yet no registration was read; all Porter aircraft the same.
- **Found:** Porter paints the Canadian flag right after the mark's last letter. The text is read as one word with it: `C-GZQXI*I` (the leaf as `*`, the bars as `I`), or `C-GZOBM`, `C-GZOBIY`, `C-GZOBM/` (_DSC0855.ARW). Neither is a registration's shape, so none was kept: none of the library's 180 Porter reads had one.
- **Built:** `marks::registration` tries the word without the flag after its own shape fails: cut where a leaf (`*`, `+`, `#`, stars) starts when only the leaf and bars (`I l 1 | ! [ ] ( )`) follow, the bar before it too; and a Canadian mark (`C-F…`, `C-G…`, always four letters) with one or two characters more is its first four letters.
- **Checked on the library's photos (probe):** A7_08885 reads C-GZQX (98 %) beside Porter Airlines and fin 929; _DSC0855 reads C-GZOB (85 %); A7_03084 (Air Canada's C-GKFA) unchanged. Three other Porter photos read no registration line at all (not on the side seen).
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (1 new: `a_flag_painted_after_the_registration_is_left_out`); fmt, clippy.
- **Not run:** in the installed app; CI; macOS. Photos read before need Read aircraft again.

## Aircraft report: lines that name no airline open their photos (2026-11-24)

- **Asked:** in the report's drill-down, the types and registrations under an airline with no name "have no way to get to those pictures".
- **Built:** `SearchQuery.without_tags` (core, and `Query.withoutTags` in the app): items with none of these tags nor one below. Every drill-down line now opens its photos: the keywords of the steps it names, and none of the kinds it does not (`Aircraft|Airline` under No airline named); a line naming nothing asks for `Aircraft` so only photos with aircraft keywords come. Unnamed lines are links, shown muted.
- **Tests, run here (Windows):** `catalog_tests` (`hierarchical_tags_and_search`: without a tag); Vitest `aircraftReport.test.ts`; mocked Playwright `report.spec.ts` (new: an unnamed drill-down line opens its photos); tsc, ESLint, Prettier, clippy.
- **Not run:** in the installed app; CI; macOS.

## Version 0.11.4 (2026-11-24)

- Version 0.11.4 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: fin numbers read, the fin table (learned, filled from tagged photos, imported and exported as CSV), a registration offered from the fin, and Read aircraft again for a folder or dates keeping reviews (ADR-052, PR #68). Catalog version 23: 0.11.3 cannot open a library opened by 0.11.4. A tail scan for fins the text finder cannot see was tried on eight library photos and not taken (5–30 s more per photo, and false fins read at 93–97 %).

## Read aircraft again for a folder or dates (2026-11-24)

- **Asked:** after part 3, "Yes, add it": a Read again for folders that keeps accepted photos accepted, so a back catalogue gets its fins without being reviewed again.
- **Built:** `aircraft_reads.keep_review` (added to the v23 migration, not yet released). `keep_aircraft_reviews(ids, keep)`: set on accepted and dismissed reads before a folder is read again; cleared when photos are picked (`scan::enqueue`). `put_aircraft_read` keeps the review when set, then clears it. `scan::reread_target`: every aircraft photo of the folder or dates queued again. After each read with a fin, `fins::learn_tagged` (shared with `learn_from_library`). Tauri: `what` = `aircraft-again` for `ai_analyze_folder` and `ai_analyze_range` (`target_start(.., again)`). UI: **Read aircraft again** in the folder menu and the date menu; `AircraftJob.again`. ADR-052 and SPEC.
- **Tests, run here (Windows):** `aircraft_tests` (1 new: `a_folder_read_again_keeps_its_reviews_and_learns_its_fins`); mocked Playwright (1 new: Read aircraft again for a folder or a year) and the aircraft suite; tsc, ESLint, Prettier, clippy.
- **Not run:** in the installed app; CI; macOS.

## Read aircraft: fin numbers, part 3 — the registration offered from the fin (2026-11-24)

- **Asked:** Start part 3. Mid-way: "does the reread do it for the whole, a folder or just a picture?" Answered: picked photos (right-click → Read aircraft) are read again; a folder, year, month or day reads only photos never read; Read again in the window is one photo. Reading again puts a photo back to waiting for review (its keywords stay). Not changed here.
- **Built:** `fins::pick` (the registration for a photo's time: inside one row's time, sure; two at once, none; else the nearest, sure only when the fin had one registration; no time, only one registration) and `fins::offer` (no registration read at the window's confidence; the surest fin at least the registration confidence; an airline at the airline confidence; the table asked by airline and fin). `scan::offer_full` adds it as a registration to look up (after the one-letter-off fixes), then unticks it when not sure or when its looked-up type is not one the photo shows (`same_type` against the painted types and its look). `Offer::from_fin`; `AircraftReviewItemDto.fromFin` (`AircraftFromFinDto`); the window's label "(from Air Canada fin 147, 97%)". ADR-052 and SPEC updated.
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (1 new: `the_registration_for_a_photo_s_time_is_picked`); `aircraft_tests` (1 new: `a_photo_with_its_airline_and_fin_read_is_offered_the_registration`); Vitest (the label); tsc, ESLint, Prettier, clippy.
- **Not run:** in the installed app; CI; macOS.

## Read aircraft: fin numbers, part 2 — the fin table (2026-11-24)

- **Asked:** Start part 2. Mid-way: "are we going to fill in the fin table from the current registrations we know about?" Yes: **Learn from tagged photos**.
- **Built:** schema v23 `aircraft_fins` (airline, fin, registration, first_ms, last_ms, source, seen). `fins::learn`, called from `scan::accept` and `accept_neighbours`: one registration and one airline accepted, one fin read at least `LEARN_MIN` (0.9) → kept, dates stretched. `fins::learn_from_library`: every read with a sure fin on a photo tagged with one registration and one airline (any source; a keyword twice counts once); again counts nothing twice. `fins::parse_csv` (comma, semicolon or tab; header, `#` and blank lines skipped; airline known, fin 2–4 digits, registration a real shape, dates year, month or day; problems by line), `import` (added or dates replaced), `to_csv` (reads back), `conflicts`. Repo: `fins_all`, `fins_for`, `taken_ms`, `aircraft_reads_with_fins`, `learn_fin`, `import_fin`, `forget_fin`. Tauri: `aircraft_fins`, `aircraft_fins_import`, `aircraft_fins_csv`, `aircraft_fins_learn`, `aircraft_fin_forget`. UI: Settings → Read aircraft → **Fin numbers** (count, Learn from tagged photos, Import CSV…, Export to CSV…, Show: the table with "(two at once)" and Remove). ADR-052; SPEC.
- **Changed from the plan:** the block is in Settings beside the national registers, not a Tools menu; an import shows what it added and the lines not kept instead of a preview first.
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (fins: 6 new) and `catalog::`; `aircraft_tests` (2 new: `a_photo_accepted_with_its_fin_read_teaches_the_fin_table`, `the_fin_table_is_filled_from_photos_already_tagged`); Vitest `aircraftFins.test.ts` (new) and all unit; mocked Playwright `aircraft.spec.ts` (new: Fin numbers) and `backup.spec.ts`; checked in the browser preview against the mock. fmt, clippy (core and app), tsc, ESLint, Prettier.
- **Not run:** in the installed app against a real library; CI; macOS.

## Read aircraft: fin numbers, part 1 — read and kept (2026-11-24)

- **Asked:** Canadian and US airlines paint a fin (fleet) number on the tail and by the nose; it is unique within the airline. Use it to find the registration. Plan agreed: three parts (`PLAN-fin-numbers.md`, not committed): read fins; a fin table learned from accepted photos and imported from CSV; the registration offered in review.
- **Found:** no free database or API gives fin → registration (adsbdb, Flightradar24 and AirLabs look up by registration or hex; OAG and ch-aviation are paid). So no fin data ships with Keepsake; the table will come from the user's photos and imports.
- **Built (part 1):** `marks::fin`: a line that is a number alone, 2 to 4 digits (`FIN_DIGITS`). `Candidates` keeps `fins` beside the marks (`#[serde(default)]`: reads kept before have none; no schema change). Fins are not marks: never keywords, not in `Candidates::at`. The burst (`scan::with_shot`) joins its photos' fins too. The review window lists "Fin 147" under also read, only when an airline was read on the photo or its shot (`alsoRead`); `AircraftReviewItemDto.fins`.
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (2 new: `a_number_alone_is_a_fin`, `fins_are_kept_beside_the_marks_but_are_not_marks`); `aircraft_tests`; UI `aircraftReview.test.ts` (fins shown only with an airline); tsc, ESLint, Prettier.
- **Not run:** in the installed app; CI; macOS. Branch `feat/aircraft-fin-numbers`.

## Version 0.11.3 (2026-11-23)

- Version 0.11.3 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: Read aircraft reads every unsure line again in a longer box, so a registration that lost a letter is read whole (C-GFCH, PR #65), and a big aircraft in a large photo is also read cut out (C-GJYI, PR #67). No catalog change.

## Read aircraft: a big aircraft in a large photo is also read cut out (2026-11-23)

- **Asked:** A7_08117 to A7_08120 (2024-05-05, an Air Canada A220-300) each show a clear registration that was not read.
- **Found:** the registration is C-GJYI, beside the flag, about 20 px high. The installed 0.11.2 read them on 2026-11-23: the type and sometimes Air Canada, no registration.
  - **A7_08119:** the aircraft spans 3870 of 6024 px with its margin, which is over `BIG_PLANE` (60 %). So the whole photo was read shrunk to 2560 px, where its letters are about 9 px and not found. Cut out, the same text finder reads C-GJYI (0.99) and CANADA (0.99).
  - **A7_08117, 08118 and 08120:** smaller aircraft, already read cut out at full size; the text finder puts no box on the registration. On 08118 it finds C-GJYI only when a small area around it is enlarged 2 ×. On 08120 the letters are faint grey on a bright fuselage. On 08117 they are smaller still.
  - **Reading the whole cut-out at 2 × (tried, not taken):** 4–20 × slower, found nothing new on 08117, 08118 or 08120, and lost JA02NJ on A7405081.
- **Built:** `scan::read_lines` also reads a big aircraft cut out when the photo is more than `SHRUNK` (1.25) × `DETECT_SIDE` long, keeping both readings; `closer_look` uses the same `SHRUNK`. A photo the detector sees nearly as it is is read as before.
- **Result** (scratch harness against this branch; originals only read): A7_08119 gives C-GJYI. 08117, 08118 and 08120 still read none: they get it through the burst (0.11.2, ADR-051), whose photos are offered what one of them read.
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (79, 1 new: `a_big_aircraft_in_a_shrunk_picture_is_read_cut_out_too`; 1 changed: `only_the_text_on_the_aircraft_found_is_read`); `aircraft_tests` (47); cargo fmt, clippy `-D warnings` (keepsake-core).
- **Not run:** in the installed app; CI; macOS. Branch `fix/aircraft-big-plane-cutout`.

## Version 0.11.2 (2026-11-22)

- Version 0.11.2 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: Read aircraft treats a burst as one shot, and checks a registration one look-alike letter off with adsbdb and Flightradar24 (ADR-051, PR #63). No catalog change.

## Read aircraft: a burst is one shot, and a registration one letter off is checked (ADR-051) (2026-11-22)

- **Asked:** A7405080 to A7405100 all show JA02WJ under the wing; Read aircraft gave JA02NJ on three and nothing on 18. "What can we do to improve this identification process?" Owner chose: read a burst as one plane, and check near-misses against real registrations.
- **Found (the owner's catalog, read only):** the 21 photos span 12.8 s, 3 s apart at most, same camera and lens, all analysed; A7405080 to 082 read `JA02NJ` (95%), adsbdb does not know it; the others read nothing and were set aside. The same shot (10 s either side of one photo) did not reach the end of the burst. OpenSky's database on this computer does not list JA02WJ (April 2024 snapshot).
- **Then (owner: "Yes, add Flightradar24"):** adsbdb itself knows none of JA02WJ, JA02MJ, JA02HJ, JA02NJ (asked here). So when adsbdb knows neither what was read nor its variants, Flightradar24's registration lookup asks about them (`fr24::near_due`, in `fr24::due`); one it saw fly counts as known, with its type and airline.
- **Built:** `near::{variants, fix, ask_variants, Hints}` (look-alikes moved from `register`, N/W/M/H added); the aircraft worker asks adsbdb about the variants of an unknown registration; `scan::{offer_full, hints, with_shot, Near, SHOT_REACH_MS}`; `scan::neighbours` follows a burst photo to photo. Tauri: `AircraftReviewItemDto.{sameShot, shotPhotos, near}`. UI: the label "read JA02NJ 95%; adsbdb knows JA02WJ", the shot's line, the same-shot wording. Mock: `?aircraftnear=on`.
- **Tests, run here (Windows):** keepsake-core lib `ai::` (162, 2 new), `aircraft_tests` (47, 3 new), `ai_tests` (20), keepsake-app tests (bindings); Vitest aircraft review (16, 1 new); mocked Playwright `aircraft` and `a11y` (31, 1 new); cargo fmt, clippy `-D warnings`, tsc, ESLint, Prettier.
- **Note:** the owner's photos need **Read again** (A7405080 to 082): adsbdb is asked about the variants, then (with Look up a new registration on its own on, as the owner has it) Flightradar24 within a minute, about 2 credits; then accepting one with its shot ticked gives all 21 the keywords. If adsbdb knows more than one of JA02WJ, JA02MJ and JA02HJ and the photo shows no type or airline, none is offered.
- **Not run:** against adsbdb itself; in the installed app; CI; macOS. Branch `feat/aircraft-burst-nearmiss`.

## Version 0.11.1 (2026-11-22)

- Version 0.11.1 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: Read aircraft reads small registrations cut short again, and O for zero in JA marks (PR #61). No catalog change. v0.11.0 stays tagged as built (without that fix).

## Read aircraft: registrations missing a letter, and O for zero in JA marks (2026-11-22, 2026-11-23)

- **Asked:** A7405081.ARW shows JA0AWJ under the plain wing, but Read aircraft found nothing. Why, and fix it.
- **Found:** the catalog's read for it was full size, ran without error, and had no candidates at all. The paint reads **JA02WJ** (a JAL A350-1000; JA02WJ, not JA0AWJ). The aircraft finder found the plane (622 × 492 px in a 7028 × 4688 RAW), and the text finder found the registration, a line only 14 px high with letters about 8 px. But the box stopped short of the last J, so the recogniser read `JAO2N` (0.85): 5 characters, and O for the zero, so it had no mark's shape. The JA patterns (`JA####`, `JA###@`, `JA##@@`) were right; no confidence level dropped it; the wing was searched, and turning the line over did not help. A larger picture, more contrast or sharpening read it no better (tried on a scratch copy, outside the repo).
- **Built:** `ocr::read_box` (one box's readings, testable with a stand-in recogniser) and `ocr::lengthened`. A line read with less than `TURN_BELOW` (0.95) confidence is also read with its box `LENGTHEN` (10 %) longer at each end (first only lines under 48 px; widened the next day, below), kept as a line of its own when it says something else. `marks::plain_digits_again`: O, D, Q, I or L in the digit places of a plain mark (the two after `JA`, the four after `HL`) are read as digits; the letters that end a JA mark stay letters.
- **Result on the photo** (scratch harness against this branch): `JAO2N` and now `JA02NJ` (0.95), a candidate where there was none. **Still one letter wrong:** at about 8 px the W is read as N in every variant tried. This is the limit of the English mobile recogniser at that size; a larger recogniser model would need the owner's approval.
- **Then (2026-11-23), A7_07933.ARW (2024-05-04):** C-GFCH on the rear fuselage, letters clear and 79 px high, read `C-GCH` (0.85): a letter dropped in a box that was not short, so the size rule skipped it. In a box 5–20 % longer it reads `C-GFCH` (0.96–0.99); a tighter box or more contrast read worse. So the longer box is now read for every line read less surely than 0.95, whatever its size. Re-read with this branch: A7_07933 gives C-GFCH; A7405081 and A7207933 (D-ABVW, Lufthansa) are as before.
- **Larger recogniser tried, not taken (owner's choice, 2026-11-23):** PP-OCRv5_server_rec (Apache-2.0, 84 MB, `languages/chinese/` of `monkt/paddleocr-onnx` at the pinned revision), compared in a scratch harness with the English mobile recogniser on three photos. A7405081: JA02KJ (0.81) against JA02NJ (0.95), still wrong; A7_07933: C-GFCH both; A7207933: D-ABVW and Lufthansa both. It read `AIRBUS A320` as `AIRBUS 4320` (the painted type lost) and was up to 2.3 × slower on the processor. The English recogniser stays.
- **Tests, run here (Windows):** keepsake-core lib `ai::aircraft` (76, 2 new, 1 extended: `unsure_lines_are_read_again_lengthened`, `a_box_is_lengthened_along_its_text`, `registrations_are_recognised_by_their_shape`); `aircraft_tests` (44); cargo fmt, clippy `-D warnings` (keepsake-core).
- **Not run:** in the installed app; CI; macOS. Branch `fix/aircraft-ja-registration`.

## Version 0.11.0 (2026-11-22)

- Version 0.11.0 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: Add route chooses OpenSky or Flightradar24 by each photo's date, following how far back the Flightradar24 plan goes (ADR-050). No catalog change.

## Add route chooses OpenSky or Flightradar24 by the photo's date (ADR-050) (2026-11-22)

- **Asked:** "the application will determine automatically which api to use … based on the timestamp of the picture", aligned to "how much history I am allowed to access in flight radar". Owner's choices: Flightradar24 for photos within the plan's history, OpenSky for older ones; the other when one can't be used; keep a way to force one.
- **Built:** `route::{Mode, Choose, Sources, run_job_auto, review_with, plan_from}`; `Flights::take_history_from` (Flightradar24 keeps the plan's start from its refusal); the render service runs `run_job_auto` with both clients; setting `ai.fr24_history_days` (30 until Flightradar24 says, then saved by the app); `aircraft_route_source` defaults to `auto`. Tauri: `route::sources`, `choose`, `RouteStatusDto.fr24Days`, `RouteItemDto.source`. UI: Settings → Flights from: **Automatic** (with "Photos from the last N days go to Flightradar24"), OpenSky only, Flightradar24 only; the Add route window shows each photo's source. Mock backend follows.
- **Tests, run here (Windows):** keepsake-core lib `aircraft::route` (22, 2 new); `aircraft_tests` (44, 3 new, 1 changed); keepsake-app tests (bindings); Vitest (120, 3 new); mocked Playwright `aircraft` and `a11y` (30, 1 new); cargo fmt, clippy `-D warnings`, tsc, ESLint, Prettier.
- **Note:** a settings file that already says `aircraft_route_source = "opensky"` (as the owner's does) keeps OpenSky only: choose Automatic in Settings once.
- **Not run:** against the real APIs; in the installed app; CI; macOS. The worktree's `vite.cmd` and `playwright.cmd` shims could not be written (Access is denied, likely the antivirus), so the mocked tests were run with `node` directly. Branch `feat/route-auto-source`.

## Version 0.10.0 (2026-11-22)

- Version 0.10.0 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock) and its release notes: Add route asks OpenSky once per aircraft and day, and a typed flight number offers the routes other photos of it have (ADR-049). No catalog change.

## Add route: one OpenSky question per aircraft; routes typed by hand (ADR-049) (2026-11-22)

- **Asked:** (1) photos sharing a transponder code and registration make one OpenSky request for the time they cover, not one per photo, in as few windows as OpenSky allows, keeping the wait at its limit; (2) a flight number typed in the Add route window offers the from and to (and countries) of other photos tagged with it, most photos then most recent, applied only when accepted.
- **Built:** `route::run_job` gathers the queued photos of the same aircraft (`peer_days`) and asks for their days together (`windows`: one question per UTC day); the answer is kept under each day (`merge_flights` reads a flight kept under two days once). `JobsRepo::queued_assets`. `complete::suggest` and `flight_key`; Tauri `aircraft_route_suggest` (thin); `RouteSuggestionDto`. UI: **Type the flight number** in each photo of the Add route window, suggestions as one-click buttons, **Add only Flight …**; the mock backend answers it.
- **Credits:** OpenSky charges a question under 24 hours 4 credits and one of 1–2 days 30. The owner chose one day per question (`MAX_WINDOW_DAYS = 1`) to save credits: photos across midnight make two 4-credit questions instead of one of 30.
- **Tests, run here (Windows):** `aircraft_tests` (all 41, 5 new, 3 changed fakes now answer every day of the window, the midnight test still expects 2 requests, one per day); keepsake-core lib `aircraft` (73, 2 new) and `jobs`; keepsake-app tests (bindings); Vitest `aircraftRoute` (11, 3 new); mocked Playwright `Add route` (7, 1 new); cargo fmt, clippy `-D warnings` (core and app), tsc, ESLint, Prettier.
- **Not run:** against the real OpenSky; in the installed app; CI; macOS. Branch `feat/route-batch-suggest`.

## Version 0.9.0 (2026-11-21)

- Version 0.9.0 everywhere (Cargo.toml, both package.json files, tauri.conf.json, the mock) and its release notes: HTTPS through antivirus scanning (ADR-048), Tools → About (ADR-047 addition), third-party notices in the installer (ADR-047). No catalog change.

## HTTPS trusts the operating system's certificates (ADR-048) (2026-11-21)

- **Reported:** Add route failed: "could not reach OpenSky: io: invalid peer certificate: UnknownIssuer". Cause: Avast's Web/Mail Shield re-signs HTTPS sites with its own root, which Windows trusts and Keepsake's built-in root list did not. Every online feature was affected.
- **Fixed:** `UreqHttp` verifies certificates with the operating system (ureq's `platform-verifier` feature, `rustls-platform-verifier`, MIT OR Apache-2.0, approved by the owner). Notices regenerated.
- **Tests, run here (Windows, Avast on):** the new unit test; `https_reaches_a_real_site` (ignored by default) reached OpenSky and adsbdb; keepsake-core lib tests; app lib tests; fmt, clippy; `make-notices.py --check`.
- **Not run:** in the installed app; CI; macOS. Branch `fix/os-certificate-store`.

## Tools → About: credits and licences (ADR-047 addition) (2026-11-21)

- **Asked:** "add the About → Licences page".
- **Built:** Tools → **About** shows the version; the credits of the data and services (Flickr's required line, OpenSky, the Open Government Licence – Canada, FAA, OurAirports, adsbdb, Flightradar24), each opening its page; and the licences: the programs shipped beside Keepsake, then every crate and npm package with its licence, Find, and Show licence.
  - App: `about::third_party_notices` (the notices built in), `about::about_open` (only the credits' pages). UI: `AboutScreen`, `licences.ts`.
- **Tests, run here (Windows):** app lib tests (142, +2); Vitest (114, +4, including the real file); mocked Playwright `about` (2, new), `a11y` (About added), `report`, `keyboard`, `tree-place`, `folder-tree`, `calendar-tree`, `diagnostics`; fmt, clippy, ESLint, Prettier, tsc. Checked in the browser preview (mocked).
- **Not run:** in the installed app; CI; macOS. Branch `feat/about-licences` (from `feat/third-party-notices`).

## Third-party notices in the installer (ADR-047) (2026-11-21)

- **Asked:** "add the missing third-party notices to the installer" (from the licence audit).
- **Built:** `scripts/make-notices.py` writes `licenses/THIRD-PARTY-NOTICES.txt` (about 780 KB): the 364 Rust crates built into the app on Windows and macOS, the 9 npm packages, the licence texts they carry (each text once), the standard text for the 20 that carry none, and the programs shipped beside the app with their licences and sources. The installer ships it on both OSes.
- **Checks:** CI fails when the file is out of date (`--check`); the CI resource check and the release smoke test look for it.
- **Tests, run here (Windows):** `make-notices.py --check`; the CI resource check (PowerShell) run locally; a release build, with the file found in the bundle.
- **Not run:** CI; macOS. Branch `feat/third-party-notices`.

## Version 0.8.0 (2026-11-21)

- Version 0.8.0 (`Cargo.toml`, `tauri.conf.json`, both `package.json`, the mock); release notes for 0.8.0: Flickr upload and Report → Flickr. The owner asked for it after the Flickr PR (aelkays-hub/keepsake#50).

## Upload to Flickr (ADR-046) (2026-11-21)

- **Asked:** upload one or several photos to the owner's own Flickr account, public or private for each upload; see and adjust each photo's tags (keywords flattened, machine tags as an option), with camera and lens by default; run on the job queue with progress, per-photo results and errors; keep the Flickr id so a photo is not uploaded twice unknowingly.
- **Built:**
  - Core `keepsake_core::flickr`: `oauth` (HMAC-SHA1 signing, no new dependency); `client` (request token, access token, `flickr.test.login`, upload); `tags` (flattening, machine tags, parents, camera and lens); `enqueue`, `upload_one`, `state` and `stop`; job `flickr.upload` run by `RenderService::flickr_worker`.
  - Catalog migration 0022 (`flickr_uploads`, `flickr_queue`, `FlickrRepo`); `external::open_url` (Flickr pages only); `keepsake_platform::secrets::{flickr, set_flickr}`.
  - App commands: `flickr_status`, `flickr_set_app`, `flickr_sign_in_start`/`_finish`, `flickr_sign_out`, `flickr_test`, `flickr_open`, `flickr_prepare`, `flickr_upload`, `flickr_upload_status`, `flickr_upload_stop`.
  - UI: Settings → Flickr; right-click → Upload to Flickr… (`FlickrWindow`); helpers in `src/flickr.ts`.
- **Then:** Report → **Flickr**, corrected by the owner: "show me what is already on Flickr organized as a tree by upload date. Not what was uploaded". It now reads the account from Flickr (`flickr::account::list`, `flickr.people.getPhotos`, 500 a page) on a background thread and keeps it in memory only, by the owner's choice: no catalog cache. It shows a tree by upload date, year › month › day with counts, the newest open (`account::tree`, `on_day`). Flickr's thumbnails open each photo's Flickr page, and photos uploaded with Keepsake are marked. App: `flickr_account_read`, `flickr_account`, `flickr_account_day`. The first version, a grid of what Keepsake uploaded with an under-way strip, is removed.
- **Tests, run here (Windows):**
  - `flickr_tests` (8, including reading the account page by page and a sign-in that no longer works); `account` unit tests (the tree, time zones, privacy): an upload through the job queue with a stand-in Flickr and its signature checked; a refusal explained; a network failure retried; not signed in; Stop; signing in.
  - Unit tests: OAuth test vectors, tags, Flickr's answers, the multipart body, scrubbing secrets from errors; secrets; external URLs; the app's key check.
  - Vitest `flickr.test.ts` (5); Vitest (+2, the tree), mocked Playwright `flickr.spec.ts` (7, including the tree) and the whole mocked suite.
  - fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; a real upload to Flickr (needs the owner's key and sign-in).

## Version 0.7.0 (2026-11-20)

- Version 0.7.0 (`Cargo.toml`, `tauri.conf.json`, both `package.json`, the mock); release notes for 0.7.0. `feat/aircraft-registers` with `main` merged in goes to `main` in one PR. Tried in the installed app by the owner: route fill choices (QK895), AT210, the flight in.
- CI: the macOS mocked e2e failed a different test on each run (tree-place, then keyboard), each passing on the other run; Playwright now runs a failed test once more on CI (`retries: 1`).

## Fill in route keywords; the flight report (2026-11-20)

- **Asked:** a call that takes a flight number and/or from and/or to and adds the missing information as keywords; a report of every flight photographed (from, to, airline, date…).
- **Built:** `ai::aircraft::complete` (`given`, `fill`, `enqueue`, `state`, job `ai.route.fill`, `RenderService::route_fill_worker`); `Airports::icao_of`; `route::kept_around`; `catalog::FlightReportRepo` (`flights`), `report::flights_to_csv`/`write_flights_csv`. App: `aircraft_route_fill`, `aircraft_route_fill_status`, `flight_report`, `flight_report_csv`. UI: the tile menu's Fill in route keywords and its window; Report → Flights.
- **Then:** A7402561_1.jpg (CN-RGY, From CMN, To YYZ from the flight in) got no flight number: OpenSky saw only RAM211B the other way. Now the numbers one away (RAM210, RAM212) are asked of adsbdb and the one flying CMN → YYZ is added (AT210); the message when none is found says so plainly.
- **Then:** "every flight says AT210": the window's text gave AT210 as its example and listed all a photo's route keywords as added. Now the text names no flight, each photo shows what it had and only what it got. C-FEJC (YYZ → IND): QK893 and QK895 both fly it: offered, one click tags it. N698DL (PHL → YYZ between two DAL8885 legs): DL8885 (`through`). JZA (Jazz, sold as QK), FLE (Flair), WEN (WestJet Encore) added to the airline codes.
- **Real library (read only):** 112 flights from 1,186 photos; 21 with a flight number but an end missing, 11 with airports but no flight number; 21,558 photos with a registration and no route.
- **Tests, run here (Windows):** `aircraft_tests` (+2: filling in each way, contradiction, nothing, the worker; the report and its CSV), Vitest (103), mocked Playwright aircraft and report (37), fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; adsbdb from the app.

## Add route: OpenSky's limit waits instead of failing (2026-11-20)

- **Asked:** Add route on A7402789.ARW (S2-AJY) took very long.
- **Cause:** OpenSky's limit was reached (429; more in 61,899 s, about 11:10 UTC the next day). The job was retried every minute and then failed; the window said "Asking OpenSky…".
- **Built:** `Http::get_wait`, `cloud::wait_seconds`; `AiError::Later`; `OpenSky` remembers the limit (`limited_until`) and asks nothing before; `route::limit_reached`; the route worker defers all queued route jobs (`JobsRepo::defer_kind`). App and window: state `later` with the time.
- **Tests, run here (Windows):** route unit test (the limit, asked once), `aircraft_tests` (+1: jobs wait, none failed), whole workspace, clippy `-D warnings`, Vitest, ESLint, Prettier, tsc.
- **Not run:** CI; macOS. Photos failed at the limit before this need Add route again.

## Add route: the flight in or out not seen; ends from the callsign (2026-11-20)

- **Asked:** A7402578.ARW is CN-RGY landing at Toronto from Casablanca; Add route offered the opposite (its next take-off) and no missing leg.
- **Cause:** OpenSky saw only RAM211B leave YYZ at 02:30 UTC (150 min after the photo), not where it went; nothing before the photo, so `missing_leg` (between a landing and a take-off) had nothing to work from.
- **Built:** `route::missing_end` (the flight in before the first take-off seen, the flight out after the last landing; 40 min to 6 h), offered first beside the flight seen; `route::fill_ends` with `Lookup::callsign_route` (adsbdb's callsign routes, `lookup::parse_callsign_route`) fills the end OpenSky did not see; `Flight.half`, `by_callsign`, `route_asked`. Window: `at` `inbound`/`outbound`, `byCallsign`.
- **Tests, run here (Windows):** route unit tests (+2), lookup (+1), `aircraft_tests` (+1, the CN-RGY day), app, Vitest (100), mocked Playwright aircraft (25); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; adsbdb from the app (its answer checked with curl: RAM211B → CYYZ–GMMN).

## National aircraft registers; Flightradar24 for new registrations (2026-11-20)

- **Asked:** download Transport Canada's and the FAA's aircraft registers with on-demand updates, in the schema, used to identify and tag aircraft; Flightradar24 on demand for registrations not processed, and called when a photo is tagged with a new registration. Approved: the `zip` crate, the new tables, downloading both files once to read their layout.
- **Built:** ADR-045. Migration 0021 (`aircraft_register`, `aircraft_register_sources`); repo `register_get`, `register_like`, `register_current`, `register_sources`, `register_replace`, `register_remove`; `ai::install::download_if_newer` and `user_agent`; `ai::aircraft::register` (`Register`, `parse_tc`, `parse_faa`, `type_name`, `maker_name`, `airline_of_owner`, `read_zip`, `update`, `import`, `remove`, `get`, `near`, `with_register`); `built::kept` and `route::icao24_of` use it; `scan::found_for`, `scan::offer_for`; `fr24` asks new registrations only (`Fr24Aircraft.expired`, `Status.new`), on their own with `ai.fr24_auto` (`RenderService::with_fr24_auto`). App: `registers.rs` (`aircraft_registers`, `aircraft_register_update`, `aircraft_register_cancel`, `aircraft_register_remove`, `aircraft_register`), `fr24_set_auto`. UI: Settings → National aircraft registers; Flightradar24 **Look up N new registrations** and the automatic setting; the inspector's register rows.
- **Checked on the real files:** Transport Canada 34,919 aircraft (34,848 with a build date) read in 1.9 s, imported in 0.2 s; FAA 319,530 read in 17 s (release), imported in 2.4 s; 39 MB in the catalog. Misreads: C-FJ2S → C-FJZS, C-FMX6 → C-FMXG, N492A5 → N492AS, N1O8UW → N108UW; C-F1UJ (C-FIUJ or C-FLUJ) none.
- **Tests, run here (Windows):** register unit tests (type names, keys, both parsers without people or addresses), `install.rs` (downloaded only when changed, nothing left), `aircraft_tests` (+1: build year, code, offers, misread put right, removed; Flightradar24 remembered after 30 days and new ones only), safety audit; core and app tests; Vitest (99); mocked Playwright aircraft (+2); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; the app's own download of the two files (done by curl here).

## Version 0.6.0 (2026-11-20)

- Version 0.6.0 (`Cargo.toml`, `tauri.conf.json`, both `package.json`, the mock); release notes for 0.6.0, with 0.5.4 (not released on its own) included. Everything on `claude/aircraft-age-route-378472` goes to `main` in one PR; `fix/month-last-day` and `fix/thumbnail-retry-loop` were already in it under other commits.

## Add route: a flight the source did not see (2026-11-20)

- **Reported:** A7401009.ARW (SP-LSC, LOT 787-9; 2026-05-19 00:00 UTC, taken as it left YYZ) was offered WAW → YYZ.
- **Found:** OpenSky had LOT8N WAW → YYZ (landed 21:22 UTC on 18 May) and LOT29 WAW → MIA (seen from 10:52 on 19 May), nothing between: the YYZ → WAW flight over the Atlantic was not seen. The only flight within three hours was the arrival, 158 min before the photo, so it was offered alone.
- **Fixed:** `route::missing_leg`: landed at one airport, next taking off from another, with time for the flight (850 km/h and an hour on the ground): the flight between them is worked out (`Flight.inferred`, never kept), offered beside the flights near (the user chooses), with no flight number. The window says "Flight not seen (worked out …)" and "Between landing at YYZ … and next taking off from WAW …". Accepting a route now replaces the photo's route keywords accepted before (`route::accept`).
- **Tests:** route unit test (+1: SP-LSC's day; no time for it; nothing missing; old answers read), `aircraft_tests` (+1: accepting replaces); Vitest (+1); mocked Playwright Add route (6); fmt, clippy, ESLint, Prettier, tsc.


- **Asked:** how to see the data from Flightradar24; "Yes, add it" (a line in the inspector).
- **Built:** `fr24::shown` (type named from `icao-types.tsv`, airline from operator or livery, code, day seen, kept until); command `fr24_aircraft`; the inspector's aircraft block (a photo with a registration) shows Flightradar24 · kept until, Type, Airline, Transponder, Seen flying, or that it did not fly in the weeks asked about.
- **Tests:** `aircraft_tests` flightradar24 (`shown`); mocked Playwright (+1: the inspector after a look-up); fmt, clippy, ESLint, Prettier, tsc.

## Look up aircraft: the airline from the livery (2026-11-20)

- **Found** (reading what was kept: 1,453 asked, 974 found, 83 adsbdb did not know, 41 now with a transponder code, PH-BKO 485F82 B78X): Flightradar24 left `operated_as` empty for every aircraft, so no airline was offered; `painted_as` (the livery) was there.
- **Fixed:** the airline comes from the operator, else the livery (`with_fr24`); `operating_as` is read too. Nothing needs asking again.
- **Tests:** `aircraft_tests` flightradar24 (no operator: the livery's airline).

## The catalog's log is cut back after a checkpoint (2026-11-20)

- **Asked:** a setting so the catalog's log does not stay large after big runs.
- **Done by hand first (asked):** Keepsake closed; `catalog.db` and the 1.4 GB `catalog.db-wal` copied to `E:\Pictures\2026\catalog-backup-2026-11-20\`; `PRAGMA wal_checkpoint(TRUNCATE)`: the log written back and removed; `quick_check` ok, 129,127 assets. Keepsake had not written it back on closing.
- **Built:** every catalog connection sets `journal_size_limit` = 64 MB (`catalog::WAL_SIZE_LIMIT`): after a checkpoint SQLite cuts the log back to that, instead of keeping it at its largest. Not a schema change. `Catalog::journal_size_limit`.
- **Tests:** catalog tests (the limit is set on a file catalog); core and app tests; fmt, clippy `-D warnings`.
- **Not done:** Keepsake does not checkpoint on closing (it exits without closing its connections).

## Look up aircraft: the catalog's log kept growing (2026-11-20)

- **Reported:** Keepsake slow to load; the Flightradar24 option not seen in Settings. The run had finished (04:03 UTC, 1,308 registrations, 974 found). Start-up took 79 s (1.9 s the night before): `catalog.db-wal` was 1.4 GB beside a 569 MB catalog, on a USB drive, after a restart.
- **Cause:** while the job ran, the Settings panel asked for its status every 3 s, and each status (and each batch's "what is left") read the lookup of every registration one by one (~1,300 reads), so SQLite's automatic checkpoint never found a quiet moment to write the log back. The panel showed nothing until that status came.
- **Fixed:** `fr24::status` and `due` read all lookups in one query; the panel asks every 10 s and says "Checking…" until it knows.
- **Tests:** `aircraft_tests` flightradar24 (2); mocked Playwright Flightradar24 tests (2); fmt, ESLint, Prettier, tsc.
- **Then:** the log was written back by hand and `journal_size_limit` added (next section).

## Look up aircraft on Flightradar24 (2026-11-19)

- **Asked:** "use the flight radar api just to get some extra data about the aircrafts … just by passing the registration", "add this as an option in the settings menu", "build one batch job".
- **Built:** `ai::aircraft::fr24` (job `ai.fr24.aircraft`: `registrations`, `due`, `ask_one`, `run_batch`, `put`, `with_fr24`, `forget_expired`, `enqueue`, `stop`, `status`); `lookup::Fr24Aircraft` in `Found.fr24`; `route::Fr24Aircrafts`, `parse_fr24_aircraft`, `airline_of_code` (airline-codes.tsv: a name column); `icao24_of` uses its code; `scan::offer` its type and airline; repo `tags().user_children`; render service `with_fr24` and its worker. App: `fr24_aircraft_status`, `fr24_aircraft_start`, `fr24_aircraft_stop`; the Flightradar24 token box shown without Add route on; Settings → Look up aircraft on Flightradar24 (what it finds, the credits, Look up all N registrations, progress, Stop).
- **Tests, run here (Windows):** route unit test (+1: an aircraft read, airline names), `aircraft_tests` (+1: two registrations, two windows, found and not, not asked again, code and offers used, deleted after 30 days); Vitest (98); mocked Playwright aircraft (22, +1); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; against Flightradar24 (by hand with the installer).

## Flightradar24: Test fixed, the plan's limit said (2026-11-19)

- **Reported:** Test said "Flightradar24 did not accept the question: Validation failed". Asked Flightradar24 with the owner's token (curl, token on stdin; no credits): the plan gives data from 2026-10-20 on (the last 30 days), and Test asked about January 2024 with a registration it rejects. A recent minute with `ZZ-ZZZ` answers `{"data":[]}`.
- **Fixed:** `Flightradar::test` asks about a minute two hours ago with `ZZ-ZZZ`; errors show Flightradar24's `details`; a date before the plan says "your API plan gives flights from 2026-10-20 on; this photo is older". Settings no longer says June 2022 (it depends on the plan).
- **Tests:** route unit test (+1, the plan's limit), clippy; Vitest (98); Playwright Flightradar24 test.

## Add route from Flightradar24 (2026-11-19)

- **Asked:** use the Flightradar24 API (the owner has an API plan) for the flights of the registrations. FR24's terms allow keeping its data 30 days; the owner chose to keep answers 30 days and the keywords they accept; the new table was approved.
- **Built:** migration 0020 `aircraft_flights_fr24`; repo `fr24_flights`, `put_fr24_flights`, `forget_fr24_flights`, `forget_fr24_flights_before`; `route::Source`, `Flightradar` (Flight summary light by registration), `parse_fr24`, `forget_expired`, `FR24_KEEP_MS`; `Flights::source`; `Flight.number`, `shown_number`; `run_job`, `review`, `again` ask and keep by registration for Flightradar24. Setting `ai.aircraft_route_source`. App: `aircraft_set_route_source`, `flightradar_set_token`, `flightradar_test` (no credits); `RouteStatusDto.source`, `opensky`, `flightradar`; expired answers deleted when the render service starts. UI: Settings → Flights from (OpenSky / Flightradar24), the token (Save, Test, Remove; what is sent, the credits, the 30 days); the window names the source and hides the transponder code with Flightradar24.
- **Tests, run here (Windows):** route unit tests (+2: FR24 answers and errors read; asked by registration for the UTC day with the token and `Accept-Version`), `aircraft_tests` (+1: PH-BKO found by registration, kept, asked again, unused and deleted after 30 days), catalog tests (schema 20); Vitest (98); mocked Playwright aircraft (21, +1); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; against Flightradar24 itself (asked by hand with the installer and the owner's token).

## Add route: a transponder code typed, a photo's time zone (2026-11-19)

- **Reported:** PH-BKO still had no transponder code after the database was downloaded again: it is newer than OpenSky's April 2024 snapshot (KLM's PH-BKA to PH-BKL are in it). Chosen: "Let me type the code". Asked too: set the time zone of a specific picture by ± UTC.
- **Built:** `Found.typed_mode_s`, `lookup::set_typed_code` (six hex digits), kept by `ask` when asked again; `route::icao24_of` uses it first; `route::again` keeps a lookup with a typed code; the not-known message says neither source lists it. `MetadataService::set_capture_offset` (clock time stays, source `sidecar`); `read_clock` leaves a time from a sidecar. App: commands `aircraft_route_set_code`, `time_zone_apply`; `RouteItemDto.code`, `code_typed`, `zone_set`. UI: per photo in the Add route window, Time zone (UTC−12:00 to UTC+14:00) and Transponder code (type, Use, Change).
- **Tests, run here (Windows):** `aircraft_tests` (+2: a typed code used and kept when asked again, forgotten when cleared; a photo's time zone keeps its clock time, goes in the sidecar and wins over the Eastern setting), route unit test, core lib (233), app lib (118); Vitest (98); mocked Playwright aircraft (20, +1); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; against OpenSky.

## Add route: Eastern clock with daylight saving, Ask again, a readable window (2026-11-19)

- **Reported:** most photos are taken on Eastern time and the date's daylight saving should count; Add route could only be run once; the window's text was over the picture and unreadable.
- **Found:** the A7 III marks every photo UTC−05:00, in summer too (the catalog: 72,144 photos at −05:00, none of its at −04:00). A photo's flights were kept for good, so running again asked nothing. The window used Read aircraft's grid (96 px) with a 160 px picture.
- **Built:** `route::Clock` (`AsRecorded`, `Eastern`), `eastern_offset`, `read_clock`; `photo`, `run_job`, `review` take the clock; `RouteItem.offset_min`; `route::again`; repo `forget_aircraft_flights`, `forget_aircraft_lookup`; setting `ai.aircraft_route_eastern`; render service `with_route_clock`. App: commands `aircraft_set_route_eastern`, `aircraft_route_again`; `RouteStatusDto.eastern`; `RouteItemDto.local`, `offset_min`. UI: the window's own layout (picture left, text beside it, the flight in a box, keyword ticks in a row), the time taken in the camera's time and UTC, the clock checkbox, **Ask again** per photo and **Ask again for all**; the same checkbox in Settings → Read aircraft.
- **Tests, run here (Windows):** route unit test (daylight-saving dates 2025 and 2006, `read_clock`), `aircraft_tests` (+2: Ask again asks once more and forgets a not-known lookup; an Eastern clock reads a −05:00 photo in May an hour earlier); Vitest (`takenLine`, `offsetLabel`); mocked Playwright aircraft (+1: Ask again, the clock, picture and text side by side); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; against OpenSky (asked by hand with the installer).

## Transponder codes from OpenSky's database; not-known lookups asked again (2026-11-18)

- **Reported:** Add route found nothing for A7_05212.ARW (PH-BKO): adsbdb does not know PH-BKO, so it has no transponder code to search OpenSky's history with. Asked: "do both, keep OpenSky's codes and re-ask after 30 days".
- **Built:** `built::convert` keeps every aircraft with a code and a registration (`#keepsake-aircraft\t2` header); `BuiltDb::code`, `has_codes`, `built::installed_with_codes`; `AdsbDb` fills `mode_s` from it when adsbdb gives none; `fill_from_db` fills codes of lookups kept before, keeping when each was asked; `Found::due` and `RETRY_UNKNOWN_MS` (30 days) for `lookup_cached` and `refresh_one`; repo `aircraft_lookup(s)` return `looked_ms`. App: `AircraftStatus.built_codes`; Settings → Build years offers **Download again** for a file kept before the codes.
- **Tests, run here (Windows):** `built` unit tests (codes kept, an old file without them), `aircraft_tests` (22, +2: code from OpenSky when adsbdb does not know it and asked again after 30 days, not before; codes filled after download with the asked time kept), core lib, app lib (118); Vitest (96); mocked Playwright aircraft (18, +1 Download again); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; the real download and conversion (95 MB) in the app.

## A photo asked about goes to the front of the queue (2026-11-18)

- **Reported:** reading a single picture took a very long time.
- **Found:** each photo still takes about 6 s (as before). But 2,290 Read aircraft jobs were queued: 1,976 left from a folder read on 2026-11-18 and 375 from 6-7 June. A photo picked again kept its old place, so it waited behind them.
- **Fixed:** `Jobs::front_rank` and `Jobs::place`; Read aircraft and Add route on picked photos put them ahead of any backlog of their kind (`scan::to_front`), queued already or not. A folder or dates read keeps its order.
- **Tests, run here (Windows):** `aircraft_tests` (20, +1), core lib (232), `catalog_tests`; fmt, clippy `-D warnings`.
- **Not run:** CI; macOS.

## Add route (ADR-044, part 2) (2026-11-18)

- **Asked:** right-click → Add route: departure and arrival (IATA codes and countries) from the registration and the photo's time; then "maybe we should include the flight number as a tag".
- **Checked first** with the owner's OpenSky client: flights found for every photo from September 2023 on (6 of 6), none for August 2022 or 2018. The owner chose to build it (and the `aircraft_flights` table, schema v19).
- **Built:**
  - Core: `ai::aircraft::route` (OpenSky client with its 30-minute token, `pick`, `Airports` from `airports.tsv`, `flight_number` from `airline-codes.tsv`, `run_job` with the per-day cache, `review`, `enqueue`/`status`/`stop`); the render service's route worker (`with_flights`); `is_aircraft_keyword` takes the route kinds; `ai.aircraft_route`; `secrets::{opensky, set_opensky}`; `scripts/make-airports.py`.
  - App: `aircraft_route_status`, `aircraft_set_route`, `opensky_set_credentials`, `opensky_test`, `aircraft_route`, `aircraft_route_stop`, `aircraft_route_review`, `aircraft_route_accept`.
  - UI: **Add route…** in the photo menu, the Add route window (`RouteWindow`, `aircraftRoute.ts`), Settings → Find the route online (OpenSky) and the OpenSky API client (Save, Test, Remove); the mock backend.
- **Tests, run here (Windows):** `ai::aircraft::route` (10: departure and arrival, nearest within 3 h, two as near, nothing near, nothing known, GPS breaking a tie, ICAO → IATA and country, a code not listed, flight numbers, the token kept and renewed, 401/403/429), `aircraft_tests` (19, +3: the same aircraft and day asked once and reused beside it, two days near midnight, the worker end to end and accepting only aircraft keywords with originals unchanged), core lib (232), `catalog_tests`, `safety_audit_tests`, `report_tests`, `keepsake-platform` secrets, app lib tests (118, bindings); Vitest (96, +4 `aircraftRoute`); mocked Playwright (71 across aircraft, report, viewer, library, a11y, multi-select, cloud; +3 Add route); fmt, clippy `-D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; the app against live OpenSky (the endpoints and answers were checked by hand with the owner's client, by script).
- Branch `claude/aircraft-age-route-378472`, not pushed.

## The aircraft's age (ADR-044, part 1) (2026-11-18)

- **Asked:** the aircraft's age, "dynamically calculated when the picture is selected", so it goes up each year. Part 2 (Add route from OpenSky's flight history) is not started.
- **Sources checked** (table in ADR-044): OpenSky's per-aircraft endpoint is gone (410); its aircraft database (April 2024) has a build year for 25% of airliners; ADS-B Exchange's has 22% and no licence; adsbdb and hexdb.io none. **The owner chose** (the recommendation): typing it always, plus OpenSky's database downloaded once on request; a new `aircraft_built` table (schema v18).
- **Built:**
  - Core: `ai::aircraft::built` (pinned download, CSV cut down to `aircraft-built.tsv`, `BuiltDb`, `kept`, `note_found`, `set_typed`, `fill_from_db`); `lookup::Found` keeps `mode_s`, `built`, `version`; `lookup::refresh_one` (old answers asked again once, when the aircraft worker is idle, one per 1.1 s); `scan::offer` offers `Aircraft|Built|<year>`; `is_aircraft_keyword` accepts Built; the report's registration rows and CSV have Built; schema v18 `aircraft_built`.
  - App: `aircraft_built`, `aircraft_set_built`, `aircraft_built_install` (`aircraft://built-install`), `aircraft_built_cancel`, `aircraft_built_remove`; status and lookup DTOs carry the database and the year.
  - UI: `aircraftAge.ts` (age to today and in the photo, "about" with a year alone), the inspector's **Aircraft age** block with **Aircraft built** (typed once per registration), the viewer's information panel, the report's **Built** and **Age** columns (sortable), Settings → Build years (OpenSky), the review window's "(OpenSky)".
- **Checked against the real file:** the pinned CSV (94,509,542 bytes) gives 256,567 aircraft with a date (4.8 MB) in 1.4 s; EI-EFY 2009, G-STBA 2010.
- **Tests, run here (Windows):** `ai::aircraft` lib tests (+5: dates and years, the cut-down, the pin, stale answers, the year from the database), `aircraft_tests` (16, +4: asked again once, offered and accepted, typed wins on every photo and its sidecars with originals unchanged, the download fills kept lookups), `report_tests` (15), `catalog_tests` (17), `safety_audit_tests`, core lib (222), app lib tests (bindings); Vitest (92, +7 `aircraftAge`); mocked Playwright `aircraft`, `report`, `viewer`, `library`, `a11y` (56, +4); `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings`, ESLint, Prettier, tsc.
- **Not run:** CI; macOS; in the installed app; the real download from the app (the file was fetched and checked by hand).
- Branch `claude/aircraft-age-route-378472` (from `feat/aircraft-drilldown`), not pushed.

## Aircraft report: drill down from airline to type to registration (2026-11-16)

- **Asked:** "I want the report to be a drill down report, Airline, Type, registration then count".
- **Built** (ADR-043, addition): Tools → Report → Aircraft opens on **Airline › Type › Registration**: the airlines with their photos, most first; open one for its types, and a type for its registrations, each with its count. Expand all, Collapse all, and Find (opens down to what it finds). A line named at every step opens exactly its photos (all its keywords together). Photos naming no airline, type or registration at a step are kept apart, last ("No type named"). The three tables are beside it as before.
  - Core: `AircraftGroup`, `AircraftReport::by_airline` (counted from the keywords already read for the tables; no new query); the CSV has a line per airline, type and registration together.
  - App: `AircraftReportGroup`, `byAirline`. UI: `drillRows`, `drillKeys`, `DrillDown`.
- **Counting:** a photo naming two airlines (or two registrations) is under each, so lines can add up to more than the line above.
- **Tests, run here (Windows):** `report_tests` (+1: the tree, the unnamed step, exact photos by keywords, the CSV), app lib tests (bindings); Vitest (85, +1); mocked Playwright `report` (9, +1) and `a11y`; fmt, clippy, ESLint, tsc, Prettier on the files changed.
- **Not run:** in the installed app; CI. Branch `feat/aircraft-drilldown` (from `fix/aircraft-single-read`), not pushed.

## Read aircraft: a picked photo shows what was read; Read again (2026-11-16)

- **Asked:** "the read aircraft is not working also" (picked photos: no keywords, never finishes), "a single picture does not read", then "add a re-read option also".
- **Found** in the owner's catalog: reads work (a picked photo starts in 1 s and takes 2–5 s), but the window then listed nothing for it and said "Every photo read so far has been reviewed":
  - 2,479 photos were accepted beside another photo before being read themselves; read later they stayed accepted, so the window hid the read (two of the four photos picked that day);
  - a read that finds nothing is set aside at once, with no word that nothing was found (one of the four).
- **Built:**
  - Core: `scan::enqueue` (the photos picked) forgets an acceptance made before the photo was read (`Ai::forget_aircraft_accepted_unread`), so its read waits for review. Its keywords stay. Folders and dates are as before.
  - UI: the window says "No registration, airline or type was found on this photo." (`noneWaitingLine`, `nothingFound`); **Read again** on each photo and **Read all again** in the window (asks first above 20 photos). A new read replaces the one kept and waits for review.
- **Tests, run here (Windows):** `aircraft_tests` (+1), `ai_tests`, `render_tests`, `face_tests`, `report_tests`; Vitest (84, +1); mocked Playwright `aircraft` (11, +1) and `a11y`; fmt, clippy, ESLint, tsc; Prettier on the files changed.
- **Not run:** in the installed app; CI. Branch `fix/aircraft-single-read` (from `feat/aircraft-finder`), not pushed.

## The app was slow: thumbnails that cannot be made were tried without end (2026-11-16)

- **Asked:** "application seem too slow" (the installed app: everything, Settings, starting up).
- **Found** in the installed app's logs: raw files on the network drive with no built-in preview (45 failed thumbnail jobs) each had an AI job (faces, tags or aircraft) waiting for that thumbnail. Every 15 s the AI job queued the failed thumbnail job again (`render::enqueue(…, again = true)` also wakes failed jobs), it failed again, and so on: about 9,000 failed renders an hour (42,000 in one session), each an ExifTool read over the network and several catalog writes, with 10 MB logs.
- **Fixed:** `RenderService::wait_for_thumb` (core). An AI job whose thumbnail job has failed for good fails once too ("no thumbnail can be made: …") and leaves the thumbnail job alone. A thumbnail only evicted, or not made yet, is queued as before.
- **Tests, run here (Windows):** `aircraft_tests` (+1; it fails on the old code), with the suites above.
- **Not explained yet:** one start-up of 66 s, and grid pages of 0.5–1.2 s. The catalog's write-ahead log (`catalog.db-wal`) was 888 MB beside a 574 MB catalog, which slows every read and the start; why it is not folded back in is still to be looked at.

## Read aircraft reads only the text on the aircraft (2026-11-16)

- An aircraft finder (YOLOX-s, Apache-2.0, 35.9 MB; the owner chose it over rules) finds the aircraft before the text is read; only the text on them counts. Big aircraft are read in the whole picture keeping the text inside them; smaller ones are cut out and read at full size. None found: the whole picture, as before. Settings → Read aircraft offers the finder alone to those who have the text models.
- Sample (30 photos): aircraft found in all; nothing lost, C-GSWJ gained; signs, buildings and the signature no longer read; 66 s against 72 s.
- Core: `ai::aircraft::planes` (`PlaneFinder`, `decode`, `fit`, `input`), `install::PLANES`, `Reader::planes`, `scan::read_lines` with planes. App: `finder_installed`, `finder_bytes`. CLI: `keepsake ai aircraft read` uses the finder (`--whole` to read the whole picture). UI: Settings' finder line and button.
- Tests: `ai::aircraft` (+5), `aircraft_tests`, `safety_audit_tests`, Vitest `aircraft`, mocked Playwright `aircraft` (+1), fmt and clippy on Rust 1.100, ESLint, Prettier, tsc. **Not run:** CI; in the app. Branch `feat/aircraft-finder`.

## Read aircraft lists only what can be accepted (2026-11-16)

- 3,158 of the owner's waiting reads had found nothing at all (10 had something). A read that finds nothing is now set aside (dismissed) when read; older ones are set aside when the review window first opens on them; the Aircraft report no longer counts them as waiting. The window lists only photos with something to accept at its levels, and says how many more have marks below them.
- Core: `Ai::dismiss_empty_aircraft_reads` (`EMPTY_READ`), `scan::dismiss_empty`; `read_asset` sets aside a read that found nothing; the report's waiting count. App: `aircraft_review` sets aside empty reads on the window's first ask. UI: `toReview`, `belowLevels`.
- Tests: `aircraft_tests` (+1, and the nothing-found read is dismissed), `report_tests`, Vitest `aircraftReview`, mocked Playwright `aircraft` (9), `safety_audit_tests`, fmt and clippy on Rust 1.100, ESLint, Prettier, tsc, the production build. **Not run:** CI; in the app. Branch `fix/review-only-actionable`.

## Report tables sort by any column (2026-11-15)

- Product owner: "I want to add sortable columns to the reports". In Tools → Report, clicking a column's heading sorts the table by it (numbers most first, text A–Z), and clicking again turns it over; the sorted heading has an arrow. Library: the breakdown, Photos, Videos, Items, Files, Size (dates sort by date; the sort is kept from one breakdown to the next). Aircraft: the name, Photos, Registrations, Airline, Type, Seen (by the last day), and the year table's Year, Photos, Named. Unknown and Undated stay last; rows that tie keep the report's order. Remembered while the app is open.
- UI: `tableSort.ts` (`sortRows`, `nextSort`, `ariaSort`), `SortHeader`; used in `ReportScreen` and `AircraftReportView`.
- Tests: Vitest `tableSort` (3), mocked Playwright `report` (+1) and `a11y`, ESLint, Prettier, tsc. **Not run:** CI; in the app. Branch `feat/report-sort`.

## Read aircraft: neighbours accepted with a photo leave the list; the list by marks and confidence (2026-11-15)

- Accepting a photo with its neighbours ticked now also marks those neighbours accepted (and keeps that when one not read yet is read later), so the window does not ask about them again; one already accepted or dismissed keeps its review. Accept all shown skips photos accepted as a neighbour. The list shows waiting photos with more marks and surer ones first, accepted next, dismissed last. After Stop the window keeps "Stopped" while photos are left unread.
- Core: `scan::accept_neighbours`, `Ai::accept_aircraft_unread`; `put_aircraft_read` keeps an accepted-before-read photo accepted. App: `aircraft_accept` returns the neighbours accepted. UI: `ordered`, `confidenceOf` in `aircraftReview.ts`.
- Tests: `aircraft_tests` (+1), Vitest `aircraftReview` (+1 and the Stopped wording), mocked Playwright `aircraft` (9, +1; the Stop test 8 of 8), fmt and clippy on Rust 1.100, ESLint, Prettier, tsc. **Not run:** CI; in the app. Branch `feat/accept-neighbours`.

## Version 0.5.3 (2026-11-15)

- **Asked:** "merge and push all to main in GitHub v 0.5.3".
- **Done:** version 0.5.3 everywhere it is set; release notes lead with the Aircraft report, the closer read of distant aircraft, misread registrations, the same-shot slider, and the month and review-window fixes (no catalog change). The mocked test that opens an aircraft row now waits for the library's request (it failed on the slower macOS runner). Goes to `main` with pull requests 40, 41 and 42. On macOS the mocked test that stops a viewer read failed: the mock counted a photo as read on the window's second request, which comes about 150 ms after the first, so Stop was gone before it could be clicked. The mock now takes about a second to read a photo (`READ_MS`).

## A month with fewer than 31 days gave an error (2026-11-15, fixed)

- Product owner: "when reading aircraft at a folder level and if it is a month with less than 31 days I get an error". Right-clicking a month in the calendar asked for its dates up to the 31st (`2019-09-31`), which is not a date, and the search refused it ("not a date (YYYY-MM-DD)"). Read aircraft, Tag photos and Find duplicates on a month all went through it. Now a month ends on its own last day (30, 28 or 29 in a leap year). `calRange` in `app/ui/src/ai.ts`.
- Tests: Vitest `ai` (short months, February in and out of a leap year), mocked Playwright `ai` and `aircraft` (20), ESLint, Prettier, tsc. **Not run:** CI. Branch `fix/month-last-day` (from `feat/aircraft-report`).

## Aircraft report in Tools → Report (2026-11-14)

- Tools → **Report** now has **Library** and **Aircraft** (ADR-043). Aircraft: photos tagged Airplane or with a keyword under Aircraft; distinct shots (copies in other folders once); how many name an airline, type or registration; airlines, types and registrations counted; reads waiting for review; photos by year; one table each for airlines, types and registrations with photos, registrations, main airlines and types, first and last day seen, and Find. A row opens its photos; **Export to CSV…** writes it all.
- Core: `catalog::AircraftReportRepo::aircraft` (`tx.aircraft_report()`), `report::aircraft_to_csv` / `write_aircraft_csv`. App: `aircraft_report`, `aircraft_report_csv`. UI: `AircraftReportView`, `aircraftReport.ts`.
- Tests: `report_tests` (+5: totals and tables, every row opens exactly its photos, reads waiting, empty, CSV), Vitest `aircraftReport` (4), mocked Playwright `report` (+2), fmt and clippy on Rust 1.100, ESLint, Prettier, tsc.
- **Not run:** CI; in the app on the real library. On branch `feat/aircraft-report` (from `fix/aircraft-reading-2`).

## Read aircraft: registrations misread as digits; the same-shot window; Tag with AI to the same shot (2026-11-14)

- **Asked:** A7202143.jpg's OO-SFO, clear on the tail and the wing, was not read; a slider for the ± seconds (10 at first); Tag with AI's tags to identical photos within that window, same camera and lens.
- **Found:** the tail's registration was read (88 %) as `0O-SFO`; the wing's (small, slanted) is not found by the text detector.
- **Built:** misread digits in a registration read as letters (`marks::registration`); `ai.same_shot_s` and its slider in the review window; neighbours by camera **and lens** within the window; `cloud::tag_asset` gives its tags to the alike photos of the same shot.
- **Tests, run here (Windows):** `ai::aircraft` (+1: `0O-SFO`, `OO-SF0`, real prefixes with digits kept, no `OO-OOO` from zeros), `aircraft_tests` (8, +1: Tag with AI to the same shot, not another lens, not outside the window; the wider window and the lens rule for neighbours), app lib tests; Vitest (74), mocked Playwright `aircraft` (8); fmt and clippy on Rust 1.100, ESLint, Prettier, tsc.
- **Then, in the app** (same day): the RAW of A7202143 still missed OO-SFO (read `00-SFO`): fixed. A7202202.ARW (C-FVLU) was read right (C-FVLU, Air Canada, Boeing 787 Dreamliner), but the painted "787 Dreamliner" was unticked against adsbdb's "787-9": now it agrees. The review window was stuck on "Reading…" with 1,150 photos waiting: it rebuilt every photo's neighbours and thumbnails on each refresh (over 20 s) and, once reading had finished, refreshed without end. Now only the photos on screen get them, and it refreshes only while reading or when something changes. A7202769.jpg (Aer Lingus): the title is not read (curly letters), but `El-EWR` is now EI-EWR and `CA330-200` an Airbus A330-200; adsbdb names the airline. A7202535.ARW (Interjet): XA-MBA was too small for the detector on the whole photo; when an airline is read but no registration, the part around the name is now read again at full size, giving XA-MBA on the RAW and the JPEG (sample: G-ZZZA gained, nothing lost). Tests: `ai::aircraft` (+4), `aircraft_tests` (8), app lib tests (108), Vitest (+1), mocked Playwright `aircraft` (8), fmt and clippy on Rust 1.100, ESLint, Prettier, tsc.
- **Not run:** CI. On branch `fix/aircraft-reading-2` (from main at 0.5.2), PR 40.

## Version 0.5.2 (2026-11-13)

- **Asked:** "push everything and publish a new version".
- **Done:** version 0.5.2 everywhere it is set; release notes lead with what is new in 0.5.2 (the registration lookup, the same plane, the burst, names partly hidden, the filter, Explorer and Open in fixes, the catalog upgrade to schema 17). Goes to `main` with pull request 39.

## Show in Explorer and Open in for the network drive (2026-11-13)

- **Reported:** "the open in topaz does not seem to be working, also open explorer to file location does not seem to be working for the Z: drive".
- **Found:** Show in Explorer took only `\\?\` off a network path, handing Explorer `UNC\MYCLOUD-92LNT0\…`, which is no path. Open in gave the share path `\\MYCLOUD-92LNT0\…`, which some programs (Topaz Photo) do not open; Photoshop does.
- **Fixed:** both use `external::plain`, which gives a mapped share by its drive letter (`Z:\Photos-OldAcer\…`, found from the drive letters' real paths), else `\\srv\share\…`. Unit tests (letter, case, a near share name, local paths); on this computer DSC08634 is handed over as `Z:\Photos-OldAcer8-25-2018\DSC08634.ARW`, which exists.
- **Confirmed** by the owner with a test build: Open in Topaz Photo works on a Z: photo. When Topaz is already open it does not show a photo handed to a new launch (it opened at 11:43 with PICT1439.JPG; later attempts showed nothing until it was closed): Topaz's own behaviour.
- **Then asked:** say so when the program is already open. Open in now checks, before launching, whether a program known to ignore files while open (`external::IGNORE_FILES_WHEN_OPEN`: Topaz) is running (`keepsake_platform::program_running`, `tasklist` on Windows) and then says "Topaz Photo was already open, so it may not show this photo: close Topaz Photo and choose Open in again." Photoshop, which takes files while open, still says "Opened with Photoshop". Tests: core and platform unit tests, `open-in.spec.ts` (+1).

## The filters at the top showed nothing (2026-11-13, fixed)

- **Reported:** with the test build, every filter at the top left the grid empty and the count unchanged.
- **Ruled out** (on a copy of the owner's live catalog, made read-only): the search index (all 129,127 items), the view query (every filter answers in under 0.1 s), the on-screen update (0.5 s for 200 photos), the review window's refresh (27 ms for 458 reads); the library filter tests pass.
- **Seen in the log:** one on-screen update held the catalog's write lock for 54 s, and photos that cannot be rendered were put back in the queue every time they were on screen, all day.
- **Changed:** a slow write logs how long it waited for the lock, worked and committed; a slow filter (`view_open`, `view_rows`) logs where its time went; the on-screen update runs on its own thread (the latest set only), never on a command thread where a filter would wait behind it; a photo whose rendering failed for good is not queued again for being on screen (`render_tests`, +1).
- **Confirmed** by the owner with a test build: "Filters work now".

## Read aircraft looks registrations up, and tags the same plane's other photos (2026-11-13)

- **Asked:** look registrations up in free online databases and tag with what they say; tag other photos of the same registration that lack it; and photos within 10 seconds either side, when identical.
- **Decided** (ADR-041, addition; each asked): adsbdb.com, off until turned on in Settings; offered in the review window; the same plane's other photos suggested in the window; neighbours near-identical by On-device AI.
- **Built:** core `ai::aircraft::lookup` (with `icao-types.tsv`), schema v17 `aircraft_lookups`, `scan::{offer, found_for, neighbours, same_registration, add_to}`, `Ai::taken_near`, `Http::get`, the worker's lookup; app `aircraft_set_lookup`, `aircraft_same_plane`, `aircraft_add_keywords`, Accept with neighbours, the review data's lookups, neighbours and default-unticked keywords; UI: the registry line and "(adsbdb)" keywords, the burst list, the same-plane panel, the Settings switch; the mock backend.
- **Tests, run here (Windows):** core `ai::aircraft` (+3 for the lookup's answers), `aircraft_tests` (7, +3: a lookup asked once and offered with a disagreeing painted type unticked; neighbours by camera, time and likeness; the same registration's other photos); migrations, settings, catalog; app lib tests; Vitest (74, +2); mocked Playwright `aircraft` (8, +1), `a11y`; clippy and fmt on Rust 1.100, ESLint, Prettier, tsc. The live service was asked twice by hand (C-FIUJ known, VT-JEX unknown) to check its answer's shape.
- **Not run:** in the real app with the lookup on; CI. On branch `feat/aircraft-lookup` (from main at 0.5.1), not pushed. A library opened by this build moves to schema v17.

## Version 0.5.1 (2026-11-13)

- **Asked:** "push this change to v0.5"; chose a new release 0.5.1 (over replacing the published 0.5.0, or only merging).
- **Done:** version 0.5.1 everywhere it is set; `docs/RELEASE_NOTES.md` leads with what is new in 0.5.1 (the review window, reading more, the tree keeping its place, the catalog upgrade to schema 16). Goes to `main` in one pull request from `feat/aircraft-review`, which holds pull request 37.
- Before installing a test build on the owner's library, its catalog was backed up and checked (`E:\Pictures\2026\catalog-backup-20261113-045121-before-v16\`: integrity ok, schema 15, the row counts of assets, files, tags, jobs and AI sources equal to the live one).

## Read aircraft: you set the confidence and accept what is kept (2026-11-13)

- **Asked:** "make the confidence something that the user sets, and even when doing batch, create a new window in middle of screen and allow the user to play with the confidence … and the user will decide what to accept".
- **Decided** (ADR-041, addition; each asked): the sliders re-sort saved reads at once (nothing read again); only what is accepted becomes keywords; every Read aircraft opens the window; one slider per kind.
- **Built:**
  - Core: `marks::{Confidence, Candidates, candidates}`; `scan::{review_items, offered, accept, dismiss, Review}`; schema v16 `aircraft_reads`; reading keeps candidates and adds nothing; folders and dates re-read photos read before; settings `ai.aircraft_{registration,airline,type}_pct` (80, 85, 70). CLI `scan --accept`.
  - App: `aircraft_target_ids`, `aircraft_review`, `aircraft_set_confidence`, `aircraft_accept`, `aircraft_dismiss`; the levels in `AircraftStatus`.
  - UI: `AircraftReviewWindow` from the photo menu, the viewer, folders and dates; the levels in Settings → Read aircraft; the mock backend.
  - Also: clippy on Rust 1.100 (`needless_bool` in `render::needs_render`, on pull request 37's branch).
- **Tests, run here (Windows):** core `ai::aircraft`, migrations, settings (35), `aircraft_tests` (4, now: nothing added until accepted, accept and dismiss, only aircraft keywords, old reads read again), `catalog_tests`; app lib tests (bindings); Vitest (72, +4 for the window's helpers); mocked Playwright `aircraft` (7, rewritten for the window: sliders, untick, accept, dismiss, accept all, Stop, Open Settings, folder, year), `ai`, `folder-tree`, `calendar-tree`, `viewer`, `a11y`, `keyboard`, `tree-place`; fmt and clippy on Rust 1.100, ESLint, Prettier, tsc.
- **Not run:** in the real app window on the owner's library; CI. On branch `feat/aircraft-review` (from `fix/aircraft-reading`), not pushed. A library opened by this build moves to schema v16.

## Read aircraft reads more of what is painted (2026-11-12)

- **Asked:** "the module that reads aircraft information seems to be not very accurate, as there are pictures that are very clear with registration type and aircraft type that are not being recognized" (DSC05834: the registration under the wing; DSC05972: the type by the door).
- **Found:** the registration under the wing reached the text recogniser upside down; the type was read (`BoeinG 777-300eR`, 0.81) but dropped below the 0.85 cut-off; Jet Airways was not in the airline list.
- **Fixed** (ADR-041, addition): unsure lines are also read turned half a turn; painted types count from 0.7; airlines that no longer fly are listed.
- **Tests, run here (Windows):** `ai::aircraft` unit tests (25, +3: a turned crop, the better reading, the owner's Jet Airways lines), `aircraft_tests`; clippy, fmt. The two photos and 30 of the owner's Airplane photos read with the CLI (copies; originals only read): 18 marks kept, 0 lost, 1 gained.

## Release 0.5.0 published (2026-11-12)

- The first run of the Release workflow failed: the x64 job uploaded `keepsake.exe` for the smoke test, but `tauri build` builds only the app. Pull request 36 adds a *Build CLI* step. Its macOS check could not get a runner (GitHub capacity), so the owner chose to merge it with Windows green only ("merge with out the macos"); the change touches only the Windows release workflow.
- Tag `v0.5.0` was moved to that merge (the retry in `scripts/release.md`); every release job passed, including the install test, and the owner published the release.

## Version 0.5.0 (2026-11-11)

- **Asked:** "merge all features into the main branch and let us update the version to 0.5 as we did a lot of additions. I want a clean build after the merge".
- **Done:** version 0.5.0 in `Cargo.toml` (every crate), `tauri.conf.json` (the installers' names), both `package.json` files and the mock; `docs/RELEASE_NOTES.md` rewritten for 0.5.0 (what is new since 0.1.0, the catalog upgrade to schema 15, when Keepsake goes online).
- Everything goes to `main` in one pull request from `feat/edit-suggestions`, which holds every branch (`build/merge-all`, `feat/aircraft-folder` and those before them).

## The sidebar tree keeps its place (2026-11-11)

- **Asked:** "When I am right clicking..it always go back to top of tree", then "fix it to save last location it was on".
- **Found:** both trees (By date, By folder) threw away every loaded level whenever the library changed: a Tag photos, Read aircraft or Scan again job moving on or finishing, an edit saved, a folder being added, a filter changed. The tree shrank to its top level for a moment, so its scroll fell back to the top, and the levels then loaded again. The right-click actions start exactly those jobs. Nothing remembered the tree's place over a restart either.
- **Fixed:**
  - `useCalendarTree` and `useFolderTree` keep the loaded levels on screen while they load again, and replace each when its new counts arrive: the tree never shrinks.
  - `treeMemory` remembers, for each tree, the open levels and how far it is scrolled (this computer's web storage); the sidebar scrolls back there once the levels have loaded (given up after 5 s, or as soon as the user scrolls).
  - The right-click menus take focus without scrolling the list under them (`ContextMenu`).
- **Tests, run here (Windows):** mocked Playwright `tree-place.spec.ts` (3, all of which fail on the old code: 600 → 96 px after Tag photos, 300 → 109 px after Scan again, closed after a restart); Vitest `treeMemory.test.ts` (3); `folder-tree`, `calendar-tree`, `ai`, `keyboard`, `show-in-folder`, `aircraft`, `library`; ESLint, Prettier, tsc.
- **Not run:** in the real app window on the owner's library.

## Edit suggestions for Photoshop and Topaz Photo (2026-11-11)

- **Asked:** "a new right click option that will analyze the image and give edit suggestions using Photoshop or Topaz".
- **Decided** (ADR-042, each choice asked): measured on this computer first, an AI asked only when the user presses Ask; kept in the catalog; one photo at a time.
- **Built:**
  - Core: `ai::suggest` (`measure`, `rules`, `ask`), schema v15 (`edit_suggestions`), `ai.suggest.<provider>` jobs on the cloud worker (`RenderService::with_adviser`). The provider modules take a shared `cloud::Task`, so tagging and suggestions use one request path.
  - App: `edit_suggestions`, `edit_suggestions_ask`, `edit_suggestions_stop` (`src-tauri/src/suggest.rs`); DTOs in `api.rs`; bindings regenerated.
  - UI: **Edit suggestions…** in the photo menu, **Edit suggestions** in the viewer, `EditAdviceWindow` (suggestions, what was measured, Ask an AI with its cost, Open in Photoshop / Topaz Photo, Measure again); the mock backend (`?apps=ps`, `?suggestWait=1`).
- **Tests, run here (Windows):** keepsake-core unit tests for `ai::suggest`, `ai::cloud` (unchanged ones pass) and migrations; `suggest_tests` (3: measuring, asking through the render service with a stand-in AI, a refusal and Stop); Vitest `editAdvice.test.ts`; mocked Playwright `edit-advice.spec.ts`.
- **Not run:** in the real app window with a real AI key; CI. On branch `feat/edit-suggestions` (from `feat/aircraft-folder`), not pushed.
- **Installing:** a library opened by this build is at schema v15; older builds refuse it.

## Read aircraft for a folder or dates (2026-11-11)

- **Asked:** "batch the Read Aircraft function … at the folder level also … scan all the folder for any pictures with Aircraft tag and do the read function".
- **Built** (ADR-041, addition): right-click a folder, or a year, month or day, → **Read aircraft**. It reads the photos there tagged Airplane, Helicopter or Airport (AI tag or keyword) that were not read yet, in the progress window Tag photos uses.
  - Core: `scan::{AIRCRAFT_TAGS, target_items, enqueue_target, target_status, stop_target}`; `Target::query` is crate-visible.
  - App: `ai_analyze_folder`, `ai_folder_status`, `ai_folder_stop`, `ai_analyze_range`, `ai_range_status`, `ai_range_stop` take `what` = `aircraft`.
  - UI: the folder menu and the date menu have Read aircraft; the progress window's texts.
- **Tests, run here (Windows):** `aircraft_tests` (+1: only the tagged photos of the folder and the folders in it, each once, the whole drive, Stop); clippy and fmt; Vitest (+2); mocked Playwright `aircraft.spec.ts` (+2: a folder, a year and Settings when off), `folder-tree`, `ai`, `a11y`, `calendar-tree`.
- **Not run:** in the real app window; CI. On branch `feat/aircraft-folder` (from `build/merge-all`), not pushed.

## Everything gathered for main (2026-11-11)

- **Asked:** "push all and merge all into main".
- **Pushed:** every local branch that was missing or behind on GitHub (11 branches).
- **Gathered** on `build/merge-all`, from `feat/aircraft-reader` (which holds `build/all-features`: faces, Tag with AI, the thumbnail and folder work, Read aircraft): `ci/macos-15` (the Mac job on macos-15), `chore/ignore-vite-cache`, `chore/launcher-main` (`keepsake.bat` follows `main`).
  - The Mac Ctrl+click fix of `ci/macos-15` was already in `useItemMenu` (`isMenuClick`), with its test in `show-in-folder.spec.ts`; the old `claude.spec.ts` stays deleted (it is `cloud.spec.ts` now).
- **Checked here:** ESLint, Prettier, tsc, Vitest; mocked Playwright show-in-folder, library, aircraft, multi-select. The merges changed no Rust code.
- **Not done here:** `main` takes it through a pull request, once `windows-latest` and `macos-15 (Rust)` pass.
- **Installing:** a library opened by this build is at schema v14 and older builds refuse it ("catalog schema version 14 is newer than this build supports"). Install the newest `Keepsake_0.1.0_x64-setup.exe` only: an older installer has the same name.

## Read aircraft: registration, airline and type (2026-11-11)

- **Asked:** "a local model that can look at airplane pictures and try to extract the visible text from the planes like airline name, registration number and attempt to identify the type of aircraft".
- **Decided** (ADR-041, each choice asked): PP-OCRv5 for the text on the ONNX Runtime already there, SigLIP 2 for the type from the look; results as keywords under `Aircraft`; the server detector (96 MB in all) after comparing it with the small one on the owner's photos.
- **Found:** registrations cannot be read from thumbnails (about 5 px high), so photos are read at full size from their file, which is only read. On 40 Airplane-tagged photos: a registration in 8, an airline in 11, a painted type in 3. The type from the look is a rough guess (right for 737s, often wrong between wide-bodies), so it is only given when it stands out.
- **Built:**
  - Core: `ai::aircraft` (`ocr`, `marks`, `types`, `scan`, `install`), `airlines.tsv`, `aircraft-types.tsv` and its vectors, the aircraft worker in `RenderService` (`RenderOptions::aircraft`, `AircraftReady` / `AircraftUnavailable`), `[ai] aircraft`, `render::full::decode_full`, `ai::install::ModelFile` (moved from the face models), `cloud::job_status`, `ai::tag_source_id` / `tag_sources`, schema v14 (`ai_tag_sources` without the provider list).
  - CLI: `keepsake ai aircraft install | status | scan | read`.
  - App: `aircraft_status`, `aircraft_enable`, `aircraft_install_cancel`, `aircraft_remove_models`, `aircraft_read`, `aircraft_read_status`, `aircraft_read_stop`; `aircraft://install`, `aircraft://status`; the inspector's Tagged with AI lists **Aircraft reader**.
  - UI: Settings → Read aircraft; right-click → Read aircraft and the viewer's button; the progress window.
  - Scripts: `-WithAi` / `--with-ai` fetch the two text models; `make-label-vectors.py … aircraft-types`.
- **Tests, run here (Windows):** core unit tests (`ai::aircraft`: boxes at any angle, crops, decoding, registrations, airlines, painted types, the type list, keywords; the v13 → v14 migration); `aircraft_tests` (the worker with a stand-in reader: full size not the thumbnail, keywords and their source, nothing twice, the thumbnail when the file is away, waiting, Stop, missing models; originals unchanged) and, with the real models on three of the owner's photos, KLM / PH-BQB, Air Canada / C-FJZS / Boeing 777-300ER, Emirates; `xmp_tests` (the `aircraft` source is read back); clippy and fmt for core, CLI and app; app bindings; Vitest `aircraft.test.ts`; mocked Playwright `aircraft.spec.ts` (5) and `cloud.spec.ts`; tsc, ESLint, Prettier.
- **Not run:** the whole workspace's tests and the other Playwright specs (targeted runs only on this machine); CI on Windows and macOS (nothing is pushed yet). Not tried in the real app window, only against the mock backend and from the command line.

## Face matching tuned (2026-11-09)

- **Asked:** "it is matching a bald man with glasses to a woman wearing a headscarf …what can we do", then "Yes, build them".
- **Found** (read-only, on the product owner's library): 7,502 confirmed and 8,616 suggested faces for one person; most suggestions at 0.4–0.5. Matching by the nearest confirmed face with a 0.363 cut-off let strangers in. Tested on the user's own confirmations and rejections: the person's average face at 0.55 separates them far better (see ADR-040).
- **Built:** scoring against the average face of the same years; cut-off 0.55 with Looser / Stricter (`[ai] face_match_pct`); faces like a rejected one not suggested; faces under 60 px not used; waiting suggestions scored again (estimated on that library: about 16,000 → about 900); **Check <name>'s faces** (least alike first, Remove). App: `faces_suggest(person, matchPct)`, `faces_check`; `faces_people` re-scores everyone's suggestions; `FaceDto.personId`, `SuggestDto.matchPct`.
- **Tests, run here:** face_store_tests (+3: one wrong confirmation does not pull in a stranger and Check lists it first; a face like a rejected one is not suggested; small faces, Stricter takes suggestions off, rescore_all), the Find-more and Name-and-find tests still pass; core library, app tests (bindings), clippy; Vitest; mocked Playwright name-find (+1: Looser/Stricter, Check and Remove), people (a name opens Check), faces, a11y.

## People: name a face and find that person — plan, steps 1–5 (2026-11-08)

- **Asked:** "tag a person's picture with a name and … use on machine AI if possible to tag all the pictures this person is in regardless of age", then "add a right click, name and find".
- **Done:** a proposal only, ADR-040: right-click → Name and find…, on-device face finding (YuNet, MIT) and recognition (SFace, Apache-2.0), suggestions the user confirms, stepping through the years for different ages, names in standard MWG face regions in the sidecars, and a six-step plan. Licences were checked on the OpenCV Zoo model pages; InsightFace's models were left out (research only).
- **Approved** ("Approve, start step 1"): all five choices as proposed.
- **Step 1 built — models and the face pipeline (core, no UI yet):**
  - `ai::faces`: `FaceModels` (`find`, `describe`, `find_and_describe`), `detect` (YuNet input and decoding, merging overlaps), `align` (five-point straightening), `install` (the two pinned models, BLAKE3-checked, `KEEPSAKE_FACE_DETECTOR` / `KEEPSAKE_FACE_RECOGNIZER`).
  - `model::open_session` shared by the image encoder and the face models.
  - Setup scripts: `-WithAi` / `--with-ai` also fetch the two face models (SHA-256 pinned).
- **Tests, run here:** 16 unit tests (`ai::faces`: decoding, merging, fitting, alignment, input order, pins); `face_tests` with the real models (load, a blank picture has no faces, 128 unit numbers, the same each time, the graphics card and the processor agree); the corpus test on the product owner's photos: 49 photos read, 25 with faces, 56 faces, each found again at 768 px and matching itself (lowest 0.939; same person from 0.363). The model and corpus tests skip in CI (no models there), like the image encoder's.
- **Step 2 built — searching photos and storing faces:**
  - Core: schema v13 (`people`, `face_scans`, `faces`, `face_rejections`), `catalog::Faces` (save a search keeping named faces, people, set a person, reject, counts, photos not searched, delete all), `faces::scan` (`ai.faces` jobs, `FaceFinder`, enqueue, status, stop, delete all), the face worker in `RenderService`, `[ai] faces`, `Jobs::remove_all_queued`.
  - Fix found by the new tests: the AI and face workers could wait forever for a thumbnail queued after the thumbnail workers had ended (when the service stops at an empty queue). They now wait only while a thumbnail worker runs; searching every photo queues its thumbnails first.
  - CLI: `keepsake ai faces install | scan | status | delete-all --yes`.
  - App: `faces_status`, `faces_enable` (download with progress, `faces://install`), `faces_install_cancel`, `faces_scan_all`, `faces_stop`, `faces_delete_all`, `faces_remove_models`; `faces://status` when the face worker starts or cannot.
  - UI: Settings → Recognise faces (on/off, progress, Search all / Stop, Delete all face data asked first, Delete the downloaded face models).
- **Tests, run here:** `face_store_tests` (the worker with a stand-in: thumbnails searched, tiny faces left out, a photo waiting for its thumbnail, not searched twice; named faces kept on a new search, one person per name, rejections; Delete all; thumbnails queued with a search; no models: the worker says why and the rest goes on); the step-1 tests; catalog, AI, render, core library, CLI and app tests; Vitest `faces.test.ts`; mocked Playwright `faces.spec.ts` (and the other Settings tests).
- **Step 3 built — Name and find:**
  - Core: `faces::people` (`name_face`, `suggest`, `review`, `decide`), `scan::search_now`; `Faces::{of_person, candidates, person, suggest, unreject}`; face rows carry the photo's capture time and the suggestion's likeness (`faces.likeness`, added to the unreleased schema v13).
  - App: `faces_of_photo`, `faces_people`, `faces_name`, `faces_find`, `faces_suggest`, `faces_review`, `faces_decide`.
  - UI: **Name and find…** in the photo menu and the viewer; `NameFindWindow` (faces of the photo, name with earlier names offered, searching with Show matches so far, Review by year with click-to-reject, Confirm, Find more).
- **Tests, run here:** `face_store_tests` (+2: suggestions most like the named face, under the threshold left out, one a photo, not in her own photos, rejections kept, answers only for her suggestions, naming a rejected face; Find more stepping 2020 → 2018 → 2016 → 2014 with undated photos looked at); core library; app (bindings regenerated); Vitest (`faces.test.ts`: widening, cut-out shape, by year, search line); mocked Playwright `name-find.spec.ts` (3) with the faces, cloud, viewer and a11y specs; looked at in the browser.
- **Step 4 built — names in the sidecars and search** (product owner: "complete steps 4 and 5 … you have my approval"):
  - XMP: nested values (`xmp::Value`, `XmpPacket::{value, set_value}`), namespaces `mwg-rs`, `stArea`, `stDim`; `AssetXmp::{face_regions, face_size, face_rejections, face_names}`; other apps' regions kept; `keepsake:FaceNames`, `keepsake:FaceRejections`.
  - Catalog: `face_rejections_pending` (v13); `Faces::{confirmed_names, confirmed_regions, rejection_boxes, photos_with_decisions, restore_confirmed, restore_rejection, forget_decisions}`; `save_scan` gives a restored face its description and applies waiting rejections.
  - `MetadataService::sync_faces` (`People|<name>` keywords and the sidecar); `people::name_face` / `decide` and `scan::delete_all` take the library and call it; the rebuild restores people, faces and rejections.
- **Tests, run here:** xmp_tests (+3: Lightroom-style regions read, other apps' regions kept and Keepsake's taken off, nested values; the full round trip has faces), face_store_tests (+2: keywords, sidecars, rebuild, the next search keeps the names and the rejection; Delete all takes the names off and leaves the user's `People|Bob`), rebuild, AI, catalog, core library, CLI and app tests; clippy.
- **Step 5 built — the Inspector and the viewer:**
  - Core: face state `hidden` ("not a face", v13); `Faces::hide`; `people::{not_this_person, not_a_face}`; a new search keeps faces with a "not this person".
  - App: `faces_of_photo(id, search)`, `faces_not_person`, `faces_not_face`.
  - UI: Inspector **People** (`PeopleBlock`); viewer **Faces** button and key **P** (F is full screen), face boxes at the photo's zoom, a box menu (Name…, Not <name>, Not a face); Name and find opens with the clicked face picked.
- **Tests, run here:** face_store_tests (+1: not this person, not a face, not added again by a new search, never suggested); xmp, rebuild, face, app tests; clippy; Vitest; mocked Playwright `people.spec.ts` (3) with name-find, viewer, metadata, a11y and faces specs.
- **Next:** step 6, the People screen (every person, unnamed faces grouped by likeness, rename, merge). Not started: it was not part of this request.

## Which AI tagged it, Tag with AI to All, tags in the search bar (2026-11-08)

- **Asked:** "keep track of AI tags and indicate which AI tagged them... visible in the sidebar", "an additional option in the dropdown for tag with AI to allow to tag with all", then "add tags to search". Chosen: the Inspector, AIs kept separate, tag chips in the search bar (ADR-039).
- **Built:**
  - **Core:** migration 12, `ai_tag_sources`; `Ai::{tag_sources, add_tag_sources, set_tag_sources, prune_tag_sources}`; `MetadataService::add_ai_keywords` (used by the cloud worker); `set_user_tags` forgets removed keywords' sources; XMP `keepsake:AITagSources`, restored by a rebuild; `SearchQuery::tags` (every one must match); `[ai] cloud_provider = "all"` (`AiSettings::cloud_all`).
  - **App:** `ai_tags` returns `byAi`; `ai_cloud_set_default` takes `all`; `Query.tags`.
  - **UI:** Inspector **Tagged with AI** (a row per AI) and an *On-device* label; **All (…)** in the Tag with AI list (cost in all, each privacy note, a count per AI); tag chips with suggestions in the search bar (`tagSearch.ts`).
- **Tests:**
  - `each_ai_is_recorded_for_the_keywords_it_gave_and_it_survives_a_rebuild` (ai_tests), the chips in `hierarchical_tags_and_search` (catalog_tests: `with_all`), `ai_tag_sources_of_an_unknown_ai_are_ignored` and the full XMP round trip (xmp_tests), `cloud_all` in the settings test.
  - Vitest `unit/tagSearch.test.ts`; mocked Playwright: `All sends the photos to every AI…` (cloud.spec) and `tags in the search bar…` (ai.spec); the AI list test now expects the All option.
- **Checked here:** `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings`, ESLint, Prettier, `tsc`, `vite build`, and the UI against the mock backend in the browser (chips, All, the Inspector rows).
- **Run here** (the product owner turned local tests back on): keepsake-core `ai_tests`, `catalog_tests`, `rebuild_tests`, `xmp_tests` and `--lib`; `keepsake-app` (the regenerated bindings matched); Vitest; mocked Playwright `cloud`, `ai`, `library`, `a11y`, `metadata`. All passed.
- **Not verified:** no real AI call; the other Playwright files and the real-app tests are left to CI.

## Tag with AI: Claude, ChatGPT or Gemini (2026-11-08)

- **Asked:** "give the user the ability to select which AI to use when tagging a single picture, Gemini, ChatGPT, CoPilot,...". The product owner chose Claude, ChatGPT and Gemini; Copilot has no public API for this (ADR-038).
- **Built:**
  - **Core, `ai::cloud`:**
    - `Provider` and `CloudModel` (three models each), `CloudTagger`, and `Tagger::tag(provider, …)`.
    - `cloud::openai` (Responses API, strict Structured Outputs, `store: false`) and `cloud::gemini` (`generateContent`, `responseJsonSchema`, key in a header). `cloud::claude` is ADR-036's code, moved.
    - Shared: the prompt, schema, tidying and HTTP errors. Key checks per provider.
    - Jobs `ai.openai` and `ai.gemini` beside `ai.claude`; one worker runs all three (`with_cloud`).
  - **Settings:** `[ai] openai_model`, `gemini_model`, `cloud_provider`.
  - **Platform, `secrets`:** `api_key(id)` / `set_api_key(id, …)`, one entry per provider; Claude's stays.
  - **App:** `ai_cloud_info`, `ai_cloud_set_key`, `ai_cloud_set_model`, `ai_cloud_set_default`, `ai_cloud_tag`, `ai_cloud_status`, `ai_cloud_stop` (the `ai_claude_*` commands are gone).
  - **UI:**
    - **Tag with AI…** in the photo menu and the viewer.
    - The ask-first window has an AI list (providers with a key) and the provider's privacy note; the AI used is offered first next time.
    - Settings → Tag with AI: a section per provider with model, key and note.
- **Tests (run in CI only; local test runs are turned off on this computer):**
  - Unit: `ai::cloud` (providers, models, keys, tidying, errors, a missing key, a model of another provider, no network), and `claude`, `openai`, `gemini` (request, answer, problems, headers).
  - `each_provider_keeps_its_own_model` (settings) and the `secrets` tests.
  - `each_provider_has_its_own_jobs_and_one_worker_runs_them_all`, plus the two ADR-036 worker tests moved to the new API.
  - 7 mocked UI tests (`e2e/mocked/cloud.spec.ts`).
- **Checked here:** `cargo build`, `cargo clippy --workspace --all-targets -D warnings`, `cargo fmt`, ESLint, Prettier, `tsc` and `vite build`.
- **Not verified:**
  - No test was run on this computer, and no real call to OpenAI or Google was made (no keys).
  - The TypeScript bindings were written by hand; CI regenerates them and fails if they differ.
- **Fix, same day:** Gemini keys in the newer format (`AQ.…`, with dots) were refused as "does not look like a Gemini API key". Keys may now contain dots, and Gemini keys may be up to 256 characters; the key test covers an `AQ.` key.
- **Fix, same day:** every Gemini request was refused with "Request contains an invalid argument". A check with the product owner's key showed Gemini refuses the tag list as an `enum` in `responseJsonSchema` (it accepts the same request without it, with `thinkingLevel` LOW). The list now goes with the question; the answer is still checked against it. Test: `only_tags_on_the_list_are_kept_without_an_enum`.

## CI: the Mac job runs on macos-15 (2026-11-08)

Since 8 Nov 2026 GitHub refuses the `macos-14` runner ("The configuration 'macos-14-arm64-us-default' is not supported"), so every macOS check was cancelled before it ran, on `main` and on every branch. The Mac job in `.github/workflows/ci.yml` now runs on `macos-15` (Apple Silicon) and is named `macos-15 (Rust)`; the commented-out DMG job in `release.yml` and the Definition of Done in `CLAUDE.md` say the same. Keepsake still supports macOS 14 and later: this only changes the machine the tests run on. The required check on `main` must be renamed from `macos-14 (Rust)` to `macos-15 (Rust)` in the repository's branch protection (done 8 Nov 2026).

The first macos-15 run then failed one UI test, `library.spec.ts` multi-select: on a Mac, Ctrl+click also fires a right-click, and the photo menu from Tag with Claude (ADR-036) opened and took the keyboard. The grid now ignores that event when Ctrl is down, so Ctrl+click only toggles the selection; a right-click, the Menu key and Shift+F10 still open the menu. New mocked test: "Ctrl+click toggles the selection and opens no photo menu" (`claude.spec.ts`).

---

## Tag the photos with no date (2026-11-08)

- **Asked:** "I have around 1700 pictures that have no date but I can't tag them". Right-clicking **No date** in the calendar did nothing: Tag photos took only a date range.
- **Built:** `ai::Target::Undated` (items with no capture time); app `ai_analyze_undated`, `ai_undated_status`, `ai_undated_stop`; the sidebar's **No date** has a menu with Show and Tag photos (not Find duplicates: those are of one day; "Calendar" still has no menu); the progress window says "Photos and videos with no date."
- **Tests, run here:** `the_photos_with_no_date_can_be_tagged_and_stopped` (ai_tests); mocked Playwright `right-click No date: tag the photos with no date` and `the Calendar entry has no date menu` (ai.spec), with the calendar-tree, keyboard and a11y specs; app and core tests; clippy, ESLint, Prettier.



---

## Exit also stops imports, backups and the AI download (2026-11-08)

- **Built (on top of ADR-037, from PR #24):** the exit hook is now `shutdown::on_exit`. It asks the render service, a running import, a backup or verify (or folder scan) and an AI model download to stop, waits up to 5 s for all of them, then stops the import ExifTool. Render services left finishing their jobs by a restart (Settings) are waited for too, so their ExifTool is stopped as well.
- **Corrected:** the comment on `close_helpers_with_app` said a macOS helper ends by itself when its input closes. It does not: ExifTool's `-stay_open` reader polls a closed input every 10 ms forever (`ReadStayOpen` in `exiftool.pl`), on macOS as on Windows.
- **Tests:** `shutdown` tests in the app crate: the exit stops a service and drops what it owns, stops an import, and gives up after its wait.
- **Not done:** a macOS safety net for crashes.

---
## Merged to main; macOS CI on hold (2026-11-08)

- PR #28 (on-device AI) and PR #29 (Tag with Claude, helpers end with the app) are merged into `main`. Both passed Windows CI.
- **macOS CI is on hold** (product owner: "we can ignore the macOS for now as I have put that on hold for now"). GitHub no longer offers the `macos-14` runner ("The configuration 'macos-14-arm64-us-default' is not supported"), so the required `macos-14 (Rust)` check fails at once. Until macOS work resumes, PRs are merged with the admin override once Windows CI is green. Resuming means moving the job to a supported runner and updating the required check in the branch protection.
- `scripts/keepsake.bat` now follows `main`.

## Helpers end with the app (2026-11-08)

- **Asked:** "got an error on install". The installer could not replace `exiftool.exe`: two ExifTool processes from earlier sessions were still running. Then "Yes, fix it" (ADR-037).
- **Why they were left:**
  - A `-stay_open` ExifTool does not end when its input closes.
  - Closing the window ends the app without running destructors.
  - The import ExifTool lives in a `static`, which is never dropped.
- **Built:**
  - `ExifTool::shutdown` and `ExifTool::pid`.
  - The app stops the render service and the import ExifTool on exit.
  - On Windows, the app joins a kill-on-close job object (`keepsake_platform::close_helpers_with_app`). Programs opened with "Open in" or in Explorer break away from it and stay open.
- **Tests:**
  - `shutdown_ends_the_process_even_when_the_handle_is_kept` (real ExifTool).
  - `closing_the_job_ends_its_processes` and `a_process_outside_the_job_keeps_running` (Windows).
- **Not verified:** closing the installed app and checking Task Manager. That is a manual step in TEST_ME.md.

## Tag with Claude (2026-11-08)

- **Asked:** "for individual photos, I would like to add another tagging option using the best external LLM that can do it". The product owner chose (ADR-036):
  - the model in Settings: Opus 5.5 by default, Fable 5.1 or Haiku 5.5;
  - `ureq` + `keyring` as the new dependencies;
  - tags from the list plus up to 5 new ones;
  - a right-click menu on photos.
- **Built:**
  - **Core, `ai::cloud`:**
    - The request: photo, tag list, JSON schema, `effort: low`, fallback.
    - Reading the answer: list tags only, new tags tidied, refusals and errors sorted into retry or not.
    - Keyword paths, with new ones under `AI|`.
    - The `ai.claude` job, with `enqueue`, `status` and `stop`. The render service runs it on its own worker (`with_claude`). `RenderError::Refused` is not retried.
  - **Platform, `secrets`:** the API key in Windows Credential Manager / the macOS Keychain. `KEEPSAKE_CLAUDE_KEY` overrides it.
  - **App:** `ai_claude_info`, `ai_claude_set_key`, `ai_claude_set_model`, `ai_claude_tag` (a selection), `ai_claude_status` and `ai_claude_stop`. A new setting, `[ai] claude_model`.
  - **UI:**
    - A right-click menu on the grid: Open and Tag with Claude… (also the Menu key or Shift+F10).
    - A Tag with Claude button in the viewer.
    - Settings → Tag with Claude: model and key.
    - The progress window asks first (count, model, cost) and shows problems.
- **Tests:**
  - 7 unit tests in `ai::cloud`: base64, key check, request, answer, errors, keyword paths, headers.
  - `claude_tags_become_keywords_from_the_thumbnail_only` and `a_refused_key_fails_the_photo_and_says_why` run the worker with a stand-in for Claude.
  - The `secrets` environment override.
  - 5 mocked UI tests (`e2e/mocked/claude.spec.ts`).
- **Not verified:**
  - A real call to the Claude API: there is no key in this session or in CI.
  - The Windows ARM64 build with `ring`.

## On-device AI: content tags and same-day duplicates (2026-11-07)

### What was asked
- A small model running on the product owner's own computer to (1) find exact and near-identical photos taken on the same day and pick a keeper, without touching originals, and (2) tag photos by content (people, beach, dog, food), searchable and removable. Design first, then build after approval.

### What was decided (ADR-035, approved)
- **Model:** SigLIP 2 base (Apache-2.0), with the image encoder only. **Runtime:** ONNX Runtime via `ort` (load-dynamic), using DirectML on Windows and CoreML on macOS, else the CPU.
- **Tags:** a fixed list of 102. **Duplicates:** non-keepers are marked "not kept" and nothing is deleted.
- **Measured** on the product owner's laptop: 80 ms a photo on the integrated Radeon (fp32), so 100k photos take about 2.2 h once.

### What was built
- **Core** (`keepsake_core::ai`):
  - the model wrapper, with GPU first and CPU fallback, and preprocessing;
  - the int8 embedding store and the 64-bit difference hash;
  - the label set and its SigLIP scoring;
  - same-day grouping (union of hash and cosine links, burst-aware);
  - the `ai.analyze` job on the render service's new AI worker;
  - model install (curl + BLAKE3) and re-tagging from stored vectors.
- **Catalog:** schema v9 (`ai_analysis`, `ai_tag_rejections`, `duplicate_choices`); `SearchQuery::hide_not_kept`; the snapshot includes the new decisions.
- **Edits:** `MetadataService::{reject_ai_tag, keep_ai_tag, set_duplicate_choice, pick_keeper}`. The XMP fields `keepsake:AITagsRejected` and `keepsake:DuplicateChoice` are read and written, and restored by rebuild.
- **App:**
  - Duplicates screen;
  - Settings → On-device AI (download with progress, GPU switch, delete model);
  - AI tags in the inspector;
  - Hide not kept in the toolbar;
  - ONNX Runtime and DirectML in the Windows installer.
- **CLI:** `keepsake ai status | install | run | duplicates | retag`.
- **Setup:** `setup.ps1` installs ONNX Runtime + DirectML (x64 or ARM64), and `-WithAi` adds the model. `setup.sh` does the same for ONNX Runtime 1.31.1 on Apple Silicon, with `--with-ai`.
- **Label vectors:** `scripts/make-label-vectors.py` (developer tool).

### Changed the same day: only the dates you ask about
- **Asked:** "why is keepsake so slow in finding duplicates", then "it should not try to seek the whole catalogue to find them, I should be able to go to a specific date and right click to select find duplicated and tag".
- **Found:** 144 of 129,127 items had been analysed, at 1.5 s each. Each result waited 2–3.5 s for the catalog on the USB drive (its write-ahead log was 247 MB) while background thumbnails and proxies wrote too. The model took 80 ms, and on a copy of the catalog a save took under 1 ms.
- **Built:**
  - Turning AI on analyses nothing by itself.
  - Right-click a year, month or day in the sidebar's calendar tree → **Find duplicates and tags** (also the Menu key or Shift+F10). It queues that range ahead of other work (thumbnails too, no proxies) and opens Duplicates on it, with "Analysing: n of m done…", refreshing every 3 s. "All analysed dates" goes back to every day.
  - The worker drops the old background AI jobs and waits only for requested thumbnail jobs.
  - `keepsake ai run --from --to` analyses a range from the CLI.
- **Tests:** `only_the_dates_asked_for_are_queued_ahead_of_the_backlog` and `the_summary_can_be_limited_to_dates`. The worker test now asks for its day, with a stale background job dropped. The mocked UI covers right-click a year, the keyboard menu, and AI off.

### 7 Nov 2026 (evening): one progress window, and the launcher updates itself
- **Asked:** "I do not see the tagging progress bar?" Tag photos on a date showed only a line in the status bar; the progress window was for folders. Now Tag photos on a year, month or day opens the same window, with its bar, Stop (`ai_range_stop`) and Hide. The status-bar line is gone.
- **Asked:** "update my script in keepsake/scripts". `scripts/keepsake.bat` now gets the latest changes of its branch (`git pull --ff-only`) before it starts or builds the app. It skips this when files there were changed, and carries on with the copy it has if it is offline.
- **Tests:** the mocked UI's date tagging uses the window (getting ready, bar, done), Stop on dates, and AI off in the window.

### 7 Nov 2026 (evening): an app icon
- **Asked:** "how about we create an icon for the app!" The product owner chose a modern camera (from a camera and a lens, after three first concepts).
- **Built:** a mirrorless camera, front view, dark grey on an orange rounded square. The source is `app/ui/src-tauri/icons/icon.svg`. It was rendered to a 1024 px PNG (Edge, headless), and `pnpm tauri icon` made the `.ico` (Windows), the `.icns` (macOS) and the PNGs; only the desktop files are kept. This replaces the blank placeholders. No new dependency.

### 7 Nov 2026 (evening): whole folders, a progress window, quicker saves
- **Asked:** "I want to be able to run it at a top level folder tree and it traverses the tree and tags, I would like to see a window showing progress", and to speed it up. Before that: "Keepsake started and now everything is hung". The app was busy, not hung. On start it caught up on thumbnails and proxies, and catalog writes on the USB drive took up to 12 s. By the time it was checked nothing was queued.
- **Built:**
  - Folder menu: **Find duplicates** and **Tag photos** for a folder and all below it.
  - A progress window in the corner with Stop, Hide (a corner button brings it back), Close and Show duplicates.
  - The AI worker claims and saves 32 jobs at a time: two catalog writes per 32 photos instead of 96.
  - Core: `ai::Target`, `enqueue_target`, `target_status`, `stop_target`, `Ai::matching`, `Jobs::pending_matching`, `Jobs::remove_queued_for`, `ai::analyze::{prepare, save}`.
  - App: `ai_analyze_folder`, `ai_folder_status`, `ai_folder_stop`.
- **Tests:** `a_folder_and_the_folders_in_it_can_be_tagged_and_stopped`; the worker and range tests run through the batched worker; the mocked UI covers tagging a folder (window, Hide, done) and stopping a folder's duplicate search.

### 7 Nov 2026 (later): best-guess tags and a tag list in the toolbar
- **Asked:** "tagging is still very poor we need a stronger AI … I am getting less than 50% of pics tagged", and "would be good to have a dropdown of tags at top of screen".
- **Measured:** SigLIP 2 Large (approved for a trial) on 300 random library photos.
  - It was no better than the base model: 233 photos with a sure tag against 247, and about 20 of 24 right best guesses against 21.
  - It was three times slower, so it was not adopted.
  - The base model's best guess was usually right but under the 0.02 cut-off.
- **Built:**
  - A photo with no sure tag gets its best guess (two if close), down to 0.002. 296 of the 300 now get a tag, against 247.
  - New tags: Moon, Mosque, Helicopter and Squirrel (110 in all). Tag list version 3, so older tags are redone quickly on the next Tag photos.
  - The toolbar's **Tag** list ("Any tag", then every tag with its count, most used first) filters the library to that tag and the tags below it.
- **Tests:** `a_photo_with_no_sure_tag_gets_its_best_guess`, tag counts and the tag filter in `hierarchical_tags_and_search`, and the mocked UI's tag list.

### 7 Nov 2026: people are tagged, and Tag photos shows it has started
- **Asked:** "when menu is selected, there is no indication of anything happening, there needs to be some feedback...like tagging", and "a simple picture contains a person or face and your AI model is failing maybe we need to change the model with a better one".
- **Found:**
  - No feedback: the menu waited for the work to be queued, which takes seconds on the USB drive.
  - People: the model was fine, but each tag averaged its phrases. On 48 of the library's photos, none of 15 with people got People.
- **Built:**
  - Tag photos closes the menu at once. The status bar shows "Getting ready to tag…" with a spinner, then the progress; a failure stays until dismissed. Find duplicates shows "Working…" in the menu.
  - Tags score their best phrase, with many more phrases for people; Baby, Child, Portrait, Group photo, Selfie, Crowd and Police also give People. 106 tags (Climbing, Cave, Coin, Police added). Vector file format 2.
  - Result: 12 of the 15 people photos get People, and none of the 33 others does.
  - Schema v11: `ai_analysis.tag_list`. Photos tagged with the old list are re-tagged from their stored analysis when Tag photos runs on their dates (quick, no model).
  - `keepsake ai explain <picture>` prints every tag's score for one picture.
- **Tests:**
  - New tests: `photos_tagged_with_an_older_tag_list_are_tagged_again`, `a_tag_scores_its_best_phrase_and_gives_the_tag_it_implies`, `the_list_is_checked`.
  - Mocked UI: "Getting ready to tag…" with slow queueing, the AI-off message in the status bar, and "Working…" for Find duplicates.

### Changed the same day: Find duplicates and Tag photos are separate
- **Asked:** "let us separate finding duplicates from tags, they should be separate functions runs seperatly".
- **Built:**
  - The date menu has **Find duplicates** (RAW photos, `ai.analyze`, no tags; opens Duplicates) and **Tag photos** (every photo, `ai.tag`; progress in the status bar).
  - Tagging an already-analysed photo reuses its stored embedding.
  - Schema v10 adds `ai_analysis.tagged`.
  - `keepsake ai run --tags`.
- **Tests:** `finding_duplicates_and_tagging_are_separate`. The range and worker tests now use Tag photos, and the mocked UI covers both menu items and the status-bar progress.

### Changed the same day: duplicates among RAW photos only
- **Asked:** "Only determine duplicates in RAW format, a picture that as the same name as a raw file with a jpg extension is not a duplicate it is an edited copy of the picture".
- **Built:** only items with a RAW file are compared (`duplicates::Scope::Raw`, `assets.is_raw`). JPEG-only photos, edited copies and videos are never grouped. Tags are unchanged.
- **Test:** `only_raw_photos_are_duplicates_and_an_edited_jpeg_is_not_one`.

### Tests
- **keepsake-core unit tests:** embedding round trip; difference hash (re-encoded copy matches, a different picture does not); label file checks (mismatch refused, CRLF checkout fine); SigLIP probability; grouping (hash and cosine links, burst bar, photos and videos never mixed, "not duplicates", keeper choice, big-day window); preprocessing; download checks (bad hash not kept, cancel leaves nothing).
- **`ai_tests`:**
  - **Without the model:** analyses stored and found by day; unanalysed items queued; AI tags searchable; a removed tag is never given again and is in the XMP; keep turns a tag into a keyword; decisions survive a catalog rebuild and originals are byte-for-byte unchanged; same-day groups, keeper and summary; different days never group.
  - **With the model** (skipped if absent): a re-encoded copy is the same picture and a different one is not; GPU and CPU agree; the full render-service run makes thumbnails, then analyses, then groups the two identical photos.
- **UI:** unit tests for the helpers, plus `e2e/mocked/ai.spec.ts` (pick a keeper, keyboard N, Undo, Hide not kept; AI off → Settings → on and off, delete model; inspector remove and keep).

### Not done
- Faces, semantic search, your own tag words, a sharpness-based keeper suggestion.
- Mirroring the new downloads on `vendor-binaries`.
- macOS was not run (no Mac in this session), and the ARM64 installer was not tried.
- Per-tag thresholds tuned on a labelled sample.

## Show in Explorer / Finder from an item's right-click menu (2026-11-04)

### What was asked
- A right-click menu on a photo or video in the library that opens the folder holding its original in Explorer (Windows) or Finder (macOS), with the file selected; from grid tiles, details rows and the viewer, and from the keyboard (Menu key, Shift+F10).

### What was built
- `keepsake-core::reveal::original_location`: the item's original joined to its volume's current mount point. It answers Online (the absolute path), Offline (the drive's name) or Missing (the drive is there, the file is not). Only reads.
- `keepsake-platform::reveal`: a `FileReveal` trait with `SystemReveal` (Windows `explorer /select,"<path>"`, passed as one raw argument so paths with spaces work; macOS `open -R <path>`) and `FakeReveal` for tests. Explorer's exit code is not checked, since it is 1 even when it works.
- Tauri commands `original_place` (for the menu: online, path, problem, "Explorer"/"Finder") and `show_in_folder`, in `src-tauri/src/reveal.rs`.
- UI: a shared `ContextMenu` (placed at the pointer, first item focused, arrows, Escape/Tab, closes on a click elsewhere, blur or resize) now backs both the sidebar's `FolderMenu` and the new `ItemMenu`. `ItemMenu` has **Show in Explorer/Finder** and the item's **Open in** applications. Grid and details open it on right-click (keeping a selection it lands in, acting on the right-clicked item) or the Menu key / Shift+F10 on the focused item; the viewer on right-click on the picture or the same keys. Focus goes back to the item when it closes. In the viewer, Escape closes the menu but not the viewer, and the status line says "Shown in Explorer".
- No new dependencies.

### Tests
- `reveal_tests` (core): online gives an absolute path under the volume; unplugged (folder gone, volume marked offline) gives Offline with the drive's name, and plugged back gives the same, unchanged file; a deleted file gives Missing; an unknown item is an error.
- `keepsake-platform` unit tests: the command for each OS (the verbatim `\\?\` prefix removed, spaces kept), a missing file is refused, the fake records and leaves the file alone.
- `keepsake-app` unit test: Online is revealed, Offline and Missing are refused with "Drive not connected (Card A)" / the path.
- Mocked Playwright `show-in-folder.spec.ts`: right-click a tile and Show (the `show_in_folder` call); multi-select keeps the selection and acts on the right-clicked item; Shift+F10 and the Menu key, arrows, Escape back to the tile, a click elsewhere; an unplugged item (disabled, "Drive not connected (Archive)"); the details table; the viewer.

### Not done
- Not yet tried by hand on macOS (Finder); CI runs the tests there.

## Open in works for photos on a network drive (2026-11-05)

### What was asked
Choosing Photoshop or Topaz Photo from Open in did nothing.

### What was found
The photos are on a network share, which Windows hands Keepsake as
`\\?\UNC\server\share\…`. `external::command_for` removed only `\\?\`,
so the editor was given `UNC\server\share\…` — not a real path — and could
not find the file. Photos on a local drive were not affected.

### What was built
`external::command_for` now turns `\\?\UNC\srv\x` into `\\srv\x` (and
`\\?\E:\x` into `E:\x`, as before), the same way the rest of the code does.

### Tests
`external::tests::network_share_paths_keep_their_double_backslash`.

### Not done
Not yet tried by hand in the running app; CI not yet run.

---

## Headless thumbnail backfill (2026-11-05)

### What was asked
- A program with no UI that walks every picture in the library and makes the missing thumbnails unattended: 100 items, one commit, next 100; resumable after a crash, a kill or a bad file.

### What was built (ADR-033)
- `keepsake renders thumbnails`, a subcommand rather than a new binary: the CLI already finds the library, settings and tools, handles Ctrl-C and ships with the app.
- `keepsake_core::render::backfill`: walks `assets` by `seq` from a position saved in `library_meta` (`render.backfill.cursor`). Each batch is rendered first (files only), then one short write records the batch's `renditions` rows and the position. Thumbnails only (256 and 1024 px), from a camera JPEG's built-in preview when it has one. Workers from the settings (4 here).
- A failed file, or a decoder panic, is reported (`FAILED <file>: <error>`, one line, and `--failures-log`) and passed. A batch whose media is all offline stops the run without moving past it (`--skip-offline` to move on). `--restart` walks everything again to retry failures; `--max-batches` stops early.
- Refactor: `Cache::store_bytes` and `still::make_stills` write rendition files and return the rows unwritten; `render_stills_of` now records an asset's renditions in one write. `Assets::page_after` / `count_after` for the walk.

### Tests
- `backfill_tests` (9, no tools needed): batches of 100 saved one by one (seen from another connection); a stopped run resumes after the saved batch and no asset is rendered twice; a catalog failure mid-batch keeps the earlier batch and loses only the current one; bad files and a panicking renderer are reported and passed; an all-offline batch stops without moving, then continues when the media is back; `skip_offline`; Ctrl-C saves the finished part; assets added later are picked up.
- `cli_tests::renders_thumbnails_saves_batches_resumes_and_logs_failed_files`: batch size 2, `--max-batches 1`, resume, failures log, JSON Lines.

### Run on the real library
- `E:\Pictures\2026` (129,127 assets, media on `\\MYCLOUD-92LNT0`), with the app open. Run 1 walked to #3,700 (mostly assets that already had thumbnails) and was killed with `Stop-Process -Force`; run 2 printed "Continuing after asset #3700" and made 100 thumbnails per batch (about 130 a minute from the share), was killed at #4,300; a third run continued after #4,300. No file failed in those batches.
- 5 of the first ~37 batch writes took 2–3.6 s ("slow catalog write"), the rest were quick; later batches had none. The writes are 200 rows and one key, so the time is the disk (WAL checkpoint and flush on E:), not the batch size.

### Bugs found and fixed on the way
- FFmpeg errors span several lines; failures are now folded to one line per file.
- With output redirected to a file, the hidden progress bar dropped every line; they now go to stdout.

### Not done
- The backfill does not trim the cache; the app's render service does (the cache was at 19.4 of 21.5 GB, so older previews will be evicted to make room).
- The app's queued `render.stills` jobs are left alone: they find the thumbnails and make only the preview.
- The same hidden-bar problem affects `keepsake renders run` when its output is redirected (not changed here).

## Thumbnails no longer go blank after background fingerprinting (2026-11-06)

### What was reported
- About 50,000 photos showed blank tiles in the grid although their thumbnails were still in the cache.

### What was found
- When the background fingerprint (ADR-029) stored a file's real BLAKE3, its rendition rows moved to the new key but the cache files kept their old names. The grid builds the file name from the new key, found nothing and showed a blank tile; `Cache::find` trusted the row's path, so nothing was made again. On the product owner's library: 100,857 thumbnail rows (50,430 photos) misnamed, 11,919 files still to fingerprint.

### What was built (ADR-034)
- The fingerprint job renames each rendition file to its new content-addressed name (`Cache::move_source`), file first, then row. If one already has the new name, the old copy and its row go; stand-in rows that lost to an existing rendition are removed instead of kept for ever.
- `Cache::repair_names` mends existing libraries in batches of 500 with short transactions: it runs before the render workers start (app start, `keepsake renders run`) and on demand with `keepsake renders repair`. The app reloads the grid when it renamed anything, and an item's tiles when its fingerprint finishes.
- `Cache::find` treats a row whose path is not its computed name as misnamed: it moves the file, or counts it as missing so it is made again.
- New write site recorded in `docs/SAFETY.md`.

### Tests
- `fingerprint_tests`: thumbnails made under the stand-in key are at the grid's computed name after fingerprinting, with the row agreeing and nothing left under the old key; a thumbnail already made under the real key wins and the leftover goes; a crash between row and file is mended by the next `find`; a misnamed row whose file is gone counts as missing; `repair_names` on 1,206 misnamed rows (more than two batches, a missing file, a taken name, a row pointing at another row's file) leaves every row naming its own file, and a second pass does nothing.

### Not done
- Not yet run against the real library (`E:\Pictures\2026`); the first repair there renames about 100,000 files, so the first app start after updating spends that long before thumbnails start.

---

## Faster thumbnails on a network drive (2026-11-02)

### What was asked
- "How can we speed up the thumbnail generation process? With the amount of pics I have it will take multiple days." Then: "Yes, do both."

### What was found
- The app made about 29 thumbnails a minute from the NAS, with 57,000 photos left (about 33 hours). The same files on the local disk: 323 JPEGs or 527 RAWs a minute (`keepsake renders bench`). The network drive was the limit, not the CPU.
- 52,000 background fingerprint jobs were reading whole files (1.4 s for a 48 MB RAW) at the same time. Camera JPEGs were read in full (18.6 MB) for two thumbnails, though they hold a 185 KB preview.

### What was built (ADR-032)
- The fingerprint worker waits while a thumbnail job is ready (it looks again every 5 s), so thumbnails get the drive first.
- Thumbnails alone of a JPEG with a built-in MPF preview of at least 1024 px are made from it (`still::jpeg_builtin_preview`, `mpf_preview_at`): the first 256 KB and the preview are read. Orientation follows the main picture; anything unusual falls back to the whole file. The viewer's preview is still the whole picture.

### Tests
- `render_tests`: a camera-style JPEG (EXIF orientation, MPF index, preview after the picture) gives its preview, turned; no MPF, a small preview or a cut file give none; garbage does not panic. Thumbnails alone come from the preview, and the viewer's preview from the picture. With thumbnail and fingerprint jobs queued, every fingerprint starts after the last thumbnail job.
- Corpus (`corpus_jpeg_built_in_previews_match_the_picture`): 59 of 1,010 JPEGs have a preview; each matches the picture in shape, orientation and content.

### Not done
- Edited JPEGs have no built-in preview and are still read in full. The speed on the NAS after this change has not been measured yet; restart the app and compare.

---

## Report rows open their photos (2026-11-01)

### What was asked
- "The report should have a hyperlink that will take me to the set of photos I clicked on": a year shows all that year's photos on one screen, a camera all of that camera's, and so on.

### What was built
- Each row's name in Tools → Report is a link. It opens the library grid with that row's items and no other filters (words, type, rating and sort are reset). The heading reads **Report › Year 2024** (or Camera …, Lens …, Type …, Drive …), and **Report** goes back to the same breakdown.
- Years, months and days open as a date range; **Unknown** dates as the undated items. Drives open what is on that drive, plugged in or not.
- New search filters so that the grid holds exactly the row's count: `camera_is` and `lens_is` (the exact model, spaces around it ignored; `""` for none) and `file_type` (items with a file of that extension, any case; `""` for a file without one). The existing camera and lens filters match "contains", so `ILCE-7` also found `ILCE-7M4`; the report rows do not use them.
- UI: a `report` section in `uiModel.ts` (its title and filter), an `open` message that clears other filters, `lineQuery` and `lineTitle` in `report.ts`.

### Tests
- `report_tests`: for every row of every breakdown (dates, Unknown, cameras including `ILCE-7` beside `ILCE-7M4`, lenses, file types including a RAW+JPEG pair and a file with no extension, drives including an unplugged one), the row's filter finds exactly the row's item count.
- Vitest: each breakdown's filter and title, February in leap and other years; opening a row resets filters, sort and mode.
- Mocked Playwright `report.spec.ts`: clicking a year, month, camera, lens, type and drive row shows that many items and the heading, and **Report** returns to the same table; a row opens without the filters set before.

### Not done
- The toolbar's camera and lens lists still use the "contains" filter, so picking `ILCE-7` there also shows `ILCE-7M4` photos.

---

## A full thumbnail cache keeps the thumbnails (2026-11-01)

### What was reported
- "I run keepsake and nothing loads", "I see no pics", "I am not seeing the folder structure on the left sidebar".

### What was found
- The 20 GiB cache was full (20,482 MB: 7.5 GB of video proxies, 9.5 GB of previews, 3.4 GB of thumbnails) with 58,000 items still queued. Plain least-recently-used eviction removed the first thumbnails made, those of the newest photos, so the grid had none to show and queued them again.
- Each eviction pass held the catalog 2–7 s on the USB hard disk. Every new catalog connection also wrote a version stamp, which waited behind it: the window took 63 s to start (2.6 s that morning), and the sidebar and grid stayed empty.

### What was built (ADR-031)
- Eviction removes previews and proxies before thumbnails (`renditions().list_lru`). The render service trims to 90% of the limit once over it (`Cache::evict_to`).
- While the cache is above 80% of its limit, background jobs make the two thumbnails only, no preview or proxy (`still::render_stills_of`). On-screen jobs make everything.
- The viewer asks for a missing photo preview at once and looks again every 2 s, as it already did for a video proxy.
- `Library::open_catalog` writes its stamp only when missing or from another version, so opening a connection never waits for a writer.

### Tests
- `render_tests`: eviction takes a preview and a proxy before an older thumbnail, and trims to the target; with a full cache the service makes thumbnails only (no preview, no proxy, jobs done), and putting the items on screen makes the preview and proxy.
- `catalog_tests`: opening a library catalog again does not wait while another connection holds the write lock.
- Mocked Playwright `viewer.spec.ts`: a photo opened without a preview asks for it and then shows it.

### Not done
- A default limit sized from the library or the free space. For a library this size, raise the limit in Settings (for example 100 GB).

---

## Scan again one folder inside an added folder, from a right-click menu (2026-11-01)

### What was asked
- "need the ability to scan again a folder in an imported folder, need a right click menu on the folder than I need to scan again".

### What was built
- Core: `rebuild::rescan_folder(cat, lib, volume, Some(&rel), opts)` and `RebuildOptions::only`. A batched scan walks only that folder of the volume, and its library sidecar mirror. Only files under it can be found gone. Sequences elsewhere on the volume are kept. Ratings and other edits are kept as in any scan again. `None` scans the whole volume. It reports when the drive is not connected or the folder is not there.
- Tauri: `folder_rescan(volume, path)`, sharing the scan job and its events with `folder_add` (`folders::scan`). `FolderDone.scannedAgain` lets the outcome read "Scanned …" rather than "Added …".
- UI: `FolderMenu` opens on right-click of a folder or volume in the sidebar's folder tree, or with the Menu key or Shift+F10. It has **Show** and **Scan again**, with arrow keys, Escape and a click away to close it. Scan again is disabled when the drive is not connected, and shows why when a scan cannot start (another is running). Starting it opens the Folders screen, whose progress heading now says "Scanning a folder…".

### Tests
- `add_folder_tests`: scanning one sub-folder again finds new files and drops gone ones there (and below), keeps a rating, and leaves the rest of the folder alone (a file gone elsewhere stays, a new file elsewhere is not found yet). Scanning the whole volume after that catches up. A missing sub-folder or a disconnected folder is refused and changes nothing.
- Mocked Playwright `folder-tree.spec.ts`: the right-click menu scans the folder (and the whole volume from its root) and shows the outcome; no menu on other entries; the keyboard opens and closes it and focus returns; disabled on an unplugged drive; Show opens the folder; a scan that cannot start says why.

### Not done
- No CLI option for one sub-folder (`keepsake add-folder` scans the whole folder).

---

## Previous and next in the viewer, on the picture's edges (2026-11-01)

### What was asked
- "the viewer should give me the ability to go backwards and forwards when viewing a pic not close it and open the next one".

### What was built
- The viewer already stepped with ← → (and Page Up/Down, Home, End), but its only buttons were two small ‹ › glyphs in the footer corners, easy to miss.
- Now large ‹ › buttons sit on the left and right edges of the picture or video (`.viewer-step`, `viewer-prev` / `viewer-next`). They are brighter on hover and hidden at the first or last item. They step through the view, or through the selection when more than one item is selected, as the arrow keys do. The footer glyphs are gone, and the footer hint reads "← → previous / next".
- At the ends the buttons are `aria-disabled` rather than `disabled`, so keyboard focus stays in the viewer and the arrow keys keep working after a click.
- While zoomed in on a photo, the arrow keys still pan; the edge buttons step.

### Tests
- Mocked Playwright `viewer.spec.ts`: the buttons step forward and back without closing, are unavailable at the ends, and the arrow keys work after a click.

---

## "Database is locked" while a backlog runs (2026-11-01)

### What was reported
- "got this error SQLite error: database is locked". Thumbnail jobs failed with it a minute after start-up and every 13–25 s after. The catalog is on a USB hard disk with a 178 MB write-ahead log, and the queue held about 59,600 fingerprint and 58,200 thumbnail jobs.

### Cause and fix
- Each connection waited 5 s for another one's write, then failed. At start-up and after each folder scan, `render::enqueue_backlog` queues thumbnails and re-queues fingerprints for every item without a full fingerprint, about 83,000 here, 2,000 per write. On that drive one such write held the catalog for longer than 5 s.
- Jobs are now queued 200 per write (`render::ENQUEUE_CHUNK`), and connections wait up to 30 s (`catalog::BUSY_TIMEOUT`).
- Render, proxy and fingerprint workers treat "locked" as no fault of the job. The job is deferred 2 s with no attempt counted, and the worker's own claim or complete is tried again, instead of the error ending the worker.
- `Catalog::write` logs any write that holds the catalog for 2 s or more, with the line it came from (`slow catalog write`), so any other long holder shows in the log.
- Fingerprint jobs got sort keys counting from 0 in each write, so a backlog over one write was not newest first across writes. Keys now count across the whole backlog.

### Tests
- `catalog::error` unit tests: SQLITE_BUSY and SQLITE_LOCKED are busy; other errors are not.
- `fingerprint_tests`: 450 items with no fingerprint are queued over three writes and claimed newest first.

### Not done
- No automated test of a worker meeting a locked catalog (it would wait the full 30 s). Proved by the log on the reporting machine instead.

---

## Older video types are found when adding a folder (2026-11-01)

### What was reported
- "when Z:ideos was scanned it did not pick up all the content in the folder and its subfolders": a NAS `Videos` share with 306 videos gave 33 items (all its `.mp4` and `.avi`).

### Cause and fix
- Only `mp4, mts, m2ts, mov, avi, mkv` were videos; the share is mostly `.mpg` (233), `.vob` (32) and `.mpeg` (8), which were skipped as not media.
- One list, `grouping::VIDEO_EXT`, now used by the grouper, `rebuild::media_kind_for` and import (each had its own copy). Added `mpg, mpeg, vob, m4v, 3gp, wmv, mod, tod`.
- **Scan again** on an added folder picks up the new types (skipped files are not remembered).

### Tests
- `add_folder_tests`: a home video folder (MPEG at the top and in subfolders, `VIDEO_TS` VOBs, MOD/TOD with a MODD sidecar, 3GP, M4V, WMV) gives one video item per clip, and DVD IFO/BUP files are not items.

### Not done
- A DVD's VOBs are one item each, not one per title. Two videos with the same name in one folder (`VTS_01_1.mpg` beside `VTS_01_1.VOB`) are one item, with the second as an extra file.

---

## Start-up no longer freezes while the library opens (2026-11-01)

### What was reported
- "keepsake is hanging when I start it": the first start after the schema v8 upgrade sat with a frozen, blank window for 47 s (log: `window ready ms=47418`; usual 1.2–2 s). The catalog (112,674 items, 209 MB) is on a USB hard drive, and the upgrade rewrites every item row.

### Cause and fix
- The default library was opened inside Tauri's `setup`, on the main thread, so the window could not draw until any catalog upgrade was done.
- Now `open_default_in_background` opens it on its own thread. A `StartGate` in `AppState` makes `app_info` wait until it is done, so the UI's start logic is unchanged and cannot show first-run setup too early. The gate is ended by a drop guard, even if opening panics.
- The UI shows **Opening your library…** until then, and after 3 s adds that the first start after an update can take a minute while the catalog is upgraded.

### Tests
- `state.rs`: the gate returns at once when nothing is opening and holds until the opening finishes.
- Mocked Playwright `opening.spec.ts` (`?opening=<ms>` in the mock): the opening message, the note after 3 s, then the library; a quick open shows no message.

---

## Library report under Tools (2026-11-01)

### What was asked
- "under tools I would like to add a report on the total number of pictures … by date, year, camera type, lens, file type … amount of total storage they take on disk".

### What was built (ADR-030)
- **Tools → Report** (`ReportScreen.tsx`): totals (photos, videos, files, size) and one table at a time by Year, Month, Day, Camera, Lens, File type or Drive, with a total row; Refresh; **Export to CSV…** (save dialog, then `library_report_csv`). Unknown dates, cameras, lenses and extensions are one "Unknown" row, last.
- Core: `tx.report().library()` (`catalog/repo/report.rs`), GROUP BY queries only, no media read. A RAW+JPEG pair is one photo; files and size count every file of an item, one copy each (copies on backup drives share the BLAKE3 key). Unplugged drives count. The Drive table shows every copy per drive. `keepsake_core::report` writes the CSV (UTF-8 with BOM, formulas defused).
- **Schema v8**: `assets.file_count` and `assets.file_bytes`, kept by triggers on `files` and filled by the migration (about 15 s once for 300,000 items). Without them the report joined every file to its asset: 12 s at 300,000; now 1.5 s. File types and drives are a scan of `files` without that join, so they show items without the photo/video split.
- Tauri: `library_report`, `library_report_csv` (`src-tauri/src/report.rs`, thin); bindings `LibraryReport`, `ReportGroup`, `ReportDrive`; capability `dialog:allow-save` added. Mock backend computes the report from the mock items.
- CLI: `keepsake report [--by year|month|day|camera|lens|type|drive] [--csv PATH]`, with `--json`.
- Lens: already stored (`assets.lens_model`, from ExifTool `LensModel`), so nothing new to read.

### Tests
- Rust (`report_tests.rs`, 8 tests): empty library; RAW+JPEG pair is one photo with both files' bytes, and under both types; photos and videos apart by day, month and year, newest first; missing date, camera, lens and extension are Unknown and last; unplugged drives count and a backup copy counts once (drive table: every copy); a not-yet-fingerprinted copy counts until its fingerprint matches, and deletes update the totals; CSV content and BOM; a seeded 5,000-item library adds up in every breakdown. `report.rs` unit tests for sizes and CSV quoting. Scale test: the report at 300,000 items, 1.47 s (limit 2 s). CLI test: two-destination import counts once in totals and fully per drive, CSV written. `safety_audit_tests` lists the new CSV write in `SAFETY.md`.
- UI: vitest `report.test.ts` (labels, items, drives, CSV name); mocked Playwright `report.spec.ts` (totals, every breakdown, Unknown, unplugged drive, export, refresh, empty library); the a11y sweep includes the Report screen. All workspace Rust tests and all 76 mocked browser tests pass on Windows.

### Not done
- Filters on the report (whole library only), charts, lens make; photo/video split for file types and drives.

---

## Full fingerprints in the background for folders added in place (2026-10-31)

### What was wrong
- `2019` on the network drive is 598 GB of RAW. Adding a folder read every byte for its BLAKE3 fingerprint, so at 25-30 MB/s the folder took 5-6 hours to be fully in the library.

### What was built (ADR-029)
- A batched add (app and `keepsake add-folder`) reads only each file's quick hash (first and last MiB, about 27 GB for `2019`, roughly 15 minutes). Files are saved with a stand-in key (`FileHash::Pending`).
- Schema v7: `files.fingerprinted` (existing rows stay fingerprinted). `File::hash` is a `FileHash`: `key()` for the thumbnail cache, `full()` for anything that checks content.
- `fingerprint::JOB_FINGERPRINT` jobs, one per asset, on the job queue; one fingerprint worker in the render service (same pauses as renders). Each checks the file is unchanged (size, date, quick hash), reads it in full, stores the BLAKE3 and moves its thumbnails to the real key. Changed files are reported; a disconnected drive defers the job. Queued by `render::enqueue_backlog` at app start and after every add; `without_jobs` only counts render jobs now.
- Duplicate checks match only real fingerprints. Verify checks unfingerprinted files by size and quick hash (new problem "changed since added") and counts them. Backup copies such a file only if its quick hash still matches, and stores the fingerprint it computed.
- The Folders screen shows "Fingerprinting N files in the background" per folder (refreshed every 3 s while any are left; "to fingerprint when connected" for an unplugged drive). `keepsake verify` and `keepsake add-folder` say so too.

### Tests
- Rust (`fingerprint_tests.rs`, 9 tests): a batched add leaves stand-in keys that are unique and never match content, the job stores the real BLAKE3 for every file and then has nothing to do; an add without batches still reads in full; a file changed after adding (same size, same first and last MiB) is refused and a rescan fixes it; a disconnected drive is deferred; a thumbnail made before the fingerprint moves to the real key; verify by size and quick hash, missing and changed; a backup fingerprints what it copies and a second run finds the copies; a backup refuses a file changed since added; fingerprint jobs do not hide assets from the render backlog. All workspace tests pass.
- Mocked browser (`folders.spec.ts`): after an add the folder shows "Fingerprinting 40 files in the background", and the line goes when done.

---

## Adding a big network folder no longer sits silent before the first save (2026-10-31)

### What was wrong
- Adding `2019` from the network drive (14,268 files, 598 GB of RAW) showed no progress for minutes. Before the first batch was saved, the add listed the folder asking the drive about every file a second time (86 s), read 2,990 Lightroom sidecars one after another (84 s), and matched each sidecar against every file in the folder (52 s in a release build, far longer in the debug app). None of these steps reported progress.

### What was built
- The folder walk uses the details the listing already returned (`DirEntry::metadata`), so a network folder is not asked about each file again: 86 s to 6 s.
- Sidecars are read 8 at a time (`read_sidecars`, standard-library threads, no new dependency): 84 s to 26 s.
- Lightroom `<stem>.xmp` sidecars are matched through an index of files by path without extension, built once: 52 s to under 0.1 s.
- The progress shows "Listing files" and "Reading sidecars" while those run. Debug log lines give each step's time.
- Measured on `2019` with a release build: first save after 33 s instead of 3 min 43 s.

### Still slow by nature
- Every file is read in full to make its BLAKE3 fingerprint. For 598 GB at the 25–30 MB/s the drive gives, that is several hours. Items appear 20 files at a time all along, and a stopped scan carries on.

### Tests
- Rust: `each_lightroom_sidecar_goes_with_its_own_photo` (60 photos with their own Lightroom sidecars and ratings, read in batches, each rating lands on its own photo). `progress_counts_every_file_read` now expects the new step names. All workspace tests pass.

---

## Adding a folder saves as it goes and resumes (2026-10-31)

### What was wrong
- Adding `2010` from the network drive (about 10,600 files) never showed up. The scan read and probed every file, then saved everything in one transaction at the very end. When it did not get there, nothing was kept, and each try began again at the first file. The catalog had no trace of it, so the tree was right not to show it.

### What was built
- `add_folder` with `RebuildOptions::batch_files` (ADR-028). The folder is registered before any file is read. Items are then hashed, probed and saved 20 files at a time, each batch in its own transaction, never splitting an item's files.
- Resume: files saved by an earlier scan with the same size, modification time and sidecar are not read again, so adding the folder again carries on where it stopped. Removed files are dropped at the end. Sequences are found once across the whole folder (`ProbeReport::frames`).
- The app sends `folder://saved` on registration and after every batch. The sidebar, tree and Folders screen refresh on each. The grid re-opens at most every 3 s, and waits while something is selected or the viewer is open. The Folders screen shows "N items in the library so far", and a stopped scan says what was kept.
- `keepsake add-folder` uses the same batches and says how to carry on when stopped. `rebuild-catalog` still reads everything and saves once.

### Tests
- Rust (`add_folder_batch_tests.rs`): saves at 0, 20, 40, 50 items, registered before the first save, progress counts every file; stopping keeps the saved batches and the next scan resumes them without reading; scanning again reads only changed files, drops removed ones, adds new ones; stopping before any save still lists the folder. Existing add-folder, rebuild and auto-import tests still pass.
- Mocked browser (`folders.spec.ts`): a folder is listed in the Folders screen and the sidebar before the scan ends, with its count growing; after a failure the 20 saved items stay, and adding it again finishes at 38.

---

## Information panel in the viewer (2026-10-30)

### What was built
- An Info button at the top right of the viewer, and the I key, show or hide a panel on the right (`ViewerInfo.tsx`). It lists the key facts first (date and time, camera, lens, exposure, ISO, focal length, video duration and frame rate, dimensions, file size, location), then every ExifTool tag, grouped, with a filter and Copy.
- No backend work: the facts come from the catalog's details and the existing `metadata_all` command. The inspector's tag list was split out of `AllMetadata.tsx` as `MetadataTags`, and the read as `useFileMetadata` (`fileMetadata.ts`), so both places share them.
- The panel follows the item shown, and the viewer's JPEG | RAW choice for pairs. Videos show duration and frame rate instead of exposure. On an unplugged drive it shows the catalog's facts and a note, and reads nothing.
- The viewer's body is a two-column grid; the photo stage is measured (ResizeObserver), so Fit, zoom and pan use the narrower area. Open or closed is remembered in `localStorage` (`keepsake.viewer.info`, `viewerInfo.ts`).
- The mock's tags gained a focal length and a Composite image size (the inspector's metadata test now counts 11 tags).

### Tests
- Mocked browser (`viewer.spec.ts`): toggled with the button and I, remembered after a reload (open and closed), follows the item with the arrows, the filter's keys stay in the filter; Fit fits the smaller stage beside the panel and zoom stays centred; JPEG | RAW switches the tags read, a video shows its duration and no exposure, an unplugged item shows the note and reads nothing.
- Real app (`tools.spec.ts`, Windows): a dated JPEG shows its real date and time, 1280 × 800 and ExifTool's File tags, and fits beside the panel; a real clip shows its duration and dimensions.

---

## Calendar: only months and days with pictures (2026-10-30)

### What was built
- The calendar's months level lists only the months that have items, and the days level only the days, in date order. Empty months and days are no longer drawn as greyed-out cells.
- The days level drops the weekday headings and blank padding (they only lined up a full month). Each day reads its weekday and number in the user's language ("Sat 14"), the same label as the sidebar tree (`dayLabel`).
- The backend already returned only non-empty buckets; this is a UI change (`CalendarView.tsx`, `index.css`).

### Tests
- Mocked browser: `library.spec.ts` "calendar shows only the months and days that have pictures" (a 40-item library: fewer than 12 months and 28 days, each with at least one item, in order, none disabled, no weekday headings, weekday in the label). Existing calendar, keyboard and accessibility tests still pass.
- Real app: `app.spec.ts` library test (calendar drill-down) still passes.

---

## Faster viewer zoom, labelled thumbnail sizes (2026-10-30)

### What was built
- **Full size in the background:** 500 ms after a photo opens (drive online), the viewer asks for its full size, so Z, the slider and the wheel are quick. No "Loading full size…" note for this unasked work; the note shows only when zoom is waiting for it. The picture is decoded off the main thread (`Image.decode()`) before it replaces the preview.
- **Upright JPEGs are copied:** `render::full` copies a JPEG with no EXIF orientation (or "upright") into the cache instead of decoding and re-encoding it (`still::is_upright_jpeg`, headers only). Turned JPEGs, PNG, TIFF, HEIF and RAW are unchanged. Originals are only read.
- **Transform-based zoom:** the picture is placed and scaled with a CSS transform from a view of (zoom, picture point at the window's centre), instead of a scrolled, resized `<img>`. Wheel steps are merged to one per frame; the point under the pointer stays put; the picture is centred while smaller than the window and never leaves a gap when larger. The view survives the preview → full-size swap.
- **Thumbnail sizes:** the toolbar switch is labelled "Thumbnails" and its buttons read Small, Medium and Large.

### Tests
- Rust: `still::upright_jpegs_are_told_apart`; `full_size_is_the_whole_picture_upright_and_made_once` now checks that the upright JPEG is a byte-for-byte copy and the turned one is redrawn.
- Mocked browser: `viewer.spec.ts`: the full size arrives by itself at Fit with no note, and zooming then does not fetch again; an offline item is not fetched; panning and wheel zoom measured from the picture's position. `thumb-size.spec.ts`: the labelled group and button names.
- Real app: new `zoom-perf.spec.ts` (24 MP JPEG: full size ready in 0.86 s, slider step 90th percentile 34 ms; limits 3 s and 50 ms, doubled in debug); `tools.spec.ts` viewer test still passes.

---

## Thumbnail sizes and the viewer's zoom slider (2026-10-30)

### What was built
- **Grid:**
  - Small (120 px), Medium (176 px) and Large (280 px) tiles. A switch in the toolbar (Grid view only), or + and − in the grid. Remembered on this computer (`localStorage` key `keepsake.thumbSize`).
  - Large tiles, and tiles a high-DPI screen draws with more than 300 pixels, use the 1024 px thumbnail (`Row.thumbLarge`), falling back to the 256 px one until it is made.
  - The focused item stays in view when the size changes.
- **Viewer (photos):**
  - A zoom bar under the picture: Fit, −, a slider from Fit to 400% (a log scale, so each part of it feels the same), +, 100%, and the level ("Fit (23%)", "152%").
  - + and − step by 25%; the wheel zooms around the pointer; Z and a click still switch between Fit and 100%.
  - Zoom keeps the point under the pointer (or the centre) in place. The picture is centred while smaller than the window, and never cut off at the top or left when larger.
  - Once the full size is made it is also shown at Fit (sharper on large screens). With the drive unplugged, the preview is zoomed.
  - Arrow keys on a slider (zoom or video position) move the slider, not to another item.

### Tests
- Mocked browser: `thumb-size.spec.ts` (switch, sizes, 1024 px thumbnail for Large, remembered after a reload, + and −, focused item kept in view, only in Grid view); `viewer.spec.ts` (slider to 400%, − and + steps, 100% is one picture pixel per screen pixel, Fit fits, slider middle, arrows on the slider, wheel zoom around the middle and back to Fit).
- Real app: Large loads the 1024 px thumbnail from the cache and Medium the 256 px one; the existing viewer test (Z to 100% on a real JPEG) still passes.

---

## Every card imports by itself (2026-10-30)

### What was built
- **Core:**
  - The `{month}` template token, and `YEAR_MONTH_DAY_TEMPLATE` (`2026/October/2026-10-30/…`).
  - `settings::ImportSettings` (`[import] auto, destination, template`).
  - `destination_volume` reuses the library's volume for a folder already in it, keeping its name and read-only flag. It refuses a destination inside or around one.
- **App:**
  - When a card with new items arrives and the setting is on, the import window opens with `auto=1`. If it is already open, it gets `import://auto`.
  - Settings carry `import` (`ImportPrefs`), and saving checks a full destination path and a valid layout.
- **UI:**
  - Settings → **When a card is inserted**: ask, or copy automatically; where to; the folder layout (Year › Month › Day, Year › Day, or custom) with an example ("A photo taken today goes to E:\Pictures\2026\October\2026-10-30\A7400123.ARW").
  - In automatic mode the import window shows where items are going and starts by itself. "Nothing new" and failed checks are explained.
  - After a good import (or nothing new) it says "Copied N items to …" and closes itself in 5 s; **Keep open** stops that. After an error, a failed file or Stop, it stays open.
- ADR-027.

### Tests
- `auto_import_tests.rs` (real ExifTool and FFmpeg):
  - two dated photos land in `2026/October/2026-10-30` and `2025/December/2025-12-31` of a folder added in place (folders made);
  - no sidecar next to them, and what was there is untouched;
  - the same volume, tree and counts;
  - the card again → already imported;
  - a destination inside an added folder is refused.
- `template.rs::year_month_name_day_template`, `settings.rs::import_settings_default_off_and_round_trip`, and `prefs.rs::automatic_import_needs_a_full_destination_and_a_valid_layout`.
- `importLayouts.test.ts`.
- `auto-import.spec.ts`: on → starts by itself with only the new items; off → waits; a missing drive → stops with the reason; the Settings section.

---
## The sidebar tree by folder (2026-10-29)

### What was built
- **Core:**
  - `SearchQuery.folder` narrows to a folder of `volume` and everything below it. It matches `rel_path` in the range `folder/` to `folder0`, so `2025` never matches `2025-old`.
  - `Browse::folders(volume, parent, q)` lists a folder's sub-folders A–Z. Each has the count of matching originals in it and below, and whether it has sub-folders. Files directly in `parent` are in no sub-folder. Filters apply; empty folders drop out.
- **App:** `folder_tree(volume, parent, query)`; `Query.folder` (optional in TypeScript).
- **UI:**
  - A **By date / By folder** switch under Library, remembered in the browser storage.
  - `useFolderTree` loads a folder's sub-folders on first expand, and again when filters or the library change.
  - The roots are the volumes, with their connected dot. The Volumes list is hidden in this mode.
  - A folder is a new section kind (`folder`: volume + path). Its heading reads "Pictures › 2025 › May".
  - Both trees share the keys (→ opens or goes in, ← closes or goes up) and the twisty.
  - Pressed segmented buttons are now highlighted too (`aria-pressed`). That fixes the JPEG/RAW switch in All metadata.

### Tests
- `folder_tree_tests.rs`: counts below, nesting, filters, files at the top level, a trailing slash, the folder filter and its boundaries, no volume → error.
- `uiModel.test.ts`.
- `folder-tree.spec.ts`: switch, roots, open a year and a month, heading, count, query, filters, kept after reload, keyboard.
- The axe check covers the folder tree.

### Not done
- The tree is not revealed to a folder opened from elsewhere.
- Not measured at 300,000 items: a level scans the volume's originals' paths once.

---
## All metadata in the inspector (2026-10-29)

### What was built
- **Core:** `ExifTool::read_all(path)` runs `exiftool -j -G1 -a` and returns every tag in groups (`probe::exiftool::MetaGroup`). Groups are ordered main EXIF (IFD0, ExifIFD), GPS, maker notes (Sony…), computed values, XMP, IPTC, then the file's inner structure (IFD1, SubIFD, Sony's SR2…), then File and System. Tags are A–Z within a group. ExifTool's own version is left out. The file is only read.
- **App:** `metadata_all(id, member)` reads the file "Open in" would hand over (the JPEG of a pair, or the RAW when asked), with the app's one ExifTool process, on a blocking worker.
- **UI:** an **All metadata** section at the foot of the inspector.
  - It is collapsible, remembers whether it was open, and reads only while open.
  - Groups get names for people ("Exposure (EXIF)", "Sony maker notes"), and tag names are split into words ("Exposure Time").
  - It has a filter (name or value), Copy (all tags as text), and a JPEG/RAW switch for pairs.
  - An unplugged drive gets a note instead.
- Checked on a real ARW from the user's library: 323 tags, 0.34 s with a cold ExifTool.

### Tests
- `exiftool.rs::meta_tests` (group order, sorting, values, bad output).
- `probe_tests.rs::every_tag_of_a_photo_is_read_without_changing_it` (real ExifTool; the file's bytes are unchanged).
- `metaNames.test.ts`.
- `metadata.spec.ts`: grouped, filter, Copy, stays open, RAW switch, offline.
- The axe check now includes the open section.

---
## Calendar tree in the sidebar (2026-10-29)

### What was built
- **`useCalendarTree`** (`app/ui/src/useCalendarTree.ts`) loads the calendar's levels (years; a year's months; a month's days) with the existing `calendar` command, when each is first opened. It reloads when the filters or the library change, and drops answers for an older query.
- **Sidebar.** "Calendar" is a tree:
  - years (and "No date"), months and days, with counts;
  - a node opens its level in the main area and opens in the tree;
  - the ▸/▾ arrow only opens or closes;
  - the tree opens to the calendar view's position, and the current node is marked;
  - keyboard: ↑/↓ as before, → opens or goes to the first child, ← closes or goes to the parent;
  - sidebar buttons take the roving focus when focused (Tab, a click), not only through the arrows.
- No backend change.

### Tests
- `calendar-tree.spec.ts`: years, months and days; a day's grid and count; the arrow alone; following the calendar view; keyboard; No date.
- `keyboard.spec.ts`: the backup flow now arrows past the years.
- The axe check covers the tree.

---

## Open in: several applications and a menu (2026-10-29)

### Why
The user wants to open photos in Photoshop or Topaz Photo. Open in allowed one application per file type. ADR-026.

### What was built
- **Core:** `settings::OpenApps`: one application or a list per type (first = default); `OpenSettings::apps_for`. Old `config.toml` files load unchanged.
- **App:**
  - `open_choices` lists an item's applications, then the system default.
  - `open_external` takes the one chosen, refusing any program not set for the type.
  - Settings rows allow repeats, and a row can name several types (`arw, jpg, dng`).
- **UI:**
  - `OpenInMenu` (a menu button) in the inspector and the viewer. The default is marked Ctrl+O; Ctrl+O still opens it directly.
  - Escape closes the menu, not the viewer.

### Tests
- `settings.rs`: lists, blanks and repeats, plain string kept.
- `prefs.rs`: rows grouped in order, comma-separated types.
- `viewer.rs`: choices, and only configured apps can be picked.
- `open-in.spec.ts`: menu, keyboard, Ctrl+O, Escape in the viewer.
- The menu is in the axe check.

---

## Add a folder in place (2026-10-28)

### Why
A first-time user created a library inside `E:\Pictures\2025` (about 10,000 files, 246 GB, sorted by month, with Lightroom `.xmp` files) and saw nothing. A library filled only through a card import, which copies to another drive, and the app had no way to add a folder. ADR-025.

### What was built
- **Core: `rebuild::add_folder`.** Catalogues a folder where it is, as a read-only volume, so nothing is written into it (not even the writability probe). It reads Lightroom, digiKam and Keepsake sidecars, probes dates, camera and lens, and groups files as for a card.
  - A folder that overlaps one already in the library is refused, and so is one inside the library folder. The same folder again scans it again under the same volume.
  - It reports progress, can be stopped, and changes nothing unless it finishes.
- **Keepsake's own files are left out of every scan.** A library's `catalog.db`, `sidecars/`, `recipes/` and so on (`library::LIBRARY_ENTRIES`), wherever such a library sits. In the cache folder, only Keepsake's own sub-folders (`thumbnail`, `preview`, `proxy`, …): photos in a folder that is also the cache folder are still added. Found when a user's cache was set to `E:\Pictures\2026`: the first version skipped that whole folder.
- **`RebuildOptions`**: prober, cache folders, a stop flag and progress (`Listed`, `File`, `Phase`). `rebuild_catalog_with` and `rebuild_library` keep their signatures.
- **App.**
  - `folder_add` runs as the maintenance job (one of backup, verify or folder scan at a time). It sends `maint://progress` (kind `folder`), then `folder://done`, and queues thumbnails.
  - A **Folders** screen (Tools): add with Browse… or by typing, progress and Stop, the outcome with "Show them", and every folder or drive in the library with "Scan again".
  - The empty library offers "Add a folder…".
  - The grid and sidebar refresh when a scan finishes.
- **CLI: `keepsake add-folder <folder> [--no-probe]`**, with a progress bar and Ctrl-C.

### Tests
- `add_folder_tests.rs` (8 tests):
  - the folder is never written, including when write-locked at the OS level;
  - Lightroom ratings are read;
  - a library and cache inside the folder are left out, and stay left out on a rescan;
  - photos in a folder that is also the cache folder are added, its thumbnails are not;
  - a rescan finds new and removed files;
  - overlapping folders are refused;
  - a stopped scan leaves the library unchanged;
  - progress counts.
- `cli_tests.rs::add_folder_catalogues_in_place_and_writes_nothing_into_the_folder`.
- `folders.spec.ts` (empty library → add → sidebar, Scan again, Show them; a missing folder; keyboard only), and the Folders screen in the axe check (both themes).

### Not done
- Added folders are not watched for changes ("Scan again" is manual), and a folder cannot be removed from the library yet.
- A rescan hashes every file again.
- No real-app (WebView2) test of the Folders screen. The mocked UI tests and the core and CLI tests cover it.

---

## Prompt 12 — Hardening and release 0.1.0 (2026-10-26)

### What was built

**The installed app works** (found before planning)
- An installed copy looked for its tools only in a `vendor/` folder beside the source, so it found none: no metadata, thumbnails, proxies or full-size pictures.
- The installer now lays its resources out like `vendor/` (`tauri.windows.conf.json`), and the app registers that folder with core at start-up.
- `keepsake-app --self-check <file>` finds and runs every tool. The release smoke test runs it on the installed app, and also runs each installed tool.
- LibRaw and the FFmpeg licence are bundled.
- The release jobs use the setup script (`-Arch ARM64` for the cross build) instead of their own copies of the download code.
- The release is created as a **draft**.
- The LibRaw check looked for "libraw" in the program's *path*, so it could never fail. It now checks the program's own banner.

**Scale: 300,000 items** (`docs/PERFORMANCE.md`)
- A core scale test (`scale_tests.rs`, ignored by default, run in release; CI runs it with doubled limits) and a real-app test (`perf.spec.ts`).
- The seeder adds keywords and comments, so text search is realistic.
- Fixed:

  | Problem | Before | After |
  |---|---:|---:|
  | Sidebar per-volume count (partial index, schema v6) | 1.9 s | 31 ms |
  | Calendar with a word filter (counts and covers in one pass, not one search per cell) | 1.8 s | 63 ms |

- Also fixed:
  - the camera and lens lists were fetched with every new view (200 ms), which held up the next search;
  - all reads shared one connection behind a lock, so opening a 300,000-item view held up the calendar. Reads now use a small connection pool;
  - the years calendar uses indexes (170 ms → 65 ms); browsing word filters are `seq IN (matches)`;
  - the typing pause is now 80 ms (was 250), and a new view opens at once (was after 120 ms).
- In the release app at 300,000: start-up 0.98 s, search 109–233 ms from the last keystroke, calendar 93–137 ms, scrolling with no dropped frames (details in PERFORMANCE.md).

**Data safety** (`docs/SAFETY.md`)
- Every code path that writes to disk, with what, where and its test: 58 functions.
- `safety_audit_tests.rs` scans every crate's code and fails on a write that is not listed, or on a named test that does not exist.
- `source_safety_tests.rs` locks a card and a read-only library volume at the OS level (deny ACL / `chmod a-w`) and runs every path that reads them. Afterwards every file is byte-for-byte unchanged.
- New tests for recipes, a backup's stale temporaries, the corpus CLI and `--self-check`.

**Logs and crash reports, local only**
- One log file per run in the OS log folder (the newest 10, 10 MB cap).
- Panics in the app or the CLI write `crash-….txt` with a backtrace. The app shows a one-time notice at the next start.
- UI errors are logged; a render failure shows an error screen with Reload and Copy diagnostic report.
- Settings → **Copy diagnostic report** (version, OS, tools, library counts, settings, last crash, last 200 log lines; the home folder shown as `~`) and **Open log folder**.
- No telemetry; nothing is sent.

**Accessibility**
- Roving focus in the grid and details: the focused item has keyboard focus and a spoken description ("DSC01234.ARW, RAW photo, 2024-06-15 14:02, 4 stars, Red label").
- Dialogs trap Tab and return focus when they close.
- Contrast fixes in both themes:
  - the accent and warning colours, with separate fill colours for white text;
  - grey text on selected rows.
- Table structure fixed.
- Bugs found by the keyboard tests:
  - one Enter in the calendar opened two levels;
  - focus was lost when moving between calendar levels and after End in a large grid.
- Tests: `keyboard.spec.ts` (every MVP flow without a mouse) and `a11y.spec.ts` (axe, WCAG 2.1 AA, every screen, light and dark).

**Release 0.1.0**
- `docs/RELEASE_NOTES.md` is used as the release body.
- ADR-024 records the decisions and the new test-only dependency `@axe-core/playwright` 4.13.0 (MPL-2.0).

### Found and not fixed
- Re-importing to new drives a card whose photos are byte-for-byte identical under different names reports "not safe to format" (a duplicate-file check while cataloguing). Keepsake errs on the safe side and no data is at risk. Real cameras do not write identical files under different names.

### Not done / next
- macOS release: it needs a mirrored LGPL FFmpeg for macOS (ADR-005).
- Code signing: there is no certificate yet.

---

## Prompt 11 — Viewer, time shift, Open in, Backup and Settings (2026-10-25)

### What was built

**Viewer** (Enter or double-click; Esc closes)
- Photos fit the window from the preview. Z, a click or the mouse wheel zooms to **100%** from a full-size picture made on demand: JPEG/PNG/TIFF decoded in-process, HEIF by FFmpeg, **RAW by LibRaw** (`dcraw_emu` sidecar, ADR-023). Drag or arrows pan.
- **RAW + JPEG pairs** are one item with a JPEG | RAW toggle (R).
- **Video** plays the proxy, with a scrub bar, Space play/pause, `,`/`.` one frame back/forward, J/L one second, and the **timecode** of the frame on screen (start timecode from ffprobe plus position, drop-frame aware).
- Arrows move through the selection when several items are selected, otherwise through the whole view. Rating (0–5) and label (6–9) keys, F full screen, Ctrl+O Open in.
- Focus returns to the grid on close.

**Batch time shift** (Ctrl+T, or "Shift time…" in the inspector)
- Pick a reference photo from the selection (the focused one by default), enter the time it really was, and see the offset and the first 10 items before → after, with the total and how many have no date.
- Apply writes the catalog and the XMP sidecars only, in the background for large selections.

**Open in** (Ctrl+O): the system default, or the program set per file type in Settings (`[open.apps]` in `config.toml`). No new dependency.

**Backup screen** (sidebar → Backup)
- Choose a folder or drive and run an incremental, verified backup with progress and Stop.
- Each destination shows its last backup and **last verification** date, with Back up now and Verify now.
- A history of every backup and verify, kept in `<library>/history.json` (survives a catalog rebuild; copied into backups). The CLI's `backup` and `verify` record there too.

**Settings screen** (sidebar → Settings, or Ctrl+,)
- Library: open another or create a new one.
- Cache folder (default or chosen), with **Remove old files** after a move; size limit; image and video workers; pause on battery.
- Open in applications per type.
- Import presets: create, edit, delete.
- Saved to `config.toml`; rendering restarts with the new values.

**Core**
- `render::full`: `full_image`, `members` and `video_info`; `Variant::Full`/`FullRaw`; `RenderTools.dcraw`; `Source.raw`.
- `select::shift_for` (whole seconds), `history`, `external`, `OpenSettings`, `Cache::remove_files`.

**App commands:** `full_image`, `asset_members`, `video_info`, `open_external`, `time_shift_preview`, `time_shift_apply`, `backup_overview`, `backup_run`, `verify_run`, `maint_cancel`, `settings_get`, `settings_set`, `cache_remove_old`, `preset_delete`. Events: `maint://progress`, `maint://done`.

**Setup:** the setup scripts download LibRaw 0.22.2 (mirrored, SHA-256 checked) into `vendor/libraw`.

**Tests**
- Core:
  - full-size pictures (sizes, orientation, made once, originals untouched);
  - RAW pairs and the toggle;
  - `video_info` with a 29.97 drop-frame timecode;
  - `shift_for`, including sub-second times;
  - history, Open in commands, settings;
  - removing an old cache;
  - a corpus test decoding a real ARW at full size with LibRaw.
- CLI: backup and verify are recorded in the history and the history is in the backup.
- UI unit (14): drop-frame timecode, frame at a time, offset text, viewer navigation.
- Playwright **mocked** (23, 9 new): viewer navigation through the view and the selection, 100% zoom and pan, the JPEG | RAW toggle, video frame stepping and timecode (a 26 KB synthetic WebM), rating and Open in from the viewer, time shift, backup and verify with history, settings and presets.
- Playwright **real app**, Windows (8, 4 new):
  - a real JPEG at 100% and frame stepping on a real proxy;
  - time shift checked in the XMP files, with the originals byte-for-byte unchanged;
  - a real backup and verify, with `history.json`;
  - Open in, through a test program that records what it was given;
  - settings surviving a restart.

### Bug found and fixed
- A capture time with fractions of a second made the time-shift offset one second off. The offset now compares whole seconds, as times are shown.

### Not done / next
- The viewer has no slideshow, compare view or rotation.
- The HEIF full-size path has no automated test: FFmpeg cannot write HEIF files to make one, and the corpus has none.
- Windows ARM64 runs LibRaw's x64 build under emulation.
- On macOS the UI is tested only against the mocked backend.

---

## Prompt 10 — The main app UI (2026-10-25)

### What was built

**The app** (`app/ui`): a sidebar (Library, Calendar, Events, Volumes, Imports), a main area, an inspector and a status bar. Light and dark themes follow the OS, and everything works from the keyboard.
- **Calendar:** years, then months, then days, with counts and cover thumbnails. A day opens its grid; Backspace goes up a level.
- **Grid:** virtualized, smooth at 300,000 items.
  - Multi-select is stored as index ranges, so select-all is instant.
  - Mouse: Shift/Ctrl-click. Keyboard: arrows, PgUp/PgDn, Home/End.
  - Ratings, labels, video durations, RAW and **offline** badges; offline items keep their cached thumbnails.
- **Details:** a virtualized table with sortable columns (name, date, camera, lens, type, size, duration, rating).
- **Inspector:** metadata, rating (keys 1–5), colour label (keys 6–9), comment and keywords, written to XMP through core. Rating, label and keywords apply to the selection; large selections run in the background with progress.
- **Search bar:** words, date range, camera, lens, type (photo/RAW/video), minimum rating.
- **Import window:** opened by the device watcher when a Sony card is inserted.
  - New items grouped by day, one tile per asset, with live thumbnails made from the card (read only).
  - Select all, none or new only; presets (and save as preset); destination and template; a second-destination toggle.
  - A pre-check: space, the same-disk rule, an example name.
  - Progress with Stop, and the SAFE TO FORMAT result.
- **First run:** create or open a library, with a native folder picker.

**Typed bridge** (ADR-022):
- `src-tauri/src/api.rs` defines every command and event type; `ts-rs` generates `app/ui/src/bindings/`.
- Commands: library, views, calendar, sidebar, details, edits, renders, import. Events: `render://thumbs`, `device://card`, `edit://progress`, `import://progress`, `import://done`.
- The asset protocol may load only the rendition cache.

**Core**
- `Browse` repository: count, `ordered_ids` (view snapshots), `rows`, `ids_range`, `index_of`, calendar buckets with covers, facets, per-volume/event/import counts.
- `SearchQuery`: lens, minimum rating, RAW, label, event, volume, import, undated.
- Catalog schema v5: name, size and RAW copied onto assets by triggers, plus sort and filter indexes.
- `ingest::scan_card`, `check_destinations_for`, `example_name`; `render::card` (card thumbnails).
- `seed` (hidden `keepsake dev seed`).
- Faster inserts: cached statements in the text index and the inserts.
- The backlog is queued in chunks of 2,000.
- Cache stats are two indexed queries.

**Performance at 300,000 items** (release core):

| Operation | Time |
|---|---|
| Count | 8 ms |
| Open a view | 0.16–0.27 s |
| Any page | 4–6 ms |
| Years calendar | 0.19 s |
| Seed | about 70 s |

In the debug app's UI test, End reaches the last tile with its thumbnail in about 0.2 s.

**Tests**
- Core: `browse_tests` (10, plus 2 timing probes ignored), and a card-thumbnail render test.
- UI unit tests (Vitest, 8): selection ranges, keyboard map, formatting.
- Playwright **mocked** (14): first run, 300,000-item virtualization, multi-select and rating, keyboard rating and label, comment and keywords, calendar drill-down, search filters, details sort, offline badges, sidebar and view keys, themes, and the import window (grouping, select all/none, presets, progress, SAFE TO FORMAT, one destination, same disk).
- Playwright **real app**, Windows (4): first run; the library with real thumbnails, keyboard rating checked **in the XMP file**, filters, details sort, calendar and offline; card insert → import window → SAFE TO FORMAT; 300,000 items.

**CI.** Windows runs the unit, mocked and real-app suites and checks that the bindings are up to date. macOS runs the unit and mocked suites.

### Also changed
- Dev builds optimise dependencies (SQLite, image, BLAKE3).
- The spike page was removed (its results are in `docs/spikes/playback.md`).

### Not done / next
- No viewer or player yet: Enter opens the inspector.
- Events cannot be created from the UI yet.
- On macOS the UI is tested only against the mocked backend.

---

## Prompt 9 — Thumbnails, previews and proxies (2026-10-24)

### What was built

**Job queue** (`keepsake_core::jobs`, catalog schema v4 `jobs` table)
- Persistent and generic over `kind`.
- Order: visible on screen, then recent import, then backlog; within a class, cheaper kinds first, then newest capture.
- Retries with backoff (30 s, then 60 s), then failed. Offline media is deferred without counting an attempt.
- Running jobs are recovered after a restart.
- Workers pause on battery and while an ingest runs: ingest keeps a heartbeat in the catalog, which works across processes.

**Renditions** (`keepsake_core::render`, ADR-021)
- Thumbnails at 256 and 1024 px and a 2560 px preview, made from one decode, never enlarged, orientation baked in, JPEG q82.
- JPEG/PNG/TIFF decode in-process (`image`, `fast_image_resize`).
- ARW/DNG use the largest embedded JPEG, found with ExifTool offsets.
- HEIF and video poster frames (10 % in) come from the FFmpeg sidecar.
- 720p H.264 proxies use the spike settings, plus an explicit one-second GOP (checked by tests), yadif for interlaced sources, and AVCHD segments joined. Encoder order: NVENC → QSV → AMF → Media Foundation → OpenH264 (VideoToolbox on macOS).
- The camera's SUB proxy is copied into the cache when it is H.264; an HEVC SUB proxy is re-encoded.

**Cache**
- Content-addressed: `<kind>/<aa>/<source BLAKE3>-<recipe hash>`.
- Configurable folder and size limit (`config.toml [render]`, now shared by the CLI and the app via `keepsake_core::settings`).
- LRU eviction that never removes renditions of offline media.

**Integration**
- `ingest` queues what it catalogues as recent imports.
- `keepsake-platform::power`: on battery or not (Windows and macOS).
- CLI: `keepsake renders status | run | enqueue | show | retry | evict | bench`.
- Tauri: `render_status`, `render_set_visible`, `render_lookup`, `render_start`, `render_stop`, plus `render://progress` events.

**Benchmarks**: `docs/PERFORMANCE.md`. On a Ryzen 7 7735HS with 4 workers:

| Type | Items/min |
|---|---:|
| JPEG | 700 |
| ARW | 1,194 |
| PNG/TIFF | 672 |
| Video posters | 295 |

Proxies run at 9.0× real time with AMF, 8.6× with `h264_mf` and 4.0× with OpenH264.

**Tests**
- 18 render tests, all passing, covering:
  - queue order, visibility, backoff, deferral, restart;
  - the ingest heartbeat;
  - cache keys, and eviction that keeps offline renditions;
  - stills from JPEG/PNG/16-bit TIFF, including EXIF rotation;
  - RAW + JPEG pairs;
  - video posters, including rotated ones;
  - proxies from H.264, HEVC and small sources: 720p H.264 + AAC, GOP ≤ 1 s, with the detected encoder and with OpenH264;
  - an H.264 SUB proxy copied byte for byte, and an HEVC one re-encoded;
  - AVCHD segment joins;
  - the service end to end: pauses, cancel, offline, re-render after deletion;
  - ingest queuing;
  - originals unchanged byte for byte.
- One corpus test (`#[ignore]`) on real ARW, JPEG and AVCHD M2TS (AC-3 is transcoded to AAC).
- 3 CLI tests for `renders`.

### Also changed
- Minimum Rust raised to 1.90. The old 1.77 was already untrue, because of `uuid` and Tauri. Newer clippy suggestions were applied to older code.
- ADR-004 updated: the proxy is 720p (proven in the spike), and camera proxies are used only if they are H.264, copied into the cache.

### Not done / next
- Sony ARW embedded previews are 1616 px. A full 2560 px preview needs LibRaw (in the stack, not added yet).
- HEIF is untested on real files; please add a few `.HIF` files to the corpus.
- macOS benchmarks need the Mac. macOS video renders need an LGPL FFmpeg for macOS (ADR-005).
- No UI yet. The grid will call `render_set_visible` and `render_lookup`.

---

## Prompt 8 — Device detection (2026-10-24)

### What was built

**`keepsake-platform`** (hand-written OS bindings, no new dependencies; ADR-020)
- `DeviceEvents` trait: `Arrived { mount, identity }` and `Removed { mount }`. Volumes already mounted at start arrive first.
- Windows backend:
  - `CM_Register_Notification` on the volume interface class wakes a scanner thread;
  - the thread lists drive letters, with identity from `GetVolumeInformationW` (serial, file system, label), the volume GUID, capacity, and `IOCTL_STORAGE_QUERY_PROPERTY` (model, serial, bus).
- macOS backend:
  - DiskArbitration callbacks on the scanner's run loop;
  - the thread lists `/Volumes`, with identity from the disk description.
  - Type-checked on Windows; compiled and tested only by the new macOS CI job.
- Both backends list again every 0.5 s for 6 s after a notification, and every 3 s otherwise. This catches card swaps and missed notifications.
- `FakeDevices`: scripted events, also from a JSON Lines file.

**`keepsake-core`**
- `devices`: the event and identity types. A card's key is its file-system type, serial and capacity.
- `cards`:
  - Sony layout recognition (`PRIVATE/M4ROOT`, `PRIVATE/AVCHD`, `MP_ROOT`, `DCIM/nnnMSDCF`);
  - card records in `<library>/cards.json`;
  - imported-item lists in `cards/<id>.json`, giving "N new items since last import" from a directory listing;
  - trust and preset per card.
- `presets`: named destinations, template and event, in `presets.json`.
- `watch::Watcher`: device events become card events. With auto-ingest, trusted cards are imported with their preset, one at a time, through the normal ingest path. It reports why it skipped (no preset, nothing new, destination missing), and it handles Ctrl-C and a card pulled mid-import.
- Ingest registers a card's source volume by its key, so a new drive letter is the same card.
- Backups include the card memory and presets.

**CLI**
- `keepsake watch [--auto-ingest]`: text, or JSON Lines with `--json`.
- `keepsake card list | trust | untrust | rename | forget`
- `keepsake preset save | list | delete`
- `ingest` remembers the card it imports from.

**Tests**
- Core: 12 watcher and card tests. They cover:
  - recognition;
  - a known card in another slot;
  - a reformatted card;
  - untrusted cards and the skip reasons;
  - import, then nothing new;
  - a card pulled mid-import;
  - Ctrl-C, then resume;
  - forget.
- Platform:
  - the scanner diff, the fake backend driving the watcher, and JSONL scripts;
  - the real backend listing this machine's volumes and stopping within 2 s;
  - `CM_NOTIFY_FILTER` layout and the system drive's identity on Windows.
- CLI: 3 tests drive `watch --fake-events` end to end, plus `card` and `preset`.

**CI**: a new `macos-14` job runs clippy and the tests for the workspace except the Tauri app. Media-tool tests skip there (`KEEPSAKE_SKIP_MEDIA_TOOLS`).

### Not done / next
- MTP-only cameras (ADR-002, v1).
- Windows volumes mounted in folders rather than drive letters are not watched.
- A card has different keys on Windows and macOS.
- The Tauri app does not run the watcher yet. It can read `watch --json` or call `keepsake_core::watch` directly.

---

## Prompt 7 — CLI (2026-10-24)

### What was built

**`keepsake-cli`** is now a real tool. Every command has text output and `--json` (manual: `docs/CLI.md`).
- `init <path>`: creates or adopts a library and makes it the default in `config.toml`.
- `ingest <source> --dest A [--dest B] [--template] [--event] [--dry-run]`, plus `--resume`, `--status`, `--list`. A dry run writes nothing.
- `verify [--volume X]`: re-hashes past the OS cache and reports missing, changed and unreadable files.
- `search "<words>" [--from] [--to] [--camera] [--type]`.
- `shift-time <paths…> --by ±H:MM[:SS]` (or filters), plus `--dry-run`. It writes XMP sidecars and the catalog only.
- `backup <dest>`: incremental and verified, refuses to copy files that no longer match the catalog, and writes a library snapshot to `<dest>/.keepsake-library/`.
- `rebuild-catalog [--fresh]`.
- `probe <folder>`.
- Library selection: `--library`, then `KEEPSAKE_LIBRARY`, then the `init` default.
- Exit codes: 0 OK, 1 error, 2 finished with problems, 130 cancelled.
- Progress bars (`indicatif`) on stderr; terminals only, never with `--json`.
- Ctrl-C (`ctrlc`): the first press finishes the current file and stops cleanly; the second exits at once.

**`keepsake-core` additions**
- `catalog::SearchQuery` and `Search::query`: words (FTS5), capture-day range, camera, kind.
- `Catalog::snapshot_to` (`VACUUM INTO`).
- `ingest::preview` and `preview_destination`: a dry run sharing the planning code.
- `verify` module.
- `backup` module.
- `select` module: resolve paths/filters to assets, and parse the shift offset.
- Ingest cancel now happens between files only. `copy::tee` has no cancel argument.
- `rebuild_library` skips card volumes. This fixes a bug the CLI exposed: the source card was being catalogued.

**Tests**
- `crates/keepsake-cli/tests/cli_tests.rs`: 12 integration tests that run the real binary against the fixture card, covering every command.
- The Ctrl-C test sends a real Ctrl-Break (Windows) or SIGINT (macOS), then checks that it exited with 130, that every final file is complete, that no temporaries are left, and that resume reaches "safe to format".
- Core: `search_query_filters_combine`; the ingest cancel test now asserts that the in-flight file is completed.

**Docs**
- `docs/CLI.md` (new).
- ADR-018 (indicatif MIT, ctrlc MIT/Apache-2.0) and ADR-019 (CLI behaviour).
- SPEC and ARCHITECTURE updated.

### Removed
The `keepsake library …` group and the `ingest start|resume|status|list` subcommands; they are replaced by the commands above.

### Not done / next
- macOS CI is still deferred, so the macOS Ctrl-C path has only been run in CI on Windows.
- `backup` copies whole assets from one volume; it does not yet restore a library from a backup (a manual copy of `.keepsake-library` works).

---

## Prompt 6 — Ingest engine (2026-10-23)

### What was built

**`keepsake_core::ingest`**
- `plan`:
  - groups and probes the card, then quick-diffs each asset (size + xxh3 of the first and last MiB) against the library: new, already imported, or modified;
  - names every file on every destination with the template engine;
  - resolves collisions deterministically;
  - stores the session, its assets and its file items.
- `select`: choose or drop assets before copying.
- `run`:
  1. recovers anything left by an interrupted run;
  2. checks free space;
  3. per file, reads the source once and writes all destinations in parallel to hidden temporary files;
  4. flushes them, re-reads them past the OS cache, compares, and renames;
  5. re-reads every final file;
  6. catalogues (probing the destination copies, sidecars on both drives, sequences);
  7. confirms already-imported assets with full BLAKE3;
  8. stores "safe to format".
- `report`, `leftovers`, `destination_volume`.
- `SourceVolume`: read-only by construction. Destinations inside the source, overlapping, or on the same disk are refused.
- `ingest::template`: `{yyyy} {mm} {dd} {hh} {event} {camera} {lens} {seq} {orig}`; Windows/macOS-safe names; companions follow their original.
- `ingest::fault::FaultPlan`: test-only fault and crash injection, passed in explicitly.

**Catalog v3 (migration 0003)**: `import_assets` (state machine), `import_items` rebuilt (role, segment, size, quick hash, final path, stream and verified hashes, statuses `copying`/`reused`), `template` and `safe_to_format` on sessions. Rebuild now records quick hashes.

**CLI**: `keepsake ingest start <library> <card> --to A [--to B] [--template …] [--event …] [--all] [--no-probe]`, `ingest resume`, `ingest status`, `ingest list`.

**Dependency**: `twox-hash` 2 (MIT), ADR-016.

### Tests (`ingest_tests.rs`, 24 + 1 child)
- Flows:
  - two destinations: safe to format, card unchanged, companions follow, sidecars on both drives;
  - one destination: never safe;
  - second import finds everything already imported (confirmed by BLAKE3, nothing copied);
  - unselected assets are reported;
  - collisions get ` (2)` and identical files are reused;
  - templates incl. `{seq}` and `{event}`;
  - probing end to end (dated folders, capture source, GPS, burst).
- Refusals: destination inside the card; same disk; three destinations; missing card.
- Faults, each followed by a clean resume:
  - card removed mid-copy; file changing while read;
  - destination full; **real** permission denied (ACL);
  - corrupted write (retried); persistent read-back mismatch (never renamed); final failing verification (moved aside);
  - rename busy (retried / failed); catalog failure;
  - cancel;
  - simulated crashes mid-copy, after rename and after verify; tampered final after a crash.
- **Real process kill**: the test re-runs itself as a child, which `abort()`s mid-copy, after a rename or after verify. The parent checks nothing passes as complete, then resumes.
- **Source made read-only by the OS** (Windows ACL; `chmod` on Unix): writes, renames, deletes and new folders are proven to fail; two full ingests succeed; bytes, sizes and modification times are unchanged.

Verified by hand on a 1.9 GB copy of the ILCE-7M4 card: 47 assets safe to format in 19 s. Killing the CLI after 3 s left two hidden temporaries and "NOT safe to format"; `ingest resume` finished, and the result was byte-identical to an uninterrupted run.

### Changes from the reviewed plan (ADR-017)
`import_items` also has `segment_index` and a `UNIQUE (dest_volume_id, dest_rel_path, session_id)` guard. Verification re-reads both the temporary file (before the rename) and the final file (after it).

### Not done / known limits
- macOS: re-reads go through the OS cache (no `F_NOCACHE` without `libc`); the read-only proof should use a read-only DMG; macOS CI still deferred.
- Rename-no-replace is "check, then rename"; a no-replace system call is a follow-up.
- No job queue yet: `run` is blocking (worker-thread ready). Ctrl+C in the CLI is the same as a kill; `ingest resume` recovers.
- Renditions (pipeline step 8) are not queued yet.

### Files changed
- `crates/keepsake-core/src/ingest/{mod,copy,source,template,fault,sys}.rs` — NEW
- `crates/keepsake-core/src/catalog/migrations/0003_ingest.sql`, `migrations.rs`, `model.rs`, `repo/{imports,files}.rs`
- `crates/keepsake-core/src/rebuild.rs` (quick hash), `lib.rs`
- `crates/keepsake-core/tests/ingest_tests.rs`, `tests/common/readonly.rs` — NEW; `tests/catalog_tests.rs`, `tests/common/mod.rs`
- `crates/keepsake-cli/src/commands/ingest.rs` — NEW; `main.rs`, `commands/mod.rs`, `Cargo.toml`
- `Cargo.toml`, `crates/keepsake-core/Cargo.toml` — `twox-hash`
- `docs/ARCHITECTURE.md`, `docs/DECISIONS.md` (ADR-016, ADR-017), `docs/SPEC.md`, `TEST_ME.md`

---

## Prompt 5 — Probing (2026-10-23)

### What was built

**Tools (`keepsake_core::probe`)**
- `ExifTool`: one `-stay_open` process on a worker thread; queued requests from any thread; per-request timeout; kill-and-restart on timeout or crash; UTF-8 file names; large-file support.
- `ffprobe`: codec/profile, size, fps, duration, bit depth + chroma (from `pix_fmt`), clockwise rotation, timecode, container creation time.
- `ToolPaths::discover()` finds the vendored tools; `scripts/setup.ps1 -VendorOnly` downloads only them (used by CI).

**Parsers**
- `sony_xml`: `NonRealTimeMeta` creation date with offset, frame-accurate duration (format fps, so S&Q is right), LTC timecode with drop-frame flag, make/model/serial, lens, recording mode, GPS (`ExifGPS`).
- `avchd`: `MPLS` playlists → recordings (seamless PlayItems joined), `HDMV` clip info, MDPM date scanner; byte builders in `avchd::synth` for tests.

**Grouping (`keepsake_core::grouping`)** replaces the old path-stem grouper and rebuild's role logic: XAVC + XML + SUB proxy + THMBNL thumbnail; JPG > HEIF > RAW stills; AVCHD recordings (`segment` role); card bookkeeping files listed separately. `grouping::sequences` flags bursts, brackets and intervals.

**Capture time (`probe::capture`)**: documented precedence, UTC offset handling, offset borrowing from same-camera neighbours, offset derived from local clock + UTC container, conflict detection, confidence high/medium/low.

**Catalog v2 (migration 0002)**: `capture_source`, `capture_confidence`, GPS on assets; `segment` role and `segment_index` on files (table rebuilt with foreign keys off, then checked); `sequences` and `asset_sequences`. Sidecars carry the new fields.

**Rebuild** probes assets without a Keepsake sidecar (`rebuild_catalog_with(.., Some(&prober))`); the CLI does this by default (`--no-probe` to skip).

**CLI**: `keepsake probe <folder> [--json]`; `keepsake corpus init-expected --probe` pre-fills unconfirmed entries (`prefilled = true`).

**Corpus**: `corpus/expected.toml` regenerated with the new grouping (48 assets: 45 stills, 3 XAVC clips; card files no longer listed) and pre-filled from the probe. **No entry is confirmed yet.**

**Tests**
- Unit: ffprobe parsing, pixel formats, rotation; Sony LTC, fps strings, DMS; MPL/CPI/MDPM; recordings; capture precedence, conflicts, borrowing, EXIF dates; grouping layouts; sequences; v1→v2 migration keeps rows and foreign keys.
- `probe_tests.rs` (12): Sony XML fixtures (`tests/fixtures/sony_xml/`); ExifTool on Unicode/space paths, concurrency, missing files, timeout-then-restart (with a hanging stand-in); ffprobe on generated H.264 (rotation, timecode, creation time) and 10-bit 4:2:2 ProRes; an end-to-end generated card (two XAVC clips incl. a 1-hour conflict, a timing burst, a borrowed offset, a two-segment AVCHD recording with MDPM); rebuild with probing is stable.
- `corpus_tests.rs`: `corpus_matches_every_confirmed_entry` (exact grouping, capture time incl. offset, model, duration; **fails while nothing is confirmed**) and `corpus_probes_cleanly` (passes on the ILCE-7M4 card).

### Verified on the real corpus (ILCE-7M4)
All 45 stills: EXIF time with sub-seconds and −05:00, high confidence. 3 XAVC clips: XML time, high; durations from frames (9509 / 13513 / 6506 ms); timecode continues across clips. Sequences: bursts of 18 and 5, five 3-frame brackets.

### Not done / known limits
- Corpus entries must be checked against the camera and set `confirmed = true`; until then the confirmed-entry test fails by design.
- No AVCHD, HEIF, SUB-proxy or GPS media in the corpus: those paths are tested with fixtures and generated files only.
- Sony XML GPS layout follows ExifTool's documentation, unverified on a real clip.
- macOS CI still deferred.
- ADR-005 corrected: the vendored x64 FFmpeg is LGPLv3 (`--enable-version3`), not LGPL-2.1.

### Files changed
- `crates/keepsake-core/src/probe/**` — NEW: exiftool, ffprobe, sony_xml, avchd, capture, asset prober, tools
- `crates/keepsake-core/src/grouping.rs`, `grouping/sequences.rs` — NEW
- `crates/keepsake-core/src/catalog/migrations/0002_probe.sql`, `migrations.rs`, `model.rs`, `ids.rs`, `repo/{assets,files,sequences}.rs`, `snapshot.rs` — schema v2
- `crates/keepsake-core/src/rebuild.rs`, `metadata.rs`, `xmp/mod.rs`, `corpus/{grouper,probed,types}.rs`
- `crates/keepsake-cli/src/commands/{probe,library,corpus}.rs`, `main.rs`
- `crates/keepsake-core/tests/{probe_tests,corpus_tests,rebuild_tests,fixture_tests,xmp_tests}.rs`, `tests/common/media.rs`
- `tests/fixtures/sony_xml/*.xml` — NEW; `tests/fixtures/xavc/**/C000?M01.XML`, `scripts/make-fixtures.*` — frame-count durations
- `scripts/setup.ps1` (`-VendorOnly`), `.github/workflows/ci.yml` (real binaries, cached)
- `corpus/expected.toml` — regenerated and pre-filled
- `docs/ARCHITECTURE.md`, `docs/DECISIONS.md` (ADR-005 fix, ADR-014, ADR-015), `docs/SPEC.md`, `TEST_ME.md`

---

## Prompt 4 — Catalog (2026-10-23)

### What was built

**Catalog (`keepsake_core::catalog`)**
- SQLite in WAL mode, `foreign_keys=ON`, `busy_timeout=5s`. Schema v1 in `catalog/migrations/0001_init.sql`, tracked with `PRAGMA user_version`; a newer catalog is refused.
- Tables: `library_meta`, `volumes`, `events`, `labels` (Lightroom's five colours seeded), `assets`, `files`, `xmp_sidecars`, `tags`, `asset_tags`, `edit_recipes`, `renditions`, `import_sessions`, `import_destinations`, `import_items`, FTS5 `asset_fts`, view `event_spans`. All `STRICT`.
- `assets.capture_local_date` is a generated column for the calendar view.
- Typed repositories on `Catalog::read` / `Catalog::write` transactions; write methods only exist on write transactions. No SQL outside `catalog/`.
- FTS5 index over file names, comment and tags (with ancestors); maintained in the same transaction; `tx.fts_mismatches()` self-check. User search text is always quoted (no FTS syntax injection).
- `tx.snapshot()`: canonical dump used to compare catalogs.

**Paths (`keepsake_core::relpath`)**
- `RelPath`: `/`-separated, accepts `\`, rejects `..`, absolute, drive and UNC paths. Keeps the exact on-disk spelling; `key()` gives NFC (+ lowercase on case-insensitive volumes) for identity.

**XMP (`keepsake_core::xmp`)**
- Namespace-aware XML tree that preserves foreign properties, comments and the xpacket wrapper.
- Lightroom/digiKam mapping: `xmp:Rating`, `xmp:Label` + `digiKam:ColorLabel`, `dc:description`, `dc:subject` + `lr:hierarchicalSubject` + `digiKam:TagsList`, `exif:DateTimeOriginal`, plus `keepsake:*` for asset id, time-shift, event, AI tags, recipes and member files.
- Sidecars at `<name>.<ext>.xmp`; read-only or offline volumes use `<library>/sidecars/<volume-uuid>/`. Atomic writes.

**Library, metadata and rebuild**
- `Library`: `library.json`, `volumes.json` registry, `recipes/`, `sidecars/`.
- `MetadataService`: rating, label, comment, user/AI tags, capture-time shift, events, recipes. Each edit updates rows and sidecars in one transaction.
- `rebuild_catalog(cat, lib, volume, mount)`, `rebuild_library`, `add_volume`.

**CLI**: `keepsake library init | add-volume | rebuild [--fresh] | stats | search | edit`.

**Tests** (all run in CI, none need the corpus):
- `catalog_tests.rs` (15): WAL, migrations, rollback, NFC/NFD and case duplicates, labels, tags, search, events, renditions, imports.
- `xmp_tests.rs` (10): full round-trip, Lightroom and digiKam fixtures (`tests/fixtures/xmp/`), foreign-field preservation, prefix clashes, atomic write, ExifTool cross-check (skipped when `vendor/exiftool` is absent).
- `rebuild_tests.rs` (9): build from fixtures → delete → rebuild, checked against independently written expected values (assets, file grouping and roles, BLAKE3 against disk, capture time with UTC offset and shift, ratings, labels, comments, keywords, AI tags) plus full-snapshot equality across a writable and a read-only volume, idempotence, read-only volume never written, originals never modified, newest sidecar wins, Sony-layout inference with foreign sidecars, missing recipes reported, random-layout property test.
- `path_props.rs` (6 property tests): separators, round trips, escapes, NFC/NFD, case rules, catalog uniqueness.

**Dependencies**: `rusqlite` 0.40, `quick-xml` 0.42, `unicode-normalization` 0.1; dev: `proptest` 1, `tempfile` 3 (ADR-011).

### Change from the reviewed schema
`files_one_original` is unique on `(asset_id, volume_id)` and `xmp_sidecars` is keyed by `(asset_id, volume_id)`, so a backup copy on a second volume can be an original with its own sidecar (ADR-012).

### Not done / known limits
- macOS CI is still deferred; tests simulate NFD names and case-insensitive volumes on Windows.
- Capture time, camera and duration come only from sidecars until the Probe (ExifTool) lands, so a fresh card shows no calendar days.
- Volume `fs_id` is the canonical mount path until the device watcher provides real ids.
- Lightroom won't see edits to raw files (it reads only `<stem>.xmp`).

### Files changed
- `Cargo.toml`, `crates/keepsake-core/Cargo.toml` — new dependencies
- `crates/keepsake-core/src/catalog/**` — NEW: catalog, migrations, repositories, FTS, snapshot
- `crates/keepsake-core/src/relpath.rs`, `xmp/**`, `library.rs`, `metadata.rs`, `rebuild.rs` — NEW
- `crates/keepsake-core/src/corpus/scanner.rs` — `skip_reason` made crate-visible
- `crates/keepsake-core/tests/{catalog_tests,xmp_tests,rebuild_tests,path_props}.rs`, `tests/common/mod.rs` — NEW
- `tests/fixtures/xmp/{lightroom,digikam}.xmp` — NEW hand-written sidecar fixtures
- `tests/fixtures/names/Exports/Été 2024/Fête du lac 01.JPG` — NEW fixture with spaces and non-ASCII characters in its path
- `crates/keepsake-cli/src/commands/library.rs` — NEW CLI commands
- `docs/ARCHITECTURE.md`, `docs/DECISIONS.md` (ADR-011, ADR-012), `docs/SPEC.md`, `TEST_ME.md`

---

## Spike 2 — Playback Gate 1 (2026-10-16)

### What was built

Proved five playback/performance items on Windows 11; macOS deferred.

**Item 1 (SUB proxy):** Corpus SUB dir is empty. Inferred PASS from identical H.264 MP4 container working in Item 2.

**Item 2 (generated proxy + timing):**
- XAVC S (H.264) → proxy via `h264_mf`: 4.5–5.2× real-time (1.4–2.6 s per 6–14 s clip).
- Synthetic 4K → proxy: 5.5× real-time; synthetic 1080p60-intra → proxy: 6.2× real-time.
- Proxy plays with seeking in WebView2 via Tauri `asset://` protocol. ✅

**Item 3 (AVCHD date):**
- `DateTimeOriginal` present in MTS in-stream metadata via ExifTool.
- `CreateDate`/`TrackCreateDate` absent on test clip (fallback path needed).
- Multi-segment join not testable (single MTS file in corpus). ✅ (partial)

**Item 4 (ARW preview):**
- ExifTool one-shot: avg 282 ms — **FAILS 150 ms target**.
- Root cause: Perl startup. Solution: ExifTool `-stay_open` mode (already in architecture). Not a blocker.

**Item 5 (thumbnail grid):**
- 1,876 files, 5-column TanStack Virtual grid, 55–60 FPS in WebView2. ✅

**Recommendation:** Keep Tauri + Rust. Libmpv fallback not needed. See ADR-009.

### Files changed
- `app/ui/src/SpikePlayback.tsx` — spike test page (video + seek test + virtual grid)
- `app/ui/src/App.tsx` — hash router for `#spike`
- `app/ui/src-tauri/src/commands.rs` — `spike_list_files` command
- `app/ui/src-tauri/tauri.conf.json` — asset protocol enabled
- `app/ui/src-tauri/Cargo.toml` — `protocol-asset` feature
- `scripts/spike-playback.ps1` — backend timing script
- `docs/spikes/playback.md` — full spike results
- `docs/DECISIONS.md` — ADR-009

---

## corpus: init-expected merge, zero-entry guard, sample command (2026-10-16)

### What was built

**`keepsake corpus init-expected --force` merge behaviour**
- Zero-entry guard: bails with a clear error if the manifest has no entries.
- With `--force`: if an existing `expected.toml` is present, merges instead of overwriting. Confirmed entries preserved verbatim; entries no longer in the manifest appended with `removed = true`. New assets get blank metadata.
- `removed = true` omitted from TOML when false (`skip_serializing_if`).
- Placeholder-only TOML (comment header, missing `asset` key) tolerated and treated as empty.

**`keepsake corpus sample --n N --mixed`**
- Reads manifest + optional expected.toml; generates assets via grouper.
- Prints table: `#  camera  type  key file  capture_ts`. `--mixed` round-robins across (camera, type) buckets.
- `type` and `key file` inferred from `detect_role` on file paths.

### Files changed
- `crates/keepsake-core/src/corpus/types.rs` — added `removed: bool` to `AssetGroup`.
- `crates/keepsake-core/src/corpus/grouper.rs` — initialises `removed: false`.
- `crates/keepsake-cli/src/commands/corpus.rs` — `run_init_expected` (merge + guard), `merge_with_existing`, `run_sample`, `sample_mixed`, helpers.
- `corpus/manifest.json` and `corpus/expected.toml` — regenerated from live ILCE-7M4 corpus (60 files → 56 assets).

---

## corpus: scan --summary and skip tracking (2026-10-15)

### What was built

**`keepsake corpus scan --summary`**: per-camera type counts, filesystem mismatch check, skipped-file list.
**Hidden/system file detection**: Windows file-attribute bits (0x2/0x4) + dot-files on all platforms. Stored in `CameraCard::skipped`.

### Files changed
- `crates/keepsake-core/src/corpus/types.rs` — added `SkipReason`, `SkippedFile`; `skipped` field on `CameraCard`.
- `crates/keepsake-core/src/corpus/scanner.rs` — `skip_reason()`, updated `collect_files`.
- `crates/keepsake-cli/src/commands/corpus.rs` — `--summary` flag, `print_camera_summary()`, `collect_all_fs_paths()`.

---

## Prompt 1 — Test corpus infrastructure (2026-10-15)

### What was built

**`keepsake corpus scan <path>`** (`keepsake-cli`)
- Walks `<path>/cards/<camera>/` subdirectories.
- Per file: relative path, size, BLAKE3 (hex), detected kind (FileKind), folder role (FolderRole).
- Writes `corpus/manifest.json` (default) — no media bytes.
- Path defaults to `KEEPSAKE_CORPUS` env var.

**`keepsake corpus init-expected`** (`keepsake-cli`)
- Reads `corpus/manifest.json`, groups files into logical assets using path-only heuristics.
- Writes `corpus/expected.toml` with `confirmed = false` placeholders.
- Safe by default: errors if output exists; pass `--force` to overwrite.

**`keepsake-core::corpus`** module
- `types`: `FileKind`, `FolderRole`, `FileEntry`, `CameraCard`, `Manifest`, `AssetGroup`, `Expected`.
- `scanner`: walks a corpus root, hashes files with BLAKE3, assigns folder roles.
- `grouper`: groups FileEntries into AssetGroups by path stem heuristics (XAVC, AVCHD, DCIM, MP_ROOT).

**Fixture generator** (`scripts/make-fixtures.ps1`, `scripts/make-fixtures.sh`)
- Generates real 1-second FFmpeg lavfi MP4/MTS/JPEG fixtures when `vendor/ffmpeg` is present.
- Falls back to text stubs (path tests only) when FFmpeg is absent (`-Stubs` / `--stubs`).

**Committed fixtures** (`tests/fixtures/`)
- Text stubs covering XAVC (2 clips + proxies), AVCHD (2 segments + playlist + BDM), DCIM (JPEG+ARW+HIF), MP_ROOT.
- Run `scripts/make-fixtures.ps1` locally to replace with real FFmpeg-generated media.

**Fixture tests** (`crates/keepsake-core/tests/fixture_tests.rs`) — always run in CI
- `detect_role` unit tests for all nine role variants.
- Scanner integration: file counts and role distributions for all four layouts.
- Grouper integration: XAVC two-asset split, AVCHD three-group split, DCIM raw-pair joining, MP_ROOT one-per-file.
- BLAKE3 determinism across two independent scans.

**Corpus tests** (`crates/keepsake-core/tests/corpus_tests.rs`) — `#[ignore]`, run with `--include-ignored corpus`
- `corpus_scan_finds_cameras`: verifies corpus root has at least one non-empty camera card.
- `corpus_scan_roundtrip`: JSON serialise → deserialise preserves all hashes.
- `corpus_grouper_matches_expected`: confirmed assets in `corpus/expected.toml` are reproduced by grouper.

**New dependencies**: `clap` v4 (ADR-007), `toml` v0.8 (ADR-008).

**Also fixed**: CI `tauri.conf.json` path (`app/src-tauri` → `app/ui/src-tauri` after Prompt 0b restructure).

---

## Prompt 0b — Fix vendor binary pipeline (2026-10-15)

Fixed broken setup scripts and established a durable vendor-binary mirror:

- `scripts/setup.ps1` — rewrote FFmpeg section: replaced broken gyan.dev (GPL) URL with BtbN/FFmpeg-Builds LGPL builds for Windows x64 and ARM64; real SHA-256 checksums; architecture auto-detection; LGPL verification (`ffmpeg -version` asserts no `--enable-gpl`, no `--enable-version3`); clear error messages naming file + URL on any failure.
- `scripts/setup.sh` — updated ExifTool to SourceForge mirror (exiftool.org now redirects); macOS FFmpeg section replaced with an explicit deferred stub pending a custom LGPL compile workflow.
- Created GitHub Release `vendor-binaries-v1` at `aelkays-hub/keepsake/releases/tag/vendor-binaries-v1` containing all four pinned assets: FFmpeg n9.0 LGPL win64, FFmpeg n9.0 LGPL winarm64, ExifTool 13.59 Windows 64-bit, ExifTool 13.59 Unix tarball. All SHA-256s verified against upstream sources.
- `docs/DECISIONS.md` ADR-005 — updated with BtbN as the authoritative FFmpeg source, full SHA-256 checksums, mirror URL, and notes on the deferred macOS LGPL compile workflow.

---

## Prompt 0 — Bootstrap (2026-10-14)

Created the full repository skeleton:

- `CLAUDE.md` — engineering guide with product description, non-negotiables, stack, layout, conventions, commands, and definition of done.
- `docs/SPEC.md` — feature specification across MVP, v1, and v2.
- `docs/ARCHITECTURE.md` — components, data model, Sony card layouts, capture-date precedence, ingest pipeline.
- `docs/DECISIONS.md` — ADRs 001–006.
- `docs/PROGRESS.md` — this file.
- Cargo workspace with `keepsake-core`, `keepsake-platform`, `keepsake-cli`.
- `app/src-tauri` — Tauri 2 app showing version on placeholder screen.
- `app/ui` — React 18 + TypeScript + Vite scaffold.
- `scripts/setup.sh` and `scripts/setup.ps1` — idempotent dev-environment setup.
- `.github/workflows/ci.yml` — matrix CI for `windows-latest` and `macos-14`.
- `TEST_ME.md` — manual test steps for the bootstrap build.
- Branch `bootstrap`, PR opened.

---

## Prompt 3 — Packaging (2026-10-16)

### What was built

**Release CI workflow (`.github/workflows/release.yml`)**
- Triggers on tags matching `v<MAJOR>.<MINOR>.<PATCH>`.
- `build-win-x64` job: downloads x64 FFmpeg + ExifTool from the vendor-binaries-v1 mirror, verifies SHA-256, builds MSI + NSIS via `pnpm tauri build --bundles msi,nsis`.
- `build-win-arm64` job: downloads ARM64 FFmpeg, cross-compiles for `aarch64-pc-windows-msvc`.
- Signing step: runs `signtool.exe` only when `WINDOWS_CERTIFICATE` secret is present; skipped otherwise. Release notes include a clear unsigned-build warning when secrets are absent.
- `smoke-test-win` job: downloads x64 MSI from the artifact store, installs silently with `msiexec /quiet`, verifies installed file paths, runs `keepsake --version` and `keepsake corpus scan tests/fixtures/` against the CLI binary.
- `release` job: creates a GitHub Release with all installer artifacts and signing status in the body.
- macOS DMG job: scaffolded as a commented-out block; deferred until LGPL macOS FFmpeg binary is available (ADR-005).

**FFmpeg + ffprobe declared as bundle resources**
- Added `"../../../vendor/ffmpeg.exe": "ffmpeg/ffmpeg.exe"` and ffprobe to `tauri.conf.json`.
- CI resource-declaration check updated to include ffmpeg.exe and ffprobe.exe.

**`keepsake_core::paths` module**
- `data_dir()` → `%LOCALAPPDATA%\keepsake` (Windows) / `~/Library/Application Support/keepsake` (macOS)
- `cache_dir()` → `%LOCALAPPDATA%\keepsake\cache` (Windows) / `~/Library/Caches/keepsake` (macOS)
- `config_dir()` → `%APPDATA%\keepsake` (Windows) / `~/Library/Application Support/keepsake` (macOS)
- Uses `dirs` v5 (MIT, ADR-010). All three functions have unit tests (pass on CI).

**`scripts/release.md`**
- Plain-language steps: bump version in `Cargo.toml`, commit, push to `main`, create and push tag, watch release workflow, publish the draft.
- Includes signing setup instructions (Windows PFX → base64 secret, macOS deferred).

**`docs/ARCHITECTURE.md`** updated with Data Directories section.  
**`docs/DECISIONS.md`** updated with ADR-010 (`dirs` crate).

### Files changed
- `.github/workflows/release.yml` — NEW: release build workflow
- `.github/workflows/ci.yml` — updated resource-declaration check (adds ffmpeg/ffprobe)
- `app/ui/src-tauri/tauri.conf.json` — added ffmpeg.exe and ffprobe.exe bundle resources
- `Cargo.toml` — added `dirs = "5"` to workspace deps
- `crates/keepsake-core/Cargo.toml` — added `dirs.workspace = true`
- `crates/keepsake-core/src/lib.rs` — exposed `pub mod paths`
- `crates/keepsake-core/src/paths.rs` — NEW: `data_dir`, `cache_dir`, `config_dir`
- `scripts/release.md` — NEW: release instructions
- `docs/ARCHITECTURE.md` — Data Directories section
- `docs/DECISIONS.md` — ADR-010
- `docs/PROGRESS.md` — this entry

## Version 0.13.14 (2026-12-05)

- Version 0.13.14 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the aircraft report's By year opens the photos naming nothing by year, month and day (PR #120). No schema change.

## Version 0.13.15 (2026-12-07)

- Version 0.13.15 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the grid fills the window after an empty view (PR #124). No schema change.

## The Import button says why it is greyed out (2026-12-07)

- Reported: "the import button is disabled" in the card Import window. Import is enabled only when the latest destination check passes. The reason (no destination, nothing selected, same disk, destination missing, not enough space) was a small line in the settings, easy to miss, and nothing at all was said while a check was still running.
- `app/ui/src/import/ImportWindow.tsx`: the reason now stands beside the button and is its tooltip ("Can't import yet: …", "Checking the destination…", "Importing…"). The space line shows only when the check passes.
- Bug fixed in the same place: checks run as you type, and an older check that answered late overwrote the newer answer, so Import could stay greyed out for a destination already corrected (or open for one no longer chosen). Only the answer to the latest request now counts.
- Mock: a destination on `S:` answers after 1.5 s and is refused; `?checkWait=1` makes the check never answer.
- Tests: `e2e/mocked/import.spec.ts` (the button says why; while checking; an old slow check does not overwrite a newer one); the old-check test failed before the fix. No Rust change, no schema change.

## Version 0.15.1 (2026-12-14)

- Version 0.15.1 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the flight matching review (PR #143, ADR-075 updates) and the Flightradar24 fix (PR #144).
- No schema change (still v26): a patch version; 0.15.0 and 0.15.1 open the same library.

## Version 0.15.0 (2026-12-13)

- Version 0.15.0 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: flight matching (PR #141, ADR-075).
- **Schema change:** catalog schema v26 (`flight_matches`, `flight_match_imports`). A minor version, not a patch, because the library is upgraded on first open and 0.14.x cannot open it after that; the release notes say so.

## Version 0.14.3 (2026-12-11)

- Version 0.14.3 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: remove several on-device AI tags at once (PR #139, ADR-074).
- No schema change (still v25): a patch version; 0.14.0 to 0.14.3 open the same library.

## Version 0.14.2 (2026-12-10)

- Version 0.14.2 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: Read aircraft on one photo finds its flight too (PR #137, ADR-073).
- No schema change (still v25): a patch version; 0.14.0, 0.14.1 and 0.14.2 open the same library.

## Version 0.14.1 (2026-12-10)

- Version 0.14.1 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: Send to Camera Raw (PR #132, ADR-070), edited photos folders (PR #133 and #134, ADR-071), and a RAW's later edits passed on to its JPGs (PR #135, ADR-072).
- No schema change (still v25): a patch version; 0.14.0 and 0.14.1 open the same library.

## Version 0.14.0 (2026-12-09)

- Version 0.14.0 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: an edited JPG shows up by itself with its RAW's keywords (PR #130, ADR-069), Flickr titles and descriptions for aircraft photos (PR #129), the Waiting for review tile (PR #112), and three fixes: the Import button says why it is greyed out (PR #126), the photo menu acts on the photo right-clicked (PR #127), right-click menus stay inside the window (PR #128).
- **Schema change:** catalog schema v25 (`asset_derivations`). A minor version, not a patch, because the library is upgraded on first open and 0.13.x cannot open it after that; the release notes say so.

## Send to Camera Raw (2026-12-10)

Branch `feat/camera-raw-settings`. ADR-070.

- **Core** (`ai::suggest::camera_raw`, new): `CameraRaw` slider values on every `Suggestion` (Exposure, Contrast, Highlights, Shadows, Whites, Blacks, Dehaze, Vibrance, Luminance and Color noise reduction), clamped to Camera Raw's ranges and merged (the bigger move wins). `send` writes Camera Raw's `<stem>.xmp` beside a RAW when it is free or Keepsake's own, else one rolling preset, **Keepsake › Keepsake suggestion**, in Adobe's presets folder (`paths::camera_raw_presets_dir`); the original is never written.
- **Rules** carry the values their Photoshop steps name (Brighten: Exposure; Darken: Exposure, Blacks -10; Recover highlights: -60 / Whites -15; Open shadows: +40 / Blacks +10; Contrast +20 / Dehaze +10; noise reduction 25 or 40 / 25; Vibrance +20). Colour cast, Sharpen and Straighten have none.
- **AI:** the schema asks for a `camera_raw` object (null for sliders not moved); a bad value is dropped, not the answer; answers kept before still read.
- **XMP:** the `crs` namespace and `XmpPacket::property_names`.
- **App:** command `edit_suggestions_camera_raw` (`CameraRawDto`, `EditSuggestionDto.cameraRaw` / `cameraRawText`); in the window, a tick box per slider edit and **Send to Camera Raw**, which then opens Photoshop when it is set up in Open in.
- **Tests:** Rust `camera_raw_tests.rs` (4), unit tests in `camera_raw` (6), `rules` (1), `ask` (1); `suggest_tests.rs` updated. Mocked Playwright `edit-advice.spec.ts`: 7 pass (1 new). Vitest 192 pass. `cargo fmt`, `cargo clippy --workspace -D warnings`, ESLint, Prettier and `tsc` clean.
- **Not done yet:** CI on Windows and macOS; trying it in Photoshop (whether sliders not named stay at their defaults, whether a new preset shows without restarting Photoshop). Topaz Photo is not driven.

## Read aircraft on one photo finds its flight (ADR-073) (2026-12-10)

- Reading one photo's aircraft (photo menu, Ctrl+R, the viewer, Read with AI) now also asks for its flight once a registration is ticked, when Find the route online is set up and the photo is from 2023 on. The review window shows from → to, the flight number and when the photo was taken in it; Accept adds the route keywords with the aircraft's. Folder, date and several-photo reads ask for no flights.
- Core: `route::ask_for`, `forget_asked`, `asked_registration`, `flight_wanted`; `route::photo` uses the registration asked for while it is there. App: `aircraft_read_flight`; `aircraft_review` items carry `flight`; Accept and Dismiss forget it; Add route's state mapping shared (`state_of`).
- Tests: 1 Rust (aircraft_tests 56 passed), 3 UI unit (195 passed), 3 browser (aircraft and a11y specs, 48 passed). fmt, clippy, ESLint, Prettier and tsc clean.

## Remove several AI tags at once (ADR-074) (2026-12-11)

- Wrong on-device AI tags no longer have to be removed one ✕ at a time. On one item, click tags to pick them (or **Pick all**) and **Remove N AI tags**. With several items selected the inspector now shows an **AI tags** block: every AI tag on the selection with how many carry it; pick any and **Remove … from all**, or ✕ one. Removed tags are rejected for good, as the single ✕ was.
- Core: `Change::RejectAiTags` (runs through `edit_many`: one write per batch, sidecars updated, only items carrying a tag change); `tags().ai_counts`; `SelectionSummary::ai_tags`. App: `edit_reject_ai_tags` (background over 50 items like other edits); `SelectionSummary.aiTags`.
- Tests: 1 Rust (`ai_tests::ai_tags_are_removed_from_many_items_at_once`), 2 browser (mocked `ai.spec.ts`).

## Flight matching: export for matching, import the matches (ADR-075) (2026-12-13)

Branch `feat/flight-matching`. Plan approved as proposed (seven recommended answers, recorded in ADR-075).

- **Export** (Tools → Flight matching → Export…, `keepsake flights export`): one CSV row per photo from 2010-01-01 (or undated), aviation photos only by default (the aircraft report's rule), edited JPGs from a RAW left out. Capture time, sub-seconds, offset, camera serial (EXIF, else Sony InternalSerialNumber), lens, focal length and GPS are read from the original with ExifTool, the RAW filling what the JPEG lacks; DateTimeOriginal is written exactly as the camera stored it (`YYYY-MM-DD HH:MM:SS`, no offset applied). An unplugged drive gives the catalog's values, flagged in `metadata_source`. Two columns after the 19 asked for: `metadata_source`, `capture_source_note`. Summary: rows, with registration, missing capture time, from catalog, date range, rows by camera body. Runs on its own thread with progress and Stop.
- **Import** (Import tab, `keepsake flights preview|import`): header-matched, validated; dry run first (counts by status, new / changed / unchanged, conflicts, unknown photo_ids, refused rows); the catalog is copied to `<library>/backups/` before writing; only the file previewed is written. Results go to the new `flight_matches` table (schema v26), never to keywords, comments or sidecars. A matched registration or flight that disagrees with the user's keyword is a conflict for review. Importing again replaces only the photos in the file; an unchanged row keeps its review.
- **Review** (Review tab): filter by status, decision and conflicts; accept the row's flight or one candidate, reject all, review again; **Add route keywords to accepted** (Add route's keywords, so Flickr descriptions and Report → Flights use them; never over a route of the user's); **Add registration keyword** only where there is none; **Show its day**.
- Core: `flights::{csv, exif, export, import, review}`, `FlightMatchRepo`, `ExifTool::read_tag_list`, `fins::sure_fin` now crate-visible. App: `flight_match.rs` (13 commands), 12 DTOs. CLI: `keepsake flights`. Docs: ADR-075, SPEC, ARCHITECTURE, CLI, SAFETY (two rows).
- **No new dependency.** Schema v25 → v26 (a minor version at release: 0.14.x cannot open the library after it is upgraded).
- Tests: Rust `flight_match_tests.rs` 8 pass (+1 ignored, which passed locally on a real ILCE-7M4 ARW from the corpus), unit tests in `flights` 21 pass, `catalog_tests`, `rebuild_tests`, `safety_audit_tests`, `source_safety_tests` pass; app crate tests (bindings) 160 pass. Vitest `flightMatching.test.ts` 4 pass. Playwright mocked `flight-matching.spec.ts` 2 pass; `a11y.spec.ts` (with the new screen, light and dark) and `help.spec.ts` pass. `cargo fmt`, `cargo clippy --workspace --all-targets -D warnings`, ESLint, Prettier and `tsc` clean.
- **Not done yet:** CI on Windows and macOS; a run on the real library and a real matches file; the full Rust and Playwright suites were not run locally (targeted runs only).

## Flight matching: Show its day selects the photo, and a way back (2026-12-14)

Branch `fix/flight-show-day`. Reported: "when I click on show its day on the review I go to the screen but it is not focused on the picture being reviewed, plus it is missing a back to the matching screen".

- The review's **Show its day** opened the day as a plain search. It now works like the aircraft tree's (ADR-062): the day in the date tree with the photo selected (and in the inspector), and a **← Back to flight matching** button beside the heading. Ctrl+D (⌘D) and the photo's right-click menu go back too.
- Back returns to the Review tab as it was left (status, decision, conflicts only, how many shown), with that match scrolled into view, highlighted and focused.
- UI only: `DayJump.from = "flights"`, `toDay` with `from`, `backFromDay` to the flights screen; `FlightMatchingScreen` keeps the review's place. Mock matches are now real mock photos.
- Tests: Vitest `dayJump.test.ts` (4 new; 203 pass), Playwright mocked `flight-matching.spec.ts` (1 new) with `aircraft.spec.ts` and `a11y.spec.ts`: 41 pass. ESLint, Prettier and `tsc` clean. No Rust change, no schema change.

## Flight matching review: plain words, the photo beside the list, replace on accept (2026-12-14)

Same branch (`fix/flight-show-day`). Reported: the review's messages were "not intuitive and not straight forward" about matches and mismatches; the right of the screen was empty; and "if there is a mismatch and it was accepted then the old tags should be removed and replaced by the new ones".

- **Plain words:** "Probably this flight · Waiting for your decision · 80% sure"; "2 possible flights: pick the right one", with Option 1, Option 2 and **This one**; flights read "Flight AC856 from CYYZ to LFPG · … · taking off at 18:02 UTC"; **Not this flight** / **None of these**, **Change my decision**; filters **To check**, **Sure matches**, **No flight found**; a count line in words ("3 photos matched: 1 sure, 1 probable, 1 with options to pick from. 1 photo disagrees with your keywords.").
- **Matches and mismatches:** under each flight and option, ✓ "Same registration as your keyword (C-GKKN)" or ⚠ "Different registration: you tagged C-GKKN, this flight was C-GKKM" (and the same for the flight number). The core's conflict text (import dry run, CLI) is now "you tagged registration C-GKKN, the match says C-GKKM".
- **The photo beside the list:** the match in focus (click, Tab or the arrow keys) shows its photo, name, camera time, camera and lens, and its aircraft keywords on the right; under 900 px it goes below.
- **Replace on accept (ADR-075 update):** accepting a flight that disagrees shows what would be removed and added, then **Accept and replace**, **Accept, keep my keywords** or **Cancel**. Only registration and route keywords are replaced; the sidecar is rewritten, the original never.
- Core: `review::{list, replacement, replacement_for, accept_replacing}`, `Replacement`. App: `flight_match_replacement`, `flight_match_accept(replace)`, `FlightReplacementDto`, `FlightMatchDto.yourRegistrations/yourFlights`.
- Tests: Rust `flight_match_tests.rs` 9 pass (1 new: replaces only the keywords it disagrees with, after a plan that writes nothing; caption, other keywords and the file unchanged); `flights` unit tests 30 pass; safety tests pass; app 161 pass. Vitest 205 pass (2 new). Playwright mocked `flight-matching.spec.ts` (2 new: the photo beside the list; asked then replaced) and `a11y.spec.ts`: 7 pass. `cargo fmt`, clippy `-D warnings`, ESLint, Prettier, `tsc` clean.
- **Follow-up (same day):** "the preview is too small and it is not showing … at least 3 times bigger … should display the tags". The panel showed only a cached 2560 px preview, which is often not made yet: it now has it made (`render_set_visible`) and looks again every 2 s, as the viewer does ("Making the preview…"; "The drive with this photo is not connected." when offline). The review screen is no longer held to 900 px: the photo takes 3/5 of the width (about 3× before) and up to 72% of the window's height. Under it: every keyword as a chip (aircraft ones highlighted) and the on-device AI tags. New mocked test: a photo with no preview has one made, the panel is over half the width, keywords and AI tags shown (`flight-matching.spec.ts` and `a11y.spec.ts`: 8 pass).
- **Accept writes the keywords (same day):** "when I accept a match I expect that the tags will be updated but I do not see them". Accept only recorded the decision; keywords came from the separate Add route keywords / Add registration keyword buttons. Now Accept gives the photo the flight's registration (where it has none) and route keywords Flight/From/To (where it has none), replaces those it disagrees with only after the confirm box, and says what it removed and added ("Accepted. Keywords added Registration C-FRSB, Flight AC872."). The rest of the app reads keywords again. The bulk button, now **Add keywords to accepted** (for matches accepted at import), adds the registration too where there is none. Core: `review::{plan, plan_for, accept_with_keywords}` (replacing `replacement_for` / `accept_replacing`); `flight_match_accept` returns the keywords removed and added. Test updated in `flight_match_tests.rs` (no keywords → all added; again → nothing; keep mine → nothing over the user's).
- **Date tree (same day):** "add a tree for the matches/to check … that is year month day". The Review tab has a Year › Month › Day tree on the left, of the matches the filters show, with counts and **No date**; a click shows only that year, month or day, **All dates** all of them (kept while the app runs). Layout: tree | list | photo (the photo still about 3× its first size at 1400 px); under 1250 px the photo goes below. `dateTree`, `inWhen` in `flightMatching.ts`.
- Tests: Vitest 207 pass; mocked `flight-matching.spec.ts` (7) and `a11y.spec.ts`: 9 pass; `flight_match_tests.rs` 9 pass; app 161 pass.
- **The file's notes read (same day):** "a7_00620 and the whole series ref the A6-EUT emirates plane at around 14:20 is a departure to DXB not an arrival from DXB as you are presenting". The file was right and we misread it: its notes say "On the ground at Toronto Pearson: arrived 14:09Z as UAE30Y", i.e. the plane was parked and the row's flight is the one before the photo. Three kinds of note are now read (`review::Caveats`): **on the ground** (921 rows): shown as "not this flight: the flight data has only its landing at Toronto Pearson from OMDB at 14:09 UTC, about 5 h 10 min before this photo. The photo is most likely its departure after that, which the data does not have" (the owner corrected a first wording that said the plane was not flying), an option that repeats the row's own flight is not listed again, and accepting tags the registration only, never that flight's route; **may be from elsewhere** (1102 rows, 513 of them marked confirmed): never accepted at import, shown with a warning; **mis-assigned small field** (97 rows): that airport is not made a keyword. Under these rules the 2019-2022 file gives 18,095 accepted at import, 5,161 to check, 4,214 with no flight. Tests: `caveats_are_read_from_the_file_s_notes`, `a_match_on_the_ground_tags_the_aircraft_not_the_flight_before`, `a_confirmed_row_with_a_warning_waits_and_a_bad_airport_is_no_keyword`; Vitest 208.
- **Most sure first (same day):** "can we also get the 100% confidence at top then go down in confidence … with in a year/month/day". The review lists the matches of the picked year, month or day (or all dates) from the most sure down; equal confidence keeps date order, no confidence last. An **Order** choice switches to **By date**. `ordered` in `flightMatching.ts`; unit and mocked tests.
- **Groups (same day):** "if I accept x then all the ones that have the same info on the same day should be accepted". The review shows the photos of one day whose match says the same (flight, options, notes, confidence, decision) as one entry: "19 photos · A7_00620.ARW to A7_00638.ARW · 14:19 to 14:22". Accept, This one, None of these and Change my decision apply to all of them; each photo gets its own keywords (one with the registration already keeps it), and the replace box lists what changes across the group. The photo beside the list steps through the group (‹ Photo 2 of 19 ›). **Group same flight, same day** (on by default) turns it off. Core `review::{plan_many, accept_many, reject_many, reopen_many}`; commands `flight_match_*_many`; `groupsOf`, `groupLine`. Tests: `a_group_is_accepted_rejected_and_reopened_at_once`, Vitest 210, mocked 8 + a11y.

## Flight matching: change the keywords before accepting (2026-12-14)

- Asked for: "the ability to edit the tags before I accept them for the group of pictures". **Accept** (and **This one**) now opens the keywords it will write, for the photo or the whole group: **Keywords now**, every keyword the photos have, as chips with ✕ to remove (struck through; click to keep it again; those the flight disagrees with come struck), and what it adds (✕ to drop one, click one to change it), and a kind (Registration, Flight, From, From country, To, To country, Airline, Type, Other keyword) and value to add your own (e.g. Flight EK242, To DXB for a departure the file does not have). An airport typed brings its country, as Add route writes them (To DXB → To country United Arab Emirates, from the built-in airport list; `review::airport_keywords`, command `flight_airport_keywords`), in place of the other airport at that end; a code not in the list stays as typed, with no country. **Accept N photos** writes exactly that: each photo loses the removals it has and gains the additions it lacks; nothing else is touched.
- The box proposes the chosen flight in full ("the flight should be added based on the user selection"): every keyword of it the photos lack, Registration, Flight, From, To and the countries, even where a photo has some route keywords already (before, a photo with From YYZ got no Flight); those it disagrees with come struck out. Not proposed: a flight the notes say was not the one photographed (on the ground) or an airport they say is mis-assigned (`review::proposal_many`, command `flight_match_proposal`; test `the_accept_box_proposes_every_keyword_of_the_chosen_flight_a_photo_lacks`). Plain Accept elsewhere (`plan`) now also adds each missing kind, when the keywords kept agree with the flight.
- Core `review::accept_many_with`; command `flight_match_accept_with`; `keywordOf`, `fieldsOf`, `KeywordBox`.
- Tests: `a_group_is_accepted_with_the_keywords_the_user_edited` (flight_match_tests 13 pass); Vitest 211; mocked flight-matching 8 (the box, dropping, adding To DXB to a group of 3) and a11y pass.

## Version 0.15.2 (2026-12-14)

- Version 0.15.2 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: changing the keywords before accepting a flight match (PR #146, ADR-075 update).
- No schema change (still v26): a patch version; 0.15.0, 0.15.1 and 0.15.2 open the same library.

## Flight matching: a group's photos as a grid at Accept (2026-12-15)

- Asked for: thumbnails of each picture on the right once Accept is clicked, a clickable grid that opens each picture and goes back, right-click to accept or reject, and the main Accept applying those choices. With the Accept box of a group open, the photo panel shows the group's photos as a grid of thumbnails (all accepted to begin with; "Accepting 7 of 8 photos, rejecting 1"). Click one to see it large with **‹ Back to the photos** and **Reject this one / Accept this one**; right-click one for **Accept** / **Reject**. A rejected photo is dimmed with a red ✕. The main button says what it will do ("Accept 7 photos, reject 1"; "Reject 3 photos" when all are rejected) and does both: the accepted photos get the keywords settled on, the rejected ones are rejected.
- Thumbnails about 220 px wide (scrolling); each shows when it was taken to the millisecond (local time, `14:19:05.120`). Most catalog capture times have whole seconds (328 of 30,330 matched photos carry milliseconds), so most show `.000`.
- Command `flight_thumbs` (each photo's cached thumbnail and its time to the ms; thumbnails not made yet are asked for and looked for again).
- Tests: mocked "accepting a group shows its photos as a grid, each to accept or reject" (open, reject, back, right-click reject/accept, the main button applies both); flight-matching 9 and a11y pass; Vitest 211.

## Version 0.15.3 (2026-12-15)

- Version 0.15.3 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: a group's photos as a grid at Accept (PR #148).
- No schema change (still v26): a patch version; 0.15.0 to 0.15.3 open the same library.

## Edit suggestions and Send to Camera Raw for up to 10 photos (2026-12-19)

- Asked for: edit suggestions for up to 10 pictures at a time, select all of them, and send them to Camera Raw to be applied there (ADR-076).
- **Core** (`ai::suggest::camera_raw`): `send_many` (each RAW its `<stem>.xmp`; every other photo its own preset `Keepsake › Keepsake - <file name>`, `(2)` for a repeated name; the last batch's presets removed first), `batch_line`, `remove_batch_presets`, `MAX_PHOTOS = 10`. `Sent::Preset` now names its preset. A batch of one goes the ADR-070 way.
- **App:** commands `edit_suggestions_photos` (a selection's photos in view order, videos left out, more than 10 refused) and `edit_suggestions_camera_raw_many` (each photo's picks; an unplugged photo is listed and the rest sent; then Photoshop launched once with all the files, `external::open_many`, so the RAWs open together in one Camera Raw window: the first version opened them one at a time, which the owner found in testing). `edit_suggestions_camera_raw` now goes through it.
- **UI:** right-click a selection of up to 10 → **Edit suggestions…** (greyed out above 10, saying why). The window has a tab per photo, **Tick all / Untick all** across every photo, **Ask <AI> for all n**, and **Send n to Camera Raw**. `editAdvice` state is now `{ photos, selection? }`.
- Tests: Rust `camera_raw_tests` 8 pass (4 new); clippy clean; Vitest `editAdvice.test.ts` 7 (3 new); Playwright mocked `edit-advice` 9 (2 new), `menu-reasons` and `aircraft-cloud` pass; ESLint, Prettier and tsc clean. Checked in the browser pane against the mock (5 photos, Tick all, Send 5).
- **Not checked:** in real Photoshop: that per-photo presets show in Camera Raw and several RAWs open in the filmstrip with their own settings (TEST_ME.md). CI not run yet.

## Version 0.15.4 (2026-12-19)

- Version 0.15.4 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: edit suggestions and Send to Camera Raw for up to 10 photos at once (PR #150, ADR-076).
- No schema change (still v26): a patch version; 0.15.0 to 0.15.4 open the same library.

## Face video (ADR-077) (2026-12-20)

- Asked for: a video of how a person changed, from the best photo of each day they were photographed (preferably with only their face), oldest to newest, picked on this computer; choose the person, add or remove photos, then make it; no soundtrack yet, one later.
- **Core:** `catalog::Faces::person_photos` (a person's confirmed faces in photos, with the local capture day, other faces at least 40 % as wide, the picture's height). `face_video` (scoring by alone, facing, upright, size, detector score, and sharpness and light from the thumbnail for days with a choice; `days`; `Picks` saved in `recipes/face-videos/`). `face_video::render` (lining up on the landmarks into 1080 × 1080, the blend, FFmpeg from raw frames on standard input into a `.part` file, Stop).
- **App:** `face_video_choose`, `face_video_status`, `face_video_cancel`, `face_video_days`, `face_video_save`, `face_video_default_name`, `face_video_make` (choosing and making on a thread of their own, polled).
- **UI:** `FaceVideoWindow` (tiles per day, a day's photos, leave out / put back, Use the best, From / To, time per day, Make video with progress and Stop), opened from the By face tree's new person menu (right-click, Menu key or Shift+F10) and a **Face video…** button per row of the Face report. Mock commands (`named=Sara,Ali` seeds people).
- Tests, run here (Windows): Rust `face_video` unit tests (10), `face_video_tests` (3, the video made with the vendored FFmpeg), the app's file-name test, safety audit; Vitest `faceVideo.test.ts` (4); Playwright mocked `face-video.spec.ts` (2), and `face-tree`, `face-report` (its row now has the Face video button), `faces`, `a11y`, `menu-reasons`. cargo fmt, clippy `-D warnings`, tsc, ESLint, Prettier clean. Tried in the browser preview against the mock.
- **Not checked:** CI on Windows and macOS; a real library (the picks and the lined-up frames on real faces, the speed of reading full-size RAWs) — see TEST_ME.md.

## Face video: photos with no date, and 1 s a day (ADR-077) (2026-12-20)

- Asked for: photos of the face with no date ordered by judgment, as older than the first dated photo, and included in the video; and a slower default ("the .2 seconds seems a bit tooo fast", then "slower").
- **Core:** `photos` keeps undated photos; `days` puts each first as its own "day" (`undated_key`), ordered by `guess_order` (a chain of SFace descriptions back from the average face of the 5 earliest dated days; no description first, by file name) with the user's order applied by `apply_saved` (`Picks::undated_order`); a From date leaves them out. `PersonPhoto::name` (the file name). `DEFAULT_SECONDS` 1.0; `Picks::seconds_per_day` is now `Option` (saved only once moved off the default; a file saved before with 0.2 keeps it).
- **App/UI:** `FaceVideoDayDto::undated`, `FaceVideoPicksDto::undated_order`; tiles say "No date"; **Earlier** / **Later** and **Leave this photo out** for them; the default name's years from dated days only. Mock: the undated items.
- Tests, run here (Windows): Rust `face_video` unit tests 12 (2 new), `face_video_tests` 4 (1 new, 1 changed), app tests, clippy `-D warnings`, fmt; Vitest `faceVideo.test.ts` 5 (1 new); Playwright mocked `face-video.spec.ts` 3 (1 new, 2 changed). tsc, ESLint, Prettier clean. Looked at in the browser preview.
- **Not checked:** how good the guessed order is on real undated photos (TEST_ME.md).

## Face video: the age model for photos with no date (ADR-077) (2026-12-20)

- Asked for: "the no date photos do not seem to be in any specific order...we want the younger face first..."; the licences were checked (MiVOLO CC BY-NC upstream, InsightFace non-commercial, UTKFace-trained models doubtful, Intel adults only) and the owner approved tinylens `age-classifier-base` (Apache-2.0, FairFace CC BY 4.0 and Open Images CC BY).
- **Core:** `ai::faces::age` (`AgeModel`, the 1.6× face crop, ImageNet input, `expected_age` from 9 bands); `install::AGE` pinned (revision `39eea436`, BLAKE3) and `install_age`, removed with the face models; `face_video::estimate_ages` (thumbnails of the photos with no date) and `by_age` (youngest first).
- **App/UI:** `face_video_get_age_model` (`getting` / `got`); `FaceVideoDaysDto::age_model`, `age_model_bytes`, `FaceVideoPhotoDto::age`; the window offers **Get the age model (22 MB)**, then orders them again and says "looks about N". Setup scripts fetch it into `vendor/models/`; the notices credit it and its datasets; LICENCE_AUDIT row.
- Tests, run here (Windows): Rust `ai::faces` 22 (age: weighted middle, the crop, a real run with the model in `vendor/models`, the pin), `face_video` unit 13 (`by_age`), `face_video_tests` 4, safety audit, app tests 187, clippy `-D warnings`, fmt; Playwright mocked `face-video.spec.ts` 4 (1 new); tsc, ESLint, Prettier; `make-notices.py --check`.
- **Not checked:** how well it orders real undated photos (TEST_ME.md).

## Face video: drag the photos with no date (ADR-077) (2026-12-20)

- Asked for: "the moving of pictures around the grid should be made easier by draging and dropping".
- The No date tiles drag onto each other (before or after, by which half), with a line where they will land; `dropUndated` in `faceVideo.ts`. Dated days stay in date order. Earlier / Later stay for the keyboard.
- Tests, run here (Windows): Vitest `faceVideo.test.ts` 5 (drop cases added); Playwright mocked `face-video.spec.ts` 5 (1 new: drag swaps two, a dated tile takes no drop); tsc, ESLint, Prettier.
- Fixed the same day: the owner found it did nothing in the app ("drag and drop does not worl"). The browser's drag and drop is taken over by the app's file drop on Windows (as ADR-059's drag to tag found); the drag is now drawn with mouse events, with a label following the pointer and Esc to cancel. The Playwright test now drags with the mouse, as a user does.

## Face video: you order the photos with no date; the age model removed (ADR-077) (2026-12-20)

- Asked for: "the nodate photos need a way that me as the user I will drag and drop them to order rather than you sugget the order cuase the model does not seem to work".
- The photos with no date now start in **file-name order**; the owner drags them (or Earlier / Later), and the order is saved as before. Both guesses are gone: the face-description chain (`guess_order`) and the age model (`ai::faces::age`, `install::AGE`, `face_video_get_age_model`, the window's Get the age model, its setup-script entry, its notices credit and licence-audit row). No dependency is left from it.
- Tests, run here (Windows): Rust `face_video` unit 11, `face_video_tests` 4 (the undated test now expects file-name order), safety audit, app tests 187, clippy `-D warnings`, fmt; Vitest `faceVideo.test.ts` 5; Playwright mocked `face-video.spec.ts` 4 (the age model test removed); tsc, ESLint, Prettier; `make-notices.py --check`.

## Face video: copies of a photo with no date show once (ADR-077) (2026-12-20)

- Asked for: "for the no dates photos, I do not want you to put an order, but rather allow me to drag the pictures to an order, also I would like you to eliminates duplicates, just show me one". The order part was already so (file-name order, then the owner's drags); the Keepsake then running predated it and has been restarted.
- **Copies:** photos with no date whose difference hashes are within `dhash::NEAR` (from the AI analysis or the thumbnail), or whose image embeddings reach `COSINE_SAME`, are one tile; the best copy shows and the others are alternatives in its detail (`face_video::same_picture`, `copies`). The save command now keeps a chosen copy for a No date tile.
- Tests, run here (Windows): Rust `face_video` unit 12 (1 new), `face_video_tests` 5 (1 new), safety audit, app tests 187, clippy `-D warnings`, fmt; Playwright mocked `face-video.spec.ts` 4 (copies checked); tsc, ESLint, Prettier.
- **Not checked:** on the owner's real copies.

## Face video: the film strip for photos with no date (ADR-077) (2026-12-20)

- Asked for: "for the nodate photos, I want a separate panel for those where I drag one by one in to a plain panel in the order I want. Make the screen bigger, give me like a film strip and I drag pics and put them in the order I want".
- The window is nearly the whole screen. The photos with no date are in a panel of their own; a film strip beside it starts empty, and only the photos dragged into it go in the video, in its order, before the first dated day (`Day::placed`, `FaceVideoDayDto::placed`; `Picks::undated_order` is the strip; `apply_saved`, Earlier / Later and Leave this photo out removed). Drag into a place in the strip, within it, back to the panel, or × to take out; click opens a photo (its copies; a button to add it or take it out). `placeAt`, `unplace`, `stripKeys` in `faceVideo.ts`.
- Fixed on the way: after a drag released away from the tile, the next click on a photo was swallowed. Also asked: "why is the app stuck": it had been hot-reloading the window while it was being rewritten; restarted.
- Tests, run here (Windows): Rust `face_video` unit 11, `face_video_tests` 5 (the strip: none placed, placed in order, a From date), safety audit, app tests 187, clippy `-D warnings`, fmt; Vitest `faceVideo.test.ts` 5 (strip helpers); Playwright mocked `face-video.spec.ts` 3 (1 new: into the strip, before / after, reorder, kept, out by drag and ×, Esc, the copies, a From date); tsc, ESLint, Prettier.

## Face video: dated days in your order; Faces report full width (ADR-077, ADR-068) (2026-12-21)

- Asked for: "I want to be able also to change the order of the dated photos by drag and drop. For the faces with no name report O want you to use bigger thumbnails and use the whole screen".
- Dated days drag among themselves (mouse events, as the strip); the order is saved (`Picks::day_order`, `FaceVideoPicksDto::day_order`) and the video follows it; a new day goes in after the last earlier one (`in_user_order`). **Back to date order** clears it. `moveDay`, `dateOrder` in `faceVideo.ts`.
- Report → Faces uses the whole width (`.screen.report-wide`), and the faces with no name are 128 px (were 64).
- Tests, run here (Windows): Rust `face_video` unit 12 (1 new), `face_video_tests` 5, app 187, clippy `-D warnings`, fmt; Vitest 220 (1 new: moveDay, dateOrder); Playwright mocked `face-video.spec.ts` 4 (1 new: drag dated days, kept, can't go in the strip, back to date order) and `face-report.spec.ts` (full width, 128 px faces); tsc, ESLint, Prettier.
- Then: "face report should sort the pictures by date with the no date first": each group's faces (and Not grouped) are sorted by date, no date first (`byDate` in `faceReport.ts`; groups stay biggest first). Vitest `faceReport.test.ts` 5 (1 new), Playwright `face-report.spec.ts` 2 (checks the order), tsc, ESLint, Prettier.

## Version 0.16.0 (2026-12-22)

- Version 0.16.0 everywhere (Cargo.toml and Cargo.lock, both package.json files, tauri.conf.json, the mock, SPEC's example) and its release notes: the face video (PR #153, ADR-077) and the bigger, date-ordered faces with no name in Report → Faces (ADR-068).
- A minor version for a new feature. No schema change (still v26): 0.15.0 to 0.16.0 open the same library.
- 0.15.4 was published on 2026-12-22 (it had stayed a draft since 2026-12-19).

## Face report: Show picture and Back to report (ADR-068) (2026-12-22)

- Asked for: "in the face report want to add show picture where that face is and back to report".
- Each face with no name has **Show picture**: its whole photo over the report, the face outlined, with the file name and date (`FacePicture.tsx`). **Back to report** or Esc comes back with the ticks, the name being typed and the groups as they were.
- UI only: no Rust, schema or dependency change.
- Then: "befor I commit a face I need a 2 seconds wait to be able to undo": Name and Not a face save after 2 seconds, with Undo (or Esc). Not grouped now keeps its ticks when a face left over from a group joins it.
- Tests, run here (Windows): Playwright mocked `face-report.spec.ts` 4 (2 new), Vitest, tsc, ESLint, Prettier. CI green on Windows and macOS (PR #155). Not yet confirmed on a real library.

## Version 0.16.1 (2026-12-22)

- Version 0.16.1 everywhere, and its release notes: Show picture, Back to report and the 2 seconds to undo in Report → Faces (PR #155, ADR-068).
- No schema change (still v26): 0.15.0 to 0.16.1 open the same library. No new dependency.
- 0.16.0 was published on 2026-12-22.

## Face report: small faces are grouped too (ADR-068) (2026-12-22)

- Asked for: "how can we regroup the 16207 faces that are not grouped?" They were under Name and find's 60 px minimum, so never compared.
- `group_unnamed` compares every face kept (40 px and up), up to 30,000 (was 8,000), at 60% alike or Name and find's setting when stricter. `Embedding::cosine` sums eight at a time (the owner's 16,244 faces: 6.4 s to 2.6 s, release build).
- Reading the small faces again from the originals was tried on a sample and dropped: hardly better (ADR-068).
- On the owner's library (read-only trial): 14,015 of 16,244 faces in 1,759 groups.
- No schema or dependency change.
- Tests, run here (Windows): Rust `face_store_tests` 18 (1 new, 1 changed), `face_video_tests` 5, safety audit, `ai::` unit tests, app tests, clippy `-D warnings`, fmt; Vitest 221; Playwright mocked `face-report.spec.ts` 4; tsc, ESLint, Prettier. CI not run yet; not yet tried in the app.

## Face report: Not grouped runs newest first (ADR-068) (2026-12-22)

- Asked for: "can we order the pictures that are non grouped faces by date desc?"
- Not grouped is sorted newest first, faces with no date last (`byDateNewest`). Inside the groups: still oldest first, no date first. UI only.
- Then: "for the non grouped faces I would like to have the name entry box after two lines of photos": the box is after two lines (`useFacesPerLine`) and sticks to the top while the rest scrolls. The groups keep theirs at the end.
- Tests, run here (Windows): Vitest, Playwright mocked `face-report.spec.ts` 5 (1 new), tsc, ESLint, Prettier.

## Version 0.16.2 (2026-12-22)

- Version 0.16.2 everywhere, and its release notes: small faces grouped, Not grouped newest first with its name box after two lines (PR #157, CI green on Windows and macOS, ADR-068).
- No schema change (still v26): 0.15.0 to 0.16.2 open the same library. No new dependency.
- 0.16.1 was published on 2026-12-22.

## Import: photos imported before are not read again (2026-12-22)

- Asked for: "why is the import so slow". Measured on the owner's import of 19 new photos: 2 min 10 s of 3 min 35 s went on reading the 177 photos already imported, from the card and the drive.
- `recover_items` reads files already at the destination only for assets being copied when there is one destination. With two it still reads them all, now with progress and Stop.
- New photos are still read back twice after copying (unchanged).
- No schema or dependency change.
- Tests, run here (Windows): `ingest_tests` 26 (2 new), the other suites that import (`auto_import`, `browse`, `fingerprint`, `library_writes`, `render`, `source_safety`, `watch`), safety audit, clippy `-D warnings`, fmt. Not yet timed on a real card.

## Version 0.16.3 (2026-12-22)

- Version 0.16.3 everywhere, and its release notes: photos imported before are not read again when importing to one destination (PR #158, CI green on Windows and macOS). Not timed on a real card yet.
- No schema change (still v26): 0.15.0 to 0.16.3 open the same library. No new dependency.
- 0.16.2 was published on 2026-12-22. On the owner's PC Avast ended its unsigned installer on the first, silent run; it installed when the owner ran it.

## New photos are searched for faces after an import (ADR-040) (2026-12-22)

- Asked for: Layla's face video stopped at December 18. The photos of December 19 to 21, imported on December 22, had never been searched for faces: a search only ran when asked. Offered to do it after each import; "Build it".
- `scan::enqueue_imported` queues an import's photos not searched yet when On-device AI and Recognise faces are on; the app calls it when the import ends. Not for added folders or the CLI. Faces still have to be named by the user.
- No schema or dependency change.
- Tests, run here (Windows): `ingest_tests` 27 (1 new), `face_store_tests` 18, app tests, safety audit, clippy `-D warnings`, fmt; Vitest, Playwright mocked `faces.spec.ts`, tsc, ESLint, Prettier.

## Version 0.16.4 (2026-12-23)

- Version 0.16.4 everywhere, and its release notes: new photos are searched for faces after an import (PR #161, CI green on Windows and macOS). Not tried with a real import yet.
- No schema change (still v26): 0.15.0 to 0.16.4 open the same library. No new dependency.
- 0.16.3 was published on 2026-12-23.

## Help: how to match faces and aircraft (2026-12-23)

- Asked for by the owner. Tools → Help had one short topic for faces and one for aircraft, and nothing on the Faces report, the face video, Add route or Flight matching.
- Now five face topics (find faces, name many at once, find one person, make a face video, a day missing from the video) and six aircraft topics (read, review, ask an online AI, find what is still to identify, add the flight and route, match flights outside Keepsake). Tagging photos has a topic of its own.
- Text only (`app/ui/src/help.ts`): no other change to the app, no schema or dependency change.
- A new unit test fails when a button or menu that Help names is renamed in the app but not in Help.
- Tests, run here (Windows): Vitest, `help.spec.ts` (Playwright), tsc, ESLint, Prettier.

## Version 0.16.5 (2026-12-23)

- Version 0.16.5 everywhere, and its release notes: Help topics on matching faces and aircraft (PR #163, CI green on Windows and macOS).
- No schema change (still v26): 0.15.0 to 0.16.5 open the same library. No new dependency.

## The primary face: who a photo is mostly of (2026-12-23)

- Asked for by the owner (ADR-078): at most one primary face a photo, nobody when it is too close to call. ★ in the viewer, with Make primary, Make secondary and Choose the primary face automatically; By face: right-click a person → Show where they are the primary face. A Help topic.
- Worked out from stored face data; the owner's choices are in `recipes/primary-faces.json`. No schema change (still v26), no new dependency.
- The first plan (faces much smaller than the biggest are secondary) was counted on the owner's library first and dropped: about 1 % of the faces.
- The cut-off (1.2) comes from counts, not from looking at the photos. The owner tried it on their own library on 2026-12-23 and said the choices look right.
- Fixed on the way: in the viewer, Esc did nothing after a face's menu closed; it works again.
- Tests, run here (Windows): 7 unit tests, safety audit, `face_store_tests` 19 (1 new), app tests, clippy, fmt, Vitest, Playwright (the 13 face and viewer specs, 117 tests), tsc, ESLint, Prettier.

## Version 0.16.6 (2026-12-23)

- Version 0.16.6 everywhere, and its release notes: the primary face, and Esc after a face's menu (PR #164).
- No schema change (still v26): 0.15.0 to 0.16.6 open the same library. No new dependency.
- 0.16.4 was published on 2026-12-23.

## Don't know them: strangers off the faces with no name (2026-12-23)

- Asked for by the owner (ADR-079): **Don't know them** in Report → Faces (with the 2 seconds to undo) and in the viewer's face menu; the viewer can put them back.
- Such a face is hidden in the catalog, as "not a face" is; which ones are people is in `recipes/strangers.json`. No schema change (still v26), no new dependency.
- They still count as faces of their photo for the primary face and the face video.

## Face video: primary face only, or all photos (2026-12-23)

- Asked for by the owner (ADR-078, amended): the video uses the photos in which the person is the primary face by default; **All photos** takes the rest too. Kept per person. The window says how many days are left out.
- A day's photo chosen by hand and the film strip are kept either way. No schema change, no new dependency.

## Pictures of pictures, and when the original was taken (2026-12-23)

- Asked for by the owner (ADR-080): **Report → Pictures of pictures** finds likely ones, to confirm or dismiss, with the original's date (a year, a month or a day). The inspector marks one by hand. A Help topic.
- Found from the camera (a scanner) and the photo analysis already stored; no photo is read. Answers are in `recipes/pictures-of-pictures.json`. No schema change (still v26), no new dependency.
- On the owner's library: 2,045 scans and 115 other likely photos. These are counts; how many are right has not been checked.

## Face video: photos with no date in between the dated days (2026-12-23)

- Asked for by the owner (ADR-077): a photo with no date can be dragged in between two dated days, not only into the film strip. The place is saved. A drag held at the edge of the days scrolls them.
- Kept in the saved order of days; 0.16.6 and older skip such photos. No schema change, no new dependency.

## Photos with no date, sorted by who and how old (2026-12-23)

- Asked for by the owner (ADR-081): **Report → No date** has each person's photos with no date (by primary face) from younger to older, in 6 age bands; people together; and the rest by what they look like. Ticked photos can be put in another band or dated. A Help topic.
- The image model already installed estimates the ages, on this computer. Measured on 616 dated faces of the owner's library: of two photos in different bands, the later is in the later band 76 % of the time. Not checked by eye on the photos with no date.
- **Show picture** (a button on each photo, or a double-click) opens the whole photo, with names, keywords, AI tags, rating, label, comment and date to edit beside it; **Edit tags and names…** edits the ticked photos together.
- Ages are in `recipes/face-ages.json`. No schema change (still v26), no new dependency, no new model.

## A person's video by year, burst videos, and the Duplicates screen (ADR-082) (2026-12-25)

- **Core:** `face_video::plan` (one a year, one year; typed dates first), `Picks::mode/year/month`; `bursts` (finding, `motion`, `render`), `Sequences::shots`; the face video's encoder takes any even size.
- **App/UI:** `burst_list`, `burst_photos`, `burst_video_make/status/cancel`; `BurstVideosScreen`; Pictures, Year and Time of year in the face video window; Duplicates in three parts that scroll apart, with the picture and `PhotoEditor`; Hide not kept is now Hide duplicates, also on the Duplicates screen.
- **Apart by test:** duplicate choices do not change which photos a burst has, and making its video leaves the choices as they were.
- Tests, run here (Windows): Rust core unit 399, `burst_tests` 2, `face_video_tests` 8, `ai_tests` 21, face store 20, prints 1, safety 2 and 2, app 201; Vitest 229; Playwright mocked 271; clippy, fmt, tsc, ESLint and Prettier clean.
- Not done: a video from a real burst (only the blending was measured on real pairs), macOS, CI.

## Duplicates: one moment, no chains, the user decides (ADR-083) (2026-12-25)

- **Core:** `duplicates::linked` needs 3 seconds (or the user's setting) and a cosine of 0.98, never two known aircraft; `group_indexes` groups only photos that are all alike; `stale` groups for "not kept" marks with nothing kept beside them; `MetadataService::keep_of_group` (one or more).
- **App/UI:** `ai_duplicates` and `ai_duplicate_day` take `seconds`; `ai_keep_of_group` replaces `ai_pick_keeper`; Taken within slider, Keep tick-boxes, clicking only shows, Take these marks off.
- Checked read-only on the owner's library: 21 December 2026 none, 12 September 2026 3 pairs of 109 photos at 3 seconds.
- Tests, run here (Windows): core unit 401, `ai_tests` 21, aircraft 57, bursts 2, face video 8, safety 2 and 2, app 201; Vitest 231; Playwright ai, bursts, help and a11y; clippy, fmt, tsc, ESLint and Prettier clean. macOS and CI not run.

## Burst videos held steady (ADR-084) (2026-12-25)

- **Cause of the jerky video:** a DRO bracketing series (three files a press) taken for a burst; in real bursts, the camera's wobble.
- **Core:** `bursts::burst` counts files of one exact time once; `inputs` gives times; `bursts::steady::views`; `motion::moved` and `between` with a `View`; `render::Plan` reads all photos first, then makes the frames.
- **App/UI:** `burst_video_make` takes `steady`; Hold it steady tick-box; progress in percent.
- Run on Windows only; macOS and CI not run. The look of the carried-on edges is for the owner to judge.

## Burst videos that look natural (ADR-085) (2026-12-25)

- **Cause:** plane and scenery were bent as one sheet; edges were made up; light and zoom changed from photo to photo. Found on stills of the owner's burst of 7 June, with the owner's leave.
- **Core:** `bursts::points` (the same points in two photos, and which move together), `bursts::layers` (the subject cut out, two stiff layers, light, zoom, the frame's place, a check of itself); `bursts::render` uses them when steady, else `bursts::motion` as before; `bursts::steady` now shows less instead of carrying edges on.
- **App/UI:** texts only. Unticking Hold it steady still gives whole photos.
- Checked on 22 real bursts by making hidden photos again (ADR-085). About a third of the aircraft bursts tried were made in layers; the others as before, a little closer.
- Run on Windows only; macOS and CI not run.

## Several bursts in one video, and in reverse (ADR-086) (2026-12-25)

- **Core:** `bursts::render::make` takes a list of bursts and writes them one after the other through one encoder, a burst of another shape whole in the frame; `bursts::reversed`.
- **App/UI:** `burst_video_make` takes `bursts` (each with its photos left out) and `reverse`; tick-boxes in the list, a strip to drag them in order, **Make one video of these**, **Play in reverse**. What is left out of a burst is kept while another one is open.
- Tests, run here (Windows): bursts unit 27, `burst_tests` 3, `face_video_tests` 8, safety 2, app 202; Vitest 233; Playwright bursts, help and a11y; clippy, fmt, tsc, ESLint and Prettier clean.
- Not done: a video of several of the owner's own bursts, macOS, CI.

## Burst videos: the plane keeps its nose (ADR-085) (2026-12-25)

- **Cause:** where no photo showed what is behind the plane, its shape ended at the box of the points found on it; a smooth nose has none.
- **Core:** `bursts::layers::cut_out` looks three times (`differs`, `stays`, `spread`, `agreed`). Test `the_smooth_nose_belongs_to_the_plane` fails with the earlier code.
- Checked on 43 other real bursts by numbers and outlines (ADR-085).
- Not done: seen by the owner in a video, macOS, CI. In the burst of A7402571 some scenery still goes along behind the tail, as before.

## Several bursts in reverse: the whole video backwards (ADR-086) (2026-12-25)

- **Cause:** Play in reverse ran each burst backwards but left the bursts in their order, and was only beside the single burst.
- **Core:** `bursts::all_reversed`. **UI:** Play in reverse beside Make one video of these; the strip's numbers show when each burst plays.
- **Speed** there too, with 1.5× and 2× (`render::SPEEDS`); `with_a_frame` keeps a quick burst as fast as asked.
- Not done: seen by the owner in a video, macOS, CI.

## Burst videos: a sound under them (ADR-087) (2026-12-25)

- Asked for by the owner: **Sound** beside Speed and Play in reverse, for one burst or several: five built-in recordings of planes (CC0) or a file of the user's, a volume, and Listen.
- **Core:** `bursts::sound` (`Track::read`, `fit`, `sample`, `join`), `render::make` takes a sound, `Ffmpeg::finish_with_sound`. **App:** `burst_sound_sample`; `burst_video_make` takes `sound`.
- No new dependency, no schema change.
- Not done: heard by the owner, macOS, CI. The recordings were measured, not listened to.

## Version 0.17.0 (2026-12-25)

- Version 0.17.0 everywhere, and its release notes: burst videos with sound (PR #168), stricter duplicates, the No date and Pictures of pictures reports, Don't know them, and the new choices in the face video (PR #167).
- No schema change (still v26): 0.15.0 to 0.17.0 open the same library. No new dependency.

## Face video: the dates entered for photos with no date (ADR-082) (2026-12-25)

- Asked for by the owner: in the video of a photo a day, the photos with no date are sorted by the date typed for them, and show it.
- **Core:** `face_video::plan::with_typed`. **UI:** the date under each photo in the panel, the film strip and between the days, and in its details.
- No schema change, no new dependency.
- Not done: seen by the owner, macOS, CI.

## Version 0.17.1 (2026-12-25)

- Version 0.17.1 everywhere, and its release notes: the face video sorts photos with no date by the date entered, and shows it (PR #170).
- No schema change (still v26): 0.15.0 to 0.17.1 open the same library. No new dependency.

## Database backups (ADR-088) (2026-12-27)

- Asked for by the owner: back up the database, not the photos; how many to keep and how often are in Settings.
- **Core:** `library_backup` (`make`, `clean`, `due`, `to_remove`, `prepare_restore`, `finish_restore`) and `[library_backup]` in `config.toml`. **App:** `library_backup.rs`, a clock thread and five commands; a prepared restore is finished before the library is opened. **UI:** Settings → Database backup, a notice when one is missed, a Help topic.
- Tried on the owner's library, read-only: backed up to a trial folder and restored into a scratch copy, everything the same (both removed afterwards).
- No schema change, no new dependency.
- A new real-app test (backup, restore, restart) found that a restarted Keepsake was ended with the old one on Windows; it now restarts itself (`restart.rs`).
- After the owner tried it (the two backups could not be told apart): both are on the Backup screen, which starts with a choice between **Photos and videos** and **Database only**; every button and heading names its kind; Settings only links there.
- Not done: used by the owner, macOS, CI.

## Version 0.17.2 (2026-12-27)

- Version 0.17.2 everywhere, and its release notes: database backups (PR #172, ADR-088).
- No schema change (still v26): 0.15.0 to 0.17.2 open the same library. No new dependency.

## Sharper face and burst videos (2026-12-27)

- Asked for by the owner: better video quality; this is the first step of the plan (ADR-089).
- **Core:** `render::film` (which picture of a photo, sharp reading, the camera's colours on a developed RAW, HD colours, an encoder for finished videos), used by `face_video::render` and `bursts::render`. Bursts are at 60 a second. **UI:** Size, HD or 4K, in both.
- Old and new videos were made from the owner's photos through a copy of the database and compared by numbers; all trial files were removed or are outside the repository.
- No schema change, no new dependency.
- Tried by the owner in a test copy: good. Merged as PR #174, CI green on Windows and macOS.

## Aircraft videos over the years (2026-12-27)

- Asked for by the owner; the third step of the video plan (ADR-090). On `feat/aircraft-videos`, which starts from the sharper videos.
- **Core:** `aircraft_video` (one picture of each aircraft, year or day; the best photo; lined up; the line of text; the user's picks), `AircraftReport::photos_of`. **App:** eight commands. **UI:** Tools → Aircraft videos, `useDragOrder`. Help.
- Tried on a copy of the owner's database, numbers only; trial files are outside the repository.
- Asked for after the first try: links to the photos not used (no date, two registrations), and Back to aircraft videos. New library filter `two_registrations`.
- The first Mac check failed: our FFmpeg for macOS cannot write text, so a Mac's videos had no line under the pictures. macOS now draws it (`core_text.rs`). Checked by the Mac tests only; nobody has looked at one on a Mac yet.
- No schema change, no new dependency.
- Merged as PR #175, CI green on Windows and macOS.

## Version 0.18.0 (2026-12-28)

- Version 0.18.0 everywhere, and its release notes: aircraft videos (PR #175, ADR-090), sharper face and burst videos (PR #174, ADR-089).
- No schema change (still v26): 0.15.0 to 0.18.0 open the same library. No new dependency.

## The sidebar tree by subject (2026-12-28)

- Asked for by the owner: a tree to explore the photos with no aircraft and no people (ADR-091). On `feat/subject-tree`.
- **Core:** `Tags::subject_tree`, search filter `subject`. **App:** `subjects_tree`. **UI:** By subject, drop to correct, Help.
- **Country, city and place name** (asked for by the owner the same day, ADR-092): three fields in the inspector, for the whole selection, kept as `Place|…` keywords. Not done: filling them in from GPS.
- Tried on a copy of the owner's database, numbers only.
- No schema change, no new dependency. PR #177.

## Version 0.18.1 (2026-12-28)

- Version 0.18.1 everywhere, and its release notes: By subject (ADR-091), country, city and place name (ADR-092), both PR #177.
- No schema change (still v26): 0.15.0 to 0.18.1 open the same library. No new dependency.

## When the graphics card hangs (2026-12-29)

- Reported by the owner: Read aircraft failed twice with a GPU error (ADR-094). On `fix/gpu-hang`.
- Cause: the graphics card hung (recorded by Windows), and Keepsake kept using it, so every later photo failed. Now the models are loaded again on the processor and the photo is read again.
- No schema change, no new dependency.

## Old failures of Read aircraft (2026-12-29)

- Reported by the owner: after all photos of a folder were read, the window still said 8 could not be. Those had failed earlier, on a graphics card that hung, and had been accepted or dismissed since. On `fix/old-read-failures`.
- A failed read no longer counts once the photo has been reviewed after the read was asked for (`scan::status`). A read asked for again that fails still does.
- No schema change, no new dependency.

## Animals named like people (2026-12-29)

- Reported by the owner: photos of monkeys they had tagged were not in By subject. The keywords were `People|monkey` and `People|Animals`, and the tree leaves out photos of people. On `fix/animals-in-tree`.
- Such names now count as the animal, under Animals (ADR-091). No keyword is changed.
- No schema change, no new dependency.

## Version 0.18.2 (2026-12-29)

- Version 0.18.2 everywhere, and its release notes: Keepsake goes on with the processor when the graphics card hangs (PR #179, ADR-094), and an old failed read is not told again once the photo is reviewed (PR #180). Animals named like people are under Animals in By subject (PR #181, ADR-091).
- No schema change (still v26): 0.15.0 to 0.18.2 open the same library. No new dependency.

## A better choice of face for the face video (2026-12-29)

- The second step of the video plan (ADR-093). On `feat/face-choice`, which starts from `fix/gpu-hang`.
- **Core:** `face_video::look`, `like`, `light`. **UI:** a mark and **Leave them out** for small faces, **Even out the light**, Fits its neighbours. Help.
- Tried on a copy of the owner's database, numbers only, for the two most photographed people: a third to a quarter of the days use another photo, the pose changes 13% less from picture to picture, and the steps in brightness (measured for one of them) are less than half as big. Finding the photos takes 2 to 6 seconds.

## Not a face in Name and find (2026-12-29)

- Asked for by the owner: a hand was found as a face, and the Name and find window had no way to say so. On `feat/not-a-face`.
- **Not a face** is now there for the picked face, and for those clicked among the faces found; 2 seconds to undo.
- No schema change, no new dependency.

## Face video: soft photos shown smaller (2026-12-29)

- The owner found the old photos much worse than the new ones, and chose this from three samples (ADR-093). On `feat/face-choice`.
- **Show soft photos smaller**, on by default. A photo a year now takes a sharp photo of another month before a blur of the usual one.
- No schema change, no new dependency.

## Location report (2026-12-29)

- Asked for by the owner: a report by country, city and place (ADR-095). On `feat/location-report`, which starts from `feat/face-choice`.
- Report → Location: a tree with counts and dates, from the places typed in the inspector; every line opens its photos; Find; Export to CSV….
- No schema change, no new dependency.

## Match faces (2026-12-29)

- Asked for by the owner: new photos of people already named had to be named one at a time (ADR-096). On `feat/match-faces`, which starts from `feat/location-report`.
- Tools → Match faces: every face with no name compared with everyone named, by person; click the wrong ones, confirm one person or everyone, 2 seconds to undo.
- A notice after an import's face search, and a way there from Report → Faces.
- No schema change, no new dependency.

## Names (2026-12-29)

- Asked for by the owner: a list of all names, each in a box to correct, changed in every photo's tags (ADR-097). On `feat/names`, which starts from `feat/match-faces`.
- Tools → Names: correct one or several names, or join two spellings of one person; 2 seconds to undo; finished by itself if Keepsake is closed half way.
- No schema change, no new dependency.

## Add route and Flightradar24's pace (2026-12-29)

- Reported by the owner: "Flightradar24 asks to slow down". Add route now asks once each 6.5 seconds, pauses the whole list when asked to, and holds a photo until its flights can be known (ADR-098). On `fix/add-route-pace`.
- No schema change, no new dependency.

## Version 0.19.0 (2026-12-29)

- Version 0.19.0 everywhere, and its release notes: Names (ADR-097), Match faces (ADR-096), the location report (ADR-095), Not a face in Name and find, and a better choice of photo in face videos (ADR-093), all in PR #183; and Add route at Flightradar24's pace (ADR-098, PR #184).
- No schema change (still v26): 0.15.0 to 0.19.0 open the same library. No new dependency.

## Flight matching: a scroll bar each for the flights and the pictures (2026-12-29)

- Reported by the owner: the picture grid could not be scrolled. The picture panel was pinned beside the list, so a grid taller than the window was cut off until the list's end. Review now fills the window, and its dates, flights and pictures each scroll by themselves, at any window width. On `fix/flight-matching-scroll`.

## Flight matching: missing details (2026-12-29)

- New tab, Missing details (ADR-099): save the aircraft photos with no flight number, From, To or airline as a CSV file with blanks, and fill only those blanks from the completed file. On `feat/flight-blanks`, on top of `fix/flight-matching-scroll`.

## Split one name into several people (2026-12-30)

- Tools → Names → Split… (ADR-100): the faces under one name, sorted by who they look like, each group given its own name. The batch of faces with ticks moved from the Face report to `FaceBatch.tsx`, used by both. No schema change, no new dependency. On `feat/split-person`, on top of `feat/flight-blanks`.

## Version 0.20.0 (2026-12-30)

- Version 0.20.0 everywhere, and its release notes: splitting one name into several people (ADR-100), missing flight details (ADR-099) and the scroll bars in Flight matching, all in PR #186.
- No schema change (still v26): 0.15.0 to 0.20.0 open the same library. No new dependency.

## Burst videos: even steps (2026-12-30)

- Reported by the owner: one burst video jittered. Photos were moved to the nearest video frame, so at 7, 8 or 9 photos a second some steps were shorter than others. Held steady, each photo is now at its exact time (ADR-101). On `feat/burst-timing`. No schema change, no new dependency.
- Tried and dropped the same day: AI pictures in between (RIFE), and holding the plane as one stiff thing.

## Bursts: copies of one press (2026-12-30)

- Reported by the owner: one aircraft's burst video stood still, then jumped. The camera had saved every press three times (DRO bracketing), with whole seconds only. Such copies are now told by their pictures and count once (ADR-102): 15 of the owner's 1,006 bursts are no longer offered. On `feat/burst-copies`, on top of `feat/burst-timing`. No schema change, no new dependency.

## Place locations (2026-12-30)

- Asked for by the owner: locations on the map from the country, city and place names typed, except for home. Tools → Place locations looks each place up once at OpenStreetMap, on a click; the owner accepts, corrects or skips each; Save writes catalog and sidecars (ADR-103). On `feat/geotag`, on top of `feat/burst-copies`. No schema change, no new dependency.

## Places: address, public or private, rename (2026-12-31)

- Asked for by the owner. Edit… on a place in Tools → Place locations gives it an address, makes it public or private (home is private until changed), and renames it on every photo and video that has it, with the other places of its city if wanted (ADR-104). On `feat/geotag`. No schema change, no new dependency.

## Flickr groups (2026-12-31)

- Asked for by the owner. Report → Flickr → Groups downloads the groups they run or are a member of. The Upload to Flickr window then suggests groups for each public photo, learned from the owner's photos already in them, and puts the photo in those ticked once it is uploaded (ADR-105). On `feat/flickr-groups`, on top of `feat/geotag`. No schema change, no new dependency. Tried with a stand-in for Flickr, not with a real account.

## Spots within a place (2026-12-31)

- Asked for by the owner: Pearson Airport stays one place, and each photo can say where in it. A Spot field in the inspector offers the place's own list; Spots… in Tools → Place locations edits it; Report → Location counts them (ADR-106). On `feat/place-spots`, on top of `feat/flickr-groups`. No schema change, no new dependency.

## Places: confirm an address (2026-12-31)

- Asked for by the owner: an address OpenStreetMap does not know can be confirmed by the user, with or without coordinates (ADR-107). Also fixed: a long address pushed the buttons of Place locations out of their box. On `feat/confirm-address`, on top of `feat/place-spots`.

## Places: see a place's photos (2026-12-31)

- Asked for by the owner: in Tools → Place locations, the number of photos beside a place opens them, and so does a spot's name; Back to place locations returns to the same place, with what was unticked still unticked. On `feat/place-photos`, on top of `feat/confirm-address`.

## Version 0.21.0 (2026-12-31)

- Version 0.21.0 everywhere, and its release notes: Place locations (ADR-103, 104, 107), spots (ADR-106), Flickr groups (ADR-105) and repeated copies in bursts (ADR-102) in PR #189, and even steps in burst videos (ADR-101) in PR #188.
- No schema change (still v26): 0.15.0 to 0.21.0 open the same library. No new dependency.

## Places listed by country and city (2026-12-31)

- Asked for by the owner ("can we sort the locations by country, city, ...it is hard to find anything now"): Tools → Place locations lists the places by country, then city, then place name, each with how it stands. Find a place filters by any words of its names, address or spots, whatever the accents. List by what to do next brings back the lists by what each place needs. On `feat/places-by-country`, after 0.21.0.

## A spot's own coordinates (2026-12-31)

- Asked for by the owner ("I want to add coordinates to spots"): in Tools → Place locations → Spots…, each spot can have coordinates, and Save puts its photos there instead of at the place's location (ADR-108). On `feat/spot-coordinates`, on top of `feat/places-by-country`.
- Kept in the library's `recipes/spot-locations.json`. No schema change, no new dependency.

## Version 0.22.0 (2026-12-31)

- Version 0.22.0 everywhere, and its release notes: places listed by country and city, and a spot's own coordinates (ADR-108).
- No schema change (still v26): 0.15.0 to 0.22.0 open the same library. No new dependency.
- Fixed: in Edit… on a place, the box that gives the city's other places the new city too was ticked at first, so correcting one place moved them all. It is off until ticked.

## Location in Flickr uploads (2026-12-31)

- Asked for by the owner: the upload window has **Location as tags** and **Location in the description** (ADR-109). A public place gives its spot, name, city, province and country, and coordinates in the description. A private one gives only its city, province, country and what it is called, such as Home, which Edit… on the place can change.
- Photos of private places are sent without the location their camera saved. Before, a photo from home whose camera saved a location went out with it.
- On `feat/location-tags`, on top of `feat/spot-coordinates`, for the release after 0.22.0. No schema change, no new dependency.

## Place and spot boxes: a simple drop-down (2026-12-31)

- Reported by the owner: a picked spot did not stay in its box, and a wrong one could not be changed. The boxes used the browser's own list, which offers only names that match what the box already has, and the box went blank until every photo was saved.
- Country, City, Place name and Spot now have the app's own list (`PickField`): a click shows every name, picking one saves it, and the box shows it from then on.
- Checked in the real app on Windows with a throwaway library. On `feat/location-tags`; macOS through CI.
- The spot that would not save had a `/` in its name (Runway 23/5): no keyword can have one, and the refusal was not shown. A `/` in a place or spot is a `-` now, also in the lists and coordinates kept before, and a refused save says why under its box. The slash is not allowed instead because 0.22.0 could not read a library with such a keyword.

## Flickr's map (2026-12-31)

- Uploaded photos go on Flickr's map at the spot's or place's coordinates (ADR-110): **Show on Flickr's map** in the upload window, and **Put photos on the map** in Report → Flickr for those uploaded before. Never those of a private place. Tried by the owner on a real account: the map was right.

## Version 0.23.0 (2026-12-31)

- Version 0.23.0 everywhere, and its release notes: location in Flickr uploads and on Flickr's map (ADR-109, ADR-110), and the place and spot drop-downs.
- No schema change (still v26): 0.15.0 to 0.23.0 open the same library. No new dependency.
