//! The sources a machine's table says: what a reader may say of each,
//! held by kinds the node knows.
//!
//! [`changes`] is built into the node. Any other source is said by the
//! person's table of senses ([`Open`](super::Open)), under `sources`,
//! so a new one needs no build of its own:
//!
//! ```json
//! {"sources": {"threads": {
//!     "units": [[["harbour"], ["channels"], "id"],
//!               [["harbour"], ["channels"], "id", "stamp"]],
//!     "fields": {"latest": "stamp", "replies": "count"}}}}
//! ```
//!
//! `units` says each shape a unit of the source takes, a level a part:
//! a list of words the part is one of, or the kind `id`, `stamp` or
//! `name`.
//! `fields` says each field and the kind of what it holds. The kinds
//! are a closed set, built in here, and none carries a sentence: a
//! count, a time, a stamp, lowercase hex, an id that is one run of
//! capitals and digits, or one word of a list the table itself gives.
//! The most of its own a reader can put in one is a short word spelt
//! in an id's capitals, with nothing to part it from the next. The table
//! names a kind and never gives a pattern, so what a reader can say is
//! bounded by this build whatever the table holds, and a kind is added
//! by a ruling on this file, never by a table.
//!
//! A `name` is a level's kind alone and never a field's: one part of
//! a unit's path as whoever senses it spells it, as a branch's name
//! is. It may hold lowercase words, so it is no reader's to say: a
//! unit that holds one ([`Sources::named`]) is kept only where a
//! sense is of that very unit and told only to such a sense, so the
//! one name a cell is ever told is a name it said itself. A sense
//! above nothing but names could be told nothing, and is refused.
//!
//! The table is the person's file, but it is still held to bounds, so
//! a node keeps of a table grown without end no more than these: at
//! most [`MOST_SOURCES`] sources, [`MOST_SHAPES`] shapes of unit and
//! [`MOST_FIELDS`] fields a source, [`MOST_WORDS`] words a list, and
//! the levels a unit's path may hold. A table past any of them, or
//! naming a kind this build has none of, is refused whole, as one
//! naming what is no unit is.
//!
//! A source may say `stays`, a list of words: a unit whose first part
//! is one of them is told to cells of this machine, and to a machine
//! this one made only of a session the node shows to be its realm's
//! work ([`Sources::stays`]), and never with a sum of what it is of
//! ([`Sources::sums`]). It is for what is read of the person
//! on the machine they sit at, as that they typed a line there, where
//! a made machine's own table would otherwise be the only judge of
//! whether to ask. Each word is one a first part of some shape of the
//! source may be, so a word misspelt refuses the table, not the
//! staying.
//!
//! A reader's line of a said source is held to its source as a line
//! of `changes` is: its unit one of the shapes, whole, and each field
//! one the source has, holding what its kind may. One thing outside
//! them refuses the line whole, and why names the source and the
//! field, never a value.
//!
//! A source may also say what it is in sentences, `about` and
//! `means`, which the node holds to bounds and never reads
//! ([`described`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::{Map, Value};

use super::changes::{self, Fields, Said};
use super::{Sense, Unit, range};

pub mod described;

/// The most sources a table says: twice the seven a receptor counts
/// for and `changes` beside them, so a table written by hand never
/// meets it and one grown by a fault does.
pub const MOST_SOURCES: usize = 16;

/// The most shapes of unit one source has: twice what the widest
/// source known takes, a thing, a thing beneath it and a list of
/// things said to one person, each under one or two words.
pub const MOST_SHAPES: usize = 8;

/// The most fields one source has: one more than `changes` holds, the
/// widest source there is.
pub const MOST_FIELDS: usize = 16;

/// The most words one list holds: four times the longest list
/// `changes` has.
pub const MOST_WORDS: usize = 16;

/// The longest a word of a list may be, in bytes.
const LONGEST_WORD: usize = 32;

/// The longest an id may be, in bytes.
const LONGEST_ID: usize = 32;

