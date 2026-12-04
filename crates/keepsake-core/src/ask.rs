//! Ask in plain English (ADR-064): a question about the catalogue becomes a
//! search ([`AskQuery`], the fields of [`SearchQuery`] a question can say).
//!
//! First on this computer ([`understand`]): dates, years, months, seasons,
//! "last year", videos, star ratings, aircraft, "without a registration"
//! and the names of the library's own keywords, cameras and lenses. When
//! words are left over and an AI is set up, the question goes to it
//! ([`Translator`]) with the library's tag, camera and lens names and
//! today's date, never a photo; its answer is held to a schema and checked
//! against those names ([`AskQuery::checked`]). Without an AI the leftover
//! words are searched as words.
//!
//! Read-only: nothing is written to the catalogue or to any file.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Datelike, Duration, NaiveDate};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::ai::cloud::{self, Http, KeyFn, ModelFn, Provider, Task};
use crate::ai::AiError;
use crate::catalog::{Catalog, CatalogError, FacetColumn, MediaKind, SearchQuery, FLIGHT_KINDS};

/// The aircraft keyword kinds that name an aircraft.
const NAMED: [&str; 3] = ["Airline", "Type", "Registration"];
/// The most tag names sent to an AI with a question.
pub const MAX_NAMES: usize = 3000;
/// The longest question taken (characters).
pub const MAX_QUESTION: usize = 500;

/// The library's names a question can use: keyword and AI tag paths
/// (`Aircraft|Airline|KLM`), camera and lens models.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vocab {
    pub tags: Vec<String>,
    pub cameras: Vec<String>,
    pub lenses: Vec<String>,
}

impl Vocab {
    /// The catalogue's tag paths, cameras and lenses (at most 500 each of
    /// those, most used first).
    pub fn from_catalog(cat: &Catalog) -> Result<Self, CatalogError> {
        cat.read(|tx| {
            let tags = tx
                .tags()
                .all_paths()?
                .iter()
                .map(|p| p.to_lightroom())
                .collect();
            let models = |c: FacetColumn| -> Result<Vec<String>, CatalogError> {
                Ok(tx
                    .browse()
                    .facets(c)?
                    .into_iter()
                    .map(|f| f.value)
                    .collect())
            };
            Ok(Self {
                tags,
                cameras: models(FacetColumn::Camera)?,
                lenses: models(FacetColumn::Lens)?,
            })
        })
    }
}

/// A search a question asks for. Every field narrows it, as in
/// [`SearchQuery`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AskQuery {
    /// Words looked for in names, comments and tags.
    pub text: Option<String>,
    /// First and last capture day, `YYYY-MM-DD`, inclusive.
    pub from: Option<String>,
    pub to: Option<String>,
    /// Camera and lens model contain this.
    pub camera: Option<String>,
    pub lens: Option<String>,
    pub kind: Option<MediaKind>,
    /// At least this many stars (1–5).
    pub min_rating: Option<u8>,
    /// With every one of these tags (or one below it).
    pub tags: Vec<String>,
    /// With none of these (nor one below it).
    pub without_tags: Vec<String>,
    /// Only aircraft photos (ADR-063).
    pub aircraft: bool,
    /// Only photos with no date.
    pub undated: bool,
}

impl AskQuery {
    /// The catalogue search.
    pub fn search_query(&self) -> SearchQuery {
        SearchQuery {
            text: self.text.clone(),
            from: self.from.clone(),
            to: self.to.clone(),
            camera: self.camera.clone(),
            lens: self.lens.clone(),
            kind: self.kind,
            min_rating: self.min_rating,
            tags: self.tags.clone(),
            without_tags: self.without_tags.clone(),
            aircraft: self.aircraft,
            undated: self.undated,
            ..Default::default()
        }
    }

    /// Nothing asked for: every item.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Kept only where it makes sense: tags the library has (or a parent
    /// of one), real days in order, 1–5 stars, a camera or lens the
    /// library has. What an AI answers goes through this.
    pub fn checked(mut self, v: &Vocab) -> Self {
        let known = |t: &String| {
            let t = t.trim();
            !t.is_empty()
                && v.tags.iter().any(|p| {
                    p.eq_ignore_ascii_case(t)
                        || (p.len() > t.len()
                            && p[..t.len()].eq_ignore_ascii_case(t)
                            && p.as_bytes()[t.len()] == b'|')
                })
        };
        // The kinds an aircraft photo may lack are fine even when no photo
        // has one yet.
        let kinds = |t: &String| {
            NAMED
                .iter()
                .chain(FLIGHT_KINDS.iter())
                .any(|k| t.eq_ignore_ascii_case(&format!("Aircraft|{k}")))
        };
        let canon = |t: &String| -> String {
            v.tags
                .iter()
                .find(|p| p.eq_ignore_ascii_case(t.trim()))
                .cloned()
                .unwrap_or_else(|| t.trim().to_owned())
        };
        self.tags = self.tags.iter().filter(|t| known(t)).map(canon).collect();
        self.without_tags = self
            .without_tags
            .iter()
            .filter(|t| known(t) || kinds(t))
            .map(canon)
            .collect();
        dedup(&mut self.tags);
        dedup(&mut self.without_tags);
        let day = |d: &Option<String>| {
            d.as_deref()
                .map(str::trim)
                .and_then(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
        };
        let (from, to) = (day(&self.from), day(&self.to));
        let (from, to) = match (from, to) {
            (Some(a), Some(b)) if a > b => (Some(b), Some(a)),
            x => x,
        };
        self.from = from.map(|d| d.to_string());
        self.to = to.map(|d| d.to_string());
        self.min_rating = self.min_rating.filter(|r| (1..=5).contains(r));
        let model = |m: &Option<String>, all: &[String]| {
            m.as_deref()
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .filter(|m| {
                    let m = m.to_lowercase();
                    all.iter().any(|c| c.to_lowercase().contains(&m))
                })
                .map(str::to_owned)
        };
        self.camera = model(&self.camera, &v.cameras);
        self.lens = model(&self.lens, &v.lenses);
        self.text = self
            .text
            .as_deref()
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .map(str::to_owned);
        self
    }
}

fn dedup(v: &mut Vec<String>) {
    let mut seen = Vec::<String>::new();
    v.retain(|t| {
        let k = t.to_lowercase();
        if seen.contains(&k) {
            false
        } else {
            seen.push(k);
            true
        }
    });
}

/// Who understood the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum By {
    /// The rules on this computer.
    Device,
    /// The user's AI.
    Ai(Provider),
}

