# Keepsake — Feature Specification

## System requirements

### Supported systems (fixed)

| | Windows | macOS |
|---|---|---|
| Operating system | Windows 11 | macOS 14 Sonoma or later |
| Processor | x64, or ARM64 (e.g. Snapdragon) | Apple Silicon (M1 or later); Intel Macs are not supported |
| Web view | WebView2 (part of Windows 11) | WKWebView (part of macOS) |
| AI on the GPU (optional) | DirectML: any DirectX 12 GPU; otherwise the CPU | Core ML |
| Installer | x64 and ARM64 (`setup.exe` and MSI) | Not yet: needs an LGPL FFmpeg build for Apple Silicon (ADR-005) |

- On Windows ARM64, RAW decoding runs the x64 LibRaw under emulation (LibRaw publishes no ARM64 binary), so RAW previews are slower there.
- Without a supported GPU, AI tagging runs on the CPU (about 120 ms per photo on a Ryzen 7 7735HS, against 80 ms on its integrated GPU) and video encoding falls back to software.

### Hardware (estimated, not yet measured)

These figures are estimates from how the app works; they have not been tested on low-end hardware. Measure them on a modest machine before quoting them as minimums.

| | Minimum | Recommended |
|---|---|---|
| Processor | 4 cores | 8 cores (Ryzen 7 7735HS class, or Apple M1 and later) |
| Memory | 8 GB | 16 GB, especially with AI tagging or the 4-clip player |
| Graphics | Integrated | Any DirectX 12 GPU, or Apple Silicon, for faster AI tagging and hardware video encoding |
| Disk for the app | About 1.2 GB, AI models included (measured) | |
| Disk for the library folder | The catalog (about 5 MB per 1,000 items, measured) and thumbnails; video without a camera proxy adds about 1–3 GB of proxies per hour of 4K | On an SSD |
| Display | 1280 × 800 | 1920 × 1080 or larger |

- Originals can stay on a slow drive or a NAS: only the library folder (catalog and thumbnails) benefits from an SSD.

### Measured (2026-11-26, Windows)

Keepsake 0.11.5 installed, running for 4 hours with background work on (thumbnails and AI), on the product owner's laptop: Ryzen 7 7735HS (8 cores, 16 threads), 27 GB of memory, integrated Radeon graphics, NVMe SSD, 3840 × 2160 screen. Library: 129,263 items (129,717 files).

| | Measured |
|---|---|
| Memory, Keepsake itself | 390–590 MB |
| Memory, with the web view and helpers (ExifTool) | 1.5–2.5 GB |
| Processor while busy in the background | about 1.5 cores of 16 (thumbnails and AI) |
| Install folder | 1.15 GB, of which the AI models are 526 MB and FFmpeg about 515 MB |
| Catalog | 618 MB (`catalog.db`), plus a backup of the catalog of about the same size before each upgrade |

- So 8 GB of memory leaves room for Windows and the app; 16 GB is comfortable with AI on.
- Not measured yet: a modest machine (4 cores, 8 GB), and macOS.

## MVP

The MVP ships a working camera-card ingest and a browsable, searchable library. No video editing, no cloud, no AI.

