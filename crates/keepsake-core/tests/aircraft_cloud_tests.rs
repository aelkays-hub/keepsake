//! Read registration with AI (ADR-060) through the render service, with a
//! stand-in for the provider and for the aircraft finder: no network, so
//! always run, also in CI.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::ai::aircraft::cloud_read::{
    self, Answer, Finder, RegistrationReader, SearchAnswer, JOB_READ_CLAUDE, JOB_READ_GEMINI,
};
use keepsake_core::ai::aircraft::marks::Confidence;
use keepsake_core::ai::aircraft::ocr::TextLine;
use keepsake_core::ai::aircraft::planes::Plane;
use keepsake_core::ai::aircraft::scan::{self, Reader, ReaderLoader};
use keepsake_core::ai::aircraft::worked_out::By;
use keepsake_core::ai::aircraft::{fins, lookup};
use keepsake_core::ai::cloud::Provider;
use keepsake_core::ai::{Accel, AiError, Embedding};
use keepsake_core::catalog::{AssetId, Catalog, JobState, TagPath, VolumeKind};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
use keepsake_core::render::{Cache, RenderOptions, RenderService, RenderTools};

struct World {
    _tmp: tempfile::TempDir,
    lib: Library,
    cat: Catalog,
    media: PathBuf,
    cache: Cache,
}

fn photo(w: u32, h: u32) -> DynamicImage {
    DynamicImage::ImageRgb8(RgbImage::from_fn(w, h, |x, y| {
        Rgb([(x / 7) as u8, (y / 5) as u8, 90])
    }))
}

impl World {
    fn new(names: &[&str]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let media = tmp.path().join("media");
        std::fs::create_dir_all(&media).unwrap();
        for name in names {
            let jpeg = keepsake_core::render::still::encode_jpeg(&photo(1600, 1000)).unwrap();
            std::fs::write(media.join(name), jpeg).unwrap();
        }
        let root = tmp.path().to_path_buf();
        let lib = Library::create(&root.join("lib")).unwrap();
        let mut cat = lib.open_catalog().unwrap();
        add_volume(
            &mut cat,
            &lib,
            "Media",
            VolumeKind::External,
            &media,
            true,
            None,
        )
        .unwrap();
        let cache = Cache::new(root.join("cache"));
        Self {
            _tmp: tmp,
            lib,
            cat,
            media,
            cache,
        }
    }

    fn asset(&self, name: &str) -> AssetId {
        let path = std::fs::canonicalize(self.media.join(name)).unwrap();
        self.lib.locate(&self.cat, &path).unwrap().unwrap().asset_id
    }

    fn tools() -> RenderTools {
        RenderTools {
            exiftool: PathBuf::from("none"),
            ffprobe: PathBuf::from("none"),
            ffmpeg: PathBuf::from("none"),
            dcraw: PathBuf::from("none"),
        }
    }

    fn opts(aircraft: bool) -> RenderOptions {
        RenderOptions {
            workers: 1,
            proxy_workers: 0,
            max_bytes: u64::MAX,
            pause_on_battery: false,
            until_empty: true,
            forced_encoder: None,
            evict_every: 25,
            ai: false,
            ai_gpu: false,
            faces: false,
            aircraft,
        }
    }

    /// Run the cloud worker with `reader` (and `finder`) until the queue is
    /// empty.
    fn run(&self, reader: Arc<StandIn>, finder: Option<Finder>) {
        RenderService::new(
            &self.lib,
            Self::tools(),
            self.cache.clone(),
            Self::opts(false),
        )
        .with_registration_reader(reader, finder)
        .run(&AtomicBool::new(false), &mut |_| {})
        .unwrap();
    }

    fn offered(&self, id: AssetId) -> Vec<String> {
        let items = scan::review_items(&self.cat, &[id]).unwrap();
        let mut out: Vec<String> = items
            .first()
            .map(|it| {
                scan::offered(it, &Confidence::default())
                    .unwrap()
                    .iter()
                    .map(TagPath::to_lightroom)
                    .collect()
            })
            .unwrap_or_default();
        out.sort();
        out
    }

