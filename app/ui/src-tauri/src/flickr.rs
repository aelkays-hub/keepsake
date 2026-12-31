//! Upload to Flickr for the UI (ADR-046): the user's API key and secret
//! and the sign-in, kept in the OS's credential store (never in a file,
//! the log or a reply to the UI); the upload window's photos; queueing
//! uploads. The work is in `keepsake_core::flickr`; uploads run in the
//! render service's Flickr worker.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use keepsake_core::catalog::AssetId;
use keepsake_core::flickr::groups::{self, Standing};
use keepsake_core::flickr::map;
use keepsake_core::flickr::{self, Account, App, Flickr, Pending, Privacy, Request, TagOptions};
use keepsake_platform::secrets::{self, FLICKR_KEY, FLICKR_SECRET, FLICKR_SIGN_IN};
use tauri::{AppHandle, State};

use crate::api::{
    FlickrAccountDto, FlickrAccountPhotoDto, FlickrAskDto, FlickrDayDto, FlickrFitDto,
    FlickrGroupDto, FlickrGroupsDto, FlickrInGroupDto, FlickrItemDto, FlickrMapDto, FlickrMonthDto,
    FlickrOnMapDto, FlickrPrepareDto, FlickrProgressDto, FlickrProgressItemDto, FlickrRequestDto,
    FlickrStatusDto, FlickrUploadDto, FlickrYearDto, Selection,
};
use crate::convert;
use crate::state::{err, AppState, CmdResult};

/// The sign-in under way: its request token, in memory only.
static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

fn app_keys() -> Option<App> {
    let key = secrets::flickr(FLICKR_KEY).ok().flatten()?;
    let secret = secrets::flickr(FLICKR_SECRET).ok().flatten()?;
    Some(App { key, secret })
}

fn account() -> Option<Account> {
    let s = secrets::flickr(FLICKR_SIGN_IN).ok().flatten()?;
    serde_json::from_str(&s).ok()
}

fn client() -> Flickr {
    Flickr::new(Arc::new(keepsake_core::ai::cloud::UreqHttp::new()))
}

/// The uploader the render service uses: the key and sign-in looked up
/// for each photo.
pub fn uploader() -> Arc<flickr::Uploader> {
    Arc::new(flickr::Uploader::new(
        Arc::new(keepsake_core::ai::cloud::UreqHttp::new()),
        Arc::new(app_keys),
        Arc::new(account),
    ))
}

fn status(state: &AppState) -> CmdResult<FlickrStatusDto> {
    let acc = account();
    let uploaded = match state.try_open() {
        Some(open) => {
            let cat = open.cat()?;
            cat.read(|tx| tx.flickr().uploaded_count()).map_err(err)?
        }
        None => 0,
    };
    Ok(FlickrStatusDto {
        has_app: app_keys().is_some(),
        signed_in: acc.is_some(),
        username: acc.map(|a| a.username),
        awaiting_code: PENDING.lock().map(|p| p.is_some()).unwrap_or(false),
        uploaded,
    })
}

#[tauri::command(async)]
pub fn flickr_status(state: State<'_, AppState>) -> CmdResult<FlickrStatusDto> {
    status(&state)
}

