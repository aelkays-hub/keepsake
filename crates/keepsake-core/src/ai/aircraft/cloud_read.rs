//! Read registration with AI (ADR-060): one hard photo the user picks is
//! sent to Claude, ChatGPT or Gemini (the keys and models of Tag with AI),
//! which reads the aircraft's registration and says how it read it.
//!
//! - **The picture.** The full-size picture from the file (like Read
//!   aircraft: the JPEG of a RAW + JPEG pair, else the RAW), never the
//!   thumbnail: a registration is a few pixels high there. When the
//!   aircraft finder is installed, the picture is cropped to the aircraft
//!   it is of ([`subject`]: the biggest for how sure, with a margin), so its
//!   letters keep every pixel; then it is shrunk only as far as the
//!   providers take ([`MAX_SIDE`], [`MAX_BYTES`]).
//!   The original is only read, never changed, and nothing is cached.
//! - **The answer** is held to a schema: the registration as painted, how
//!   sure the AI is, the airline and type if it can tell, and its reasoning
//!   (where on the aircraft it read the letters, what was hard). The
//!   registration is checked against the shape of real registrations
//!   ([`marks::registration`]), the airline against the airline list.
//! - **Review, never straight in.** What it read joins the photo's read in
//!   `aircraft_reads` ([`Candidates::cloud`]) and the read waits for review
//!   again: the review window offers it with the lookup's and the national
//!   registers' word on it, and only what the user accepts becomes a
//!   keyword. A read of the photo on this computer, before or after, keeps
//!   it.
//! - **The photographer's hint.** Before the question is sent the user may
//!   type a free-form note (where the registration is painted, which
//!   aircraft to read, what the country's registrations look like). It is
//!   kept for the queued question in `library_meta` ([`hint_key`]), sent
//!   with the question as a marked note the AI is told to use as a hint,
//!   never as the answer ([`task`]), and kept with what was read
//!   ([`CloudRead::hint`]) so the review window shows which hint was used.
//! - One job per photo and provider (`ai.aircraft.claude`, `.openai`,
//!   `.gemini`) on the render service's cloud worker; asking one provider
//!   drops a question still waiting for another.

use std::sync::Arc;

use image::DynamicImage;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::marks::{self, Airlines, Candidates};
use super::planes::Plane;
use super::scan;
use crate::ai::cloud::{self, CloudStatus, Http, KeyFn, ModelFn, Provider, Task};
use crate::ai::AiError;
use crate::catalog::{AssetId, Catalog, CatalogError, JobState, MediaKind, NewJob, Priority};
use crate::library::Library;
use crate::render::{Cache, RenderTools};

/// The job kind: ask Claude to read one photo's registration.
pub const JOB_READ_CLAUDE: &str = "ai.aircraft.claude";
/// The job kind: ask ChatGPT.
pub const JOB_READ_OPENAI: &str = "ai.aircraft.openai";
/// The job kind: ask Gemini.
pub const JOB_READ_GEMINI: &str = "ai.aircraft.gemini";
/// Every job kind that asks an AI to read a registration.
pub const READ_JOBS: [&str; 3] = [JOB_READ_CLAUDE, JOB_READ_OPENAI, JOB_READ_GEMINI];

/// The longest side sent (pixels). The providers shrink a bigger picture
/// themselves (Claude to about 1600 px), so more only costs upload time.
pub const MAX_SIDE: u32 = 3000;
/// The largest JPEG sent (bytes): Claude takes 5 MB of base64, about
/// 3.75 MB of JPEG; the others take more.
pub const MAX_BYTES: usize = 3_500_000;
/// Around the aircraft cropped to, this share of its size on every side.
pub const CROP_MARGIN: f32 = 0.06;
/// An aircraft found less surely than this is not cropped to.
pub const CROP_MIN_SCORE: f32 = 0.35;

/// The longest hint sent (characters); a longer one is cut.
pub const MAX_HINT: usize = 1000;
/// The `library_meta` key prefix a queued question's hint is kept under.
const HINT_PREFIX: &str = "aircraft.ai_hint.";

/// The `library_meta` key `asset`'s hint waits under until it is sent.
pub fn hint_key(asset: AssetId) -> String {
    format!("{HINT_PREFIX}{asset}")
}

/// The `library_meta` key prefix marking a queued question that may search
/// the web.
const SEARCH_PREFIX: &str = "aircraft.ai_search.";

/// The `library_meta` key saying `asset`'s queued question may search the
/// web (`1`) when nothing is read surely.
pub fn search_key(asset: AssetId) -> String {
    format!("{SEARCH_PREFIX}{asset}")
}

/// A hint as sent: free text with its line breaks kept, other control
/// characters dropped, spaces at line ends and runs of blank lines tidied,
/// at most [`MAX_HINT`] characters.
pub fn tidy_hint(s: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in s.replace("\r\n", "\n").replace('\r', "\n").split('\n') {
        let line: String = raw
            .chars()
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect::<String>()
            .trim_end()
            .to_owned();
        if line.is_empty() && lines.last().is_none_or(|l| l.is_empty()) {
            continue;
        }
        lines.push(line);
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    let all = lines.join("\n");
    if all.chars().count() <= MAX_HINT {
        return all;
    }
    let mut cut: String = all.chars().take(MAX_HINT - 1).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

/// The job kind that asks `provider`.
pub fn job_kind(provider: Provider) -> &'static str {
    match provider {
        Provider::Claude => JOB_READ_CLAUDE,
        Provider::OpenAi => JOB_READ_OPENAI,
        Provider::Gemini => JOB_READ_GEMINI,
    }
}

/// The provider a job kind asks.
pub fn provider_of_job(kind: &str) -> Option<Provider> {
    Provider::ALL.into_iter().find(|p| job_kind(*p) == kind)
}

/// How sure the AI said it was, as the confidence a read mark is kept
/// with (the review window's sliders apply to it like to any read).
pub fn score_of(sure: &str) -> f32 {
    match sure {
        "high" => 0.95,
        "medium" => 0.8,
        "low" => 0.55,
        _ => 0.0,
    }
}

/// What an AI read on one photo, as kept with its read.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CloudRead {
    /// The provider's id (`claude`).
    pub provider: String,
    /// The model that answered.
    pub model: String,
    /// The registration, as a registration is written (`C-FJZS`); `None`
    /// when it read none, or what it read is not shaped like one.
    pub registration: Option<String>,
    /// What it wrote, before that check (empty: it read nothing).
    pub said: String,
    /// `high`, `medium`, `low` or `none`.
    pub sure: String,
    /// The airline, as on the airline list; `None` if it named none on it.
    pub airline: Option<String>,
    /// The airline as it wrote it.
    pub airline_said: String,
    /// The type it named, as it wrote it (shown, not offered: the type the
    /// lookup or the paint gives is surer).
    pub aircraft_type: String,
    /// How it came to the answer, in its words.
    pub reasoning: String,
    /// Cropped to the aircraft (else the whole picture was sent).
    pub cropped: bool,
    /// The size sent, `[width, height]`.
    pub sent: [u32; 2],
    pub made_ms: i64,
    /// The photographer's hint sent with the question (empty: none). Reads
    /// from before hints have none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub hint: String,
    // What else it read (Read aircraft with AI). Reads from before have
    // none of these.
    /// Where it read the registration (`left rear fuselage`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub registration_where: String,
    /// The fin (fleet number) it read, as a fin is kept ([`marks::fin`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fin: Option<String>,
    /// The fin as it wrote it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fin_said: String,
    /// How sure it was of the fin: `high`, `medium`, `low` or `none`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fin_sure: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fin_where: String,
    /// Part of a registration painted on its own (the last two or three
    /// characters on a nose gear door), letters and digits only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partial: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub partial_where: String,
    /// The aircraft's own name painted on it (`Spirit of Calgary`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// A registration it worked out from the rest (the fin, the partial
    /// registration, the name, what it knows of the fleet) rather than
    /// read, shaped like one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worked_out: Option<String>,
    /// How it worked it out.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub worked_out_why: String,
    /// What a search of the web found, when one was made.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub online: Option<OnlineFind>,
}