    fn item(&self, id: AssetId) -> scan::ReviewItem {
        scan::review_items(&self.cat, &[id]).unwrap().remove(0)
    }

    fn keywords(&self, id: AssetId) -> Vec<String> {
        self.cat
            .read(|tx| tx.tags().for_asset(id))
            .unwrap()
            .into_iter()
            .map(|t| t.path.to_lightroom())
            .collect()
    }
}

/// The provider: answers with `answer`, and keeps what it was sent (the
/// picture's size, whether it was cropped, which provider) and the hints it
/// was given.
struct StandIn {
    answer: Answer,
    sent: Mutex<Vec<(Provider, u32, u32, bool)>>,
    hints: Mutex<Vec<String>>,
    /// What its web search answers (`Err`: it fails).
    found: Result<SearchAnswer, String>,
    /// What it was asked to search for.
    searched: Mutex<Vec<String>>,
}

impl StandIn {
    fn new(reg: &str, sure: &str) -> Arc<Self> {
        Self::with(Answer {
            registration: reg.into(),
            confidence: sure.into(),
            airline: "Japan Airlines".into(),
            aircraft_type: "Boeing 787-9".into(),
            reasoning: "Read on the rear fuselage; the W is partly hidden by the engine.".into(),
            ..Answer::default()
        })
    }

    fn with(answer: Answer) -> Arc<Self> {
        Self::searching(answer, Ok(SearchAnswer::default()))
    }

    fn searching(answer: Answer, found: Result<SearchAnswer, String>) -> Arc<Self> {
        Arc::new(Self {
            answer,
            sent: Mutex::new(Vec::new()),
            hints: Mutex::new(Vec::new()),
            found,
            searched: Mutex::new(Vec::new()),
        })
    }
}

impl RegistrationReader for StandIn {
    fn read(
        &self,
        provider: Provider,
        jpeg: &[u8],
        cropped: bool,
        hint: &str,
    ) -> Result<Answer, AiError> {
        self.hints.lock().unwrap().push(hint.to_owned());
        let img = image::load_from_memory(jpeg).unwrap();
        self.sent
            .lock()
            .unwrap()
            .push((provider, img.width(), img.height(), cropped));
        Ok(Answer {
            model: format!("{}-stand-in", provider.id()),
            ..self.answer.clone()
        })
    }

    fn search(&self, _provider: Provider, clues: &str) -> Result<SearchAnswer, AiError> {
        self.searched.lock().unwrap().push(clues.to_owned());
        self.found.clone().map_err(|message| AiError::Cloud {
            message,
            retry: false,
        })
    }
}

/// The aircraft finder: one aircraft, 800 × 400 at (400, 300).
fn finder() -> Finder {
    Arc::new(|_img: &DynamicImage| {
        Ok(vec![Plane {
            x: 400.0,
            y: 300.0,
            w: 800.0,
            h: 400.0,
            score: 0.9,
        }])
    })
}

