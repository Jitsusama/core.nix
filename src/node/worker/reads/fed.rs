//! What a feeding leaves on a node that this socket hands to no hold:
//! the tie of what was found, the message its receptor's cell sent the
//! cell fed, and the ties of talk that message makes. Each says which
//! source's finds reach which cell, when and how often, and the
//! message says them in the find's own words. A fed cell is sent its
//! feeding by its own watch, of its own groups alone, and a lane reads
//! its own cell's tray; no hold reads another's here. A module of
//! `../reads.rs`.

use std::collections::BTreeMap;
use std::io;

use super::super::super::{Shared, as_line, tie};
use crate::daemon;
use crate::group::Pattern;
use crate::networks::woven::RECEPTOR;
use crate::record::Message;
use crate::stimuli;
use crate::store::Store;
use crate::wire::{Answer, Response};

/// Whether `key` is a tie's with a receptor at an end: one of what
/// was found, whose end opens `receptor:` in any case, or one of the
/// talk a feeding makes, whose end is a name only a receptor speaks as
/// ([`stimuli::speaks_as_receptor`]), the receptor's own record of
/// talk among them. This socket lists no kind of what was fed or
/// wanted, so no such tie is handed on here, and a need walks ties
/// between cells without them.
fn found(key: &str) -> bool {
    let receptor = |end: &str| {
        let named =
            (end.get(..RECEPTOR.len())).is_some_and(|opens| opens.eq_ignore_ascii_case(RECEPTOR));
        named || stimuli::speaks_as_receptor(end)
    };
    key.strip_prefix("tie:")
        .is_some_and(|ends| ends.split('~').any(receptor))
}

/// `records` of `kind` as this socket hands them on: every one, but
/// of the ties those of what was [`found`].
pub(super) fn handed(
    kind: &str,
    records: Option<BTreeMap<String, daemon::Record>>,
) -> Option<BTreeMap<String, daemon::Record>> {
    let mut records = records?;
    if kind == tie::KIND {
        records.retain(|key, _| !found(key));
    }
    Some(records)
}

/// The line that answers the latest `limit` messages to the groups
/// `groups` hears, as the node's own socket answers them
/// ([`Shared::line_apart`]) but for those a receptor said, which are
/// passed over before any is counted: a hold reads the latest it
/// asked for of what cells said, and of what a cell was fed, nothing,
/// its own cell's included, which its watch sends it.
///
/// # Errors
///
/// When the answer can't be written as JSON, or its making ended in a
/// panic.
pub(super) async fn latest<S: Store>(
    node: &Shared<S>,
    groups: Pattern,
    limit: usize,
) -> io::Result<Vec<u8>> {
    let shared = node.clone();
    let made = tokio::task::spawn_blocking(move || {
        let said_by_a_cell = |message: &Message| !stimuli::speaks_as_receptor(&message.from);
        let latest = (shared.lock().state).recent_where(&groups, limit, said_by_a_cell);
        as_line(&Answer::from(Ok(Response::Messages(latest))))
    });
    made.await.map_err(io::Error::other)?
}
