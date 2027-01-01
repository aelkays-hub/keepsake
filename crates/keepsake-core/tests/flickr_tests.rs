//! Upload to Flickr (ADR-046) through the catalog and the render service's
//! job queue, with a stand-in for Flickr's servers (the `Http` trait):
//! always run, also in CI. Nothing is sent anywhere, and the originals
//! stay as they were.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use image::{DynamicImage, Rgb, RgbImage};
use keepsake_core::ai::cloud::Http;
use keepsake_core::catalog::{
    AssetId, AssetTag, Catalog, JobState, TagPath, TagSource, VolumeKind,
};
use keepsake_core::flickr::{
    self, client, oauth, Account, App, Flickr, FlickrError, Privacy, Request, State, TagOptions,
    Uploader, JOB_FLICKR_UPLOAD,
};
use keepsake_core::library::Library;
use keepsake_core::rebuild::add_volume;
use keepsake_core::render::{Cache, RenderOptions, RenderService, RenderTools};

/// What the stand-in was sent.
#[derive(Debug, Clone)]
struct Sent {
    url: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

/// Stands in for Flickr: records requests, answers each from a script.
struct FakeFlickr {
    sent: Mutex<Vec<Sent>>,
    answers: Mutex<Vec<Result<(u16, String), String>>>,
}

impl FakeFlickr {
    fn new(answers: Vec<Result<(u16, String), String>>) -> Arc<Self> {
        Arc::new(Self {
            sent: Mutex::new(Vec::new()),
            answers: Mutex::new(answers),
        })
    }

    fn answer(&self) -> Result<(u16, String), String> {
        let mut a = self.answers.lock().unwrap();
        if a.is_empty() {
            Err("no answer scripted".into())
        } else {
            a.remove(0)
        }
    }

    fn sent(&self) -> Vec<Sent> {
        self.sent.lock().unwrap().clone()
    }
}

impl Http for FakeFlickr {
    fn post(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        body: &[u8],
    ) -> Result<(u16, String), String> {
        self.sent.lock().unwrap().push(Sent {
            url: url.into(),
            headers: headers
                .iter()
                .map(|(k, v)| ((*k).into(), (*v).into()))
                .collect(),
            body: body.to_vec(),
        });
        self.answer()
    }

    fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<(u16, String), String> {
        self.post(url, headers, &[])
    }
}

const OK_UPLOAD: &str =
    "<?xml version=\"1.0\" encoding=\"utf-8\" ?>\n<rsp stat=\"ok\">\n<photoid>53300000001</photoid>\n</rsp>\n";

fn app() -> App {
    App {
        key: "0123456789abcdef0123456789abcdef".into(),
        secret: "app-secret-fedcba98".into(),
    }
}

fn account() -> Account {
    Account {
        token: "72157700000000000-0123456789abcdef".into(),
        secret: "token-secret-7654".into(),
        nsid: "12345678@N00".into(),
        username: "keepsake-test".into(),
    }
}

fn fixed_stamp() -> Arc<client::Stamp> {
    Arc::new(|| (1_700_000_000, "nonce123".to_owned()))
}

struct World {
    _tmp: tempfile::TempDir,
    lib: Library,
    cat: Catalog,
    media: PathBuf,
    cache: Cache,
}

fn jpeg(w: u32, h: u32) -> Vec<u8> {
    let img = DynamicImage::ImageRgb8(RgbImage::from_fn(w, h, |x, y| {
        Rgb([(x % 255) as u8, (y % 255) as u8, 90])
    }));
    keepsake_core::render::still::encode_jpeg(&img).unwrap()
}

impl World {
    fn new(files: &[&str]) -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let media = tmp.path().join("media");
        std::fs::create_dir_all(&media).unwrap();
        for f in files {
            std::fs::write(media.join(f), jpeg(64, 48)).unwrap();
        }
        let lib = Library::create(&tmp.path().join("lib")).unwrap();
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
        let cache = Cache::new(tmp.path().join("cache"));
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

    fn tag(&mut self, id: AssetId, keyword: &str) {
        let path = TagPath::parse_lightroom(keyword).unwrap();
        self.cat
            .write(|tx| {
                tx.tags()
                    .set_for_asset(id, TagSource::User, &[AssetTag::user(path)])
            })
            .unwrap();
    }

    fn run(&self, up: Uploader) {
        let tools = RenderTools {
            exiftool: PathBuf::from("none"),
            ffprobe: PathBuf::from("none"),
            ffmpeg: PathBuf::from("none"),
            dcraw: PathBuf::from("none"),
        };
        let opts = RenderOptions {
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
            aircraft: false,
        };
        RenderService::new(&self.lib, tools, self.cache.clone(), opts)
            .with_flickr(Arc::new(up))
            .run(&AtomicBool::new(false), &mut |_| {})
            .unwrap();
    }