/// The longest a stamp may be, in bytes.
const LONGEST_STAMP: usize = 30;

/// The longest a time is read, in bytes: one with nine digits to its
/// second.
const LONGEST_TIME: usize = 30;

/// What one field may hold: a kind of this build's, or one word of a
/// list the table gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Kind {
    /// A number or its digits, below a thousand million.
    Count,
    /// A time, held to the second.
    Time,
    /// Digits, a dot and digits, as a source numbers what it holds by
    /// when it was said.
    Stamp,
    /// 7 to 64 letters of lowercase hex.
    Hex,
    /// One run of 1 to 32 capitals and digits.
    Id,
    /// One of these words.
    Words(BTreeSet<String>),
}

impl Kind {
    /// The kind `named` names, where this build has it.
    fn named(named: &str) -> Option<Self> {
        match named {
            "count" => Some(Self::Count),
            "time" => Some(Self::Time),
            "stamp" => Some(Self::Stamp),
            "hex" => Some(Self::Hex),
            "id" => Some(Self::Id),
            _ => None,
        }
    }

    /// `value` as a field of this kind holds it, or none where it may
    /// not hold that. Whatever its kind, what is held is one value of
    /// a term ([`is_value`](super::is_value)), so a sense can name it
    /// and it rests as it was told: a time before the year 0 opens
    /// with `-`, and is none.
    pub(super) fn held(&self, value: &Value) -> Option<String> {
        let held = match self {
            Self::Count => {
                let count = match value {
                    Value::Number(count) => count.as_u64(),
                    Value::String(digits)
                        if digits.len() <= 9
                            && digits.bytes().all(|each| each.is_ascii_digit()) =>
                    {
                        digits.parse::<u64>().ok()
                    }
                    _ => None,
                };
                Some(count.filter(|count| *count < 1_000_000_000)?.to_string())
            }
            Self::Time => {
                let time = value
                    .as_str()
                    .filter(|time| time.len() <= LONGEST_TIME && time.ends_with('Z'))?;
                let time: jiff::Timestamp = time.parse().ok()?;
                let time = jiff::Timestamp::from_second(time.as_second()).ok()?;
                Some(time.to_string())
            }
            Self::Stamp => value
                .as_str()
                .filter(|stamp| is_stamp(stamp))
                .map(str::to_owned),
            Self::Hex => {
                let hex = |each: u8| each.is_ascii_digit() || (b'a'..=b'f').contains(&each);
                let said = value.as_str()?;
                ((7..=64).contains(&said.len()) && said.bytes().all(hex)).then(|| said.to_owned())
            }
            Self::Id => value.as_str().filter(|id| is_id(id)).map(str::to_owned),
            Self::Words(words) => value
                .as_str()
                .filter(|word| words.contains(*word))
                .map(str::to_owned),
        };
        held.filter(|held| super::is_value(held))
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Count => f.write_str("a count"),
            Self::Time => f.write_str("a time as 2026-12-04T19:00:00Z"),
            Self::Stamp => write!(
                f,
                "a stamp: digits, a dot and digits, at most {LONGEST_STAMP} bytes"
            ),
            Self::Hex => f.write_str("7 to 64 letters of lowercase hex"),
            Self::Id => write!(f, "an id: 1 to {LONGEST_ID} capitals and digits"),
            Self::Words(words) => {
                let words: Vec<&str> = words.iter().map(String::as_str).collect();
                write!(f, "one of {}", words.join(", "))
            }
        }
    }
}

/// What one part of a unit's path may be, below its source.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Level {
    /// One of these words.
    Words(BTreeSet<String>),
    /// An id, as [`Kind::Id`] holds one.
    Id,
    /// A stamp, as [`Kind::Stamp`] holds one.
    Stamp,
    /// A name its senser spelt: any part a unit's path may hold.
    Name,
}

