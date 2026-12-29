//! The sidebar's tree by subject (ADR-091): the photos and videos that show
//! no aircraft and no people, by what they show, then by year and month.
//!
//! What is left out has a tree of its own: aircraft photos (as the aircraft
//! report counts them) and photos of people (a face, a People keyword, or
//! an AI tag for people that is sure).
//!
//! An item is under
//! - the subjects the user gave it as keywords, when there are any: the
//!   user's own win over the AI's, also over a face or an aircraft the AI
//!   saw. An animal named like a person (`People|monkey`, as naming its
//!   face gives) is such a subject too ([`ANIMAL_NAMES`]);
//! - else every subject the on-device AI is sure of ([`MIN_PROB`]);
//! - else, when the AI only guessed, **Not sure**, by the guess;
//! - else **No subject yet**.
//!
//! The user's other top keywords have a group of their own, beside these.
//! Each node's count is exactly what the library's search finds for it: the
//! `subject` filter uses the same SQL ([`filter`]).
//!
//! Read-only: no media file is read.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};

use super::aircraft_report::{aircraft_tag_ids_sql, AIRCRAFT_KEYWORDS};
use super::name_tree::{self, Day, NameTreeNode, NameTreeYear};
use super::tags::{Tags, PATHS_CTE};
use crate::ai::labels::MIN_PROB;
use crate::catalog::error::CatalogError;
use crate::catalog::AssetId;
use crate::metadata::PEOPLE_TAG;

/// The groups and the tags of the built-in list in each, as shown.
pub const GROUPS: &[(&str, &[&str])] = &[
    (
        "Animals",
        &[
            "Bird", "Cat", "Cow", "Dog", "Fish", "Horse", "Insect", "Sheep", "Squirrel",
            "Wildlife", "Zoo",
        ],
    ),
    (
        "Buildings & places",
        &[
            "Airport",
            "Bridge",
            "Building",
            "Castle",
            "Church",
            "Cityscape",
            "House",
            "Interior",
            "Kitchen",
            "Monument",
            "Mosque",
            "Museum",
            "Playground",
            "Restaurant",
            "Shop",
            "Stadium",
            "Street",
        ],
    ),
    (
        "Close-ups, night & aerial",
        &["Aerial view", "Black and white", "Macro", "Night"],
    ),
    (
        "Events",
        &[
            "Birthday",
            "Christmas",
            "Concert",
            "Dancing",
            "Fireworks",
            "Graduation",
            "Halloween",
            "Party",
            "Wedding",
        ],
    ),
    (
        "Food & drink",
        &["Barbecue", "Dessert", "Drink", "Food", "Fruit", "Pizza"],
    ),
    (
        "Nature",
        &[
            "Cave",
            "Desert",
            "Field",
            "Flower",
            "Forest",
            "Garden",
            "Hills",
            "Landscape",
            "Mountain",
            "Snow",
            "Tree",
            "Waterfall",
        ],
    ),
    ("Sky & weather", &["Moon", "Rain", "Sky", "Sunset"]),
    (
        "Sport & outdoors",
        &[
            "Basketball",
            "Camping",
            "Climbing",
            "Fishing",
            "Football",
            "Golf",
            "Hiking",
            "Running",
            "Skiing",
            "Sport",
            "Surfing",
            "Swimming",
            "Tennis",
        ],
    ),
    (
        "Things & papers",
        &[
            "Art",
            "Book",
            "Coin",
            "Computer",
            "Document",
            "Map",
            "Musical instrument",
            "Phone",
            "Screenshot",
            "Sign",
            "Toy",
        ],
    ),
    (
        "Transport",
        &[
            "Bicycle",
            "Boat",
            "Bus",
            "Car",
            "Helicopter",
            "Motorcycle",
            "Road",
            "Train",
            "Vehicle interior",
        ],
    ),
    ("Water", &["Beach", "Lake", "River", "Sea", "Underwater"]),
];

/// The tags of the built-in list that say there are people.
pub const PEOPLE: &[&str] = &[
    PEOPLE_TAG,
    "Baby",
    "Child",
    "Crowd",
    "Group photo",
    "Police",
    "Portrait",
    "Selfie",
];