/// A question's answer: the search, said in words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    pub query: AskQuery,
    pub by: By,
    /// "Aircraft photos · 1 June 2024 – 31 August 2024 · with KLM".
    pub understood: String,
    /// Words not understood (searched as words), or why the AI was not
    /// used.
    pub note: Option<String>,
}

/// What the rules on this computer made of a question.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Parsed {
    pub query: AskQuery,
    /// Words neither understood nor ignorable, as typed.
    pub unknown: Vec<String>,
}

/// Turns a question into a search with the user's AI.
pub trait Translator: Send + Sync {
    fn translate(
        &self,
        provider: Provider,
        question: &str,
        vocab: &Vocab,
        today: NaiveDate,
    ) -> Result<AskQuery, AiError>;
}

/// Answer `question`: by the rules on this computer, else (words left over
/// and `ai` given) by the AI, else the rules with the leftover words
/// searched as words. An AI that fails leaves the rules' answer, saying why.
pub fn ask(
    question: &str,
    vocab: &Vocab,
    today: NaiveDate,
    ai: Option<(&dyn Translator, Provider)>,
) -> Answer {
    let question: String = question.trim().chars().take(MAX_QUESTION).collect();
    let p = understand(&question, vocab, today);
    let device = |p: Parsed, why: Option<String>| {
        let mut q = p.query;
        let mut note = why;
        if !p.unknown.is_empty() {
            let words = p.unknown.join(" ");
            q.text = Some(match q.text.take() {
                Some(t) => format!("{t} {words}"),
                None => words.clone(),
            });
            let said = format!("Not understood, so searched as words: “{words}”.");
            note = Some(match note {
                Some(n) => format!("{said} {n}"),
                None => said,
            });
        }
        Answer {
            understood: describe(&q),
            query: q,
            by: By::Device,
            note,
        }
    };
    if p.unknown.is_empty() {
        return device(p, None);
    }
    let Some((t, provider)) = ai else {
        return device(p, None);
    };
    match t.translate(provider, &question, vocab, today) {
        Ok(q) => {
            let q = q.checked(vocab);
            Answer {
                understood: describe(&q),
                query: q,
                by: By::Ai(provider),
                note: None,
            }
        }
        Err(e) => device(p, Some(format!("{provider} could not answer: {e}"))),
    }
}

// ---- The rules on this computer ----

/// Words that say nothing about which photos.
const FILLER: &[&str] = &[
    "a",
    "all",
    "an",
    "and",
    "any",
    "are",
    "be",
    "can",
    "could",
    "do",
    "every",
    "find",
    "flight",
    "flights",
    "for",
    "get",
    "give",
    "have",
    "i",
    "images",
    "in",
    "is",
    "it",
    "list",
    "look",
    "me",
    "my",
    "of",
    "on",
    "one",
    "ones",
    "photo",
    "photographed",
    "photos",
    "pics",
    "picture",
    "pictures",
    "please",
    "seen",
    "shot",
    "shots",
    "show",
    "taken",
    "that",
    "the",
    "there",
    "these",
    "those",
    "took",
    "were",
    "was",
    "we",
    "what",
    "where",
    "which",
    "with",
    "you",
];
/// Words that say "only aircraft photos".
const AIRCRAFT: &[&str] = &[
    "aircraft",
    "aircrafts",
    "aeroplane",
    "aeroplanes",
    "airplane",
    "airplanes",
    "airliner",
    "airliners",
    "jet",
    "jets",
    "plane",
    "planes",
    "spotting",
];
const VIDEO: &[&str] = &[
    "video", "videos", "clip", "clips", "movie", "movies", "footage",
];
const NOT: &[&str] = &[
    "without", "no", "not", "missing", "lacking", "unnamed", "never",
];
const MONTHS: [&str; 12] = [
    "january",
    "february",
    "march",
    "april",
    "may",
    "june",
    "july",
    "august",
    "september",
    "october",
    "november",
    "december",
];

fn month_of(w: &str) -> Option<u32> {
    let w = w.trim_end_matches('.');
    if w.len() < 3 {
        return None;
    }
    MONTHS
        .iter()
        .position(|m| {
            m.starts_with(w) && (w.len() >= 3 && (w == *m || w.len() == 3 || w == "sept"))
        })
        .map(|i| i as u32 + 1)
}

fn year_of(w: &str) -> Option<i32> {
    let w = w.trim_end_matches("'s");
    (w.len() == 4 && w.chars().all(|c| c.is_ascii_digit()))
        .then(|| w.parse().ok())
        .flatten()
        .filter(|y| (1900..=2100).contains(y))
}

fn last_day(y: i32, m: u32) -> NaiveDate {
    let (ny, nm) = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
    NaiveDate::from_ymd_opt(ny, nm, 1)
        .and_then(|d| d.pred_opt())
        .unwrap_or(NaiveDate::MIN)
}

/// A span of days.
type Span = (NaiveDate, NaiveDate);

fn year_span(y: i32) -> Option<Span> {
    Some((
        NaiveDate::from_ymd_opt(y, 1, 1)?,
        NaiveDate::from_ymd_opt(y, 12, 31)?,
    ))
}

fn month_span(y: i32, m: u32) -> Option<Span> {
    Some((NaiveDate::from_ymd_opt(y, m, 1)?, last_day(y, m)))
}

fn season_span(w: &str, y: i32) -> Option<Span> {
    // Northern seasons, by whole months; winter is December to February
    // of the next year.
    let (m1, m2, y2) = match w {
        "spring" => (3, 5, y),
        "summer" => (6, 8, y),
        "autumn" | "fall" => (9, 11, y),
        "winter" => (12, 2, y + 1),
        _ => return None,
    };
    Some((NaiveDate::from_ymd_opt(y, m1, 1)?, last_day(y2, m2)))
}