    fn job(&self, id: AssetId) -> Option<keepsake_core::catalog::Job> {
        self.cat
            .read(|tx| tx.jobs().find(JOB_FLICKR_UPLOAD, id))
            .unwrap()
    }
}

fn uploader(http: Arc<FakeFlickr>, signed_in: bool) -> Uploader {
    Uploader::new(
        http.clone(),
        Arc::new(|| Some(app())),
        Arc::new(move || signed_in.then(account)),
    )
    .with_client(Flickr::new(http).with_stamp(fixed_stamp()))
}

/// The form fields of a multipart body (not the photo).
fn fields(body: &[u8]) -> Vec<(String, String)> {
    let s = String::from_utf8_lossy(body);
    let mut out = Vec::new();
    for part in s.split("Content-Disposition: form-data; name=\"").skip(1) {
        let (name, rest) = part.split_once('"').unwrap();
        if name == "photo" {
            continue;
        }
        let value = rest
            .split_once("\r\n\r\n")
            .unwrap()
            .1
            .split_once("\r\n--")
            .unwrap()
            .0;
        out.push((name.to_owned(), value.to_owned()));
    }
    out
}

fn value<'a>(f: &'a [(String, String)], k: &str) -> Option<&'a str> {
    f.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str())
}

#[test]
fn a_photo_is_uploaded_with_its_tags_signed_and_recorded() {
    let mut w = World::new(&["DSC01234.JPG"]);
    let id = w.asset("DSC01234.JPG");
    w.tag(id, "Aircraft|Registration|C-FEJC");
    let before = std::fs::read(w.media.join("DSC01234.JPG")).unwrap();

    let p = flickr::prepare(&w.lib, &w.cat, id, TagOptions::default()).unwrap();
    // An aircraft photo is titled by its registration (no airline here).
    assert_eq!(p.title, "C-FEJC");
    assert_eq!(p.description, "Registration C-FEJC.");
    assert_eq!(p.tags, ["C-FEJC", flickr::tags::KEEPSAKE_TAG]);
    assert!(p.uploads.is_empty());

    let mut tags = vec!["C-FEJC".to_owned()];
    tags.push("Air Canada".into());
    let n = flickr::enqueue(
        &mut w.cat,
        &[Request {
            asset: id,
            title: "Landing".into(),
            description: p.description.clone(),
            tags,
        }],
        Privacy::Public,
    )
    .unwrap();
    assert_eq!(n, 1);
    assert!(matches!(
        flickr::state(&w.cat, id).unwrap(),
        State::Waiting { retry: None }
    ));

    let http = FakeFlickr::new(vec![Ok((200, OK_UPLOAD.into()))]);
    w.run(uploader(http.clone(), true));

    let sent = http.sent();
    assert_eq!(sent.len(), 1);
    let s = &sent[0];
    assert_eq!(s.url, client::UPLOAD_URL);
    let ua = s.headers.iter().find(|(k, _)| k == "User-Agent").unwrap();
    assert_eq!(ua.1, client::user_agent());
    let f = fields(&s.body);
    assert_eq!(value(&f, "title"), Some("Landing"));
    assert_eq!(value(&f, "description"), Some("Registration C-FEJC."));
    assert_eq!(value(&f, "tags"), Some("C-FEJC \"Air Canada\""));
    assert_eq!(value(&f, "is_public"), Some("1"));
    assert_eq!(value(&f, "is_friend"), Some("0"));
    assert_eq!(value(&f, "oauth_token"), Some(account().token.as_str()));
    // The photo is the original's bytes, as they are.
    let raw = &s.body;
    assert!(raw
        .windows(before.len())
        .any(|win| win == before.as_slice()));
    // The signature is that of every field but itself (and the photo).
    let sig = value(&f, "oauth_signature").unwrap().to_owned();
    let signed: Vec<(String, String)> = f
        .iter()
        .filter(|(k, _)| k != "oauth_signature")
        .cloned()
        .collect();
    assert_eq!(
        oauth::signature(
            "POST",
            client::UPLOAD_URL,
            &signed,
            &app().secret,
            &account().secret
        ),
        sig
    );
    // Nothing secret travels but the token (the key's secret and the
    // token's secret only sign).
    let body = String::from_utf8_lossy(raw);
    assert!(!body.contains(&app().secret) && !body.contains(&account().secret));

    assert_eq!(w.job(id).unwrap().state, JobState::Done);
    let ups = w.cat.read(|tx| tx.flickr().uploads(id)).unwrap();
    assert_eq!(ups.len(), 1);
    assert_eq!(ups[0].photo_id, "53300000001");
    assert_eq!(
        ups[0].url,
        "https://www.flickr.com/photos/12345678%40N00/53300000001/"
    );
    assert_eq!(ups[0].privacy, "public");
    assert!(w.cat.read(|tx| tx.flickr().queued(id)).unwrap().is_none());
    assert!(matches!(flickr::state(&w.cat, id).unwrap(), State::Done(_)));
    // The window now says it is on Flickr.
    let again = flickr::prepare(&w.lib, &w.cat, id, TagOptions::default()).unwrap();
    assert_eq!(again.uploads.len(), 1);
    // The original is unchanged.
    assert_eq!(std::fs::read(w.media.join("DSC01234.JPG")).unwrap(), before);
}

