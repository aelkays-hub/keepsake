# Data safety

Keepsake's first rule: **original media is never modified, moved or deleted.** Edits go to XMP sidecars, JSON recipes or new files. This page lists every place Keepsake's own code writes to disk, what it writes, where, and the test that covers it.

`crates/keepsake-core/tests/safety_audit_tests.rs` keeps the list complete. It scans the non-test code of every crate for anything that can write to disk:
- creating, writing, renaming, deleting or copying files and folders;
- opening a database;
- an FFmpeg output.

It finds the function each one is in, and fails unless a row below names that file and that function. It also fails if a test named here does not exist.

## Sources are never written

A **source** is a camera card or folder being imported, a folder added in place (Folders screen, `keepsake add-folder`) except as an import destination (below), or a library volume marked read-only (an archive disc, a locked drive). Nothing writes to a source. A folder added in place is always recorded read-only, so its sidecars go to the library's mirror, and adding it never runs the writable-volume probe below.

The tests ask the operating system to refuse every write to the source first: a deny ACL on Windows, `chmod a-w` elsewhere (`common::readonly::deny_writes`). An attempted write therefore fails loudly instead of being noticed afterwards. Then they compare every file's bytes, size and modification time, and the folder listing, with before.

| Proof | What runs against the locked source |
|---|---|
| `source_safety_tests.rs::a_card_is_only_read_by_everything_that_reads_a_card` | card scan for the import window, card thumbnails, the import pre-check, probing (ExifTool and ffprobe), an import to two drives, the same import again, an import stopped and resumed, card recognition |
| `source_safety_tests.rs::a_read_only_library_volume_is_only_read` | cataloguing with probing, every thumbnail, preview and proxy, the viewer's full-size pictures (LibRaw for RAW) and video facts, rating, label, comment, keywords and time shift (their sidecars go to the library's mirror), verify, backup, catalog rebuild |
| `add_folder_tests.rs::a_write_locked_folder_is_added_rated_and_scanned_again` | adding a folder in place, rating and commenting every item, scanning it again |
| `add_folder_tests.rs::a_folder_is_catalogued_in_place_and_never_written_to` | adding a folder (with a Lightroom sidecar) and rating an item: the folder's files and listing are exactly as before |
| `cli_tests.rs::add_folder_catalogues_in_place_and_writes_nothing_into_the_folder` | `keepsake add-folder`, twice |
| `ingest_tests.rs::source_mounted_read_only_is_never_written` | an import, twice (quick-diff then a full hash) |
| `rebuild_tests.rs::read_only_volume_is_never_written` | a catalog rebuild |
| `render_tests.rs::card_items_get_thumbnails_without_touching_the_card` | card thumbnails |
| `rebuild_tests.rs::originals_are_never_modified` | edits on a writable volume: only sidecars appear beside originals |

The sidecar tools follow the same rule:
- **ExifTool** is only ever asked to read (`-stay_open` with read arguments). Keepsake writes XMP itself.
- **FFmpeg** writes only to the output path it is given, always a temporary file in the rendition cache.
- **LibRaw** writes its picture to standard output (`-Z -`).

## Every write, by where it goes

### Import destinations (the two drives an import copies to)

