//! Uploaded photos on Flickr's map (ADR-110).
//!
//! `flickr.photos.geo.setLocation` gives a photo already on the account its
//! coordinates, with the permission uploads have. They are where the photo
//! was taken as it may be told ([`crate::geotag::told`]), looked up when they
//! are sent: a photo of a private place has none, so it never goes there.
//! Who sees them is the user's own setting on Flickr ([`SETTING_URL`]);
//! Flickr takes no location until it is made.
//!
//! What was asked for is kept in `recipes/flickr-map.json`, so a photo whose
//! location could not be sent is not uploaded again for it.

use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use super::groups::{asker, read_json, Go};
use super::{FlickrError, Uploader};
use crate::catalog::{AssetId, Catalog, FlickrUpload};
use crate::library::{write_json_atomic, Library, LibraryError};

/// Where the user says who sees the locations of their photos.
pub const SETTING_URL: &str = "https://www.flickr.com/account/geo/privacy/";

/// How putting a photo on the map stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// For its upload, or for Flickr to be reached.
    Waiting,
    Shown,
    Refused,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pin {
    /// The account it is on.
    nsid: String,
    /// Its Flickr id, once uploaded.
    photo: Option<String>,
    pub standing: Standing,
    /// Why it was refused, or not done yet.
    pub why: Option<String>,
    /// Refused until the user makes the setting at [`SETTING_URL`].
    #[serde(default)]
    pub setting: bool,
    /// Where Flickr has it.
    #[serde(default)]
    at: Option<(f64, f64)>,
}

impl Pin {
    fn waiting(nsid: &str, photo: Option<String>) -> Self {
        Self {
            nsid: nsid.to_owned(),
            photo,
            standing: Standing::Waiting,
            why: None,
            setting: false,
            at: None,
        }
    }
}

/// `flickr-map.json`: by asset.
type Pins = BTreeMap<String, Pin>;

/// Held while the file is read, changed and written.
static FILE: Mutex<()> = Mutex::new(());
/// Something was asked for that the upload worker does not know of.
static ASKED: AtomicBool = AtomicBool::new(false);

fn path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("flickr-map.json")
}

/// Change the file, when `f` says it did.
fn pins<T>(lib: &Library, f: impl FnOnce(&mut Pins) -> (bool, T)) -> Result<T, LibraryError> {
    let _one = FILE.lock().unwrap_or_else(|p| p.into_inner());
    let mut all: Pins = read_json(&path(lib))?;
    let (changed, out) = f(&mut all);
    if changed {
        write_json_atomic(&path(lib), &all)?;
    }
    Ok(out)
}

/// As Flickr keeps them: six decimals.
fn rounded((lat, lon): (f64, f64)) -> (f64, f64) {
    let r = |v: f64| (v * 1e6).round() / 1e6;
    (r(lat), r(lon))
}

/// Where a photo goes on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Spot {
    At(f64, f64),
    /// At a private place.
    Private,
    /// Its place has no coordinates, or it has no place.
    Unknown,
}

impl Spot {
    pub fn of(told: &crate::geotag::Told) -> Self {
        match told.at {
            _ if told.private => Self::Private,
            Some(at) => {
                let (lat, lon) = rounded(at);
                Self::At(lat, lon)
            }
            None => Self::Unknown,
        }
    }
}

fn spot(lib: &Library, cat: &Catalog, asset: AssetId) -> Result<Spot, LibraryError> {
    let keywords = cat.read(|tx| tx.tags().for_asset(asset))?;
    Ok(Spot::of(&crate::geotag::told(lib, cat, asset, &keywords)?))
}

/// These photos are about to be uploaded: to go on the map, or not. Those
/// with nowhere to go are left out.
pub fn want(
    lib: &Library,
    cat: &Catalog,
    nsid: &str,
    ids: &[AssetId],
    on: bool,
) -> Result<(), LibraryError> {
    let mut to = Vec::new();
    for id in ids {
        to.push((*id, on && matches!(spot(lib, cat, *id)?, Spot::At(..))));
    }
    pins(lib, |all| {
        let before = all.clone();
        for (id, on) in to {
            if on {
                all.insert(id.to_string(), Pin::waiting(nsid, None));
            } else {
                all.remove(&id.to_string());
            }
        }
        (*all != before, ())
    })
}

