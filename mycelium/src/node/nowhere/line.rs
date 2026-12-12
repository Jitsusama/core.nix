//! A line the node watches: what it keeps of one, and which lines
//! are watched at all.

use std::collections::HashSet;

use serde_json::Value;
use tokio::time::Instant;

use super::{ID_MOST, LOOKS_EVERY, NAME_MOST, NAMED_MOST, STAMPED_WITHIN, TOLD_AFTER};
use crate::store;

/// A line the node kept, to be looked at once it is due.
#[derive(Debug)]
pub(super) struct Line {
    pub(super) due: Instant,
    /// When it was sent, in milliseconds since the epoch, as its id
    /// says, and no later than the node kept it.
    pub(super) sent: i64,
    pub(super) id: String,
    /// Its sender, as the line says it.
    pub(super) from: String,
    /// Each address it is sent to, upper case.
    pub(super) to: Vec<String>,
    /// Whether a session standing here answered to each of them at
    /// any look since the node kept the line.
    pub(super) stood: Vec<bool>,
    /// Whether the first look at the line read the presences whole,
    /// and began within two looks' time of the node keeping it, so
    /// that whoever stood for it then was seen; nothing until a look
    /// has seen it.
    pub(super) seen: Option<bool>,
}

impl Line {
    /// Notes what a look that began at `began` saw of the line: the
    /// names of `standing`, or nothing where the presences read
    /// short. A line kept no earlier than the look began is left
    /// for the next, since the reading may be older than it is.
    pub(super) fn note(&mut self, began: Instant, standing: Option<&HashSet<String>>) {
        if self.due >= began + TOLD_AFTER {
            return;
        }
        let timely = self.due + LOOKS_EVERY * 2 > began + TOLD_AFTER;
        self.seen.get_or_insert(timely && standing.is_some());
        for (stood, address) in self.stood.iter_mut().zip(&self.to) {
            *stood |= standing.is_some_and(|names| names.contains(address));
        }
    }

    /// Whether a session here stood for the address at `at` since
    /// the node kept the line: nothing where none was seen to and
    /// the first look can't say none did.
    pub(super) fn stood_for(&self, at: usize) -> Option<bool> {
        match self.stood.get(at) {
            Some(true) => Some(true),
            _ => self.seen.filter(|whole| *whole).map(|_| false),
        }
    }
}

/// Whether `name` is one a session sends as or is reached by: letters,
/// digits, `-` and `_`, and no longer than a telling quotes.
fn named(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    !name.is_empty() && name.len() <= NAME_MOST && name.bytes().all(plain)
}

/// The sender and the addresses of the message `id`, saying `body`,
/// where it is one whose sender is told if it reaches nobody: sent
/// within [`STAMPED_WITHIN`] of `now`, either side, by a session's
/// name, to addresses alone.
pub(super) fn addressed(id: &str, body: &Value, now: i64) -> Option<(String, Vec<String>)> {
    // An id carries its sender's name, so it holds what a name may.
    let plain = |b: u8| b.is_ascii_alphanumeric() || b == b'-' || b == b'_';
    if id.len() > ID_MOST || !id.bytes().all(plain) {
        return None;
    }
    let sent = store::folders::sent_at(id)?;
    if sent.abs_diff(now) > STAMPED_WITHIN.unsigned_abs() {
        return None;
    }
    let from = body.get("from")?.as_str().filter(|from| named(from))?;
    let to = body.get("to")?.as_array()?;
    if to.is_empty() || to.len() > NAMED_MOST {
        return None;
    }
    let address = |to: &Value| {
        let to = to.as_str()?;
        let address = to.strip_prefix('@').or_else(|| peers_own(to))?;
        named(address).then(|| address.to_ascii_uppercase())
    };
    let to = to.iter().map(address).collect::<Option<Vec<_>>>()?;
    Some((from.to_owned(), to))
}

/// The address `to` names where it is a peer's own group, which is
/// that peer's address spelled as a group: `#peer`, in either case,
/// then a `/` or a `.`, then the address.
fn peers_own(to: &str) -> Option<&str> {
    let (group, address) = to.split_at_checked(6)?;
    let lead = group.strip_suffix(['/', '.'])?;
    lead.eq_ignore_ascii_case("#peer").then_some(address)
}
