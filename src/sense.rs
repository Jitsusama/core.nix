//! Sensing: what a cell asks to be told of an outside source, so it need
//! not read that source again and again itself.
//!
//! A receptor reads one outside source for everyone on its machine. What
//! it reads is laid out as a tree of units, coarse to fine, each a path:
//! `changes/git.example/jsama/tern/12` is one change, and
//! `changes/git.example/jsama/tern` every change of its repository. The
//! path's first word is the source, an interface and never a product: a
//! change is a change whichever host keeps it, and the host is the part
//! after.
//!
//! A cell says what it wants as a sense: a unit, and terms that narrow
//! what it is told of that unit, as
//! `changes/git.example/jsama/tern/12 on=checks checks=passing,failing`.
//! The unit is everything at and beneath its path. `on` names the fields
//! whose change it wants word of, any change where it names none; every
//! other term names a field and the values it may hold, and each term
//! must hold. So a sense is a subset of a coarser unit, said without the
//! receptor reading anything more: what one cell wants of a repository's
//! changes and another of one change are cut from the same reading.
//!
//! A cell says its senses in its own presence, each a standing want of
//! kind [`KIND`] in the presence's `wanting` list, as a secret ask is,
//! `{"id": "sense@SINCE", "kind": "sense", "since": SINCE, "said":
//! SENSE}`. So a sense goes where its cell's presence goes, is lowered by
//! the cell's own word, and ends with its session. A presence is a
//! session's own writing, so what it says is held to bounds here: a sense
//! of at most [`LONGEST`] bytes, [`MOST`] of them a cell, and only so
//! much of a longer list read. One past a bound is refused by its id,
//! with why, for its cell to read, and never taken in part.
//!
//! A sense grants no reading. Whether a cell may be told of a unit at
//! all is its machine's word, not its own, and is judged where senses
//! are answered.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::Value;

/// The kind of standing want a sense is, as a presence says it.
pub const KIND: &str = "sense";

/// The most senses one cell is taken to hold.
pub const MOST: usize = 16;

/// The longest a sense may be said, in bytes.
pub const LONGEST: usize = 256;

/// The term naming the fields whose change is wanted.
pub const ON: &str = "on";

/// The longest a source's name may be.
const LONGEST_SOURCE: usize = 16;

/// The most parts a unit's path may hold after its source.
const DEEPEST: usize = 8;

/// The longest one part of a path, or one value of a term, may be.
const LONGEST_PART: usize = 100;

/// The most terms a sense may hold, `on` among them.
const MOST_TERMS: usize = 8;

/// The most values one term may name.
const MOST_VALUES: usize = 8;

/// The longest id a want may go by.
const LONGEST_ID: usize = 64;

/// How many of a presence's wants of this kind are read at all: the
/// most taken and as many again refused by id, so a list grown without
/// end costs its reader no more than this.
const MOST_READ: usize = MOST * 2;

/// One unit of an outside source: the source, then the parts of its
/// path, coarse to fine.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Unit {
    source: String,
    parts: Vec<String>,
}

impl Unit {
    /// The unit `said` names, as `source/part/part`.
    ///
    /// # Errors
    ///
    /// When its source isn't 1 to 16 lowercase letters, it has no part
    /// or more than 8, or a part isn't 1 to 100 letters, digits, `.`,
    /// `_` and `-`, or is only dots.
    pub fn parse(said: &str) -> Result<Self, String> {
        let mut parts = said.split('/');
        let source = parts.next().unwrap_or_default();
        if !(1..=LONGEST_SOURCE).contains(&source.len())
            || !source.bytes().all(|each| each.is_ascii_lowercase())
        {
            return Err(format!(
                "a unit opens with its source, 1 to {LONGEST_SOURCE} lowercase letters"
            ));
        }
        let parts: Vec<String> = parts.map(str::to_owned).collect();
        if !(1..=DEEPEST).contains(&parts.len()) {
            return Err(format!(
                "a unit has 1 to {DEEPEST} parts after its source, not {}",
                parts.len()
            ));
        }
        if let Some(part) = parts.iter().find(|part| !is_part(part)) {
            return Err(format!(
                "a unit's part is 1 to {LONGEST_PART} letters, digits, '.', '_' and '-', and \
                 not only dots; one of {} bytes isn't",
                part.len()
            ));
        }
        Ok(Self {
            source: source.to_owned(),
            parts,
        })
    }