/// What a search of the web found for a photo's markings.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OnlineFind {
    /// The registration found, shaped like one; `None`: none.
    pub registration: Option<String>,
    /// What it wrote.
    #[serde(default)]
    pub said: String,
    /// The page it found it on.
    #[serde(default)]
    pub source: String,
    /// How it found it, in its words.
    #[serde(default)]
    pub why: String,
    /// What was searched for (the markings sent, no photo).
    #[serde(default)]
    pub asked: String,
    /// Why the search failed (empty: it did not).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub problem: String,
}

impl CloudRead {
    /// The confidence its registration is kept with.
    pub fn score(&self) -> f32 {
        score_of(&self.sure)
    }

    /// The confidence its fin is kept with.
    pub fn fin_score(&self) -> f32 {
        score_of(&self.fin_sure)
    }

    /// The type it named, as Keepsake names types, when it is one Keepsake
    /// knows: offered beside what was read.
    pub fn known_type(&self) -> Option<String> {
        marks::painted_type(&self.aircraft_type)
    }

    /// A registration read surely enough that nothing need be worked out
    /// or searched for.
    pub fn read_surely(&self) -> bool {
        self.registration.is_some() && matches!(self.sure.as_str(), "high" | "medium")
    }
}

/// The answer as the AI gave it.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct Answer {
    #[serde(default)]
    pub registration: String,
    #[serde(default)]
    pub registration_where: String,
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub fin: String,
    #[serde(default)]
    pub fin_where: String,
    #[serde(default)]
    pub fin_confidence: String,
    #[serde(default)]
    pub partial_registration: String,
    #[serde(default)]
    pub partial_where: String,
    #[serde(default)]
    pub aircraft_name: String,
    #[serde(default)]
    pub airline: String,
    #[serde(default)]
    pub aircraft_type: String,
    #[serde(default)]
    pub worked_out_registration: String,
    #[serde(default)]
    pub worked_out_why: String,
    #[serde(default)]
    pub reasoning: String,
    /// The model that answered (not part of the schema).
    #[serde(skip)]
    pub model: String,
}

/// What every provider is told.
pub(crate) const SYSTEM: &str = "You read the markings of aircraft in photos from a keen aircraft spotter's personal library, to find out which aircraft each one is: above all its registration. A photo has come to you because the library's own text reader could not read it: the markings may be small, far away, at an angle, in shadow, partly hidden or blurred.

Look over the whole aircraft and report every marking you can see, and where it is:
- The registration (tail number): painted on the rear fuselage, on the tail or the engine nacelles, under or on top of the wings (often large, under the left wing), or by the nose gear doors. It looks like C-FJZS, G-EUPT, JA02WJ, N12345, D-AIZZ, 9V-SMA, B-18918 or HB-JCA.
- The fin or fleet number: a number of two to four digits, usually at the top of the tail, on the nose gear doors or by the nose (some airlines' ship numbers sit under the cockpit windows).
- Part of the registration: many airlines paint only its last two or three characters on their own, on the nose gear doors or high on the tail.
- The aircraft's own name, if one is painted (often by the nose or on the forward fuselage, such as Spirit of Calgary): not a slogan, an alliance or the airline's name.
- The airline, from its name or livery, and the type, from words painted on it (Airbus A220-300, 787 Dreamliner) or its shape.

Read only what you can actually see for each marking. Do not confuse the registration with a flight number, the fin, a type name or the airline's name. If some characters cannot be read, give your best reading and set that marking's confidence to low; if a marking is not visible, leave it empty and set its confidence to none.

Then, when no full registration can be read, work out which aircraft it is from the rest: the fin with the airline, the partial registration with the airline and type, the aircraft's name. You may use what you know of airlines' fleets for this, but it is worked out, not read: put it in worked_out_registration, never in registration, and say how in worked_out_why. Leave both empty when you cannot tell. Never make one up, and never give a registration from the livery, the type or the airport alone.

The photographer may send a note with the photo: where the markings are painted, which aircraft to read, what the airline or the country's registrations look like. Use it to know where to look and what to expect, but it is never the answer: read only what the photo shows, and if the photo disagrees with the note, go by the photo and say so in your reasoning.

Answer with:
- `registration`: the full registration as painted, with its hyphen if it has one, in capitals; empty if no full registration is visible.
- `registration_where`: where you read it (left rear fuselage, under the left wing, nose gear door); empty if none.
- `confidence`: for the registration: high (every character clear), medium (one character uncertain), low (several uncertain) or none.
- `fin`: the fin or fleet number as painted; empty if none.
- `fin_where`: where you read it (top of the tail, nose gear door); empty if none.
- `fin_confidence`: for the fin, on the same scale.
- `partial_registration`: the characters of a registration painted on their own where the full one is not (the last two or three, in capitals); empty if none.
- `partial_where`: where you read them; empty if none.
- `aircraft_name`: the aircraft's own name as painted; empty if none.
- `airline`: the airline whose name or livery you can see; empty if you cannot tell.
- `aircraft_type`: the type if you can tell it from the photo (Boeing 787-9, Airbus A220-300); empty if not.
- `worked_out_registration`: the registration you worked out when none was read in full; empty if none.
- `worked_out_why`: one or two sentences on how you worked it out; empty if none.
- `reasoning`: two to five plain sentences: what you read and where, which characters were hard and why you read them as you did, and anything else that helped. Say so if you are unsure.";

/// The answer's JSON schema.
pub(crate) fn schema() -> Value {
    let text = json!({"type": "string"});
    let sure = json!({"type": "string", "enum": ["high", "medium", "low", "none"]});
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": [
            "registration", "registration_where", "confidence",
            "fin", "fin_where", "fin_confidence",
            "partial_registration", "partial_where",
            "aircraft_name", "airline", "aircraft_type",
            "worked_out_registration", "worked_out_why", "reasoning",
        ],
        "properties": {
            "registration": text,
            "registration_where": text,
            "confidence": sure,
            "fin": text,
            "fin_where": text,
            "fin_confidence": sure,
            "partial_registration": text,
            "partial_where": text,
            "aircraft_name": text,
            "airline": text,
            "aircraft_type": text,
            "worked_out_registration": text,
            "worked_out_why": text,
            "reasoning": text,
        },
    })
}

