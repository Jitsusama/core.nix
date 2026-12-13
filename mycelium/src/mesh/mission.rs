//! A session's mission, as its presence says it under `mission`: why
//! the session exists and what ends it, judged here and nowhere else.
//!
//! The shape is exact. A mission is an object of five keys and no
//! other: `purpose`, a line ([`LINE_MOST`]); `end`, an object of one
//! key, `when` with a line or `standing` with `keeper`, `owner` or
//! `lead`; `by`, `starter` or `cell`; `at`, a real moment written as
//! JavaScript's `toISOString` writes one; and `changes`, a whole
//! number from 0 to [`CHANGES_MOST`]. A presence with no such key says
//! no mission, which is no fault. One whose `mission` is anything
//! else carries none: the rest of it is read as if the key were not
//! there, and the log says why once ([`Told`]).
//!
//! A presence is read into its session's record where its `doing` is
//! (`super::session`), so the record holds the one judged shape or
//! none, and whatever reads a record's `mission` again reads it by
//! [`kept`], which is the same judging.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use serde::Deserialize as _;
use serde_json::Value;

use crate::record::{Ends, Mission, SaidBy, Stands};

/// The most bytes of UTF-8 a line of a mission may hold: its `purpose`,
/// and the `when` of its `end`.
pub const LINE_MOST: usize = 240;

/// The greatest `changes` a mission may say, 2^53 - 1: the greatest
/// whole number a reader in JavaScript holds without losing its last
/// digits.
pub const CHANGES_MOST: u64 = (1 << 53) - 1;

/// The most sessions the log is told of ([`Told`]).
pub const TOLD_MOST: usize = 1024;

/// The five keys of a mission, each with the words that say it is not
/// there.
const KEYS: [(&str, &str); 5] = [
    ("purpose", "mission.purpose is missing"),
    ("end", "mission.end is missing"),
    ("by", "mission.by is missing"),
    ("at", "mission.at is missing"),
    ("changes", "mission.changes is missing"),
];

/// The words of each way a line of a mission fails, which name the key
/// it is said under.
struct Line {
    /// It is no string.
    unwritten: &'static str,
    /// It holds nothing.
    empty: &'static str,
    /// It holds more than [`LINE_MOST`] bytes.
    long: &'static str,
    /// It holds a control character, a line's end among them.
    control: &'static str,
    /// It holds a line or a paragraph separator, which ends a line as
    /// no control character does.
    parted: &'static str,
}

/// How a `purpose` fails.
const PURPOSE: Line = Line {
    unwritten: "mission.purpose is not a string",
    empty: "mission.purpose is empty",
    long: "mission.purpose is longer than 240 bytes",
    control: "mission.purpose holds a control character",
    parted: "mission.purpose holds a line separator",
};

/// How the `when` of an `end` fails.
const WHEN: Line = Line {
    unwritten: "mission.end.when is not a string",
    empty: "mission.end.when is empty",
    long: "mission.end.when is longer than 240 bytes",
    control: "mission.end.when holds a control character",
    parted: "mission.end.when holds a line separator",
};

/// A time as `toISOString` writes one, a `d` standing where a digit
/// does: 24 characters, with its milliseconds and its `Z`.
const AT_WRITTEN: &[u8; 24] = b"dddd-dd-ddTdd:dd:dd.dddZ";

/// The mission `said` is, where it is one: the value a presence says
/// under `mission`, held to the shape this file's opening tells.
///
/// # Errors
///
/// When it is of any other shape, in the words of the first way it
/// fails: that it is no object, then a key that is none of its five,
/// then the first of the five it lacks, then the first of them, in
/// their order, whose own value fails. The words name the key and are
/// this file's own, one sentence a way: they say nothing a mission
/// held, which is its session's to write, so a line too long is told
/// as past its bound and never by its length.
pub fn read(said: &Value) -> Result<Mission, &'static str> {
    let said = said.as_object().ok_or("mission is not an object")?;
    if said
        .keys()
        .any(|key| KEYS.iter().all(|(known, _)| key != *known))
    {
        return Err("mission holds a key that is none of its five");
    }
    let key = |at: usize| said.get(KEYS[at].0).ok_or(KEYS[at].1);
    let (purpose, end, by, at, changes) = (key(0)?, key(1)?, key(2)?, key(3)?, key(4)?);
    Ok(Mission {
        purpose: line(purpose, &PURPOSE)?,
        end: ends(end)?,
        by: said_by(by)?,
        at: written_at(at)?,
        changes: counted(changes)?,
    })
}

