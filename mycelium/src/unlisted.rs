//! What a provider rents against what the node's book names, read once
//! an hour on the machine that asks its providers: each machine a
//! provider's program lists as running that the book names on no list,
//! each it lists as running that the node holds no link with, and each
//! the node holds as running that the program says is not.
//!
//! A machine started by a hand outside the node takes no work and is
//! paid for all the same, and nothing a node keeps says so: on 15
//! December 2026 one stood so for fourteen hours. So a provider's
//! program is asked `PROGRAM list`, which says every machine rented
//! through it whoever made it, a JSON line each, and what it says is
//! laid against the three lists a node keeps: the makes its book
//! holds that no release let go, of every realm's node on the machine,
//! the machines named for agents beside that book, and the machines the
//! node lists. A machine on none of them is on no list.
//!
//! This only says: it stops no machine and releases none. What it
//! found is kept whole in the balance folder ([`FILE`]), so a read of
//! the balance says it between the hours with no provider asked again.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::facts::{Readiness, Stopped};

#[cfg(test)]
mod tests;

/// The file in the balance folder holding what was last found, whole.
pub const FILE: &str = "unlisted.json";

/// How long a machine runs on no list before it is a finding, told
/// once, beside the hour's line that names it each hour.
pub const FINDING_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_hours(2);

/// How old what was last found may be before it is said as old: an
/// hour and a half, so one read missed, as a unit that rests on
/// battery misses them, is said.
pub const OLD_AFTER: jiff::SignedDuration = jiff::SignedDuration::from_mins(90);

/// One machine a provider's program lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rented {
    /// Its name, as its node says it for itself.
    pub machine: String,
    /// Whether it rents its cores: every state but `stopped`, since a
    /// machine being made or on its way down is paid for as one that
    /// runs.
    pub runs: bool,
    /// Who asked for it, where the program says.
    pub asker: Option<String>,
}

/// Asks `program` which machines it rents.
///
/// # Errors
///
/// When it can't be run, ends with a failure or not in time, or says
/// something that isn't a list of machines, saying which: a list cut
/// short would read as machines gone, so none is taken from one that
/// failed.
#[expect(
    clippy::unused_async,
    reason = "a stand-in for the asking the change brings, which waits on the program"
)]
pub async fn asked(program: &str) -> Result<Vec<Rented>, String> {
    todo!("ask {program} its list")
}

/// The machines `program` wrote as `text`, a JSON line each, one of a
/// name: a name listed twice, as one standing in two places is, runs
/// where either does.
///
/// # Errors
///
/// When a line isn't a machine with a name and a state, saying which.
pub fn read(program: &str, text: &str) -> Result<Vec<Rented>, String> {
    todo!("read what {program} wrote: {text}")
}

/// How the node holds a machine it lists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Linked {
    /// It runs: it takes work, holds the node off for a while or had
    /// its link let rest, each of which a running machine does.
    Running,
    /// Its way in said it is stopped.
    Stopped,
    /// No link reaches it, and nothing says why.
    Unreachable,
}

impl Linked {
    /// How a node holds a machine whose facts say `state`, and
    /// `stopped` where it reads stopped.
    #[must_use]
    pub fn of(state: Readiness, stopped: Option<&Stopped>) -> Self {
        todo!("how a machine {state:?} and {stopped:?} is held")
    }
}

/// The machines a node's book names: those it made, those named for
/// agents beside the book, and those it lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Names {
    /// The machines a make in the book holds and no release let go.
    pub made: BTreeSet<String>,
    /// The machines named for agents to share, in the lists beside the
    /// book.
    pub declared: BTreeSet<String>,
    /// The machines the node lists, each as it holds it.
    pub listed: BTreeMap<String, Linked>,
}

/// The machines the makes in `book` hold that no release let go since,
/// whichever realm's node on the machine made them: every realm's
/// keeps the one book, and a provider lists what each made. A line
/// that doesn't read is passed over, so a make cut short by a crash is
/// read as none and its machine said as on no list, never hidden.
#[must_use]
pub fn standing(book: &str) -> BTreeSet<String> {
    todo!("the makes that stand in {book}")
}

/// A machine that runs at its provider and is on no list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stray {
    /// The machine.
    pub machine: String,
    /// Since when it was read so, hour after hour, as an RFC 3339
    /// time: the first read that found it so with none since that
    /// didn't.
    pub since: String,
    /// Who asked for it, where its provider's program says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asker: Option<String>,
}

