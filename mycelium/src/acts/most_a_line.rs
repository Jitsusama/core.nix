//! The most runs an act begins for one line of the person's to
//! whoever asks it, where its machine declares that (`most_a_line`):
//! the number a row may name, what one in no shape held, and a row
//! that names it with no seconds since the person's line.
//!
//! A line vouches for its session for as long as its row's seconds
//! last (`typed_within_s`), so an act that does something before
//! the person, as raising a window, ran as often as that session
//! asked in those seconds. Seconds between runs (`apart_s`) bound
//! that and keep every other session's ask out for as long. This
//! key bounds one session against its own line: the node of the
//! machine that declares the act counts the runs it began for the
//! newest line it saw the person write to the asker, and refuses
//! the ask past the row's number until they write to it again.
//!
//! The count is of a line, so the key is read only beside
//! `typed_within_s`: a row that names it alone is no act, where
//! read past it would run for any asker and count nothing. What the
//! node counts, and that it counts in memory alone, is its own to
//! say (`node/acted/most_a_line.rs`); what refuses the ask past the
//! number is said with the line's other refusals
//! ([`super::typed_within::spent`]).

use std::num::NonZeroU32;

use serde::{Deserialize, Deserializer};

use super::apart;

/// The most runs an act's row declares for one line of the
/// person's to its asker (`most_a_line`), where it says the key: a
/// whole number from one to the most 32 bits hold. A row that
/// leaves the key out names none, which serde's `default` gives
/// without asking this.
///
/// # Errors
///
/// When what the key holds is anything else. Its row is then no act
/// ([`super::declared`]), and never an act run as often as it is
/// asked.
pub(super) fn declared<'de, D: Deserializer<'de>>(said: D) -> Result<Option<NonZeroU32>, D::Error> {
    NonZeroU32::deserialize(said).map(Some)
}

/// What a row's `most_a_line` holds where that is no whole number
/// from one to the most 32 bits hold, cut ([`apart::cut`]), for the
/// line the node's log keeps of a row left unread for it and for
/// what its asker is told. None where the row leaves the key out or
/// holds such a number.
pub(super) fn unread(row: &serde_json::Value) -> Option<String> {
    let held = row.get("most_a_line")?;
    if NonZeroU32::deserialize(held).is_ok() {
        return None;
    }
    Some(apart::cut(held.to_string()))
}

/// Whether `row` says `most_a_line` and no `typed_within_s`: its
/// runs would be counted against a line it is held to none of.
pub(super) fn unlined(row: &serde_json::Value) -> bool {
    row.get("most_a_line").is_some() && row.get("typed_within_s").is_none()
}