/// The mission `said` is, where it is one ([`read`]), and none where it
/// is of any other shape: how a record's `mission` is read again by
/// whatever holds a record, so no reader is given another shape.
#[must_use]
pub fn kept(said: &Value) -> Option<Box<Mission>> {
    read(said).ok().map(Box::new)
}

/// What a record says as its session's mission, as whatever reads a
/// record's text reads it: the mission it is ([`kept`]), and none
/// where it says none or one of any other shape, as a later build
/// may, so that costs a reader the word and not the record.
pub(crate) fn in_a_record<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Box<Mission>>, D::Error> {
    let said = Option::<Value>::deserialize(said)?;
    Ok(said.and_then(|said| kept(&said)))
}

/// The line `said` is, or which of `faults` says how it fails: a
/// string, not empty, of [`LINE_MOST`] bytes at most, with no control
/// character and no line or paragraph separator in it.
fn line(said: &Value, faults: &Line) -> Result<String, &'static str> {
    let said = said.as_str().ok_or(faults.unwritten)?;
    if said.is_empty() {
        return Err(faults.empty);
    }
    if said.len() > LINE_MOST {
        return Err(faults.long);
    }
    if said.chars().any(char::is_control) {
        return Err(faults.control);
    }
    if said.contains(['\u{2028}', '\u{2029}']) {
        return Err(faults.parted);
    }
    Ok(said.to_owned())
}

/// What `said`, a mission's `end`, says ends it: an object of exactly
/// one key, `when` with a line or `standing` with one of its three
/// words.
fn ends(said: &Value) -> Result<Ends, &'static str> {
    let said = said.as_object().ok_or("mission.end is not an object")?;
    let mut keys = said.iter();
    let (Some((key, under)), None) = (keys.next(), keys.next()) else {
        return Err(match said.len() {
            0 => "mission.end holds no key",
            2 => "mission.end holds two keys",
            _ => "mission.end holds more than two keys",
        });
    };
    match (key.as_str(), under.as_str()) {
        ("when", _) => line(under, &WHEN).map(Ends::When),
        ("standing", Some("keeper")) => Ok(Ends::Standing(Stands::Keeper)),
        ("standing", Some("owner")) => Ok(Ends::Standing(Stands::Owner)),
        ("standing", Some("lead")) => Ok(Ends::Standing(Stands::Lead)),
        ("standing", _) => Err("mission.end.standing is not keeper, owner or lead"),
        _ => Err("mission.end holds a key that is neither when nor standing"),
    }
}

/// Who `said`, a mission's `by`, says said it.
fn said_by(said: &Value) -> Result<SaidBy, &'static str> {
    match said.as_str() {
        Some("starter") => Ok(SaidBy::Starter),
        Some("cell") => Ok(SaidBy::Cell),
        _ => Err("mission.by is neither starter nor cell"),
    }
}

/// When `said`, a mission's `at`, says it was said, as it is written:
/// laid out as [`AT_WRITTEN`] is, and a moment there is, so no month
/// past the twelfth, no day its month lacks, no hour past 23 and no
/// minute or second past 59. It is kept as written, which is the one
/// way such a moment is written.
fn written_at(said: &Value) -> Result<String, &'static str> {
    let said = said.as_str().ok_or("mission.at is not a string")?;
    let written = said.len() == AT_WRITTEN.len()
        && said.bytes().zip(AT_WRITTEN).all(|(byte, laid)| {
            if *laid == b'd' {
                byte.is_ascii_digit()
            } else {
                byte == *laid
            }
        });
    if !written {
        return Err("mission.at is not written as toISOString writes a time");
    }
    if moment(said).is_none() {
        return Err("mission.at is no real moment");
    }
    Ok(said.to_owned())
}

