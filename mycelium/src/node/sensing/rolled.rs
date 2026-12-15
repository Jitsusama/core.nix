//! The session a cell's log rolled from, whose senses it may keep.
//!
//! A session's log past a size rolls over into a fresh log as it is
//! compacted, and the fresh log is a session of its own that says the
//! same senses by the same ids. Its presence names the one it rolled
//! from as `rolled_from`, a session's id. The name is the presence's
//! own word, and nothing dates the roll: the log that rolled, opened
//! again, is a live session beside the fresh one, which names it still.
//! So a session is named here only where it can no longer say a sense
//! itself, and the tray hands on what it held only to the same cell
//! ([`super::super::sensed`]).

use crate::record::{Session, State};

/// The session `session`'s presence names as the one its log rolled
/// from, of `sessions`: none where it names none, or itself, or one
/// that stands busy, idle or unreachable, whose senses are its own
/// still, or one another holder keeps than `session`'s. Where either
/// says no holder, as where sessions run as the node's own account,
/// the cell's address alone bounds what is handed on.
pub(in crate::node) fn from(session: &Session, sessions: &[Session]) -> Option<String> {
    let named = session.presence.get("rolled_from")?.as_str()?;
    if named.is_empty() || named == session.id {
        return None;
    }
    let mut its = sessions.iter().filter(|one| one.id == named);
    let stands = |one: &Session| !matches!(one.state, State::Ended);
    let held_apart = |one: &Session| {
        let (theirs, own) = (one.held.as_ref(), session.held.as_ref());
        theirs.zip(own).is_some_and(|(theirs, own)| theirs != own)
    };
    if its.any(|one| stands(one) || held_apart(one)) {
        return None;
    }
    Some(named.to_owned())
}