/// Names under `People` that say an animal, not a person, and the subject
/// each is. Only words hardly used as somebody's name: no Fox, Wolf or
/// Robin. The names of the Animals group count as well.
const ANIMAL_NAMES: &[(&str, &str)] = &[
    ("Animal", "Wildlife"),
    ("Animals", "Wildlife"),
    ("Ape", "Wildlife"),
    ("Apes", "Wildlife"),
    ("Bird", "Bird"),
    ("Birds", "Bird"),
    ("Camel", "Wildlife"),
    ("Camels", "Wildlife"),
    ("Cat", "Cat"),
    ("Cats", "Cat"),
    ("Cow", "Cow"),
    ("Cows", "Cow"),
    ("Deer", "Wildlife"),
    ("Dog", "Dog"),
    ("Dogs", "Dog"),
    ("Elephant", "Wildlife"),
    ("Elephants", "Wildlife"),
    ("Fish", "Fish"),
    ("Giraffe", "Wildlife"),
    ("Giraffes", "Wildlife"),
    ("Goat", "Wildlife"),
    ("Goats", "Wildlife"),
    ("Gorilla", "Wildlife"),
    ("Gorillas", "Wildlife"),
    ("Horse", "Horse"),
    ("Horses", "Horse"),
    ("Insect", "Insect"),
    ("Kitten", "Cat"),
    ("Lion", "Wildlife"),
    ("Lions", "Wildlife"),
    ("Monkey", "Wildlife"),
    ("Monkeys", "Wildlife"),
    ("Puppy", "Dog"),
    ("Rabbit", "Wildlife"),
    ("Rabbits", "Wildlife"),
    ("Sheep", "Sheep"),
    ("Squirrel", "Squirrel"),
    ("Squirrels", "Squirrel"),
    ("Tiger", "Wildlife"),
    ("Tigers", "Wildlife"),
    ("Wildlife", "Wildlife"),
    ("Zebra", "Wildlife"),
    ("Zebras", "Wildlife"),
    ("Zoo", "Zoo"),
];

/// The user's own top keywords that are none of the subjects.
pub const OWN_KEYWORDS: &str = "My keywords";
pub const NOT_SURE: &str = "Not sure";
pub const NO_SUBJECT: &str = "No subject yet";

/// The keyword new tags of an online AI are put under (ADR-034).
const CLOUD_KEYWORDS: &str = "AI";

/// Where a photo was taken (`Place|City|Toronto`), not what it shows.
const PLACE_KEYWORDS: &str = "Place";

/// One group of the tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubjectGroup {
    pub name: String,
    /// Each once, also when under several of its subjects.
    pub photos: u64,
    /// Its subjects that hold any photo, A to Z.
    pub subjects: Vec<NameTreeNode>,
    /// Of a group without subjects (No subject yet): its years.
    pub years: Vec<NameTreeYear>,
    /// Every subject it can hold (none for the last three groups).
    pub all: Vec<String>,
}

/// `('Bird'),('Cat')`: names of this file only, none with a quote.
fn values(names: impl Iterator<Item = &'static str>) -> String {
    names
        .map(|n| format!("('{n}')"))
        .collect::<Vec<_>>()
        .join(",")
}

/// Which items a query looks at: a node's own are few, the library's are not.
const ALL_ITEMS: &str = "SELECT id FROM assets";