Copies are written to a hidden temporary name, verified by BLAKE3 and only then renamed into place. Nothing partial ever has a final name.

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/ingest/copy.rs` `writer` `finalize` `remove_if_exists` | creates `.<name>.keepsake-partial-<session>`; renames it to the final name after verification; removes its own temporaries | `ingest_tests.rs::two_destinations_copy_verify_catalogue_and_report_safe` `ingest_tests.rs::cancel_finishes_the_current_file_and_leaves_no_partial_files` `ingest_tests.rs::rename_retries_then_fails_cleanly` |
| `crates/keepsake-core/src/ingest/mod.rs` `destination_volume` | creates the destination folder if missing. A folder added in place may be an import destination (a card copied into `E:\Pictures` by year, month and day): the import only adds new files and the folders for them, never changes or removes what is there, and the folder stays read-only for sidecars (they go to the library's mirror). A destination inside or holding a folder already in the library is refused | `ingest_tests.rs::refuses_unsafe_destinations` `auto_import_tests.rs::a_card_lands_in_year_month_day_folders_of_the_added_folder` `auto_import_tests.rs::a_destination_inside_an_added_folder_is_refused` |
| `crates/keepsake-core/src/ingest/mod.rs` `recover_items` | after a crash, finishes a verified temporary's rename, or sets an unverified one aside | `ingest_tests.rs::crash_mid_copy_then_resume` `ingest_tests.rs::crash_after_rename_then_resume` `ingest_tests.rs::process_killed_mid_copy_then_resumed` |
| `crates/keepsake-core/src/ingest/mod.rs` `verify_asset` | moves a final file that fails re-verification aside, under a hidden name (never deleted) | `ingest_tests.rs::final_file_failing_verification_is_moved_aside` `ingest_tests.rs::persistent_verify_mismatch_never_renames` |
| `crates/keepsake-core/src/library.rs` `probe_volume` | creates and deletes one hidden empty file, `.keepsake-probe-<id>`, at the root of a destination or a library volume being added, to learn whether it is writable and case-sensitive. Never on a source being imported. On a locked volume the create fails and the volume is recorded read-only | `source_safety_tests.rs::a_read_only_library_volume_is_only_read` `rebuild_tests.rs::read_only_volume_is_never_written` |

### Beside originals on writable library volumes: XMP sidecars only

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/metadata.rs` `write` (`SidecarJob::write`, called by `sync_sidecars` and, four at a time, by `edit_many`) · `crates/keepsake-core/src/xmp/sidecar.rs` `write_atomic` | `<original>.xmp` (rating, label, comment, keywords, capture time and shift, …), written to a temporary and renamed. For read-only or offline volumes it goes to the library's mirror (`sidecars/<volume>/…`) instead | `xmp_tests.rs::atomic_write_and_read_back` `rebuild_tests.rs::originals_are_never_modified` `batch_edit_tests.rs::many_items_are_edited_in_batches_and_reach_their_sidecars` `cli_tests.rs::shift_time_writes_xmp_and_catalog_only` `tools.spec.ts::time shift writes the XMP sidecars and leaves the originals alone` |
| `crates/keepsake-core/src/ai/suggest/camera_raw.rs` `send_to` | Send to Camera Raw (ADR-070, and each RAW of a batch, ADR-076): Camera Raw's own `<stem>.xmp` beside a RAW (`DSC00001.xmp` for `DSC00001.ARW`), written to a temporary and renamed, only when no such file is there or the one there is Keepsake's own and untouched (the `keepsake:CameraRawFrom` mark and no other `crs:` property). Settings saved by Camera Raw or Lightroom, and files that are not XMP, are never overwritten; on a folder that cannot be written it falls back to the preset. The RAW itself is never opened for writing | `camera_raw_tests.rs::a_raw_gets_camera_raws_own_sidecar_and_the_original_is_untouched` `camera_raw_tests.rs::settings_saved_by_camera_raw_or_lightroom_are_never_overwritten` `camera_raw_tests.rs::a_raw_on_a_card_that_cannot_be_written_gets_the_preset` |
| `crates/keepsake-core/src/ai/suggest/camera_raw.rs` `write` | A Camera Raw preset in `Adobe/CameraRaw/Settings/Keepsake/` under the user's config folder (`%APPDATA%` on Windows, `~/Library/Application Support` on macOS), written to a temporary and renamed: for one photo the one `Keepsake suggestion.xmp`, replaced each time; for a batch (ADR-076) one `Keepsake - <file name>.xmp` per photo that needs a preset. Never beside a photo | `camera_raw_tests.rs::a_jpeg_gets_the_preset_and_nothing_is_written_beside_it` `camera_raw_tests.rs::settings_saved_by_camera_raw_or_lightroom_are_never_overwritten` `camera_raw_tests.rs::a_batch_gives_each_raw_its_sidecar_and_each_other_photo_its_own_preset` |
| `crates/keepsake-core/src/ai/suggest/camera_raw.rs` `remove_batch_presets` | **Deletes** the previous batch's presets before a new batch (ADR-076): only files named `Keepsake - *.xmp` directly in `Adobe/CameraRaw/Settings/Keepsake/`, which only Keepsake writes. `Keepsake suggestion.xmp`, any other preset there, sub-folders, photos and sidecars are never touched | `camera_raw_tests.rs::a_new_batch_replaces_the_last_batchs_presets_and_keeps_the_rest` |