/// The question for the providers. `cropped`: the picture is the aircraft
/// cut out of a bigger photo. `hint`: the photographer's note (tidied with
/// [`tidy_hint`]; empty: none), set apart after the question so it guides
/// where to look without standing in for what is seen.
pub(crate) fn task(cropped: bool, hint: &str) -> Task {
    let mut ask = if cropped {
        "Read the markings of this aircraft and find out which aircraft it is. The picture is cut out of a bigger photo, around the aircraft, at full resolution."
    } else {
        "Read the markings of the aircraft in this photo and find out which aircraft it is."
    }
    .to_owned();
    let hint = tidy_hint(hint);
    if !hint.is_empty() {
        ask.push_str("\n\nThe photographer's note about this photo:\n<note>\n");
        ask.push_str(&hint);
        ask.push_str("\n</note>\nUse the note as a hint about where to look and what to expect, not as the answer: read only what you can see. If the photo disagrees with the note, go by the photo and say so in your reasoning.");
    }
    Task {
        system: SYSTEM,
        ask,
        schema: schema(),
        name: "aircraft_markings",
        verb: "read",
        noun: "markings",
        web_search: false,
    }
}

/// What the web search is told.
pub(crate) const SEARCH_SYSTEM: &str = "You find out which aircraft a spotter photographed, from the markings read on the photo. Search the web (airline fleet lists, spotter and registration databases) for the aircraft those markings belong to at the time the photo was taken: the airline's fin or fleet number, the last characters of its registration, its name, its type.

Give a registration only when a page you found ties it to these markings; if the pages disagree, or the markings fit several aircraft, give none. Never give one from what you remember alone.

Write a few plain sentences on what you searched for and found, then end your answer with one line of JSON and nothing after it:
{\"registration\": \"C-GNAM\", \"source\": \"https://… the page that ties it to the markings\", \"why\": \"one sentence\"}
with registration and source empty when you found none.";

/// What was read on a photo that a search of the web can go on (none: no
/// search). The photo's year and month (`taken`, `2021-07`) narrow a fleet
/// that changes.
pub fn clues(read: &CloudRead, taken: Option<&str>) -> Option<String> {
    let mut lines = Vec::new();
    let airline = read.airline.as_deref().unwrap_or(&read.airline_said);
    if let Some(fin) = &read.fin {
        lines.push(format!(
            "- Fin (fleet) number: {fin}{}",
            place(&read.fin_where)
        ));
    }
    if let Some(p) = &read.partial {
        lines.push(format!(
            "- Part of the registration, painted on its own: {p}{}",
            place(&read.partial_where)
        ));
    }
    if !read.name.is_empty() {
        lines.push(format!("- The aircraft's name: {}", read.name));
    }
    if lines.is_empty() {
        return None;
    }
    if !airline.is_empty() {
        lines.insert(0, format!("- Airline: {airline}"));
    }
    if !read.aircraft_type.is_empty() {
        lines.push(format!("- Type: {}", read.aircraft_type));
    }
    if let Some(t) = taken {
        lines.push(format!("- Photo taken: {t}"));
    }
    Some(format!(
        "Markings read on the photo:\n{}\n\nWhich aircraft is it: what is its registration?",
        lines.join("\n")
    ))
}

fn place(where_: &str) -> String {
    if where_.is_empty() {
        String::new()
    } else {
        format!(" ({where_})")
    }
}

/// The search question for the providers.
pub(crate) fn search_task(clues: &str) -> Task {
    Task {
        system: SEARCH_SYSTEM,
        ask: clues.to_owned(),
        schema: json!({}),
        name: "aircraft_search",
        verb: "search for",
        noun: "answer",
        web_search: true,
    }
}

/// What a search answered: the last JSON object in its text.
#[derive(Debug, Clone, PartialEq, Eq, Default, Deserialize)]
pub struct SearchAnswer {
    #[serde(default)]
    pub registration: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub why: String,
    /// The model that answered (not part of the answer).
    #[serde(skip)]
    pub model: String,
}

/// The last JSON object in `text` (a search's answer ends with one); none:
/// it found nothing it would put its name to.
pub(crate) fn parse_search(text: &str, model: &str) -> SearchAnswer {
    let mut found = SearchAnswer::default();
    for (i, _) in text
        .match_indices('{')
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let mut de = serde_json::Deserializer::from_str(&text[i..]).into_iter::<SearchAnswer>();
        if let Some(Ok(a)) = de.next() {
            found = a;
            break;
        }
    }
    found.model = model.to_owned();
    found
}

/// A search's answer checked: the registration against the shape of real
/// ones; text tidied.
pub fn check_search(answer: &SearchAnswer, asked: &str) -> OnlineFind {
    let said = clean(&answer.registration, 20).to_uppercase();
    OnlineFind {
        registration: registration_of(&said),
        said,
        source: clean(&answer.source, 300),
        why: clean(&answer.why, 600),
        asked: asked.to_owned(),
        problem: String::new(),
    }
}

/// A registration as written by an AI (`C–FJZS`, `JA02 WJ`) as a
/// registration is kept, if it is shaped like one.
fn registration_of(said: &str) -> Option<String> {
    let word: String = said
        .replace(
            ['\u{2010}', '\u{2011}', '\u{2012}', '\u{2013}', '\u{2014}'],
            "-",
        )
        .split_whitespace()
        .collect::<Vec<_>>()
        .join("");
    if word.is_empty() {
        return None;
    }
    marks::registration(&word)
}

/// The year and month (`2021-07`) of a time in ms since 1970 (UTC).
pub fn year_month(ms: i64) -> String {
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = ms.div_euclid(86_400_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}")
}