#[test]
fn one_photo_is_sent_at_full_size_cropped_and_what_it_reads_waits_for_review() {
    let mut w = World::new(&["a.jpg"]);
    let a = w.asset("a.jpg");
    let before = std::fs::read(w.media.join("a.jpg")).unwrap();
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", false).unwrap();
    let (st, _) = cloud_read::status(&w.cat, &[a]).unwrap();
    assert_eq!((st.items, st.pending), (1, 1));

    let ai = StandIn::new("ja02wj", "medium");
    w.run(ai.clone(), Some(finder()));
    // The full-size picture (no thumbnail exists), cut to the aircraft
    // with its margin, at full resolution.
    assert_eq!(
        *ai.sent.lock().unwrap(),
        [(Provider::Claude, 896, 448, true)]
    );
    let job = w
        .cat
        .read(|tx| tx.jobs().find(JOB_READ_CLAUDE, a))
        .unwrap()
        .unwrap();
    assert_eq!(job.state, JobState::Done);

    // Offered for review, never added by itself.
    let it = w.item(a);
    assert_eq!(it.review, scan::Review::Waiting);
    let cloud = it.candidates.cloud.clone().unwrap();
    assert_eq!(cloud.registration.as_deref(), Some("JA02WJ"));
    assert_eq!(cloud.provider, "claude");
    assert_eq!(cloud.model, "claude-stand-in");
    assert_eq!(cloud.airline.as_deref(), Some("Japan Airlines"));
    assert!(cloud.reasoning.contains("rear fuselage"));
    assert!(cloud.cropped);
    assert_eq!(cloud.sent, [896, 448]);
    assert_eq!(
        w.offered(a),
        [
            "Aircraft|Airline|Japan Airlines",
            "Aircraft|Registration|JA02WJ",
            "Aircraft|Type|Boeing 787-9"
        ]
    );
    assert!(w.keywords(a).is_empty(), "nothing added before review");

    // Accepted: the keywords are the user's.
    let paths: Vec<TagPath> = w
        .offered(a)
        .iter()
        .map(|p| TagPath::parse_lightroom(p).unwrap())
        .collect();
    scan::accept(&mut w.cat, &w.lib, a, &paths).unwrap();
    assert_eq!(w.item(a).review, scan::Review::Accepted);
    let mut kw = w.keywords(a);
    kw.sort();
    assert_eq!(
        kw,
        [
            "Aircraft|Airline|Japan Airlines",
            "Aircraft|Registration|JA02WJ",
            "Aircraft|Type|Boeing 787-9"
        ]
    );

    // Asked again with another AI: its answer replaces the first one's and
    // the read waits for review again.
    cloud_read::enqueue(&mut w.cat, Provider::Gemini, a, "", false).unwrap();
    let gemini = StandIn::new("JA02WJ", "high");
    w.run(gemini.clone(), None);
    assert_eq!(
        *gemini.sent.lock().unwrap(),
        [(Provider::Gemini, 1600, 1000, false)],
        "no finder: the whole photo"
    );
    let it = w.item(a);
    assert_eq!(it.review, scan::Review::Waiting);
    assert_eq!(it.candidates.cloud.as_ref().unwrap().provider, "gemini");
    assert_eq!(
        it.candidates.registrations,
        [("JA02WJ".to_owned(), 0.95)],
        "the first answer's mark is replaced, not kept beside it"
    );
    assert_eq!(
        std::fs::read(w.media.join("a.jpg")).unwrap(),
        before,
        "original unchanged"
    );
}

#[test]
fn an_answer_that_is_not_a_registration_is_shown_but_offers_nothing() {
    let mut w = World::new(&["a.jpg"]);
    let a = w.asset("a.jpg");
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", false).unwrap();
    w.run(StandIn::new("", "none"), None);
    let it = w.item(a);
    let cloud = it.candidates.cloud.clone().unwrap();
    assert_eq!((cloud.registration, cloud.sure.as_str()), (None, "none"));
    // Not set aside as empty: its reasoning is there to see.
    scan::dismiss_empty(&mut w.cat, &[a]).unwrap();
    assert_eq!(w.item(a).review, scan::Review::Waiting);
    // The airline it named is still offered.
    assert_eq!(
        w.offered(a),
        [
            "Aircraft|Airline|Japan Airlines",
            "Aircraft|Type|Boeing 787-9"
        ]
    );
}

#[test]
fn asking_one_ai_drops_a_question_still_waiting_for_another_and_stop_stops_it() {
    let mut w = World::new(&["a.jpg"]);
    let a = w.asset("a.jpg");
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", false).unwrap();
    cloud_read::enqueue(&mut w.cat, Provider::Gemini, a, "", false).unwrap();
    let claude = w.cat.read(|tx| tx.jobs().find(JOB_READ_CLAUDE, a)).unwrap();
    assert!(claude.is_none(), "Claude's question was dropped");
    let (st, _) = cloud_read::status(&w.cat, &[a]).unwrap();
    assert_eq!(st.pending, 1);
    assert_eq!(cloud_read::stop(&mut w.cat, &[a]).unwrap(), 1);
    assert!(w
        .cat
        .read(|tx| tx.jobs().find(JOB_READ_GEMINI, a))
        .unwrap()
        .is_none());
}