### The library folder

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/library.rs` `create` `register_volume` `write_json_atomic` `write_bytes_atomic` | `library.json`, `volumes.json`, the `recipes/` and `sidecars/` folders; every JSON or TOML file is written to a temporary and renamed | `cli_tests.rs::init_creates_a_library_and_makes_it_the_default` `ingest_tests.rs::two_destinations_copy_verify_catalogue_and_report_safe` |
| `crates/keepsake-core/src/catalog/mod.rs` `open` `open_in_memory` | `catalog.db` (SQLite, WAL); the in-memory catalog writes nothing to disk | `catalog_tests.rs::opens_file_catalog_in_wal_mode_and_migrates_once` `catalog_tests.rs::case_sensitive_volume_allows_case_variants` |
| `crates/keepsake-core/src/catalog/mod.rs` `delete_files` | deletes `catalog.db` and its `-wal`/`-shm` for `rebuild-catalog --fresh` (the catalog is a cache of media plus sidecars) | `cli_tests.rs::rebuild_catalog_restores_search_results` |
| `crates/keepsake-core/src/cards.rs` `save` `record_import` `forget` | `cards.json` (the card memory), and a forgotten card's entry | `watch_tests.rs::trusted_card_imports_then_reports_nothing_new` `watch_tests.rs::forgetting_a_card_keeps_the_library` `cli_tests.rs::presets_and_cards_are_managed_from_the_cli` |
| `crates/keepsake-core/src/presets.rs` `save` `delete` | `presets.json` | `cli_tests.rs::presets_and_cards_are_managed_from_the_cli` `viewer.spec.ts::settings: import presets can be deleted and created` |
| `crates/keepsake-core/src/history.rs` `record` | `history.json` (backup and verify runs) | `history.rs::records_newest_first_and_finds_last_good_verify` `cli_tests.rs::backup_is_incremental_and_verified` |
| `crates/keepsake-core/src/report.rs` `write_csv` | the library report as a CSV file, only at the path the user chose in the save dialog or with `keepsake report --csv` (never inside a photo folder unless chosen there) | `report_tests.rs::csv_has_every_breakdown_with_unknown_groups` `cli_tests.rs::report_counts_items_once_and_every_copy_per_drive` |
| `crates/keepsake-core/src/report.rs` `write_flights_csv` | the flight report (Report → Flights → Export to CSV…) as a CSV file, only at the path the user chose in the save dialog | `aircraft_tests.rs::the_flight_report_lists_each_flight_photographed_once` |
| `crates/keepsake-core/src/report.rs` `write_places_csv` | the location report (Report → Location → Export to CSV…, ADR-095) as a CSV file, only at the path the user chose in the save dialog | `report_tests.rs::the_location_report_counts_by_country_city_and_place_and_its_rows_open_them` |
| `crates/keepsake-core/src/ai/aircraft/fins.rs` `write_csv` | the fin table (Settings → Read aircraft → Fin numbers → Export to CSV…, ADR-052) as a CSV file, only at the path the user chose in the save dialog | `aircraft_tests.rs::the_fin_table_is_filled_from_photos_already_tagged` |
| `crates/keepsake-core/src/report.rs` `write_aircraft_csv` | the aircraft report (Report → Aircraft → Export to CSV…) as a CSV file, only at the path the user chose in the save dialog | `report_tests.rs::the_aircraft_csv_has_the_totals_and_every_table` |
| `crates/keepsake-core/src/flights/export.rs` `write_text` | the export for flight matching (Tools → Flight matching → Export…, `keepsake flights export`, ADR-075) and the photos with missing details (Missing details → Save as CSV…, ADR-099) as a CSV file, only at the path the user chose: written to `<name>.csv.part` beside it, then renamed over it (the part file is removed if the rename fails). The photos are only read, through ExifTool | `flight_match_tests.rs::export_csv_round_trips_with_its_summary` `flight_match_tests.rs::export_reads_the_capture_time_as_the_camera_wrote_it` |
| `crates/keepsake-core/src/face_video/mod.rs` `save_picks` | the user's picks for a person's face video (ADR-077: days left out, photos chosen, dates, time per day) as JSON in the library's `recipes/face-videos/<name>-<hash>.json`: written to a `.json.tmp` beside it, then renamed over it. Photos are never written | `face_video_tests.rs::picks_remove_days_choose_photos_and_are_saved` |
| `crates/keepsake-core/src/face_video/render.rs` `ffmpeg_args` `finish` `finish_with_sound` `close` `abandon` | the face video (ADR-077): FFmpeg encodes frames from its standard input into `<name>.mp4.part` beside the path the user chose in the save dialog (`-y` overwrites only that part file), which is renamed to the chosen path once complete. Stopped or failed, the part file is **deleted** (only that part file). The photos are only read (their preview, else their full-size picture in the cache) | `face_video_tests.rs::the_video_is_made_and_a_stopped_one_leaves_nothing` |
| `crates/keepsake-core/src/bursts/render.rs` `make` | a burst's video (ADR-082), with a sound under it if the user chose one (the row below), through the face video's encoder (the row above): `<name>.mp4.part` beside the path the user chose in the save dialog, renamed to it once complete, and only that part file **deleted** when stopped or failed. A RAW's embedded picture is read by ExifTool into a temporary file in the cache. The photos are only read, and no duplicate choice is written | `burst_tests.rs::the_video_is_whole_and_smooth_and_a_stopped_one_leaves_nothing` `burst_tests.rs::duplicates_and_bursts_do_not_change_one_another` |
| `crates/keepsake-core/src/bursts/sound.rs` `join` | a burst's video with sound (ADR-087): FFmpeg writes the finished `<name>.mp4.part` with the sound into `<name>.mp4.part.part` beside it (`-y` overwrites only that file), which is renamed to the path the user chose. Both part files are **deleted**, also when it fails. The user's sound file or video is only read | `burst_tests.rs::a_sound_goes_under_the_video` |
| `crates/keepsake-core/src/aircraft_video/mod.rs` `save_picks` | the user's changes to an aircraft video (ADR-090: photos chosen, left out, the order, time per picture) as JSON in the library's `recipes/aircraft-videos/<name>-<hash>.json`: written to a `.json.tmp` beside it, then renamed over it. Photos are never written | `aircraft_video_tests.rs::picks_are_saved_for_each_choice_of_aircraft` |
| `crates/keepsake-core/src/aircraft_video/captions.rs` `draw` | the lines of text of an aircraft video (ADR-090), as a subtitle file in the cache's `.tmp` for FFmpeg to draw; **deleted** once drawn, also when it fails | `aircraft_video_tests.rs::the_video_has_every_plane_in_the_same_place_and_its_line` |
| `crates/keepsake-core/src/aircraft_video/render.rs` `make` | an aircraft video (ADR-090), through the face video's encoder: `<name>.mp4.part` beside the path the user chose in the save dialog, renamed to it once complete, and only that part file **deleted** when stopped or failed. The photos are only read | `aircraft_video_tests.rs::the_video_has_every_plane_in_the_same_place_and_its_line` |
| `crates/keepsake-core/src/ai/faces/primary.rs` `save` `delete` | the user's choices of primary face (ADR-078: photo id and the face's box, or nobody) as JSON in the library's `recipes/primary-faces.json`: written to a `.json.tmp` beside it, then renamed over it. **Delete all face data** deletes that file (only it). Photos are never written | `face_store_tests.rs::a_persons_photos_are_told_apart_by_the_primary_face` |
| `crates/keepsake-core/src/ai/faces/names.rs` `save_unfinished` | a change of a person's name under way (ADR-097: the old and new name and the photo ids) as JSON in the library's `recipes/name-changes.json`: written to a `.json.tmp` beside it, then renamed over it; deleted (only it) once every photo is done. The photos' own files are never written, only their sidecars | `face_store_tests.rs::a_corrected_name_is_corrected_everywhere`, `a_change_of_name_cut_short_is_finished` |
| `crates/keepsake-core/src/face_video/mod.rs` `move_picks` | a renamed person's face video picks saved under the new name (as `save_picks`), then the one file under the old name deleted | `face_store_tests.rs::a_corrected_name_is_corrected_everywhere` |
| `crates/keepsake-core/src/ai/faces/strangers.rs` `save` `delete` | the faces marked "Don't know them" (ADR-079: photo id and the face's box) as JSON in the library's `recipes/strangers.json`: written to a `.json.tmp` beside it, then renamed over it. **Delete all face data** deletes that file (only it). Photos are never written | `face_store_tests.rs::people_the_user_does_not_know_leave_the_list_and_can_come_back` |
| `crates/keepsake-core/src/ai/prints.rs` `save` | the user's answers in Report → Pictures of pictures (ADR-080: photo id, yes or no, and when the original was taken) as JSON in the library's `recipes/pictures-of-pictures.json`: written to a `.json.tmp` beside it, then renamed over it. Photos, sidecars and capture dates are never written | `prints_tests.rs::scans_and_photographed_prints_are_offered_until_answered` |
| `crates/keepsake-core/src/ai/faces/age.rs` `change` `delete` | how old the primary face of photos with no date looks, and the band the user put it in (ADR-081: photo id, the face's box, years, band) as JSON in the library's `recipes/face-ages.json`: written to a `.json.tmp` beside it, then renamed over it; Delete all face data deletes it. Photos, sidecars and capture dates are never written | `undated_tests.rs::photos_with_no_date_are_sorted_by_primary_face_then_age` |
| `crates/keepsake-core/src/flights/import.rs` `copy_catalog` · `crates/keepsake-core/src/catalog/mod.rs` `snapshot_to` | importing flight matches (ADR-075) or filling in missing flight details (ADR-099: `catalog-before-flight-details-<time>.db`; then keywords, in the catalog and sidecars as any keyword edit): creates `<library>/backups/` and writes a consistent copy of the catalog there (`VACUUM INTO`, `catalog-before-flight-import-<time>.db`, a new name each time) before the import writes `flight_matches` in the catalog. For matches nothing else is written; the user's keywords, comments and sidecars are not touched | `flight_match_tests.rs::importing_backs_up_first_and_never_touches_the_user_s_entries` `flight_match_tests.rs::the_dry_run_writes_nothing_and_counts_everything` |
| `crates/keepsake-core/src/geotag.rs` `change` `save` `rename` `set_spots` · `crates/keepsake-core/src/catalog/mod.rs` `snapshot_to` | Tools → Place locations (ADR-103, ADR-104): what the place search found, what the user accepted or confirmed (ADR-107), and each place's address, privacy and spots (ADR-106), as JSON in the library's `recipes/place-locations.json`, and the spots' own coordinates (ADR-108) in `recipes/spot-locations.json`, and what private places are called on Flickr (ADR-109) in `recipes/place-labels.json` (all through `write_json_atomic`); before locations are saved, a copy of the catalog, `backups/catalog-before-place-locations-<time>.db`, and before a place is renamed, `backups/catalog-before-place-names-<time>.db`, or its spots change on photos, `backups/catalog-before-place-spots-<time>.db`. The locations then go in the catalog and the sidecars as any edit. Photos are never written | `geotag_tests.rs::accepted_places_are_saved_marked_and_come_back_and_the_photos_stay` `geotag_tests.rs::each_place_is_asked_once_and_home_never` `geotag_tests.rs::a_private_place_is_never_asked_and_its_spot_stays_in_the_library` `geotag_tests.rs::a_place_is_renamed_on_everything_that_uses_it` `geotag_tests.rs::a_place_has_spots_within_it_renamed_and_taken_off_on_its_photos_only` `geotag_tests.rs::a_spot_with_its_own_coordinates_puts_its_photos_there` |
| `crates/keepsake-core/src/flickr/map.rs` `pins` | Flickr's map (ADR-110): the uploaded photos to go on it, how each stands and where Flickr has it, `recipes/flickr-map.json` (through `write_json_atomic`). Photos are never written | `flickr_tests.rs::an_uploaded_photo_goes_on_the_map_and_one_of_a_private_place_never` |
| `crates/keepsake-core/src/flickr/groups.rs` `save` `wants` `settle` `write_csv` | Flickr groups (ADR-105): the groups downloaded and the user's photos in them (Flickr's ids, titles and tags), `recipes/flickr-groups.json`, and the groups ticked for each upload, `recipes/flickr-group-adds.json` (through `write_json_atomic`); the groups as CSV where the user says. Photos are never written | `flickr_tests.rs::the_groups_are_read_kept_and_gone_on_with` `flickr_tests.rs::an_uploaded_photo_goes_in_the_groups_ticked_for_it` |
| `crates/keepsake-core/src/metadata.rs` `save_recipe` `remove_recipe` | `recipes/<asset>/<recipe>.json` | `library_writes_tests.rs::recipes_are_written_and_removed_in_the_library_only` |
| `crates/keepsake-core/src/seed.rs` `seed` | a synthetic library (developers only, `keepsake dev seed`, refuses a non-empty library) | `browse_tests.rs::counts_and_pages_cover_the_whole_view_in_order` |

### Backup destinations

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/backup.rs` `copy_one` | each original and sidecar, through a verified temporary, renamed into place | `cli_tests.rs::backup_is_incremental_and_verified` `tools.spec.ts::backup copies and verifies, and both are in the history` |
| `crates/keepsake-core/src/backup.rs` `snapshot_library` `copy_tree` · `crates/keepsake-core/src/catalog/mod.rs` `snapshot_to` | `<backup>/.keepsake-library/`: a consistent copy of the catalog (`VACUUM INTO`) and the library files, built beside the old copy and swapped in | `cli_tests.rs::backup_is_incremental_and_verified` |
| `crates/keepsake-core/src/backup.rs` `remove_stale_temps` | deletes only its own `*.keepsake-partial-backup` files left by a stopped backup | `library_writes_tests.rs::a_backup_removes_only_its_own_unfinished_files` |

