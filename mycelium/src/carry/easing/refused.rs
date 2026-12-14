//! What a session says ahead of any ask of being carried off its
//! machine.
//!
//! A harness whose session holds what no other machine takes says so
//! in the session's presence, in a line of its own words, so that a
//! look passes the session over and its refusal spends none of the
//! day's carries. A harness may say it under either of two keys,
//! `refusesCarry` and `refusesRooms`, or under both, and a session
//! saying only a key its node doesn't read is weighed as one that
//! said nothing, so both are read.

use serde_json::Value;

use crate::carry::ease::SaidAhead;
use crate::record::Session;

/// The keys it is said under, in the order they are read.
const KEYS: [&str; 2] = ["refusesCarry", "refusesRooms"];

/// What the session's presence says ahead of being carried: why it
/// would refuse, in a line of its own words. The first key that
/// says anything is the one read, a key absent or `null` saying
/// nothing; with nothing said under either, the session is weighed as
/// any is. Said in any other shape, an empty line too, it can't be
/// read, whatever the key after it says, which is read only where
/// the one before it says nothing.
pub(super) fn said_ahead(session: &Session) -> SaidAhead {
    let said = KEYS
        .iter()
        .filter_map(|key| session.presence.get(*key))
        .find(|said| !said.is_null());
    match said {
        None => SaidAhead::Unsaid,
        Some(Value::String(why)) if !why.trim().is_empty() => SaidAhead::Refused(why.clone()),
        Some(_) => SaidAhead::Untold,
    }
}
