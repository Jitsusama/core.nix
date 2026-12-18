//! What a machine says in a word this build may not know, read as
//! the nearest this build can act on: its state, whom it is held
//! for, and its accelerators; and how such a word is shown to the
//! log. And whether the person is at this machine, read of its file
//! by one look that waits on nothing.

use serde::Deserialize as _;

use super::{Accelerator, AcceleratorKind, HeldFor, HereMark, Readiness};
use crate::heard::misread;

/// The state a machine says, where this build knows it. One it
/// doesn't, a word or any other shape a later build may say, reads as
/// out of reach: no work goes there, and what reads a machine out of
/// reach as lost, as `health` does, reads this one so until the
/// program is a build that knows the state. That is the nearest a
/// reader can act on, and far nearer than no machine at all. The log
/// is told ([`super::passed_over`]). Only a machine that says no state is
/// refused.
///
/// A node and the program beside it differ by days on every machine,
/// since a take moves the node and a switch moves the program. Read
/// strictly, one machine in a state the older of the two didn't know
/// cost it every machine in the answer: on 7 December a program older
/// than `stopped` read none once one read so, and run asks were placed
/// blind for 55 minutes.
///
/// Over a link the state read here is set aside, since the end that
/// hears a machine says itself that it is ready, so the line then
/// tells only that the two builds differ.
pub(super) fn state<'de, D>(from: D) -> Result<Readiness, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let state = misread::word("state", from)?;
    Ok(Readiness::deserialize(&state).unwrap_or_else(|_| {
        misread::lost("state", &state);
        unknown("a machine's state", &state, "reads as out of reach");
        Readiness::Unreachable
    }))
}

/// Whom a machine is held for, where this build knows the word. One
/// it doesn't, or any other shape, reads as held as it is booked, as
/// a machine is whose node says nothing of it, where read strictly it
/// cost a reader the machine and every other in the answer
/// ([`state`]). The log is told ([`super::passed_over`]).
pub(super) fn held_for<'de, D>(from: D) -> Result<HeldFor, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let held = misread::word("held_for", from)?;
    Ok(HeldFor::deserialize(&held).unwrap_or_else(|_| {
        misread::lost("held_for", &held);
        let reads = "reads as held as it is booked";
        unknown("whom a machine is held for", &held, reads);
        HeldFor::AsBooked
    }))
}

/// A machine's accelerators as it says them, those of a kind this
/// build knows. One of a kind it doesn't is left out, since no work
/// asks for a kind this build can't name, where read strictly it cost
/// a reader the machine and every other in the answer ([`state`]).
/// The log is told ([`super::passed_over`]). A word that is no list,
/// or holds one that names no kind or no driver in text, is none
/// said: its accelerators read as unknown, as they do where it says
/// none, and the rest of its record is read.
pub(super) fn accelerators<'de, D>(from: D) -> Result<Option<Vec<Accelerator>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    const KEY: &str = "accelerators";
    let said = match misread::word(KEY, from)? {
        serde_json::Value::Array(said) => said,
        other => {
            misread::lost(KEY, &other);
            return Ok(None);
        }
    };
    // Each is judged for its shape before the log is told of any,
    // so a list read as none said tells of no kind left out of it.
    let Some(said) = said.iter().map(shaped).collect::<Option<Vec<_>>>() else {
        misread::note(KEY);
        return Ok(None);
    };
    let mut known = Vec::new();
    for (kind, driver) in said {
        if let Ok(kind) = AcceleratorKind::deserialize(kind) {
            let driver = driver.to_owned();
            known.push(Accelerator { kind, driver });
        } else {
            misread::note(KEY);
            super::passed_over("an accelerator's kind", kind, "is left out");
        }
    }
    Ok(Some(known))
}

/// The kind and the driver `one` names, where it is in the shape of
/// an accelerator: a kind in any word, and a driver in text.
fn shaped(one: &serde_json::Value) -> Option<(&serde_json::Value, &str)> {
    Some((one.get("kind")?, one.get("driver")?.as_str()?))
}