### Database backups (the folder chosen in Backup → Database only)

The library alone, never a photo or video (ADR-088). Each backup is built under a temporary name, checked, then renamed.

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/library_backup.rs` `make` `build` `copy_tree` `zip_tree` · `crates/keepsake-core/src/catalog/mod.rs` `snapshot_to` | `<folder>/<date time>/`: a consistent copy of the catalog (`VACUUM INTO`), the library's files, recipes and cards, `sidecars.zip` and `backup.json`; an unfinished one is removed | `library_backup_tests.rs::a_backup_is_whole_checked_and_listed` `library_backup_tests.rs::the_folder_must_be_connected_and_outside_the_library` |
| `crates/keepsake-core/src/library_backup.rs` `remove_partials` | deletes only this library's own unfinished backups | `library_backup_tests.rs::a_stopped_backup_leaves_nothing_and_a_crashed_one_is_cleared` |
| `crates/keepsake-core/src/library_backup.rs` `remove_backup` | after a new backup is in place, deletes the files Keepsake made in this library's older backups, beyond how many are kept; anything else in the folder stays | `library_backup_tests.rs::cleaning_removes_only_its_own_old_backups` |
| `app/ui/src-tauri/src/library_backup.rs` `library_backup_set` | makes the folder the user chose | `library-backup.spec.ts::starts with a folder to choose, daily, 7 days and 4 weeks` |

Restoring one writes only in the library folder:

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/library_backup.rs` `prepare_restore` `copy_tree` `unzip` `check_catalog` | `<library>/.restore/`: the backup unpacked, then read through (its catalog is opened read-only) | `library_backup_tests.rs::a_damaged_newer_or_foreign_backup_changes_nothing` |
| `crates/keepsake-core/src/library_backup.rs` `finish_restore` `rename` | at the next start, renames what is there to `<library>/backups/before-restore-<time>/` and the unpacked backup into its place, then removes `.restore/`. Nothing of the user's is deleted | `library_backup_tests.rs::restoring_puts_everything_back_and_keeps_what_was_there` `library_backup_tests.rs::a_swap_cut_short_anywhere_is_finished_at_the_next_start` |