    /// Its source: the interface it is a unit of.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The parts of its path after its source, coarse to fine.
    #[must_use]
    pub fn parts(&self) -> &[String] {
        &self.parts
    }

    /// Whether `other` is this unit or one beneath it: of the same
    /// source, its path opening with every part of this one's, whole.
    #[must_use]
    pub fn holds(&self, other: &Self) -> bool {
        self.source == other.source && other.parts.starts_with(&self.parts)
    }
}

impl fmt::Display for Unit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.source, self.parts.join("/"))
    }
}

/// Whether `part` may be one part of a unit's path: letters, digits,
/// `.`, `_` and `-`, and not only dots, which a path reads as leading
/// elsewhere.
fn is_part(part: &str) -> bool {
    (1..=LONGEST_PART).contains(&part.len())
        && part.bytes().any(|each| each != b'.')
        && part
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || b"._-".contains(&each))
}

/// Whether `value` may be one value of a term: a part's letters, and
/// `:`, `/`, `(` and `)` besides, as a check's name holds them.
fn is_value(value: &str) -> bool {
    (1..=LONGEST_PART).contains(&value.len())
        && value
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || b"._-:/()".contains(&each))
}

/// Whether `key` may name a term: 1 to 16 lowercase letters.
fn is_key(key: &str) -> bool {
    (1..=LONGEST_SOURCE).contains(&key.len()) && key.bytes().all(|each| each.is_ascii_lowercase())
}

/// What one receptor read of one unit, as far as a sense is judged
/// against it: the unit, the fields that changed, and what every field
/// holds now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Event {
    /// The unit it is of, at its finest.
    pub unit: Option<Unit>,
    /// The fields that changed, by name.
    pub changed: BTreeSet<String>,
    /// What each field holds now: one value, or several where a field
    /// is a list.
    pub fields: BTreeMap<String, Vec<String>>,
}

/// What a cell wants to be told: a unit, and the terms narrowing it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sense {
    unit: Unit,
    on: BTreeSet<String>,
    terms: BTreeMap<String, BTreeSet<String>>,
}

impl Sense {
    /// The sense `said` says: a unit, then terms as `key=value,value`,
    /// a space between each.
    ///
    /// # Errors
    ///
    /// When it is longer than [`LONGEST`], its unit is none, or a term
    /// isn't a key of lowercase letters, `=`, and 1 to 8 values of a
    /// part's letters, `:`, `/`, `(` and `)`; when a key is named
    /// twice, or there are more than 8 terms.
    pub fn parse(said: &str) -> Result<Self, String> {
        if said.len() > LONGEST {
            return Err(format!(
                "a sense is at most {LONGEST} bytes, not {}",
                said.len()
            ));
        }
        let mut words = said.split(' ');
        let unit = Unit::parse(words.next().unwrap_or_default())?;
        let mut terms = BTreeMap::new();
        for word in words {
            let (key, values) = word
                .split_once('=')
                .filter(|(key, _)| is_key(key))
                .ok_or("a term is a key of lowercase letters, '=', then its values")?;
            let values: Vec<&str> = values.split(',').collect();
            if values.len() > MOST_VALUES || !values.iter().all(|value| is_value(value)) {
                return Err(format!(
                    "the term {key} names 1 to {MOST_VALUES} values, each 1 to {LONGEST_PART} \
                     letters, digits and '._-:/()'"
                ));
            }
            let values: BTreeSet<String> = values.into_iter().map(str::to_owned).collect();
            if terms.insert(key.to_owned(), values).is_some() {
                return Err(format!("the term {key} is named twice"));
            }
            if terms.len() > MOST_TERMS {
                return Err(format!("a sense has at most {MOST_TERMS} terms"));
            }
        }
        let on = terms.remove(ON).unwrap_or_default();
        Ok(Self { unit, on, terms })
    }

    /// The unit it is of.
    #[must_use]
    pub fn unit(&self) -> &Unit {
        &self.unit
    }

    /// Whether `event` is one this sense is told: of its unit or one
    /// beneath it, changing a field it names with `on` where it names
    /// any, and every other term's field holding one of its values.
    #[must_use]
    pub fn takes(&self, event: &Event) -> bool {
        event
            .unit
            .as_ref()
            .is_some_and(|unit| self.unit.holds(unit))
            && (self.on.is_empty() || !self.on.is_disjoint(&event.changed))
            && self.terms.iter().all(|(key, values)| {
                event
                    .fields
                    .get(key)
                    .is_some_and(|held| held.iter().any(|value| values.contains(value)))
            })
    }
}