/// A date at `w[i..]`: the span it names and the words it took.
fn date_at(w: &[String], i: usize, today: NaiveDate) -> Option<(Span, usize)> {
    let a = w.get(i)?.as_str();
    let b = w.get(i + 1).map(String::as_str).unwrap_or("");
    let c = w.get(i + 2).map(String::as_str).unwrap_or("");
    if let Ok(d) = NaiveDate::parse_from_str(a, "%Y-%m-%d") {
        return Some(((d, d), 1));
    }
    let day = |s: &str| -> Option<u32> {
        let s = s.trim_end_matches(|c: char| c.is_ascii_alphabetic());
        s.parse().ok().filter(|d| (1..=31).contains(d))
    };
    // 9 August 2025, August 9 2025, August 2025, summer 2024, 2024.
    if let (Some(d), Some(m), Some(y)) = (day(a), month_of(b), year_of(c)) {
        let x = NaiveDate::from_ymd_opt(y, m, d)?;
        return Some(((x, x), 3));
    }
    if let Some(m) = month_of(a) {
        if let (Some(d), Some(y)) = (day(b), year_of(c)) {
            let x = NaiveDate::from_ymd_opt(y, m, d)?;
            return Some(((x, x), 3));
        }
        if let Some(y) = year_of(b) {
            return Some((month_span(y, m)?, 2));
        }
    }
    if let Some(y) = year_of(b) {
        if let Some(s) = season_span(a, y) {
            return Some((s, 2));
        }
    }
    if let Some(y) = year_of(a) {
        return Some((year_span(y)?, 1));
    }
    let this_year = today.year();
    match (a, b) {
        ("today", _) => Some(((today, today), 1)),
        ("yesterday", _) => {
            let d = today.pred_opt()?;
            Some(((d, d), 1))
        }
        ("this" | "last" | "past", "year") => {
            let y = if a == "this" {
                this_year
            } else {
                this_year - 1
            };
            if a == "past" {
                Some(((today - Duration::days(365), today), 2))
            } else {
                Some((year_span(y)?, 2))
            }
        }
        ("this" | "last", s) if season_span(s, this_year).is_some() => {
            // This summer: this year's (this winter: the one under way or
            // coming); last summer: the last one over.
            let mut y = this_year;
            if s == "winter" && today.month() <= 2 {
                y -= 1;
            }
            if a == "last" {
                while season_span(s, y)?.1 >= today {
                    y -= 1;
                }
            }
            Some((season_span(s, y)?, 2))
        }
        ("this" | "last", "month") => {
            let (y, m) = if a == "this" {
                (this_year, today.month())
            } else if today.month() == 1 {
                (this_year - 1, 12)
            } else {
                (this_year, today.month() - 1)
            };
            Some((month_span(y, m)?, 2))
        }
        ("this" | "last" | "past", "week") => {
            let start = today - Duration::days(if a == "this" { 6 } else { 7 });
            Some(((start, today), 2))
        }
        ("last" | "past", n) if n.parse::<i64>().is_ok() => {
            let n: i64 = n.parse().ok()?;
            let unit = c.trim_end_matches('s');
            let days = match unit {
                "day" => n,
                "week" => n * 7,
                "month" => n * 30,
                "year" => n * 365,
                _ => return None,
            };
            Some(((today - Duration::days(days), today), 3))
        }
        _ => None,
    }
}

/// A name of the library's at `w[i..]` (longest first): its paths and the
/// words it took.
fn name_at<'a>(
    w: &[String],
    i: usize,
    names: &'a HashMap<String, Vec<String>>,
) -> Option<(&'a Vec<String>, usize)> {
    (1..=6).rev().find_map(|n| {
        let key = w.get(i..i + n)?.join(" ");
        names.get(&key).map(|p| (p, n))
    })
}

/// What `without …` / `no …` leaves out, at `w[i..]`: the tags and the
/// words taken.
fn lacking_at(
    w: &[String],
    i: usize,
    names: &HashMap<String, Vec<String>>,
) -> Option<(Vec<String>, usize)> {
    let a = w.get(i)?.as_str();
    let one = |k: &str| vec![format!("Aircraft|{k}")];
    let flight = || {
        FLIGHT_KINDS
            .iter()
            .map(|k| format!("Aircraft|{k}"))
            .collect()
    };
    let named = || NAMED.iter().map(|k| format!("Aircraft|{k}")).collect();
    let t = match a.trim_end_matches('s') {
        "registration" | "reg" | "tail" => one("Registration"),
        "airline" | "operator" => one("Airline"),
        "type" | "model" => one("Type"),
        "flight" | "route" => flight(),
        "name" | "named" | "anything" | "nothing" | "identification" | "id" => {
            // "nothing named", "anything named", "names".
            let n = usize::from(matches!(
                w.get(i + 1).map(String::as_str),
                Some("named" | "on" | "it")
            ));
            return Some((named(), 1 + n));
        }
        _ => {
            let (paths, n) = name_at(w, i, names)?;
            return Some((paths.clone(), n));
        }
    };
    Some((t, 1))
}

/// The library's names, lower case: each to the paths it names. A path is
/// known by its full path and by its last part (`klm`, `boeing 747`).
fn name_index(v: &Vocab) -> HashMap<String, Vec<String>> {
    let mut m: HashMap<String, Vec<String>> = HashMap::new();
    for p in &v.tags {
        let leaf = p.rsplit('|').next().unwrap_or(p).to_lowercase();
        // A leaf that is a small word ("From", "To") or only digits (a fin
        // number "777", a year) is not taken for its keyword when said
        // alone: "from Toronto", "Air Canada 777". Its full path still is.
        let plain = FILLER.contains(&leaf.as_str())
            || PLAIN.contains(&leaf.as_str())
            || leaf.chars().all(|c| c.is_ascii_digit());
        let keys = if leaf.chars().all(|c| c.is_ascii_digit()) {
            // Only digits, even as a whole path (a keyword "777"): its
            // words find it and the types and fins with that number.
            vec![]
        } else if plain {
            vec![p.to_lowercase()]
        } else {
            vec![p.to_lowercase(), leaf]
        };
        for k in keys {
            let e = m.entry(k).or_default();
            if !e.contains(p) {
                e.push(p.clone());
            }
        }
    }
    m
}

fn tokens(q: &str) -> (Vec<String>, Vec<String>) {
    let raw: Vec<String> = q
        .split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '?' | '!' | '"' | '“' | '”'))
        .map(|w| {
            w.trim_matches(|c: char| matches!(c, '.' | ':' | '(' | ')' | '\'' | '‘' | '’'))
                .to_owned()
        })
        .filter(|w| !w.is_empty())
        .collect();
    let low = raw.iter().map(|w| w.to_lowercase()).collect();
    (raw, low)
}

/// Small words that are never a keyword's name when said alone.
const PLAIN: &[&str] = &[
    "from", "to", "into", "out", "at", "in", "on", "of", "by", "with", "without", "for",
];

/// Whether `key` begins other names of the library ("boeing 737" begins
/// "boeing 737-800"): then its words find them all, not only the one.
fn begins_others(key: &str, names: &HashMap<String, Vec<String>>) -> bool {
    names.keys().any(|k| {
        k.len() > key.len()
            && k.starts_with(key)
            && matches!(k[key.len()..].chars().next(), Some(' ' | '-' | '/'))
    })
}