#[test]
fn flickrs_refusal_is_explained_and_not_retried() {
    let mut w = World::new(&["a.jpg"]);
    let id = w.asset("a.jpg");
    let req = Request {
        asset: id,
        title: "a".into(),
        description: String::new(),
        tags: vec![],
    };
    flickr::enqueue(&mut w.cat, std::slice::from_ref(&req), Privacy::Private).unwrap();
    let http = FakeFlickr::new(vec![Ok((
        200,
        "<rsp stat=\"fail\"><err code=\"6\" msg=\"User exceeded upload limit\" /></rsp>".into(),
    ))]);
    w.run(uploader(http.clone(), true));
    let f = fields(&http.sent()[0].body);
    assert_eq!(value(&f, "is_public"), Some("0"));
    assert_eq!(value(&f, "is_family"), Some("0"));
    let job = w.job(id).unwrap();
    assert_eq!(job.state, JobState::Failed);
    let e = job.error.unwrap();
    assert!(e.contains("upload limit is reached"), "{e}");
    assert!(matches!(
        flickr::state(&w.cat, id).unwrap(),
        State::Failed(_)
    ));
    assert!(w.cat.read(|tx| tx.flickr().uploads(id)).unwrap().is_empty());
}

#[test]
fn a_network_failure_is_tried_again_later() {
    let mut w = World::new(&["a.jpg"]);
    let id = w.asset("a.jpg");
    flickr::enqueue(
        &mut w.cat,
        &[Request {
            asset: id,
            title: "a".into(),
            description: String::new(),
            tags: vec![],
        }],
        Privacy::FriendsFamily,
    )
    .unwrap();
    let http = FakeFlickr::new(vec![Err("connection reset".into())]);
    w.run(uploader(http.clone(), true));
    let job = w.job(id).unwrap();
    assert_eq!(job.state, JobState::Queued, "retried later");
    assert!(job.not_before_ms > 0);
    assert!(matches!(
        flickr::state(&w.cat, id).unwrap(),
        State::Waiting { retry: Some(_) }
    ));
    // What the user chose is still there for the next try.
    let q = w.cat.read(|tx| tx.flickr().queued(id)).unwrap().unwrap();
    assert_eq!(q.privacy, "friends_family");
}

#[test]
fn not_signed_in_nothing_is_sent() {
    let mut w = World::new(&["a.jpg"]);
    let id = w.asset("a.jpg");
    flickr::enqueue(
        &mut w.cat,
        &[Request {
            asset: id,
            title: "a".into(),
            description: String::new(),
            tags: vec![],
        }],
        Privacy::Public,
    )
    .unwrap();
    let http = FakeFlickr::new(vec![]);
    w.run(uploader(http.clone(), false));
    assert!(http.sent().is_empty());
    let job = w.job(id).unwrap();
    assert_eq!(job.state, JobState::Failed);
    assert!(job.error.unwrap().contains("Sign in to Flickr"));
}

#[test]
fn stop_removes_uploads_not_started() {
    let mut w = World::new(&["a.jpg", "b.jpg"]);
    let (a, b) = (w.asset("a.jpg"), w.asset("b.jpg"));
    let req = |id| Request {
        asset: id,
        title: "x".into(),
        description: String::new(),
        tags: vec![],
    };
    assert_eq!(
        flickr::enqueue(&mut w.cat, &[req(a), req(b)], Privacy::Public).unwrap(),
        2
    );
    assert_eq!(flickr::stop(&mut w.cat, &[a]).unwrap(), 1);
    assert!(w.job(a).is_none());
    assert!(w.cat.read(|tx| tx.flickr().queued(a)).unwrap().is_none());
    assert!(matches!(flickr::state(&w.cat, a).unwrap(), State::None));
    assert!(w.job(b).is_some());
}

