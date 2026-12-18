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
//! of at most [`LONGEST`] bytes, [`MOST`] of them a cell, and only the
//! first wants of the kind in a longer list read. One past a bound is
//! refused by its id, with why, for its cell to read, and never taken in
//! part.
//!
//! A sense is taken here by its shape alone. Units are compared byte for
//! byte, and whether a source has the fields a sense names is judged
//! where senses are answered. No part or value opens with `-`, so none
//! reads as a flag wherever one is later handed to a program.
//!
//! A sense grants no reading. Whether a cell may be told of a unit at
//! all is its person's word, not its own: the table of what is open
//! ([`Open`]), judged where senses are answered. What a receptor is
//! asked to read for them all is their cover ([`cover`]). That table
//! also says each source beside the node's own `changes`, and what a
//! reader may say of it ([`Sources`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde_json::Value;

pub mod changes;
mod cover;
pub mod kept;
mod open;
mod said;
pub mod sources;
mod wanted;

pub use cover::cover;
pub use open::Open;
pub use said::said_on_worker;
pub use sources::Sources;
pub use wanted::{WANTED, source, wanted, wanted_on_worker};

/// The kind of standing want a sense is, as a presence says it.
pub const KIND: &str = "sense";

/// The most senses one cell is taken to hold: enough for a session
/// that watches forty threads and the channels they sit in. Each unit
/// is read once for every cell that wants it, by a receptor that paces
/// its own asks of its source, so a cell holding more costs that source
/// no more reads, only a longer wait between a unit's turns.
pub const MOST: usize = 64;

/// The longest a sense may be said, in bytes.
pub const LONGEST: usize = 256;

/// The term naming the fields whose change is wanted.
pub const ON: &str = "on";

/// The most sayings of what was found a node's worker socket answers
/// on one connection: twice what a node holds, at the most lines a
/// saying takes, so no process of the account keeps the node reading
/// for as long as it stays.
pub const MOST_SAYINGS: usize = 8;

/// What a node not started to take or say what its cells sense
/// through its worker socket answers there. An asker of another build
/// knows the refusal by these words, so they stay as they are.
pub const WORKER_SOCKET_SHUT: &str =
    "this node wasn't started to take or say what its cells sense through its worker socket";

/// How a node opens its refusal of a saying whose taking failed
/// part way, why after `: `: the one refusal that may follow lines
/// taken, so an asker told it never counts the saying as not taken.
/// An asker of another build knows it by these words, so they stay as
/// they are.
pub const TAKING_FAILED: &str = "what was found couldn't be taken";

/// The longest a source's name may be.
pub(crate) const LONGEST_SOURCE: usize = 16;

/// The names no source goes by, though a unit could open with each:
/// `sensed`, under which what cells are told rests beside the
/// receptors' records, and `mycelium` and `node`, which the node itself
/// speaks as, so a receptor of either would be a cell named as its
/// node is. No table says one and no receptor is of one.
pub const NOT_SOURCES: [&str; 3] = ["sensed", "mycelium", "node"];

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

/// How many of a presence's wants of this kind are read at all, the
/// first of them, whatever becomes of each: the most taken and as many
/// again, so a list of them grown without end costs its reader no more
/// than this.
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
    /// When it is longer than [`LONGEST`], its source isn't 1 to 16
    /// lowercase letters, it has no part or more than 8, or a part
    /// isn't 1 to 100 letters, digits, `.`, `_` and `-`, is only dots
    /// or opens with `-`.
    pub fn parse(said: &str) -> Result<Self, String> {
        if said.len() > LONGEST {
            return Err(format!(
                "a unit is at most {LONGEST} bytes, not {}",
                said.len()
            ));
        }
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
                "a unit's part is 1 to {LONGEST_PART} letters, digits, '.', '_' and '-', not \
                 only dots and not opening with '-'; one of {} bytes isn't",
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
/// elsewhere, nor opening with `-`, which a command reads as a flag.
fn is_part(part: &str) -> bool {
    (1..=LONGEST_PART).contains(&part.len())
        && !part.starts_with('-')
        && part.bytes().any(|each| each != b'.')
        && part
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || b"._-".contains(&each))
}