### Ingest
- Detect Sony camera cards (SD, CFexpress, and cameras that show their card over USB) on insert, recognise each card again by its file-system serial in any reader or slot, and show "N new items since last import". Cameras that only speak MTP are v1 (ADR-002).
- Optionally import cards marked as trusted automatically, with a saved preset (destinations, template, event).
- Or import **every** card by itself (Settings → When a card is inserted): new items go to one folder (e.g. a folder added in place, `E:\Pictures`) in a folder layout (default year › month name › day, `2026\October\2026-10-30\`), with missing folders made. The import window opens, shows where they are going, starts on its own, and closes itself 5 s after a good import (Keep open stops that; it stays open after a problem). A missing drive or a failed check stops it, with the reason.
- Preview new items (items not yet in the catalog) before importing; do not auto-import.
- Hash-verified copy to one or two user-chosen destinations using streaming BLAKE3.
- Re-read and verify every byte after copy; report card safe to format only after two verified destinations.
- Rename and file media by a user-configurable template (e.g. `{YYYY}/{MM}/{DD}/{camera}/{original}`).
- Preserve Sony sidecars and proxy files alongside their clips:
  - `PRIVATE/M4ROOT/CLIP/*.XML` sidecar with each XAVC clip.
  - `PRIVATE/M4ROOT/SUB/*` camera-generated proxy alongside each clip.
  - AVCHD `MPL`/`CLPI` playlist files alongside `BDMV/STREAM/*.MTS` segments.

### Folders already on disk
- Add a folder of existing photos and videos (Folders screen, the empty library's "Add a folder…", `keepsake add-folder`). It is catalogued where it is: nothing is copied, moved or changed, and nothing is written into the folder. Edits go to the library's mirrored sidecars. The folder is in the library (tree, Folders screen) as soon as it is added, and its items are saved 20 files at a time as they are read, so the tree and counts fill in while it runs. If the scan stops or fails, what was saved stays, and adding the folder again carries on from there without reading those files again. Only the start and end of each file is read while adding; each file's full fingerprint is made afterwards in the background, and the Folders screen shows how many files are left.
- Lightroom, digiKam and Keepsake `.xmp` sidecars in the folder are read (ratings, labels, keywords, dates).
- A Keepsake library or the thumbnail cache inside the folder is left out. A folder that overlaps one already in the library is refused.
- Progress, Stop (nothing is saved), and "Scan again" for new, changed and removed files.
- In the sidebar's folder tree, right-click a folder (or press the Menu key or Shift+F10) for **Show** and **Scan again**. Scan again on a folder inside an added folder reads only that folder and the folders in it: new and changed files there come in, files gone from there are removed, and the rest of the added folder is left as it is. The Folders screen shows the progress and outcome.
- Right-click an item in the grid, the details table or the viewer (or press the Menu key or Shift+F10 on the focused item) for **Show in Explorer** (Windows) or **Show in Finder** (macOS): it opens the folder holding the item's original file with the file selected. The same menu lists the item's **Open in** applications. With several items selected, it acts on the one right-clicked, and the selection stays. When the item's drive is not connected, Show is greyed out and the menu says **Drive not connected** with the drive's name. The original is only pointed at, never changed.

### Library views
- Layout: sidebar (Library, Calendar, Events, Volumes, Imports), main area, inspector, status bar. Light and dark themes follow the OS. Everything can be done from the keyboard.
- **Calendar view**: year → month → day drill-down, with item counts and cover thumbnails per cell; a day opens its grid. Only the months and days that have items (matching the filters) are shown, in date order; each day reads its weekday and number ("Sat 14").
- **Calendar tree** in the sidebar: Calendar → years → months → days, with counts (respecting the filters), plus "No date". Clicking a node opens that level (a day opens its grid). The arrow only opens or closes; with the keyboard, → opens or goes in and ← closes or goes up. The tree opens to wherever the calendar view is.
- **Folder tree**: a **By date / By folder** switch above the tree (remembered). By folder, the roots are the volumes (folders added in place, import destinations). Below them are their folders as on disk, each with the number of items in it and below that match the filters. Clicking a folder shows everything in it and its sub-folders. The Volumes list is hidden then, since the tree holds it. Same keys as the calendar tree.
- **Aircraft tree** (ADR-053): a third button, **By aircraft**. The tree is **airline › type › registration › year › month** (the aircraft report's drill-down, then each registration's years and months), each line with its photo count, A to Z at every step with **No airline named** (type, registration) last. Clicking a line opens exactly its photos, as the report's lines do (the filters are cleared; the counts are of the whole library). Same keys as the calendar tree.
- **Face tree** (ADR-053): a fourth button, **By face** (the four two by two). Person › year › month from the `People|<name>` keywords of confirmed faces, people A to Z; **Unnamed faces** last: the photos with a face that has no name (found, or only suggested; "not a face" left out), one node for now. Each node opens exactly its photos (the unnamed through the search filter `unnamedFaces`), as the aircraft tree does.
- **Subject tree** (ADR-091): a fifth button, **By subject** (the last one across). The photos and videos with no aircraft and no people: group (Animals, Nature, …) › subject › year › month; then **My keywords**, **Not sure** (the AI's guesses) and **No subject yet**. An item is under each of its subjects; the user's own keywords win over the AI's. Clicking a line opens exactly its photos. Photos dropped on a subject get it as keyword, in place of their own others of its group.
- **Place** (ADR-092): Country, City and Place name in the inspector, for the whole selection, kept as the keywords `Place|Country|…`, `Place|City|…`, `Place|Name|…` (one of each per item); suggestions are the places already used.
- **Place locations** (ADR-103): Tools → Place locations looks each of those places up at OpenStreetMap, once and on a click, and gives photos without a camera location the spot the user accepted, in the catalog and sidecar, marked as from the place. The screen lists the places by country, city and name, or by what each needs next, and finds one by typing. A place can have an address, looked up instead of its name, and be renamed on everything that uses it (ADR-104). A private place, as those with "home" in them are at first, is never sent; its location stays out of the sidecars and its name out of the suggested Flickr tags.
- **Confirm address** (ADR-107): where the search found nothing, or only the city, the user can say the address is right, with coordinates or without. Without them its photos get no location.
- **Spots within a place** (ADR-106): each place can have a list of spots, such as an airport's viewing points. The inspector's Spot field puts one on the selected photos as `Place|Spot|…`, beside the place. Spots… in Tools → Place locations adds, renames and removes them; Report → Location counts them. A spot can have its own coordinates, which its photos get instead of the place's (ADR-108).
- **Show its day** (ADR-062): in the aircraft tree, a photo's right-click menu has **Show its day** (Ctrl+D, ⌘D on a Mac): the sidebar switches to By date at the photo's year › month › day, the grid shows everything shot that day and the photo is selected. Then **Back to aircraft** (the same menu, or Ctrl+D again) brings back the aircraft tree as it was: its open lines, scroll position, the line that was open with its filters, and the photo selected. From photos opened from the aircraft report (its rows, drill-down lines and To fill in tiles) the same works whatever tree the sidebar shows, and Back to aircraft returns to those photos (ADR-063).
- **To fill in** (ADR-063): Report → Aircraft has two tiles with counts: **Nothing named** (aircraft photos with no airline, type or registration keyword) and **No flight** (photos from 1 January 2023 on with a registration and no flight, from or to keyword from Add route). Each opens its photos in the library, by date. A photo tagged there is counted out at once, marked **✓ done**, and leaves the grid when another photo is selected or the viewer closes (so more keywords can be added to it first); the same in every report and Ask grid (ADR-065).
- **Ask in plain English** (ADR-064): type a question in the search box ("KLM 747s from summer 2024 without a registration", "aircraft with nothing named since 2023") and click **Ask** (Ctrl+Enter, ⌘↩). It is understood on this computer (dates, seasons, "last year", stars, videos, aircraft, "without …", the library's own keyword, camera and airport names); if words are left and an AI is set up for Tag with AI, the question, today's date and the library's tag, camera and lens names (never a photo) go to it. The photos open in the grid under **Ask › “question”** with what it was understood as; Show its day and **Back to your question** (Ctrl+D) work from them.
- **Drop to tag** (ADR-059): drag selected photos from the grid onto a line of either tree. On a named airline, type or registration, the keywords the line names replace the photos' others of those kinds (the rest are kept). On a person, the photos become that person's only: a photo with one face has it confirmed as them, other people's confirmed faces on the photos lose their name, and `People|<name>` replaces the other `People|…` keywords. A label follows the pointer; Esc or releasing elsewhere does nothing.
- **Grid view**: virtualized thumbnail grid (TanStack Virtual) that stays smooth at 300,000 items. Multi-select by mouse and keyboard: Ctrl/⌘-click, Shift-click, a tick-box on each tile (shown on hover), **Select** mode in the toolbar (a plain click adds or removes; All, None; Esc leaves it), and dragging a rectangle across the grid (Ctrl/Shift or Select mode adds to the selection; the grid scrolls near its edges). Sort by capture time and more. Items on offline drives show their cached thumbnail with an offline badge. Thumbnails come in **Small, Medium and Large** (a switch in the toolbar, or + and − in the grid; remembered). Large tiles use the 1024 px thumbnail.
- **Details view**: virtualized table with sortable columns: name, date, camera, lens, type, size, duration, rating.
- **Inspector**: metadata, rating (1–5), colour label, comment and keywords, written to XMP. Every edit (rating, label, comment, keywords) applies to the whole selection. With several selected, the edit fields show what they share: one rating, label or comment, or "Mixed"; keywords on all of them, then keywords on some with "n of m" and a + to put one on all.
- **All metadata** (inspector, collapsible): every tag ExifTool reads from the item's file (EXIF, GPS, the camera's maker notes, XMP, file facts), grouped, with a filter and Copy, and a JPEG/RAW switch for pairs. Read only when open; the file is only read.
- **Import window**: opens when a Sony card is inserted. It shows new items grouped by day, one tile per asset with a live thumbnail, plus select all/none, a preset or destination and template, a second-destination toggle, a pre-check (space, same-disk rule, example name), progress with Stop, and the safe-to-format result.

### Metadata and search
- Ratings (1–5 stars), colour labels, free-text comments stored in XMP sidecars.
- Search by date range, camera model, lens, media type (photo / video / raw), minimum rating, and free text, from a search bar above the grid.
- Batch time-shift: pick a reference photo, enter the time it really was, preview the offset on the selection, then write the corrected `DateTimeOriginal` to the XMP sidecars (never to the original file). Ctrl+T.

### Viewer
- Full-screen viewer (Enter or double-click; Esc closes, F for full screen). Arrows move through the selection, or through the whole view when one item is selected. Rating and label keys work in the viewer.
- Photos: the preview fits the window. A **zoom bar** under the picture (Fit, −, a slider from Fit to 400%, +, 100%, and the zoom level), the + and − keys and the mouse wheel (around the pointer) zoom; Z or a click switch between Fit and 100%. Zoom uses a full-size picture (JPEG, HEIF, and RAW decoded by LibRaw), made in the background half a second after a photo opens, so zooming is quick; an upright JPEG is used as it is. Zoom and pan move the picture without re-laying out the page, so they keep up with the wheel and slider. Drag or arrows pan.
- RAW + JPEG pairs are one item, with a JPEG | RAW toggle (R).
- **Information panel** (the Info button at the top right, or I): a panel on the right of the viewer with the item's key facts (date and time, camera, lens, exposure, ISO, focal length, duration and frame rate for video, dimensions, file size, location), then every tag ExifTool reads from the file, grouped, with a filter and Copy (the same list as the inspector's All metadata). It follows the item as you move through the viewer, and for a RAW + JPEG pair it shows the file chosen with JPEG | RAW. The picture's area shrinks to make room; Fit and zoom use the room that is left. Shown or hidden is remembered on this computer. An item on an unplugged drive shows what the catalog knows, with a note.
- Video: the proxy with a scrub bar, Space to play, `,` and `.` to step one frame, J and L to jump a second, and the timecode of the frame on screen (start timecode + position, drop-frame aware).
- Renditions for every asset: 256 px and 1024 px thumbnails, a 2560 px preview (never enlarged), and for video a 720p H.264 proxy (or the camera's H.264 SUB proxy). They are made in the background in this order: on screen, then recent imports, then the rest. Work pauses on battery and during imports. The cache has a size limit, and renditions of offline drives are always kept. When it is nearly full, thumbnails are kept before previews and video proxies, and background work makes thumbnails only; opening a photo or video makes its preview or proxy. Thumbnails alone of a camera JPEG come from the small preview the camera stores in the file, so the whole file is not read. Background fingerprints wait while thumbnails are being made. Speeds are in `docs/PERFORMANCE.md`.
- Video playback via camera-generated proxies or app-generated H.264 proxies (webviews cannot decode XAVC HS 10-bit or AVCHD natively).

### Backup and verification
- Backup screen: choose a destination, run an incremental verified backup with progress and Stop, and see every backup and verify in a history (`<library>/history.json`), with the last verification date per destination.
- The Backup screen starts with a choice: **Photos and videos**, or **Database only**. Settings → Backups leads to each.
- **Database backup** (Backup → Database only): the library alone (catalog, sidecars, recipes; no photo or video) copied to a chosen folder, by itself once a day or once a week, or with **Back up database now**; each copy is checked. Kept: the newest of each of the last 7 days, then one a week for 4 weeks; made once a week: the last 7 weeks, then one a month for 4 months (the numbers can be changed). **Restore…** goes back to one after a restart and keeps the database as it was in the library's `backups` folder. A missed backup is said once (ADR-088).
- Verify any previously imported destination or backup on demand (re-hash, compare against catalog).
- Visual report of missing, corrupt, or mismatched files.

### Library report
- Tools → **Report**: how many photos and videos the library holds and the disk space they take, from the catalog alone (no media file is read, so unplugged drives count too).
- Totals (photos, videos, files, size) and one table at a time, broken down by **year, month, day, camera, lens, file type or drive**. Each row: photos, videos, items, files and size (exact bytes on hover). Unknown dates, cameras, lenses and extensions are one **Unknown** group, listed last. Dates are newest first; the others most items first.
- A RAW+JPEG pair is one photo; its files and size count both halves (and sidecars). A file copied to several drives (backups, a second import destination) counts once, except in the **Drive** table, which shows every copy on each drive. File types and drives show items only (no photo/video split); a pair counts under both of its file types.
- Each row's name opens its items in the library grid, with no other filters, so the grid holds the row's item count: a year, month or day; the undated items; one camera or lens (exact name) or the items without one; the items with a file of that type; the items on a drive. The heading reads **Report › Year 2024**, and **Report** goes back to the same table.
- Click a column's heading to sort by it (numbers most first, text A–Z); click again to turn it over. Unknown stays last.
- **Export to CSV…** writes every breakdown to one file (UTF-8 for Excel; raw bytes and a readable size). `keepsake report` prints the same and `--csv` writes the file.

### Aircraft report
- Tools → **Report** → **Aircraft** (ADR-043): photos tagged Airplane or with a keyword under Aircraft, and the airlines, types and registrations named on them (keywords typed, or found by Read aircraft and accepted; reads waiting for review are counted apart).
- It opens on a drill-down, **Airline › Type › Registration**: each airline with its photos, its types under it, and their registrations, each with its count; a line opens exactly its photos. Photos naming none at a step are kept apart ("No type named"), and open too: the photos with no keyword of that kind.
- Totals: aircraft photos and distinct shots (copies of one picture in other folders once); photos naming an airline, a type, a registration; how many airlines, types and registrations; reads waiting.
- Photos by year (all, naming something, and **Not named**: naming no airline, type or registration). A year opens its aircraft photos naming nothing; its count does too; ▸ opens it out into months, and a month into days, each with its count of photos naming nothing, each opening them (ADR-067). One table at a time, **Airlines**, **Types** or **Registrations**, most photos first, with Find: photos, different registrations, up to three airlines and types, first and last day seen. A row's name opens its photos; **Report** goes back to the same table.
- Every column sorts when its heading is clicked, as in the library report (Undated stays last).
- **Export to CSV…** writes the totals and all three tables.

### Flight matching

- **Missing details** (Tools → Flight matching): the aircraft photos with no flight number, From, To or airline as a CSV file, one line per photo with its id, what is known, and a blank for what is missing; the completed file fills those blanks as keywords after a preview, and never changes a value a photo has (ADR-099).
- **Export for flight matching** (Tools → Flight matching): one CSV row per photo from 2010 on (aviation photos only by default) with its capture time exactly as the camera wrote it, sub-seconds, offset, camera serial, lens, focal length, GPS, registration, fin, airline, type, keywords and caption, for a process outside Keepsake to match against historical flight data. Originals are only read; a summary at the end.
- **Import flight matches**: a CSV keyed by photo id; a dry run first, a catalog copy before writing; results kept in fields of their own, never over the user's registration, keywords or caption (a disagreement is a conflict for review); importing again replaces only the photos in the file.
- **Review**: filter by status and decision; accept one candidate or reject all; on request, add the route keywords of accepted matches (they flow to Flickr).

### Face report
- Tools → **Report** → **Pictures of pictures** (ADR-080): scans, and photos of prints, framed photos and album pages. **To check** offers likely ones (from a scanner, or by the stored photo analysis; no photo is read), **Confirmed** holds those that are and **Not one** those that are not. Under each is a box for **when the original was taken**: a year, a month or a day. Several can be ticked and answered at once. The inspector marks any photo by hand. Kept in the library's `recipes/pictures-of-pictures.json`; the photo, its sidecar and its own date never change, and the calendar still uses the photo's own date.
- Tools → **Report** → **No date** (ADR-081): the photos with no date. On the left, each person who is the **primary face** (ADR-078) of some; their photos go from younger to older in six bands (**Baby or toddler**, **Child**, **Teenager**, **Young adult**, **Adult**, **Older adult**), by how old the face looks to the installed image model. The ages are looked at once, in the background, with **Stop**. **Show picture** (or a double-click) shows the whole photo, and **Back to report** returns to the same place. Beside it the photo is edited: the name of each face, keywords, AI tags, rating, label, comment and when it was taken. **Edit tags and names…** does the same for all ticked photos, a name being for the main face of each. The edits go to the catalog and the sidecars, as in the inspector. Ticked photos are put in another band (**Put in…**, **As they look**) or given the date they were taken (**Set date**: a year, a month or a day), and then come first under **Dated by you**. **People together** has the photos of named people with no primary face, by who is in them; **Nobody named** the rest, grouped by what they look like. Kept in the library's `recipes/face-ages.json` and `recipes/pictures-of-pictures.json`; the photo, its sidecar and its own date never change.
- Tools → **Report** → **Faces** (ADR-068): everyone named in a `People|<name>` keyword (by Name and find, by dropping photos on a name, or by another app), A to Z, with the **photos** they are in (counted as the face tree counts them) and their **faces named** (confirmed). Every column sorts when its heading is clicked. A name opens exactly that person's photos; **Report** goes back to the face report.
- **Faces with no name**: how many, in how many photos (found, or only suggested for someone; "not a face" left out). **Show these photos** opens them, as the face tree's Unnamed faces does; a photo named there leaves the grid when you move on (ADR-065).
- The unnamed faces are put into **groups that look alike** (each face's likeness to the group's average face, at least 60%, or Name and find's own setting when that is stricter; one face of a photo per group), biggest group first, ten at a time. A group's face crops are all ticked: untick those that are not the person, type a name (names used before are offered) and click **Name**: each ticked face is confirmed as that person and its photo's sidecar and keywords follow, as naming one face does. One face a photo is named. **Not a face** hides the ticked faces for good. Small faces are compared too (Name and find leaves them out), up to 30,000 faces at once. Faces like no other are listed under **Not grouped**, newest first (no date last), unticked, to tick by hand; the name box is after the first two lines of faces and stays in view while the rest scrolls. **Group again** groups what is left.
- **Don't know them** takes the ticked faces off the list as strangers (ADR-079): never listed, suggested or found again, but still faces of their photo. In the viewer (P) they have a grey dotted box, and the face's menu puts them **back with the faces with no name**. Kept in the library's `recipes/strangers.json`.
- **Name**, **Don't know them** and **Not a face** wait **2 seconds** before saving, with **Undo** (or Esc) beside them: undone, nothing is saved and the ticks and the name stay. Leaving the report first saves at once.
- **Show picture** under a face shows the whole photo it is from over the report, that face outlined, with its file name and date. **Back to report** (or Esc) comes back to the report as it was: the ticks, a name being typed, the groups and the place on the page.
- Originals are never changed: names go to the XMP sidecars.

### Primary face
- Each photo has at most one **primary face** (ADR-078), who it is mostly of: the most prominent by its size, its place in the picture and whether it looks at the camera. When two are too close to call, as in a posed group, nobody is. The other faces are secondary.
- The viewer's faces (P) mark it with ★. A face's menu: **Make primary**, **Make secondary** (nobody is), **Choose the primary face automatically**. The user's choice always wins; it is kept in the library's `recipes/primary-faces.json`.
- By face: right-click a person → **Show where they are the primary face** opens only those photos.

### Face video
- **Make a face video…** (right-click a person in By face, or Face video… in the Face report; ADR-077): one photo of the person for each day they were photographed, oldest first, lined up on the eyes, as a 1080 × 1080 MP4 (2160 × 2160 with **Size** 4K; ADR-089) with a short blend between days and no sound (a soundtrack is planned).
- **Its choice of photo** (ADR-093): of a day's photos nearly as good as the best, the one posed most like those beside it. Faces so small that they will look soft are marked and can be left out together. **Even out the light** (on at first) lessens the flicker between dark and bright days.
- **Use**: **Primary face only** (the default) takes only the photos in which the person is the primary face (ADR-078), and says how many days that leaves out; **All photos** takes the others too. A photo the user chose for its day or put in the film strip is always used. Kept per person.
- Keepsake picks the best photo of each day on this computer: alone in the picture first, then facing the camera, upright, big, sharp and well lit (from the face data and the thumbnail; no new model).
- The window shows a tile per day. Click a day to use another of its photos or leave it out; From / To limit the dates; a slider sets the time per day (0.05–2 s, default 1 s). The picks are saved for the person in the library's `recipes/face-videos/`.
- **Dated days** are in date order until the user drags one to another place; the order is saved and the video follows it, with new days going in by date. **Back to date order** undoes it.
- **Photos with no date** are in a panel of their own (copies of one picture shown once), sorted by the date the user typed for them (ADR-080, ADR-081), oldest first, then those with none by file name; the date is shown under each, there, in the film strip and in between the days. Only those the user drags into the **film strip** beside it go in the video, in the strip's order, before the first dated day; the order is saved. Drag within the strip to reorder, back to the panel (or ×) to take one out. Keepsake does not guess the strip's order. A From date leaves them out. One can instead be dragged **in between two dated days** (or from the strip to there): it plays in that place, is in or out by the dates with the dated day before it, and stays after that day on **Back to date order**.
- **Make video** asks where to save it and makes it in the background, with progress and Stop. Originals are never changed; the video is a new file, not added to the library.
- **Pictures** (ADR-082): one a day (as above), **one a year** (the best photo of each year, from the same time of year where there is one: chosen by itself, or a month the user picks) or **every day of one year**. In the last two a date the user typed for a photo counts as its date, even just a year; photos with no date at all are counted and not used.
- **Tools → Aircraft videos** (ADR-090): a video of one aircraft over the years, or of every aircraft of an airline, of a type, or of a type in an airline. One picture a day, a year or of each aircraft; Keepsake picks the best photo and lines the aircraft up. The user can use another photo, leave one out and drag them into another order. A line of text says which aircraft and when (can be turned off). HD or 4K. The photos are not changed.

### Burst videos
- **Tools → Burst videos** (ADR-082): the bursts of the library (one camera, at least 5 photos, 2 a second or faster), newest first, as aircraft, people or other. Open one to flip through it and leave photos out, choose double, 1.5 times, real, half or quarter speed, and make a smooth MP4: Keepsake makes the pictures in between, 60 a second. Held steady, each photo is at its exact time rather than on the nearest of them, so the steps are even at any rate (ADR-101). A press saved three times by bracketing counts as one photo (ADR-102). The long side is up to 1,920, or with **Size** 4K the video is as big as fits 3,840 × 2,160 (ADR-089); a RAW whose built-in picture is too small is developed for it. **Hold it steady** (on at first; ADR-084, ADR-085) evens out how the camera moved, and its zoom and light; the frame is a little closer than the photos, so that no edge shows, and a plane that moves past a town is moved apart from it and keeps its shape. Unticked, every photo is whole, never cropped. One press of the shutter saved as several files (bracketing) is one photo. A shot kept as RAW and JPEG counts once.
- **Several bursts in one video** (ADR-086): those ticked in the list, one after the other with a clean cut, oldest first until dragged into another order. The frame has the shape most of them have. **Play in reverse** runs the whole video backwards: the last burst first, each from its last photo to its first.
- **Sound** (ADR-087): none at first; one of five built-in recordings of planes, or a sound file or video of the user's, with a volume and a **Listen**. Each burst has its own pass, loudest in the middle, silent at the cuts. It runs forwards at its own speed.
- Bursts and duplicates do not affect one another: photos marked "not kept" are in their burst, and making a video changes no duplicate choice.

### Interop
- Open the item in another application (Ctrl+O): the system default, or an application set per file type in Settings.

### Help and diagnostics
- Logs and crash reports are kept in a local folder only; there is no telemetry. After a crash the app says so once, at the next start.
- Tools → **Help** (right after Settings in the sidebar): **How to** topics for the common tasks (importing a card, adding a folder, browsing, searching, rating, the viewer, fixing the time, Open in, backup, duplicates, on-device AI, Flickr, the report; six on faces, from finding them to the face video and a day missing from it; six on aircraft, from Read aircraft to Add route and Flight matching), each a few numbered steps, with Find (every word typed, in the title or the steps); the **keyboard shortcuts** (Ctrl, or ⌘ on a Mac); and **Get help**: the version and Copy diagnostic report. The topics are in `app/ui/src/help.ts`.
- Settings shows the version (`Keepsake 0.23.0`) under its heading.
- About shows the copyright (Ahmad Elkays) and the source licence, FSL-1.1-ALv2 (ADR-054). The installers carry the same copyright.
- "Copy diagnostic report" (Settings, Help, the crash notice and the error screen) copies versions, tools, library counts, settings, the last crash and recent log lines, with the home folder shown as `~`.

### Accessibility
- Every MVP flow works with the keyboard alone.
- Items, controls, progress and errors are announced by screen readers.
- Text meets WCAG 2.1 AA contrast in both themes.

### Settings
- Library (open or create another), cache folder (with removal of the old cache's files after a move), cache size limit, image and video workers, pause on battery, Open in applications (several per file type; the first is the default for Ctrl+O, all are in the Open in… menu of the inspector and the viewer), and import presets (create, edit, delete). Ctrl+,.
- CLI commands (manual: `docs/CLI.md`): `init`, `ingest` (with `--dry-run`, `--resume`, `--status`, `--list`), `verify`, `search`, `shift-time`, `backup`, `report` (by year, month, day, camera, lens, type or drive; `--csv`), `rebuild-catalog`, `probe`, `watch` (card events; `--auto-ingest`), `card` (list, trust, untrust, rename, forget), `preset` (save, list, delete), `renders` (status, run, enqueue, show, retry, evict, bench). Every command has `--json`.

---

## v1

Builds on MVP. Adds lossless video tools and basic image adjustments.

### Lossless video tools (all produce new files; originals untouched)
- **Trim**: keyframe-aligned cut via stream copy; smart-cut mode re-encodes only the partial GOP at each cut point to achieve frame-accurate results.
- **Combine**: concatenate clips with matching streams (same codec, resolution, frame rate) via stream copy.
- **Rotate**: write rotation metadata only (no re-encode).
- **Frame grab**: extract a single frame as TIFF; 16-bit output for 10-bit sources.
- **MP4 conversion**: transcode to H.264 or HEVC MP4 with hardware encoders (VideoToolbox on macOS, NVENC / QSV / AMF on Windows) and software fallback.

### Image adjustments (all produce new derivative files)
- Crop, resize, red-eye removal, auto-levels.
- Output formats: JPEG, PNG, TIFF.
- Edit recipe stored as versioned JSON alongside the derivative.

### Library enhancements
- Burst detection and grouping (consecutive frames, same second, same camera).
- Interval/time-lapse grouping.
- Sony face and highlight markers imported from XML sidecar.

### Export
- **Flickr export**: OAuth 1.0a with the user's own API key; batch upload on the job queue; public, friends, family or private for each upload; title and tags from metadata (keywords flattened, optional machine tags, camera and lens); where it was taken in the tags and description, as two options, with only the city and a name such as Home for a private place, whose photos are sent without the camera's location (ADR-109); each upload kept in the catalog (ADR-046). Album mapping pending.
- **Flickr groups** (ADR-105): Report → Flickr → Groups downloads the groups the user runs or is a member of, with their limits, and exports them to CSV. The upload window suggests groups for each public photo, from the user's photos already in them, the groups' tags and names, with the tags that say so. Only ticked groups get the photo, after its upload.

### Additional import
- MTP import for cameras that do not expose a card filesystem.

---

## v2

Builds on v1. Adds multi-view composition, time-lapse, maps, and AI.

### Multi-view player and export
- Up to 4 clips displayed and played in sync.
- Add music track, captions, per-clip speed adjustment.
- Export as a single MP4 (software or hardware encode).

### Time-lapse
- Assemble interval-grouped stills into a video.
- Deflicker filter (rolling average luminance normalisation).

### Map view
- OpenStreetMap base layer (offline tile cache).
- Plot assets by GPS EXIF or embedded GPX.
- Import GPX track file and correlate with assets by timestamp.

### On-device AI
- **Done early (ADR-035), off until turned on in Settings → On-device AI**, which downloads the model once (372 MB, SigLIP 2 base, Apache-2.0) into this computer's cache folder. It runs on the graphics card where it can, else the processor (also from then on if the card hangs, ADR-094), from the thumbnails; no photo leaves the computer and no original is changed.
- **Only the dates you ask about, one task at a time:** right-click a year, month or day in the sidebar's calendar tree (or press the Menu key or Shift+F10).
  - **Find duplicates** compares that period's RAW photos and opens the Duplicates screen on it, showing how far it has got.
  - **Tag photos** tags all of that period's photos and shows its progress in a window, with Stop and Hide.
  - **No date** has **Tag photos** too: it tags every photo with no capture time (no Find duplicates, which groups by day).
  - The two are separate, and nothing is analysed in the background otherwise.
- Auto-tagging: up to 6 tags per photo from a built-in list of 110 (people, beach, dog, food, sunset, moon, mosque, …), shown in the inspector as AI tags. Baby, Child, Portrait and other people tags also give People. A photo with no sure tag gets the model's best guess (one or two).
- The toolbar's **Tag** list shows every keyword and AI tag with its count; choosing one shows only the items that have it.
- **Tags in the search bar (ADR-039)**: typing suggests matching tags; picking one adds it as a chip. The items shown have every chip's tag (or one below it). ✕ or Backspace in the empty box removes a chip.
- Find duplicates and Tag photos also work on a folder and every folder below it: right-click it in the folder tree. A window shows the progress, with Stop and Hide.

### Tag with AI (optional, cloud)
- **Only for the photos you pick (ADR-036, ADR-038).** Right-click a photo or a selection and choose **Tag with AI…**, or press **Tag with AI** in the viewer.
- **Choose the AI: Claude (Anthropic), ChatGPT (OpenAI) or Gemini (Google), or All of them (ADR-039).** The window that asks first lists the ones with a key, and All when more than one has one; the choice used last is offered first. It says how many photos go to which model, and roughly what it costs. Nothing is sent until you press **Send**.
- Each needs your own API key, saved in Settings → Tag with AI. Keys are kept in Windows Credential Manager or the macOS Keychain.
- The model is chosen there too, for each:
  - Claude: Claude Opus 5.5 (the default), Claude Fable 5.1 or Claude Haiku 5.5.
  - ChatGPT: GPT-6.1 Sol (the default), GPT-6 Astra or GPT-6 Luna.
  - Gemini: Gemini 3.6 Flash (the default), Gemini 4 Argon or Gemini 3.5 Flash-Lite.
- What each company does with the photos is said where you choose: use a Gemini key from a project with billing, or Google may use the photos.
- A 1024-pixel copy of each photo is sent, never the original.
- The AI gives tags from the built-in list, plus up to 5 of its own. They become your keywords; new ones go under AI (e.g. `AI › Eiffel Tower`). The inspector's **Tagged with AI** shows, for each AI, the keywords it gave (a keyword two AIs gave is in both rows; ADR-039). It never names people. Search finds them like keywords. ✕ removes one for good (it is not given again); ✓ makes it your own keyword.
- Duplicates (Sidebar → Duplicates; ADR-083): near-identical **RAW** photos taken within 3 seconds of each other (a slider, 1 to 60 seconds), grouped; every photo of a group is like every other, and two known aircraft are never duplicates. A JPEG with the same name as a RAW is an edited copy, so JPEG-only photos (and videos) are never grouped. Keepsake suggests one; the user ticks one or more to keep and saves, and the others are marked "not kept" (catalog and XMP). Photos marked earlier that no kept photo is like are pointed out, with a button to take the marks off. The toolbar's **Hide duplicates** (also on the Duplicates screen) leaves them out of the library until unticked. Not duplicates and Undo per group; keys K (tick), S (save), N, U. The days, the groups and the picture scroll apart; the picture clicked or moved to with the arrows (at first the one to keep) shows big on the right, with its people, keywords, AI tags, rating, label and comment to edit. Nothing is moved or deleted.
- Read aircraft (ADR-041): for the photos you pick (right-click → Read aircraft), the registration and the airline painted on the aircraft are read on this computer, and its type worked out: read where it is painted on, else guessed from the look when that is clear. They become keywords under Aircraft (`Aircraft › Registration › C-FJZS`), shown under **Tagged with AI** as from the Aircraft reader. Photos are read at full size; originals are only read. Turned on in Settings (downloads two text models, 96 MB). A folder (right-click it → Read aircraft) or a year, month or day is read at once for its photos tagged Airplane, Helicopter or Airport, each photo once. Every Read aircraft opens a review window: what was read is offered at the confidence you set with three sliders (registration, airline, type; remembered), you untick mistakes and accept or dismiss each photo, and only what you accept becomes keywords. Moving a slider re-sorts at once; nothing is read again. With **Look registrations up online** on (Settings; off at first), each registration read is looked up once at adsbdb.com (only its text is sent) and the type and airline it knows are offered too, marked "(adsbdb)". The aircraft's age (ADR-044): with the lookup on, OpenSky's aircraft database can be downloaded once (Settings → Read aircraft → Build years, 94.5 MB from opensky-network.org; nothing about a photo is sent) and the year an aircraft was built is offered as `Aircraft › Built › 2014`, marked "(OpenSky)"; or type it once per registration in the inspector (**Aircraft built**). The inspector and the viewer's information panel then show **Aircraft age** (to today, so it goes up by itself) and **Age in this photo**; the aircraft report's Registrations table has **Built** and **Age** columns. The age is worked out when shown, never stored. **Add route** (ADR-044): with **Find the route online (OpenSky)** on and a free OpenSky API client saved (in the OS's credential store), right-click photos → **Add route…** finds the flight of each photo's aircraft in OpenSky's flight history (back to about 2023; it sends the transponder code and the UTC day, no photo) and offers `Aircraft › From › YYZ`, `› To › LHR`, both countries and `› Flight › AC856` to accept; two flights as near are both offered, and a photo with no flight near says so and points to Shift time. Photos of one aircraft are asked about together: one question per day for all the photos of that aircraft that day (ADR-049). Accepting a flight for one photo accepts it, with the same keywords ticked, for the window's other photos of that aircraft (same registration or transponder code) that are offered the same flight; its photos on other flights, and those with other route keywords already, are left to choose (ADR-066). **Flights from** (Settings) is **Automatic** at first: each photo is asked of Flightradar24 when its date is within the user's plan's history (30 days until Flightradar24 says how far back the plan goes; then that), and of OpenSky when older; when one service is not set up the other is used where it can (ADR-050). OpenSky only and Flightradar24 only can be chosen instead. Each photo can also be given a route by hand: type the flight number and the from and to that other photos of that flight have are offered (most photos first, then the most recent), added with one click. Photos of the same shot (taken one after another by the same camera and lens, at most 10 seconds apart, up to 30 seconds either side) that look alike are offered the same keywords, and what they read is offered together; a registration read one look-alike letter off an aircraft the registers, adsbdb or Flightradar24 know (JA02NJ for JA02WJ; Flightradar24 is asked only when adsbdb knows none of them) is offered as that one, with what was read beside it unticked (ADR-051). After accepting, the registration's other photos that lack the airline or type are offered them. Fin numbers (ADR-052): a fleet number painted on the aircraft (Air Canada's 147 on the tail, a US airline's ship number) is read and shown beside the airline in the review window; Settings → Read aircraft → **Fin numbers** keeps which registration each airline's fin stood for, learned when a photo is accepted with both read, filled from photos already tagged (**Learn from tagged photos**), or imported from a CSV file (airline, fin, registration, from, to), and exported or removed there. Nothing is shipped with Keepsake. When a photo reads the airline and its fin but no registration, the registration the table gives for the photo's date is offered, labelled "(from Air Canada fin 147, 97%)": ticked when there is one answer and its looked-up type is what the photo shows, unticked otherwise. Right-click a folder, year, month or day → **Read aircraft again** reads its aircraft photos again, those read before too (a folder's Read aircraft skips them), so they get their fins: photos already accepted or dismissed stay so, and a tagged photo's fin goes into the table as it is read.
- Read registration with AI (ADR-060): when Read aircraft cannot read a registration, right-click that one photo → **Read registration with Claude / ChatGPT / Gemini** (each AI with a key in Settings → Tag with AI; greyed out with the reason for several items, a video, or no key). A full-size copy cropped to the aircraft is sent; the AI's registration, how sure it is, and its reasoning wait in the Read aircraft review, checked against the registration lookup and registers, and become keywords only when accepted. The original is never changed.
- Read aircraft with AI (ADR-061): the same entries, now **Read aircraft with Claude / ChatGPT / Gemini** (the viewer's **Read with AI**), ask for every marking and where it is painted: the registration (sides, tail, wings, gear doors), the fin, part of the registration on its own, the aircraft's name, the airline and type; and, when no registration is read, the one the AI works out (labelled, never as read). The fin goes through the fin table; a partial registration is matched to aircraft known for the airline (fin table, registers, tagged photos); a name to photos tagged with it (`Aircraft|Name|…`, offered as a keyword). With **Search online** (on unless turned off) and nothing read surely, the AI searches the web with the markings, never the photo. Registrations worked out are offered unticked unless their lookup's airline and type match the photo.
- Edit suggestions (ADR-042): right-click a photo → **Edit suggestions…** (or the viewer's button). Keepsake measures its preview on this computer (brightness, blown highlights, black shadows, contrast, a colour cast, noise, softness, a tilted horizon) and lists what to improve, each with the steps in Photoshop (the Camera Raw slider and a value to start from, or the tool) and in Topaz Photo (Denoise, Sharpen, Adjust Lighting…). **Ask Claude / ChatGPT / Gemini** sends the 1024-pixel preview and the measurements to that AI (the keys of Tag with AI; the cost is shown first) for suggestions that take in what the photo shows. **Open in Photoshop** and **Open in Topaz Photo** open the original with the programs set up in Settings → Open in. The suggestions are kept in the catalog; the original is never changed. **Send to Camera Raw** (ADR-070): tick the suggestions that move Camera Raw sliders (Exposure, Contrast, Highlights, Shadows, Whites, Blacks, Dehaze, Vibrance, noise reduction) and press the button; for a RAW, Keepsake writes Camera Raw's `<stem>.xmp` beside it (never over settings saved by Camera Raw or Lightroom) so Photoshop opens it with those sliders set; for a JPEG, HEIC or TIFF (whose settings Camera Raw keeps inside the file), the values go into one Camera Raw preset, **Keepsake › Keepsake suggestion**. Then the photo opens in Photoshop. **Up to 10 photos at once** (ADR-076): select them, right-click → **Edit suggestions…**; the window has a tab per photo, **Tick all** ticks every slider suggestion on every photo, **Ask <AI> for all** asks about each, and **Send n to Camera Raw** sends each photo its own values (each RAW its `<stem>.xmp`, each other photo its own preset **Keepsake › Keepsake - <file name>**, replacing the previous batch's) and opens them in Photoshop.
- `keepsake ai status | install | run | duplicates [DAY] | retag`; `keepsake ai aircraft install | status | scan | read`.
- Still to come (v2):
  - Face detection and clustering with user-assignable names.
  - Semantic search: natural-language query over embedded vectors.
  - Your own tag words.

### Tethering (optional plug-in)
- Sony Camera Remote SDK: live view and remote shutter for supported bodies.
- Shipped as a separate opt-in plug-in to contain the SDK licence requirements.

### Timeline export
- Export edit decisions as OpenTimelineIO for round-tripping with DaVinci Resolve, Final Cut Pro, etc.

### Auto highlight reel
- Heuristic selection of rated, face-detected, and high-motion clips assembled into a short MP4.

---

## Out of Scope (all versions)

- Disc authoring (Blu-ray, DVD).
- Sony Music Transfer.
- GPS assist file download.
- Print date stamps.
- 3D / VR playback.
- Any proprietary cloud service (Sony Imaging Edge Mobile cloud, Google Photos, iCloud, etc.).