#[test]
fn signing_in_takes_a_request_token_then_the_code() {
    let http = FakeFlickr::new(vec![
        Ok((
            200,
            "oauth_callback_confirmed=true&oauth_token=72157-req&oauth_token_secret=reqsecret"
                .into(),
        )),
        Ok((
            200,
            "fullname=Test%20User&oauth_token=72157-acc&oauth_token_secret=accsecret\
             &user_nsid=12345678%40N00&username=tester"
                .into(),
        )),
        Ok((
            200,
            r#"{"user":{"id":"12345678@N00","username":{"_content":"tester"}},"stat":"ok"}"#.into(),
        )),
        Ok((
            200,
            r#"{"stat":"fail","code":98,"message":"Invalid auth token"}"#.into(),
        )),
        Ok((401, "oauth_problem=signature_invalid".into())),
    ]);
    let f = Flickr::new(http.clone()).with_stamp(fixed_stamp());
    let pending = f.request_token(&app()).unwrap();
    assert_eq!(pending.token, "72157-req");
    assert_eq!(
        pending.authorize_url,
        "https://www.flickr.com/services/oauth/authorize?oauth_token=72157-req&perms=write"
    );
    let first = &http.sent()[0].url;
    assert!(first.starts_with(client::REQUEST_TOKEN_URL));
    assert!(first.contains("oauth_callback=oob"));
    assert!(first.contains("oauth_signature="));
    assert!(!first.contains(&app().secret), "the secret only signs");

    assert!(matches!(
        f.access_token(&app(), &pending, "  "),
        Err(FlickrError::Refused(_))
    ));
    let acc = f.access_token(&app(), &pending, "123-456-789").unwrap();
    assert_eq!(acc.nsid, "12345678@N00");
    assert_eq!(acc.username, "tester");
    assert_eq!(acc.token, "72157-acc");
    assert!(http.sent()[1].url.contains("oauth_verifier=123-456-789"));
    assert!(http.sent()[1].url.contains("oauth_token=72157-req"));

    assert_eq!(f.test_login(&app(), &acc).unwrap(), "tester");
    assert!(http.sent()[2].url.contains("method=flickr.test.login"));
    assert!(matches!(
        f.test_login(&app(), &acc),
        Err(FlickrError::SignedOut(_))
    ));
    let e = f.test_login(&app(), &acc).unwrap_err();
    assert!(matches!(e, FlickrError::SignedOut(_)));
    assert!(e.to_string().contains("signature_invalid"));
    // Debug output hides the secrets.
    assert!(!format!("{acc:?} {:?} {pending:?}", app()).contains("secret"));
}

/// One page of `flickr.people.getPhotos` as Flickr answers it (numbers
/// sometimes as strings).
fn photos_page(page: u32, pages: u32, total: u64, ids: &[(&str, i64)]) -> String {
    let photos: Vec<serde_json::Value> = ids
        .iter()
        .map(|(id, up)| {
            serde_json::json!({
                "id": id, "owner": "12345678@N00", "title": format!("T{id}"),
                "ispublic": 0, "isfriend": 1, "isfamily": 1,
                "dateupload": up.to_string(), "datetaken": "2024-06-15 09:00:00",
                "url_q": format!("https://live.staticflickr.com/65535/{id}_abc_q.jpg"),
            })
        })
        .collect();
    serde_json::json!({
        "photos": {"page": page, "pages": pages, "perpage": 500, "total": total.to_string(), "photo": photos},
        "stat": "ok"
    })
    .to_string()
}

#[test]
fn the_account_is_read_page_by_page() {
    use keepsake_core::flickr::account;
    let http = FakeFlickr::new(vec![
        Ok((
            200,
            photos_page(1, 2, 3, &[("30", 1_718_449_200), ("20", 1_718_445_600)]),
        )),
        // A photo uploaded while reading: 20 is on this page again.
        Ok((
            200,
            photos_page(2, 2, 3, &[("20", 1_718_445_600), ("10", 1_704_024_000)]),
        )),
    ]);
    let f = Flickr::new(http.clone()).with_stamp(fixed_stamp());
    let mut seen = Vec::new();
    let photos = account::list(
        &f,
        &app(),
        &account(),
        &mut |done, total| seen.push((done, total)),
        &AtomicBool::new(false),
    )
    .unwrap();
    assert_eq!(
        photos.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(),
        ["30", "20", "10"]
    );
    assert_eq!(seen, [(2, 3), (3, 3)]);
    let p = &photos[0];
    assert_eq!(p.privacy, "friends_family");
    assert_eq!(p.title, "T30");
    assert_eq!(
        p.thumb.as_deref(),
        Some("https://live.staticflickr.com/65535/30_abc_q.jpg")
    );
    assert_eq!(p.url, "https://www.flickr.com/photos/12345678%40N00/30/");
    let sent = http.sent();
    assert_eq!(sent.len(), 2);
    assert!(sent[0].url.contains("method=flickr.people.getPhotos"));
    assert!(sent[0].url.contains("user_id=me"));
    assert!(sent[0].url.contains("per_page=500"));
    assert!(sent[1].url.contains("page=2"));
    let t = account::tree(&photos, &chrono::Utc);
    assert_eq!((t[0].year, t[0].count, t[1].year), (2024, 2, 2023));
}

