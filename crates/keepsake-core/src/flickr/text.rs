//! The title and description the upload window suggests for an aircraft
//! photo (ADR-046, addition), from the photo's own aircraft keywords:
//!
//! - Title: `Air Canada - C-FDUY` (the registration alone without an
//!   airline). Photos without a registration keep their file name.
//! - Description: `Flight AC409 from YUL to YYZ on Air Canada using Airbus
//!   A220-300 with registration C-FDUY.`, leaving out what the photo lacks
//!   (`Air Canada Airbus A220-300, registration C-FDUY.` without a flight).
//!   The photo's comment follows, after a blank line.
//!
//! Only the user's own keywords count (typed, imported or accepted), as for
//! the tags. Where a photo has more than one keyword of a kind, the first
//! (in the catalog's order) is used.

use crate::ai::aircraft::scan::TAG_PARENT;
use crate::catalog::{AssetTag, TagSource};

/// The photo's aircraft keywords that the title and description use.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Aircraft {
    pub registration: Option<String>,
    pub airline: Option<String>,
    pub aircraft_type: Option<String>,
    pub flight: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl Aircraft {
    /// From the photo's keywords (`Aircraft|<kind>|<name>`).
    pub fn of(keywords: &[AssetTag]) -> Self {
        let mut a = Self::default();
        for t in keywords.iter().filter(|t| t.source == TagSource::User) {
            let s = t.path.segments();
            if s.len() != 3 || s[0] != TAG_PARENT {
                continue;
            }
            let name = s[2].trim();
            if name.is_empty() {
                continue;
            }
            let slot = match s[1].as_str() {
                "Registration" => &mut a.registration,
                "Airline" => &mut a.airline,
                "Type" => &mut a.aircraft_type,
                "Flight" => &mut a.flight,
                "From" => &mut a.from,
                "To" => &mut a.to,
                _ => continue,
            };
            if slot.is_none() {
                *slot = Some(name.to_owned());
            }
        }
        a
    }

    /// `Air Canada - C-FDUY`, or the registration alone; `None` without one.
    pub fn title(&self) -> Option<String> {
        let reg = self.registration.as_deref()?;
        Some(match self.airline.as_deref() {
            Some(airline) => format!("{airline} - {reg}"),
            None => reg.to_owned(),
        })
    }

    /// The sentence describing the shot; `None` with nothing to say.
    pub fn description(&self) -> Option<String> {
        let mut route = String::new();
        if let Some(f) = &self.flight {
            route.push_str(&format!("Flight {f}"));
        }
        if let Some(from) = &self.from {
            route.push_str(if route.is_empty() { "From " } else { " from " });
            route.push_str(from);
        }
        if let Some(to) = &self.to {
            route.push_str(if route.is_empty() { "To " } else { " to " });
            route.push_str(to);
        }
        if !route.is_empty() {
            let mut s = route;
            if let Some(a) = &self.airline {
                s.push_str(&format!(" on {a}"));
            }
            if let Some(t) = &self.aircraft_type {
                s.push_str(&format!(" using {t}"));
            }
            if let Some(r) = &self.registration {
                s.push_str(&format!(" with registration {r}"));
            }
            s.push('.');
            return Some(s);
        }
        let subject = [&self.airline, &self.aircraft_type]
            .into_iter()
            .flatten()
            .cloned()
            .collect::<Vec<_>>()
            .join(" ");
        match (subject.is_empty(), &self.registration) {
            (false, Some(r)) => Some(format!("{subject}, registration {r}.")),
            (false, None) => Some(format!("{subject}.")),
            (true, Some(r)) => Some(format!("Registration {r}.")),
            (true, None) => None,
        }
    }
}

/// The description to suggest: the sentence about the aircraft, the one
/// about where it was taken ([`crate::geotag::Told::sentence`]), then the
/// photo's comment (either alone when the other is empty).
pub fn description(aircraft: &Aircraft, place: Option<String>, comment: &str) -> String {
    let about = [aircraft.description(), place]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    [about, comment.trim().to_owned()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::TagPath;

    fn kw(paths: &[&str]) -> Vec<AssetTag> {
        paths
            .iter()
            .map(|p| AssetTag::user(TagPath::parse_lightroom(p).unwrap()))
            .collect()
    }

    const FULL: [&str; 6] = [
        "Aircraft|Flight|AC409",
        "Aircraft|From|YUL",
        "Aircraft|To|YYZ",
        "Aircraft|Airline|Air Canada",
        "Aircraft|Type|Airbus A220-300",
        "Aircraft|Registration|C-FDUY",
    ];

    #[test]
    fn a_full_flight_reads_as_one_sentence() {
        let a = Aircraft::of(&kw(&FULL));
        assert_eq!(
            a.description().as_deref(),
            Some(
                "Flight AC409 from YUL to YYZ on Air Canada using Airbus A220-300 \
                 with registration C-FDUY."
            )
        );
        assert_eq!(a.title().as_deref(), Some("Air Canada - C-FDUY"));
    }

    #[test]
    fn what_a_photo_lacks_is_left_out() {
        let no_flight = Aircraft::of(&kw(&FULL[3..]));
        assert_eq!(
            no_flight.description().as_deref(),
            Some("Air Canada Airbus A220-300, registration C-FDUY.")
        );
        let route_only = Aircraft::of(&kw(&["Aircraft|From|YUL", "Aircraft|To|YYZ"]));
        assert_eq!(
            route_only.description().as_deref(),
            Some("From YUL to YYZ.")
        );
        assert_eq!(route_only.title(), None, "no registration: the file name");
        let reg = Aircraft::of(&kw(&["Aircraft|Registration|C-FDUY"]));
        assert_eq!(reg.description().as_deref(), Some("Registration C-FDUY."));
        assert_eq!(reg.title().as_deref(), Some("C-FDUY"));
        let type_only = Aircraft::of(&kw(&["Aircraft|Type|Boeing 777"]));
        assert_eq!(type_only.description().as_deref(), Some("Boeing 777."));
        let none = Aircraft::of(&kw(&["Dog", "Places|Toronto"]));
        assert_eq!(none, Aircraft::default());
        assert_eq!(none.description(), None);
    }

    #[test]
    fn only_the_users_keywords_count_and_the_first_of_a_kind() {
        let mut k = kw(&[
            "Aircraft|Registration|C-FDUY",
            "Aircraft|Registration|C-GKWJ",
        ]);
        k.push(AssetTag {
            path: TagPath::parse_lightroom("Aircraft|Airline|EgyptAir").unwrap(),
            source: TagSource::Ai,
            confidence: Some(0.9),
        });
        let a = Aircraft::of(&k);
        assert_eq!(a.registration.as_deref(), Some("C-FDUY"));
        assert_eq!(a.airline, None, "an AI suggestion is not the user's");
    }

    #[test]
    fn the_comment_follows_the_sentence() {
        let a = Aircraft::of(&kw(&["Aircraft|Registration|C-FDUY"]));
        assert_eq!(
            description(&a, None, "  Evening light  "),
            "Registration C-FDUY.\n\nEvening light"
        );
        let at = Some("Taken in Toronto.".to_owned());
        assert_eq!(
            description(&a, at.clone(), "Hi"),
            "Registration C-FDUY. Taken in Toronto.\n\nHi"
        );
        assert_eq!(
            description(&Aircraft::default(), at, ""),
            "Taken in Toronto."
        );
        assert_eq!(description(&a, None, ""), "Registration C-FDUY.");
        assert_eq!(description(&Aircraft::default(), None, "Hi"), "Hi");
        assert_eq!(description(&Aircraft::default(), None, ""), "");
    }
}
