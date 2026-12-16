//! How an armed node starts a machine where its watch would start
//! one. A reading knows no machine that is stopped, so the node
//! starts only what it stopped itself by a look: each such machine
//! is kept, a name a line, in a file of the folder its looks are
//! kept in ([`STOPPED`]), and is asked started, the last stopped
//! first, where the arming file names it still and it doesn't say
//! itself now.
//!
//! A start is one of the node's askings ([`Acting`]): one at a time
//! with those to stop, and none of a machine inside twenty minutes
//! of its last, so a machine just stopped isn't started and one
//! just started isn't stopped. After a start that ended well none
//! more begins for [`SETTLES_WITHIN`], so the machine started is
//! weighed by the watch before another is asked for.

use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tokio::time::Instant;

use super::super::Shared;
use super::Line;
use super::acts::Acting;
use super::armed::{May, Outside};
use crate::made::Made;
use crate::store::Store;

/// The file, in the folder a node's looks are kept in, of the
/// machines it stopped by a look and hasn't started since, a name a
/// line, the first stopped first.
pub(super) const STOPPED: &str = "stopped";

/// How many bytes of that file are read: more, and it isn't taken.
const STOPPED_HOLDS: u64 = 1 << 16;

/// How many machines that file keeps: the first stopped are let go
/// past it.
pub(super) const STOPPED_MOST: usize = 512;

/// For how long after a start that ended well no other is begun: ten
/// minutes, in which a machine started links, says itself and is
/// weighed by the watch, whose held count then says whether one
/// more is wanted still.
pub(super) const SETTLES_WITHIN: Duration = Duration::from_secs(10 * 60);

/// Held while the file of machines stopped is read and laid anew,
/// so two askings that end together lose neither's name.
static LAID: Mutex<()> = Mutex::new(());

/// The machines the file in `folder` names, the first stopped
/// first, none where there is no file: each line that could be a
/// machine's name, once. The file is opened past no link.
///
/// # Errors
///
/// When it can't be read, isn't a plain file or holds more than
/// [`STOPPED_HOLDS`] bytes.
pub(super) fn stopped(folder: &Path) -> io::Result<Vec<String>> {
    todo!()
}

/// Lays `names` as the file in `folder`, whole: written beside it
/// and put in its place, so a read finds the old file or the new.
fn lay(folder: &Path, names: &[String]) -> io::Result<()> {
    todo!()
}

/// Keeps `machine` in the file in `folder` as the last stopped, the
/// first stopped let go past [`STOPPED_MOST`].
///
/// # Errors
///
/// When its name could be no machine's, or the file can't be read
/// or laid.
pub(super) fn keep_stopped(folder: &Path, machine: &str) -> io::Result<()> {
    todo!()
}

/// Keeps `machines` in the file in `folder` no longer, answering
/// whether it held any.
///
/// # Errors
///
/// When the file can't be read or laid.
pub(super) fn forget_stopped(folder: &Path, machines: &[String]) -> io::Result<bool> {
    todo!()
}

/// The machine a look's `line` has an armed node start, where it
/// `may`: the node is the one to act, its watch would start a
/// machine, and of those it `stopped`, the last first, one is
/// another than its own that the arming file names, isn't among
/// those `up` and may be asked now (`begins`).
pub(super) fn due_start(
    line: &Line,
    may: &May,
    stopped: &[String],
    up: &[String],
    mut begins: impl FnMut(&str) -> bool,
) -> Option<String> {
    todo!()
}

/// When an armed node's last start ended well, in memory alone.
#[derive(Debug, Default, Clone)]
pub(super) struct Started(Arc<Mutex<Option<Instant>>>);

impl Started {
    /// Keeps that a start ended well at `now`.
    pub(super) fn at(&self, now: Instant) {
        todo!()
    }

    /// Whether a start may begin at `now`: none ended well inside
    /// [`SETTLES_WITHIN`].
    pub(super) fn settled(&self, now: Instant) -> bool {
        todo!()
    }
}

/// What an armed node keeps of its starts between its looks.
#[derive(Debug, Default)]
pub(super) struct Starting {
    /// When its last start ended well.
    pub(super) started: Started,
    /// Why the file of machines it stopped wasn't read, as its log
    /// was last told, so it is told once as that changes.
    unread: Option<String>,
}

impl Starting {
    /// What the node's log is told of a file read as `read` says:
    /// why it wasn't, where that differs from the look before.
    pub(super) fn read(&mut self, read: &Result<Vec<String>, String>) -> Option<String> {
        todo!()
    }
}

/// How a machine is started again.
enum ToStart {
    /// A make of the node's book, by the asking every start of it
    /// shares, with the provider asked and for whom.
    Made(Box<Made>, String, String),
    /// One made beside the book: the program asked, the place it
    /// knows the machine by, and whom it is told asks.
    Outside(String, String, String),
}

/// How an asking to start a machine ended, as its kept line says it.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Begun {
    /// Its provider started it.
    Started,
    /// It is no machine of this node's to start, and why.
    NotOurs(String),
    /// Its provider didn't start it, in the provider's words.
    Refused(String),
}

impl Begun {
    /// What the node's log is told of `machine`'s asking.
    pub(super) fn said(&self, machine: &str) -> String {
        todo!()
    }
}

/// Keeps `machine` in the file in `folder` as one this node stopped
/// by a look, telling its log where it can't.
pub(super) async fn stopped_now(folder: &Path, machine: &str) {
    todo!()
}

impl<S: Store> Shared<S> {
    /// The start a look of an armed node begins, by its `line`, of
    /// a machine it `may`: where its watch would start one and no
    /// start ended well inside [`SETTLES_WITHIN`], the last machine
    /// it stopped that the arming file names still and that doesn't
    /// say itself now is asked started, as one of its askings
    /// (`asking`). A machine it stopped that says itself now was
    /// started by another and is kept as stopped no longer. The
    /// asking is begun here and ends by itself, its line kept in
    /// `folder`.
    pub(super) async fn starts_by(
        &self,
        line: &Line,
        may: &May,
        (asking, starting): (&Acting, &mut Starting),
        folder: &Path,
    ) {
        todo!()
    }

    /// How `machine` is started again, or why it isn't this node's
    /// to start. The newest make of it the node's book holds
    /// standing says, where its time isn't up, the node still asks
    /// its provider and its record reads ready no more: for its
    /// asker. Where the book holds none, what the arming file says
    /// of it does, `outside`, by the one provider the node asks:
    /// that the machine says this node made it was judged as it was
    /// stopped, and a machine that is stopped says nothing now.
    async fn how_to_start(
        &self,
        machine: &str,
        outside: Option<&Outside>,
    ) -> Result<ToStart, String> {
        todo!()
    }

    /// Asks `machine`'s provider to start it again where it is this
    /// node's to start, `outside` being what the arming file says
    /// of one its book doesn't hold. A make of the book is started
    /// by the asking every start of it shares
    /// ([`Self::started_again`]), so the node dials it once it runs.
    pub(super) async fn starts(&self, machine: &str, outside: Option<&Outside>) -> Begun {
        todo!()
    }

    /// One asking to start `machine`, begun by a look: made, its
    /// end told the node's log and kept as a line of the day's file
    /// in `folder`, laid in `asking` so the next may begin, and,
    /// where it ended well, kept in `started` and the machine kept
    /// as stopped no longer.
    pub(super) async fn asks_start(
        self,
        (machine, outside): (String, Option<Outside>),
        (asking, started): (Acting, Started),
        folder: PathBuf,
    ) {
        todo!()
    }
}