### The rendition cache (thumbnails, previews, proxies; can always be made again)

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/render/cache.rs` `temp_path` `put_bytes` `put_file` `store_bytes` `store_file` `clear_temp` | renditions through `<cache>/.tmp`, renamed into `<kind>/<aa>/<hash>-<recipe>.<ext>`; leftover temporaries | `render_tests.rs::cache_paths_are_content_addressed` `render_tests.rs::the_service_renders_everything_once_and_reports_progress` `backfill_tests.rs::a_crash_mid_batch_loses_only_that_batch` |
| `crates/keepsake-core/src/render/cache.rs` `evict_to` (and `evict`, which calls it) | deletes cached renditions over the size limit, down to a target below it: previews and proxies before thumbnails, each least recently used first (never those of offline media); only files in the cache folder | `render_tests.rs::eviction_is_lru_and_keeps_offline_media`, `eviction_removes_previews_and_proxies_before_thumbnails_and_leaves_room` |
| `crates/keepsake-core/src/render/cache.rs` `fix_file` `move_source` (and `find`, `repair_names`, which call them) | when a source's key changes (its fingerprint is known, ADR-029/ADR-034), renames its cached renditions to `<kind>/<aa>/<new hash>-<recipe>.<ext>`; removes the old-named copy when one with the new name already exists. Only files in the cache folder; never a file another rendition row names | `fingerprint_tests.rs::thumbnails_made_before_the_fingerprint_follow_it_to_the_new_name` `fingerprint_tests.rs::a_thumbnail_already_made_under_the_real_key_wins` `fingerprint_tests.rs::a_crash_between_the_row_and_the_file_is_mended_on_the_next_look` `fingerprint_tests.rs::repair_names_mends_a_library_with_misnamed_thumbnails` |
| `crates/keepsake-core/src/render/cache.rs` `remove_files` | after the cache moved, deletes Keepsake's own sub-folders of the old cache folder, nothing else | `render_tests.rs::removing_an_old_cache_keeps_everything_that_is_not_ours` |
| `crates/keepsake-core/src/ai/install.rs` `download_checked` | the AI model (ADR-035): `curl` writes `<user cache>/keepsake/models/siglip2-b16-224/vision_model.part`, renamed to `vision_model.onnx` only if its BLAKE3 matches; a failed, cancelled or wrong download is deleted. Nothing outside that folder | `install.rs::a_file_that_does_not_match_is_not_kept` `install.rs::a_cancelled_download_leaves_nothing` |
| `crates/keepsake-core/src/ai/install.rs` `remove_model_at` (called by `remove_user_model`) | deletes the downloaded model file and a leftover `.part` beside it (Settings → Delete the downloaded model), nothing else | `install.rs::removing_the_model_deletes_only_it` |
| `crates/keepsake-core/src/ai/aircraft/built.rs` `install` `convert_file` | OpenSky's aircraft database (ADR-044), when the user asks for it: `download_checked` writes `<user cache>/keepsake/models/opensky-aircraft/aircraftDatabase-2024-04.csv` (kept only if its BLAKE3 matches), cut down to `aircraft-built.tsv` beside it (written to `aircraft-built.part`, renamed), then the CSV is deleted. Nothing outside that folder | `built.rs::the_database_is_cut_down_to_codes_registrations_and_dates` `install.rs::a_file_that_does_not_match_is_not_kept` |
| `crates/keepsake-core/src/ai/install.rs` `download_if_newer` | a national aircraft register (ADR-045), when the user asks: `curl` writes `<user cache>/keepsake/models/registers/<tc|faa>.part` and its response headers to `<tc|faa>.headers` (deleted once read), renamed to `<tc|faa>.zip` only when the server says the file changed; an unchanged, failed or stopped download is deleted. Nothing outside that folder | `install.rs::a_register_is_downloaded_only_when_it_changed_and_leaves_nothing_else` |
| `crates/keepsake-core/src/ai/aircraft/register.rs` `update` | deletes the downloaded `<user cache>/keepsake/models/registers/<tc|faa>.zip` once it is read (its aircraft go into the catalog's `aircraft_register`), nothing else | `install.rs::a_register_is_downloaded_only_when_it_changed_and_leaves_nothing_else` `aircraft_tests::a_national_register_gives_build_year_code_type_and_airline_and_puts_misreads_right` |
| `crates/keepsake-core/src/ai/aircraft/built.rs` `remove` | deletes the downloaded CSV and `aircraft-built.tsv` (and a `.part` beside them) through `remove_model_at` (Settings → Read aircraft → Build years → Delete it), nothing else | `install.rs::removing_the_model_deletes_only_it` |
| `crates/keepsake-core/src/render/card.rs` `card_thumbnail` `sweep` | `<cache>/card/`: thumbnails of items still on a card (never on the card); swept after a week | `render_tests.rs::card_items_get_thumbnails_without_touching_the_card` |
| `crates/keepsake-core/src/render/backfill.rs` `run` | creates the cache folder (thumbnails are written by `cache.rs` `store_bytes`) | `backfill_tests.rs::makes_thumbnails_in_batches_of_100_saving_the_position_after_each` |
| `crates/keepsake-core/src/render/service.rs` `run` | creates the cache folder | `render_tests.rs::the_service_renders_everything_once_and_reports_progress` |
| `crates/keepsake-core/src/render/still.rs` `ffmpeg_inputs` `picture` | a temporary FFmpeg segment list and scratch frame in the cache | `render_tests.rs::avchd_segments_are_joined_before_encoding` `render_tests.rs::video_poster_is_the_frame_at_ten_percent_and_follows_rotation` |
| `crates/keepsake-core/src/render/video.rs` `proxy_args` `make_proxy` `copy_camera_proxy` | FFmpeg encodes a proxy to a cache temporary (`-y` overwrites only that temporary); a camera's own H.264 proxy is copied in | `render_tests.rs::proxies_are_720p_h264_with_one_second_gops` `render_tests.rs::camera_sub_proxy_is_copied_when_h264_and_replaced_when_hevc` |

### The settings folder

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/settings.rs` `save` | `config.toml` | `cli_tests.rs::init_creates_a_library_and_makes_it_the_default` `tools.spec.ts::Open in runs the program set for the type; settings are saved` |
| `app/ui/src-tauri/src/prefs.rs` `settings_set` · `app/ui/src-tauri/src/state.rs` `set_library` `reload_settings` | creates the chosen cache folder | `tools.spec.ts::Open in runs the program set for the type; settings are saved` `app.spec.ts::first run creates a library` |