#[test]
fn the_photographers_hint_is_sent_with_the_question_and_kept_with_the_read() {
    let mut w = World::new(&["a.jpg", "b.jpg"]);
    let (a, b) = (w.asset("a.jpg"), w.asset("b.jpg"));
    let hint = "This is a WestJet 737.\r\nThe registration is on the nose gear door.  ";
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, hint, false).unwrap();
    cloud_read::enqueue(&mut w.cat, Provider::Claude, b, "", false).unwrap();
    let key = cloud_read::hint_key(a);
    let waiting = w.cat.read(|tx| tx.meta().get(&key)).unwrap();
    assert_eq!(
        waiting.as_deref(),
        Some("This is a WestJet 737.\nThe registration is on the nose gear door.")
    );
    let ai = StandIn::new("C-FJZS", "high");
    w.run(ai.clone(), None);
    let mut sent = ai.hints.lock().unwrap().clone();
    sent.sort();
    assert_eq!(
        sent,
        [
            "",
            "This is a WestJet 737.\nThe registration is on the nose gear door."
        ],
        "each photo's own hint, none for the other"
    );
    // Kept with the read for the review window; no longer waiting.
    let cloud = w.item(a).candidates.cloud.unwrap();
    assert_eq!(
        cloud.hint,
        "This is a WestJet 737.\nThe registration is on the nose gear door."
    );
    assert_eq!(w.item(b).candidates.cloud.unwrap().hint, "");
    assert!(w.cat.read(|tx| tx.meta().get(&key)).unwrap().is_none());

    // Asked again without a hint: none is sent, and the read shows none.
    cloud_read::enqueue(&mut w.cat, Provider::Gemini, a, "", false).unwrap();
    let again = StandIn::new("C-FJZS", "high");
    w.run(again.clone(), None);
    assert_eq!(*again.hints.lock().unwrap(), [""]);
    assert_eq!(w.item(a).candidates.cloud.unwrap().hint, "");

    // Stopped before it is sent: the hint is not kept either.
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "nose gear door", false).unwrap();
    cloud_read::stop(&mut w.cat, &[a]).unwrap();
    assert!(w.cat.read(|tx| tx.meta().get(&key)).unwrap().is_none());
}

struct NoText;

impl Reader for NoText {
    fn read(&mut self, _: &DynamicImage) -> Result<Vec<TextLine>, AiError> {
        Ok(Vec::new())
    }
    fn embed(&mut self, _: &DynamicImage) -> Result<Option<Embedding>, AiError> {
        Ok(None)
    }
    fn accel(&self) -> Accel {
        Accel::Cpu
    }
}

#[test]
fn reading_the_photo_on_this_computer_afterwards_keeps_what_the_ai_read() {
    let mut w = World::new(&["a.jpg"]);
    let a = w.asset("a.jpg");
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", false).unwrap();
    w.run(StandIn::new("JA02WJ", "high"), None);
    // The text reader reads nothing on it.
    scan::enqueue(&mut w.cat, &[a]).unwrap();
    let loader: ReaderLoader = Arc::new(|_gpu| Ok(Box::new(NoText) as Box<dyn Reader + Send>));
    RenderService::new(&w.lib, World::tools(), w.cache.clone(), World::opts(true))
        .with_aircraft(loader)
        .run(&AtomicBool::new(false), &mut |_| {})
        .unwrap();
    let it = w.item(a);
    assert_eq!(it.review, scan::Review::Waiting);
    assert!(it.candidates.cloud.is_some());
    assert_eq!(
        w.offered(a),
        [
            "Aircraft|Airline|Japan Airlines",
            "Aircraft|Registration|JA02WJ",
            "Aircraft|Type|Boeing 787-9"
        ]
    );
}

struct Registry {
    asked: Mutex<Vec<String>>,
}

