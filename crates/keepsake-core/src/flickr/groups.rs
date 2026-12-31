//! The user's Flickr groups (ADR-105): the list of them, and which groups a
//! photo about to be uploaded fits.
//!
//! - [`read`] (Report → Flickr → Groups) asks for the groups the user runs or
//!   is a member of (`flickr.people.getGroups`), then for each its limits
//!   (`flickr.groups.getInfo`), the tags of its latest 500 photos and the
//!   user's own photos in it (`flickr.groups.pools.getPhotos`). Of other
//!   people's photos only how often each tag occurs is kept: no photo, no
//!   name.
//! - [`suggest`] compares the title and tags of photos in the Upload to
//!   Flickr window with them. Nothing is sent for it.
//! - The groups the user ticked wait ([`want`]) until the photo is uploaded;
//!   the upload worker then puts it in them ([`settle`],
//!   `flickr.groups.pools.add`), one at a time.
//!
//! Kept in the library: `recipes/flickr-groups.json` (what was read) and
//! `recipes/flickr-group-adds.json` (what was ticked, and how it went).
//!
//! **How a photo fits.** `p` is how much of a group's photos have a tag. The
//! user's own photos there are the examples: they count more the more there
//! are, up to half. A tag weighs `p × (0.3 + ln(p ÷ how common it is in the
//! user's other groups, or on their photos outside it))`: a group is told by
//! what sets it apart, and a tag all groups or photos share counts little. A photo's fit is the sum over its tags,
//! divided by what a photo of the group is expected to have: 1 is as much
//! like the group as its own photos. How the examples score says how much is
//! enough to suggest another.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::account::num;
use super::client::{Account, App, Flickr};
use super::{FlickrError, Uploader};
use crate::catalog::AssetId;
use crate::library::{write_json_atomic, Library, LibraryError};

/// Between two questions: Flickr asks for less than 3,600 an hour.
pub const EVERY: Duration = Duration::from_millis(400);
/// After this many in one go, slower than that rate for good.
const MANY: u32 = 2500;
const THEN: Duration = Duration::from_millis(1100);

/// Photos of a group whose tags are counted, and per request (Flickr's most).
const SAMPLE: usize = 500;
/// Tags kept of a group, those on at least [`SEEN`] of its photos.
const KEPT_TAGS: usize = 300;
const SEEN: u32 = 2;
/// Most pages of the user's own photos in one group.
const MAX_PAGES: i64 = 200;

/// How many photos a group takes from one member.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limit {
    pub count: i64,
    /// As Flickr says it: `day`, `week`, `month`, …
    pub mode: String,
    pub remaining: Option<i64>,
}

/// One of the user's groups.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub id: String,
    pub name: String,
    /// The user is an administrator of it.
    pub mine: bool,
    pub invite_only: bool,
    pub members: u64,
    /// Photos in it, everyone's.
    pub photos: u64,
    /// An administrator looks at each photo first.
    pub moderated: bool,
    pub limit: Option<Limit>,
    pub photos_ok: bool,
    /// The user's photos in it, by Flickr id.
    pub own: BTreeSet<String>,
    /// On how many of the `sampled` latest photos each tag is.
    pub tags: BTreeMap<String, u32>,
    pub sampled: u32,
    /// When all this was read (Unix ms); `None`: only its name so far.
    pub read_ms: Option<i64>,
    /// Why it could not be.
    pub problem: Option<String>,
}

impl Group {
    /// Its page on Flickr.
    pub fn url(&self) -> String {
        format!(
            "https://www.flickr.com/groups/{}/",
            super::oauth::encode(&self.id)
        )
    }

    /// How many more it takes from the user now; `None`: Flickr sets none.
    pub fn room(&self) -> Option<i64> {
        if !self.photos_ok {
            return Some(0);
        }
        let l = self.limit.as_ref()?;
        match l.mode.as_str() {
            "none" => None,
            "disabled" => Some(0),
            _ => l.remaining,
        }
    }
}

/// `flickr-groups.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Kept {
    /// Whose groups.
    pub nsid: String,
    pub groups: Vec<Group>,
    /// The user's photos in them, by Flickr id: what belongs there.
    pub examples: BTreeMap<String, Example>,
}

/// A photo as the groups are compared with it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Example {
    pub title: String,
    /// As typed or as Flickr has them: compared by letters and digits.
    pub tags: Vec<String>,
}

/// Held while one of the files is read, changed and written: the reading,
/// the upload worker and the window all do.
static FILE: Mutex<()> = Mutex::new(());

fn path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("flickr-groups.json")
}