/// The queries the tree and the search share, over the items `cand` finds
/// (it may use `kinds`), each as a table of `(asset_id, name)`: `placed`
/// (subjects), `mine` (other keywords), `unsure`, and `none_` (no name).
fn cte(cand: &str) -> String {
    let subjects = values(GROUPS.iter().flat_map(|(_, s)| s.iter().copied()));
    let people = values(PEOPLE.iter().copied());
    let animals = ANIMAL_NAMES
        .iter()
        .map(|(n, s)| format!("('{PEOPLE_TAG}|{n}','{s}')"))
        .collect::<Vec<_>>()
        .join(",");
    let min = f64::from(MIN_PROB);
    let aircraft = aircraft_tag_ids_sql();
    format!(
        "{PATHS_CTE},
         subjects(name) AS (VALUES {subjects}),
         people(name) AS (VALUES {people}),
         animals(path, name) AS (VALUES {animals}),
         animal_tags(id, name) AS MATERIALIZED (
           SELECT t.id, n.name FROM animals n
             JOIN tag_paths t ON t.path = n.path COLLATE NOCASE),
         tops(id, name) AS MATERIALIZED (
           SELECT id, substr(path, 1, instr(path || '|', '|') - 1) FROM tag_paths),
         -- What each tag says: 1 aircraft, 2 people, 4 a subject.
         known(id, kind, name) AS MATERIALIZED (
           SELECT id, 1, '' FROM ({aircraft})
           UNION ALL
           SELECT t.id, 2, '{PEOPLE_TAG}' FROM people p
             JOIN tops t ON t.name = p.name COLLATE NOCASE
            WHERE t.id NOT IN (SELECT id FROM animal_tags)
           UNION ALL
           SELECT id, 4, name FROM animal_tags
           UNION ALL
           SELECT t.id, 4, s.name FROM subjects s JOIN tops t ON t.name = s.name COLLATE NOCASE),
         -- And 8, any other keyword.
         kinds(id, kind, name) AS MATERIALIZED (
           SELECT * FROM known
           UNION ALL
           SELECT id, 8, name FROM tops
            WHERE id NOT IN (SELECT id FROM known)
              AND name COLLATE NOCASE NOT IN ('{AIRCRAFT_KEYWORDS}', '{CLOUD_KEYWORDS}', '{PLACE_KEYWORDS}')),
         cand(asset_id) AS MATERIALIZED ({cand}),
         -- Of each item. The user says: of aircraft or people (`other`), a
         -- subject (`own`), another keyword (`more`). The AI: it sees
         -- aircraft or people, is sure of a subject, or has any guess.
         marks(asset_id, other, own, more, seen, sure, guess) AS MATERIALIZED (
           SELECT c.asset_id,
                  ifnull(max(at.source = 'user' AND k.kind < 4), 0),
                  ifnull(max(at.source = 'user' AND k.kind = 4), 0),
                  ifnull(max(at.source = 'user' AND k.kind = 8), 0),
                  ifnull(max(at.source = 'ai' AND (k.kind = 1
                             OR k.kind = 2 AND at.confidence >= {min})), 0)
                    OR EXISTS (SELECT 1 FROM faces f
                                WHERE f.asset_id = c.asset_id AND f.state <> 'hidden'),
                  ifnull(max(at.source = 'ai' AND k.kind = 4 AND at.confidence >= {min}), 0),
                  ifnull(max(at.source = 'ai' AND k.kind < 8), 0)
             FROM cand c
             LEFT JOIN asset_tags at ON at.asset_id = c.asset_id
             LEFT JOIN kinds k ON k.id = at.tag_id
            GROUP BY c.asset_id),
         placed(asset_id, name) AS (
           SELECT m.asset_id, k.name FROM marks m
             CROSS JOIN asset_tags at ON at.asset_id = m.asset_id
             JOIN kinds k ON k.id = at.tag_id AND k.kind = 4
            WHERE NOT m.other
              AND (at.source = 'user'
                   OR at.confidence >= {min} AND NOT m.own AND NOT m.seen)),
         mine(asset_id, name) AS (
           SELECT m.asset_id, k.name FROM marks m
             CROSS JOIN asset_tags at ON at.asset_id = m.asset_id
             JOIN kinds k ON k.id = at.tag_id AND k.kind = 8
            WHERE at.source = 'user' AND NOT m.other AND (m.own OR NOT m.seen)),
         unsure(asset_id, name) AS (
           SELECT m.asset_id, k.name FROM marks m
             CROSS JOIN asset_tags at ON at.asset_id = m.asset_id
             JOIN kinds k ON k.id = at.tag_id AND k.kind IN (2, 4)
            WHERE at.source = 'ai' AND NOT m.other AND NOT m.own AND NOT m.seen AND NOT m.sure),
         none_(asset_id, name) AS (
           SELECT asset_id, '' FROM marks
            WHERE NOT other AND NOT own AND NOT more AND NOT seen AND NOT guess)"
    )
}

/// What finds a node's items, as `a.id IN (…)`, and the names it asks for.
/// `path` is the node's: `Animals`, `Animals|Cat`, `Not sure|Car`,
/// `No subject yet`.
pub(crate) fn filter(path: &str) -> Result<(String, Vec<String>), CatalogError> {
    let (group, subject) = match path.split_once('|') {
        Some((g, s)) => (g, Some(s)),
        None => (path, None),
    };
    let unknown = || CatalogError::Invalid(format!("no such subject: {path}"));
    let (from, names): (&str, Vec<String>) = match group {
        NOT_SURE => ("unsure", subject.map(str::to_owned).into_iter().collect()),
        OWN_KEYWORDS => ("mine", subject.map(str::to_owned).into_iter().collect()),
        NO_SUBJECT if subject.is_none() => ("none_", Vec::new()),
        _ => {
            let (_, all) = GROUPS
                .iter()
                .find(|(g, _)| *g == group)
                .ok_or_else(unknown)?;
            let names = match subject {
                Some(s) if all.contains(&s) => vec![s.to_owned()],
                Some(_) => return Err(unknown()),
                None => all.iter().map(|s| (*s).to_owned()).collect(),
            };
            ("placed", names)
        }
    };
    // Asked for twice: to find the items to look at, then of each.
    let asked = vec!["?"; names.len()].join(",");
    let named = |and: &str| {
        if names.is_empty() {
            String::new()
        } else {
            format!(" {and} name IN ({asked})")
        }
    };
    let of_kind = |kind: &str| {
        format!(
            "SELECT DISTINCT at.asset_id FROM kinds k
               CROSS JOIN asset_tags at ON at.tag_id = k.id
              WHERE k.kind {kind}{}",
            named("AND")
        )
    };
    let cand = match from {
        "placed" => of_kind("= 4"),
        "mine" => of_kind("= 8"),
        "unsure" => of_kind("IN (2, 4)"),
        _ => ALL_ITEMS.to_owned(),
    };
    let sql = format!(
        "a.id IN ({} SELECT asset_id FROM {from}{})",
        cte(&cand),
        named("WHERE")
    );
    Ok((sql, [names.clone(), names].concat()))
}