/// What the rules on this computer make of `question`.
pub fn understand(question: &str, v: &Vocab, today: NaiveDate) -> Parsed {
    let (raw, w) = tokens(question);
    let names = name_index(v);
    let cameras: HashMap<String, String> = v
        .cameras
        .iter()
        .map(|c| (c.to_lowercase(), c.clone()))
        .collect();
    let mut q = AskQuery::default();
    let mut unknown = Vec::new();
    let mut words = Vec::new();
    let mut span: Option<Span> = None;
    let narrow = |span: &mut Option<Span>, s: Span| {
        *span = Some(match *span {
            Some((a, b)) => (a.max(s.0), b.min(s.1)),
            None => s,
        });
    };
    let mut i = 0;
    while i < w.len() {
        let a = w[i].as_str();
        let next = w.get(i + 1).map(String::as_str);
        // Between / from A to B.
        if matches!(a, "between" | "from") {
            if let Some((s1, n1)) = date_at(&w, i + 1, today) {
                let j = i + 1 + n1;
                if matches!(
                    w.get(j).map(String::as_str),
                    Some("and" | "to" | "until" | "-" | "till")
                ) {
                    if let Some((s2, n2)) = date_at(&w, j + 1, today) {
                        narrow(&mut span, (s1.0.min(s2.0), s1.1.max(s2.1)));
                        i = j + 1 + n2;
                        continue;
                    }
                }
                if a == "from" {
                    // "from 2023 on": from then on; "from 2023": that year.
                    if matches!(
                        w.get(j).map(String::as_str),
                        Some("on" | "onward" | "onwards" | "forward")
                    ) {
                        narrow(&mut span, (s1.0, NaiveDate::MAX));
                        i = j + 1;
                    } else {
                        narrow(&mut span, s1);
                        i = j;
                    }
                    continue;
                }
            }
        }
        if matches!(a, "since" | "after") {
            if let Some((s, n)) = date_at(&w, i + 1, today) {
                let from = if a == "after" {
                    s.1.succ_opt().unwrap_or(s.1)
                } else {
                    s.0
                };
                narrow(&mut span, (from, NaiveDate::MAX));
                i += 1 + n;
                continue;
            }
        }
        if matches!(a, "before" | "until" | "till") {
            if let Some((s, n)) = date_at(&w, i + 1, today) {
                let to = if a == "before" {
                    s.0.pred_opt().unwrap_or(s.0)
                } else {
                    s.1
                };
                narrow(&mut span, (NaiveDate::MIN, to));
                i += 1 + n;
                continue;
            }
        }
        if let Some((s, n)) = date_at(&w, i, today) {
            narrow(&mut span, s);
            i += n;
            continue;
        }
        // Undated.
        if a == "undated" || (matches!(a, "no" | "without") && next == Some("date")) {
            q.undated = true;
            i += if a == "undated" { 1 } else { 2 };
            continue;
        }
        if NOT.contains(&a) {
            let mut j = i + 1;
            while matches!(
                w.get(j).map(String::as_str),
                Some("a" | "an" | "the" | "any")
            ) {
                j += 1;
            }
            if a == "unnamed" {
                q.without_tags
                    .extend(NAMED.iter().map(|k| format!("Aircraft|{k}")));
                i += 1;
                continue;
            }
            if let Some((t, n)) = lacking_at(&w, j, &names) {
                q.without_tags.extend(t);
                i = j + n;
                continue;
            }
        }
        // "nothing named".
        if a == "nothing" && next == Some("named") {
            q.without_tags
                .extend(NAMED.iter().map(|k| format!("Aircraft|{k}")));
            i += 2;
            continue;
        }
        // N stars.
        if let Ok(n) = a
            .trim_end_matches(|c: char| !c.is_ascii_digit())
            .parse::<u8>()
        {
            let star = |s: Option<&str>| s.is_some_and(|s| s.starts_with("star"));
            if (1..=5).contains(&n) && (star(next) || a.contains("star")) {
                q.min_rating = Some(n);
                i += if a.contains("star") { 1 } else { 2 };
                while matches!(
                    w.get(i).map(String::as_str),
                    Some("or" | "more" | "up" | "and" | "above" | "better")
                ) {
                    i += 1;
                }
                continue;
            }
        }
        // "Best", "favourite": 4 stars or more.
        if matches!(
            a,
            "best" | "favourite" | "favourites" | "favorite" | "favorites" | "top"
        ) && q.min_rating.is_none()
        {
            q.min_rating = Some(4);
            i += 1;
            continue;
        }
        if a == "rated" {
            if let Some(n) = next
                .and_then(|s| s.parse::<u8>().ok())
                .filter(|n| (1..=5).contains(n))
            {
                q.min_rating = Some(n);
                i += 2;
                while matches!(
                    w.get(i).map(String::as_str),
                    Some("or" | "more" | "up" | "and" | "above" | "better")
                ) {
                    i += 1;
                }
                continue;
            }
        }
        // "registrations": with a registration named.
        if matches!(a, "registration" | "registrations" | "registered") {
            q.tags.push("Aircraft|Registration".into());
            i += 1;
            continue;
        }
        if VIDEO.contains(&a) {
            q.kind = Some(MediaKind::Video);
            i += 1;
            continue;
        }
        // From / to an airport the library has.
        if matches!(a, "from" | "to" | "into" | "out") {
            let k = if a == "from" || a == "out" {
                "From"
            } else {
                "To"
            };
            let j = i + 1 + usize::from(a == "out" && next == Some("of"));
            if let Some(code) = w.get(j) {
                let path = format!("Aircraft|{k}|{code}");
                if let Some(p) = v.tags.iter().find(|t| t.eq_ignore_ascii_case(&path)) {
                    q.tags.push(p.clone());
                    i = j + 1;
                    continue;
                }
            }
            // An airport only the other way (from LHR, when only flights
            // to LHR are named): its words, which find none wrongly.
            if let Some(code) = w.get(j) {
                let other = if k == "From" { "To" } else { "From" };
                let path = format!("Aircraft|{other}|{code}");
                if v.tags.iter().any(|t| t.eq_ignore_ascii_case(&path)) {
                    words.push(raw[j].clone());
                    i = j + 1;
                    continue;
                }
            }
            // Not an airport the library has ("from Toronto"): the word
            // itself says nothing; what follows is read on its own.
            i += 1;
            continue;
        }
        // "aircraft", "planes": aircraft photos, even where a keyword has
        // that name.
        if AIRCRAFT.contains(&a) {
            q.aircraft = true;
            i += 1;
            continue;
        }
        if let Some((paths, n)) = name_at(&w, i, &names) {
            let key = w[i..i + n].join(" ");
            if let ([p], false) = (paths.as_slice(), begins_others(&key, &names)) {
                q.tags.push(p.clone());
            } else {
                // A name under several parents (YYZ from and to), or one
                // that begins others (Boeing 737, Boeing 737-800): its
                // words find any of them.
                words.push(raw[i..i + n].join(" "));
            }
            i += n;
            continue;
        }
        if let Some(c) = (1..=3).rev().find_map(|n| {
            let k = w.get(i..i + n)?.join(" ");
            cameras.get(&k).map(|c| (c.clone(), n))
        }) {
            q.camera = Some(c.0);
            i += c.1;
            continue;
        }
        if FILLER.contains(&a)
            || matches!(
                a,
                "only"
                    | "just"
                    | "or"
                    | "by"
                    | "at"
                    | "from"
                    | "to"
                    | "during"
                    | "between"
                    | "since"
                    | "after"
                    | "before"
                    | "s"
            )
        {
            i += 1;
            continue;
        }
        unknown.push(raw[i].clone());
        i += 1;
    }
    if let Some((a, b)) = span {
        if a != NaiveDate::MIN {
            q.from = Some(a.to_string());
        }
        if b != NaiveDate::MAX {
            q.to = Some(b.to_string());
        }
    }
    if !words.is_empty() {
        q.text = Some(words.join(" "));
    }
    // Naming a kind of aircraft keyword is about aircraft photos.
    if q.without_tags.iter().any(|t| t.starts_with("Aircraft|")) && q.tags.is_empty() {
        q.aircraft = true;
    }
    dedup(&mut q.tags);
    dedup(&mut q.without_tags);
    Parsed { query: q, unknown }
}