impl Level {
    /// Whether `part` is one this level may hold.
    fn fits(&self, part: &str) -> bool {
        match self {
            Self::Words(words) => words.contains(part),
            Self::Id => is_id(part),
            Self::Stamp => is_stamp(part),
            Self::Name => super::is_part(part),
        }
    }
}

/// One source as the table says it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Source {
    /// Each shape a unit of it takes, a level a part.
    shapes: Vec<Vec<Level>>,
    /// Each field, and what it may hold.
    fields: BTreeMap<String, Kind>,
    /// The first parts whose units are told to no machine this one
    /// made.
    stays: BTreeSet<String>,
    /// What the table says of it in sentences, for whoever asks what
    /// may be sensed.
    sentences: described::Sentences,
}

impl Source {
    /// Whether `unit` is one of its shapes, whole.
    fn names(&self, unit: &Unit) -> bool {
        let parts = unit.parts();
        self.shapes.iter().any(|shape| {
            shape.len() == parts.len()
                && shape
                    .iter()
                    .zip(parts)
                    .all(|(level, part)| level.fits(part))
        })
    }

    /// Whether `unit` is one of its shapes that holds a name, whole.
    fn named(&self, unit: &Unit) -> bool {
        let parts = unit.parts();
        self.shapes.iter().any(|shape| {
            shape.len() == parts.len()
                && shape.contains(&Level::Name)
                && shape
                    .iter()
                    .zip(parts)
                    .all(|(level, part)| level.fits(part))
        })
    }

    /// Whether a sense of `unit` could be told anything: it is one of
    /// the shapes, whole, or is above one that holds no name past it,
    /// a unit some line told to it could be beneath. A unit holding a
    /// name is told only to a sense of that very unit, so a sense
    /// above nothing but names would be told nothing.
    fn tells(&self, unit: &Unit) -> bool {
        let parts = unit.parts();
        self.shapes.iter().any(|shape| {
            shape.len() >= parts.len()
                && !shape[parts.len()..].contains(&Level::Name)
                && shape
                    .iter()
                    .zip(parts)
                    .all(|(level, part)| level.fits(part))
        })
    }

    /// Whether `unit` is one of its shapes or above one: a unit some
    /// line of it could be at or beneath.
    fn reaches(&self, unit: &Unit) -> bool {
        let parts = unit.parts();
        self.shapes.iter().any(|shape| {
            shape.len() >= parts.len()
                && shape
                    .iter()
                    .zip(parts)
                    .all(|(level, part)| level.fits(part))
        })
    }
}

/// The sources a table says, by name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sources {
    said: BTreeMap<String, Source>,
}

/// Things by name as a file wrote them, each name as often as it was
/// written: an object read into a map keeps only the last of a name
/// said twice, which would hide that it was.
#[derive(Debug)]
pub(super) struct Named<T>(Vec<(String, T)>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Named<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Each<T>(PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for Each<T> {
            type Value = Named<T>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("things by name")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut named = Vec::new();
                while let Some(entry) = map.next_entry()? {
                    named.push(entry);
                }
                Ok(Named(named))
            }
        }
        deserializer.deserialize_map(Each(PhantomData))
    }
}

/// One source as the table's file holds it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Written {
    /// Each shape of unit, a level a part: a kind's name or a list of
    /// words.
    units: Vec<Vec<Value>>,
    /// Each field: a kind's name or a list of words.
    fields: Named<Value>,
    /// The first parts whose units stay on this machine: a list of
    /// words, where it is said.
    #[serde(default, deserialize_with = "said_at_all")]
    stays: Option<Value>,
    /// What the source is and how its units are read, in a sentence.
    #[serde(default)]
    about: Option<String>,
    /// What each field holds, a sentence a field.
    #[serde(default)]
    means: Option<Named<String>>,
}

/// A value the file says, whatever it is: a `null` is kept as one,
/// where serde's own reading of an `Option` would take it as nothing
/// said, so a `stays` of `null` is refused and not read as no word
/// staying.
fn said_at_all<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Value>, D::Error> {
    crate::heard::word(deserializer).map(Some)
}

