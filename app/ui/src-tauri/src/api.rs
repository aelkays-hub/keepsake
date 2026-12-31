//! The app ↔ UI contract: every type a command takes or returns, or an event
//! carries. `ts-rs` generates `app/ui/src/bindings/*.ts` from these (run
//! `cargo test -p keepsake-app`); the UI imports only those types, and CI
//! fails if they are out of date.
//!
//! Ids travel as strings (UUIDs), sizes and times as numbers (safe up to
//! 2^53, plenty for bytes and milliseconds).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Where generated TypeScript goes, relative to this crate.
macro_rules! dto {
    ($($item:item)*) => {
        $(
            #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
            #[serde(rename_all = "camelCase")]
            #[ts(export, export_to = "../../src/bindings/")]
            $item
        )*
    };
}

dto! {
    /// Basic facts for the window title, first-run screen and tests.
    pub struct AppInfo {
        pub version: String,
        /// The open library's folder, if any.
        pub library: Option<String>,
        /// Running under the UI tests (`KEEPSAKE_UI_TEST=1`).
        pub ui_test: bool,
    }

    /// Filters for grid, details and calendar. Every field narrows.
    #[derive(Default)]
    pub struct Query {
        pub text: Option<String>,
        /// First local capture day, `YYYY-MM-DD`.
        pub from: Option<String>,
        pub to: Option<String>,
        pub camera: Option<String>,
        pub lens: Option<String>,
        pub kind: Option<KindFilter>,
        pub min_rating: Option<u8>,
        pub label: Option<String>,
        pub event: Option<String>,
        pub volume: Option<String>,
        /// With `volume`: this folder of it and below (`2025/May`).
        #[serde(default)]
        #[ts(optional)]
        pub folder: Option<String>,
        pub session: Option<String>,
        #[serde(default)]
        pub undated: bool,
        /// Camera model is exactly this; `""`: none (a report row).
        #[serde(default)]
        #[ts(optional)]
        pub camera_is: Option<String>,
        /// Lens model is exactly this; `""`: none.
        #[serde(default)]
        #[ts(optional)]
        pub lens_is: Option<String>,
        /// Has a file of this extension (`JPG`); `""`: one without.
        #[serde(default)]
        #[ts(optional)]
        pub file_type: Option<String>,
        /// Leave out items marked "not kept" among duplicates.
        #[serde(default)]
        #[ts(optional)]
        pub hide_not_kept: Option<bool>,
        /// Has this tag (keyword or AI tag) or one below it (`Places|Lake`).
        #[serde(default)]
        #[ts(optional)]
        pub tag: Option<String>,
        /// Has every one of these tags (the search bar's tag chips).
        #[serde(default)]
        #[ts(optional)]
        pub tags: Option<Vec<String>>,
        /// Has none of these tags, nor one below it (a report line that
        /// names no airline: `Aircraft|Airline`).
        #[serde(default)]
        #[ts(optional)]
        pub without_tags: Option<Vec<String>>,
        /// Only photos with a face that has no name (the face tree).
        #[serde(default)]
        #[ts(optional)]
        pub unnamed_faces: Option<bool>,
        /// Only aircraft photos: the Airplane tag or a keyword under
        /// Aircraft, as the aircraft report counts them.
        #[serde(default)]
        #[ts(optional)]
        pub aircraft: Option<bool>,
        /// Only photos that name two registrations or more.
        #[serde(default)]
        #[ts(optional)]
        pub two_registrations: Option<bool>,
        /// Only the items of this node of the tree by subject (ADR-091):
        /// `Animals`, `Animals|Cat`, `Not sure|Car`, `No subject yet`.
        #[serde(default)]
        #[ts(optional)]
        pub subject: Option<String>,
        /// Only the photos this person is the primary face of (ADR-078).
        #[serde(default)]
        #[ts(optional)]
        pub primary_person: Option<String>,
    }

    /// On-device AI at a glance (Settings, Duplicates).
    pub struct AiStatus {
        /// Turned on in the settings.
        pub enabled: bool,
        pub gpu: bool,
        /// The model is on this computer.
        pub model_installed: bool,
        #[ts(type = "number")]
        pub model_bytes: u64,
        /// ONNX Runtime is present.
        pub runtime_found: bool,
        /// Where it runs (`graphics card (DirectML)`, …) once loaded.
        pub accel: Option<String>,
        /// Why it is not running, if it is not.
        pub problem: Option<String>,
        /// Downloading the model: bytes so far.
        #[ts(type = "number | null")]
        pub installing: Option<u64>,
        #[ts(type = "number")]
        pub analysed: u64,
        #[ts(type = "number")]
        pub assets: u64,
        #[ts(type = "number")]
        pub pending: u64,
        #[ts(type = "number")]
        pub failed: u64,
    }

    /// Read aircraft at a glance (Settings; ADR-041).
    pub struct AircraftStatus {
        /// Turned on in the settings.
        pub enabled: bool,
        /// The two text models and the aircraft finder are on this computer.
        pub models_installed: bool,
        #[ts(type = "number")]
        pub models_bytes: u64,
        /// The aircraft finder is on this computer: only the text on the
        /// aircraft is read (else the whole picture).
        pub finder_installed: bool,
        /// Its size, to download.
        #[ts(type = "number")]
        pub finder_bytes: u64,
        /// ONNX Runtime is present.
        pub runtime_found: bool,
        /// On-device AI's model is installed, so the type can be guessed
        /// from the look when it is not painted on the aircraft.
        pub looks: bool,
        /// Where the text detector runs, once loaded.
        pub accel: Option<String>,
        /// Why the aircraft worker is not running, if it is not.
        pub problem: Option<String>,
        /// Downloading the models: bytes so far.
        #[ts(type = "number | null")]
        pub installing: Option<u64>,
        /// The review window's confidence, as last set.
        pub confidence: AircraftConfidenceDto,
        /// Registrations are looked up online (adsbdb.com).
        pub lookup: bool,
        /// OpenSky's aircraft database (build years, ADR-044) is on this
        /// computer.
        pub built_installed: bool,
        /// The file on this computer keeps every aircraft's transponder
        /// code (for Add route); one kept before is offered again.
        pub built_codes: bool,
        /// Its size, to download.
        #[ts(type = "number")]
        pub built_bytes: u64,
        /// Downloading it: bytes so far.
        #[ts(type = "number | null")]
        pub built_installing: Option<u64>,
    }

    /// Add route at a glance (Settings → Read aircraft; ADR-044).
    pub struct RouteStatusDto {
        /// Find the route online is on.
        pub enabled: bool,
        /// The chosen source can be asked: its client or token is saved.
        pub credentials: bool,
        /// Where flights are found: `auto` (by the photo's date, ADR-050),
        /// `opensky` or `flightradar`.
        pub source: String,
        /// How many days back the Flightradar24 plan gives flights (learnt
        /// from its answers; 30 until it says).
        pub fr24_days: u32,
        /// An OpenSky client ID and secret are saved.
        pub opensky: bool,
        /// A Flightradar24 API token is saved.
        pub flightradar: bool,
        /// Look registrations up online is on (the transponder code comes
        /// from it).
        pub lookup: bool,
        /// The camera's clock showed Eastern time, changed for daylight
        /// saving, though its photos say UTC−05:00.
        pub eastern: bool,
    }

    /// A fin (fleet number) and the registration it stood for (Settings →
    /// Read aircraft; ADR-052).
    pub struct FinDto {
        pub airline: String,
        pub fin: String,
        pub registration: String,
        /// When it was so: `2019-05-05` (UTC); none: open.
        pub from: Option<String>,
        pub to: Option<String>,
        /// `learned` or `imported`.
        pub source: String,
        /// Photos accepted that taught it.
        pub seen: u32,
        /// Another registration has this airline's fin at the same time.
        pub conflict: bool,
    }

    /// What an imported fin file gave.
    pub struct FinImportDto {
        pub added: u32,
        pub updated: u32,
        /// Lines not kept, and why (`line 3: …`).
        pub problems: Vec<String>,
    }

    /// A national aircraft register (Settings → Read aircraft; ADR-045).
    pub struct RegisterStatusDto {
        /// `tc` or `faa`.
        pub id: String,
        pub name: String,
        /// About how big the download is.
        #[ts(type = "number")]
        pub bytes: u64,
        pub downloaded: bool,
        /// The file's date (the server's), and when it was imported.
        pub file_modified: Option<String>,
        pub imported: Option<String>,
        #[ts(type = "number")]
        pub rows: u64,
        /// Being updated: bytes so far, and whether it is being imported.
        pub running: bool,
        #[ts(type = "number")]
        pub done: u64,
        pub importing: bool,
    }

    /// `aircraft://register`: how an update is going.
    pub struct RegisterProgress {
        pub id: String,
        #[ts(type = "number")]
        pub done: u64,
        #[ts(type = "number")]
        pub total: u64,
        pub importing: bool,
        pub finished: bool,
        /// When finished: what was done, or why not.
        pub message: Option<String>,
        pub error: Option<String>,
    }

    /// What a national register says about a registration (the inspector).
    pub struct RegisterEntryDto {
        pub registration: String,
        /// `Transport Canada` or `FAA`.
        pub register: String,
        pub aircraft_type: Option<String>,
        pub maker: Option<String>,
        pub model: Option<String>,
        pub serial: Option<String>,
        pub built: Option<String>,
        pub mode_s: Option<String>,
        /// The owner when a company, and the airline it is.
        pub owner: Option<String>,
        pub airline: Option<String>,
        /// Registered now.
        pub current: bool,
    }

    /// What Flightradar24 showed of a photo's aircraft (the inspector).
    pub struct Fr24AircraftDto {
        pub registration: String,
        /// A flight was found in the weeks asked about.
        pub found: bool,
        /// `Boeing 787-10` and `B78X`.
        pub aircraft_type: Option<String>,
        pub icao_type: Option<String>,
        /// The airline, and the livery's code (`KLM`).
        pub airline: Option<String>,
        pub livery: Option<String>,
        /// The transponder code (`485F82`).
        pub hex: Option<String>,
        /// The day of the flight seen, and the day it is deleted (30 days
        /// after it was asked).
        pub seen: Option<String>,
        pub kept_until: String,
    }

    /// Look up aircraft on Flightradar24 (Settings → Read aircraft).
    pub struct Fr24AircraftStatusDto {
        /// A Flightradar24 API token is saved.
        pub token: bool,
        /// Registrations accepted on photos.
        #[ts(type = "number")]
        pub registrations: u64,
        /// Asked about in the last 30 days, and of them found.
        #[ts(type = "number")]
        pub asked: u64,
        #[ts(type = "number")]
        pub found: u64,
        /// Never asked about.
        #[ts(type = "number")]
        pub new: u64,
        /// New registrations are looked up on their own.
        pub auto: bool,
        /// The batch job is queued or running.
        pub running: bool,
        pub problem: Option<String>,
    }

    /// A flight offered for a photo (Add route).
    pub struct RouteChoiceDto {
        pub callsign: Option<String>,
        /// The flight number it is sold as (`AC856`), else the callsign.
        pub flight: Option<String>,
        /// The code shown (IATA, else ICAO), the ICAO code and the country.
        pub from: Option<String>,
        pub from_icao: Option<String>,
        pub from_country: Option<String>,
        pub to: Option<String>,
        pub to_icao: Option<String>,
        pub to_country: Option<String>,
        /// When OpenSky first and last saw it (UTC, ISO 8601).
        pub departed: String,
        pub arrived: String,
        /// `departure` or `arrival`: which end the photo is near.
        pub at: String,
        /// Minutes between the photo and that end (0: in the air).
        pub gap_min: u32,
        /// Not seen by the source, worked out. `at` `between`: it landed
        /// at `from` at `departed` and next took off from `to` at
        /// `arrived`. `inbound`: the flight in, landed at `to` before the
        /// photo; next seen taking off from there at `arrived` (`from`:
        /// where that went, most likely where it came from). `outbound`:
        /// the flight out, after landing at `from` at `departed` (`to`:
        /// where that came from, most likely where it went back to).
        pub inferred: bool,
        /// An end the source did not see is from where the callsign
        /// usually flies (adsbdb).
        pub by_callsign: bool,
        /// `Aircraft|From|YYZ`, …: what accepting it adds.
        pub keywords: Vec<String>,
    }

    /// A photo of the Add route window.
    pub struct RouteItemDto {
        pub id: String,
        pub name: Option<String>,
        pub thumb: Option<String>,
        pub registration: Option<String>,
        /// Capture time, UTC, ISO 8601.
        pub taken: Option<String>,
        /// The camera's time (local, `2025-04-01T15:56:18`) and its offset
        /// from UTC in minutes, as Add route read them; `None`: no time
        /// zone known.
        pub local: Option<String>,
        pub offset_min: Option<i16>,
        /// The time comes from the sidecar (a time zone set in Keepsake).
        pub zone_set: bool,
        /// The transponder code asked about (`484F6E`), and whether the
        /// user typed it.
        pub code: Option<String>,
        pub code_typed: bool,
        /// `no-registration`, `no-time`, `no-transponder`, `waiting`, `later` (at a source's limit: `error` says until when),
        /// `failed`, `nothing`, `none-near`, `found` or `several`.
        pub state: String,
        /// Where its flights come from or are asked for (`opensky`,
        /// `flightradar`), chosen by its date when automatic (ADR-050).
        pub source: Option<String>,
        /// Why asking failed (or will be tried again).
        pub error: Option<String>,
        pub choices: Vec<RouteChoiceDto>,
        /// The route keywords the photo has already.
        pub has: Vec<String>,
    }

    /// A route other photos of a flight number show (Add route, typed by
    /// hand): offered, added only when accepted.
    pub struct RouteSuggestionDto {
        /// As those photos have it (`YYZ`), and the country.
        pub from: Option<String>,
        pub from_country: Option<String>,
        pub to: Option<String>,
        pub to_country: Option<String>,
        pub flight: String,
        /// How many photos show it.
        #[ts(type = "number")]
        pub photos: u64,
        /// The latest of their capture days (UTC, `YYYY-MM-DD`), if known.
        pub latest: Option<String>,
        /// `Aircraft|From|YYZ`, …: what accepting it adds.
        pub keywords: Vec<String>,
    }

    /// The Add route window: its photos and how far asking has got.
    pub struct RouteReviewDto {
        pub items: Vec<RouteItemDto>,
        #[ts(type = "number")]
        pub pending: u64,
        #[ts(type = "number")]
        pub failed: u64,
    }

    /// When an aircraft was built (ADR-044), as kept for its registration.
    pub struct AircraftBuiltDto {
        pub registration: String,
        /// `2014` or `2014-03-05`.
        pub built: String,
        /// `opensky` or `typed`.
        pub source: String,
    }

    /// Recognise faces at a glance (Settings; ADR-040).
    pub struct FacesStatus {
        /// Turned on in the settings.
        pub enabled: bool,
        /// On-device AI is on (faces need it).
        pub ai_enabled: bool,
        /// Both face models are on this computer.
        pub models_installed: bool,
        #[ts(type = "number")]
        pub models_bytes: u64,
        /// ONNX Runtime is present.
        pub runtime_found: bool,
        /// Where the face models run, once loaded.
        pub accel: Option<String>,
        /// Why the face worker is not running, if it is not.
        pub problem: Option<String>,
        /// Downloading the models: bytes so far.
        #[ts(type = "number | null")]
        pub installing: Option<u64>,
        /// Photos in the library, searched, with faces; faces found; people
        /// named; searches still to do, and that failed.
        #[ts(type = "number")]
        pub photos: u64,
        #[ts(type = "number")]
        pub scanned: u64,
        #[ts(type = "number")]
        pub with_faces: u64,
        #[ts(type = "number")]
        pub faces: u64,
        #[ts(type = "number")]
        pub people: u64,
        #[ts(type = "number")]
        pub pending: u64,
        #[ts(type = "number")]
        pub failed: u64,
    }

    /// A face in a photo (Name and find; ADR-040).
    pub struct FaceDto {
        #[ts(type = "number")]
        pub id: i64,
        /// The photo's asset id.
        pub photo: String,
        /// The photo's thumbnail (the face is cut out of it), if made.
        pub thumb: Option<String>,
        /// The picture the face was found in (the thumbnail), in pixels:
        /// to cut the face out at the right shape.
        pub pw: u32,
        pub ph: u32,
        /// Its box, in 0–1 units of the picture.
        pub x: f32,
        pub y: f32,
        pub w: f32,
        pub h: f32,
        /// Whose face it is (confirmed or suggested), if anyone's.
        pub person: Option<String>,
        #[ts(type = "number | null")]
        pub person_id: Option<i64>,
        /// `unknown`, `suggested` or `confirmed`; `stranger` in a photo's
        /// faces: someone the user does not know (ADR-079).
        pub state: String,
        /// A suggestion's likeness to the person, 0–100.
        pub likeness: Option<u8>,
        /// When the photo was taken, `YYYY-MM-DD` (UTC), if known.
        pub date: Option<String>,
    }

    /// The faces in one photo, and whether it has been searched yet.
    pub struct PhotoFacesDto {
        pub searched: bool,
        pub faces: Vec<FaceDto>,
        /// The primary face's id (ADR-078), if the photo has one.
        #[ts(type = "number | null")]
        pub primary: Option<i64>,
        /// The user chose it (or that no face is).
        pub primary_chosen: bool,
    }

    /// A named person.
    pub struct PersonDto {
        #[ts(type = "number")]
        pub id: i64,
        pub name: String,
        /// Faces confirmed as theirs.
        #[ts(type = "number")]
        pub confirmed: u64,
    }

    /// One named person in the Face report (ADR-068).
    pub struct FaceReportPersonDto {
        /// As in the `People|<name>` keyword.
        pub name: String,
        /// The photos with that keyword (as the face tree counts them).
        #[ts(type = "number")]
        pub photos: u64,
        /// Their faces confirmed in those photos.
        #[ts(type = "number")]
        pub faces: u64,
    }

    /// A photo in Report → Pictures of pictures (ADR-080).
    pub struct PrintPhotoDto {
        pub photo: String,
        pub name: Option<String>,
        pub thumb: Option<String>,
        /// The scanner it is from, if it is a scan.
        pub scanner: Option<String>,
        /// The photo's own day, `YYYY-MM-DD`.
        pub date: Option<String>,
        /// When the original was taken: `1987`, `1987-06` or `1987-06-12`.
        pub taken: Option<String>,
    }

    /// Tools → Report → Pictures of pictures (ADR-080).
    pub struct PrintsDto {
        /// Likely ones, not answered yet: the likeliest first, then scans.
        pub likely: Vec<PrintPhotoDto>,
        /// Those that are: with no date first, then by when taken.
        pub prints: Vec<PrintPhotoDto>,
        /// Those the user said are not.
        pub not: Vec<PrintPhotoDto>,
    }

    /// A photo with no date (ADR-081).
    pub struct UndatedPhotoDto {
        pub photo: String,
        pub name: Option<String>,
        pub thumb: Option<String>,
        /// Its main face, when that has a name: to name it again.
        #[ts(type = "number | null")]
        pub face: Option<i64>,
        /// It is from a scanner.
        pub scan: bool,
        /// When it was really taken, as the user typed it.
        pub taken: Option<String>,
    }

    /// Photos with no date that belong together.
    pub struct UndatedSectionDto {
        pub label: String,
        pub photos: Vec<UndatedPhotoDto>,
    }

    /// A person, or everyone else.
    pub struct UndatedGroupDto {
        /// `person:<name>`, `together` or `others`.
        pub key: String,
        pub label: String,
        /// Sorted by age, so a photo can be put in another band.
        pub ages: bool,
        pub sections: Vec<UndatedSectionDto>,
    }

    /// An age band a photo can be put in.
    pub struct AgeBandDto {
        pub key: String,
        pub label: String,
    }

    /// Tools → Report → No date (ADR-081).
    pub struct UndatedDto {
        pub groups: Vec<UndatedGroupDto>,
        /// Youngest first.
        pub bands: Vec<AgeBandDto>,
        /// Faces whose age has not been looked at.
        pub to_look: u32,
    }

    /// Where looking at ages stands.
    pub struct UndatedLookDto {
        /// `idle`, `looking`, `done`, `stopped` or `failed`.
        pub phase: String,
        pub done: u32,
        pub total: u32,
        pub error: Option<String>,
    }

    /// What the user said about one photo (ADR-080).
    pub struct PrintAnswerDto {
        /// It is a picture of a picture, it is not, or not answered.
        pub print: Option<bool>,
        pub taken: Option<String>,
    }

    /// Tools → Report → Faces (ADR-068): who is named, in how many photos,
    /// and the faces with no name yet.
    pub struct FaceReportDto {
        /// A to Z.
        pub people: Vec<FaceReportPersonDto>,
        /// Photos with a face that has no name.
        #[ts(type = "number")]
        pub unnamed_photos: u64,
        /// Faces with no name.
        #[ts(type = "number")]
        pub unnamed_faces: u64,
    }

    /// A spot on the map (Tools → Place locations, ADR-103).
    pub struct SpotDto {
        pub lat: f64,
        pub lon: f64,
        pub label: String,
    }

    /// A place of the library whose camera gave no location.
    pub struct GeotagPlaceDto {
        pub key: String,
        pub country: Option<String>,
        pub city: Option<String>,
        pub name: Option<String>,
        /// "home" is in it: private unless the user said otherwise.
        pub home: bool,
        /// Never looked up; its location and name stay in the library.
        pub private: bool,
        /// What it is called on Flickr while it is private; empty: nothing.
        pub called: String,
        /// Looked for instead of its names.
        pub address: Option<String>,
        /// All its photos and videos.
        #[ts(type = "number")]
        pub all: u64,
        /// Those its spot is for: without a camera's location.
        #[ts(type = "number")]
        pub items: u64,
        /// Those that have a location from here already.
        #[ts(type = "number")]
        pub located: u64,
        /// Those that Save would change now.
        #[ts(type = "number")]
        pub waiting: u64,
        /// What the search found, best first; `None`: not asked yet.
        pub found: Option<Vec<SpotDto>>,
        /// What it found of its city, when the name was not found.
        pub city_found: Option<Vec<SpotDto>>,
        /// The user wants no location for it.
        pub skip: bool,
        /// The user says its address is right, without a spot (ADR-107).
        pub confirmed: bool,
        /// The spot the user accepted.
        pub spot: Option<SpotDto>,
        /// The spots within it (ADR-106), by name.
        pub spots: Vec<PlaceSpotDto>,
    }

    /// A spot within a place, on how many photos and videos it is, and its own
    /// coordinates (null: its photos have the place's).
    pub struct PlaceSpotDto {
        pub name: String,
        #[ts(type = "number")]
        pub photos: u64,
        pub lat: Option<f64>,
        pub lon: Option<f64>,
    }

    /// A spot to keep: its name now (null: a new one), the one it gets, and
    /// its own coordinates (null: none).
    pub struct SpotNameDto {
        pub was: Option<String>,
        pub name: String,
        pub lat: Option<f64>,
        pub lon: Option<f64>,
    }

    pub struct GeotagDto {
        pub places: Vec<GeotagPlaceDto>,
        /// Items with a country alone.
        #[ts(type = "number")]
        pub country_only: u64,
        /// Items with a place and their camera's own location.
        #[ts(type = "number")]
        pub camera: u64,
        /// The place search may be asked, and its address.
        pub enabled: bool,
        pub service: String,
        /// OpenStreetMap's own address.
        pub own_service: String,
    }

    /// What the user says of a place: a spot, no location, or neither.
    pub struct GeotagDecisionDto {
        pub key: String,
        pub spot: Option<SpotDto>,
        pub skip: bool,
    }

    /// A place's new names, and whether the rest of its city gets the new
    /// country and city too.
    pub struct GeotagRenameDto {
        pub key: String,
        pub country: Option<String>,
        pub city: Option<String>,
        pub name: Option<String>,
        pub whole_city: bool,
    }

    /// How asking, saving or renaming stands, or how the last one went.
    pub struct GeotagStatusDto {
        pub asking: bool,
        pub saving: bool,
        pub renaming: bool,
        #[ts(type = "number")]
        pub done: u64,
        #[ts(type = "number")]
        pub total: u64,
        /// Items changed by the last save or rename.
        #[ts(type = "number | null")]
        pub saved: Option<u64>,
        pub stopped: bool,
        pub problem: Option<String>,
    }

    /// Someone named (Tools → Names, ADR-097).
    pub struct NameDto {
        pub name: String,
        #[ts(type = "number")]
        pub photos: u64,
        /// Their confirmed faces.
        #[ts(type = "number")]
        pub faces: u64,
    }

    /// `from` is to be called `to`; `join`: also when someone else is
    /// called that, and then both are one person.
    pub struct NameChangeDto {
        pub from: String,
        pub to: String,
        pub join: bool,
    }

    /// How changing names stands, or how the last change went.
    pub struct NamesStatusDto {
        pub running: bool,
        /// Photos of the name being changed.
        #[ts(type = "number")]
        pub done: u64,
        #[ts(type = "number")]
        pub total: u64,
        /// Names and photos changed so far.
        #[ts(type = "number")]
        pub names: u64,
        #[ts(type = "number")]
        pub photos: u64,
        pub problem: Option<String>,
        /// Changes not finished in every photo (while none runs).
        pub unfinished: u32,
    }

    /// The unnamed faces in groups that look alike (ADR-068).
    pub struct FaceGroupsDto {
        /// Biggest first; each group's faces most alike first.
        pub groups: Vec<Vec<FaceDto>>,
        /// The faces in no group, newest photo first.
        pub alone: Vec<FaceDto>,
        /// How alike faces in a group are at least, in percent.
        pub match_pct: u8,
    }

    /// The faces with no name that look like one person already named
    /// (Tools → Match faces, ADR-096).
    pub struct KnownPersonDto {
        pub person: PersonDto,
        /// Most alike first, each with its likeness.
        pub faces: Vec<FaceDto>,
    }

    /// Every face with no name compared with everyone named (ADR-096).
    pub struct KnownFacesDto {
        /// The most faces first.
        pub people: Vec<KnownPersonDto>,
        /// Faces with no name, in all.
        #[ts(type = "number")]
        pub unnamed: u64,
        /// Of those, too small to compare.
        #[ts(type = "number")]
        pub small: u64,
    }

    /// One name's faces sorted into the people they look like (ADR-100).
    pub struct FaceSplitDto {
        pub person: PersonDto,
        /// The photos with their name: with no face left, those named by
        /// the keyword only.
        #[ts(type = "number")]
        pub photos: u64,
        /// The faces that look like someone else already named.
        pub like: Vec<KnownPersonDto>,
        /// The others: groups that look alike, and the rest.
        pub rest: FaceGroupsDto,
        /// What `rest.match_pct` can be set to.
        pub min_pct: u8,
        pub max_pct: u8,
    }

    /// What naming several faces at once did (ADR-068).
    pub struct NameFacesDto {
        pub person: PersonDto,
        /// Faces named.
        #[ts(type = "number")]
        pub faces: u64,
        /// The photos they are in.
        #[ts(type = "number")]
        pub photos: u64,
    }

    /// What finding a person's faces did (Find, Find more).
    pub struct SuggestDto {
        /// Suggested this time.
        #[ts(type = "number")]
        pub added: u64,
        /// Waiting for an answer, in all.
        #[ts(type = "number")]
        pub waiting: u64,
        #[ts(type = "number")]
        pub confirmed: u64,
        /// The years looked at (none: every year).
        pub from_year: Option<i32>,
        pub to_year: Option<i32>,
        /// The cut-off used, in percent (the stricter/looser control).
        pub match_pct: u8,
    }

    /// How far "Find duplicates" or "Tag photos" has got for a date range.
    pub struct AiRangeStatus {
        /// `YYYY-MM-DD`, inclusive.
        pub from: String,
        pub to: String,
        #[ts(type = "number")]
        pub items: u64,
        #[ts(type = "number")]
        pub analysed: u64,
        #[ts(type = "number")]
        pub pending: u64,
    }

    /// Tag with AI (ADR-036, ADR-038): one model the user can choose.
    pub struct CloudModelDto {
        /// The API id, `gpt-6.1-sol`.
        pub id: String,
        /// "GPT-6.1 Sol".
        pub name: String,
        /// About what one photo costs, in US cents.
        pub cents_per_photo: f64,
    }

    /// One AI provider: whether a key is saved, and the model chosen.
    pub struct CloudProviderDto {
        /// `claude`, `openai` or `gemini`.
        pub id: String,
        /// "ChatGPT".
        pub name: String,
        /// Who runs it and charges for it: "OpenAI".
        pub company: String,
        pub has_key: bool,
        /// The chosen model's id.
        pub model: String,
        pub models: Vec<CloudModelDto>,
    }

    /// Tag with AI: every provider, and the one offered first.
    pub struct CloudInfo {
        /// The id of the provider offered first (the one used last), or
        /// `all`: every AI with a key.
        pub default_provider: String,
        pub providers: Vec<CloudProviderDto>,
    }

    /// Tag with AI started: the provider, the photos it covers (to follow
    /// and stop it) and how far it has got.
    pub struct CloudStarted {
        pub provider: String,
        pub ids: Vec<String>,
        pub status: CloudStatusDto,
    }

    /// How far tagging some photos with one provider has got.
    pub struct CloudStatusDto {
        #[ts(type = "number")]
        pub items: u64,
        /// Tagged.
        #[ts(type = "number")]
        pub analysed: u64,
        /// Still to send.
        #[ts(type = "number")]
        pub pending: u64,
        /// Not tagged, for good.
        #[ts(type = "number")]
        pub failed: u64,
        /// The latest problem (a failed photo's, or one being retried).
        pub problem: Option<String>,
    }

    /// How far "Find duplicates" or "Tag photos" has got for a folder.
    pub struct AiFolderStatus {
        /// Items it covers (RAW photos for duplicates, all for tags).
        #[ts(type = "number")]
        pub items: u64,
        /// Of those, done.
        #[ts(type = "number")]
        pub analysed: u64,
        /// Jobs still to run.
        #[ts(type = "number")]
        pub pending: u64,
    }

    /// A day with duplicates.
    pub struct DuplicateDayDto {
        /// `YYYY-MM-DD`.
        pub date: String,
        #[ts(type = "number")]
        pub groups: u64,
        #[ts(type = "number")]
        pub items: u64,
        #[ts(type = "number")]
        pub undecided: u64,
        /// Photos with a mark left over: no longer in a group.
        #[ts(type = "number")]
        pub stale: u64,
    }

    pub struct DuplicateSummaryDto {
        pub days: Vec<DuplicateDayDto>,
        #[ts(type = "number")]
        pub groups: u64,
        #[ts(type = "number")]
        pub items: u64,
        #[ts(type = "number")]
        pub undecided: u64,
    }

    /// One item of a group of duplicates.
    pub struct DuplicateMemberDto {
        pub id: String,
        pub name: String,
        pub video: bool,
        #[ts(type = "number | null")]
        pub capture_ms: Option<i64>,
        pub rating: u8,
        /// `keeper`, `not_kept`, `not_duplicate`, or null.
        pub choice: Option<String>,
        /// Likeness to the keeper, 0–100.
        pub likeness: u8,
        /// The same picture as the keeper (re-saved or resized copy).
        pub exact: bool,
        /// Its 256 px thumbnail, if made.
        pub thumb: Option<String>,
    }

    pub struct DuplicateGroupDto {
        pub date: String,
        pub keeper: String,
        pub decided: bool,
        /// Not duplicates: marks left over from earlier, to be cleared.
        pub stale: bool,
        pub members: Vec<DuplicateMemberDto>,
    }

    /// An item's AI tags, and why there may be none.
    pub struct AiTagsDto {
        /// On-device AI is turned on.
        pub enabled: bool,
        /// The item has been tagged ("Tag photos").
        pub analysed: bool,
        /// Most likely first.
        pub tags: Vec<AiTagDto>,
        /// The keywords each AI gave it with Tag with AI (ADR-039): one
        /// entry per AI, Claude, ChatGPT, Gemini in that order. A keyword
        /// two AIs gave is in both.
        pub by_ai: Vec<AiTagSourceDto>,
    }

    /// The keywords one AI gave an item (Tag with AI).
    pub struct AiTagSourceDto {
        /// `claude`, `openai` or `gemini`.
        pub provider: String,
        /// For people: "ChatGPT".
        pub name: String,
        /// Lightroom-style paths, sorted.
        pub tags: Vec<String>,
    }

    /// An AI tag on an item.
    pub struct AiTagDto {
        /// Lightroom-style path.
        pub tag: String,
        /// 0–100.
        pub confidence: u8,
    }

    /// The model download (`ai://install`).
    pub struct AiInstallProgress {
        #[ts(type = "number")]
        pub done: u64,
        #[ts(type = "number")]
        pub total: u64,
        /// Finished: null when it worked, else why not.
        pub finished: bool,
        pub error: Option<String>,
    }

    /// A folder in the sidebar's folder tree.
    pub struct FolderNode {
        /// Its own name (`May`).
        pub name: String,
        /// Its path on the volume (`2025/May`), for `Query.folder`.
        pub path: String,
        #[ts(type = "number")]
        pub count: u64,
        pub has_children: bool,
    }

    pub struct SortSpec {
        pub field: SortKey,
        pub descending: bool,
    }

    /// A view: a filtered, sorted snapshot of the library, kept by the app.
    pub struct ViewInfo {
        pub view: u32,
        #[ts(type = "number")]
        pub count: u64,
    }

    /// A view after an edit (ADR-065): how many items its query matches
    /// now, and the places in the view of those it no longer matches.
    pub struct ViewRecount {
        #[ts(type = "number")]
        pub count: u64,
        #[ts(type = "Array<number>")]
        pub gone: Vec<u64>,
    }

    /// One grid tile or details row.
    pub struct Row {
        pub id: String,
        pub name: Option<String>,
        /// Local capture time `YYYY-MM-DDTHH:MM:SS` (camera clock).
        pub captured: Option<String>,
        pub camera: Option<String>,
        pub lens: Option<String>,
        pub kind: ItemKind,
        #[ts(type = "number | null")]
        pub size: Option<u64>,
        #[ts(type = "number | null")]
        pub duration_ms: Option<i64>,
        pub rating: u8,
        pub label: Option<String>,
        /// Path of the 256 px thumbnail, if made (use `convertFileSrc`).
        pub thumb: Option<String>,
        /// Path of the 1024 px thumbnail, if made: for large grid tiles.
        pub thumb_large: Option<String>,
        /// A volume holding the original is mounted.
        pub online: bool,
    }

    /// A calendar cell.
    pub struct Bucket {
        /// `2024`, `2024-06`, `2024-06-15` or `undated`.
        pub key: String,
        #[ts(type = "number")]
        pub count: u64,
        pub cover_id: Option<String>,
        pub cover: Option<String>,
    }

    pub struct FacetItem {
        pub value: String,
        #[ts(type = "number")]
        pub count: u64,
    }

    pub struct Facets {
        pub cameras: Vec<FacetItem>,
        pub lenses: Vec<FacetItem>,
        /// Tags (keywords and AI tags), most used first.
        pub tags: Vec<FacetItem>,
    }

    pub struct VolumeItem {
        pub id: String,
        pub label: String,
        pub online: bool,
        pub mount: Option<String>,
        #[ts(type = "number")]
        pub count: u64,
        /// Files added in place that are still being read in full for their
        /// fingerprint, in the background.
        #[ts(type = "number")]
        pub unfingerprinted: u64,
    }

    pub struct EventItem {
        pub id: String,
        pub title: String,
        #[ts(type = "number")]
        pub count: u64,
    }

    pub struct ImportItem {
        pub id: String,
        #[ts(type = "number")]
        pub started_ms: i64,
        pub status: String,
        pub source: String,
        pub safe_to_format: bool,
        #[ts(type = "number")]
        pub count: u64,
    }

    pub struct Sidebar {
        pub events: Vec<EventItem>,
        pub volumes: Vec<VolumeItem>,
        pub imports: Vec<ImportItem>,
    }

    pub struct FileItem {
        /// Full path if the volume is mounted, else the path on the volume.
        pub path: String,
        pub volume: String,
        pub role: String,
        #[ts(type = "number")]
        pub size: u64,
        pub online: bool,
    }

    /// Everything the inspector shows.
    pub struct Details {
        pub id: String,
        pub name: Option<String>,
        pub kind: ItemKind,
        pub captured: Option<String>,
        pub capture_source: Option<String>,
        pub confidence: Option<String>,
        pub camera_make: Option<String>,
        pub camera_model: Option<String>,
        pub lens: Option<String>,
        #[ts(type = "number | null")]
        pub duration_ms: Option<i64>,
        pub rating: u8,
        pub label: Option<String>,
        pub comment: Option<String>,
        /// Lightroom-style paths (`Places|Lake`).
        pub keywords: Vec<String>,
        pub gps: Option<GpsItem>,
        pub event: Option<String>,
        /// An edited copy of a RAW (ADR-069): the RAW's file name
        /// (`A7405195.ARW`) its keywords, rating, label and comment came from.
        pub derived_from: Option<String>,
        pub files: Vec<FileItem>,
        pub preview: Option<String>,
        pub proxy: Option<String>,
        pub online: bool,
    }

    pub struct GpsItem {
        pub lat: f64,
        pub lon: f64,
        /// Given by the name of the place (ADR-103), not by the camera.
        pub from_place: bool,
    }

    /// Which assets an edit applies to: explicit ids, and/or index ranges
    /// `[from, to)` of a view.
    #[derive(Default)]
    pub struct Selection {
        #[serde(default)]
        pub ids: Vec<String>,
        pub view: Option<u32>,
        #[serde(default)]
        #[ts(type = "Array<[number, number]>")]
        pub ranges: Vec<(u64, u64)>,
    }

    /// What the selected items have in common (the inspector with several
    /// selected). A field is `null` with `…Mixed` set when they differ.
    pub struct SelectionSummary {
        #[ts(type = "number")]
        pub count: u64,
        /// `null` when the ratings differ.
        pub rating: Option<u8>,
        pub label: Option<String>,
        pub label_mixed: bool,
        pub comment: Option<String>,
        pub comment_mixed: bool,
        /// Every keyword on any of them; on all of them when `count` equals
        /// the summary's `count`.
        pub keywords: Vec<KeywordCount>,
        /// Every on-device AI tag on any of them, with how many carry it.
        pub ai_tags: Vec<KeywordCount>,
    }

    pub struct KeywordCount {
        /// Lightroom-style path (`Places|Lake`).
        pub keyword: String,
        #[ts(type = "number")]
        pub count: u64,
    }

    /// Result of an edit. Large selections run in the background and report
    /// with `edit://progress` and `edit://done` events.
    pub struct EditResult {
        #[ts(type = "number")]
        pub changed: u64,
        pub background: bool,
    }

    pub struct EditProgress {
        #[ts(type = "number")]
        pub done: u64,
        #[ts(type = "number")]
        pub total: u64,
        pub finished: bool,
        pub errors: Vec<String>,
    }

    pub struct RenderSummary {
        #[ts(type = "number")]
        pub queued: u64,
        #[ts(type = "number")]
        pub running: u64,
        #[ts(type = "number")]
        pub done: u64,
        #[ts(type = "number")]
        pub failed: u64,
        pub paused: Option<String>,
        #[ts(type = "number")]
        pub cache_bytes: u64,
        #[ts(type = "number")]
        pub cache_max: u64,
        #[ts(type = "number")]
        pub kept_offline: u64,
    }

    /// `render://thumbs`: thumbnails that just became available.
    pub struct ThumbsReady {
        pub ids: Vec<String>,
        /// Thumbnails of any item may have changed (cache names were
        /// repaired): reload every row on screen.
        pub all: bool,
    }

    /// `device://card`: a Sony card was inserted (or removed).
    pub struct CardNotice {
        pub card: String,
        pub label: String,
        pub mount: String,
        pub known: bool,
        #[ts(type = "number")]
        pub items: u64,
        #[ts(type = "number")]
        pub new_items: u64,
        pub preset: Option<String>,
        pub removed: bool,
    }

    /// One asset on a card.
    pub struct CardItem {
        pub key: String,
        pub kind: ItemKind,
        /// Relative to the card; the original first.
        pub files: Vec<String>,
        #[ts(type = "number")]
        pub size: u64,
        /// Local day `YYYY-MM-DD` (from the file time).
        pub day: Option<String>,
        /// Not in the library yet.
        pub new: bool,
    }

    pub struct CardScan {
        pub mount: String,
        pub label: String,
        pub card: Option<String>,
        pub known: bool,
        pub preset: Option<String>,
        pub items: Vec<CardItem>,
    }

    pub struct Preset {
        pub name: String,
        pub destinations: Vec<String>,
        pub template: String,
        pub event: Option<String>,
    }

    pub struct ImportRequest {
        pub mount: String,
        pub label: String,
        pub destinations: Vec<String>,
        pub template: String,
        pub event: Option<String>,
        /// `CardItem.key`s to import.
        pub keys: Vec<String>,
    }

    pub struct DestinationSpace {
        pub destination: String,
        #[ts(type = "number")]
        pub needed: u64,
        #[ts(type = "number | null")]
        pub free: Option<u64>,
    }

    /// What an import would do (no writes).
    pub struct ImportCheck {
        pub ok: bool,
        /// Why it cannot run (same disk, missing folder, bad template…).
        pub problem: Option<String>,
        pub space: Vec<DestinationSpace>,
        /// Destination name of the first selected item, as an example.
        pub example: Option<String>,
    }

    /// `import://progress`.
    pub struct ImportProgress {
        pub session: String,
        #[ts(type = "number")]
        pub files_done: u64,
        #[ts(type = "number")]
        pub bytes_done: u64,
        #[ts(type = "number")]
        pub bytes_total: u64,
        pub current: Option<String>,
        pub phase: Option<String>,
    }

    /// `import://done`.
    pub struct ImportResult {
        pub session: Option<String>,
        pub safe_to_format: bool,
        pub not_safe: Vec<String>,
        #[ts(type = "number")]
        pub catalogued: u64,
        pub failed: Vec<String>,
        pub cancelled: bool,
        pub error: Option<String>,
    }
}