/// What is kept of the account `nsid`; nothing when it is another's.
pub fn load(lib: &Library, nsid: &str) -> Result<Kept, LibraryError> {
    let kept: Kept = read_json(&path(lib))?;
    Ok(if kept.nsid == nsid {
        kept
    } else {
        Kept {
            nsid: nsid.to_owned(),
            ..Kept::default()
        }
    })
}

pub(super) fn read_json<T: Default + serde::de::DeserializeOwned>(
    path: &std::path::Path,
) -> Result<T, LibraryError> {
    match std::fs::read(path) {
        Ok(b) => Ok(serde_json::from_slice(&b)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.into()),
    }
}

pub fn save(lib: &Library, kept: &Kept) -> Result<(), LibraryError> {
    let _one = FILE.lock().unwrap_or_else(|p| p.into_inner());
    write_json_atomic(&path(lib), kept)
}

/// Letters and digits in lower case, as Flickr compares tags:
/// `Air Canada` → `aircanada`.
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Runs of one to four words, each as a tag would have it.
fn runs(text: &str) -> BTreeSet<String> {
    let words: Vec<String> = text
        .split(|c: char| c.is_whitespace() || ",.;:/|()[]!&+*\"".contains(c))
        .map(norm)
        .filter(|w| !w.is_empty())
        .collect();
    let mut out = BTreeSet::new();
    for n in 1..=4 {
        for w in words.windows(n) {
            let s = w.concat();
            if s.chars().count() >= 3 && !DULL.contains(&s.as_str()) {
                out.insert(s);
            }
        }
    }
    out
}

/// Words of group names and titles that say nothing of a picture.
const DULL: [&str; 24] = [
    "the",
    "and",
    "for",
    "you",
    "your",
    "our",
    "all",
    "any",
    "only",
    "from",
    "with",
    "best",
    "new",
    "group",
    "groups",
    "flickr",
    "pool",
    "photo",
    "photos",
    "photography",
    "picture",
    "pictures",
    "images",
    "official",
];

fn flag(v: &Value) -> bool {
    num(v).unwrap_or(0) != 0
}

fn count(v: &Value) -> u64 {
    num(v).and_then(|n| u64::try_from(n).ok()).unwrap_or(0)
}

/// `{"_content": x}`, or `x`.
fn content(v: &Value) -> &Value {
    v.get("_content").unwrap_or(v)
}

/// Asks Flickr one thing at a time.
pub(super) struct Asker<'a> {
    client: &'a Flickr,
    app: &'a App,
    account: &'a Account,
    every: Duration,
    next: Option<Instant>,
    asked: u32,
    stop: &'a AtomicBool,
}

impl Asker<'_> {
    /// Until the next question may be asked; `false` when stopped.
    pub(super) fn wait(&mut self) -> bool {
        while let Some(left) = self
            .next
            .and_then(|t| t.checked_duration_since(Instant::now()))
            .filter(|d| !d.is_zero())
        {
            if self.stop.load(Ordering::Relaxed) {
                return false;
            }
            std::thread::sleep(left.min(Duration::from_millis(100)));
        }
        !self.stop.load(Ordering::Relaxed)
    }

    pub(super) fn asked(&mut self) {
        self.asked += 1;
        let gap = if self.asked > MANY && !self.every.is_zero() {
            THEN
        } else {
            self.every
        };
        self.next = Instant::now().checked_add(gap);
    }

    /// `None`: stopped before asking.
    fn get(&mut self, method: &str, args: &[(&str, &str)]) -> Result<Option<Value>, FlickrError> {
        if !self.wait() {
            return Ok(None);
        }
        let r = self.client.rest(self.app, self.account, method, args);
        self.asked();
        r.map(Some)
    }
}

/// How often the questions go out, and the Stop button.
pub struct Go<'a> {
    pub every: Duration,
    pub stop: &'a AtomicBool,
}

pub(super) fn asker<'a>(
    client: &'a Flickr,
    app: &'a App,
    account: &'a Account,
    go: &Go<'a>,
) -> Asker<'a> {
    Asker {
        client,
        app,
        account,
        every: go.every,
        next: None,
        asked: 0,
        stop: go.stop,
    }
}