#[test]
fn reading_the_account_says_when_to_sign_in_again() {
    use keepsake_core::flickr::account;
    let http = FakeFlickr::new(vec![Ok((
        200,
        r#"{"stat":"fail","code":98,"message":"Invalid auth token"}"#.into(),
    ))]);
    let f = Flickr::new(http).with_stamp(fixed_stamp());
    let e = account::list(
        &f,
        &app(),
        &account(),
        &mut |_, _| {},
        &AtomicBool::new(false),
    )
    .unwrap_err();
    assert!(matches!(e, FlickrError::SignedOut(_)));
    assert!(e.to_string().contains("Sign in to Flickr again"));
    // Stopped before the first page: nothing asked.
    let http = FakeFlickr::new(vec![]);
    let f = Flickr::new(http.clone());
    assert!(account::list(
        &f,
        &app(),
        &account(),
        &mut |_, _| {},
        &AtomicBool::new(true)
    )
    .is_err());
    assert!(http.sent().is_empty());
}

/// The answers for one group: its limits, its latest photos, the user's.
fn group_answers(theirs: &[&str], mine: &[(&str, &str)]) -> Vec<Result<(u16, String), String>> {
    let photo = |id: &str, owner: &str, tags: &str| serde_json::json!({"id": id, "owner": owner, "title": "", "tags": tags});
    let others: Vec<_> = theirs
        .iter()
        .enumerate()
        .map(|(i, t)| photo(&format!("9{i}"), "someone@N01", t))
        .collect();
    let own: Vec<_> = mine
        .iter()
        .map(|(id, t)| photo(id, "12345678@N00", t))
        .collect();
    let list = |p: Vec<serde_json::Value>| serde_json::json!({"stat": "ok", "photos": {"page": 1, "pages": 1, "photo": p}});
    vec![
        Ok((
            200,
            r#"{"stat":"ok","group":{"ispoolmoderated":1,"throttle":{"count":"3","mode":"day","remaining":"2"},"restrictions":{"photos_ok":1}}}"#
                .into(),
        )),
        // The user's own among the latest are counted apart.
        Ok((200, list([others, own.clone()].concat()).to_string())),
        Ok((200, list(own).to_string())),
    ]
}

const GROUPS: &str = r#"{"stat":"ok","groups":{"group":[
    {"nsid":"2@N00","name":"Trains","admin":0,"invitation_only":0,"members":"50","pool_count":"900"},
    {"nsid":"1@N00","name":"Air Canada","admin":1,"invitation_only":1,"members":"7","pool_count":"3"}]}}"#;