/// Whether `value` may be one value of a term: a part's letters, and
/// `:`, `/`, `(` and `)` besides, as a check's name holds them, and
/// not opening with `-`.
fn is_value(value: &str) -> bool {
    (1..=LONGEST_PART).contains(&value.len())
        && !value.starts_with('-')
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
    /// As it was said, which is what its cell knows it by.
    said: String,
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
    /// part's letters, `:`, `/`, `(` and `)`, none opening with `-`;
    /// when `on` names what no key could be, a key is named twice, or
    /// there are more than 8 terms.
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
                     letters, digits and '._-:/()', none opening with '-'"
                ));
            }
            if key == ON && !values.iter().all(|field| is_key(field)) {
                return Err(format!(
                    "the term {ON} names fields, each 1 to {LONGEST_SOURCE} lowercase letters"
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
        Ok(Self {
            said: said.to_owned(),
            unit,
            on,
            terms,
        })
    }

    /// The unit it is of.
    #[must_use]
    pub fn unit(&self) -> &Unit {
        &self.unit
    }

    /// The sense as it was said.
    #[must_use]
    pub fn said(&self) -> &str {
        &self.said
    }

    /// The fields its terms name: each `on` names, and each a term of
    /// its own says what it may hold.
    pub fn fields(&self) -> impl Iterator<Item = &str> {
        self.on.iter().chain(self.terms.keys()).map(String::as_str)
    }

    /// The fields whose change it asks to be told of, with `on`.
    #[must_use]
    pub fn on(&self) -> &BTreeSet<String> {
        &self.on
    }

    /// Each term of its own: a field, and the values it may hold.
    pub fn terms(&self) -> impl Iterator<Item = (&str, &BTreeSet<String>)> {
        self.terms
            .iter()
            .map(|(field, values)| (&field[..], values))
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
    /// Why it isn't taken, for a reader not known to be its cell, where
    /// `why` holds what its cell alone may read; none where any reader
    /// of the refusal may read `why`.
    pub named: Option<String>,
    /// Whether the sense is sound and one its source could answer, its
    /// unit shut to its cell as things stand: judged again at each
    /// gathering, it is taken once the unit is open. Not where the
    /// sense itself is refused, which stands while it is said so.
    pub shut: bool,
}

impl Refused {
    /// The sense `id` itself refused for `why`, which any reader may
    /// read: malformed, past its cell's most or one its source can
    /// never answer.
    #[must_use]
    pub fn of_the_sense(id: String, why: String) -> Self {
        Self {
            id,
            why,
            named: None,
            shut: false,
        }
    }

    /// The sound sense `id` refused since its unit is shut to its cell,
    /// for `why` as its cell reads it and `named` as any other may.
    #[must_use]
    pub fn of_a_shut_unit(id: String, why: String, named: Option<String>) -> Self {
        Self {
            id,
            why,
            named,
            shut: true,
        }
    }
}

/// What one cell's presence says it senses.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Asked {
    /// The senses taken, in the order said, at most [`MOST`].
    pub taken: Vec<Wanted>,
    /// Those said but not taken, each with why, at most twice [`MOST`]:
    /// every one read, where none is sound.
    pub refused: Vec<Refused>,
}

/// What `presence` says its cell senses: each want of [`KIND`] in its
/// `wanting` list that goes by an id of its kind, taken where it is
/// sound and within [`MOST`], and refused by that id otherwise. A want
/// of another kind is passed over, and only the first of this kind,
/// twice [`MOST`] of them, are read; of those, one with no id of this
/// kind or an id said before is dropped, there being no id to refuse
/// it by that is its own.
#[must_use]
pub fn asked(presence: &Value) -> Asked {
    let mut said = Asked::default();
    let mut seen = BTreeSet::new();
    let wants = presence["wanting"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|want| want["kind"].as_str() == Some(KIND))
        .take(MOST_READ)
        .filter_map(|want| Some((named(want["id"].as_str()?)?, want)))
        .filter(|(id, _)| seen.insert(*id));
    for (id, want) in wants {
        let judged = match want["said"].as_str() {
            None => Err("a sense says what it wants as its want's said".to_owned()),
            Some(_) if said.taken.len() == MOST => {
                Err(format!("a cell holds at most {MOST} senses"))
            }
            Some(sense) => Sense::parse(sense),
        };
        match judged {
            Ok(sense) => said.taken.push(Wanted {
                id: id.to_owned(),
                sense,
            }),
            Err(why) => said.refused.push(Refused::of_the_sense(id.to_owned(), why)),
        }
    }
    said
}

/// `id` where it is one a sense's want goes by: `sense@` and then what
/// its harness names it by, letters, digits, `.`, `_`, `:`, `+` and
/// `-` as a time is written, the whole at most 64 bytes, so a refusal
/// can say it back wherever it is shown.
fn named(id: &str) -> Option<&str> {
    let since = id.strip_prefix(KIND)?.strip_prefix('@')?;
    let sound = !since.is_empty()
        && id.len() <= LONGEST_ID
        && since
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || b"._:+-".contains(&each));
    sound.then_some(id)
}

#[cfg(test)]
mod tests;