/// One sense a cell holds, by the id its want goes by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    /// Its want's id, as the harness names it: `sense@SINCE`.
    pub id: String,
    /// What it wants.
    pub sense: Sense,
}

/// One sense a cell said that isn't taken, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    /// Its want's id.
    pub id: String,
    /// Why it isn't taken, for its cell to read.
    pub why: String,
}

/// What one cell's presence says it senses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asked {
    /// The senses taken, in the order said, at most [`MOST`].
    pub taken: Vec<Wanted>,
    /// Those said but not taken, each with why, at most [`MOST`].
    pub refused: Vec<Refused>,
}

/// What `presence` says its cell senses: each want of [`KIND`] in its
/// `wanting` list that goes by an id of its kind, taken where it is
/// sound and within [`MOST`], and refused by that id otherwise. A want
/// of another kind is passed over, one with no id of this kind or an id
/// said before is dropped, and no more than twice [`MOST`] are read.
#[must_use]
pub fn asked(presence: &Value) -> Asked {
    let mut said = Asked::default();
    let mut seen = BTreeSet::new();
    let wants = presence["wanting"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|want| want["kind"].as_str() == Some(KIND))
        .filter_map(|want| Some((named(want["id"].as_str()?)?, want)))
        .filter(|(id, _)| seen.insert(*id))
        .take(MOST_READ);
    for (id, want) in wants {
        let judged = match want["said"].as_str() {
            None => Err("a sense says what it wants as its want's said".to_owned()),
            Some(_) if said.taken.len() == MOST => {
                Err(format!("a cell senses at most {MOST} units"))
            }
            Some(sense) => Sense::parse(sense),
        };
        match judged {
            Ok(sense) => said.taken.push(Wanted {
                id: id.to_owned(),
                sense,
            }),
            Err(why) => said.refused.push(Refused {
                id: id.to_owned(),
                why,
            }),
        }
    }
    said
}

