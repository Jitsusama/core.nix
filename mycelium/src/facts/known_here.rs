//! What a machine says in a word this build may not know, read as
//! the nearest this build can act on: its state, and whom it is held
//! for.

use serde::Deserialize as _;

use super::{HeldFor, Readiness};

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

/// Tells the log that `what` was said as `word`, as
/// [`super::passed_over`] does. A word that came as null is said as
/// null or past reading: a word that can't be read at all is read as
/// null, and the two can't be told apart here.
fn unknown(what: &str, word: &serde_json::Value, reads: &str) {
    if word.is_null() {
        super::said_unknown(what, "null or past reading", reads);
    } else {
        super::passed_over(what, word, reads);
    }
}