/// How these photos stand.
pub fn wanted(lib: &Library, ids: &[AssetId]) -> Result<HashMap<AssetId, Pin>, LibraryError> {
    pins(lib, |all| {
        let of = |id: &AssetId| all.get(&id.to_string()).map(|p| (*id, p.clone()));
        (false, ids.iter().filter_map(of).collect())
    })
}

/// `asset` is on Flickr as `photo`: it can go on the map.
pub fn uploaded(lib: &Library, asset: AssetId, photo: &str) -> Result<(), LibraryError> {
    pins(lib, |all| match all.get_mut(&asset.to_string()) {
        Some(p) => {
            p.photo = Some(photo.to_owned());
            (true, ())
        }
        None => (false, ()),
    })
}

/// Stop: these photos (`None`: all) are put on the map no more.
pub fn stop(lib: &Library, ids: Option<&[AssetId]>) -> Result<(), LibraryError> {
    let ids: Option<Vec<String>> = ids.map(|v| v.iter().map(AssetId::to_string).collect());
    pins(lib, |all| {
        let mut changed = false;
        for (id, p) in all.iter_mut() {
            if p.standing == Standing::Waiting && ids.as_ref().is_none_or(|v| v.contains(id)) {
                (p.standing, p.why) = (Standing::Refused, Some("Stopped".into()));
                changed = true;
            }
        }
        (changed, ())
    })
}

/// The photos uploaded with Keepsake, and the map.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Uploaded {
    /// Not there, or somewhere else than their place is now, by their
    /// Flickr id.
    pub ready: Vec<(AssetId, String)>,
    pub shown: u64,
    pub waiting: u64,
    pub private: u64,
    pub unknown: u64,
    /// Why the last try did not work, of any.
    pub why: Option<String>,
    pub setting: bool,
}

/// The newest upload of each photo to the account `nsid`, and the map.
pub fn of_uploads(lib: &Library, cat: &Catalog, nsid: &str) -> Result<Uploaded, FlickrError> {
    let mut newest: BTreeMap<String, FlickrUpload> = BTreeMap::new();
    // Newest first.
    for u in cat.read(|tx| tx.flickr().all_uploads())? {
        if u.user_nsid == nsid {
            newest.entry(u.asset_id.to_string()).or_insert(u);
        }
    }
    let known = pins(lib, |all| (false, all.clone()))?;
    let mut out = Uploaded::default();
    for (id, u) in newest {
        let pin = known
            .get(&id)
            .filter(|p| p.photo.as_ref() == Some(&u.photo_id));
        if pin.is_some_and(|p| p.standing == Standing::Waiting) {
            out.waiting += 1;
            continue;
        }
        match spot(lib, cat, u.asset_id)? {
            Spot::Private => out.private += 1,
            Spot::Unknown => out.unknown += 1,
            Spot::At(lat, lon) => {
                let there = pin.and_then(|p| p.at) == Some((lat, lon));
                if there {
                    out.shown += 1;
                    continue;
                }
                if let Some(p) = pin.filter(|p| p.standing == Standing::Refused) {
                    out.why = p.why.clone().or(out.why);
                    out.setting |= p.setting;
                }
                out.ready.push((u.asset_id, u.photo_id));
            }
        }
    }
    Ok(out)
}

/// Put every uploaded photo that is [`Uploaded::ready`] on the map, in the
/// background. Returns how many.
pub fn add_uploads(lib: &Library, cat: &Catalog, nsid: &str) -> Result<u64, FlickrError> {
    let ready = of_uploads(lib, cat, nsid)?.ready;
    let n = ready.len() as u64;
    pins(lib, |all| {
        for (id, photo) in ready {
            let old = all.get(&id.to_string());
            let at = old
                .filter(|p| p.photo.as_ref() == Some(&photo))
                .and_then(|p| p.at);
            let pin = Pin {
                at,
                ..Pin::waiting(nsid, Some(photo))
            };
            all.insert(id.to_string(), pin);
        }
        (n > 0, ())
    })?;
    ASKED.store(true, Ordering::SeqCst);
    Ok(n)
}