/// Read the groups into `kept`: all of them when `again`, else those not
/// read yet. `each` gets how many are done and `kept` after every group, to
/// save it. Returns whether it was stopped. A group Flickr refuses to tell
/// about says why; any other failure ends the reading, and what was read
/// stays.
pub fn read(
    client: &Flickr,
    app: &App,
    account: &Account,
    kept: &mut Kept,
    again: bool,
    go: &Go<'_>,
    each: &mut dyn FnMut(usize, &Kept),
) -> Result<bool, FlickrError> {
    let mut ask = asker(client, app, account, go);
    let Some(v) = ask.get("flickr.people.getGroups", &[("user_id", &account.nsid)])? else {
        return Ok(true);
    };
    let mut before: HashMap<String, Group> = std::mem::take(&mut kept.groups)
        .into_iter()
        .map(|g| (g.id.clone(), g))
        .collect();
    let mut seen = HashSet::new();
    for g in v["groups"]["group"].as_array().into_iter().flatten() {
        let Some(id) = g["nsid"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        if !seen.insert(id.to_owned()) {
            continue;
        }
        kept.groups.push(Group {
            id: id.to_owned(),
            name: content(&g["name"]).as_str().unwrap_or(id).to_owned(),
            mine: flag(&g["admin"]) || flag(&g["is_admin"]),
            invite_only: flag(&g["invitation_only"]),
            members: count(&g["members"]),
            photos: count(&g["pool_count"]),
            ..before.remove(id).unwrap_or_else(|| Group {
                photos_ok: true,
                ..Group::default()
            })
        });
    }
    kept.groups
        .sort_by_key(|g| (!g.mine, g.name.to_lowercase(), g.id.clone()));
    let todo: Vec<usize> = (0..kept.groups.len())
        .filter(|&i| again || kept.groups[i].read_ms.is_none())
        .collect();
    if again {
        kept.examples.clear();
    }
    // Those of groups left since are no examples any more.
    let own: HashSet<&String> = kept.groups.iter().flat_map(|g| &g.own).collect();
    kept.examples.retain(|id, _| own.contains(id));
    let mut done = kept.groups.len() - todo.len();
    each(done, kept);
    for i in todo {
        let mut g = kept.groups[i].clone();
        match read_one(&mut ask, &mut g, &mut kept.examples) {
            Ok(true) => {
                g.read_ms = Some(crate::jobs::now_ms());
                g.problem = None;
            }
            Ok(false) => return Ok(true),
            Err(FlickrError::Refused(why)) => g.problem = Some(why),
            Err(e) => return Err(e),
        }
        kept.groups[i] = g;
        done += 1;
        each(done, kept);
    }
    Ok(false)
}

/// One group's limits, tags and the user's photos; `false`: stopped.
fn read_one(
    ask: &mut Asker<'_>,
    g: &mut Group,
    examples: &mut BTreeMap<String, Example>,
) -> Result<bool, FlickrError> {
    let Some(v) = ask.get("flickr.groups.getInfo", &[("group_id", &g.id)])? else {
        return Ok(false);
    };
    let i = &v["group"];
    g.moderated = flag(&i["ispoolmoderated"]);
    let t = &i["throttle"];
    g.limit = t["mode"].as_str().map(|mode| Limit {
        count: num(&t["count"]).unwrap_or(0),
        mode: mode.to_owned(),
        remaining: num(&t["remaining"]),
    });
    g.photos_ok = num(&i["restrictions"]["photos_ok"]) != Some(0);
    let per = SAMPLE.to_string();
    let args = [
        ("group_id", g.id.as_str()),
        ("extras", "tags"),
        ("per_page", per.as_str()),
    ];
    let Some(v) = ask.get("flickr.groups.pools.getPhotos", &args)? else {
        return Ok(false);
    };
    let mut tags: HashMap<String, u32> = HashMap::new();
    let mut sampled = 0;
    for p in v["photos"]["photo"].as_array().into_iter().flatten() {
        // The user's own are counted apart.
        if p["owner"].as_str() == Some(&ask.account.nsid) {
            continue;
        }
        sampled += 1;
        let mine: HashSet<String> = split(&p["tags"]).into_iter().collect();
        for t in mine {
            *tags.entry(t).or_default() += 1;
        }
    }
    let mut most: Vec<(String, u32)> = tags.into_iter().filter(|(_, n)| *n >= SEEN).collect();
    most.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    most.truncate(KEPT_TAGS);
    let mut own = BTreeSet::new();
    let mut page = 1;
    loop {
        let n = page.to_string();
        let args = [
            ("group_id", g.id.as_str()),
            ("user_id", ask.account.nsid.as_str()),
            ("extras", "tags"),
            ("per_page", per.as_str()),
            ("page", n.as_str()),
        ];
        let Some(v) = ask.get("flickr.groups.pools.getPhotos", &args)? else {
            return Ok(false);
        };
        let list = v["photos"]["photo"].as_array().cloned().unwrap_or_default();
        for p in &list {
            let Some(id) = p["id"].as_str() else { continue };
            own.insert(id.to_owned());
            let example = Example {
                title: content(&p["title"]).as_str().unwrap_or("").to_owned(),
                tags: split(&p["tags"]),
            };
            examples.insert(id.to_owned(), example);
        }
        let pages = num(&v["photos"]["pages"]).unwrap_or(0).min(MAX_PAGES);
        if list.is_empty() || page >= pages {
            break;
        }
        page += 1;
    }
    (g.tags, g.sampled, g.own) = (most.into_iter().collect(), sampled, own);
    Ok(true)
}

/// Flickr's list of a photo's tags: separated by spaces.
fn split(v: &Value) -> Vec<String> {
    v.as_str()
        .unwrap_or("")
        .split_whitespace()
        // Machine tags (`aircraft:registration=cfejc`) are no words.
        .filter(|t| !t.contains('='))
        .map(norm)
        .filter(|t| !t.is_empty())
        .collect()
}

/// A group a photo fits, how well and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    /// Its place in [`Kept::groups`].
    pub group: usize,
    /// 1: as much as the group's own photos.
    pub fit: f32,
    /// How much of what sets the group apart it has: a group of 747s
    /// before one of all planes.
    pub score: f32,
    /// The tags that say so, the strongest first.
    pub why: Vec<String>,
}