impl lookup::Lookup for Registry {
    fn lookup(&self, registration: &str) -> Result<lookup::Found, AiError> {
        self.asked.lock().unwrap().push(registration.to_owned());
        let body = r#"{"response":{"aircraft":{"type":"787 9","icao_type":"B789","manufacturer":"Boeing","registered_owner":"Japan Airlines","registered_owner_country_name":"Japan"}}}"#;
        lookup::parse(
            registration,
            200,
            body,
            &keepsake_core::ai::aircraft::marks::Airlines::builtin(),
        )
    }
}

#[test]
fn what_the_ai_read_is_looked_up_like_any_registration() {
    let mut w = World::new(&["a.jpg"]);
    let a = w.asset("a.jpg");
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", false).unwrap();
    let registry = Arc::new(Registry {
        asked: Mutex::new(Vec::new()),
    });
    RenderService::new(&w.lib, World::tools(), w.cache.clone(), World::opts(false))
        .with_registration_reader(StandIn::new("JA02WJ", "high"), None)
        .with_lookup(registry.clone())
        .run(&AtomicBool::new(false), &mut |_| {})
        .unwrap();
    assert_eq!(*registry.asked.lock().unwrap(), ["JA02WJ"]);
    let found = lookup::kept(&w.cat, "JA02WJ").unwrap().unwrap();
    assert!(found.known);
    // The review window offers what the lookup says beside it.
    let it = w.item(a);
    let conf = Confidence::default();
    let found = scan::found_for(&w.cat, &it, &conf).unwrap();
    let offer = scan::offer(&it, &conf, &found).unwrap();
    let names: Vec<String> = offer.keywords.iter().map(TagPath::to_lightroom).collect();
    assert!(
        names.contains(&"Aircraft|Registration|JA02WJ".to_owned()),
        "{names:?}"
    );
    assert!(
        names.iter().any(|n| n.starts_with("Aircraft|Type|")),
        "{names:?}"
    );
}

/// An Air Canada A220-300 whose registration is not painted where the AI
/// could read it: a fin at the top of the tail, `ZS` on the nose gear door
/// and a name by the nose.
fn markings() -> Answer {
    Answer {
        registration: String::new(),
        confidence: "none".into(),
        fin: "116".into(),
        fin_where: "top of the tail".into(),
        fin_confidence: "high".into(),
        partial_registration: "zs".into(),
        partial_where: "nose gear door".into(),
        aircraft_name: "Spirit of Calgary".into(),
        airline: "Air Canada".into(),
        aircraft_type: "Airbus A220-300".into(),
        reasoning: "No registration is visible; the fin is clear.".into(),
        ..Answer::default()
    }
}

/// Air Canada's A220-300s, as adsbdb would answer for any registration.
struct A220s;

impl lookup::Lookup for A220s {
    fn lookup(&self, registration: &str) -> Result<lookup::Found, AiError> {
        let body = r#"{"response":{"aircraft":{"type":"A220-300","icao_type":"BCS3","manufacturer":"Airbus","registered_owner":"Air Canada","registered_owner_country_name":"Canada"}}}"#;
        lookup::parse(
            registration,
            200,
            body,
            &keepsake_core::ai::aircraft::marks::Airlines::builtin(),
        )
    }
}

fn path(s: &str) -> TagPath {
    TagPath::parse_lightroom(s).unwrap()
}

fn names(paths: &[TagPath]) -> Vec<String> {
    let mut out: Vec<String> = paths.iter().map(TagPath::to_lightroom).collect();
    out.sort();
    out
}

