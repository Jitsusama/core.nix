//! A machine following the builds signed for it.
//!
//! Something outside this machine keeps, a kind of build, one record of
//! the build every machine should run: a JSON line in a folder the
//! machine reads, `mycelium.json` and `harness.json`. `mycelium follow`
//! reads them and asks this machine's own node to take what a record
//! names and the machine lacks, mycelium before the harness, and keeps
//! how each went in a folder of its own, so a later run asks nothing
//! again that ended. A timer runs it, so no session's turn and no
//! person's hand is in a machine's way to a build.
//!
//! A record is believed in nothing but which path it names. The node
//! takes a path only where a key its nix trusts signed it and all it
//! needs, and a build of mycelium only where its one key signed it and
//! it is no older than the build it runs ([`crate::take`]), so a record
//! written by the wrong hand names at worst a build the node refuses.
//!
//! What a run does with a kind, the first of these that holds:
//!
//! 1. No record names one, or its record can't be read: nothing, and
//!    the second fails the run.
//! 2. The node's `taken` fact says how a take of that path ended, no
//!    earlier than the follower last asked: that ending is kept, and
//!    nothing is asked. A take asked by hand is followed so.
//! 3. An ending is kept already: nothing. The four endings a fact says
//!    ([`ENDINGS`]) are each the last word on a path.
//! 4. The node said it restarts on the build, within
//!    [`SETTLES_WITHIN`]: nothing, and the run ends there, since a
//!    build on trial may yet be pointed back.
//! 5. The record names the build of mycelium this program is: nothing.
//! 6. It was asked and refused, or not answered, less than a gap ago:
//!    nothing. The gap is a minute after the first ask and doubles
//!    with each to a day ([`gap`]), so a build a machine can't take
//!    costs it a few asks a day and a cache that was away is asked
//!    again soon.
//! 7. Otherwise the node is asked, and its answer kept.
//!
//! A record that names another path starts again from nothing.

use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::take::{Kind, LET_GO, POINTED_BACK, TOOK, Take, Taken, UNPROVED};

#[cfg(test)]
mod tests;

/// The one version of a record this follower reads.
pub const VERSION: u64 = 1;

/// How an ask the node refused is kept.
pub const REFUSED: &str = "refused";

/// How an ask is kept whose answer never came.
pub const UNANSWERED: &str = "unanswered";

/// The endings a machine's `taken` fact says, each the last word on a
/// path: it is never asked again.
pub const ENDINGS: [&str; 4] = [TOOK, POINTED_BACK, UNPROVED, LET_GO];

/// How long a node that said it restarts on a build has to say how
/// that ended before the build is asked again: a build on trial has a
/// quarter hour to take clients and five minutes more to link
/// ([`crate::take::started`]).
pub const SETTLES_WITHIN: Duration = Duration::from_secs(30 * 60);

/// The build every machine should run, of one kind, as its record
/// names it. A record says more, which this reads past.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Record {
    /// Its version, [`VERSION`].
    pub v: u64,
    /// Which build it is.
    pub kind: Kind,
    /// The commit it was built from.
    pub sha: String,
    /// Its store path.
    pub path: PathBuf,
}

/// What the follower keeps of the path a record names, a kind.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Followed {
    /// Which build it is.
    pub kind: Kind,
    /// The commit it was built from, as its record said.
    pub sha: String,
    /// Its store path.
    pub path: PathBuf,
    /// How many times the node was asked to take it.
    pub asks: u32,
    /// How the last ask ended: one of [`ENDINGS`], or
    /// [`RESTARTING`], [`REFUSED`] or [`UNANSWERED`], after which it is
    /// asked again.
    pub ended: String,
    /// Why, where it didn't take.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    /// When, to the second.
    pub at: String,
}

/// What a node said of a take asked of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answered {
    /// How it ended, or that the node restarts on the build.
    Taken(Taken),
    /// Why it wasn't taken.
    Refused(String),
}

/// This machine's own node, as the follower asks it.
pub trait Node {
    /// The machine's name and its `taken` fact, where it has one.
    ///
    /// # Errors
    ///
    /// Where the node doesn't answer.
    fn machine(&mut self) -> io::Result<(String, Option<Taken>)>;

    /// Asks `machine`, this one, to take `take`.
    ///
    /// # Errors
    ///
    /// Where no answer came, which says nothing of whether it took.
    fn take(&mut self, machine: &str, take: &Take) -> io::Result<Answered>;
}

/// What a run follows with.
#[derive(Debug, Clone)]
pub struct Given {
    /// The folder of records, a kind's named `KIND.json`.
    pub records: PathBuf,
    /// The follower's own folder, where it keeps a kind's as
    /// `KIND.json`.
    pub kept: PathBuf,
    /// The build of mycelium this program is, as its store path, where
    /// it runs from one.
    pub own: Option<PathBuf>,
    /// The time of the run.
    pub now: jiff::Timestamp,
}

/// What a run did with a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Did {
    /// It asked nothing, for `why`.
    Nothing,
    /// It couldn't read the kind's record.
    Unread,
    /// It kept how the node says a take of the path ended.
    Settled,
    /// It asked the node to take the path.
    Asked,
}

/// What a run did with a kind, as the line it prints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    /// Which build it is.
    pub kind: Kind,
    /// What the run did.
    pub did: Did,
    /// The commit the record names, where one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sha: Option<String>,
    /// The path the record names, where one was read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    /// How many times the path has been asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asks: Option<u32>,
    /// How the path's last ask or take ended, where one is kept.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ended: Option<String>,
    /// Why nothing was asked, the record wasn't read or the take
    /// didn't end as taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Line {
    /// Whether the run should end badly for this line: a record
    /// unread, or an ask the node refused or never answered.
    #[must_use]
    pub fn failed(&self) -> bool {
        false
    }
}

/// How long after the last of `asks` asks of a path, none of which
/// ended, it is asked again: a minute, doubling with each, to a day.
#[must_use]
pub fn gap(asks: u32) -> Duration {
    let _ = asks;
    Duration::ZERO
}

/// The store path of the build `program` runs from, if it runs from
/// one: the program's own path, with no link left in it.
#[must_use]
pub fn build(program: &Path) -> Option<PathBuf> {
    let _ = program;
    None
}

/// Follows each kind's record, mycelium first, asking `node` to take
/// what one names and this machine lacks, and says what it did with
/// each, in that order. A node that restarts on a build, or one that
/// doesn't answer, ends the run before the kinds after.
///
/// # Errors
///
/// Where the node doesn't say which machine this is, or what the run
/// did can't be kept.
pub fn follow(given: &Given, node: &mut dyn Node) -> io::Result<Vec<Line>> {
    // Not written yet: its tests come first.
    let _ = (given, node.machine()?);
    Ok(Vec::new())
}
