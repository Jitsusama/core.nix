//! A session's mission, as its presence says it under `mission`: why
//! the session exists and what ends it, judged here and nowhere else.
//!
//! The shape is exact. A mission is an object of five keys and no
//! other: `purpose`, a line ([`LINE_BYTES_MOST`]); `end`, an object of
//! one key, `when` with a line or `standing` with `keeper`, `owner` or
//! `lead`; `by`, `starter` or `cell`; `at`, a real moment written as
//! JavaScript's `toISOString` writes one; and `changes`, a whole
//! number from 0 to [`CHANGES_MOST`]. A presence with no such key says
//! no mission, which is no fault. One whose `mission` is anything
//! else carries none: the rest of it is read as if the key were not
//! there.
//!
//! A presence is read into its session's record where its `doing` is
//! (`super::session`), so the record holds the one judged shape or
//! none, and whatever reads a record's `mission` again reads it by
//! [`kept`], which is the same judging. The judging says nothing in
//! any log: [`read`] answers the way a mission failed, and the node
//! that lists its session tells its own log of it, once of a session
//! and a way (`node/missions.rs`).

use serde::Deserialize as _;
use serde_json::Value;

use crate::record::{Ends, Mission, SaidBy, Stands};

/// The most bytes of UTF-8 a line of a mission may hold: its `purpose`,
/// and the `when` of its `end`.
pub const LINE_BYTES_MOST: usize = 240;

/// The greatest `changes` a mission may say, 2^53 - 1: the greatest
/// whole number a reader in JavaScript holds without losing its last
/// digits.
pub const CHANGES_MOST: u64 = (1 << 53) - 1;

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
    /// It holds more than [`LINE_BYTES_MOST`] bytes.
    long: &'static str,
    /// It holds a control character, a line's end among them.
    control: &'static str,
    /// It holds a line or a paragraph separator, which ends a line as
    /// no control character does.
    parted: &'static str,
    /// It holds a mark that turns the direction its line is drawn in
    /// ([`crate::forage::turns_direction`]).
    turned: &'static str,
    /// It holds a tag ([`tag`]), which draws as nothing and spells
    /// words of its own.
    tagged: &'static str,
    /// It holds any other character that draws as nothing where it
    /// stands, or a noncharacter, which no font draws ([`hides`]).
    unseen: &'static str,
    /// It holds a format character that is none of those, which a
    /// log line would escape ([`crate::declared::escaped`]).
    formed: &'static str,
}

/// How a `purpose` fails.
const PURPOSE: Line = Line {
    unwritten: "mission.purpose is not a string",
    empty: "mission.purpose is empty",
    long: "mission.purpose is longer than 240 bytes",
    control: "mission.purpose holds a control character",
    parted: "mission.purpose holds a line separator",
    turned: "mission.purpose holds a direction-turning character",
    tagged: "mission.purpose holds a tag character",
    unseen: "mission.purpose holds an unseen character",
    formed: "mission.purpose holds a format character",
};