// ---- Said in words ----

fn day_label(d: &str) -> String {
    NaiveDate::parse_from_str(d, "%Y-%m-%d")
        .map(|x| format!("{} {} {}", x.day(), month_name(x.month()), x.year()))
        .unwrap_or_else(|_| d.to_owned())
}

fn month_name(m: u32) -> &'static str {
    const N: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    N.get(m as usize - 1).copied().unwrap_or("")
}

fn tag_label(t: &str) -> String {
    let parts: Vec<&str> = t.split('|').collect();
    match parts.as_slice() {
        ["Aircraft", k] => format!("a {}", k.to_lowercase()),
        ["Aircraft", "From", x] => format!("from {x}"),
        ["Aircraft", "To", x] => format!("to {x}"),
        [.., leaf] => (*leaf).to_owned(),
        [] => t.to_owned(),
    }
}

/// The search in words: "Aircraft photos · 1 June 2024 – 31 August 2024 ·
/// with KLM, Boeing 747 · without a registration".
pub fn describe(q: &AskQuery) -> String {
    let mut out = Vec::new();
    let what = match (q.aircraft, q.kind) {
        (true, Some(MediaKind::Video)) => "Aircraft videos",
        (true, _) => "Aircraft photos",
        (false, Some(MediaKind::Video)) => "Videos",
        (false, Some(MediaKind::Photo)) => "Photos",
        (false, None) => "Photos and videos",
    };
    out.push(what.to_owned());
    match (&q.from, &q.to) {
        (Some(a), Some(b)) if a == b => out.push(format!("on {}", day_label(a))),
        (Some(a), Some(b)) => out.push(format!("{} – {}", day_label(a), day_label(b))),
        (Some(a), None) => out.push(format!("from {} on", day_label(a))),
        (None, Some(b)) => out.push(format!("up to {}", day_label(b))),
        (None, None) => {}
    }
    if q.undated {
        out.push("with no date".into());
    }
    if !q.tags.is_empty() {
        let t: Vec<String> = q.tags.iter().map(|t| tag_label(t)).collect();
        out.push(format!("with {}", t.join(", ")));
    }
    if !q.without_tags.is_empty() {
        let mut t: Vec<String> = Vec::new();
        let flight: Vec<String> = FLIGHT_KINDS
            .iter()
            .map(|k| format!("Aircraft|{k}"))
            .collect();
        let named: Vec<String> = NAMED.iter().map(|k| format!("Aircraft|{k}")).collect();
        let mut rest: Vec<&String> = q.without_tags.iter().collect();
        if named.iter().all(|n| q.without_tags.contains(n)) {
            t.push("an airline, type or registration".into());
            rest.retain(|x| !named.contains(x));
        }
        if flight.iter().all(|n| q.without_tags.contains(n)) {
            t.push("a flight".into());
            rest.retain(|x| !flight.contains(x));
        }
        t.extend(rest.iter().map(|x| tag_label(x)));
        out.push(format!("without {}", t.join(" or ")));
    }
    if let Some(c) = &q.camera {
        out.push(format!("camera {c}"));
    }
    if let Some(l) = &q.lens {
        out.push(format!("lens {l}"));
    }
    if let Some(r) = q.min_rating {
        out.push(format!("{r}★ or more"));
    }
    if let Some(t) = &q.text {
        out.push(format!("words “{t}”"));
    }
    out.join(" · ")
}

// ---- The AI ----

/// What the AI is told.
pub(crate) const SYSTEM: &str = "You turn a photographer's question about their own photo library into a search of that library. You answer only with the search, held to the JSON schema.

The library's photos have keywords and tags, written as paths with | between levels (`Places|Lake`, `People|Anna`). Aircraft photos (from an aircraft spotter) have `Aircraft|Airline|<airline>`, `Aircraft|Type|<type>`, `Aircraft|Registration|<registration>`, and flight information `Aircraft|Flight|<flight number>`, `Aircraft|From|<airport code>`, `Aircraft|To|<airport code>`, `Aircraft|From country|<country>`, `Aircraft|To country|<country>`; on-device AI tags such as `Airplane`.

Fields (every field narrows the search; leave a field empty, false, 0 or [] when the question does not say):
- `tags`: paths every photo must have (a photo with a path below one counts). Use only paths from the list given, or a parent of one (`Aircraft|Registration` means any registration).
- `without_tags`: paths no photo may have (nor one below). `Aircraft|Registration` means no registration named; no flight information means all five flight kinds.
- `aircraft`: true to keep only aircraft photos (tagged Airplane or with any Aircraft keyword).
- `from`, `to`: first and last day, YYYY-MM-DD, inclusive. Work out \"last summer\", \"2019\", \"since March\" from today's date.
- `kind`: \"video\" for videos only, \"photo\" for photos only, else \"\".
- `min_rating`: least stars (1-5), else 0.
- `camera`, `lens`: part of a camera or lens model from the list, else \"\".
- `undated`: true only for photos with no date.
- `text`: words to look for in file names, comments and tags, for anything the other fields cannot say; else \"\".