/// Least fit of a suggestion when the user has few photos in a group, and
/// how far their own photos there can move it.
const ENOUGH: f32 = 0.5;
const ENOUGH_FROM: f32 = 0.35;
const ENOUGH_TO: f32 = 0.8;
/// So many of the user's photos say how much is enough.
const OWN_ENOUGH: usize = 10;
/// Most groups suggested for a photo.
const MOST: usize = 10;
/// Tags on every photo of a program, not of a picture.
const PROGRAMS: [&str; 1] = ["processedbykeepsake"];

/// Whether the tag `t` of a photo also says the shorter `prefix`:
/// `boeing747400` is a `boeing747`.
fn says(t: &str, prefix: &str) -> bool {
    prefix.len() >= 5
        && t.starts_with(prefix)
        && prefix.bytes().any(|b| b.is_ascii_digit())
        && prefix.bytes().any(|b| b.is_ascii_alphabetic())
}

/// For each of `photos`, the groups it fits, best first: those that take
/// photos.
pub fn suggest(kept: &Kept, photos: &[Example]) -> Vec<Vec<Fit>> {
    let names: Vec<BTreeSet<String>> = kept.groups.iter().map(|g| runs(&g.name)).collect();
    // Every word of a group: other words of a title say nothing.
    let known: HashSet<&str> = kept
        .groups
        .iter()
        .flat_map(|g| g.tags.keys())
        .chain(names.iter().flatten())
        .chain(kept.examples.values().flat_map(|e| &e.tags))
        .map(String::as_str)
        .collect();
    let mut ids: HashMap<String, usize> = HashMap::new();
    // The examples first, then the photos asked about.
    let of: Vec<Vec<usize>> = kept
        .examples
        .values()
        .chain(photos)
        .map(|p| {
            let mut mine = runs(&p.title);
            mine.retain(|t| known.contains(t.as_str()));
            mine.extend(p.tags.iter().filter(|t| !t.contains('=')).map(|t| norm(t)));
            mine.into_iter()
                .filter(|t| !t.is_empty() && !PROGRAMS.contains(&t.as_str()))
                .map(|t| {
                    let n = ids.len();
                    *ids.entry(t).or_insert(n)
                })
                .collect()
        })
        .collect();
    let mut words = vec![String::new(); ids.len()];
    for (t, i) in &ids {
        words[*i].clone_from(t);
    }
    let place: HashMap<&str, usize> = kept
        .examples
        .keys()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i))
        .collect();
    let own = |g: &Group| -> Vec<usize> {
        g.own
            .iter()
            .filter_map(|id| place.get(id.as_str()).copied())
            .collect()
    };
    // How much of each group has each of its tags.
    let share: Vec<HashMap<String, f32>> = kept
        .groups
        .iter()
        .zip(&names)
        .map(|(g, name)| {
            let own = own(g);
            let mut mine: HashMap<usize, f32> = HashMap::new();
            for t in own.iter().flat_map(|&i| &of[i]) {
                *mine.entry(*t).or_default() += 1.0;
            }
            let n = own.len() as f32;
            let part = if g.sampled == 0 {
                1.0
            } else {
                0.5 * n / (n + OWN_ENOUGH as f32)
            };
            let mut p: HashMap<String, f32> = g
                .tags
                .iter()
                .map(|(t, c)| {
                    let p = (1.0 - part) * *c as f32 / g.sampled.max(1) as f32;
                    (t.clone(), p)
                })
                .collect();
            for (t, c) in mine {
                *p.entry(words[t].clone()).or_default() += part * c / n.max(1.0);
            }
            // Its name says what it is about, when the user has such a tag.
            for t in name.iter().filter(|t| ids.contains_key(*t)) {
                let p = p.entry(t.clone()).or_default();
                *p = p.max(0.5);
            }
            p
        })
        .collect();
    let mut sum: HashMap<&str, f32> = HashMap::new();
    for (t, p) in share.iter().flatten() {
        *sum.entry(t).or_default() += p;
    }
    let others = (share.len().max(2) - 1) as f32;
    // On how many of the examples each word is.
    let mut every = vec![0.0f32; words.len()];
    for t in of[..kept.examples.len()].iter().flatten() {
        every[*t] += 1.0;
    }
    let mut out: Vec<Vec<Fit>> = vec![Vec::new(); photos.len()];
    for (at, (g, share)) in kept.groups.iter().zip(&share).enumerate() {
        if !g.photos_ok {
            continue;
        }
        // The user's photos that are not in it: a tag on all of those (the
        // camera's, say) does not tell the group either.
        let own = own(g);
        let mut elsewhere = every.clone();
        for t in own.iter().flat_map(|&i| &of[i]) {
            elsewhere[*t] -= 1.0;
        }
        let rest = (kept.examples.len() - own.len()) as f32 + OWN_ENOUGH as f32;
        // What each tag of the group, then of the photos, weighs.
        let weight: HashMap<&str, f32> = share
            .iter()
            .map(|(t, p)| {
                let groups = (sum.get(t.as_str()).copied().unwrap_or(0.0) - p).max(0.0) / others;
                let photos = ids.get(t).map_or(0.0, |&i| elsewhere[i] / rest);
                let common = groups.max(photos) + 0.02;
                (t.as_str(), p * (0.3 + (p / common).ln().max(0.0)))
            })
            .collect();
        let mut by_word = vec![0.0f32; words.len()];
        let mut heard: HashSet<&str> = HashSet::new();
        for (w, t) in by_word.iter_mut().zip(&words) {
            let found = weight.get_key_value(t.as_str()).or_else(|| {
                t.char_indices()
                    .rev()
                    .map(|(i, _)| &t[..i])
                    .take_while(|p| p.len() >= 5)
                    .filter(|p| says(t, p))
                    .find_map(|p| weight.get_key_value(p))
            });
            if let Some((t, v)) = found {
                *w = *v;
                heard.insert(t);
            }
        }
        // What a photo of the group is expected to have, of the tags the
        // user uses; not much less than of all.
        let expected = |mine: bool| -> f32 {
            weight
                .iter()
                .filter(|(t, _)| !mine || heard.contains(*t))
                .map(|(t, w)| share.get(*t).copied().unwrap_or(0.0) * w)
                .sum()
        };
        let expected = expected(true).max(0.35 * expected(false));
        if expected < 1e-3 {
            continue;
        }
        let fit = |i: usize| of[i].iter().map(|&t| by_word[t]).sum::<f32>() / expected;
        let mut own: Vec<f32> = own.into_iter().map(fit).collect();
        let enough = if own.len() >= OWN_ENOUGH {
            own.sort_by(f32::total_cmp);
            own[own.len() / 5].clamp(ENOUGH_FROM, ENOUGH_TO)
        } else {
            ENOUGH
        };
        for (i, out) in out.iter_mut().enumerate() {
            let i = kept.examples.len() + i;
            let fit = fit(i);
            if fit < enough {
                continue;
            }
            let mut why: Vec<usize> = of[i]
                .iter()
                .copied()
                .filter(|&t| by_word[t] > 0.0)
                .collect();
            why.sort_by(|a, b| by_word[*b].total_cmp(&by_word[*a]));
            out.push(Fit {
                group: at,
                fit,
                score: fit * expected,
                why: why.into_iter().take(4).map(|t| words[t].clone()).collect(),
            });
        }
    }
    for fits in &mut out {
        fits.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.group.cmp(&b.group)));
        fits.truncate(MOST);
    }
    out
}