impl Sources {
    /// The sources `written` says, each held to the bounds.
    ///
    /// # Errors
    ///
    /// When there are more than [`MOST_SOURCES`], a name isn't a
    /// unit's source or is said twice, is `changes` or one the node
    /// reads of itself ([`kept`](super::kept)), or is one no source
    /// goes by
    /// ([`NOT_SOURCES`](super::NOT_SOURCES)); when a source has no
    /// shape of unit or more than
    /// [`MOST_SHAPES`], a shape no level or more than a path holds, or
    /// a level that is neither `id`, `stamp`, `name` nor a list of
    /// words; when
    /// it has no field or more than [`MOST_FIELDS`], a field not named
    /// as a term's key is, named `on`, `into` or twice, or one whose kind this
    /// build has none of; when a list holds no word, more than
    /// [`MOST_WORDS`], or what is no word; when `stays` is no such
    /// list, or holds a word no first part of a shape of its source
    /// may be; or when `about` or `means` is past what a sentence of
    /// a table is held to ([`described`]).
    pub(super) fn written(written: Named<Written>) -> Result<Self, String> {
        let Named(written) = written;
        if written.len() > MOST_SOURCES {
            return Err(format!(
                "`sources` says {} sources, and at most {MOST_SOURCES} are taken",
                written.len()
            ));
        }
        let mut said = BTreeMap::new();
        for (at, (name, source)) in written.into_iter().enumerate() {
            let place = at + 1;
            if !super::is_key(&name) {
                return Err(format!(
                    "source {place} of `sources` is named by none: a source is 1 to {} lowercase \
                     letters",
                    super::LONGEST_SOURCE
                ));
            }
            if name == changes::SOURCE || super::kept::reads(&name) {
                return Err(format!(
                    "`sources` says {name}, which is the node's own and no table's to say"
                ));
            }
            if super::NOT_SOURCES.contains(&name.as_str()) {
                return Err(format!(
                    "`sources` says {name}, which no receptor can be of: it is where what cells \
                     are told rests, or a name the node itself speaks as"
                ));
            }
            let source = source_of(&name, source)?;
            if said.insert(name.clone(), source).is_some() {
                return Err(format!("`sources` says {name} twice"));
            }
        }
        Ok(Self { said })
    }

    /// Whether the table says `source`.
    #[must_use]
    pub fn says(&self, source: &str) -> bool {
        self.said.contains_key(source)
    }

    /// Whether `unit` stays on this machine: its source says, under
    /// `stays`, the word its first part is. A line of such a unit is
    /// told a machine this one made only where the node's judge of
    /// what leaves answers for the session it names, whatever list
    /// opens it here and whatever fence that machine says: a made
    /// machine's own table is its sessions' to change, and so no
    /// judge of what may leave here. A line held back is left out of
    /// the answer, which says nothing of why.
    #[must_use]
    pub fn stays(&self, unit: &Unit) -> bool {
        let first = unit.parts().first();
        self.said
            .get(unit.source())
            .zip(first)
            .is_some_and(|(shaped, first)| shaped.stays.contains(&first[..]))
    }

    /// Whether `field` of `unit`'s source holds a sum, its kind
    /// `hex`. Of a unit that stays a sum is of the thing itself, as
    /// of the words of a line typed, and whoever holds what it was
    /// made with can try a guess against it: so no machine this one
    /// made is told one.
    #[must_use]
    pub fn sums(&self, unit: &Unit, field: &str) -> bool {
        let shaped = self.said.get(unit.source());
        shaped.is_some_and(|shaped| shaped.fields.get(field) == Some(&Kind::Hex))
    }

    /// Whether `unit` holds a name: it is, whole, a shape of a source
    /// the table says that has a level said as `name`. Such a unit is
    /// kept only where a sense is of that very unit and told only to
    /// such a sense, so no name reaches a cell that didn't say it.
    #[must_use]
    pub fn named(&self, unit: &Unit) -> bool {
        self.said
            .get(unit.source())
            .is_some_and(|shaped| shaped.named(unit))
    }

