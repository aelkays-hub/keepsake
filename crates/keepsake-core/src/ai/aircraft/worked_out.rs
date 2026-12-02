//! Read aircraft with AI (ADR-061): registrations worked out from what an
//! AI read on a photo when no registration was read on it.
//!
//! - **The AI's own** ([`By::Ai`]): it may name the registration it worked
//!   out from the fin, the partial registration or the name with what it
//!   knows of the fleet, kept apart from what it read.
//! - **A partial registration** ([`By::Partial`]): the last two to four
//!   characters painted on their own (a nose gear door), matched against
//!   the registrations Keepsake knows for the airline: the fin table, the
//!   national registers' owners, and photos tagged with that airline.
//! - **The aircraft's name** ([`By::Name`]): the registration of photos
//!   tagged with that name (`Aircraft|Name|…`).
//! - **A search of the web** ([`By::Online`]), made by the AI when asked.
//!
//! None is ever offered ticked on its word alone: the review window looks
//! each up like a registration read and ticks it only when it is the one
//! answer and its looked-up airline and type are what the photo shows.

use std::collections::BTreeSet;

use super::marks::Confidence;
use super::scan::{ReviewItem, TAG_PARENT};
use crate::ai::AiError;
use crate::catalog::{AssetId, Catalog, TagPath};

/// The most registrations a partial registration or a name is offered as;
/// more fit: none.
pub const MAX_FITS: usize = 5;

/// Where a registration worked out came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// The AI worked it out (what it read, with what it knows).
    Ai,
    /// The partial registration read, matched to a known registration.
    Partial,
    /// The aircraft's name, matched to photos tagged with it.
    Name,
    /// The AI's search of the web.
    Online,
}

impl By {
    /// As sent to the review window.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ai => "ai",
            Self::Partial => "partial",
            Self::Name => "name",
            Self::Online => "online",
        }
    }
}

/// A registration worked out for a photo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkedOut {
    pub registration: String,
    pub by: By,
    /// What it was worked out from: the partial registration (`ZS`), the
    /// name, the page found; the AI's words for its own.
    pub detail: String,
    /// The only registration this way gave (a partial registration or a
    /// name that fits several gives each, not alone).
    pub alone: bool,
}

/// The airlines `item` shows: read at `conf`, named by the AI, or its
/// `Aircraft|Airline|…` keywords.
pub fn airlines(
    cat: &Catalog,
    item: &ReviewItem,
    conf: &Confidence,
) -> Result<Vec<String>, AiError> {
    let mut out = item.candidates.at(conf).airlines;
    if let Some(a) = item
        .candidates
        .cloud
        .as_ref()
        .and_then(|c| c.airline.clone())
    {
        if !out.contains(&a) {
            out.push(a);
        }
    }
    for a in super::fins::tagged_airlines(cat, item.asset)? {
        if !out.contains(&a) {
            out.push(a);
        }
    }
    Ok(out)
}

/// `registration`'s letters and digits (`C-FJZS` → `CFJZS`).
fn compact(registration: &str) -> String {
    registration
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_uppercase()
}

/// The registrations of `airlines` Keepsake knows that end with `partial`
/// (letters and digits, `ZS`): from the fin table, the national registers'
/// owners and photos tagged with the airline (and not `skip`, the photo
/// itself). Sorted.
pub fn partial_fits(
    cat: &Catalog,
    partial: &str,
    airlines: &[String],
    skip: AssetId,
) -> Result<Vec<String>, AiError> {
    let partial = compact(partial);
    let mut known = BTreeSet::new();
    if partial.len() < 2 || airlines.is_empty() {
        return Ok(Vec::new());
    }
    let fits = |r: &str| compact(r).ends_with(&partial);
    for row in cat.read(|tx| tx.ai().fins_all())? {
        if airlines.contains(&row.airline) && fits(&row.registration) {
            known.insert(row.registration);
        }
    }
    for airline in airlines {
        known.extend(cat.read(|tx| tx.ai().register_ending(airline, &partial, 50))?);
        let tag = TagPath::new([TAG_PARENT, "Airline", airline.as_str()])?;
        for asset in cat.read(|tx| tx.tags().assets_with(&tag))? {
            if asset == skip {
                continue;
            }
            known.extend(
                registrations_of(cat, asset)?
                    .into_iter()
                    .filter(|r| fits(r)),
            );
        }
    }
    Ok(known.into_iter().collect())
}

/// The registrations of photos tagged with the aircraft's name `name`
/// (`Aircraft|Name|…`), other than `skip`. Sorted.
pub fn name_fits(cat: &Catalog, name: &str, skip: AssetId) -> Result<Vec<String>, AiError> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(Vec::new());
    }
    let tag = TagPath::new([TAG_PARENT, "Name", keyword_name(name).as_str()])?;
    let mut known = BTreeSet::new();
    for asset in cat.read(|tx| tx.tags().assets_with(&tag))? {
        if asset != skip {
            known.extend(registrations_of(cat, asset)?);
        }
    }
    Ok(known.into_iter().collect())
}

/// A name as an `Aircraft|Name|…` keyword's last part (no `/` or `|`).
pub fn keyword_name(name: &str) -> String {
    name.trim().replace(['/', '|'], "-")
}

/// The `Aircraft|Registration|…` keywords of `asset`.
fn registrations_of(cat: &Catalog, asset: AssetId) -> Result<Vec<String>, AiError> {
    Ok(cat
        .read(|tx| tx.tags().for_asset(asset))?
        .into_iter()
        .map(|t| t.path.segments().to_vec())
        .filter(|s| s.len() == 3 && s[0] == TAG_PARENT && s[1] == "Registration")
        .map(|mut s| s.remove(2))
        .collect())
}

/// Every registration worked out for `item` from what an AI read on it
/// (none when it has no AI read, or a registration was read at `conf`):
/// the AI's own, then those its partial registration and its name fit, then
/// the web search's.
pub fn offers(
    cat: &Catalog,
    item: &ReviewItem,
    conf: &Confidence,
) -> Result<Vec<WorkedOut>, AiError> {
    let Some(read) = &item.candidates.cloud else {
        return Ok(Vec::new());
    };
    if !item.candidates.at(conf).registrations.is_empty() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    if let Some(r) = &read.worked_out {
        out.push(WorkedOut {
            registration: r.clone(),
            by: By::Ai,
            detail: read.worked_out_why.clone(),
            alone: true,
        });
    }
    let mut fitting = |fits: Vec<String>, by: By, detail: &str| {
        if fits.len() <= MAX_FITS {
            let alone = fits.len() == 1;
            for registration in fits {
                out.push(WorkedOut {
                    registration,
                    by,
                    detail: detail.to_owned(),
                    alone,
                });
            }
        }
    };
    if let Some(p) = &read.partial {
        let airlines = airlines(cat, item, conf)?;
        fitting(partial_fits(cat, p, &airlines, item.asset)?, By::Partial, p);
    }
    if !read.name.is_empty() {
        fitting(
            name_fits(cat, &read.name, item.asset)?,
            By::Name,
            &read.name,
        );
    }
    if let Some(r) = read.online.as_ref().and_then(|o| o.registration.clone()) {
        let source = read
            .online
            .as_ref()
            .map(|o| o.source.clone())
            .unwrap_or_default();
        out.push(WorkedOut {
            registration: r,
            by: By::Online,
            detail: source,
            alone: true,
        });
    }
    Ok(out)
}