/// Type filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/bindings/")]
pub enum KindFilter {
    Photo,
    Video,
    Raw,
}

/// What an item is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/bindings/")]
pub enum ItemKind {
    Photo,
    Video,
    Raw,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/bindings/")]
pub enum SortKey {
    Date,
    Name,
    Camera,
    Lens,
    Type,
    Size,
    Duration,
    Rating,
}

/// Calendar level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "level", rename_all = "camelCase")]
#[ts(export, export_to = "../../src/bindings/")]
pub enum CalendarLevelDto {
    Years,
    Months { year: i32 },
    Days { year: i32, month: u32 },
}

dto! {
    /// What the viewer can toggle between for an asset.
    pub struct AssetMembers {
        /// RAW + JPEG (or HEIF): the viewer offers a JPEG | RAW toggle.
        pub has_pair: bool,
        /// The asset is a RAW alone.
        pub raw_only: bool,
        pub online: bool,
    }

    /// Frame rate, start timecode and size of a video, for the viewer.
    pub struct VideoInfo {
        pub fps_num: u32,
        pub fps_den: u32,
        /// `HH:MM:SS:FF`, `;` before the frames when drop-frame.
        pub start_timecode: Option<String>,
        #[ts(type = "number | null")]
        pub duration_ms: Option<i64>,
        pub width: u32,
        pub height: u32,
    }

    /// One asset before and after a time shift.
    pub struct ShiftSample {
        pub id: String,
        pub name: Option<String>,
        pub before: String,
        pub after: String,
    }

    /// What a time shift would do (no writes).
    pub struct TimeShiftPreview {
        /// Seconds to add to every selected capture time.
        #[ts(type = "number")]
        pub offset_s: i64,
        /// Assets that will be shifted.
        #[ts(type = "number")]
        pub total: u64,
        /// Selected assets with no capture time (left alone).
        #[ts(type = "number")]
        pub undated: u64,
        /// The first few, in capture order.
        pub samples: Vec<ShiftSample>,
        /// The reference photo's current time.
        pub reference_before: String,
    }

    /// One backup or verify run.
    pub struct HistoryRun {
        /// `backup` or `verify`.
        pub kind: String,
        #[ts(type = "number")]
        pub started_ms: i64,
        #[ts(type = "number")]
        pub finished_ms: i64,
        pub destination: Option<String>,
        pub volume: Option<String>,
        pub label: String,
        #[ts(type = "number")]
        pub files: u64,
        #[ts(type = "number")]
        pub bytes: u64,
        #[ts(type = "number")]
        pub problems: u64,
        pub cancelled: bool,
        pub ok: bool,
    }

    /// A folder or drive backed up to before.
    pub struct BackupDestination {
        pub volume: String,
        pub label: String,
        pub path: Option<String>,
        pub online: bool,
        #[ts(type = "number | null")]
        pub last_backup_ms: Option<i64>,
        /// Last verify with no problems.
        #[ts(type = "number | null")]
        pub last_verified_ms: Option<i64>,
    }

    pub struct BackupOverview {
        pub destinations: Vec<BackupDestination>,
        /// Newest first.
        pub runs: Vec<HistoryRun>,
        /// A backup or verify is running.
        pub busy: bool,
    }

    /// One group of a library report breakdown (Tools → Report).
    pub struct ReportGroup {
        /// `2024`, `2024-06`, `2024-06-01`, a camera, lens or extension;
        /// null when unknown (shown as `Unknown`).
        pub group: Option<String>,
        /// Photos plus videos.
        #[ts(type = "number")]
        pub items: u64,
        /// Null in the file type and drive breakdowns (not split there).
        #[ts(type = "number | null")]
        pub photos: Option<u64>,
        #[ts(type = "number | null")]
        pub videos: Option<u64>,
        /// Every file of the items (both halves of a RAW+JPEG pair), one
        /// copy of each.
        #[ts(type = "number")]
        pub files: u64,
        #[ts(type = "number")]
        pub bytes: u64,
    }

    /// Every copy on one drive.
    pub struct ReportDrive {
        pub volume: String,
        pub online: bool,
        /// `group` is the drive's name.
        pub row: ReportGroup,
    }

    /// Tools → Report: totals and every breakdown.
    pub struct LibraryReport {
        pub totals: ReportGroup,
        /// Newest first, unknown last.
        pub years: Vec<ReportGroup>,
        pub months: Vec<ReportGroup>,
        pub days: Vec<ReportGroup>,
        /// Most items first, unknown last.
        pub cameras: Vec<ReportGroup>,
        pub lenses: Vec<ReportGroup>,
        pub file_types: Vec<ReportGroup>,
        pub drives: Vec<ReportDrive>,
    }

    /// Tools → Report → Aircraft: the totals.
    pub struct AircraftReportTotals {
        /// Items with the Airplane tag or an aircraft keyword.
        #[ts(type = "number")]
        pub photos: u64,
        /// The same, copies of one picture in several folders counted once.
        #[ts(type = "number")]
        pub shots: u64,
        /// Items with an airline, type or registration keyword.
        #[ts(type = "number")]
        pub with_marks: u64,
        #[ts(type = "number")]
        pub with_airline: u64,
        #[ts(type = "number")]
        pub with_type: u64,
        #[ts(type = "number")]
        pub with_registration: u64,
        #[ts(type = "number")]
        pub airlines: u64,
        #[ts(type = "number")]
        pub types: u64,
        #[ts(type = "number")]
        pub registrations: u64,
        /// Read aircraft results not yet accepted or dismissed.
        #[ts(type = "number")]
        pub waiting_review: u64,
        /// Aircraft photos naming no airline, type or registration.
        #[ts(type = "number")]
        pub nothing_named: u64,
        /// Photos with a registration from 2023 on with no flight
        /// information (no Add route keyword).
        #[ts(type = "number")]
        pub registration_no_flight: u64,
    }

    /// A question in plain English, understood (ADR-064).
    pub struct AskAnswer {
        /// The search it means.
        pub query: Query,
        /// The search in words ("Aircraft photos · with KLM").
        pub understood: String,
        /// Who understood it: "this computer", or the AI's name.
        pub by: String,
        /// Words not understood (searched as words), or why the AI was not
        /// used.
        pub note: Option<String>,
    }

    /// One airline, type or registration of the aircraft report.
    pub struct AircraftReportRow {
        pub name: String,
        /// The keyword path that shows its photos (`Aircraft|Airline|KLM`).
        pub path: String,
        #[ts(type = "number")]
        pub photos: u64,
        /// Different registrations on these photos (0 for a registration).
        #[ts(type = "number")]
        pub registrations: u64,
        /// Most photos first, at most three; empty for the row's own kind.
        pub airlines: Vec<String>,
        pub types: Vec<String>,
        /// First and last capture day, `YYYY-MM-DD`.
        pub first: Option<String>,
        pub last: Option<String>,
        /// When the aircraft was built (`2014` or `2014-03-05`;
        /// registrations only). Its age is worked out where shown.
        pub built: Option<String>,
    }

    /// One year of the aircraft report.
    pub struct AircraftReportYear {
        /// Null for undated items.
        pub year: Option<String>,
        #[ts(type = "number")]
        pub photos: u64,
        #[ts(type = "number")]
        pub with_marks: u64,
    }

    /// One step of the aircraft report's drill-down: an airline, a type
    /// under it, or a registration under that.
    pub struct AircraftReportGroup {
        /// Null: the photos that name none at this step.
        pub name: Option<String>,
        #[ts(type = "number")]
        pub photos: u64,
        /// The next step down, most photos first (none for a registration).
        pub children: Vec<AircraftReportGroup>,
    }

    /// One photo of Fill in route keywords.
    pub struct RouteFillItemDto {
        pub id: String,
        pub name: String,
        /// `waiting`, `done` or `nothing`.
        pub state: String,
        /// Its route keywords now (`Aircraft|To|YYZ`, …); what was added
        /// is those not in `had`.
        pub added: Vec<String>,
        /// Its route keywords before (from `aircraft_route_fill`).
        pub had: Vec<String>,
        /// Why nothing was added.
        pub message: Option<String>,
        /// Flight numbers to choose from (several fly its airports).
        pub choices: Vec<String>,
    }

    /// Fill in route keywords: each photo, and how many are left.
    pub struct RouteFillDto {
        pub pending: u32,
        pub items: Vec<RouteFillItemDto>,
    }

    /// One flight of the flight report.
    pub struct FlightReportRowDto {
        pub date: Option<String>,
        pub time: Option<String>,
        pub flight: Option<String>,
        pub from: Option<String>,
        pub from_country: Option<String>,
        pub to: Option<String>,
        pub to_country: Option<String>,
        pub airline: Option<String>,
        pub registration: Option<String>,
        pub aircraft_type: Option<String>,
        pub photos: u32,
        pub first_photo: Option<String>,
        /// Its keywords that open its photos (`Aircraft|Registration|…`, …).
        pub tags: Vec<String>,
    }

    /// Tools → Report → Flights.
    pub struct FlightReportDto {
        /// Newest first.
        pub flights: Vec<FlightReportRowDto>,
        /// Photos with a registration but no route keyword.
        pub without_route: u32,
    }

    /// The items of one country, city and place name together.
    pub struct PlaceReportRowDto {
        pub country: Option<String>,
        pub city: Option<String>,
        pub name: Option<String>,
        /// Where in the place (ADR-106).
        pub spot: Option<String>,
        pub photos: u32,
        pub videos: u32,
        /// `YYYY-MM-DD`.
        pub first: Option<String>,
        pub last: Option<String>,
    }

    /// Tools → Report → Location.
    pub struct PlaceReportDto {
        /// By country, city and place name; where one is missing, last.
        pub rows: Vec<PlaceReportRowDto>,
        /// Items with no location at all.
        pub no_place_photos: u32,
        pub no_place_videos: u32,
    }

    /// Tools → Report → Aircraft.
    pub struct AircraftReport {
        pub totals: AircraftReportTotals,
        /// Most photos first.
        pub airlines: Vec<AircraftReportRow>,
        pub types: Vec<AircraftReportRow>,
        pub registrations: Vec<AircraftReportRow>,
        /// Oldest first, undated last.
        pub years: Vec<AircraftReportYear>,
        /// Airline › type › registration, most photos first, unnamed last.
        pub by_airline: Vec<AircraftReportGroup>,
    }

    /// A month of a sidebar tree's year.
    pub struct NameTreeMonth {
        /// 1–12.
        pub month: u32,
        #[ts(type = "number")]
        pub photos: u64,
    }

    /// A year of a sidebar tree's name.
    pub struct NameTreeYear {
        /// Null: the photos with no date.
        pub year: Option<i32>,
        #[ts(type = "number")]
        pub photos: u64,
        /// Oldest first.
        pub months: Vec<NameTreeMonth>,
    }

    /// A person of the sidebar's tree by face › year › month (ADR-053).
    pub struct NameTreeNode {
        /// Null: the photos with a face that has no name.
        pub name: Option<String>,
        #[ts(type = "number")]
        pub photos: u64,
        /// Oldest first, undated last.
        pub years: Vec<NameTreeYear>,
    }

    /// One group of the sidebar's tree by subject (ADR-091).
    pub struct SubjectGroupDto {
        pub name: String,
        /// Each once, also when under several of its subjects.
        #[ts(type = "number")]
        pub photos: u64,
        /// Its subjects that hold any photo, A to Z.
        pub subjects: Vec<NameTreeNode>,
        /// Of a group without subjects (No subject yet): its years.
        pub years: Vec<NameTreeYear>,
        /// Every subject it can hold (none for the last groups).
        pub all: Vec<String>,
    }

    /// `maint://progress`: a backup, verify or folder scan is running.
    pub struct MaintProgress {
        /// `backup`, `verify` or `folder`.
        pub kind: String,
        #[ts(type = "number")]
        pub bytes_done: u64,
        #[ts(type = "number")]
        pub bytes_total: u64,
        #[ts(type = "number")]
        pub files_done: u64,
        pub current: Option<String>,
    }

    /// `maint://done`.
    pub struct MaintDone {
        pub kind: String,
        /// The run as recorded in the history (absent on an error).
        pub run: Option<HistoryRun>,
        /// Up to 20 problems, one line each.
        pub problems: Vec<String>,
        pub error: Option<String>,
    }

    /// `folder://done`: adding (or scanning again) a folder in place finished.
    pub struct FolderDone {
        /// The folder as chosen.
        pub folder: String,
        /// Its volume and name in the library (absent on an error).
        pub volume: Option<String>,
        pub label: Option<String>,
        #[ts(type = "number")]
        pub items: u64,
        #[ts(type = "number")]
        pub files: u64,
        /// Items that took ratings or labels from Lightroom or Keepsake sidecars.
        #[ts(type = "number")]
        pub with_sidecars: u64,
        /// Files that are not photos or videos, left out.
        #[ts(type = "number")]
        pub other_files: u64,
        /// Up to 20 problems, one line each.
        pub problems: Vec<String>,
        pub cancelled: bool,
        pub error: Option<String>,
        /// A folder already in the library, or one folder of it, scanned
        /// again from the sidebar (not added).
        pub scanned_again: bool,
        /// Scanned by itself, because new files came into it (ADR-069):
        /// nothing to announce, and the views wait for the user.
        pub auto: bool,
    }

    /// `folder://saved`: a folder being added has more of its items in the
    /// library. Sent once it is in the library (with what an earlier scan
    /// saved), then after every saved batch, so the views can update.
    pub struct FolderSaved {
        /// The folder as chosen.
        pub folder: String,
        /// Its items and files in the library so far.
        #[ts(type = "number")]
        pub items: u64,
        #[ts(type = "number")]
        pub files: u64,
    }

    /// An application in the Open in menu for one item.
    pub struct OpenChoice {
        /// The program, as set in Settings; empty for the system default.
        pub app: String,
        /// Its name for people (`Photoshop`, `Topaz Photo`, `System default`).
        pub name: String,
        /// The one Ctrl+O uses.
        pub default: bool,
    }

    /// Where an item's original file is, for Show in Explorer / Finder.
    pub struct OriginalPlace {
        /// The file is on a connected drive: it can be shown.
        pub online: bool,
        /// Its absolute path, while its drive is connected.
        pub path: Option<String>,
        /// Why it cannot be shown ("Drive not connected (Card A)"), if not.
        pub problem: Option<String>,
        /// The file manager's name for the menu: "Explorer", "Finder".
        pub manager: String,
    }

    /// One metadata tag: ExifTool's name (`ExposureTime`) and its value as text.
    pub struct MetaTagDto {
        pub name: String,
        pub value: String,
    }

    /// The tags of one group (`IFD0`, `ExifIFD`, `GPS`, `Sony`, `XMP-xmp`, `File`…).
    pub struct MetaGroupDto {
        pub group: String,
        pub tags: Vec<MetaTagDto>,
    }

    /// Every metadata tag of an item's file (the inspector's "All metadata").
    pub struct FileMetadata {
        /// The file read: its name only.
        pub file: String,
        pub groups: Vec<MetaGroupDto>,
    }

    /// An "Open in" application for one file type.
    pub struct OpenApp {
        /// Lower-case extension without the dot (`arw`).
        pub ext: String,
        pub app: String,
    }

    /// The settings screen.
    pub struct SettingsInfo {
        pub library: Option<String>,
        /// The cache folder in use.
        pub cache_dir: String,
        /// Set by the user (else the system cache folder).
        pub cache_dir_custom: bool,
        #[ts(type = "number")]
        pub cache_max_bytes: u64,
        #[ts(type = "number")]
        pub cache_bytes: u64,
        /// `None`: automatic.
        pub workers: Option<u32>,
        pub workers_default: u32,
        pub proxy_workers: u32,
        pub pause_on_battery: bool,
        pub open_apps: Vec<OpenApp>,
        /// When a card is inserted: import it by itself.
        pub import: ImportPrefs,
        /// Where `config.toml` is.
        pub config_file: String,
    }

    /// What happens when a camera card is inserted.
    pub struct ImportPrefs {
        /// Import new items by itself (else the import window asks).
        pub auto: bool,
        /// Where they are copied.
        pub destination: Option<String>,
        /// Folder layout (`{yyyy}/{month}/{yyyy}-{mm}-{dd}/{orig}`).
        pub template: String,
    }

    /// Changes from the settings screen (every field is the new value).
    pub struct SettingsUpdate {
        /// `None`: the system cache folder.
        pub cache_dir: Option<String>,
        #[ts(type = "number")]
        pub cache_max_bytes: u64,
        pub workers: Option<u32>,
        pub proxy_workers: u32,
        pub pause_on_battery: bool,
        pub open_apps: Vec<OpenApp>,
        pub import: ImportPrefs,
    }

    /// Backup → Database only (ADR-088).
    pub struct LibraryBackupPrefs {
        /// By themselves, once there is a folder.
        pub auto: bool,
        pub folder: Option<String>,
        /// Once a week instead of once a day.
        pub weekly: bool,
        /// Days, then weeks; made weekly: weeks, then months.
        pub keep_recent: u32,
        pub keep_older: u32,
    }

    pub struct LibraryBackupItem {
        pub name: String,
        #[ts(type = "number")]
        pub made_ms: i64,
        #[ts(type = "number")]
        pub bytes: u64,
        /// Photos and videos in its catalog.
        #[ts(type = "number")]
        pub items: u64,
    }

    pub struct LibraryBackupInfo {
        pub prefs: LibraryBackupPrefs,
        /// The folder is there.
        pub connected: bool,
        /// Newest first.
        pub backups: Vec<LibraryBackupItem>,
        /// `backup` or `restore`, while one runs; `restart` when a restore
        /// is ready.
        pub running: Option<String>,
        /// `catalog`, `sidecars` or `checking`.
        pub step: Option<String>,
        pub problem: Option<String>,
    }

    pub struct SettingsSaved {
        pub settings: SettingsInfo,
        /// The cache moved: the previous folder, whose files can be removed.
        pub old_cache: Option<String>,
    }
}

dto! {
    /// Read aircraft's review window (ADR-041): how sure, in percent, a
    /// line must be for each kind of mark to be offered.
    pub struct AircraftConfidenceDto {
        pub registration_pct: u8,
        pub airline_pct: u8,
        pub type_pct: u8,
        /// The same-shot window, seconds either side (1–60).
        pub same_shot_s: u8,
    }

    /// A possible mark and how surely it was read (percent).
    pub struct ScoredMarkDto {
        pub name: String,
        pub pct: u8,
    }

    /// One read photo in the review window.
    pub struct AircraftReviewItemDto {
        pub id: String,
        pub name: Option<String>,
        /// Its thumbnail file, when made.
        pub thumb: Option<String>,
        /// `waiting`, `accepted` or `dismissed`.
        pub review: String,
        /// Read from the full-size picture (else from the thumbnail).
        pub full_size: bool,
        /// Every possible mark, most surely read first.
        pub registrations: Vec<ScoredMarkDto>,
        pub airlines: Vec<ScoredMarkDto>,
        pub types: Vec<ScoredMarkDto>,
        /// Fins (fleet numbers) read: not marks, shown beside them.
        pub fins: Vec<ScoredMarkDto>,
        /// The type the picture looks like, when one stands out.
        pub looks_like: Option<String>,
        /// The keywords offered at the window's confidence (`A|B|C`).
        pub offered: Vec<String>,
        /// Of those, the ones not ticked at first (a painted type the
        /// online lookup disagrees with).
        pub unticked: Vec<String>,
        /// Of those, the ones the online lookup gave.
        pub from_lookup: Vec<String>,
        /// What the lookup said about its registrations.
        pub lookups: Vec<AircraftLookupDto>,
        /// The photos of its shot: taken one after another by the same
        /// camera and lens, no more than the same-shot gap apart; `None`:
        /// not looked for (the photo is not on screen).
        pub neighbours: Option<Vec<AircraftNeighbourDto>>,
        /// For each registration read on it or on the alike photos of its
        /// shot, on how many of them (this one too), most first (ADR-051).
        pub same_shot: Vec<ShotMarkDto>,
        /// How many photos those are (this one too; 1: no shot).
        pub shot_photos: u32,
        /// Registrations read one look-alike letter off a known aircraft,
        /// offered as that one.
        pub near: Vec<AircraftNearDto>,
        /// A registration offered from the airline's fin read (ADR-052).
        pub from_fin: Option<AircraftFromFinDto>,
        /// What an AI read when asked (Read aircraft with AI, ADR-060).
        pub cloud: Option<AircraftCloudReadDto>,
        /// Registrations worked out from what an AI read (ADR-061), offered
        /// among the keywords.
        pub worked_out: Vec<AircraftWorkedOutDto>,
        /// The flight of the registration offered, while it is asked for
        /// (a photo read on its own, ADR-073); `None`: not asked.
        pub flight: Option<AircraftFlightDto>,
    }

    /// The flight of the registration a photo read on its own is offered,
    /// at its time (ADR-073): Add route's answer, not accepted yet.
    pub struct AircraftFlightDto {
        /// The registration asked about.
        pub registration: String,
        /// As Add route's: `waiting`, `later`, `failed`, `no-transponder`,
        /// `nothing`, `none-near`, `found` or `several`.
        pub state: String,
        /// `opensky` or `flightradar`.
        pub source: Option<String>,
        /// Why asking failed (or will be tried again).
        pub error: Option<String>,
        pub choices: Vec<RouteChoiceDto>,
    }

    /// A registration worked out from what an AI read (ADR-061).
    pub struct AircraftWorkedOutDto {
        pub registration: String,
        /// `ai` (the AI worked it out), `partial` (the partial registration
        /// read fits it), `name` (photos tagged with the aircraft's name
        /// have it) or `online` (the AI's web search).
        pub by: String,
        /// What it came from: the AI's words, the partial registration, the
        /// name, or the page found.
        pub detail: String,
        /// The only registration that way gave.
        pub alone: bool,
    }

    /// What an AI's web search found from a photo's markings (ADR-061).
    pub struct AircraftOnlineDto {
        /// The registration found (shaped like one); `None`: none.
        pub registration: Option<String>,
        pub said: String,
        /// The page it found it on.
        pub source: String,
        pub why: String,
        /// What was searched for (the markings, no photo).
        pub asked: String,
        /// Why the search failed (empty: it did not).
        pub problem: String,
    }

    /// What an AI read on a photo, and how it came to it (ADR-060).
    pub struct AircraftCloudReadDto {
        /// `Claude`, `ChatGPT`, `Gemini`.
        pub provider_name: String,
        pub model: String,
        /// The registration offered (shaped like one); `None`: none.
        pub registration: Option<String>,
        /// What it wrote, before that check.
        pub said: String,
        /// `high`, `medium`, `low` or `none`.
        pub sure: String,
        /// The confidence its registration is kept with, 0–100.
        pub pct: u8,
        /// The airline, as on the airline list.
        pub airline: Option<String>,
        pub airline_said: String,
        pub aircraft_type: String,
        /// Its reasoning, in its words.
        pub reasoning: String,
        /// Cropped to the aircraft (else the whole photo was sent).
        pub cropped: bool,
        /// The size sent, `[width, height]`.
        pub sent: Vec<u32>,
        #[ts(type = "number")]
        pub made_ms: i64,
        /// The photographer's hint sent with the question (empty: none).
        pub hint: String,
        /// Where it read the registration (empty: not said).
        pub registration_where: String,
        /// The fin it read (a number), and as it wrote it.
        pub fin: Option<String>,
        pub fin_said: String,
        pub fin_where: String,
        /// How sure it was of the fin, 0–100.
        pub fin_pct: u8,
        /// Part of a registration painted on its own (`ZS`).
        pub partial: Option<String>,
        pub partial_where: String,
        /// The aircraft's own name painted on it.
        pub name: String,
        /// The registration it worked out rather than read, and how.
        pub worked_out: Option<String>,
        pub worked_out_why: String,
        /// What its web search found, when one was made.
        pub online: Option<AircraftOnlineDto>,
    }

    /// A registration and on how many photos of a shot it was read.
    pub struct ShotMarkDto {
        pub name: String,
        pub photos: u32,
    }

    /// A registration read (`read`) offered as the known aircraft it was
    /// most likely read off (`real`), known to `by`: `register` (a national
    /// register) or `adsbdb`.
    pub struct AircraftNearDto {
        pub read: String,
        pub real: String,
        pub by: String,
    }

    /// A registration offered from the airline's fin (ADR-052).
    pub struct AircraftFromFinDto {
        pub registration: String,
        pub airline: String,
        pub fin: String,
        /// How surely the fin was read, 0–100.
        pub pct: u8,
        /// Where the airline came from: `read` on the photo, the photo's
        /// `keyword`, or the fin `table` alone (neither).
        pub airline_by: String,
    }

    /// What the online lookup (adsbdb.com) said about a registration.
    pub struct AircraftLookupDto {
        pub registration: String,
        /// The service knows it.
        pub known: bool,
        pub aircraft_type: Option<String>,
        pub airline: Option<String>,
        pub owner: Option<String>,
        pub country: Option<String>,
        /// When it was built (`2014` or `2014-03-05`), from OpenSky's
        /// aircraft database on this computer.
        pub built: Option<String>,
    }

    /// A photo taken just before or after a read one.
    pub struct AircraftNeighbourDto {
        pub id: String,
        pub name: Option<String>,
        pub thumb: Option<String>,
        /// Seconds after the read photo (before: below zero).
        pub seconds: f32,
        /// How alike, in percent, when both were analysed by On-device AI.
        pub similarity_pct: Option<u8>,
        /// Alike enough to be the same shot: ticked at first.
        pub alike: bool,
    }

    /// Another photo of the same registration, and the keywords it lacks.
    pub struct SamePlaneDto {
        pub id: String,
        pub name: Option<String>,
        pub thumb: Option<String>,
        pub missing: Vec<String>,
    }

    /// The review window's photos: those read so far, and how reading the
    /// rest is getting on.
    pub struct AircraftReviewDto {
        pub items: Vec<AircraftReviewItemDto>,
        pub confidence: AircraftConfidenceDto,
        #[ts(type = "number")]
        pub total: u64,
        /// Read (with this version).
        #[ts(type = "number")]
        pub read: u64,
        /// Still to read.
        #[ts(type = "number")]
        pub pending: u64,
        /// Could not be read.
        #[ts(type = "number")]
        pub failed: u64,
        pub problem: Option<String>,
    }
}

dto! {
    /// Edit suggestions (ADR-042): one edit, and how to do it in each
    /// program (empty: that program has no tool for it).
    pub struct EditSuggestionDto {
        pub title: String,
        pub why: String,
        pub photoshop: String,
        pub topaz: String,
        /// The Camera Raw sliders it moves (ADR-070); null when none.
        pub camera_raw: Option<CameraRawDto>,
        /// Those sliders for people: `Exposure +0.40, Shadows +20`.
        pub camera_raw_text: String,
    }

    /// Camera Raw slider values (ADR-070); null leaves a slider alone.
    #[derive(Default)]
    pub struct CameraRawDto {
        pub exposure: Option<f32>,
        pub contrast: Option<i32>,
        pub highlights: Option<i32>,
        pub shadows: Option<i32>,
        pub whites: Option<i32>,
        pub blacks: Option<i32>,
        pub dehaze: Option<i32>,
        pub vibrance: Option<i32>,
        pub luminance_nr: Option<i32>,
        pub color_nr: Option<i32>,
    }

    /// One line of what Keepsake measured: "Highlights", "3% blown out".
    pub struct MeasuredDto {
        pub label: String,
        pub value: String,
    }

    /// What an AI advised.
    pub struct AiAdviceDto {
        /// The provider's id (`claude`) and name (`Claude`).
        pub provider: String,
        pub provider_name: String,
        pub model: String,
        pub summary: String,
        pub suggestions: Vec<EditSuggestionDto>,
        #[ts(type = "number")]
        pub made_ms: i64,
    }

    /// A question to an AI on its way, or one that failed.
    pub struct AskingDto {
        pub provider: String,
        pub provider_name: String,
        /// Still to be answered; else it failed for good.
        pub pending: bool,
        pub problem: Option<String>,
    }

    /// A photo for the Edit suggestions window (ADR-076): its id and the
    /// name shown for it.
    pub struct EditPhotoDto {
        pub id: String,
        pub title: String,
    }

    /// One photo's ticked Camera Raw sliders, for Send to Camera Raw on
    /// several photos (ADR-076).
    pub struct CameraRawPicksDto {
        pub id: String,
        pub picks: Vec<CameraRawDto>,
    }

    /// A photo's edit suggestions. `waiting`: its preview is being made
    /// first (ask again shortly); nothing else is filled in.
    pub struct EditAdviceDto {
        pub id: String,
        pub waiting: bool,
        pub measured: Vec<MeasuredDto>,
        /// One sentence on what the measurements found.
        pub summary: String,
        pub suggestions: Vec<EditSuggestionDto>,
        #[ts(type = "number")]
        pub made_ms: i64,
        pub ai: Option<AiAdviceDto>,
        pub asking: Option<AskingDto>,
    }
}

dto! {
    /// The app crashed last time: shown once at start-up.
    pub struct CrashNotice {
        /// The crash file's name in the log folder.
        pub file: String,
        /// Where it happened, in a line.
        pub summary: String,
    }
}

/// Which member of an asset to show or open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "../../src/bindings/")]
pub enum MemberDto {
    Primary,
    Raw,
}

dto! {
    /// Settings → Flickr (ADR-046): whether the API key is saved and who
    /// is signed in. The key, secret and tokens never travel to the UI.
    pub struct FlickrStatusDto {
        pub has_app: bool,
        pub signed_in: bool,
        pub username: Option<String>,
        /// A sign-in is under way: the code Flickr shows is awaited.
        pub awaiting_code: bool,
        /// Photos uploaded so far (at least once).
        #[ts(type = "number")]
        pub uploaded: u64,
    }

    /// One earlier upload of a photo.
    pub struct FlickrUploadDto {
        pub url: String,
        /// `public`, `friends_family`, `friends`, `family` or `private`.
        pub privacy: String,
        /// `YYYY-MM-DD`.
        pub date: String,
    }

    /// One photo of the Upload to Flickr window.
    pub struct FlickrItemDto {
        pub id: String,
        pub name: String,
        pub thumb: Option<String>,
        pub title: String,
        pub description: String,
        /// The tags suggested: its keywords, flattened, and its camera.
        pub tags: Vec<String>,
        /// Videos are not uploaded.
        pub video: bool,
        /// Where it can go on Flickr's map: `yes`, `private` (never) or
        /// `unknown` (no coordinates).
        pub on_map: String,
        /// Its uploads so far, newest first.
        pub uploads: Vec<FlickrUploadDto>,
    }

    /// The Upload to Flickr window: the photos, and the account.
    pub struct FlickrPrepareDto {
        pub items: Vec<FlickrItemDto>,
        pub status: FlickrStatusDto,
    }

    /// One photo to upload, as the user left it.
    pub struct FlickrRequestDto {
        pub id: String,
        pub title: String,
        pub description: String,
        pub tags: Vec<String>,
        /// The groups to put it in once uploaded (public photos only).
        pub groups: Vec<String>,
    }

    /// One of the user's Flickr groups (ADR-105).
    pub struct FlickrGroupDto {
        pub id: String,
        pub name: String,
        /// Its page on Flickr.
        pub url: String,
        /// The user is an administrator of it.
        pub mine: bool,
        pub invite_only: bool,
        #[ts(type = "number")]
        pub members: u64,
        /// Photos in it, everyone's and the user's.
        #[ts(type = "number")]
        pub photos: u64,
        #[ts(type = "number")]
        pub yours: u64,
        /// An administrator looks at each photo first.
        pub moderated: bool,
        /// How many it takes: `3 a day` (null: no limit known).
        pub limit: Option<String>,
        /// How many more it took when it was read.
        #[ts(type = "number | null")]
        pub room: Option<i64>,
        /// Its limits and photos are read, not only its name.
        pub read: bool,
        /// Why they could not be.
        pub problem: Option<String>,
    }

    /// The user's groups, and how reading them stands.
    pub struct FlickrGroupsDto {
        pub signed_in: bool,
        pub username: Option<String>,
        pub reading: bool,
        #[ts(type = "number")]
        pub done: u64,
        #[ts(type = "number")]
        pub total: u64,
        /// Why the last reading ended early.
        pub error: Option<String>,
        /// When the oldest was read, `YYYY-MM-DD HH:MM`.
        pub read_at: Option<String>,
        /// Those the user runs first, then by name.
        pub groups: Vec<FlickrGroupDto>,
    }

    /// A photo in the upload window, to find its groups.
    pub struct FlickrAskDto {
        pub title: String,
        pub tags: Vec<String>,
    }

    /// A group a photo fits, and the tags that say so.
    pub struct FlickrFitDto {
        pub group: String,
        pub why: Vec<String>,
    }

    /// How putting a photo in a group stands.
    pub struct FlickrInGroupDto {
        pub name: String,
        /// `waiting`, `added`, `with_admin` or `refused`.
        pub state: String,
        pub why: Option<String>,
    }

    /// How putting a photo on Flickr's map stands (ADR-110).
    pub struct FlickrOnMapDto {
        /// `waiting`, `shown` or `refused`.
        pub state: String,
        pub why: Option<String>,
        /// The user has to say on Flickr who sees locations first.
        pub setting: bool,
    }

    /// The photos uploaded with Keepsake, and Flickr's map.
    pub struct FlickrMapDto {
        /// Not there, or not where their place is now.
        #[ts(type = "number")]
        pub ready: u64,
        #[ts(type = "number")]
        pub shown: u64,
        #[ts(type = "number")]
        pub waiting: u64,
        /// At a private place: they stay off it.
        #[ts(type = "number")]
        pub private: u64,
        /// With no coordinates.
        #[ts(type = "number")]
        pub unknown: u64,
        pub why: Option<String>,
        pub setting: bool,
    }

    /// Where one photo's upload stands.
    pub struct FlickrProgressItemDto {
        pub id: String,
        /// `waiting`, `retrying`, `uploading`, `done`, `failed` or `none`.
        pub state: String,
        /// The photo's Flickr page, when uploaded.
        pub url: Option<String>,
        /// The groups ticked for it.
        pub groups: Vec<FlickrInGroupDto>,
        /// When it was to go on Flickr's map.
        pub map: Option<FlickrOnMapDto>,
        /// Why it failed, or why the last try did.
        pub error: Option<String>,
    }

    /// Where the uploads of the window's photos stand.
    pub struct FlickrProgressDto {
        /// Not done or failed yet.
        pub pending: u32,
        pub items: Vec<FlickrProgressItemDto>,
    }
}

dto! {
    /// A day of Report → Flickr's tree: `2024-06-15`, photos uploaded.
    pub struct FlickrDayDto {
        pub date: String,
        #[ts(type = "number")]
        pub count: u64,
    }

    pub struct FlickrMonthDto {
        /// `2024-06`.
        pub month: String,
        #[ts(type = "number")]
        pub count: u64,
        /// Newest first.
        pub days: Vec<FlickrDayDto>,
    }

    pub struct FlickrYearDto {
        pub year: i32,
        #[ts(type = "number")]
        pub count: u64,
        /// Newest first.
        pub months: Vec<FlickrMonthDto>,
    }

    /// Report → Flickr: what is on the Flickr account, read from Flickr,
    /// as a tree by upload date (this computer's time zone).
    pub struct FlickrAccountDto {
        pub signed_in: bool,
        pub username: Option<String>,
        /// Being read from Flickr now.
        pub reading: bool,
        #[ts(type = "number")]
        pub read: u64,
        #[ts(type = "number")]
        pub total: u64,
        /// Why the last read failed.
        pub error: Option<String>,
        /// When it was read, `HH:MM` (null: not read yet).
        pub read_at: Option<String>,
        /// Newest first; empty until read.
        pub years: Vec<FlickrYearDto>,
        #[ts(type = "number")]
        pub photos: u64,
    }

    /// One photo on the Flickr account.
    pub struct FlickrAccountPhotoDto {
        pub id: String,
        pub title: String,
        /// Flickr's 150-pixel thumbnail.
        pub thumb: Option<String>,
        /// Its Flickr page.
        pub url: String,
        /// `public`, `friends_family`, `friends`, `family` or `private`.
        pub privacy: String,
        /// When it was uploaded, `YYYY-MM-DD HH:MM` (this computer's time).
        pub uploaded: String,
        pub taken: Option<String>,
        /// Uploaded with Keepsake.
        pub keepsake: bool,
    }
}

dto! {
    /// Flight matching (ADR-075): an export's progress and, when done, its
    /// summary.
    pub struct FlightExportStatusDto {
        pub running: bool,
        pub done: u32,
        pub total: u32,
        /// Where the file was written (once done).
        pub path: Option<String>,
        pub error: Option<String>,
        pub summary: Option<FlightExportSummaryDto>,
    }

    /// What an export wrote.
    pub struct FlightExportSummaryDto {
        pub rows: u32,
        pub with_registration: u32,
        pub missing_capture_time: u32,
        /// Rows whose file could not be read (drive unplugged): the
        /// catalog's values.
        pub from_catalog: u32,
        pub first_date: Option<String>,
        pub last_date: Option<String>,
        /// Most rows first.
        pub by_camera: Vec<CameraCountDto>,
    }

    pub struct CameraCountDto {
        /// `SONY ILCE-7M3 #03712345`.
        pub camera: String,
        pub count: u32,
    }

    pub struct StatusCountDto {
        pub status: String,
        pub count: u32,
    }

    /// A row that disagrees with what the user entered.
    pub struct FlightConflictDto {
        pub id: String,
        pub line: u32,
        pub file_name: Option<String>,
        pub why: String,
    }

    /// The dry run of an import: nothing is written.
    pub struct FlightImportPreviewDto {
        /// The file's BLAKE3 (hex): the import writes only this file.
        pub file_blake3: String,
        pub rows_in_file: u32,
        pub to_write: u32,
        pub by_status: Vec<StatusCountDto>,
        pub new: u32,
        pub changed: u32,
        pub unchanged: u32,
        pub conflicts: Vec<FlightConflictDto>,
        pub unknown_ids: Vec<String>,
        pub problems: Vec<String>,
        pub warnings: Vec<String>,
    }

    /// Aircraft photos with a flight detail missing, and how many lack each.
    pub struct FlightBlanksDto {
        pub photos: u32,
        pub airline: u32,
        pub flight_number: u32,
        pub from: u32,
        pub to: u32,
    }

    /// What filling the blanks from a file would do.
    pub struct FlightBlanksPreviewDto {
        pub file_blake3: String,
        pub rows_in_file: u32,
        /// Photos that get something.
        pub photos: u32,
        /// Values added.
        pub registration: u32,
        pub airline: u32,
        pub flight_number: u32,
        pub from: u32,
        pub to: u32,
        /// Where the file differs from the photo, which keeps its own.
        pub kept: Vec<String>,
        /// Ids of no photo in this library.
        pub unknown: u32,
        pub problems: Vec<String>,
    }

    /// How filling the blanks stands, or how the last time went.
    pub struct FlightBlanksStatusDto {
        pub running: bool,
        pub done: u32,
        pub total: u32,
        /// Photos filled, once it is over.
        pub filled: Option<u32>,
        pub stopped: bool,
        pub problem: Option<String>,
    }

    /// What an import wrote.
    pub struct FlightImportResultDto {
        pub preview: FlightImportPreviewDto,
        /// The catalog copy made first.
        pub backup: String,
    }

    /// A flight: as imported, a candidate, or the one confirmed.
    pub struct FlightFieldsDto {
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

    pub struct FlightCandidateDto {
        pub flight: FlightFieldsDto,
        pub confidence: Option<f64>,
    }

    /// One photo's kept flight match (the review list).
    pub struct FlightMatchDto {
        pub id: String,
        pub file_name: Option<String>,
        /// The camera's date and time (`2019-06-01 14:02`).
        pub taken: Option<String>,
        /// `confirmed`, `likely`, `candidate` or `none`.
        pub status: String,
        /// `pending`, `accepted` or `rejected`.
        pub review: String,
        pub conflict: Option<String>,
        pub flight: FlightFieldsDto,
        pub confidence: Option<f64>,
        pub camera_offset_minutes: Option<f64>,
        pub notes: Option<String>,
        pub candidates: Vec<FlightCandidateDto>,
        pub accepted_index: Option<u32>,
        /// Set once accepted.
        pub confirmed: Option<FlightFieldsDto>,
        pub keywords_added: bool,
        /// The photo's own `Aircraft|Registration|…` keywords, to say where
        /// a match agrees with them and where it differs.
        pub your_registrations: Vec<String>,
        /// The photo's own `Aircraft|Flight|…` keywords.
        pub your_flights: Vec<String>,
    }

    /// Kept matches by status and review.
    pub struct FlightMatchCountsDto {
        pub by_status: Vec<StatusCountDto>,
        pub by_review: Vec<StatusCountDto>,
        pub conflicts: u32,
    }

    /// The keywords accepting a match that disagrees with the photo's
    /// would replace (`Aircraft|Registration|C-GKKN`, Lightroom form).
    pub struct FlightReplacementDto {
        pub removed: Vec<String>,
        pub added: Vec<String>,
    }

    /// What adding route keywords did.
    pub struct FlightKeywordsDto {
        pub added: u32,
        pub already: u32,
        /// Photos left alone: they have route keywords of another flight.
        pub other_route: u32,
        pub nothing_to_add: u32,
    }
}

dto! {
    /// A photo of the person on one day of the face video (ADR-077).
    pub struct FaceVideoPhotoDto {
        /// The photo's asset id.
        pub photo: String,
        #[ts(type = "number")]
        pub face_id: i64,
        /// The photo's thumbnail, if made.
        pub thumb: Option<String>,
        /// The picture the face was found in, in pixels, and the face's
        /// box in 0–1 units of it: to cut the face out.
        pub pw: u32,
        pub ph: u32,
        pub x: f32,
        pub y: f32,
        pub w: f32,
        pub h: f32,
        /// The person is alone in the picture.
        pub alone: bool,
        /// How good a pick it is, 0–100.
        pub score: u8,
        /// The date the user typed for it, else its capture day.
        pub date: Option<String>,
        /// The face is so small in it that it will look soft.
        pub soft: bool,
    }

    /// One day of the face video.
    pub struct FaceVideoDayDto {
        /// `YYYY-MM-DD`, local to where the photos were taken; `year-YYYY`
        /// in the video of a photo a year.
        pub date: String,
        /// What to call it, when not by `date`: a year, or a typed month.
        pub label: Option<String>,
        /// Best first.
        pub photos: Vec<FaceVideoPhotoDto>,
        /// The photo used (an index into `photos`).
        pub chosen: u32,
        /// The user chose it.
        pub chosen_by_user: bool,
        /// A photo with no date (`date` is then `undated-<photo id>`):
        /// one photo, placed before the dated days.
        pub undated: bool,
        /// A photo with no date the user put in the film strip (only those
        /// go in the video).
        pub placed: bool,
        /// A photo with no date put in between the dated days, where it
        /// stands in `days`.
        pub between: bool,
        /// In the video: not removed and inside the date range.
        pub included: bool,
        /// Removed by the user.
        pub removed: bool,
    }

    /// A day whose photo the user chose.
    pub struct FaceVideoChoiceDto {
        pub date: String,
        pub photo: String,
    }

    /// What the user changed, saved for the person.
    pub struct FaceVideoPicksDto {
        pub removed: Vec<String>,
        pub chosen: Vec<FaceVideoChoiceDto>,
        pub from: Option<String>,
        pub to: Option<String>,
        pub seconds_per_day: f32,
        /// The film strip: the photos with no date in the video, in the
        /// user's order, oldest first.
        pub undated_order: Vec<String>,
        /// The dated days in the user's order, once they dragged one
        /// (empty: date order).
        pub day_order: Vec<String>,
        /// Every photo of the person, not only those in which they are
        /// the primary face.
        pub all_photos: bool,
        /// Which video (ADR-082): `days` (a photo a day), `years` (a photo
        /// a year) or `year` (the days of `year`).
        pub mode: String,
        pub year: Option<i32>,
        /// The time of year looked in first for a photo a year (1–12);
        /// null: the one most years have.
        pub month: Option<u32>,
        /// Even out the light between the pictures.
        pub even_light: bool,
        /// Photos enlarged too much are shown smaller.
        pub soft_smaller: bool,
    }

    /// The person's days, with their picks applied.
    pub struct FaceVideoDaysDto {
        #[ts(type = "number")]
        pub person: i64,
        pub name: String,
        /// Oldest first.
        pub days: Vec<FaceVideoDayDto>,
        pub picks: FaceVideoPicksDto,
        /// Days in the video.
        pub included: u32,
        /// Dated days not offered: the person is the primary face in none
        /// of that day's photos.
        pub hidden_days: u32,
        /// The video's length, in seconds.
        pub length_s: f32,
        /// The shortest and longest time per day, in seconds.
        pub min_seconds: f32,
        pub max_seconds: f32,
        /// Not in `days` mode: the years with a photo, oldest first; the
        /// year shown; the month looked around; and how many pictures have
        /// no date at all, so are not offered.
        pub years: Vec<i32>,
        pub year: Option<i32>,
        pub month: Option<u32>,
        pub no_date: u32,
    }

    /// Where choosing the photos or making the video stands.
    pub struct FaceVideoStatusDto {
        /// `idle`, `choosing`, `making` (running), or `ready` (chosen),
        /// `made`, `failed`, `stopped`.
        pub phase: String,
        #[ts(type = "number | null")]
        pub person: Option<i64>,
        pub done: u32,
        pub total: u32,
        pub error: Option<String>,
        /// The video, once made.
        pub path: Option<String>,
        /// Days in the made video, and days left out (unreadable).
        pub days: u32,
        pub skipped: u32,
        pub length_s: f32,
    }
}

dto! {
    /// A burst, to make a smooth video of (ADR-082).
    pub struct BurstDto {
        /// Its first photo's asset id.
        pub id: String,
        /// `YYYY-MM-DD`, local to where it was taken.
        pub date: Option<String>,
        #[ts(type = "number")]
        pub time_ms: i64,
        /// Its first photo's file name.
        pub name: String,
        pub camera: Option<String>,
        /// `aircraft`, `people` or `other`: what most of it shows.
        pub kind: String,
        pub photos: u32,
        /// Photos a second, and how long it took.
        pub rate: f32,
        pub seconds: f32,
        /// The thumbnail of its middle photo, if made.
        pub thumb: Option<String>,
    }

    /// A photo of a burst.
    pub struct BurstPhotoDto {
        pub photo: String,
        pub name: String,
        pub thumb: Option<String>,
    }

    /// A burst to put in a video, and the photos of it to leave out.
    pub struct BurstPickDto {
        pub burst: String,
        pub left_out: Vec<String>,
    }

    /// The sound under a burst's video (ADR-087).
    pub struct BurstSoundDto {
        /// A built-in recording (`airliner`, `landing`, `airshow`,
        /// `turboprop`, `propeller`), or `file`.
        pub kind: String,
        /// With `file`: the sound file, or the video with sound.
        pub path: Option<String>,
        /// 0 to 1.
        pub volume: f32,
    }

    /// Where making a burst's video stands.
    pub struct BurstVideoStatusDto {
        /// `idle`, `making`, `made`, `failed` or `stopped`.
        pub phase: String,
        pub done: u32,
        pub total: u32,
        pub error: Option<String>,
        /// The video, once made.
        pub path: Option<String>,
        pub length_s: f32,
        /// The bursts in it.
        pub bursts: u32,
        /// Photos that could not be read (left out), and those taken from
        /// their thumbnail (their drive is unplugged).
        pub skipped: u32,
        pub small: u32,
    }
}

dto! {
    /// Which aircraft a video is of (ADR-090): every part given must be
    /// named on the photo.
    pub struct AircraftOfDto {
        pub registration: Option<String>,
        pub airline: Option<String>,
        pub aircraft_type: Option<String>,
    }

    /// One picture of an aircraft video.
    pub struct AircraftVideoItemDto {
        /// `C-FTJP`, `C-FTJP 2019` or `C-FTJP 2019-05-06`.
        pub key: String,
        pub photo: String,
        pub name: String,
        pub thumb: Option<String>,
        pub registration: String,
        pub airline: Option<String>,
        pub aircraft_type: Option<String>,
        /// `YYYY-MM-DD`.
        pub date: String,
        /// How many photos there are to choose from.
        pub photos: u32,
        pub chosen_by_user: bool,
        pub removed: bool,
    }

    /// A photo to choose for a picture.
    pub struct AircraftVideoPhotoDto {
        pub photo: String,
        pub name: String,
        pub date: String,
        pub thumb: Option<String>,
    }

    pub struct AircraftVideoChoiceDto {
        pub key: String,
        pub photo: String,
    }

    /// What the user changed, saved for these aircraft.
    pub struct AircraftVideoPicksDto {
        /// By registration (aircraft of one type together), not by date.
        pub by_registration: bool,
        /// The pictures' keys in the user's order, once one was dragged.
        pub order: Vec<String>,
        pub removed: Vec<String>,
        pub chosen: Vec<AircraftVideoChoiceDto>,
        pub seconds: f32,
        /// A line under each picture: which aircraft, and when.
        pub captions: bool,
    }

    /// The pictures of a video, in its order.
    pub struct AircraftVideoDto {
        /// `Air Canada Boeing 777-300ER`.
        pub title: String,
        /// One of each `aircraft`, or of each a `year` or a `day`.
        pub per: String,
        pub items: Vec<AircraftVideoItemDto>,
        pub picks: AircraftVideoPicksDto,
        /// Pictures in the video, and how long it is.
        pub included: u32,
        pub length_s: f32,
        /// Photos that cannot be used, for having no date and for naming
        /// two registrations.
        pub undated: u32,
        pub two_registrations: u32,
        pub min_seconds: f32,
        pub max_seconds: f32,
        /// The aircraft finder is installed.
        pub finder: bool,
    }

    /// Where choosing the photos or making the video stands.
    pub struct AircraftVideoStatusDto {
        /// `idle`, `choosing`, `making` (running), or `ready` (chosen),
        /// `made`, `failed`, `stopped`.
        pub phase: String,
        pub done: u32,
        pub total: u32,
        pub error: Option<String>,
        /// The video, once made.
        pub path: Option<String>,
        pub pictures: u32,
        /// Photos that could not be read (left out), and those taken from
        /// their thumbnail (their drive is unplugged).
        pub skipped: u32,
        /// The lines of text could not be drawn.
        pub no_text: bool,
        pub small: u32,
        pub length_s: f32,
    }
}