/// Whether [`add_uploads`] was used since this was last asked.
pub(crate) fn asked() -> bool {
    ASKED.swap(false, Ordering::SeqCst)
}

/// Whether Flickr says that the user has not said who sees locations.
fn no_setting(code: i64, msg: &str) -> bool {
    code == 7 || msg.to_lowercase().contains("default viewing settings")
}

/// Send the location of every uploaded photo that waits for it, one at a
/// time. Returns whether nothing is left to do. When Flickr cannot be
/// reached, or the sign-in is gone, the rest go on waiting, with why.
pub fn settle(
    lib: &Library,
    cat: &Catalog,
    up: &Uploader,
    go: &Go<'_>,
) -> Result<bool, FlickrError> {
    let next = |all: &mut Pins| {
        let found = all.iter().find_map(|(asset, p)| {
            let photo = p.photo.clone()?;
            (p.standing == Standing::Waiting).then(|| (asset.clone(), p.nsid.clone(), photo))
        });
        (false, found)
    };
    let Some(mut todo) = pins(lib, next)? else {
        return Ok(true);
    };
    let app = (up.app)().ok_or(FlickrError::NoApp)?;
    let account = (up.account)().ok_or(FlickrError::NotSignedIn)?;
    let mut ask = asker(&up.client, &app, &account, go);
    let mut unset = false;
    const SETTING: &str =
        "Flickr first asks you to choose who can see where your photos were taken";
    loop {
        let (asset, nsid, photo) = &todo;
        let mut done = Pin::waiting(nsid, Some(photo.clone()));
        let refuse = |done: &mut Pin, why: &str| {
            (done.standing, done.why) = (Standing::Refused, Some(why.to_owned()));
        };
        // As it may be told now: the place can have become private since.
        let at = match asset.parse::<AssetId>() {
            Ok(id) => spot(lib, cat, id).ok(),
            Err(_) => None,
        };
        let mut failed = None;
        if *nsid != account.nsid {
            refuse(&mut done, "another account is signed in now");
        } else if unset {
            refuse(&mut done, SETTING);
            done.setting = true;
        } else if let Some(Spot::At(lat, lon)) = at {
            if !ask.wait() {
                return Ok(false);
            }
            let (la, lo) = (format!("{lat:.6}"), format!("{lon:.6}"));
            let args = [
                ("photo_id", photo.as_str()),
                ("lat", la.as_str()),
                ("lon", lo.as_str()),
                ("accuracy", "16"),
            ];
            let said = up
                .client
                .post(&app, &account, "flickr.photos.geo.setLocation", &args);
            ask.asked();
            match said {
                Ok(Ok(_)) => (done.standing, done.at) = (Standing::Shown, Some((lat, lon))),
                Ok(Err((code, msg))) if no_setting(code, &msg) => {
                    refuse(&mut done, SETTING);
                    done.setting = true;
                    unset = true;
                }
                Ok(Err((1, _))) => refuse(&mut done, "Flickr does not have this photo any more"),
                Ok(Err((code, msg))) => {
                    refuse(&mut done, &format!("Flickr said: {msg} (error {code})"));
                }
                Err(e) => {
                    done.why = Some(e.to_string());
                    failed = Some(e);
                }
            }
        } else if at == Some(Spot::Private) {
            refuse(&mut done, "its place is private");
        } else {
            refuse(&mut done, "its place has no coordinates");
        }
        pins(lib, |all| {
            let p = all
                .get_mut(asset)
                .filter(|p| p.photo.as_ref() == Some(photo) && p.standing == Standing::Waiting);
            let changed = p.is_some();
            if let Some(p) = p {
                // Where Flickr has it is still true when a move failed.
                done.at = done.at.or(p.at);
                *p = done;
            }
            (changed, ())
        })?;
        if let Some(e) = failed {
            return Err(e);
        }
        match pins(lib, next)? {
            Some(t) => todo = t,
            None => return Ok(true),
        }
    }
}