#[test]
fn every_marking_the_ai_reads_is_kept_and_its_fin_goes_through_the_fin_table() {
    let mut w = World::new(&["a.jpg"]);
    let a = w.asset("a.jpg");
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", false).unwrap();
    let ai = StandIn::with(markings());
    w.run(ai.clone(), None);
    assert!(
        ai.searched.lock().unwrap().is_empty(),
        "not asked to search"
    );
    let it = w.item(a);
    let cloud = it.candidates.cloud.clone().unwrap();
    assert_eq!(cloud.registration, None);
    assert_eq!(
        (cloud.fin.as_deref(), cloud.fin_where.as_str()),
        (Some("116"), "top of the tail")
    );
    assert_eq!(cloud.partial.as_deref(), Some("ZS"));
    assert_eq!(cloud.partial_where, "nose gear door");
    assert_eq!(cloud.name, "Spirit of Calgary");
    assert_eq!(cloud.online, None);
    // Its fin is among the read's fins, its type among the marks.
    assert_eq!(it.candidates.fins, [("116".to_owned(), 0.95)]);
    assert!(it
        .candidates
        .types
        .contains(&("Airbus A220-300".to_owned(), 0.8)));

    // Nothing in the fin table yet: no registration, but the airline, type
    // and the aircraft's name are offered.
    let conf = Confidence::default();
    let o = scan::offer_for(&w.cat, &it, &conf).unwrap();
    assert_eq!(
        names(&o.keywords),
        [
            "Aircraft|Airline|Air Canada",
            "Aircraft|Name|Spirit of Calgary",
            "Aircraft|Type|Airbus A220-300"
        ]
    );
    // The fin table knows fin 116: its registration is offered.
    let air = keepsake_core::ai::aircraft::marks::Airlines::builtin();
    fins::import(
        &mut w.cat,
        &fins::parse_csv("Air Canada,116,C-GNAM\n", &air).rows,
    )
    .unwrap();
    let o = scan::offer_for(&w.cat, &it, &conf).unwrap();
    assert_eq!(o.from_fin.as_ref().unwrap().registration, "C-GNAM");
    assert!(o.keywords.contains(&path("Aircraft|Registration|C-GNAM")));

    // Accepted, the name is the photo's keyword like any other.
    scan::accept(
        &mut w.cat,
        &w.lib,
        a,
        &[path("Aircraft|Name|Spirit of Calgary")],
    )
    .unwrap();
    assert!(w
        .keywords(a)
        .contains(&"Aircraft|Name|Spirit of Calgary".to_owned()));
}

#[test]
fn a_partial_registration_and_a_name_are_matched_to_aircraft_keepsake_knows() {
    let mut w = World::new(&["a.jpg", "b.jpg", "c.jpg", "d.jpg"]);
    let (a, b, c, d) = (
        w.asset("a.jpg"),
        w.asset("b.jpg"),
        w.asset("c.jpg"),
        w.asset("d.jpg"),
    );
    // Photos already tagged: an Air Canada C-GJZS, a WestJet C-FKZS (ends
    // the same, another airline), and C-FWXY named Spirit of Calgary.
    for (id, kw) in [
        (
            b,
            [
                "Aircraft|Airline|Air Canada",
                "Aircraft|Registration|C-GJZS",
            ],
        ),
        (
            c,
            ["Aircraft|Airline|WestJet", "Aircraft|Registration|C-FKZS"],
        ),
        (
            d,
            [
                "Aircraft|Name|Spirit of Calgary",
                "Aircraft|Registration|C-FWXY",
            ],
        ),
    ] {
        let paths: Vec<TagPath> = kw.iter().map(|k| path(k)).collect();
        scan::accept(&mut w.cat, &w.lib, id, &paths).unwrap();
    }
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", false).unwrap();
    w.run(StandIn::with(markings()), None);
    let it = w.item(a);
    let conf = Confidence::default();
    let o = scan::offer_for(&w.cat, &it, &conf).unwrap();
    let worked: Vec<(String, By, bool)> = o
        .worked_out
        .iter()
        .map(|x| (x.registration.clone(), x.by, x.alone))
        .collect();
    assert_eq!(
        worked,
        [
            ("C-GJZS".to_owned(), By::Partial, true),
            ("C-FWXY".to_owned(), By::Name, true)
        ],
        "only Air Canada's ZS; the name's registration"
    );
    // Two answers, nothing looked up: offered, not ticked.
    for r in ["C-GJZS", "C-FWXY"] {
        let k = path(&format!("Aircraft|Registration|{r}"));
        assert!(o.keywords.contains(&k) && o.unticked.contains(&k), "{r}");
    }

    // The name alone, looked up as an Air Canada A220-300: what the photo
    // shows, so ticked.
    let mut only_name = it.clone();
    if let Some(c) = only_name.candidates.cloud.as_mut() {
        c.partial = None;
    }
    lookup::lookup_cached(&mut w.cat, Some(&A220s), "C-FWXY").unwrap();
    let o = scan::offer_for(&w.cat, &only_name, &conf).unwrap();
    let k = path("Aircraft|Registration|C-FWXY");
    assert!(o.keywords.contains(&k));
    assert!(!o.unticked.contains(&k), "{:?}", names(&o.unticked));

    // A registration read: nothing is worked out.
    let mut read = only_name.clone();
    read.candidates.registrations.push(("C-GNAM".into(), 0.95));
    assert!(scan::offer_for(&w.cat, &read, &conf)
        .unwrap()
        .worked_out
        .is_empty());
}