    /// What `line`, one a reader of `source` said, holds: the unit and
    /// each field as it is held, with why each field the source has none
    /// of was left out. Such a field's value is neither held nor said
    /// back, so a reader may say a field before every machine's table
    /// names it, and a machine whose table is older keeps the rest. It
    /// never ends: nothing of a said source is over.
    ///
    /// # Errors
    ///
    /// When the table says no such source; when the line is no object
    /// of `unit` and `fields` alone, or is its reader's word that it
    /// couldn't read the unit, an object holding `refused`; when its
    /// unit is none of the source's shapes, whole; when a field the
    /// source has holds what its kind may not, which makes the whole
    /// line suspect; or when every field it said is none of the
    /// source's, so nothing of it is left to hold. Why names the source
    /// and the field and never says a value back.
    pub fn said(&self, source: &str, line: &Value) -> Result<(Said, Vec<String>), String> {
        let Some(shaped) = self.said.get(source) else {
            return Err("this machine's table says no such source".to_owned());
        };
        let line = line.as_object().ok_or("a line is an object")?;
        if line.contains_key("refused") {
            return Err("its reader couldn't read the unit".to_owned());
        }
        if let Some(other) = line
            .keys()
            .find(|key| !matches!(&key[..], "unit" | "fields"))
        {
            return Err(format!(
                "a line of {source} holds unit and fields, not {}",
                a_key(other)
            ));
        }
        let unit = line
            .get("unit")
            .and_then(Value::as_str)
            .ok_or("a line names its unit")?;
        let unit = Unit::parse(unit)?;
        if unit.source() != source || !shaped.names(&unit) {
            return Err(format!(
                "a line of {source} is of a unit shaped as this machine's table says its are"
            ));
        }
        let said = line
            .get("fields")
            .and_then(Value::as_object)
            .ok_or("a line holds its fields as an object")?;
        let (mut fields, mut left_out) = (Fields::new(), Vec::new());
        for (field, value) in said {
            let Some(kind) = shaped.fields.get(field) else {
                left_out.push(format!("{source} has no field {}", a_key(field)));
                continue;
            };
            let held = kind
                .held(value)
                .ok_or_else(|| format!("the field {field} of {source} holds {kind}"))?;
            fields.insert(field.clone(), vec![held]);
        }
        if fields.is_empty() && !left_out.is_empty() {
            return Err(left_out.swap_remove(0));
        }
        let left_out = left_out
            .into_iter()
            .map(|why| format!("{why}, left out"))
            .collect();
        let said = Said {
            unit,
            fields,
            ends: false,
        };
        Ok((said, left_out))
    }

    /// Whether the source of what `sense` is of can ever answer it,
    /// where the table says that source; none where it says no such
    /// source, of which nothing is known here.
    ///
    /// # Errors
    ///
    /// When its unit is neither one of the source's shapes nor above
    /// one; when it is above only shapes that hold a name past it,
    /// each told to a sense of that very unit alone; when a term of
    /// it names a field the source has none of; or when no value a
    /// term names is one its field could hold or be held to.
    #[must_use]
    pub fn answers(&self, sense: &Sense) -> Option<Result<(), String>> {
        let source = sense.unit().source();
        let shaped = self.said.get(source)?;
        Some(answered(source, shaped, sense))
    }

    /// Whether `fields`, held of `unit`, are what a line of its source
    /// could have left: the unit one of its shapes, each field one of
    /// its own, holding one value as its kind holds it. So what rested
    /// under another table is let go where this one wouldn't take it.
    #[must_use]
    pub fn keeps(&self, unit: &Unit, fields: &Fields) -> bool {
        self.said.get(unit.source()).is_some_and(|shaped| {
            shaped.names(unit)
                && fields.iter().all(|(field, held)| {
                    let kind = shaped.fields.get(field);
                    let again = kind.zip(held.first()).and_then(|(kind, held)| {
                        kind.held(&Value::from(&held[..]))
                            .filter(|again| again == held)
                    });
                    held.len() == 1 && again.is_some()
                })
        })
    }
}