/// Whether the person is at a machine, as another machine's node
/// said it ([`super::Machine::here_mark`]), or none where the word
/// isn't one, a map with a mark this build knows: so a newer node's
/// word costs its record only this, never the whole machine, and
/// what can't be read is never taken as either.
pub(super) fn here_mark<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<HereMark>, D::Error> {
    const KEY: &str = "here_mark";
    Ok(misread::mapped(KEY, misread::word(KEY, said)?))
}

impl HereMark {
    /// The mark `file` holds as [`Self::read`] says it, by one look
    /// that waits on nothing: for a reader on a thread that must
    /// not be held, as a node judging an ask is. A file that reads
    /// empty then holds no word, though its desktop may be a moment
    /// from writing one.
    #[must_use]
    pub fn read_once(file: &std::path::Path) -> Option<Self> {
        // A clock at the end of time finds no file written lately,
        // so none is waited on and read again.
        Self::read_by(file, || i64::MAX, || ())
    }
}

/// Tells the log that `what` was said in the shape `word` has, where
/// no word of that shape is one a later build would mean: text is
/// told as text and never by its words, and a word that came as
/// null as null or past reading ([`unknown`]), so what a machine
/// says there writes no more lines than there are shapes
/// ([`said_shape`]).
pub(crate) fn misshapen(what: &str, word: &serde_json::Value, reads: &str) {
    let shown = match word {
        serde_json::Value::String(_) => "text".to_owned(),
        serde_json::Value::Null => "null or past reading".to_owned(),
        other => shown(other),
    };
    said_shape(what, &shown, reads);
}

/// How many lines an hour tell of a word by its shape alone, or by
/// what was left out of it: more than there are such lines, each in
/// this build's own words, so none waits on another, and none
/// spends a line a state unknown here is told by
/// ([`super::passed_over`]).
const SHAPES_SAID: usize = 64;

/// Tells the log that `what` was said as `shown`, this build's own
/// word for a shape or for what it left out, and so `reads` as it
/// says: once an hour each, on a list of their own
/// ([`SHAPES_SAID`]). The line names no machine, since what reads
/// one field can't see whose it is.
pub(super) fn said_shape(what: &str, shown: &str, reads: &str) {
    super::said_of_late!(SHAPES, SHAPES_SAID);
    if super::says_by(&SHAPES, &format!("{what} {shown}")) {
        said!("{what} was said as {shown}, which this build doesn't know and {reads}");
    }
}

/// Tells the log that `what` was said as `word`, as
/// [`super::passed_over`] does. A word that came as null is said as
/// null or past reading: a word that can't be read at all is read as
/// null, and the two can't be told apart here.
pub(super) fn unknown(what: &str, word: &serde_json::Value, reads: &str) {
    if word.is_null() {
        super::said_unknown(what, "null or past reading", reads);
    } else {
        super::passed_over(what, word, reads);
    }
}

/// A state this build doesn't know, as the log shows it. A word is
/// another machine's, set between this node's own: its first 32
/// characters between backticks, each that is no letter, digit, dash
/// or underscore as `?`, so it can neither close the quote nor begin
/// a line. Anything else is named by its shape.
pub(crate) fn shown(state: &serde_json::Value) -> String {
    match state {
        serde_json::Value::String(word) => {
            let plain = |one: char| one.is_ascii_alphanumeric() || matches!(one, '-' | '_');
            let word: String = (word.chars().take(32))
                .map(|one| if plain(one) { one } else { '?' })
                .collect();
            format!("`{word}`")
        }
        serde_json::Value::Null => "nothing".to_owned(),
        serde_json::Value::Bool(_) => "a yes or no".to_owned(),
        serde_json::Value::Number(_) => "a number".to_owned(),
        serde_json::Value::Array(_) => "a list".to_owned(),
        serde_json::Value::Object(_) => "a map".to_owned(),
    }
}