#[test]
fn asked_to_search_the_web_it_searches_with_what_was_read_when_nothing_is_read_surely() {
    let mut w = World::new(&["a.jpg", "b.jpg", "c.jpg"]);
    let (a, b, c) = (w.asset("a.jpg"), w.asset("b.jpg"), w.asset("c.jpg"));
    cloud_read::enqueue(&mut w.cat, Provider::Claude, a, "", true).unwrap();
    let found = SearchAnswer {
        registration: "c-gnam".into(),
        source: "https://example.org/air-canada-fleet".into(),
        why: "The fleet list gives fin 116 as C-GNAM.".into(),
        ..SearchAnswer::default()
    };
    let ai = StandIn::searching(markings(), Ok(found));
    w.run(ai.clone(), None);
    // Text only: the markings read, never the photo.
    let asked = ai.searched.lock().unwrap().clone();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].contains("- Airline: Air Canada"), "{}", asked[0]);
    assert!(asked[0].contains("- Fin (fleet) number: 116 (top of the tail)"));
    assert!(asked[0].contains("ZS (nose gear door)"));
    assert!(asked[0].contains("Spirit of Calgary"));
    let online = w.item(a).candidates.cloud.unwrap().online.unwrap();
    assert_eq!(online.registration.as_deref(), Some("C-GNAM"));
    assert_eq!(online.source, "https://example.org/air-canada-fleet");
    assert!(w
        .cat
        .read(|tx| tx.meta().get(&cloud_read::search_key(a)))
        .unwrap()
        .is_none());
    // Offered, but not ticked on a search's word (nothing looked up).
    let o = scan::offer_for(&w.cat, &w.item(a), &Confidence::default()).unwrap();
    let k = path("Aircraft|Registration|C-GNAM");
    assert!(o.keywords.contains(&k) && o.unticked.contains(&k));
    assert!(o.worked_out.iter().any(|x| x.by == By::Online));

    // A registration read surely: no search.
    cloud_read::enqueue(&mut w.cat, Provider::Claude, b, "", true).unwrap();
    let sure = StandIn::searching(
        Answer {
            registration: "C-GNAM".into(),
            confidence: "high".into(),
            ..markings()
        },
        Ok(SearchAnswer::default()),
    );
    w.run(sure.clone(), None);
    assert!(sure.searched.lock().unwrap().is_empty());

    // The search fails: the read is kept, and says why.
    cloud_read::enqueue(&mut w.cat, Provider::Claude, c, "", true).unwrap();
    w.run(
        StandIn::searching(markings(), Err("Claude is busy".into())),
        None,
    );
    let job = w
        .cat
        .read(|tx| tx.jobs().find(JOB_READ_CLAUDE, c))
        .unwrap()
        .unwrap();
    assert_eq!(job.state, JobState::Done);
    let online = w.item(c).candidates.cloud.unwrap().online.unwrap();
    assert_eq!(online.registration, None);
    assert!(online.problem.contains("busy"), "{}", online.problem);
}
