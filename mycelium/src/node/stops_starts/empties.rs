//! How an armed node empties a machine its watch would empty, so that
//! it may then stop it: it keeps new work off the machine, has the
//! program that moves a machine's sessions carry those at rest onto
//! another, and judges the machine left as any it would stop.
//!
//! A stand-in: its types whole and each function's body left to do,
//! so the cases of it build and are red for want of the change.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::time::Instant;

use super::super::Shared;
use super::acts::Acting;
use super::armed::{May, Outside};
use crate::balance::Reading;
use crate::store::Store;

/// How long the program has to empty a machine: two hours.
pub(super) const EMPTIED_WITHIN: Duration = Duration::from_secs(2 * 60 * 60);

/// How long a machine the program emptied is judged again, look
/// after look, before the node gives it up and lifts its cordon: an
/// hour and a half.
pub(super) const STOPPED_WITHIN: Duration = Duration::from_secs(90 * 60);

/// How long after its emptying ended a machine is first asked
/// stopped: two minutes.
pub(super) const SETTLED_AFTER: Duration = Duration::from_secs(120);

/// How a node empties a machine: by what root's file says and
/// where the node itself keeps what is shared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct With {
    /// The program that moves a machine's sessions, as root's file
    /// names it.
    pub(super) program: PathBuf,
    /// The folder each quest's scratch is kept in on this machine,
    /// the node's own, whose arrival files say a session came whole.
    pub(super) arrivals: PathBuf,
}

/// What the file that says how a node empties a machine says.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Emptying {
    /// No file: the node empties nothing.
    Off,
    /// A file that isn't taken, and why: the node empties nothing.
    Untaken(String),
    /// The program that empties.
    On(PathBuf),
}

/// What the file at `file` says, taken only where the user `owner`
/// owns it and its folder.
pub(super) fn emptying_as(file: &Path, owner: u32) -> Emptying {
    todo!()
}

/// The machines of `reading` a session could land on, the best
/// first.
pub(super) fn landings(reading: &Reading) -> Vec<String> {
    todo!()
}

/// How many paths the program's file of what stayed, in `folder`'s
/// state, says stayed on `machine` and may be needed, with no later
/// row that ends each.
///
/// # Errors
///
/// When the file can't be read whole or holds a row that doesn't
/// read.
pub(super) fn stayed(folder: &Path, machine: &str) -> io::Result<usize> {
    todo!()
}

/// The machines the program emptied that the node has yet to stop,
/// each with when it was emptied, in memory alone.
#[derive(Debug, Default, Clone)]
pub(super) struct Emptied(Arc<Mutex<BTreeMap<String, Instant>>>);

impl Emptied {
    /// Keeps `machine` as emptied at `now`.
    pub(super) fn add(&self, machine: &str, now: Instant) {
        todo!()
    }

    /// Keeps `machine` no longer, answering whether it did.
    pub(super) fn forget(&self, machine: &str) -> bool {
        todo!()
    }

    /// The machines kept that the node may stop still, by `may`, and
    /// that were emptied [`SETTLED_AFTER`] before `now` or longer.
    pub(super) fn waiting(&self, may: &May, now: Instant) -> Vec<String> {
        todo!()
    }

    /// Lets go, as of `now`, each machine kept that the node may stop
    /// no more, every one where it `may` stop none, and each emptied
    /// [`STOPPED_WITHIN`] ago or longer, answering their names.
    pub(super) fn lapsed(&self, may: Option<&May>, now: Instant) -> Vec<String> {
        todo!()
    }
}

/// What an armed node keeps of its acts between its looks, in memory
/// alone.
#[derive(Debug, Default)]
pub(super) struct Hands {
    /// Its askings to stop a machine.
    pub(super) stopping: Acting,
    /// Its emptyings, one at a time as its askings are.
    pub(super) emptying: Acting,
    /// The machines emptied that it has yet to stop.
    pub(super) emptied: Emptied,
    /// Why it empties nothing though root's file stands, as its log
    /// was last told.
    untaken: Option<String>,
}

impl Hands {
    /// How a node empties a machine by what `read` says of root's
    /// file and by `scratch`, the folder it keeps each quest's
    /// scratch in, and what its log is told where it empties
    /// nothing for another reason than at the look before.
    pub(super) fn with(
        &mut self,
        read: Emptying,
        scratch: Option<&Path>,
    ) -> (Option<With>, Option<String>) {
        todo!()
    }
}

/// What one emptying is asked of: the machine, what the arming file
/// says of one outside the book, how root's file says to empty, and
/// the machine its sessions land on, none where the look's reading
/// held none.
pub(super) struct Asked {
    pub(super) machine: String,
    pub(super) outside: Option<Outside>,
    pub(super) with: With,
    pub(super) to: Option<String>,
}

impl<S: Store> Shared<S> {
    /// One emptying, begun by a look: made, its end told the node's
    /// log and kept as a line of the day's file in `folder`.
    pub(super) async fn asks_empty(
        self,
        asked: Asked,
        (emptying, emptied): (Acting, Emptied),
        folder: PathBuf,
    ) {
        todo!()
    }

    /// One asking to stop `machine`, which the program emptied.
    pub(super) async fn stops_emptied(
        self,
        (machine, outside): (String, Option<Outside>),
        (acting, emptied): (Acting, Emptied),
        folder: PathBuf,
    ) {
        todo!()
    }
}