/// What `line` holds, one a node put to rest of a source that isn't
/// its own, read by its shape alone: a unit, and fields each holding
/// one value written as a term's is. Whether its source still says
/// them is the table's to judge once it is read ([`Sources::keeps`]).
#[must_use]
pub fn rested(line: &Map<String, Value>) -> Option<Said> {
    let unit = Unit::parse(line.get("unit")?.as_str()?).ok()?;
    let said = line.get("fields")?.as_object()?;
    if unit.source() == changes::SOURCE || said.len() > MOST_FIELDS {
        return None;
    }
    let fields: Option<Fields> = said
        .iter()
        .map(|(field, value)| {
            let value = value.as_str().filter(|value| super::is_value(value))?;
            super::is_key(field).then(|| (field.clone(), vec![value.to_owned()]))
        })
        .collect();
    Some(Said {
        unit,
        fields: fields?,
        ends: false,
    })
}

/// Whether `source`, shaped as `shaped`, can ever answer `sense`.
fn answered(source: &str, shaped: &Source, sense: &Sense) -> Result<(), String> {
    if !shaped.reaches(sense.unit()) {
        return Err(format!(
            "{source} holds no such unit: this machine's table says how its units are shaped"
        ));
    }
    if !shaped.tells(sense.unit()) {
        return Err(format!(
            "{source} tells a named unit only to a sense of that very unit, and this one is \
             above nothing else: say the unit whole, each part of its name"
        ));
    }
    if let Some(field) = sense
        .fields()
        .find(|field| !shaped.fields.contains_key(*field))
    {
        return Err(format!("{source} has no field {field}"));
    }
    for (field, values) in sense.terms() {
        let Some(kind) = shaped.fields.get(field) else {
            continue;
        };
        let (counts, times) = (*kind == Kind::Count, *kind == Kind::Time);
        let could = |value: &String| {
            let held = kind.held(&Value::from(&value[..]));
            range::could(value, counts, times) || held.is_some_and(|held| held == *value)
        };
        if !values.iter().any(could) {
            let of = format!("{field} of {source}");
            return Err(range::none_could(&of, kind, values, counts || times));
        }
    }
    Ok(())
}

/// The source `name` as `written` says it, held to the bounds.
fn source_of(name: &str, written: Written) -> Result<Source, String> {
    let Named(fields) = written.fields;
    if !(1..=MOST_SHAPES).contains(&written.units.len()) {
        return Err(format!(
            "{name} has 1 to {MOST_SHAPES} shapes of unit, not {}",
            written.units.len()
        ));
    }
    let mut shapes = Vec::new();
    for (at, shape) in written.units.iter().enumerate() {
        let place = at + 1;
        if !(1..=super::DEEPEST).contains(&shape.len()) {
            return Err(format!(
                "unit {place} of {name} has 1 to {} levels, not {}",
                super::DEEPEST,
                shape.len()
            ));
        }
        let levels: Option<Vec<Level>> = shape.iter().map(level).collect();
        shapes.push(levels.ok_or_else(|| {
            format!(
                "unit {place} of {name} holds a level that is neither `id`, `stamp`, `name` nor \
                 a list of 1 to {MOST_WORDS} words"
            )
        })?);
    }
    if !(1..=MOST_FIELDS).contains(&fields.len()) {
        return Err(format!(
            "{name} has 1 to {MOST_FIELDS} fields, not {}",
            fields.len()
        ));
    }
    let mut kinds = BTreeMap::new();
    for (at, (field, kind)) in fields.into_iter().enumerate() {
        let place = at + 1;
        if !super::is_key(&field) || [super::ON, super::INTO].contains(&&field[..]) {
            return Err(format!(
                "field {place} of {name} is named by none: a field is 1 to {} lowercase letters, \
                 and neither `{}` nor `{}`",
                super::LONGEST_SOURCE,
                super::ON,
                super::INTO
            ));
        }
        let kind = match &kind {
            Value::String(named) => Kind::named(named),
            listed => words(listed).map(Kind::Words),
        };
        let kind = kind.ok_or_else(|| {
            format!(
                "the field {field} of {name} is of no kind: count, time, stamp, hex, id, or a \
                 list of 1 to {MOST_WORDS} words"
            )
        })?;
        if kinds.insert(field.clone(), kind).is_some() {
            return Err(format!("{name} says the field {field} twice"));
        }
    }
    let stays = match &written.stays {
        None => BTreeSet::new(),
        Some(listed) => words(listed).ok_or_else(|| {
            format!("`stays` of {name} is a list of 1 to {MOST_WORDS} words, none twice")
        })?,
    };
    let opens = |word: &String| {
        shapes
            .iter()
            .any(|shape| matches!(shape.first(), Some(Level::Words(first)) if first.contains(word)))
    };
    if let Some(word) = stays.iter().find(|word| !opens(word)) {
        return Err(format!(
            "`stays` of {name} says {word}, which opens no unit of {name}: a word that stays is \
             one a unit's first part may be"
        ));
    }
    let sentences = described::Sentences::written(name, &kinds, written.about, written.means)?;
    Ok(Source {
        shapes,
        fields: kinds,
        stays,
        sentences,
    })
}