/// How the `when` of an `end` fails.
const WHEN: Line = Line {
    unwritten: "mission.end.when is not a string",
    empty: "mission.end.when is empty",
    long: "mission.end.when is longer than 240 bytes",
    control: "mission.end.when holds a control character",
    parted: "mission.end.when holds a line separator",
    turned: "mission.end.when holds a direction-turning character",
    tagged: "mission.end.when holds a tag character",
    unseen: "mission.end.when holds an unseen character",
    formed: "mission.end.when holds a format character",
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
/// as past its bound and never by its length, and a character a line
/// may not hold by its kind and never as itself.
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
/// string, not empty, of [`LINE_BYTES_MOST`] bytes at most, and plain,
/// with no control character in it, no line or paragraph separator,
/// and no other character that can make a line read as what it
/// isn't. Which those are is asked of the places that say so for the
/// crate, and no list here says it again: a mark that turns a line's
/// direction ([`crate::forage::turns_direction`]); a character that
/// draws as nothing ([`crate::forage::unseen`]), as a joiner, a soft
/// hyphen, a filler, a variation selector and every point of the
/// tags' block and past it are; a noncharacter, which no font draws
/// ([`crate::forage::noncharacter`]); and any other format character,
/// which the node's log escapes ([`crate::declared::escaped`]). A
/// reader draws a mission's line as it is, where a cleaning strips
/// such a character and a log line escapes it, so here each is
/// refused, wherever it stands, but one: a variation selector of
/// U+FE00 to U+FE0F straight after a character it could draw picks
/// that character's form and hides nothing, so an emoji drawn by one
/// is kept ([`hides`]), where one past the tags (U+E0100 to U+E01EF)
/// is refused wherever it stands. A joiner is refused wherever it
/// stands, and an emoji joined by one with it, since one beside a
/// letter carries what nobody sees. The fault names the character's
/// kind, the first of those kinds the line holds, in this order.
fn line(said: &Value, faults: &Line) -> Result<String, &'static str> {
    let said = said.as_str().ok_or(faults.unwritten)?;
    if said.is_empty() {
        return Err(faults.empty);
    }
    if said.len() > LINE_BYTES_MOST {
        return Err(faults.long);
    }
    if said.chars().any(char::is_control) {
        return Err(faults.control);
    }
    if said.contains(['\u{2028}', '\u{2029}']) {
        return Err(faults.parted);
    }
    if said.chars().any(crate::forage::turns_direction) {
        return Err(faults.turned);
    }
    if hides(said) {
        let tagged = said.chars().any(tag);
        return Err(if tagged { faults.tagged } else { faults.unseen });
    }
    if said.chars().any(crate::declared::escaped) {
        return Err(faults.formed);
    }
    Ok(said.to_owned())
}

/// Whether `said` holds a character that draws as nothing where it
/// stands: any that [`crate::forage::unseen`] names, but a variation
/// selector of U+FE00 to U+FE0F straight after a character it could
/// draw ([`takes_a_selector`]), as the one that draws a heart as an
/// emoji is. One at a line's start, after a character it could not
/// draw or after another selector draws nothing, a byte nobody sees,
/// and is unseen as any other, and so is a selector past the tags
/// (U+E0100 to U+E01EF) wherever it stands.
///
/// So is a noncharacter ([`crate::forage::noncharacter`]), U+FDD0 to
/// U+FDEF and the last two points of each plane, wherever it stands:
/// no font draws one, so a run of them carries what nobody sees as a
/// run of selectors does. Two of them are the marks the crate's own
/// tables are lined up by (`swarm::COUNTS_AT`, `swarm::DOING_AT`),
/// which every text drawn there is cleaned of; no table draws a
/// mission's line, and none a table may come to draw holds a mark.
fn hides(said: &str) -> bool {
    let mut before = None;
    said.chars().any(|each| {
        let draws = matches!(each, '\u{FE00}'..='\u{FE0F}') && before.is_some_and(takes_a_selector);
        before = Some(each);
        (crate::forage::unseen(each) && !draws) || crate::forage::noncharacter(each)
    })
}

/// Whether a variation selector straight after `before` could pick
/// how it is drawn: a character past ASCII that is drawn itself, so
/// none that draws as nothing, another selector among them, no
/// space, no braille blank and no noncharacter. This follows
/// `forage::one_line`, which keeps a selector after just such a
/// character and leaves it out anywhere else. That function says so
/// of a whole text and of no one place in it, so it is said again
/// here, and a case runs both over the same lines
/// (`mesh/tests/mission/plain.rs`), so neither moves alone.
fn takes_a_selector(before: char) -> bool {
    !before.is_ascii()
        && !crate::forage::unseen(before)
        && !before.is_whitespace()
        && before != crate::forage::BRAILLE_BLANK
        && !crate::forage::noncharacter(before)
}

/// Whether `each` is a tag, a character of Unicode's block of them.
/// This refuses nothing by itself: every tag is one that draws as
/// nothing ([`crate::forage::unseen`]), and this says only which
/// words such a character is refused in.
const fn tag(each: char) -> bool {
    matches!(each, '\u{E0000}'..='\u{E007F}')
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