The search cannot say \"either A or B\": when the question asks for one of several names, put the shared word in `text` or pick the closest. Never invent a path that is not on the list.";

/// The answer's JSON schema.
pub(crate) fn schema() -> Value {
    let s = json!({"type": "string"});
    let list = json!({"type": "array", "items": {"type": "string"}});
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["tags", "without_tags", "aircraft", "from", "to", "kind",
                     "min_rating", "camera", "lens", "undated", "text"],
        "properties": {
            "tags": list, "without_tags": list,
            "aircraft": {"type": "boolean"}, "undated": {"type": "boolean"},
            "from": s, "to": s, "kind": s, "camera": s, "lens": s, "text": s,
            "min_rating": {"type": "integer"},
        },
    })
}

/// The question as sent: today's date, the question, the library's names
/// (at most [`MAX_NAMES`] tags, shortest paths first).
pub(crate) fn question_text(question: &str, v: &Vocab, today: NaiveDate) -> String {
    let mut tags: Vec<&String> = v.tags.iter().collect();
    tags.sort_by_key(|t| (t.matches('|').count(), t.to_lowercase()));
    tags.truncate(MAX_NAMES);
    tags.sort();
    let list = |v: &[&String]| v.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n");
    let cams: Vec<&String> = v.cameras.iter().collect();
    let lenses: Vec<&String> = v.lenses.iter().collect();
    format!(
        "Today is {today}.\n\nQuestion: {question}\n\nThe library's keyword and tag paths:\n{}\n\nIts cameras:\n{}\n\nIts lenses:\n{}",
        list(&tags),
        list(&cams),
        list(&lenses),
    )
}

pub(crate) fn task(question: &str, v: &Vocab, today: NaiveDate) -> Task {
    Task {
        system: SYSTEM,
        ask: question_text(question, v, today),
        schema: schema(),
        name: "library_search",
        verb: "answer",
        noun: "search",
        web_search: false,
    }
}

#[derive(Deserialize)]
struct AiSearch {
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    without_tags: Vec<String>,
    #[serde(default)]
    aircraft: bool,
    #[serde(default)]
    undated: bool,
    #[serde(default)]
    from: String,
    #[serde(default)]
    to: String,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    min_rating: i64,
    #[serde(default)]
    camera: String,
    #[serde(default)]
    lens: String,
    #[serde(default)]
    text: String,
}

/// The AI's answer as a search (not yet [`AskQuery::checked`]).
pub(crate) fn read_answer(provider: Provider, text: &str) -> Result<AskQuery, AiError> {
    let a: AiSearch = serde_json::from_str(text.trim()).map_err(|e| AiError::Cloud {
        message: format!("{provider}'s answer was not a search: {e}"),
        retry: true,
    })?;
    let some = |s: String| Some(s).filter(|s| !s.trim().is_empty());
    Ok(AskQuery {
        text: some(a.text),
        from: some(a.from),
        to: some(a.to),
        camera: some(a.camera),
        lens: some(a.lens),
        kind: match a.kind.trim().to_lowercase().as_str() {
            "video" | "videos" => Some(MediaKind::Video),
            "photo" | "photos" => Some(MediaKind::Photo),
            _ => None,
        },
        min_rating: u8::try_from(a.min_rating).ok().filter(|r| *r > 0),
        tags: a.tags,
        without_tags: a.without_tags,
        aircraft: a.aircraft,
        undated: a.undated,
    })
}

/// [`Translator`] with the providers' APIs (the keys and models of Tag with
/// AI). Only the question and the library's names are sent.
pub struct CloudTranslator {
    http: Arc<dyn Http>,
    key: Arc<KeyFn>,
    model: Arc<ModelFn>,
}

impl CloudTranslator {
    pub fn new(http: Arc<dyn Http>, key: Arc<KeyFn>, model: Arc<ModelFn>) -> Self {
        Self { http, key, model }
    }
}