#[test]
fn the_groups_are_read_kept_and_gone_on_with() {
    use keepsake_core::flickr::groups::{self, Go, Kept};
    let w = World::new(&[]);
    let stop = AtomicBool::new(false);
    let go = Go {
        every: std::time::Duration::ZERO,
        stop: &stop,
    };
    let mut answers = vec![Ok((200, GROUPS.to_owned()))];
    answers.extend(group_answers(
        &["aircanada yyz a:b=c", "aircanada yyz", "aircanada once"],
        &[("501", "aircanada cfejc")],
    ));
    // Flickr is not reached for the second group.
    answers.push(Err("offline".into()));
    let http = FakeFlickr::new(answers);
    let f = Flickr::new(http.clone()).with_stamp(fixed_stamp());
    let mut kept = Kept {
        nsid: account().nsid,
        ..Kept::default()
    };
    let mut seen = Vec::new();
    let r = groups::read(
        &f,
        &app(),
        &account(),
        &mut kept,
        false,
        &go,
        &mut |n, _| seen.push(n),
    );
    assert!(r.is_err());
    assert_eq!(seen, [0, 1]);
    let g = &kept.groups[0];
    assert_eq!(
        (g.name.as_str(), g.mine, g.invite_only),
        ("Air Canada", true, true)
    );
    assert_eq!(
        (g.members, g.photos, g.sampled, g.moderated),
        (7, 3, 3, true)
    );
    assert_eq!(g.tags, [("aircanada".into(), 3), ("yyz".into(), 2)].into());
    assert_eq!(
        (g.room(), groups::limit_text(g).as_deref()),
        (Some(2), Some("3 a day"))
    );
    assert_eq!(kept.examples["501"].tags, ["aircanada", "cfejc"]);
    let sent = http.sent();
    assert!(sent[0].url.contains("user_id=12345678%40N00"));
    assert!(sent[3].url.contains("user_id=12345678%40N00") && !sent[2].url.contains("user_id"));
    groups::save(&w.lib, &kept).unwrap();
    assert!(groups::load(&w.lib, "other@N00").unwrap().groups.is_empty());

    // Going on asks only for the one not read; a refusal is said.
    let mut kept = groups::load(&w.lib, &account().nsid).unwrap();
    let http = FakeFlickr::new(vec![
        Ok((200, GROUPS.to_owned())),
        Ok((
            200,
            r#"{"stat":"fail","code":1,"message":"Group not found"}"#.into(),
        )),
    ]);
    let f = Flickr::new(http.clone()).with_stamp(fixed_stamp());
    let stopped = groups::read(
        &f,
        &app(),
        &account(),
        &mut kept,
        false,
        &go,
        &mut |_, _| {},
    );
    assert!(!stopped.unwrap());
    assert_eq!(http.sent().len(), 2);
    assert!(kept.groups[1]
        .problem
        .as_deref()
        .unwrap()
        .contains("Group not found"));
    assert!(kept.groups[0].read_ms.is_some() && kept.examples.contains_key("501"));
    let csv = groups::to_csv(&kept);
    assert!(
        csv.contains(
            "Air Canada,admin,7,3,1,3 a day,2,yes,yes,https://www.flickr.com/groups/1%40N00/\r\n"
        ),
        "{csv}"
    );

    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    let http = FakeFlickr::new(vec![]);
    let f = Flickr::new(http.clone());
    assert!(groups::read(&f, &app(), &account(), &mut kept, true, &go, &mut |_, _| {}).unwrap());
    assert!(http.sent().is_empty());
}