/// What one read of the providers found against the book.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unlisted {
    /// When the providers were read, as an RFC 3339 time.
    pub at: String,
    /// How many machines the providers' programs list as running.
    pub provider_running: usize,
    /// How many of the machines a provider lists, or a make in the
    /// book holds, the node holds as running.
    pub book_running: usize,
    /// Each machine that runs and is on no list: the money.
    pub running_on_no_list: Vec<Stray>,
    /// Each machine that runs and a list names, which the node holds
    /// stopped or out of reach, or doesn't list.
    pub running_unlinked: Vec<String>,
    /// Each machine that is stopped and on no list, which rents its
    /// disks.
    pub stopped_on_no_list: Vec<String>,
    /// Each machine the node holds as running that a provider lists as
    /// stopped, or that a make in the book holds and no provider lists.
    pub listed_not_running: Vec<String>,
}

impl Unlisted {
    /// Whether it found a machine that runs where the book doesn't say
    /// so, or the other way: what is worth an hour's line of its own.
    #[must_use]
    pub fn differs(&self) -> bool {
        todo!("whether {self:?} differs")
    }

    /// Whether it was read longer before `now` than [`OLD_AFTER`], or
    /// says no time it was read at.
    #[must_use]
    pub fn old(&self, now: jiff::Timestamp) -> bool {
        todo!("whether {self:?} is old at {now}")
    }
}

/// What `rented`, all the providers' programs list, says against
/// `names` at `now`. A machine that ran on no list at the read
/// `before` keeps the time it was first read so.
#[must_use]
pub fn compare(
    rented: &[Rented],
    names: &Names,
    before: Option<&Unlisted>,
    now: jiff::Timestamp,
) -> Unlisted {
    todo!("lay {rented:?} against {names:?} at {now}, after {before:?}")
}

/// `found` as the hour's line says it at `now`: how many machines the
/// providers read as running and how many the book names so, then each
/// kind that differs with its machines. One read longer ago than
/// [`OLD_AFTER`] says when it was read, since what it says may no
/// longer hold.
#[must_use]
pub fn said(found: &Unlisted, now: jiff::Timestamp) -> String {
    todo!("say {found:?} at {now}")
}

/// A machine that has run on no list for [`FINDING_AFTER`], and the
/// finding that says so.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Finding {
    /// The machine.
    pub machine: String,
    /// The finding, in a line.
    pub said: String,
}

/// The finding of each machine of `found` that has run on no list of
/// `realm`'s node for [`FINDING_AFTER`] by `now`. Whoever sends one
/// keeps that it did, so each is told once.
#[must_use]
pub fn findings(found: &Unlisted, realm: &str, now: jiff::Timestamp) -> Vec<Finding> {
    todo!("the findings of {found:?} in {realm} at {now}")
}

/// What was found as a read prints it: the record, the sentence that
/// says it and each finding due.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shown {
    /// What was found.
    #[serde(flatten)]
    pub found: Unlisted,
    /// Whether what was found is old ([`Unlisted::old`]).
    pub old: bool,
    /// Whether it found a difference worth a line of its own
    /// ([`Unlisted::differs`]).
    pub differs: bool,
    /// The sentence that says it ([`said`]).
    pub said: String,
    /// Each machine that has run on no list long enough to be a
    /// finding ([`findings`]).
    pub findings: Vec<Finding>,
}

impl Shown {
    /// `found` as a read of `realm` prints it at `now`.
    #[must_use]
    pub fn of(found: Unlisted, realm: &str, now: jiff::Timestamp) -> Self {
        todo!("show {found:?} of {realm} at {now}")
    }
}

/// Something a read prints, and beside it what was last found against
/// the book, where anything was.
#[derive(Debug, Serialize)]
pub struct With<'a, T: Serialize> {
    /// What the read prints.
    #[serde(flatten)]
    pub read: &'a T,
    /// What was last found.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unlisted: Option<&'a Shown>,
}

/// Keeps `found` whole in `folder`'s [`FILE`], as
/// [`crate::kept::latest`] keeps any latest.
///
/// # Errors
///
/// When it can't be written; nothing is left beside it then.
pub fn keep(folder: &Path, found: &Unlisted) -> io::Result<()> {
    todo!("keep {found:?} in {}", folder.display())
}

/// What `folder`'s [`FILE`] keeps, where it keeps anything that reads:
/// none on a machine that asks no provider.
#[must_use]
pub fn kept(folder: &Path) -> Option<Unlisted> {
    todo!("what {} keeps", folder.display())
}