impl<M> Tags<'_, M> {
    /// The items that show no aircraft and no people, by subject: the
    /// groups A to Z, then the user's other keywords, Not sure and No
    /// subject yet. A group that holds nothing is there too, with its
    /// names.
    pub fn subject_tree(&self) -> Result<Vec<SubjectGroup>, CatalogError> {
        type Photos = HashMap<AssetId, Day>;
        let mut st = self.conn.prepare(&format!(
            "{} SELECT p.kind, p.name, a.id, a.capture_ts_ms IS NULL, a.capture_local_date
                  FROM (SELECT 0 AS kind, * FROM placed
                        UNION ALL SELECT 1, * FROM mine UNION ALL SELECT 2, * FROM unsure
                        UNION ALL SELECT 3, * FROM none_) p
                  JOIN assets a ON a.id = p.asset_id",
            cte(ALL_ITEMS)
        ))?;
        let mut held: [BTreeMap<String, Photos>; 4] = Default::default();
        let mut rows = st.query([])?;
        while let Some(r) = rows.next()? {
            let kind: u8 = r.get(0)?;
            let date: Option<String> = r.get(4)?;
            let Some(day) = name_tree::day_of(r.get(3)?, date.as_deref()) else {
                continue;
            };
            if let Some(k) = held.get_mut(usize::from(kind)) {
                k.entry(r.get(1)?).or_default().insert(r.get(2)?, day);
            }
        }
        drop(rows);

        let group = |name: &str, all: &[&str], of: Vec<(String, Photos)>| {
            let mut whole = Photos::new();
            for (_, p) in &of {
                whole.extend(p);
            }
            SubjectGroup {
                name: name.to_owned(),
                photos: whole.len() as u64,
                subjects: name_tree::tree(of.into_iter().collect(), &Photos::new()),
                years: Vec::new(),
                all: all.iter().map(|s| (*s).to_owned()).collect(),
            }
        };
        let [mut subjects, mine, unsure, none] = held;
        let mut out: Vec<SubjectGroup> = GROUPS
            .iter()
            .map(|(name, all)| {
                let of = all.iter().filter_map(|s| subjects.remove_entry(*s));
                group(name, all, of.collect())
            })
            .collect();
        out.push(group(OWN_KEYWORDS, &[], mine.into_iter().collect()));
        out.push(group(NOT_SURE, &[], unsure.into_iter().collect()));
        let rest = none.into_values().next().unwrap_or_default();
        let rest = name_tree::node(None, &rest);
        out.push(SubjectGroup {
            name: NO_SUBJECT.to_owned(),
            photos: rest.photos,
            subjects: Vec::new(),
            years: rest.years,
            all: Vec::new(),
        });
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::super::aircraft_report::AIRPLANE_TAG;
    use super::*;
    use crate::ai::labels;

    #[test]
    fn every_tag_of_the_built_in_list_has_its_place() {
        let mut placed: Vec<&str> = GROUPS.iter().flat_map(|(_, s)| s.iter().copied()).collect();
        placed.extend(PEOPLE);
        placed.push(AIRPLANE_TAG);
        let mut want: Vec<String> = labels::builtin_entries()
            .unwrap()
            .into_iter()
            .map(|e| e.name)
            .collect();
        placed.sort_unstable();
        want.sort_unstable();
        assert_eq!(placed, want);
        assert!(!placed.iter().any(|n| n.contains(['\'', '|'])));
        for e in labels::builtin_entries().unwrap() {
            if e.implies.is_some() {
                assert!(PEOPLE.contains(&e.name.as_str()), "{}", e.name);
            }
        }
        // Every animal's name says a subject of Animals.
        let animals = GROUPS.iter().find(|(g, _)| *g == "Animals").unwrap().1;
        for (name, subject) in ANIMAL_NAMES {
            assert!(animals.contains(subject), "{name}");
        }
        for a in animals {
            assert!(ANIMAL_NAMES.contains(&(*a, *a)), "{a}");
        }
        // Shown A to Z.
        assert!(GROUPS.windows(2).all(|g| g[0].0 < g[1].0));
    }

    #[test]
    fn only_nodes_of_the_tree_can_be_asked_for() {
        assert_eq!(filter("Animals|Cat").unwrap().1, ["Cat", "Cat"]);
        assert_eq!(filter("Water").unwrap().1.len(), 10);
        assert!(filter(NO_SUBJECT).unwrap().1.is_empty());
        for bad in ["", "Animals|Car", "Trees", "No subject yet|Cat"] {
            assert!(filter(bad).is_err(), "{bad}");
        }
    }
}