/// How putting a photo in a group stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    /// For its upload, or for Flickr to be reached.
    Waiting,
    Added,
    /// An administrator of the group looks at it first.
    WithAdmin,
    Refused,
}

/// A group the user ticked for a photo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wanted {
    pub id: String,
    pub name: String,
    pub standing: Standing,
    /// Why it was refused, or not done yet.
    pub why: Option<String>,
}

/// The groups of one photo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Want {
    /// The account it is uploaded to.
    nsid: String,
    /// Its Flickr id, once uploaded.
    pub photo: Option<String>,
    pub groups: Vec<Wanted>,
}

/// `flickr-group-adds.json`: by asset.
type Wants = BTreeMap<String, Want>;

fn wants_path(lib: &Library) -> PathBuf {
    lib.recipes_dir().join("flickr-group-adds.json")
}

/// Change the file, when `f` says it did.
fn wants<T>(lib: &Library, f: impl FnOnce(&mut Wants) -> (bool, T)) -> Result<T, LibraryError> {
    let _one = FILE.lock().unwrap_or_else(|p| p.into_inner());
    let mut all: Wants = read_json(&wants_path(lib))?;
    let (changed, out) = f(&mut all);
    if changed {
        write_json_atomic(&wants_path(lib), &all)?;
    }
    Ok(out)
}