/// The level `written` says: `id`, `stamp`, `name`, or a list of
/// words.
fn level(written: &Value) -> Option<Level> {
    match written {
        Value::String(kind) if kind == "id" => Some(Level::Id),
        Value::String(kind) if kind == "stamp" => Some(Level::Stamp),
        Value::String(kind) if kind == "name" => Some(Level::Name),
        Value::String(_) => None,
        listed => words(listed).map(Level::Words),
    }
}

/// The words `written` lists: 1 to [`MOST_WORDS`] of them, each a
/// word and none twice.
fn words(written: &Value) -> Option<BTreeSet<String>> {
    let listed = written.as_array()?;
    let words: BTreeSet<String> = listed
        .iter()
        .filter_map(Value::as_str)
        .filter(|word| is_word(word))
        .map(str::to_owned)
        .collect();
    ((1..=MOST_WORDS).contains(&listed.len()) && words.len() == listed.len()).then_some(words)
}

/// Whether `word` may be one of a list: 1 to 32 lowercase letters,
/// digits and `-`, opening with a letter, so it is a part of a path
/// and a term's value both.
fn is_word(word: &str) -> bool {
    (1..=LONGEST_WORD).contains(&word.len())
        && word.starts_with(|first: char| first.is_ascii_lowercase())
        && word
            .bytes()
            .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == b'-')
}

/// Whether `id` is one: one run of 1 to 32 capitals and digits. No
/// lowercase letter, no dot and nothing that parts one word from the
/// next is in it, so it spells no sentence and names no file.
fn is_id(id: &str) -> bool {
    (1..=LONGEST_ID).contains(&id.len())
        && id
            .bytes()
            .all(|each| each.is_ascii_uppercase() || each.is_ascii_digit())
}

/// Whether `stamp` is one: digits, a dot and digits, at most 30 bytes.
fn is_stamp(stamp: &str) -> bool {
    let digits = |said: &str| !said.is_empty() && said.bytes().all(|each| each.is_ascii_digit());
    stamp.len() <= LONGEST_STAMP
        && stamp
            .split_once('.')
            .is_some_and(|(whole, part)| digits(whole) && digits(part))
}

/// `key` as a refusal says it back: itself where a term's key could be
/// it, since those are letters alone, and otherwise only that it is
/// none, so nothing a reader wrote is said back unchecked.
fn a_key(key: &str) -> &str {
    if super::is_key(key) {
        key
    } else {
        "one that no field is named by"
    }
}

#[cfg(test)]
mod tests;