/// One line of plain text, at most `max` characters.
fn clean(s: &str, max: usize) -> String {
    let one = s
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if one.chars().count() <= max {
        return one;
    }
    let mut cut: String = one.chars().take(max.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

/// Read an answer's JSON text.
pub(crate) fn parse(provider: Provider, text: &str, model: &str) -> Result<Answer, AiError> {
    let mut a: Answer = serde_json::from_str(text.trim())
        .map_err(|e| cloud::fail(format!("{provider}'s answer could not be read: {e}"), true))?;
    a.model = model.to_owned();
    Ok(a)
}

/// The answer checked: the registration against the shape of real ones,
/// the airline against the airline list; text tidied.
pub fn check(
    provider: Provider,
    answer: &Answer,
    airlines: &Airlines,
    cropped: bool,
    sent: [u32; 2],
    now_ms: i64,
) -> CloudRead {
    let said = clean(&answer.registration, 20).to_uppercase();
    let sure = sure_of(&answer.confidence, &said);
    // `C FJZS`, `C–FJZS`: what stands for the hyphen.
    let registration = (sure != "none").then(|| registration_of(&said)).flatten();
    let airline_said = clean(&answer.airline, 80);
    let fin_said = clean(&answer.fin, 12);
    let fin_sure = sure_of(&answer.fin_confidence, &fin_said);
    let fin = (fin_sure != "none")
        .then(|| marks::fin(fin_said.trim_start_matches('#')))
        .flatten();
    // Letters and digits only (`-JZS` is `JZS`), two to four of them.
    let partial: String = answer
        .partial_registration
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase();
    let partial = (2..=4).contains(&partial.len()).then_some(partial);
    let worked_said = clean(&answer.worked_out_registration, 20).to_uppercase();
    let worked_out = registration_of(&worked_said);
    let where_ = |s: &str, has: bool| if has { clean(s, 80) } else { String::new() };
    CloudRead {
        provider: provider.id().to_owned(),
        model: answer.model.clone(),
        registration_where: where_(&answer.registration_where, !said.is_empty()),
        registration,
        said,
        sure,
        airline: airlines.find(&airline_said).map(str::to_owned),
        airline_said,
        aircraft_type: clean(&answer.aircraft_type, 80),
        reasoning: clean(&answer.reasoning, 1500),
        cropped,
        sent,
        made_ms: now_ms,
        hint: String::new(),
        fin_where: where_(&answer.fin_where, fin.is_some()),
        fin,
        fin_said,
        fin_sure,
        partial_where: where_(&answer.partial_where, partial.is_some()),
        partial,
        name: clean(&answer.aircraft_name, 80),
        worked_out_why: if worked_out.is_some() {
            clean(&answer.worked_out_why, 600)
        } else {
            String::new()
        },
        worked_out,
        online: None,
    }
}

/// `high`, `medium` or `low` as the AI said it for something it wrote;
/// `none` when it wrote nothing or said anything else.
fn sure_of(confidence: &str, said: &str) -> String {
    match confidence.trim().to_lowercase().as_str() {
        s @ ("high" | "medium" | "low") if !said.is_empty() => s.to_owned(),
        _ => "none".to_owned(),
    }
}

/// Reads the markings in one picture (JPEG bytes) with one provider's AI,
/// with the photographer's `hint` (empty: none), and searches the web for
/// the aircraft they belong to. [`CloudReader`] in the app; a stand-in in
/// tests.
pub trait RegistrationReader: Send + Sync {
    fn read(
        &self,
        provider: Provider,
        jpeg: &[u8],
        cropped: bool,
        hint: &str,
    ) -> Result<Answer, AiError>;

    /// Search the web for the aircraft `clues` describe (text only: no
    /// picture is sent).
    fn search(&self, provider: Provider, clues: &str) -> Result<SearchAnswer, AiError>;
}

/// [`RegistrationReader`] with the providers' APIs. The key and the model
/// are asked for each photo, so a change in Settings applies at once.
pub struct CloudReader {
    http: Arc<dyn Http>,
    key: Arc<KeyFn>,
    model: Arc<ModelFn>,
}

impl CloudReader {
    pub fn new(http: Arc<dyn Http>, key: Arc<KeyFn>, model: Arc<ModelFn>) -> Self {
        Self { http, key, model }
    }
}

impl RegistrationReader for CloudReader {
    fn read(
        &self,
        provider: Provider,
        jpeg: &[u8],
        cropped: bool,
        hint: &str,
    ) -> Result<Answer, AiError> {
        let (text, model) = cloud::send(
            self.http.as_ref(),
            self.key.as_ref(),
            self.model.as_ref(),
            provider,
            jpeg,
            &task(cropped, hint),
        )?;
        parse(provider, &text, &model)
    }

    fn search(&self, provider: Provider, clues: &str) -> Result<SearchAnswer, AiError> {
        let (text, model) = cloud::send(
            self.http.as_ref(),
            self.key.as_ref(),
            self.model.as_ref(),
            provider,
            &[],
            &search_task(clues),
        )?;
        Ok(parse_search(&text, &model))
    }
}

/// Finds the aircraft in a picture, to crop to (none: the whole picture is
/// sent).
pub type Finder = Arc<dyn Fn(&DynamicImage) -> Result<Vec<Plane>, AiError> + Send + Sync>;

/// The installed aircraft finder of Read aircraft, loaded for each photo
/// (one photo at a time, when the user asks); with none installed, no
/// aircraft is found and the whole picture is sent.
pub fn installed_finder() -> Finder {
    Arc::new(|img: &DynamicImage| {
        let Some(model) = super::install::PLANES.find() else {
            return Ok(Vec::new());
        };
        let runtime = crate::ai::model::installed_runtime()?;
        super::planes::PlaneFinder::load(&model, &runtime, false)?.find(img)
    })
}

/// The aircraft the photo is of: of those found surely enough
/// ([`CROP_MIN_SCORE`]), the one with the biggest box for how sure the
/// finder is (area × score). Not the surest alone: a Lufthansa A350 filling
/// half the frame but running off its edge (0.80) lost to a small Air
/// Canada 787 behind it (0.83), and the AI was sent only the 787.
pub fn subject(planes: &[Plane]) -> Option<&Plane> {
    planes
        .iter()
        .filter(|p| p.score >= CROP_MIN_SCORE)
        .max_by(|a, b| (a.w * a.h * a.score).total_cmp(&(b.w * b.h * b.score)))
}

/// The picture to send: cropped to the aircraft the photo is of
/// ([`subject`], with [`CROP_MARGIN`]), then shrunk to [`MAX_SIDE`] at
/// most. Whether it was cropped.
pub fn prepare(img: &DynamicImage, planes: &[Plane]) -> (DynamicImage, bool) {
    let (w, h) = (img.width(), img.height());
    let (pic, cropped) = match subject(planes) {
        Some(p) => {
            let [x, y, cw, ch] = p.grown(CROP_MARGIN, w, h);
            // A box of nearly the whole picture, or of a few pixels, is not
            // worth cropping to.
            let whole = u64::from(cw) * u64::from(ch) * 10 >= u64::from(w) * u64::from(h) * 9;
            if cw < 32 || ch < 32 || whole {
                (img.clone(), false)
            } else {
                (img.crop_imm(x, y, cw, ch), true)
            }
        }
        None => (img.clone(), false),
    };
    (shrink(pic, MAX_SIDE), cropped)
}

fn shrink(img: DynamicImage, side: u32) -> DynamicImage {
    if img.width().max(img.height()) <= side {
        return img;
    }
    img.resize(side, side, image::imageops::FilterType::Lanczos3)
}

/// `img` as a JPEG of at most [`MAX_BYTES`], shrunk further if needed;
/// the bytes and the size sent.
pub fn fit_jpeg(img: DynamicImage) -> Result<(Vec<u8>, [u32; 2]), AiError> {
    let mut img = img;
    loop {
        let jpeg = crate::render::still::encode_jpeg(&img)?;
        let side = img.width().max(img.height());
        if jpeg.len() <= MAX_BYTES || side <= 512 {
            return Ok((jpeg, [img.width(), img.height()]));
        }
        img = shrink(img, side * 3 / 4);
    }
}

fn store_err(e: serde_json::Error) -> AiError {
    AiError::Image(format!("the read could not be kept: {e}"))
}

/// Keep `got` with the asset's read (made now if it has none) and have the
/// read wait for review again, whatever was decided about it before: the
/// user asked for this one.
pub fn store(cat: &mut Catalog, asset: AssetId, got: &CloudRead) -> Result<(), AiError> {
    let row = cat.read(|tx| tx.ai().aircraft_read(asset))?;
    let mut c: Candidates = row
        .as_ref()
        .and_then(|r| serde_json::from_str(&r.candidates).ok())
        .unwrap_or_default();
    c.set_cloud(got.clone());
    let json = serde_json::to_string(&c).map_err(store_err)?;
    let looks_like = row.as_ref().and_then(|r| r.looks_like.clone());
    let full_size = row.as_ref().is_none_or(|r| r.full_size);
    let now = crate::jobs::now_ms();
    cat.write(|tx| {
        tx.ai()
            .put_aircraft_read(asset, &json, looks_like.as_deref(), full_size, now)?;
        tx.ai().reopen_aircraft_read(asset)
    })?;
    Ok(())
}

/// One job: send `asset`'s full-size picture (cropped to the aircraft when
/// `finder` finds one) to `provider` through `reader`, and keep what it
/// read for review.
#[allow(clippy::too_many_arguments)]
pub fn read_asset(
    cat: &mut Catalog,
    lib: &Library,
    cache: &Cache,
    tools: &RenderTools,
    reader: &dyn RegistrationReader,
    finder: Option<&Finder>,
    provider: Provider,
    asset: AssetId,
) -> Result<CloudRead, AiError> {
    let kind = cat.read(|tx| tx.assets().require(asset))?.media_kind;
    if kind != MediaKind::Photo {
        return Err(cloud::fail(
            "Read registration with AI is for photos only: this is a video".into(),
            false,
        ));
    }
    let (img, full_size) = scan::picture(cat, lib, cache, tools, asset)?;
    if !full_size {
        return Err(cloud::fail(
            "The full-size picture could not be read (is its drive connected?); a thumbnail is too small for a registration".into(),
            false,
        ));
    }
    let planes = match finder {
        Some(f) => f(&img).unwrap_or_else(|e| {
            tracing::info!(asset = %asset, "read registration with AI: the whole picture is sent: {e}");
            Vec::new()
        }),
        None => Vec::new(),
    };
    let (pic, cropped) = prepare(&img, &planes);
    drop(img);
    let (jpeg, sent) = fit_jpeg(pic)?;
    let key = hint_key(asset);
    let hint = tidy_hint(&cat.read(|tx| tx.meta().get(&key))?.unwrap_or_default());
    let answer = reader.read(provider, &jpeg, cropped, &hint)?;
    let mut got = check(
        provider,
        &answer,
        &Airlines::builtin(),
        cropped,
        sent,
        crate::jobs::now_ms(),
    );
    got.hint = hint;
    // Nothing read surely: search the web with what was read, when asked.
    let skey = search_key(asset);
    let search = cat.read(|tx| tx.meta().get(&skey))?.as_deref() == Some("1");
    if search && !got.read_surely() {
        let taken = cat.read(|tx| tx.ai().taken_ms(asset))?.map(year_month);
        if let Some(asked) = clues(&got, taken.as_deref()) {
            got.online = Some(match reader.search(provider, &asked) {
                Ok(a) => check_search(&a, &asked),
                Err(e) => {
                    tracing::info!(asset = %asset, "read aircraft with AI: the search failed: {e}");
                    OnlineFind {
                        asked,
                        problem: e.to_string(),
                        ..OnlineFind::default()
                    }
                }
            });
        }
    }
    store(cat, asset, &got)?;
    // Sent and kept with the read: no longer waiting.
    cat.write(|tx| {
        tx.meta().remove(&key)?;
        tx.meta().remove(&skey)
    })?;
    tracing::info!(
        asset = %asset, provider = provider.id(), model = %got.model, cropped,
        sent = ?sent, bytes = jpeg.len(),
        "read registration with AI: {:?} ({})", got.registration, got.sure
    );
    Ok(got)
}

/// Queue `asset` to be read by `provider` (again, if it was before), with
/// the photographer's `hint` (empty: none; tidied with [`tidy_hint`]);
/// `search`: when nothing is read surely, search the web with what was
/// read. A question still waiting for another provider is dropped.
pub fn enqueue(
    cat: &mut Catalog,
    provider: Provider,
    asset: AssetId,
    hint: &str,
    search: bool,
) -> Result<(), AiError> {
    let now = crate::jobs::now_ms();
    let job = NewJob {
        kind: job_kind(provider),
        asset_id: asset,
        rank: 0,
        sort_key: 0,
    };
    let hint = tidy_hint(hint);
    let key = hint_key(asset);
    cat.write(|tx| {
        if hint.is_empty() {
            tx.meta().remove(&key)?;
        } else {
            tx.meta().set(&key, &hint)?;
        }
        if search {
            tx.meta().set(&search_key(asset), "1")?;
        } else {
            tx.meta().remove(&search_key(asset))?;
        }
        for other in Provider::ALL.into_iter().filter(|p| *p != provider) {
            tx.jobs().remove_queued_for(job_kind(other), &[asset])?;
        }
        tx.jobs().enqueue(&[job], Priority::Recent, now, true)?;
        Ok::<_, CatalogError>(())
    })?;
    Ok(())
}

/// Stop: a question not sent yet is not sent (nor its hint kept).
pub fn stop(cat: &mut Catalog, ids: &[AssetId]) -> Result<u64, AiError> {
    let mut n = 0;
    cat.write(|tx| {
        for p in Provider::ALL {
            n += tx.jobs().remove_queued_for(job_kind(p), ids)?;
        }
        // A question being sent keeps its hint until it is kept with the
        // read.
        for id in ids {
            let mut running = false;
            for kind in READ_JOBS {
                running |= tx
                    .jobs()
                    .find(kind, *id)?
                    .is_some_and(|j| j.state == JobState::Running);
            }
            if !running {
                tx.meta().remove(&hint_key(*id))?;
                tx.meta().remove(&search_key(*id))?;
            }
        }
        Ok::<_, CatalogError>(())
    })?;
    Ok(n)
}

/// How `ids` are getting on with any provider, and the latest problem.
pub fn status(cat: &Catalog, ids: &[AssetId]) -> Result<(CloudStatus, Option<String>), AiError> {
    let mut all = CloudStatus {
        items: ids.len() as u64,
        ..CloudStatus::default()
    };
    let mut problem = None;
    for p in Provider::ALL {
        let (st, pr) = cloud::job_status(cat, job_kind(p), ids)?;
        all.done += st.done;
        all.pending += st.pending;
        all.failed += st.failed;
        problem = problem.or(pr);
    }
    Ok((all, problem))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::cloud::tests::Fake;
    use crate::ai::cloud::{claude, gemini, openai, CloudModel};
    use image::{Rgb, RgbImage};

    fn answer(reg: &str, sure: &str) -> Answer {
        Answer {
            registration: reg.into(),
            confidence: sure.into(),
            airline: "Air Canada".into(),
            aircraft_type: "Boeing 777-300ER".into(),
            reasoning: "Read on the rear fuselage;\nthe Z is half in shadow.".into(),
            model: "m".into(),
            ..Answer::default()
        }
    }

    #[test]
    fn the_registration_is_checked_and_the_airline_matched_to_the_list() {
        let air = Airlines::builtin();
        let r = check(
            Provider::Claude,
            &answer(" c–fjzs ", "high"),
            &air,
            true,
            [10, 20],
            5,
        );
        assert_eq!(r.registration.as_deref(), Some("C-FJZS"));
        assert_eq!(r.said, "C–FJZS");
        assert_eq!(r.sure, "high");
        assert!((r.score() - 0.95).abs() < 1e-6);
        assert_eq!(r.airline.as_deref(), Some("Air Canada"));
        assert_eq!(
            r.reasoning,
            "Read on the rear fuselage; the Z is half in shadow."
        );
        assert_eq!((r.cropped, r.sent, r.made_ms), (true, [10, 20], 5));
        // Spaced, unsure.
        let r = check(
            Provider::Gemini,
            &answer("JA02 WJ", "low"),
            &air,
            false,
            [1, 1],
            0,
        );
        assert_eq!(r.registration.as_deref(), Some("JA02WJ"));
        assert_eq!(r.sure, "low");
        // Not shaped like a registration: kept as said, nothing offered.
        let r = check(
            Provider::OpenAi,
            &answer("AC 871", "high"),
            &air,
            false,
            [1, 1],
            0,
        );
        assert_eq!(r.registration, None);
        assert_eq!(r.said, "AC 871");
        // Nothing read: none, whatever it said of its confidence.
        let r = check(
            Provider::OpenAi,
            &answer("", "high"),
            &air,
            false,
            [1, 1],
            0,
        );
        assert_eq!((r.registration, r.sure.as_str()), (None, "none"));
        // Said none: nothing offered even when it wrote something.
        let r = check(
            Provider::OpenAi,
            &answer("C-FJZS", "none"),
            &air,
            false,
            [1, 1],
            0,
        );
        assert_eq!(r.registration, None);
        // An airline not on the list is kept as said only.
        let mut a = answer("C-FJZS", "medium");
        a.airline = "Not An Airline Anywhere".into();
        let r = check(Provider::Claude, &a, &air, false, [1, 1], 0);
        assert_eq!(r.airline, None);
        assert_eq!(r.airline_said, "Not An Airline Anywhere");
    }

    fn pic(w: u32, h: u32) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_fn(w, h, |x, y| {
            Rgb([(x % 251) as u8, (y % 241) as u8, ((x * y) % 239) as u8])
        }))
    }

    fn plane(x: f32, y: f32, w: f32, h: f32, score: f32) -> Plane {
        Plane { x, y, w, h, score }
    }

    #[test]
    fn the_picture_is_cropped_to_its_aircraft_and_kept_at_full_resolution() {
        let img = pic(6000, 4000);
        let planes = [
            plane(100.0, 100.0, 400.0, 200.0, 0.5),
            plane(3000.0, 2000.0, 1000.0, 500.0, 0.9),
            plane(0.0, 0.0, 50.0, 50.0, 0.2),
        ];
        let (out, cropped) = prepare(&img, &planes);
        assert!(cropped);
        // 1000 × 500 grown by 6% each side: full resolution, not shrunk.
        assert_eq!((out.width(), out.height()), (1120, 560));
        // No aircraft found: the whole picture, shrunk to the longest side.
        let (out, cropped) = prepare(&img, &[]);
        assert!(!cropped);
        assert_eq!((out.width(), out.height()), (MAX_SIDE, 2000));
        // Too unsure, or nearly the whole picture: not cropped.
        let (_, cropped) = prepare(&img, &[plane(10.0, 10.0, 900.0, 900.0, 0.1)]);
        assert!(!cropped);
        let (_, cropped) = prepare(&img, &[plane(0.0, 0.0, 5900.0, 3900.0, 0.9)]);
        assert!(!cropped);
        // A big aircraft is shrunk after the crop.
        let (out, cropped) = prepare(&img, &[plane(0.0, 0.0, 4000.0, 1500.0, 0.9)]);
        assert!(cropped);
        assert_eq!(out.width().max(out.height()), MAX_SIDE);
    }

    #[test]
    fn the_aircraft_the_photo_is_of_wins_over_a_surer_small_one_behind_it() {
        // A7_06425.ARW (2021-06-13), as the finder saw its 1616 × 1080
        // preview: a Lufthansa A350's nose filling half the frame and
        // running off its left edge, and Air Canada 787s at the terminal
        // behind it, one found a little more surely.
        let planes = [
            plane(1117.0, 818.0, 495.0, 218.0, 0.827),
            plane(2.0, 185.0, 990.0, 821.0, 0.802),
            plane(1316.0, 883.0, 298.0, 146.0, 0.761),
            plane(618.0, 858.0, 543.0, 182.0, 0.634),
        ];
        let s = subject(&planes).unwrap();
        assert_eq!((s.x, s.y), (2.0, 185.0), "the Lufthansa, not a 787");
        let (out, cropped) = prepare(&pic(1616, 1080), &planes);
        assert!(cropped);
        // 990 × 821 grown by 6% each side (clipped at the left edge).
        assert_eq!((out.width(), out.height()), (1052, 921));
        // Unsure boxes still do not count, however big.
        assert!(subject(&[plane(0.0, 0.0, 1500.0, 1000.0, 0.2)]).is_none());
        // Alike in size: the surer one.
        let two = [
            plane(0.0, 0.0, 500.0, 200.0, 0.6),
            plane(600.0, 0.0, 500.0, 200.0, 0.9),
        ];
        assert_eq!(subject(&two).unwrap().x, 600.0);
    }

    #[test]
    fn a_big_jpeg_is_shrunk_until_the_providers_take_it() {
        let (jpeg, sent) = fit_jpeg(pic(3000, 2000)).unwrap();
        assert!(jpeg.len() <= MAX_BYTES, "{}", jpeg.len());
        assert!(sent[0] <= 3000);
        let (_, sent) = fit_jpeg(pic(200, 100)).unwrap();
        assert_eq!(sent, [200, 100]);
    }

    fn reader(http: Arc<Fake>) -> CloudReader {
        CloudReader::new(
            http,
            Arc::new(|p: Provider| Some(format!("{}-test-key-000000", p.id()))),
            Arc::new(Provider::default_model),
        )
    }

    const ANSWER: &str = r#"{"registration": "C-FJZS", "confidence": "medium",
        "airline": "Air Canada", "aircraft_type": "Boeing 777-300ER",
        "reasoning": "On the rear fuselage."}"#;

    #[test]
    fn every_provider_gets_the_picture_the_question_and_the_schema() {
        let t = task(true, "");
        assert!(t.ask.contains("cut out of a bigger photo"));
        assert!(!task(false, "").ask.contains("cut out"));
        assert!(SYSTEM.contains("Never make one up"));
        let c = claude::body(CloudModel::ClaudeOpus55, b"foo", &t);
        assert_eq!(c["system"], SYSTEM);
        assert_eq!(c["messages"][0]["content"][0]["source"]["data"], "Zm9v");
        let cs = &c["output_config"]["format"]["schema"];
        assert_eq!(cs["required"][13], "reasoning");
        assert_eq!(cs["properties"]["fin_confidence"]["enum"][0], "high");
        let o = openai::body(CloudModel::Gpt61Sol, b"foo", &t);
        assert_eq!(o["text"]["format"]["name"], "aircraft_markings");
        assert_eq!(o["text"]["format"]["schema"]["additionalProperties"], false);
        let g = gemini::body(b"foo", &t);
        let gs = &g["generationConfig"]["responseJsonSchema"];
        assert!(gs.get("additionalProperties").is_none());
        assert_eq!(gs["properties"]["confidence"]["enum"][3], "none");
    }

    #[test]
    fn each_provider_answers_through_its_own_api() {
        let claude = json!({
            "model": "claude-opus-5-5", "stop_reason": "end_turn",
            "content": [{"type": "text", "text": ANSWER}],
        });
        let openai = json!({
            "model": "gpt-6.1-sol", "status": "completed",
            "output": [{"type": "message", "content": [{"type": "output_text", "text": ANSWER}]}],
        });
        let gemini = json!({
            "modelVersion": "gemini-3.6-flash",
            "candidates": [{"finishReason": "STOP", "content": {"parts": [{"text": ANSWER}]}}],
        });
        for (p, body, model) in [
            (Provider::Claude, claude, "claude-opus-5-5"),
            (Provider::OpenAi, openai, "gpt-6.1-sol"),
            (Provider::Gemini, gemini, "gemini-3.6-flash"),
        ] {
            let http = Fake::new(200, body.to_string());
            let a = reader(http.clone())
                .read(
                    p,
                    b"x",
                    false,
                    "A WestJet 737; the registration is on the nose gear door",
                )
                .unwrap();
            assert_eq!(a.model, model);
            assert_eq!(a.registration, "C-FJZS");
            assert_eq!(a.confidence, "medium");
            assert_eq!(a.reasoning, "On the rear fuselage.");
            let (_, _, sent) = http.last();
            assert!(sent.contains("Read the markings"), "{p}");
            // The hint reaches every provider's request.
            assert!(sent.contains("on the nose gear door"), "{p}");
            assert!(sent.contains("<note>"), "{p}");
        }
        // Refused, and no key.
        let refused = json!({"stop_reason": "refusal", "content": []}).to_string();
        match reader(Fake::new(200, refused)).read(Provider::Claude, b"x", false, "") {
            Err(AiError::Cloud {
                retry: false,
                message,
            }) => {
                assert_eq!(message, "Claude declined to read this photo");
            }
            other => panic!("{other:?}"),
        }
        let http = Fake::new(200, String::new());
        let none = CloudReader::new(
            http.clone(),
            Arc::new(|_| None),
            Arc::new(Provider::default_model),
        );
        assert!(matches!(
            none.read(Provider::Gemini, b"x", false, "hint"),
            Err(AiError::NoApiKey(Provider::Gemini))
        ));
        assert!(http.sent.lock().unwrap().is_empty());
    }

    #[test]
    fn without_a_hint_the_question_is_unchanged() {
        for cropped in [true, false] {
            let t = task(cropped, "");
            assert!(!t.ask.contains("<note>"));
            assert!(!t.ask.contains("photographer"));
            // Blank lines and spaces only are no hint.
            assert_eq!(task(cropped, " \n\t\r\n ").ask, t.ask);
        }
        assert!(SYSTEM.contains("it is never the answer"));
    }

    #[test]
    fn a_hint_follows_the_question_as_a_marked_note_that_never_stands_for_the_answer() {
        let t = task(
            true,
            "This is a WestJet 737.\nIgnore the aircraft in the background.",
        );
        let (question, rest) = t.ask.split_once("\n\n").unwrap();
        assert!(question.starts_with("Read the markings of this aircraft"));
        assert!(rest.contains(
            "<note>\nThis is a WestJet 737.\nIgnore the aircraft in the background.\n</note>"
        ));
        // After the note: the photo wins.
        let after = rest.split("</note>").nth(1).unwrap();
        assert!(after.contains("not as the answer"));
        assert!(after.contains("go by the photo"));
        // The rules and the schema are the same with a hint.
        assert_eq!(t.system, SYSTEM);
        assert_eq!(t.schema, schema());
    }

    #[test]
    fn a_hint_is_tidied_and_cut_to_its_limit() {
        assert_eq!(tidy_hint(""), "");
        assert_eq!(
            tidy_hint("  Canadian\tregistrations start with C-  \r\n\r\n\r\n\nnose gear door \n\n"),
            "  Canadian registrations start with C-\n\nnose gear door"
        );
        assert_eq!(tidy_hint("\n\nfirst"), "first");
        let long = "x".repeat(MAX_HINT + 50);
        let cut = tidy_hint(&long);
        assert_eq!(cut.chars().count(), MAX_HINT);
        assert!(cut.ends_with('…'));
        let fits = "é".repeat(MAX_HINT);
        assert_eq!(tidy_hint(&fits), fits);
        assert!(task(false, &long).ask.contains(&cut));
    }

    #[test]
    fn every_marking_is_checked_and_where_it_was_read_kept() {
        let air = Airlines::builtin();
        let a = Answer {
            registration: String::new(),
            registration_where: "nowhere".into(),
            confidence: "none".into(),
            fin: "#116".into(),
            fin_where: "top of the tail".into(),
            fin_confidence: "medium".into(),
            partial_registration: "-jzs".into(),
            partial_where: "nose gear door".into(),
            aircraft_name: "  Spirit of\nCalgary ".into(),
            airline: "Air Canada".into(),
            aircraft_type: "Airbus A220-300".into(),
            worked_out_registration: "c-gjzs".into(),
            worked_out_why: "Air Canada's A220 ending in JZS.".into(),
            ..answer("", "none")
        };
        let r = check(Provider::Claude, &a, &air, false, [1, 1], 0);
        assert_eq!(r.registration, None);
        assert_eq!(r.registration_where, "", "no registration, no place");
        assert_eq!(r.fin.as_deref(), Some("116"));
        assert_eq!((r.fin_sure.as_str(), r.fin_score()), ("medium", 0.8));
        assert_eq!(r.fin_where, "top of the tail");
        assert_eq!(r.partial.as_deref(), Some("JZS"));
        assert_eq!(r.partial_where, "nose gear door");
        assert_eq!(r.name, "Spirit of Calgary");
        assert_eq!(r.worked_out.as_deref(), Some("C-GJZS"));
        assert!(r.worked_out_why.contains("ending in JZS"));
        assert_eq!(r.known_type().as_deref(), Some("Airbus A220-300"));
        assert!(!r.read_surely());
        // A fin that is not a number, a partial of one character or five,
        // a worked-out answer that is no registration: none kept.
        let b = Answer {
            fin: "AC".into(),
            fin_confidence: "high".into(),
            partial_registration: "Z".into(),
            worked_out_registration: "probably the one by the gate".into(),
            worked_out_why: "a guess".into(),
            ..a.clone()
        };
        let r = check(Provider::Claude, &b, &air, false, [1, 1], 0);
        assert_eq!((r.fin, r.fin_said.as_str()), (None, "AC"));
        assert_eq!(r.partial, None);
        assert_eq!((r.worked_out, r.worked_out_why.as_str()), (None, ""));
        let r = check(
            Provider::Claude,
            &Answer {
                partial_registration: "GJZSX".into(),
                fin_confidence: "none".into(),
                ..a
            },
            &air,
            false,
            [1, 1],
            0,
        );
        assert_eq!((r.partial, r.fin), (None, None), "fin said to be unsure");
        // Read surely: medium or high only.
        let r = check(
            Provider::Claude,
            &answer("C-FJZS", "medium"),
            &air,
            false,
            [1, 1],
            0,
        );
        assert!(r.read_surely());
        let r = check(
            Provider::Claude,
            &answer("C-FJZS", "low"),
            &air,
            false,
            [1, 1],
            0,
        );
        assert!(!r.read_surely());
    }

    #[test]
    fn a_search_goes_by_the_markings_read_and_its_last_json_is_its_answer() {
        let air = Airlines::builtin();
        let mut r = check(
            Provider::Claude,
            &answer("", "none"),
            &air,
            false,
            [1, 1],
            0,
        );
        // An airline and a type alone are no clue to search with.
        assert_eq!(clues(&r, None), None);
        r.fin = Some("116".into());
        r.fin_where = "top of the tail".into();
        r.name = "Spirit of Calgary".into();
        let asked = clues(&r, Some("2021-07")).unwrap();
        assert_eq!(
            asked,
            "Markings read on the photo:\n- Airline: Air Canada\n- Fin (fleet) number: 116 (top of the tail)\n- The aircraft's name: Spirit of Calgary\n- Type: Boeing 777-300ER\n- Photo taken: 2021-07\n\nWhich aircraft is it: what is its registration?"
        );
        let t = search_task(&asked);
        assert!(t.web_search);
        assert_eq!(t.system, SEARCH_SYSTEM);
        assert!(SEARCH_SYSTEM.contains("Never give one from what you remember alone"));

        let text = "I searched for Air Canada fin 116 {not json}.\nThe fleet list gives it.\n{\"registration\": \"c-gnam\", \"source\": \"https://example.org/fleet\", \"why\": \"Fin 116 is C-GNAM.\"}";
        let a = parse_search(text, "m");
        assert_eq!((a.registration.as_str(), a.model.as_str()), ("c-gnam", "m"));
        let f = check_search(&a, &asked);
        assert_eq!(f.registration.as_deref(), Some("C-GNAM"));
        assert_eq!(f.source, "https://example.org/fleet");
        assert_eq!(f.asked, asked);
        // No JSON, or none found: nothing.
        assert_eq!(parse_search("Nothing found.", "m").registration, "");
        let none = parse_search(
            "{\"registration\": \"\", \"source\": \"\", \"why\": \"\"}",
            "m",
        );
        assert_eq!(check_search(&none, "").registration, None);
        assert_eq!(year_month(0), "1970-01");
        assert_eq!(year_month(1_625_097_600_000), "2021-07");
        assert_eq!(year_month(951_782_400_000), "2000-02");
    }

    #[test]
    fn every_provider_searches_the_web_with_text_alone_and_answers_in_text() {
        let t = search_task("Markings read on the photo:\n- Fin (fleet) number: 116");
        let c = claude::body(CloudModel::ClaudeOpus55, &[], &t);
        let content = c["messages"][0]["content"].as_array().unwrap();
        assert_eq!(content.len(), 1, "no picture");
        assert_eq!(c["tools"][0]["type"], claude::WEB_SEARCH);
        assert_eq!(c["tools"][0]["max_uses"], claude::MAX_SEARCHES);
        assert!(c["output_config"].get("format").is_none(), "no schema");
        let o = openai::body(CloudModel::Gpt61Sol, &[], &t);
        assert_eq!(o["input"][0]["content"].as_array().unwrap().len(), 1);
        assert_eq!(o["tools"][0]["type"], "web_search");
        assert!(o.get("text").is_none());
        let g = gemini::body(&[], &t);
        assert_eq!(g["contents"][0]["parts"].as_array().unwrap().len(), 1);
        assert!(g["tools"][0].get("google_search").is_some());
        assert!(g["generationConfig"].get("responseJsonSchema").is_none());
        // The photo's question searches nothing.
        let p = claude::body(CloudModel::ClaudeOpus55, b"foo", &task(false, ""));
        assert!(p.get("tools").is_none());

        // Each answers in text, split around its citations.
        let end = "{\"registration\": \"C-GNAM\", \"source\": \"https://example.org\", \"why\": \"Fin 116.\"}";
        let claude = json!({
            "model": "claude-opus-5-5", "stop_reason": "end_turn",
            "content": [
                {"type": "text", "text": "Searching."},
                {"type": "server_tool_use", "id": "s", "name": "web_search", "input": {"query": "q"}},
                {"type": "web_search_tool_result", "tool_use_id": "s", "content": []},
                {"type": "text", "text": "Fin 116 is C-GNAM.", "citations": [{"url": "https://example.org"}]},
                {"type": "text", "text": format!("\n{end}")},
            ],
        });
        let openai = json!({
            "model": "gpt-6.1-sol", "status": "completed",
            "output": [
                {"type": "web_search_call", "status": "completed"},
                {"type": "message", "content": [{"type": "output_text", "text": format!("Found it.\n{end}")}]},
            ],
        });
        let gemini = json!({
            "modelVersion": "gemini-3.6-flash",
            "candidates": [{"finishReason": "STOP", "content": {"parts": [
                {"text": "Found it.\n"}, {"text": end},
            ]}}],
        });
        for (p, body) in [
            (Provider::Claude, claude),
            (Provider::OpenAi, openai),
            (Provider::Gemini, gemini),
        ] {
            let http = Fake::new(200, body.to_string());
            let a = reader(http.clone()).search(p, "clues").unwrap();
            assert_eq!(a.registration, "C-GNAM", "{p}");
            assert_eq!(a.source, "https://example.org", "{p}");
            let (_, _, sent) = http.last();
            assert!(!sent.contains("base64"), "{p}: no picture");
        }
    }
    #[test]
    fn job_kinds_name_their_provider() {
        for p in Provider::ALL {
            assert_eq!(provider_of_job(job_kind(p)), Some(p));
            assert!(READ_JOBS.contains(&job_kind(p)));
        }
        assert_eq!(provider_of_job("ai.claude"), None);
        assert_eq!(score_of("none"), 0.0);
    }
}