/// The groups (`(id, name)`) each photo about to be uploaded is to be put
/// in, in place of what was ticked for it before. Those that are done with
/// of other photos are forgotten.
pub fn want(
    lib: &Library,
    nsid: &str,
    photos: Vec<(AssetId, Vec<(String, String)>)>,
) -> Result<(), LibraryError> {
    wants(lib, |all| {
        let before = all.clone();
        all.retain(|_, w| w.groups.iter().any(|g| g.standing == Standing::Waiting));
        for (asset, groups) in photos {
            if groups.is_empty() {
                all.remove(&asset.to_string());
                continue;
            }
            let groups = groups
                .into_iter()
                .map(|(id, name)| Wanted {
                    id,
                    name,
                    standing: Standing::Waiting,
                    why: None,
                })
                .collect();
            let w = Want {
                nsid: nsid.to_owned(),
                photo: None,
                groups,
            };
            all.insert(asset.to_string(), w);
        }
        (*all != before, ())
    })
}

/// How the groups of these photos stand.
pub fn wanted(lib: &Library, ids: &[AssetId]) -> Result<HashMap<AssetId, Want>, LibraryError> {
    wants(lib, |all| {
        let of = |id: &AssetId| all.get(&id.to_string()).map(|w| (*id, w.clone()));
        (false, ids.iter().filter_map(of).collect())
    })
}

/// `asset` is on Flickr as `photo`: its groups can have it.
pub fn uploaded(lib: &Library, asset: AssetId, photo: &str) -> Result<(), LibraryError> {
    wants(lib, |all| match all.get_mut(&asset.to_string()) {
        Some(w) => {
            w.photo = Some(photo.to_owned());
            (true, ())
        }
        None => (false, ()),
    })
}

/// Stop: these photos go in no more groups.
pub fn stop(lib: &Library, ids: &[AssetId]) -> Result<(), LibraryError> {
    wants(lib, |all| {
        let mut changed = false;
        for id in ids {
            for g in all
                .get_mut(&id.to_string())
                .into_iter()
                .flat_map(|w| &mut w.groups)
            {
                if g.standing == Standing::Waiting {
                    (g.standing, g.why) = (Standing::Refused, Some("Stopped".into()));
                    changed = true;
                }
            }
        }
        (changed, ())
    })
}