#[test]
fn an_uploaded_photo_goes_in_the_groups_ticked_for_it() {
    use keepsake_core::flickr::groups::{self, Go, Standing};
    let mut w = World::new(&["a.JPG", "b.JPG"]);
    let ids = [w.asset("a.JPG"), w.asset("b.JPG")];
    let before = std::fs::read(w.media.join("a.JPG")).unwrap();
    let requests = ids.map(|asset| Request {
        asset,
        title: "T".into(),
        description: String::new(),
        tags: vec![],
    });
    let to = |ids: &[&str]| -> Vec<(String, String)> {
        ids.iter()
            .map(|i| ((*i).into(), format!("Group {i}")))
            .collect()
    };
    let nsid = account().nsid;
    groups::want(
        &w.lib,
        &nsid,
        vec![(ids[0], to(&["1@N00", "2@N00", "3@N00"])), (ids[1], vec![])],
    )
    .unwrap();
    flickr::enqueue(&mut w.cat, &requests, Privacy::Public).unwrap();
    let said = |code: u32| {
        Ok((
            200,
            format!(r#"{{"stat":"fail","code":{code},"message":"No"}}"#),
        ))
    };
    let http = FakeFlickr::new(vec![
        Ok((200, OK_UPLOAD.into())),
        Ok((200, r#"{"stat":"ok"}"#.into())),
        said(6),
        said(5),
        Ok((200, OK_UPLOAD.replace("0001", "0002"))),
    ]);
    w.run(uploader(http.clone(), true));
    let sent = http.sent();
    assert_eq!(sent.len(), 5, "the photo with no group ticked goes in none");
    let body = String::from_utf8(sent[1].body.clone()).unwrap();
    assert_eq!(sent[1].url, client::REST_URL);
    for part in [
        "method=flickr.groups.pools.add",
        "photo_id=53300000001",
        "group_id=1%40N00",
        "oauth_signature=",
    ] {
        assert!(body.contains(part), "{body}");
    }
    assert!(!body.contains("token-secret") && !body.contains("app-secret"));
    let of = |w: &World| -> Vec<(Standing, Option<String>)> {
        let all = groups::wanted(&w.lib, &ids).unwrap();
        assert!(!all.contains_key(&ids[1]));
        all[&ids[0]]
            .groups
            .iter()
            .map(|g| (g.standing, g.why.clone()))
            .collect()
    };
    let g = of(&w);
    assert_eq!(
        [g[0].0, g[1].0, g[2].0],
        [Standing::Added, Standing::WithAdmin, Standing::Refused]
    );
    assert!(g[2].1.as_deref().unwrap().contains("limit"));
    assert_eq!(std::fs::read(w.media.join("a.JPG")).unwrap(), before);

    // Not reached: waiting, with why, and done the next time. Stop ends it.
    let stop = AtomicBool::new(false);
    let go = Go {
        every: std::time::Duration::ZERO,
        stop: &stop,
    };
    groups::want(&w.lib, &nsid, vec![(ids[0], to(&["1@N00", "2@N00"]))]).unwrap();
    let nothing = uploader(FakeFlickr::new(vec![]), true);
    assert!(
        groups::settle(&w.lib, &nothing, &go).unwrap(),
        "not uploaded yet"
    );
    groups::uploaded(&w.lib, ids[0], "77").unwrap();
    assert!(groups::settle(&w.lib, &nothing, &go).is_err());
    assert!(matches!(&of(&w)[0], (Standing::Waiting, Some(_))));
    let http = FakeFlickr::new(vec![said(3), Err("offline".into())]);
    assert!(groups::settle(&w.lib, &uploader(http, true), &go).is_err());
    assert_eq!(of(&w)[0].0, Standing::Added, "it was in it already");
    groups::stop(&w.lib, &ids).unwrap();
    assert_eq!(of(&w)[1], (Standing::Refused, Some("Stopped".into())));
    assert!(groups::settle(&w.lib, &nothing, &go).unwrap());
}

#[test]
fn a_photo_of_a_private_place_is_sent_without_its_location() {
    let mut w = World::new(&["home.JPG", "park.JPG"]);
    // As a camera writes it: a GPS directory in the Exif data.
    let gps = [
        &b"\xFF\xE1\x00\x34Exif\0\0II*\0\x08\0\0\0"[..],
        b"\x01\0\x25\x88\x04\0\x01\0\0\0\x1A\0\0\0\0\0\0\0",
        b"\x01\0\x01\0\x02\0\x04\0\0\0SECR\0\0\0\0",
    ]
    .concat();
    let mut before = Vec::new();
    for f in ["home.JPG", "park.JPG"] {
        let plain = jpeg(64, 48);
        let bytes = [&plain[..2], &gps, &plain[2..]].concat();
        std::fs::write(w.media.join(f), &bytes).unwrap();
        before.push(bytes);
    }
    let (home, park) = (w.asset("home.JPG"), w.asset("park.JPG"));
    w.tag(home, "Place|Name|Home");
    w.tag(park, "Place|Name|High Park");
    let requests = [home, park].map(|asset| Request {
        asset,
        title: "x".into(),
        description: String::new(),
        tags: Vec::new(),
    });
    flickr::enqueue(&mut w.cat, &requests, Privacy::Public).unwrap();
    let ok = || Ok((200, OK_UPLOAD.into()));
    let http = FakeFlickr::new(vec![ok(), ok()]);
    w.run(uploader(http.clone(), true));
    let told: Vec<bool> = http
        .sent()
        .iter()
        .map(|s| s.body.windows(4).any(|b| b == b"SECR"))
        .collect();
    assert_eq!(told, [false, true]);
    // The originals are as they were.
    for (f, b) in ["home.JPG", "park.JPG"].iter().zip(before) {
        assert_eq!(std::fs::read(w.media.join(f)).unwrap(), b);
    }
}

#[test]
fn an_uploaded_photo_goes_on_the_map_and_one_of_a_private_place_never() {
    use keepsake_core::flickr::groups::Go;
    use keepsake_core::flickr::map::{self, Standing};
    use keepsake_core::geotag::{self, Decision, Spot};
    let mut w = World::new(&["park.JPG", "home.JPG", "lost.JPG"]);
    let [park, home, lost] = ["park.JPG", "home.JPG", "lost.JPG"].map(|f| w.asset(f));
    w.tag(park, "Place|Name|High Park");
    w.tag(home, "Place|Name|Home");
    w.tag(lost, "Place|Name|Somewhere");
    let at = |lat: f64| {
        let label = "x".to_owned();
        let lon = -79.4637;
        Some(Decision::Use(Spot { lat, lon, label }))
    };
    let key = |n: &str| geotag::key(None, None, Some(n));
    geotag::decide(
        &w.lib,
        vec![(key("High Park"), at(43.64651234)), (key("Home"), at(43.1))],
    )
    .unwrap();
    let ids = [park, home, lost];
    let requests = ids.map(|asset| Request {
        asset,
        title: "x".into(),
        description: String::new(),
        tags: Vec::new(),
    });
    let nsid = account().nsid;
    let ok = || Ok((200, r#"{"stat":"ok"}"#.to_owned()));
    let up = |n: &str| Ok((200, OK_UPLOAD.replace("0001", n)));

    // Only the one with a place that may be told.
    map::want(&w.lib, &w.cat, &nsid, &ids, true).unwrap();
    flickr::enqueue(&mut w.cat, &requests, Privacy::Public).unwrap();
    let http = FakeFlickr::new(vec![up("0001"), ok(), up("0002"), up("0003")]);
    w.run(uploader(http.clone(), true));
    let sent = http.sent();
    assert_eq!(sent.len(), 4);
    let maps = |sent: &[Sent]| -> Vec<String> {
        sent.iter()
            .filter(|s| s.url == client::REST_URL)
            .map(|s| String::from_utf8(s.body.clone()).unwrap())
            .collect()
    };
    let said = maps(&sent);
    assert_eq!(said.len(), 1);
    for part in [
        "method=flickr.photos.geo.setLocation",
        "photo_id=5330000000",
        "lat=43.646512",
        "lon=-79.463700",
        "oauth_signature=",
    ] {
        assert!(said[0].contains(part), "{}", said[0]);
    }
    let pins = map::wanted(&w.lib, &ids).unwrap();
    assert_eq!((pins.len(), pins[&park].standing), (1, Standing::Shown));
    let now = |w: &World| map::of_uploads(&w.lib, &w.cat, &nsid).unwrap();
    let n = now(&w);
    assert_eq!((n.ready.len(), n.shown, n.private, n.unknown), (0, 1, 1, 1));

    // Its place corrected: it can be moved, by hand only.
    geotag::decide(&w.lib, vec![(key("High Park"), at(43.65))]).unwrap();
    assert_eq!((now(&w).ready.len(), now(&w).shown), (1, 0));
    let stop = AtomicBool::new(false);
    let go = Go {
        every: std::time::Duration::ZERO,
        stop: &stop,
    };
    let settle = |w: &World, http: &Arc<FakeFlickr>| {
        map::settle(&w.lib, &w.cat, &uploader(http.clone(), true), &go)
    };
    assert_eq!(map::add_uploads(&w.lib, &w.cat, &nsid).unwrap(), 1);
    // Not reached: waiting. Then Flickr wants its setting made first.
    assert!(settle(&w, &FakeFlickr::new(vec![])).is_err());
    assert_eq!(now(&w).waiting, 1);
    let unset = r#"{"stat":"fail","code":7,"message":"User has not configured default viewing settings for location data."}"#;
    let http = FakeFlickr::new(vec![Ok((200, unset.into()))]);
    assert!(settle(&w, &http).unwrap());
    let n = now(&w);
    assert!(n.setting && n.why.is_some());
    assert_eq!((n.ready.len(), n.waiting), (1, 0));
    map::add_uploads(&w.lib, &w.cat, &nsid).unwrap();
    let http = FakeFlickr::new(vec![ok()]);
    assert!(settle(&w, &http).unwrap());
    assert!(maps(&http.sent())[0].contains("lat=43.650000"));
    let n = now(&w);
    assert_eq!((n.ready.len(), n.shown, n.setting), (0, 1, false));

    // Made private before it was sent: it is not.
    geotag::decide(&w.lib, vec![(key("High Park"), at(43.66))]).unwrap();
    map::add_uploads(&w.lib, &w.cat, &nsid).unwrap();
    geotag::describe(&w.lib, &key("High Park"), None, true, None).unwrap();
    let http = FakeFlickr::new(vec![]);
    assert!(settle(&w, &http).unwrap());
    assert!(http.sent().is_empty());
    assert_eq!(now(&w).private, 2);

    // Uploaded again with the option off, and Stop.
    geotag::describe(&w.lib, &key("High Park"), None, false, None).unwrap();
    map::add_uploads(&w.lib, &w.cat, &nsid).unwrap();
    map::stop(&w.lib, Some(&ids)).unwrap();
    let pin = map::wanted(&w.lib, &ids).unwrap().remove(&park).unwrap();
    assert_eq!(pin.why.as_deref(), Some("Stopped"));
    map::want(&w.lib, &w.cat, &nsid, &ids, false).unwrap();
    assert!(map::wanted(&w.lib, &ids).unwrap().is_empty());
}