/// The moment `written` names, where it is laid out as [`AT_WRITTEN`]
/// is and its numbers are a day there is and a time of that day.
fn moment(written: &str) -> Option<jiff::civil::DateTime> {
    /// The number `written` holds from `from` up to `to`.
    fn part<T: std::str::FromStr>(written: &str, from: usize, to: usize) -> Option<T> {
        written.get(from..to)?.parse().ok()
    }
    let nanoseconds = part::<i32>(written, 20, 23)? * 1_000_000;
    jiff::civil::DateTime::new(
        part(written, 0, 4)?,
        part(written, 5, 7)?,
        part(written, 8, 10)?,
        part(written, 11, 13)?,
        part(written, 14, 16)?,
        part(written, 17, 19)?,
        nanoseconds,
    )
    .ok()
}

/// How many changes `said`, a mission's `changes`, counts: a whole
/// number from 0 to [`CHANGES_MOST`], written as one. A number written
/// with a fraction or an exponent is no whole number here, whatever it
/// comes to, but one that comes to more than the bound is said to be
/// past it, as is one too great to be held as written.
fn counted(said: &Value) -> Result<u64, &'static str> {
    let past = match said.as_u64() {
        Some(count) if count <= CHANGES_MOST => return Ok(count),
        Some(_) => true,
        // Every number from 2^53 up that a float holds is whole.
        None => (said.as_f64()).is_some_and(|count| count >= 9_007_199_254_740_992.0),
    };
    Err(if past {
        "mission.changes is past 9007199254740991"
    } else {
        "mission.changes is not a whole number from 0"
    })
}

/// What the log was told of missions that are not kept, for as long as
/// this process runs: each session told of, by its id, with the words
/// of each way its mission failed. A presence is read at every look,
/// thousands of times in its session's life, so the log is told once
/// of a session and a way: the same session failing the same way
/// again says nothing more, and failing another way says that way
/// once. A node started again tells each once more.
///
/// It keeps [`TOLD_MOST`] sessions and no more, each with as many ways
/// as this file has words for. Past that a session not yet told of is
/// neither kept nor told, the log saying once that it is so: a session
/// let go for another would be told again at the next look while its
/// mission still failed, and with more failing than are kept every
/// look would fill the log. A session kept is still told a way it
/// has not failed in before.
struct Told {
    /// The ways each session failed that the log was told, by its id.
    of: BTreeMap<String, Vec<&'static str>>,
    /// Whether the log was told that no other session's is said.
    full: bool,
}

/// What the log is to be told of a mission that is not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Says {
    /// Nothing: it was told already, or its session is past those kept.
    Nothing,
    /// Why this one is not kept.
    Why,
    /// That as many sessions as are kept were told of, and no other is.
    Full,
}

impl Told {
    /// What the log is to be told now of `session`, whose mission
    /// failed as `fault` says, which is kept as told.
    fn says(&mut self, session: &str, fault: &'static str) -> Says {
        if let Some(told) = self.of.get_mut(session) {
            if told.contains(&fault) {
                return Says::Nothing;
            }
            told.push(fault);
            return Says::Why;
        }
        if self.of.len() >= TOLD_MOST {
            let told = std::mem::replace(&mut self.full, true);
            return if told { Says::Nothing } else { Says::Full };
        }
        self.of.insert(session.to_owned(), vec![fault]);
        Says::Why
    }
}

/// What this process told its log ([`Told`]).
static TOLD: Mutex<Told> = Mutex::new(Told {
    of: BTreeMap::new(),
    full: false,
});

/// The mission the presence of `session` says, where it says one that
/// holds its shape ([`read`]); none where it says none, which `said`
/// being none is, and none where what it says is of any other shape,
/// which the log is told once of a session and a way ([`Told`]). The
/// session is named as the log names one where a presence is kept, by
/// its id, and the way in this file's own words: nothing the mission
/// held is said.
pub(super) fn judged(said: Option<&Value>, session: &str) -> Option<Box<Mission>> {
    let fault = match read(said?) {
        Ok(mission) => return Some(Box::new(mission)),
        Err(fault) => fault,
    };
    let says = TOLD
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .says(session, fault);
    match says {
        Says::Nothing => {}
        Says::Why => said!(
            "the presence of {session} says a mission that is not kept, so its session is \
             listed with none: {fault}"
        ),
        Says::Full => said!(
            "{TOLD_MOST} sessions' presences said a mission that is not kept, as many as \
             this node keeps to say each once, so it says no other session's until it \
             starts again"
        ),
    }
    None
}
