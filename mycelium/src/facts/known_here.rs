//! What a machine says in a word this build may not know, read as
//! the nearest this build can act on: its state, whom it is held
//! for, and its accelerators; and how such a word is shown to the
//! log.

use serde::Deserialize as _;

use super::{Accelerator, AcceleratorKind, HeldFor, Readiness};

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
    let state = crate::heard::word(from)?;
    Ok(Readiness::deserialize(&state).unwrap_or_else(|_| {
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
    let held = crate::heard::word(from)?;
    Ok(HeldFor::deserialize(&held).unwrap_or_else(|_| {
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
    let serde_json::Value::Array(said) = crate::heard::word(from)? else {
        return Ok(None);
    };
    let mut known = Vec::new();
    for one in said {
        let (Some(kind), Some(driver)) = (
            one.get("kind"),
            one.get("driver").and_then(serde_json::Value::as_str),
        ) else {
            return Ok(None);
        };
        match AcceleratorKind::deserialize(kind) {
            Ok(kind) => known.push(Accelerator {
                kind,
                driver: driver.to_owned(),
            }),
            Err(_) => super::passed_over("an accelerator's kind", kind, "is left out"),
        }
    }
    Ok(Some(known))
}

/// Tells the log that `what` was said in the shape `word` has, as
/// [`unknown`] does, where no word of that shape is one a later
/// build would mean: text is told as text and never by its words,
/// so what a machine says there spends no more of the log's lines
/// than there are shapes.
pub(super) fn misshapen(what: &str, word: &serde_json::Value, reads: &str) {
    if word.is_string() {
        super::said_unknown(what, "text", reads);
    } else {
        unknown(what, word, reads);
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