### The log folder (stays on this computer)

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-core/src/logs.rs` `create` `prune` · `app/ui/src-tauri/src/diagnostics.rs` `init` | one log file per run, the newest 10 kept, 10 MB each at most | `logs.rs::one_file_per_run_capped_and_pruned` `diagnostics.spec.ts::a crash is reported locally at the next start; the report has real facts` |
| `crates/keepsake-core/src/logs.rs` `install_crash_hook` `mark_crashes_seen` | `crash-<time>-<pid>.txt` when a panic happens; renamed `*.seen.txt` once the user has seen it | `cli_tests.rs::a_crash_writes_a_report_to_the_local_log_folder` `logs.rs::crash_files_are_found_and_marked_seen` |

### Developer and release tools

| Code | What it writes | Tests |
|---|---|---|
| `crates/keepsake-cli/src/commands/corpus.rs` `run_scan` `run_init_expected` | `corpus/manifest.json` and `corpus/expected.toml` (paths, sizes and hashes; no media) | `cli_tests.rs::corpus_scan_and_init_expected_write_only_their_own_files` |
| `crates/keepsake-cli/src/commands/renders.rs` `thumbnails` | appends failed files and errors to the `--failures-log` file the user names | `cli_tests.rs::renders_thumbnails_saves_batches_resumes_and_logs_failed_files` |
| `crates/keepsake-cli/src/commands/renders.rs` `bench` | copies a sample of media into a temporary library (the source is only read) | `cli_tests.rs::renders_bench_reports_items_per_minute` |
| `app/ui/src-tauri/src/lib.rs` `self_check` | `keepsake-app --self-check <file>` writes its JSON result where asked (the release smoke test) | `lib.rs::self_check_writes_its_report_where_asked` |

## Outside Keepsake's code

- **WebView2** (Windows) keeps its own browser data (cache, local storage) in `%LOCALAPPDATA%\dev.keepsake.app\EBWebView`. **WKWebView** (macOS) uses the system's equivalent.
- **The operating system's file dialogs** (Browse…) only return a path; they write nothing.
- **Open in** hands a file to another application, which may do anything it likes with it. Keepsake shows the file it is handing over and does not watch or change it.