/// Put every uploaded photo in the groups ticked for it, one at a time.
/// Returns whether nothing is left to do. When Flickr cannot be reached, or
/// the sign-in is gone, the rest go on waiting, with why. A group that takes
/// no more is not asked again for the other photos.
pub fn settle(lib: &Library, up: &Uploader, go: &Go<'_>) -> Result<bool, FlickrError> {
    let next = |all: &mut Wants| {
        let found = all.iter().find_map(|(asset, w)| {
            let photo = w.photo.clone()?;
            let g = w.groups.iter().find(|g| g.standing == Standing::Waiting)?;
            Some((asset.clone(), w.nsid.clone(), photo, g.id.clone()))
        });
        (false, found)
    };
    let Some(mut todo) = wants(lib, next)? else {
        return Ok(true);
    };
    let app = (up.app)().ok_or(FlickrError::NoApp)?;
    let account = (up.account)().ok_or(FlickrError::NotSignedIn)?;
    let mut ask = asker(&up.client, &app, &account, go);
    let mut full: HashMap<String, String> = HashMap::new();
    loop {
        let (asset, nsid, photo, group) = &todo;
        let said = if *nsid != account.nsid {
            Ok(Err((0, "another account is signed in now".to_owned())))
        } else if let Some(why) = full.get(group) {
            Ok(Err((0, why.clone())))
        } else {
            if !ask.wait() {
                return Ok(false);
            }
            let args = [("photo_id", photo.as_str()), ("group_id", group.as_str())];
            let r = up
                .client
                .post(&app, &account, "flickr.groups.pools.add", &args);
            ask.asked();
            r
        };
        let (standing, why) = match &said {
            Ok(Ok(_)) | Ok(Err((3, _))) => (Standing::Added, None),
            Ok(Err((6 | 7, _))) => (Standing::WithAdmin, None),
            Ok(Err((0, why))) => (Standing::Refused, Some(why.clone())),
            Ok(Err((code, msg))) => {
                let (why, no_more) = refusal(*code, msg);
                if no_more {
                    full.insert(group.clone(), why.clone());
                }
                (Standing::Refused, Some(why))
            }
            Err(e) => (Standing::Waiting, Some(e.to_string())),
        };
        wants(lib, |all| {
            let g = all
                .get_mut(asset)
                .filter(|w| w.photo.as_ref() == Some(photo))
                .and_then(|w| {
                    w.groups
                        .iter_mut()
                        .find(|g| g.id == *group && g.standing == Standing::Waiting)
                });
            let changed = g.is_some();
            if let Some(g) = g {
                (g.standing, g.why) = (standing, why);
            }
            (changed, ())
        })?;
        if matches!(said, Ok(Ok(_))) {
            let _one = FILE.lock().unwrap_or_else(|p| p.into_inner());
            let mut kept = load(lib, &account.nsid)?;
            if let Some(g) = kept.groups.iter_mut().find(|g| g.id == *group) {
                if let Some(n) = g.limit.as_mut().and_then(|l| l.remaining.as_mut()) {
                    *n = (*n - 1).max(0);
                    write_json_atomic(&path(lib), &kept)?;
                }
            }
        }
        said?.ok();
        match wants(lib, next)? {
            Some(t) => todo = t,
            None => return Ok(true),
        }
    }
}

/// Why Flickr did not add a photo, and whether that goes for every photo.
fn refusal(code: i64, msg: &str) -> (String, bool) {
    let (why, all) = match code {
        1 => ("Flickr does not have this photo any more", false),
        2 => ("You are not a member of this group any more", true),
        4 => ("The photo is in as many groups as Flickr allows", false),
        5 => ("You have reached this group's limit for now", true),
        8 => ("The group does not take this kind of photo", false),
        10 => ("The group is full", true),
        11 => ("The group takes no photos now", true),
        _ => return (format!("Flickr said: {msg} (error {code})"), false),
    };
    (why.to_owned(), all)
}

/// How many photos a group takes from the user: `3 a day`.
pub fn limit_text(g: &Group) -> Option<String> {
    let l = g.limit.as_ref()?;
    match l.mode.as_str() {
        "none" => None,
        "disabled" => Some("takes no photos now".into()),
        "ever" => Some(format!("{} in all", l.count)),
        mode => (l.count > 0).then(|| format!("{} a {mode}", l.count)),
    }
}

/// The CSV of the groups: one line each (CRLF line ends).
pub fn to_csv(kept: &Kept) -> String {
    let mut out = String::from(
        "Group,Role,Members,Photos,Your photos,Limit,Left now,Checked by an admin,Invite only,Address\r\n",
    );
    let field = crate::report::field;
    let yes = |b: bool| if b { "yes" } else { "no" };
    for g in &kept.groups {
        let limit = limit_text(g).unwrap_or_default();
        out.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{}\r\n",
            field(&g.name),
            if g.mine { "admin" } else { "member" },
            g.members,
            g.photos,
            g.own.len(),
            field(&limit),
            g.room().map(|n| n.to_string()).unwrap_or_default(),
            yes(g.moderated),
            yes(g.invite_only),
            field(&g.url()),
        ));
    }
    out
}