/// A Flickr key or secret as the App Garden gives it: letters and digits.
fn looks_like(s: &str, min: usize) -> bool {
    (min..=64).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Save the API key and secret (both blank: remove them, and sign out).
#[tauri::command(async)]
pub fn flickr_set_app(
    state: State<'_, AppState>,
    key: String,
    secret: String,
) -> CmdResult<FlickrStatusDto> {
    let (key, secret) = (key.trim(), secret.trim());
    match (key.is_empty(), secret.is_empty()) {
        (true, true) => {
            secrets::set_flickr(FLICKR_KEY, None).map_err(err)?;
            secrets::set_flickr(FLICKR_SECRET, None).map_err(err)?;
            secrets::set_flickr(FLICKR_SIGN_IN, None).map_err(err)?;
        }
        (false, false) => {
            if !looks_like(key, 16) || !looks_like(secret, 8) {
                return Err(
                    "That does not look like a Flickr API key and secret (letters and digits, from Flickr's App Garden)."
                        .into(),
                );
            }
            secrets::set_flickr(FLICKR_KEY, Some(key)).map_err(err)?;
            secrets::set_flickr(FLICKR_SECRET, Some(secret)).map_err(err)?;
            // A sign-in belongs to the key it was made with.
            secrets::set_flickr(FLICKR_SIGN_IN, None).map_err(err)?;
        }
        _ => return Err("Fill in both the key and the secret.".into()),
    }
    if let Ok(mut p) = PENDING.lock() {
        *p = None;
    }
    forget_account();
    status(&state)
}

/// Start signing in: Flickr's page where the user allows Keepsake opens in
/// the browser (its address is returned too, to copy).
#[tauri::command(async)]
pub fn flickr_sign_in_start() -> CmdResult<String> {
    let app = app_keys().ok_or("Add your Flickr API key and secret first.")?;
    let pending = client().request_token(&app).map_err(err)?;
    let url = pending.authorize_url.clone();
    *PENDING.lock().map_err(|_| "sign-in state poisoned")? = Some(pending);
    if let Err(e) = keepsake_core::external::open_url(&url) {
        tracing::warn!("could not open the browser for the Flickr sign-in: {e}");
    }
    Ok(url)
}

/// Finish signing in with the code Flickr showed.
#[tauri::command(async)]
pub fn flickr_sign_in_finish(
    state: State<'_, AppState>,
    code: String,
) -> CmdResult<FlickrStatusDto> {
    let app = app_keys().ok_or("Add your Flickr API key and secret first.")?;
    let pending = PENDING
        .lock()
        .map_err(|_| "sign-in state poisoned")?
        .clone()
        .ok_or("Choose Sign in to Flickr first.")?;
    let acc = client().access_token(&app, &pending, &code).map_err(err)?;
    let json = serde_json::to_string(&acc).map_err(err)?;
    secrets::set_flickr(FLICKR_SIGN_IN, Some(&json)).map_err(err)?;
    if let Ok(mut p) = PENDING.lock() {
        *p = None;
    }
    forget_account();
    status(&state)
}

/// Sign out: the sign-in is removed from this computer (Keepsake can be
/// removed from the account on flickr.com too).
#[tauri::command(async)]
pub fn flickr_sign_out(state: State<'_, AppState>) -> CmdResult<FlickrStatusDto> {
    secrets::set_flickr(FLICKR_SIGN_IN, None).map_err(err)?;
    if let Ok(mut p) = PENDING.lock() {
        *p = None;
    }
    forget_account();
    status(&state)
}

/// Ask Flickr whether the sign-in works.
#[tauri::command(async)]
pub fn flickr_test() -> CmdResult<String> {
    let app = app_keys().ok_or("Add your Flickr API key and secret first.")?;
    let acc = account().ok_or("Sign in to Flickr first.")?;
    let name = client().test_login(&app, &acc).map_err(err)?;
    Ok(format!("Flickr says you are signed in as {name}."))
}

/// Open a photo's Flickr page in the browser.
#[tauri::command(async)]
pub fn flickr_open(url: String) -> CmdResult<()> {
    keepsake_core::external::open_url(&url).map_err(err)
}

fn date(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map(|d| d.format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

/// The Upload to Flickr window: the selected photos with their title and
/// suggested tags, and their earlier uploads.
#[tauri::command(async)]
pub fn flickr_prepare(
    state: State<'_, AppState>,
    selection: Selection,
    camera: bool,
    machine: bool,
    parents: bool,
    place: bool,
    place_text: bool,
) -> CmdResult<FlickrPrepareDto> {
    let mut ids: Vec<AssetId> = Vec::new();
    for id in crate::edit::resolve(&state, &selection)? {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    if ids.is_empty() {
        return Err("Select the photos first.".into());
    }
    let opts = TagOptions {
        camera,
        machine,
        parents,
        place,
        place_text,
    };
    let open = state.open()?;
    let mut items = Vec::new();
    {
        let cat = open.cat()?;
        for id in &ids {
            let p = flickr::prepare(&open.lib, &cat, *id, opts).map_err(err)?;
            let (_, thumb) = crate::aircraft::photo_of(&cat, &open.cache, *id)?;
            items.push(FlickrItemDto {
                id: id.to_string(),
                name: p.name,
                thumb,
                title: p.title,
                description: p.description,
                tags: p.tags,
                video: p.video,
                on_map: match p.on_map {
                    map::Spot::At(..) => "yes",
                    map::Spot::Private => "private",
                    map::Spot::Unknown => "unknown",
                }
                .to_owned(),
                uploads: p
                    .uploads
                    .into_iter()
                    .map(|u| FlickrUploadDto {
                        url: u.url,
                        privacy: u.privacy,
                        date: date(u.uploaded_ms),
                    })
                    .collect(),
            });
        }
    }
    Ok(FlickrPrepareDto {
        items,
        status: status(&state)?,
    })
}

/// Upload these photos (in the background), visible to `privacy`, and put
/// them on Flickr's map when `on_map` (never those of a private place).
#[tauri::command(async)]
pub fn flickr_upload(
    app: AppHandle,
    state: State<'_, AppState>,
    items: Vec<FlickrRequestDto>,
    privacy: String,
    on_map: bool,
) -> CmdResult<u64> {
    let privacy = Privacy::parse(&privacy).ok_or("Choose who may see the photos.")?;
    if app_keys().is_none() {
        return Err("Add your Flickr API key and secret in Settings → Flickr first.".into());
    }
    if items.is_empty() {
        return Err("Tick the photos to upload first.".into());
    }
    let acc = account().ok_or("Sign in to Flickr in Settings → Flickr first.")?;
    let open = state.open()?;
    let names: HashMap<String, String> = groups::load(&open.lib, &acc.nsid)
        .map_err(err)?
        .groups
        .into_iter()
        .map(|g| (g.id, g.name))
        .collect();
    let mut requests = Vec::new();
    let mut wanted = Vec::new();
    for it in &items {
        let asset: AssetId = convert::id(&it.id, "asset")?;
        // A photo only some may see is not shown to a group.
        let of = it
            .groups
            .iter()
            .filter(|_| privacy == Privacy::Public)
            .filter_map(|id| names.get(id).map(|n| (id.clone(), n.clone())))
            .collect();
        wanted.push((asset, of));
        requests.push(Request {
            asset,
            title: it.title.clone(),
            description: it.description.clone(),
            tags: it.tags.clone(),
        });
    }
    // First: the worker may be done with a photo at once.
    groups::want(&open.lib, &acc.nsid, wanted).map_err(err)?;
    let n = {
        let mut cat = open.writer()?;
        let ids: Vec<AssetId> = requests.iter().map(|r| r.asset).collect();
        map::want(&open.lib, &cat, &acc.nsid, &ids, on_map).map_err(err)?;
        flickr::enqueue(&mut cat, &requests, privacy).map_err(err)?
    };
    crate::render::start_service(&app)?;
    Ok(n)
}

/// Where the uploads of `ids` stand.
#[tauri::command(async)]
pub fn flickr_upload_status(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> CmdResult<FlickrProgressDto> {
    use keepsake_core::flickr::State as Up;
    let ids = convert::ids(&ids)?;
    let open = state.open()?;
    let cat = open.cat()?;
    let mut wanted = groups::wanted(&open.lib, &ids).map_err(err)?;
    let mut pins = map::wanted(&open.lib, &ids).map_err(err)?;
    let mut pending = 0;
    let mut items = Vec::new();
    for id in &ids {
        let (st, url, error) = match flickr::state(&cat, *id).map_err(err)? {
            Up::Waiting { retry: None } => ("waiting", None, None),
            Up::Waiting { retry: Some(e) } => ("retrying", None, Some(e)),
            Up::Uploading => ("uploading", None, None),
            Up::Done(u) => ("done", Some(u.url), None),
            Up::Failed(e) => ("failed", None, Some(e)),
            Up::None => ("none", None, None),
        };
        let of = wanted.remove(id).map(|w| w.groups).unwrap_or_default();
        let pin = pins.remove(id);
        let going = of.iter().any(|g| g.standing == Standing::Waiting)
            || pin
                .as_ref()
                .is_some_and(|p| p.standing == map::Standing::Waiting);
        if matches!(st, "waiting" | "retrying" | "uploading") || (st == "done" && going) {
            pending += 1;
        }
        items.push(FlickrProgressItemDto {
            id: id.to_string(),
            state: st.to_owned(),
            url,
            error,
            map: pin.map(|p| FlickrOnMapDto {
                state: match p.standing {
                    map::Standing::Waiting => "waiting",
                    map::Standing::Shown => "shown",
                    map::Standing::Refused => "refused",
                }
                .to_owned(),
                why: p.why,
                setting: p.setting,
            }),
            groups: of
                .into_iter()
                .map(|g| FlickrInGroupDto {
                    name: g.name,
                    state: match g.standing {
                        Standing::Waiting => "waiting",
                        Standing::Added => "added",
                        Standing::WithAdmin => "with_admin",
                        Standing::Refused => "refused",
                    }
                    .to_owned(),
                    why: g.why,
                })
                .collect(),
        });
    }
    Ok(FlickrProgressDto { pending, items })
}

/// Stop the uploads of `ids` not yet started.
#[tauri::command(async)]
pub fn flickr_upload_stop(state: State<'_, AppState>, ids: Vec<String>) -> CmdResult<()> {
    let ids = convert::ids(&ids)?;
    let open = state.open()?;
    groups::stop(&open.lib, &ids).map_err(err)?;
    map::stop(&open.lib, Some(&ids)).map_err(err)?;
    let mut cat = open.writer()?;
    flickr::stop(&mut cat, &ids).map_err(err)?;
    Ok(())
}

/// Report → Flickr (ADR-110): the photos uploaded with Keepsake and Flickr's
/// map.
#[tauri::command(async)]
pub fn flickr_map(state: State<'_, AppState>) -> CmdResult<FlickrMapDto> {
    let acc = account().ok_or("Sign in to Flickr in Settings → Flickr first.")?;
    let open = state.open()?;
    let cat = open.cat()?;
    let m = map::of_uploads(&open.lib, &cat, &acc.nsid).map_err(err)?;
    Ok(FlickrMapDto {
        ready: m.ready.len() as u64,
        shown: m.shown,
        waiting: m.waiting,
        private: m.private,
        unknown: m.unknown,
        why: m.why,
        setting: m.setting,
    })
}

/// Put those that are ready on the map, in the background: follow with
/// `flickr_map`.
#[tauri::command(async)]
pub fn flickr_map_add(app: AppHandle, state: State<'_, AppState>) -> CmdResult<u64> {
    let acc = account().ok_or("Sign in to Flickr in Settings → Flickr first.")?;
    let open = state.open()?;
    let n = {
        let cat = open.cat()?;
        map::add_uploads(&open.lib, &cat, &acc.nsid).map_err(err)?
    };
    crate::render::start_service(&app)?;
    Ok(n)
}

/// Stop: those on the map already stay there.
#[tauri::command(async)]
pub fn flickr_map_stop(state: State<'_, AppState>) -> CmdResult<()> {
    map::stop(&state.open()?.lib, None).map_err(err)
}

/// Flickr's page where the user says who sees locations.
#[tauri::command(async)]
pub fn flickr_map_setting() -> CmdResult<()> {
    keepsake_core::external::open_url(map::SETTING_URL).map_err(err)
}

/// How reading the groups stands.
struct GroupsRead {
    reading: bool,
    done: u64,
    total: u64,
    error: Option<String>,
}

static GROUPS: Mutex<GroupsRead> = Mutex::new(GroupsRead {
    reading: false,
    done: 0,
    total: 0,
    error: None,
});
static GROUPS_STOP: AtomicBool = AtomicBool::new(false);

fn groups_now() -> std::sync::MutexGuard<'static, GroupsRead> {
    GROUPS.lock().unwrap_or_else(|p| p.into_inner())
}

/// Report → Flickr → Groups (ADR-105): the user's groups as last read.
#[tauri::command(async)]
pub fn flickr_groups(state: State<'_, AppState>) -> CmdResult<FlickrGroupsDto> {
    let acc = account();
    let kept = match &acc {
        Some(a) => groups::load(&state.open()?.lib, &a.nsid).map_err(err)?,
        None => groups::Kept::default(),
    };
    let n = groups_now();
    Ok(FlickrGroupsDto {
        signed_in: acc.is_some(),
        username: acc.map(|a| a.username),
        reading: n.reading,
        done: n.done,
        total: n.total,
        error: n.error.clone(),
        read_at: kept
            .groups
            .iter()
            .filter_map(|g| g.read_ms)
            .min()
            .and_then(chrono::DateTime::from_timestamp_millis)
            .map(|t| {
                t.with_timezone(&chrono::Local)
                    .format("%Y-%m-%d %H:%M")
                    .to_string()
            }),
        groups: kept
            .groups
            .into_iter()
            .map(|g| FlickrGroupDto {
                url: g.url(),
                limit: groups::limit_text(&g),
                room: g.room(),
                yours: g.own.len() as u64,
                read: g.read_ms.is_some(),
                id: g.id,
                name: g.name,
                mine: g.mine,
                invite_only: g.invite_only,
                members: g.members,
                photos: g.photos,
                moderated: g.moderated,
                problem: g.problem,
            })
            .collect(),
    })
}

/// Read the groups from Flickr in the background (`again`: all of them,
/// else those not read yet): follow with `flickr_groups`.
#[tauri::command(async)]
pub fn flickr_groups_read(state: State<'_, AppState>, again: bool) -> CmdResult<()> {
    let app = app_keys().ok_or("Add your Flickr API key and secret in Settings → Flickr first.")?;
    let acc = account().ok_or("Sign in to Flickr in Settings → Flickr first.")?;
    let lib = state.open()?.lib.clone();
    {
        let mut n = groups_now();
        if n.reading {
            return Ok(());
        }
        *n = GroupsRead {
            reading: true,
            done: 0,
            total: 0,
            error: None,
        };
    }
    GROUPS_STOP.store(false, Ordering::SeqCst);
    let work = move || -> Result<(), flickr::FlickrError> {
        let mut kept = groups::load(&lib, &acc.nsid)?;
        let go = groups::Go {
            every: groups::EVERY,
            stop: &GROUPS_STOP,
        };
        let mut saved = Ok(());
        let mut since = 0;
        let read = groups::read(
            &client(),
            &app,
            &acc,
            &mut kept,
            again,
            &go,
            &mut |done, kept| {
                {
                    let mut n = groups_now();
                    (n.done, n.total) = (done as u64, kept.groups.len() as u64);
                }
                // The list at once, then every few groups.
                if since % 10 == 0 && saved.is_ok() {
                    saved = groups::save(&lib, kept);
                }
                since += 1;
            },
        );
        // What was read stays, however it ended.
        if !kept.groups.is_empty() || read.is_ok() {
            groups::save(&lib, &kept)?;
        }
        read.map(drop)
    };
    let spawned = std::thread::Builder::new()
        .name("flickr-groups".into())
        .spawn(move || {
            let r = work();
            let mut n = groups_now();
            n.reading = false;
            if let Err(e) = r {
                tracing::warn!("reading the Flickr groups: {e}");
                n.error = Some(e.to_string());
            }
        });
    if let Err(e) = spawned {
        groups_now().reading = false;
        return Err(err(e));
    }
    Ok(())
}

/// Stop reading: the groups read so far stay.
#[tauri::command]
pub fn flickr_groups_stop() {
    GROUPS_STOP.store(true, Ordering::SeqCst);
}

/// Write the groups as CSV to `path` (from the save dialog).
#[tauri::command(async)]
pub fn flickr_groups_csv(state: State<'_, AppState>, path: String) -> CmdResult<String> {
    let acc = account().ok_or("Sign in to Flickr in Settings → Flickr first.")?;
    let mut out = std::path::PathBuf::from(path.trim());
    if out.as_os_str().is_empty() {
        return Err("Choose where to save the file.".into());
    }
    if out.extension().is_none() {
        out.set_extension("csv");
    }
    let kept = groups::load(&state.open()?.lib, &acc.nsid).map_err(err)?;
    groups::write_csv(&kept, &out).map_err(err)?;
    Ok(out.to_string_lossy().into_owned())
}

/// The groups each photo of the upload window fits, best first. Worked out
/// on this computer from what was read.
#[tauri::command(async)]
pub fn flickr_groups_for(
    state: State<'_, AppState>,
    photos: Vec<FlickrAskDto>,
) -> CmdResult<Vec<Vec<FlickrFitDto>>> {
    let Some(acc) = account() else {
        return Ok(vec![Vec::new(); photos.len()]);
    };
    let kept = groups::load(&state.open()?.lib, &acc.nsid).map_err(err)?;
    let photos: Vec<groups::Example> = photos
        .into_iter()
        .map(|p| groups::Example {
            title: p.title,
            tags: p.tags,
        })
        .collect();
    Ok(groups::suggest(&kept, &photos)
        .into_iter()
        .map(|fits| {
            fits.into_iter()
                .map(|f| FlickrFitDto {
                    group: kept.groups[f.group].id.clone(),
                    why: f.why,
                })
                .collect()
        })
        .collect())
}

/// Report → Flickr: the account's photos, read from Flickr and kept in
/// memory only (never in the catalog) until read again.
#[derive(Default)]
struct AccountRead {
    reading: bool,
    read: u64,
    total: u64,
    error: Option<String>,
    /// The account read, and when (Unix ms).
    nsid: Option<String>,
    read_ms: Option<i64>,
    photos: Option<Arc<Vec<flickr::account::AccountPhoto>>>,
}

static ACCOUNT: Mutex<Option<AccountRead>> = Mutex::new(None);

fn with_account<T>(f: impl FnOnce(&mut AccountRead) -> T) -> CmdResult<T> {
    let mut g = ACCOUNT.lock().map_err(|_| "Flickr state poisoned")?;
    Ok(f(g.get_or_insert_with(AccountRead::default)))
}

/// Forget what was read (signed out, or another account).
fn forget_account() {
    if let Ok(mut g) = ACCOUNT.lock() {
        *g = None;
    }
}

fn account_dto() -> CmdResult<FlickrAccountDto> {
    let acc = account();
    with_account(|a| {
        // Read for another account: not shown.
        if a.nsid.is_some() && a.nsid.as_deref() != acc.as_ref().map(|x| x.nsid.as_str()) {
            *a = AccountRead::default();
        }
        let years = a
            .photos
            .as_deref()
            .map(|p| flickr::account::tree(p, &chrono::Local))
            .unwrap_or_default()
            .into_iter()
            .map(|y| FlickrYearDto {
                year: y.year,
                count: y.count,
                months: y
                    .months
                    .into_iter()
                    .map(|m| FlickrMonthDto {
                        month: m.month,
                        count: m.count,
                        days: m
                            .days
                            .into_iter()
                            .map(|d| FlickrDayDto {
                                date: d.date,
                                count: d.count,
                            })
                            .collect(),
                    })
                    .collect(),
            })
            .collect();
        FlickrAccountDto {
            signed_in: acc.is_some(),
            username: acc.as_ref().map(|x| x.username.clone()),
            reading: a.reading,
            read: a.read,
            total: a.total,
            error: a.error.clone(),
            read_at: a.read_ms.and_then(|ms| {
                chrono::DateTime::from_timestamp_millis(ms)
                    .map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string())
            }),
            years,
            photos: a.photos.as_ref().map_or(0, |p| p.len() as u64),
        }
    })
}

/// Read the account from Flickr in the background (`again`: even when
/// read already this session). Returns where it stands.
#[tauri::command(async)]
pub fn flickr_account_read(again: bool) -> CmdResult<FlickrAccountDto> {
    let app = app_keys().ok_or("Add your Flickr API key and secret in Settings → Flickr first.")?;
    let acc = account().ok_or("Sign in to Flickr in Settings → Flickr first.")?;
    let start = with_account(|a| {
        let same = a.nsid.as_deref() == Some(acc.nsid.as_str());
        let have = same && a.photos.is_some();
        if a.reading || (have && !again) {
            return false;
        }
        a.reading = true;
        a.read = 0;
        a.total = 0;
        a.error = None;
        if !same {
            a.photos = None;
            a.read_ms = None;
        }
        a.nsid = Some(acc.nsid.clone());
        true
    })?;
    if start {
        let spawned = std::thread::Builder::new()
            .name("flickr-account".into())
            .spawn(move || {
                let cancel = std::sync::atomic::AtomicBool::new(false);
                let result = flickr::account::list(
                    &client(),
                    &app,
                    &acc,
                    &mut |read, total| {
                        let _ = with_account(|a| {
                            a.read = read;
                            a.total = total;
                        });
                    },
                    &cancel,
                );
                let _ = with_account(|a| {
                    a.reading = false;
                    match result {
                        Ok(p) => {
                            a.read = p.len() as u64;
                            a.photos = Some(Arc::new(p));
                            a.read_ms = Some(keepsake_core::jobs::now_ms());
                        }
                        Err(e) => {
                            tracing::warn!("reading the Flickr account: {e}");
                            a.error = Some(e.to_string());
                        }
                    }
                });
            });
        if let Err(e) = spawned {
            with_account(|a| {
                a.reading = false;
                a.error = Some(e.to_string());
            })?;
        }
    }
    account_dto()
}

/// Where reading the account stands, and the tree once read.
#[tauri::command(async)]
pub fn flickr_account() -> CmdResult<FlickrAccountDto> {
    account_dto()
}

/// The photos uploaded to Flickr on `date` (`2024-06-15`, this
/// computer's time zone), newest first; those uploaded with Keepsake
/// marked.
#[tauri::command(async)]
pub fn flickr_account_day(
    state: State<'_, AppState>,
    date: String,
) -> CmdResult<Vec<FlickrAccountPhotoDto>> {
    let photos =
        with_account(|a| a.photos.clone())?.ok_or("Read the account from Flickr first.")?;
    let ours: std::collections::HashSet<String> = match state.try_open() {
        Some(open) => {
            let cat = open.cat()?;
            cat.read(|tx| tx.flickr().all_uploads())
                .map_err(err)?
                .into_iter()
                .map(|u| u.photo_id)
                .collect()
        }
        None => Default::default(),
    };
    Ok(
        flickr::account::on_day(&photos, date.trim(), &chrono::Local)
            .into_iter()
            .map(|p| FlickrAccountPhotoDto {
                id: p.id.clone(),
                title: p.title.clone(),
                thumb: p.thumb.clone(),
                url: p.url.clone(),
                privacy: p.privacy.clone(),
                uploaded: chrono::DateTime::from_timestamp(p.uploaded_s, 0)
                    .map(|t| {
                        t.with_timezone(&chrono::Local)
                            .format("%Y-%m-%d %H:%M")
                            .to_string()
                    })
                    .unwrap_or_default(),
                taken: p.taken.clone(),
                keepsake: ours.contains(&p.id),
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_checked_before_they_are_saved() {
        assert!(looks_like("0123456789abcdef0123456789abcdef", 16));
        assert!(looks_like("0123456789abcdef", 8));
        assert!(!looks_like("short", 8));
        assert!(!looks_like("has space in it 123456", 8));
        assert!(!looks_like("sk-ant-0123456789abcdef", 16));
    }
}
