//! What an armed node does by its look: it stops the machine its
//! watch says to stop, and nothing more yet. A stand-in: its types
//! whole and each function's body left to do.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use jiff::Timestamp;
use serde::Serialize;
use tokio::time::Instant;

use super::super::Shared;
use super::Line;
use super::armed::{May, Outside};
use crate::store::Store;

/// How long after an asking of a machine ended, however it ended,
/// before the node asks of that machine again: twenty minutes, the
/// time its watch holds one fewer of a machine before it says to
/// stop it.
pub(super) const ASKED_AGAIN_AFTER: Duration = Duration::from_secs(20 * 60);

/// What an armed node keeps of its askings, in memory alone: a node
/// that starts again asks of nothing until its watch has held one
/// fewer anew.
#[derive(Debug, Default, Clone)]
pub(super) struct Acting(Arc<Mutex<Asked>>);

/// The asking under way, and when each machine's last ended.
#[derive(Debug, Default)]
struct Asked {
    asking: Option<String>,
    ended: BTreeMap<String, Instant>,
}

impl Acting {
    /// Begins an asking of `machine` at `now`, answering whether it
    /// may: none is under way, and none of this machine ended inside
    /// [`ASKED_AGAIN_AFTER`].
    pub(super) fn begin(&self, machine: &str, now: Instant) -> bool {
        todo!()
    }

    /// Ends the asking of `machine` at `now`.
    pub(super) fn end(&self, machine: &str, now: Instant) {
        todo!()
    }
}

/// The machine a look's `line` has an armed node ask to stop, where
/// it `may`.
pub(super) fn due<'a>(line: &'a Line, may: &May) -> Option<&'a str> {
    todo!()
}

/// How an asking to stop a machine ended, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Ended {
    /// Its provider stopped it.
    Stopped,
    /// It was left up for what is there, or unknown of it, each by
    /// its name.
    Kept(Vec<String>),
    /// It is no machine of this node's to stop, and why.
    NotOurs(String),
    /// Its provider didn't stop it, in the provider's words.
    Refused(String),
}

impl<S: Store> Shared<S> {
    /// What keeps `machine` up as of `now`, none where nothing is
    /// there.
    pub(super) fn keeps_up(&self, machine: &str, now: Timestamp) -> Vec<String> {
        todo!()
    }

    /// Asks `machine`'s provider to stop it where it is this node's
    /// to stop, `outside` being what the arming file says of one its
    /// book doesn't hold, and nothing is there, judged as the asking
    /// is made.
    pub(super) async fn stop_held_nothing(
        &self,
        machine: &str,
        outside: Option<&Outside>,
    ) -> Ended {
        todo!()
    }

    /// One asking to stop `machine`, begun by a look: made, its end
    /// told the node's log and kept as a line of the day's file in
    /// `folder`, and laid in `acting` so the next may begin.
    pub(super) async fn asks_stop(
        self,
        (machine, outside): (String, Option<Outside>),
        acting: Acting,
        folder: PathBuf,
    ) {
        todo!()
    }
}