/// Write [`to_csv`] to `path`, with a byte-order mark for Excel.
pub fn write_csv(kept: &Kept, path: &std::path::Path) -> std::io::Result<()> {
    std::fs::write(path, format!("\u{feff}{}", to_csv(kept)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo(title: &str, tags: &str) -> Example {
        Example {
            title: title.into(),
            tags: tags.split(", ").map(str::to_owned).collect(),
        }
    }

    fn group(name: &str, sampled: u32, tags: &[(&str, u32)]) -> Group {
        Group {
            id: name.into(),
            name: name.into(),
            photos_ok: true,
            sampled,
            tags: tags.iter().map(|(t, n)| ((*t).into(), *n)).collect(),
            ..Group::default()
        }
    }

    fn kept() -> Kept {
        let plane = [("aircraft", 60), ("airplane", 50), ("aviation", 70)];
        let with = |more: &[(&'static str, u32)]| [&plane[..], more].concat();
        Kept {
            groups: vec![
                group(
                    "Boeing 747",
                    100,
                    &with(&[("boeing747", 80), ("boeing", 90), ("747", 70)]),
                ),
                group(
                    "Air Canada Pictures",
                    100,
                    &with(&[("aircanada", 95), ("yyz", 20), ("boeing", 30)]),
                ),
                group(
                    "Aviation Photography",
                    100,
                    &with(&[("boeing", 25), ("airbus", 25)]),
                ),
                group(
                    "Birds of Ontario",
                    100,
                    &[("bird", 90), ("ontario", 60), ("nature", 50)],
                ),
            ],
            ..Kept::default()
        }
    }

    fn found(kept: &Kept, photos: &[Example]) -> Vec<Vec<String>> {
        suggest(kept, photos)
            .iter()
            .map(|f| f.iter().map(|f| kept.groups[f.group].id.clone()).collect())
            .collect()
    }

    fn photos() -> Vec<Example> {
        vec![
            photo(
                "Lufthansa - D-ABYT",
                "Airplane, Boeing, Boeing 747-8, Lufthansa, Sony, processed by Keepsake",
            ),
            photo(
                "Air Canada - C-GJXE",
                "Airplane, Airbus, Airbus A220, YYZ, Sony",
            ),
            photo("Blue jay", "Bird, Ontario, Nature, Sony"),
            photo("Birthday", "Cake, Party, Sony"),
        ]
    }

    #[test]
    fn a_photo_fits_the_groups_its_tags_set_apart() {
        let k = kept();
        let f = found(&k, &photos());
        assert_eq!(f[0], ["Boeing 747", "Aviation Photography"]);
        // The A220 shares only what all have with the 747s.
        let mut a220 = f[1].clone();
        a220.sort();
        assert_eq!(a220, ["Air Canada Pictures", "Aviation Photography"]);
        assert_eq!(f[2], ["Birds of Ontario"]);
        assert!(f[3].is_empty());
        let why = &suggest(&k, &photos())[0][0].why;
        assert!(
            why.contains(&"boeing7478".into()) && !why.iter().any(|w| w == "sony"),
            "{why:?}"
        );
        let mut closed = kept();
        closed.groups[0].photos_ok = false;
        assert_eq!(found(&closed, &photos())[0], ["Aviation Photography"]);
        assert!(suggest(&k, &[]).is_empty());
        assert!(suggest(&Kept::default(), &photos())[0].is_empty());
    }

    #[test]
    fn the_users_photos_in_a_group_say_what_belongs_there() {
        // Nothing in its name or in others' photos says sunsets go there.
        let mut k = kept();
        let mut quiet = group("Evenings", 50, &[("water", 10), ("sky", 20)]);
        let sunset = photo("", "Sunset, Lake Ontario, Sony");
        k.groups.push(quiet.clone());
        assert!(!found(&k, std::slice::from_ref(&sunset))[0].contains(&"Evenings".into()));
        quiet.own = (0..15).map(|i| format!("s{i}")).collect();
        for id in &quiet.own {
            k.examples
                .insert(id.clone(), photo("", "sunset, lakeontario, sony"));
        }
        k.groups[4] = quiet;
        // The camera's tag is on the user's photos of the other groups too.
        for i in 0..15 {
            k.examples.insert(format!("b{i}"), photo("", "bird, sony"));
            k.groups[3].own.insert(format!("b{i}"));
        }
        assert_eq!(found(&k, &[sunset])[0], ["Evenings"]);
        // And the others are told as before.
        assert_eq!(found(&k, &photos())[2], ["Birds of Ontario"]);
    }

    #[test]
    fn a_group_with_no_photos_seen_is_told_by_its_name() {
        let k = Kept {
            groups: vec![group("Lufthansa", 0, &[]), group("Trains", 0, &[])],
            ..Kept::default()
        };
        let f = found(&k, &photos());
        assert_eq!(f[0], ["Lufthansa"]);
        assert!(f[1..].iter().all(Vec::is_empty));
    }

    #[test]
    fn how_much_room_a_group_has() {
        let mut g = group("G", 0, &[]);
        assert_eq!((g.room(), limit_text(&g)), (None, None));
        let mut limit = |mode: &str, remaining| {
            g.limit = Some(Limit {
                count: 3,
                mode: mode.into(),
                remaining,
            });
            (g.room(), limit_text(&g))
        };
        assert_eq!(limit("none", Some(0)), (None, None));
        assert_eq!(limit("day", Some(2)), (Some(2), Some("3 a day".into())));
        assert_eq!(limit("disabled", None).0, Some(0));
    }
}