impl Translator for CloudTranslator {
    fn translate(
        &self,
        provider: Provider,
        question: &str,
        vocab: &Vocab,
        today: NaiveDate,
    ) -> Result<AskQuery, AiError> {
        let (text, _model) = cloud::send(
            self.http.as_ref(),
            self.key.as_ref(),
            self.model.as_ref(),
            provider,
            &[],
            &task(question, vocab, today),
        )?;
        read_answer(provider, &text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::cloud::tests::Fake;
    use crate::ai::cloud::{claude, gemini, openai, CloudModel};

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
    }

    fn vocab() -> Vocab {
        let t = |s: &[&str]| s.iter().map(|x| (*x).to_owned()).collect();
        Vocab {
            tags: t(&[
                "Airplane",
                "Aircraft|Airline|KLM",
                "Aircraft|Airline|Air Canada",
                "Aircraft|Type|Boeing 747",
                "Aircraft|Type|Boeing 787-9",
                "Aircraft|Registration|C-FVLU",
                "Aircraft|Registration|PH-BFA",
                "Aircraft|From|YYZ",
                "Aircraft|To|YYZ",
                "Aircraft|To|LHR",
                "Aircraft|Flight|AC856",
                "Aircraft|From",
                "Aircraft|To",
                "Aircraft|Fin|777",
                "Aircraft|Type|Boeing 737",
                "Aircraft|Type|Boeing 737-800",
                "Places|Lake",
                "People|Anna",
                "Sunset",
            ]),
            cameras: t(&["ILCE-7M4", "ILCE-1"]),
            lenses: t(&["FE 200-600mm F5.6-6.3 G OSS"]),
        }
    }

    fn q(s: &str) -> Parsed {
        understand(s, &vocab(), today())
    }

    fn days(p: &Parsed) -> (Option<&str>, Option<&str>) {
        (p.query.from.as_deref(), p.query.to.as_deref())
    }

    #[test]
    fn years_months_seasons_and_spans() {
        assert_eq!(
            days(&q("photos from 2024")),
            (Some("2024-01-01"), Some("2024-12-31"))
        );
        assert_eq!(
            days(&q("in June 2024")),
            (Some("2024-06-01"), Some("2024-06-30"))
        );
        assert_eq!(
            days(&q("feb 2024")),
            (Some("2024-02-01"), Some("2024-02-29"))
        );
        assert_eq!(
            days(&q("summer 2024")),
            (Some("2024-06-01"), Some("2024-08-31"))
        );
        assert_eq!(
            days(&q("winter 2023")),
            (Some("2023-12-01"), Some("2024-02-29"))
        );
        assert_eq!(
            days(&q("between 2019 and 2021")),
            (Some("2019-01-01"), Some("2021-12-31"))
        );
        assert_eq!(
            days(&q("from March 2022 to May 2022")),
            (Some("2022-03-01"), Some("2022-05-31"))
        );
        assert_eq!(days(&q("since 2023")), (Some("2023-01-01"), None));
        assert_eq!(days(&q("from 2023 on")), (Some("2023-01-01"), None));
        assert_eq!(days(&q("after 2023")), (Some("2024-01-01"), None));
        assert_eq!(days(&q("before 2020")), (None, Some("2019-12-31")));
        assert_eq!(
            days(&q("on 9 August 2025")),
            (Some("2025-08-09"), Some("2025-08-09"))
        );
        assert_eq!(
            days(&q("August 9 2025")),
            (Some("2025-08-09"), Some("2025-08-09"))
        );
        assert_eq!(
            days(&q("2025-08-09")),
            (Some("2025-08-09"), Some("2025-08-09"))
        );
        assert_eq!(
            days(&q("last year")),
            (Some("2025-01-01"), Some("2025-12-31"))
        );
        assert_eq!(
            days(&q("this month")),
            (Some("2026-12-01"), Some("2026-12-31"))
        );
        assert_eq!(
            days(&q("last month")),
            (Some("2026-11-01"), Some("2026-11-30"))
        );
        assert_eq!(
            days(&q("yesterday")),
            (Some("2026-12-03"), Some("2026-12-03"))
        );
        assert_eq!(
            days(&q("last 2 weeks")),
            (Some("2026-11-20"), Some("2026-12-04"))
        );
        for s in [
            "photos from 2024",
            "in June 2024",
            "summer 2024",
            "last year",
        ] {
            assert!(q(s).unknown.is_empty(), "{s}: {:?}", q(s).unknown);
        }
    }

    #[test]
    fn names_of_the_library_become_tags() {
        let p = q("Show me KLM Boeing 747 photos from 2019");
        assert_eq!(
            p.query.tags,
            ["Aircraft|Airline|KLM", "Aircraft|Type|Boeing 747"]
        );
        assert!(p.unknown.is_empty(), "{:?}", p.unknown);
        let p = q("air canada flights to LHR");
        assert_eq!(
            p.query.tags,
            ["Aircraft|Airline|Air Canada", "Aircraft|To|LHR"]
        );
        // `flights` alone is not a lack; it says nothing.
        assert!(p.unknown.is_empty(), "{:?}", p.unknown);
        let p = q("planes from YYZ");
        assert_eq!(p.query.tags, ["Aircraft|From|YYZ"]);
        assert!(p.query.aircraft);
        // A name under two parents: searched as words.
        let p = q("photos at YYZ");
        assert!(p.query.tags.is_empty());
        assert_eq!(p.query.text.as_deref(), Some("YYZ"));
        assert_eq!(q("c-fvlu").query.tags, ["Aircraft|Registration|C-FVLU"]);
        assert_eq!(q("sunsets at the lake").query.tags, ["Places|Lake"]);
        assert_eq!(q("sunsets at the lake").unknown, ["sunsets"]);
        assert_eq!(
            q("taken with the ILCE-1").query.camera.as_deref(),
            Some("ILCE-1")
        );
    }

    #[test]
    fn everyday_questions_on_a_real_library_are_not_left_empty() {
        // "from Toronto": not an airport the library has, so no From
        // keyword is asked for; Toronto is a word.
        let p = q("photos from Toronto");
        assert!(p.query.tags.is_empty(), "{:?}", p.query.tags);
        assert_eq!(p.unknown, ["Toronto"]);
        let p = q("flights to London");
        assert!(p.query.tags.is_empty(), "{:?}", p.query.tags);
        // An airport it has still is.
        let p = q("from LHR");
        assert!(p.query.tags.is_empty(), "{:?}", p.query.tags);
        assert_eq!(p.query.text.as_deref(), Some("LHR"));
        assert_eq!(q("to LHR").query.tags, ["Aircraft|To|LHR"]);
        // A fin number is not taken for "777".
        let p = q("Air Canada 777 in 2024");
        assert_eq!(p.query.tags, ["Aircraft|Airline|Air Canada"]);
        assert_eq!(p.unknown, ["777"]);
        // A type that begins others: its words find them all.
        let p = q("Boeing 737");
        assert!(p.query.tags.is_empty(), "{:?}", p.query.tags);
        assert_eq!(p.query.text.as_deref(), Some("Boeing 737"));
        assert_eq!(
            q("Boeing 737-800").query.tags,
            ["Aircraft|Type|Boeing 737-800"]
        );
        // A keyword that is only a number is not taken for it either.
        let mut v = vocab();
        v.tags.push("777".into());
        let p = understand("Air Canada 777", &v, today());
        assert_eq!(p.query.tags, ["Aircraft|Airline|Air Canada"]);
        assert_eq!(p.unknown, ["777"]);
        // "flights" says nothing; "best" is 4 stars or more.
        assert_eq!(q("flights to LHR").query.text, None);
        assert_eq!(q("my best photos").query.min_rating, Some(4));
        assert!(q("my best photos").unknown.is_empty());
        // Last and this season.
        assert_eq!(
            days(&q("photos last summer")),
            (Some("2026-06-01"), Some("2026-08-31"))
        );
        assert_eq!(
            days(&q("last winter")),
            (Some("2025-12-01"), Some("2026-02-28"))
        );
        assert_eq!(
            days(&q("this winter")),
            (Some("2026-12-01"), Some("2027-02-28"))
        );
        assert_eq!(
            days(&q("this spring")),
            (Some("2026-03-01"), Some("2026-05-31"))
        );
    }

    #[test]
    fn without_says_what_is_missing() {
        let p = q("aircraft photos with nothing named");
        assert!(p.query.aircraft);
        assert_eq!(
            p.query.without_tags,
            ["Aircraft|Airline", "Aircraft|Type", "Aircraft|Registration"]
        );
        assert!(p.unknown.is_empty());
        let p = q("registrations since 2023 without a flight");
        assert_eq!(p.query.without_tags.len(), 5);
        assert_eq!(p.query.from.as_deref(), Some("2023-01-01"));
        assert_eq!(p.query.tags, ["Aircraft|Registration"]);
        assert!(p.unknown.is_empty(), "{:?}", p.unknown);
        let p = q("planes with no registration");
        assert_eq!(p.query.without_tags, ["Aircraft|Registration"]);
        assert!(p.query.aircraft);
        let p = q("KLM without a type");
        assert_eq!(p.query.tags, ["Aircraft|Airline|KLM"]);
        assert_eq!(p.query.without_tags, ["Aircraft|Type"]);
        assert_eq!(q("no Anna").query.without_tags, ["People|Anna"]);
        assert!(q("undated photos").query.undated);
        assert!(q("photos with no date").query.undated);
    }

    #[test]
    fn stars_videos_and_unknown_words() {
        assert_eq!(q("5 stars").query.min_rating, Some(5));
        assert_eq!(q("rated 3 or more").query.min_rating, Some(3));
        assert_eq!(q("4-star photos").query.min_rating, Some(4));
        assert_eq!(q("4 stars or better").unknown, Vec::<String>::new());
        assert_eq!(q("videos of 2024").query.kind, Some(MediaKind::Video));
        let p = q("photos where the gear is down");
        assert_eq!(p.unknown, ["gear", "down"]);
    }

    struct Says(Result<AskQuery, String>);
    impl Translator for Says {
        fn translate(
            &self,
            _: Provider,
            _: &str,
            _: &Vocab,
            _: NaiveDate,
        ) -> Result<AskQuery, AiError> {
            self.0.clone().map_err(|m| AiError::Cloud {
                message: m,
                retry: false,
            })
        }
    }

    #[test]
    fn the_ai_is_asked_only_when_words_are_left() {
        let v = vocab();
        let ai = Says(Ok(AskQuery {
            tags: vec!["aircraft|airline|klm".into(), "Made|Up".into()],
            without_tags: vec!["Aircraft|Flight".into(), "Nope".into()],
            from: Some("2024-08-31".into()),
            to: Some("2024-06-01".into()),
            min_rating: Some(9),
            camera: Some("ilce-7m4".into()),
            ..Default::default()
        }));
        // Understood here: no AI.
        let a = ask("KLM in 2024", &v, today(), Some((&ai, Provider::Claude)));
        assert_eq!(a.by, By::Device);
        assert_eq!(a.query.tags, ["Aircraft|Airline|KLM"]);
        assert_eq!(a.note, None);
        // Words left: the AI, its answer checked.
        let a = ask(
            "KLM jumbo in the summer",
            &v,
            today(),
            Some((&ai, Provider::Claude)),
        );
        assert_eq!(a.by, By::Ai(Provider::Claude));
        assert_eq!(a.query.tags, ["Aircraft|Airline|KLM"]);
        assert_eq!(a.query.without_tags, ["Aircraft|Flight"]);
        assert_eq!(
            (a.query.from.as_deref(), a.query.to.as_deref()),
            (Some("2024-06-01"), Some("2024-08-31"))
        );
        assert_eq!(a.query.min_rating, None);
        assert_eq!(a.query.camera.as_deref(), Some("ilce-7m4"));
        // No AI: the leftover words are searched as words.
        let a = ask("KLM jumbo", &v, today(), None);
        assert_eq!(a.by, By::Device);
        assert_eq!(a.query.text.as_deref(), Some("jumbo"));
        assert!(a.note.unwrap().contains("“jumbo”"));
        // The AI fails: the same, saying why.
        let bad = Says(Err("no network".into()));
        let a = ask("KLM jumbo", &v, today(), Some((&bad, Provider::Gemini)));
        assert_eq!(a.by, By::Device);
        assert!(a
            .note
            .unwrap()
            .contains("Gemini could not answer: no network"));
    }

    #[test]
    fn the_search_in_words() {
        let a = ask(
            "KLM 747 photos from summer 2024 without a registration, 4 stars",
            &vocab(),
            today(),
            None,
        );
        assert_eq!(
            a.understood,
            "Photos and videos · 1 June 2024 – 31 August 2024 · with KLM · without a registration · 4★ or more · words “747”"
        );
        let a = ask(
            "aircraft with nothing named since 2023",
            &vocab(),
            today(),
            None,
        );
        assert_eq!(
            a.understood,
            "Aircraft photos · from 1 January 2023 on · without an airline, type or registration"
        );
        assert_eq!(describe(&AskQuery::default()), "Photos and videos");
    }

    #[test]
    fn the_ai_gets_the_question_the_names_and_the_schema_but_no_photo() {
        let t = task("KLM jumbo", &vocab(), today());
        assert!(t
            .ask
            .starts_with("Today is 2026-12-04.\n\nQuestion: KLM jumbo"));
        assert!(t.ask.contains("\nAircraft|Airline|KLM\n"));
        assert!(t.ask.contains("ILCE-7M4"));
        let c = claude::body(CloudModel::ClaudeOpus55, &[], &t);
        assert_eq!(c["messages"][0]["content"].as_array().unwrap().len(), 1);
        assert_eq!(c["messages"][0]["content"][0]["text"], t.ask.as_str());
        let o = openai::body(CloudModel::Gpt61Sol, &[], &t);
        assert!(!o.to_string().contains("input_image"));
        let g = gemini::body(&[], &t);
        assert!(!g.to_string().to_lowercase().contains("inline"));
    }

    #[test]
    fn the_cloud_translator_reads_the_answer() {
        let answer = json!({"tags": ["Aircraft|Airline|KLM"], "without_tags": [], "aircraft": true,
            "from": "2024-06-01", "to": "2024-08-31", "kind": "", "min_rating": 0,
            "camera": "", "lens": "", "undated": false, "text": "jumbo"});
        let body = json!({
            "model": "claude-opus-5-5", "stop_reason": "end_turn",
            "content": [{"type": "text", "text": answer.to_string()}],
        });
        let http = Fake::new(200, body.to_string());
        let t = CloudTranslator::new(
            http.clone(),
            Arc::new(|p: Provider| Some(format!("{}-test-key-000000", p.id()))),
            Arc::new(Provider::default_model),
        );
        let q = t
            .translate(Provider::Claude, "KLM jumbo last summer", &vocab(), today())
            .unwrap();
        assert_eq!(q.tags, ["Aircraft|Airline|KLM"]);
        assert!(q.aircraft);
        assert_eq!(q.text.as_deref(), Some("jumbo"));
        assert_eq!(q.kind, None);
        assert!(read_answer(Provider::OpenAi, "nope").is_err());
    }
}
