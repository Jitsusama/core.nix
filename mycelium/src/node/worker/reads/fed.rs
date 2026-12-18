//! What a feeding leaves on a node that this socket hands to no hold:
//! the tie of what was found, the message that fed the cell, the ties
//! of talk that message makes, and its place among what waits. A
//! feeding is said by its receptor's cell or, where it starts a desk's
//! turn, as a question from the node itself. Each says which source's
//! finds reach which cell, when and how often, and the message says
//! them in the find's own words. A fed cell is sent its feeding by its
//! own watch, of its own groups alone, and a lane reads its own cell's
//! tray; no hold reads another's here. The weaving passes over the
//! same ties where it is made ([`crate::networks::woven`]), and a
//! presence can name no receptor as itself ([`tie::aliases`]). A
//! module of `../reads.rs`.

use std::collections::BTreeMap;
use std::io;

use serde_json::Value;

use super::super::super::{Shared, as_line, tie};
use crate::daemon;
use crate::feed::Desked;
use crate::group::Pattern;
use crate::networks::woven;
use crate::state::Wordless;
use crate::stimuli;
use crate::store::Store;
use crate::unanswered;
use crate::wire::{Answer, Response};

/// Whether `key` is a tie's with an end that is no cell's, as the
/// weaving reads one ([`woven::fed_by`]): one of what was found,
/// whose end opens `receptor:` in any case, or one of talk with a
/// receptor's cell or a node's own name, `NAME@MACHINE`, or a name
/// outside ASCII, which reads as one. A feeding makes such a tie,
/// said as its receptor's cell or, where it starts a desk's turn, as
/// the node itself. This socket lists no kind of what was fed or
/// wanted, so no such tie is handed on here, and a need walks ties
/// between cells without them.
fn found(key: &str) -> bool {
    key.strip_prefix("tie:")
        .is_some_and(|ends| ends.split('~').any(woven::fed_by))
}

/// Whether a message from `from` that says `text` is a feeding: one a
/// receptor said, or a desk's that starts its cell's turn, which the
/// node says as itself in words that say it feeds a desk
/// ([`Desked::said`]). Only a node speaks under a name with an `@`.
fn fed(from: &str, text: &str) -> bool {
    stimuli::speaks_as_receptor(from) || (from.contains('@') && Desked::said(text))
}

/// Whether `open`, a record of what waits, is a feeding's: a desk's
/// feeding is a question, to which no answer is owed, so it waits
/// there with its words whole.
fn waits_fed(open: &daemon::Record) -> bool {
    serde_json::from_str::<Value>(open.as_str()).is_ok_and(|open| {
        let said = |field: &str| open[field].as_str().unwrap_or_default();
        fed(said("from"), said("text"))
    })
}

/// `records` of `kind` as this socket hands them on: every one, but
/// of the ties those of what was [`found`], and of what waits a
/// feeding's question.
pub(super) fn handed(
    kind: &str,
    records: Option<BTreeMap<String, daemon::Record>>,
) -> Option<BTreeMap<String, daemon::Record>> {
    let mut records = records?;
    if kind == tie::KIND {
        records.retain(|key, _| !found(key));
    }
    if kind == unanswered::KIND {
        records.retain(|_, open| !waits_fed(open));
    }
    Some(records)
}

/// The line that answers the latest `limit` messages to the groups
/// `groups` hears, as the node's own socket answers them
/// ([`Shared::line_apart`]) but for a feeding's ([`fed`]), which are
/// passed over before any is counted: a hold reads the latest it
/// asked for of the rest, and of what a cell was fed, nothing, its
/// own cell's included, which its watch sends it. Only a node's own
/// line is judged by its words, so each of those is found beside
/// the ones counted and judged once it is whole
/// ([`Shared::whole`]), and the latest asked for are taken of what
/// is left.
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
        let no_feeding = |sent: &Wordless| match sent.from.as_str() {
            from if stimuli::speaks_as_receptor(from) => Some(false),
            from if from.contains('@') => None,
            _ => Some(true),
        };
        let found = (shared.lock().state).recent_where(&groups, limit, no_feeding);
        let mut latest = shared.whole(found);
        latest.retain(|message| !fed(&message.from, &message.text));
        latest.drain(..latest.len().saturating_sub(limit));
        as_line(&Answer::from(Ok(Response::Messages(latest))))
    });
    made.await.map_err(io::Error::other)?
}
