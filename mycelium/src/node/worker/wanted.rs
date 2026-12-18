//! The cover as a worker's reader asks it, where it can't open the node's
//! own socket: the units this machine's cells are taken to sense
//! (`sensing`), and nothing of which cell wants one, what it waits for
//! or anything else a presence holds.
//!
//! Every lane of a room runs as the worker's account, and a reader
//! runs in no hold, so where this is answered it is answered to any
//! process of that account. What keeps it shut everywhere else is the
//! node's own start line (HBZALA, 5 December), the one word that
//! opens what cells sense to workers (`sensed`): a node not started to
//! say it refuses, whatever is said on the socket, so a home node,
//! whose worker socket an agent in a fence reaches, never says what
//! the person's cells want.

use serde_json::{Map, Value};

use super::super::Shared;
use super::{Reply, Said, reads};
use crate::store::Store;

/// What a node not started to say the cover answers.
const NOT_STARTED_TO: &str =
    "this node wasn't started to say what its cells want through its worker socket";

/// The cover this machine's node holds, as units alone, where the
/// node's start line `says` its worker socket may say it, for an ask
/// naming nothing as `named`. The log says that it was read, never
/// what it held.
pub(super) fn here<S: Store>(shared: &Shared<S>, says: bool, named: &Map<String, Value>) -> Reply {
    // Judged first, so nothing a worker says is weighed where the node
    // was never started to answer.
    if !says {
        return Err(NOT_STARTED_TO.to_owned());
    }
    if !named.is_empty() {
        return Err("a read of the cover names nothing".to_owned());
    }
    let units = shared
        .sensing
        .records()
        .values()
        .filter_map(|record| record["unit"].as_str().map(str::to_owned))
        .collect();
    reads::told("the worker's account read what this machine's cells want".to_owned());
    Ok(Said::Wanted { units })
}