/// `id` where it is one a sense's want goes by: `sense@` and then what
/// its harness names it by, at most 64 bytes of visible ASCII, so a
/// refusal can say it back.
fn named(id: &str) -> Option<&str> {
    let since = id.strip_prefix(KIND)?.strip_prefix('@')?;
    (!since.is_empty() && id.len() <= LONGEST_ID && id.bytes().all(|each| each.is_ascii_graphic()))
        .then_some(id)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn unit(said: &str) -> Unit {
        Unit::parse(said).expect("a unit")
    }

    fn sense(said: &str) -> Sense {
        Sense::parse(said).expect("a sense")
    }

    /// An event of `of`, changing `changed`, its fields as `fields`
    /// lists them, each value its own.
    fn event(of: &str, changed: &[&str], fields: &[(&str, &[&str])]) -> Event {
        Event {
            unit: Some(unit(of)),
            changed: changed.iter().map(|each| (*each).to_owned()).collect(),
            fields: fields
                .iter()
                .map(|(key, values)| {
                    let values = values.iter().map(|each| (*each).to_owned()).collect();
                    ((*key).to_owned(), values)
                })
                .collect(),
        }
    }

    /// A want of `kind` going by `id` and saying `said`.
    fn want(kind: &str, id: &str, said: &str) -> Value {
        json!({"id": id, "kind": kind, "since": "2026-12-05T00:00:00Z", "said": said})
    }

    const CHANGE: &str = "changes/git.example/jsama/tern/12";

    #[test]
    fn a_unit_is_its_source_and_its_parts_and_says_itself_back() {
        let change = unit(CHANGE);
        assert_eq!(change.source(), "changes");
        assert_eq!(change.parts(), ["git.example", "jsama", "tern", "12"]);
        assert_eq!(change.to_string(), CHANGE);
        let thread = "talk/chat.example/C0123ABCD/1796402575.380189";
        assert_eq!(
            unit(thread).to_string(),
            thread,
            "a thread's time is a part"
        );
    }

    #[test]
    fn a_unit_asked_wrongly_is_refused() {
        assert!(Unit::parse(CHANGE).is_ok(), "a sound one is taken");
        let deep = format!("changes/{}", ["a"; 9].join("/"));
        let long = format!("changes/{}", "a".repeat(101));
        for said in [
            "",
            "changes",
            "changes/",
            "Changes/git.example",
            "chan ges/git.example",
            "changes/git.example//tern",
            "changes/git.example/../tern",
            "changes/git.example/jsama/tern/12?x",
            "changes/git.example/jsama tern",
            "averyveryverylongsource/git.example",
            deep.as_str(),
            long.as_str(),
        ] {
            assert!(Unit::parse(said).is_err(), "{said:?} was taken as a unit");
        }
    }

    #[test]
    fn a_unit_holds_itself_and_what_is_beneath_it_and_nothing_beside() {
        let repository = unit("changes/git.example/jsama/tern");
        assert!(repository.holds(&repository), "itself");
        assert!(repository.holds(&unit(CHANGE)), "a change of it");
        assert!(!unit(CHANGE).holds(&repository), "never what is above it");
        assert!(
            !unit(CHANGE).holds(&unit("changes/git.example/jsama/tern/123")),
            "a part is held whole, never by how it opens"
        );
        assert!(
            !repository.holds(&unit("changes/git.example/jsama/skiff/12")),
            "nor a change of another repository"
        );
        assert!(
            !repository.holds(&unit("refs/git.example/jsama/tern")),
            "nor the same path of another source"
        );
    }

    #[test]
    fn a_sense_of_a_unit_alone_is_told_everything_of_it_and_beneath_it() {
        let wanted = sense("changes/git.example/jsama/tern");
        assert_eq!(wanted.unit(), &unit("changes/git.example/jsama/tern"));
        assert!(wanted.takes(&event(CHANGE, &["head"], &[])));
        assert!(wanted.takes(&event(CHANGE, &[], &[])), "whatever changed");
        assert!(
            !wanted.takes(&event("changes/git.example/jsama/skiff/3", &["head"], &[])),
            "and nothing of a unit beside it"
        );
        assert!(
            !wanted.takes(&Event::default()),
            "nor an event of no unit at all"
        );
    }

    #[test]
    fn a_sense_is_told_only_the_changes_it_names() {
        let wanted = sense(&format!("{CHANGE} on=checks,state"));
        assert!(wanted.takes(&event(CHANGE, &["checks"], &[])));
        assert!(wanted.takes(&event(CHANGE, &["head", "state"], &[])));
        assert!(
            !wanted.takes(&event(CHANGE, &["comments"], &[])),
            "a change it didn't name was told"
        );
        assert!(
            !wanted.takes(&event(CHANGE, &[], &[("on", &["checks"])])),
            "on is what changed, never a field"
        );
    }

    #[test]
    fn every_term_must_hold_and_one_holds_by_any_of_its_values() {
        let settled = sense(&format!("{CHANGE} on=checks checks=passing,failing"));
        let checks = |now: &'static str| event(CHANGE, &["checks"], &[("checks", &[now])]);
        assert!(settled.takes(&checks("failing")));
        assert!(settled.takes(&checks("passing")));
        assert!(!settled.takes(&checks("pending")), "a value it didn't name");
        assert!(
            !settled.takes(&event(CHANGE, &["checks"], &[])),
            "a field the event doesn't hold"
        );
        let mine = sense("changes/git.example/jsama/tern area=docs state=open");
        let within = |areas: &'static [&'static str], state: &'static str| {
            event(CHANGE, &["head"], &[("area", areas), ("state", &[state])])
        };
        assert!(
            mine.takes(&within(&["site", "docs"], "open")),
            "one of a list's values is enough"
        );
        assert!(!mine.takes(&within(&["site"], "open")), "one term failed");
        assert!(!mine.takes(&within(&["docs"], "merged")), "the other did");
    }

    #[test]
    fn a_sense_asked_wrongly_is_refused_saying_why() {
        assert!(
            Sense::parse(&format!("{CHANGE} on=checks checks=build(linux),lint:fmt")).is_ok(),
            "a sound one is taken, a check's name among its values"
        );
        let many: Vec<String> = (0..9).map(|n| format!("f{}=v", "a".repeat(n))).collect();
        let many = many.join(" ");
        let again = ["v"; 9].join(",");
        let long = format!("{CHANGE} on={}", "a".repeat(LONGEST));
        for (said, why) in [
            ("on=checks", "source"),
            (&*format!("{CHANGE}  on=checks"), "a term is"),
            (&*format!("{CHANGE} checks"), "a term is"),
            (&*format!("{CHANGE} Checks=passing"), "a term is"),
            (&*format!("{CHANGE} checks="), "values"),
            (&*format!("{CHANGE} checks=passing,"), "values"),
            (&*format!("{CHANGE} checks=pass*"), "values"),
            (&*format!("{CHANGE} on=a,b,c,d,e,f,g,h,i"), "values"),
            (&*format!("{CHANGE} checks=a checks=b"), "twice"),
            (&*format!("{CHANGE} n={again}"), "values"),
            (&*format!("{CHANGE} {many}"), "at most"),
            (&*long, "bytes"),
        ] {
            let refused = Sense::parse(said).expect_err("refused");
            assert!(refused.contains(why), "{said:?} was refused as {refused:?}");
        }
    }

    #[test]
    fn a_presence_says_its_senses_among_its_other_wants() {
        let presence = json!({"wanting": [
            want("secret-ask", "secret-ask@1", "a token for the build"),
            want(KIND, "sense@2026-12-05T00:00:00Z", CHANGE),
            want(KIND, "sense@2026-12-05T00:00:01Z", "refs/git.example/jsama/tern/main"),
        ]});
        let said = asked(&presence);
        assert_eq!(said.refused, []);
        assert_eq!(
            said.taken,
            [
                Wanted {
                    id: "sense@2026-12-05T00:00:00Z".to_owned(),
                    sense: sense(CHANGE),
                },
                Wanted {
                    id: "sense@2026-12-05T00:00:01Z".to_owned(),
                    sense: sense("refs/git.example/jsama/tern/main"),
                },
            ],
            "its senses in the order said, and no other kind of want"
        );
        assert_eq!(
            asked(&json!({})),
            Asked::default(),
            "a presence saying none"
        );
        assert_eq!(
            asked(&json!({"wanting": "all of it"})),
            Asked::default(),
            "nor one whose list is no list"
        );
    }

    #[test]
    fn a_sense_that_isnt_sound_is_refused_by_its_id_and_the_rest_taken() {
        let presence = json!({"wanting": [
            want(KIND, "sense@1", "changes"),
            want(KIND, "sense@2", CHANGE),
            {"id": "sense@3", "kind": KIND, "said": 12},
        ]});
        let said = asked(&presence);
        assert_eq!(
            said.taken.iter().map(|each| &*each.id).collect::<Vec<_>>(),
            ["sense@2"]
        );
        assert_eq!(
            said.refused
                .iter()
                .map(|each| &*each.id)
                .collect::<Vec<_>>(),
            ["sense@1", "sense@3"],
            "each refused by the id its cell knows it by"
        );
        assert!(said.refused[0].why.contains("parts"), "{:?}", said.refused);
        assert!(said.refused[1].why.contains("said"), "{:?}", said.refused);
    }

    #[test]
    fn a_want_no_refusal_could_name_or_named_before_is_dropped() {
        let long = format!("sense@{}", "a".repeat(64));
        let presence = json!({"wanting": [
            want(KIND, "sense@1", CHANGE),
            want(KIND, "sense@1", "refs/git.example/jsama/tern/main"),
            want(KIND, "secret-ask@2", CHANGE),
            want(KIND, "sense@", CHANGE),
            want(KIND, "sense@a b", CHANGE),
            want(KIND, "sense@\u{0456}", CHANGE),
            want(KIND, &long, CHANGE),
            {"kind": KIND, "said": CHANGE},
        ]});
        let said = asked(&presence);
        assert_eq!(said.refused, [], "none is refused by a name it didn't give");
        assert_eq!(
            said.taken,
            [Wanted {
                id: "sense@1".to_owned(),
                sense: sense(CHANGE),
            }],
            "the first of an id is the one taken"
        );
    }

    #[test]
    fn a_cell_is_taken_to_sense_so_many_units_and_a_longer_list_is_left_unread() {
        let wants: Vec<Value> = (0..10_000)
            .map(|n| want(KIND, &format!("sense@{n}"), &format!("{CHANGE}{n}")))
            .collect();
        let said = asked(&json!({"wanting": wants}));
        assert_eq!(said.taken.len(), MOST);
        assert_eq!(said.taken[MOST - 1].id, format!("sense@{}", MOST - 1));
        assert_eq!(
            said.refused.len(),
            MOST,
            "as many again are refused, and the rest never read"
        );
        assert!(
            said.refused.iter().all(|each| each.why.contains("at most")),
            "{:?}",
            said.refused[0]
        );
    }
}
