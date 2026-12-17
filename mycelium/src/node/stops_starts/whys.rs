//! Why an armed node stops no machine at a look: for each machine
//! root's file names, the one thing that keeps this node from
//! stopping it then ([`Why`]), said in the look's kept line beside
//! what the look found ([`Said`]). A machine that stands empty and
//! armed while nothing stops it is else explained only by reading a
//! node's log against a day of its lines.
//!
//! It is read from what the look already holds and asks nothing:
//! the look's own line, what the realm's balance said of each
//! machine before the watch took it ([`Weighing`]), and the count
//! the watch holds of one fewer. It
//! says why no asking is due, never how an asking went: one that is
//! due says so, and the asking's own lines say the rest.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::Path;

use serde::Serialize;

use super::armed::May;
use super::{Line, Looking, keep};
use crate::balance::{Emptiest, Reading};

/// The one thing that keeps a node from stopping a machine at a
/// look: the first of these that is so, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Why {
    /// The node began to look too lately to be the one to act
    /// ([`Line::listening`]).
    Listening,
    /// It stands down to another node ([`Line::yields_to`]).
    StandsDown,
    /// Another machine that looks is unknown still
    /// ([`Line::unknown`]).
    Unknown,
    /// The machine is the node's own.
    Own,
    /// Its way in says it is stopped.
    Stopped,
    /// It is kept by its own word.
    Kept,
    /// It refuses work, so it is none of those weighed.
    Refuses,
    /// The look's reading weighs no such machine.
    Unweighed,
    /// The node's watch counts no one fewer.
    NoFewer,
    /// Its watch counts one fewer of another machine.
    Another,
    /// The machine is the one that would go first, with work in
    /// hand.
    AtWork,
    /// Its watch counts one fewer of the machine and hasn't for
    /// long enough.
    Quiet,
    /// Its watch would stop or empty the machine at this look.
    Due,
}

/// What a look says of one machine root armed the node for.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub(super) struct Entry {
    /// The machine.
    machine: String,
    /// How many sessions it holds, as this node knows them.
    sessions: usize,
    /// How many heavy runs it says it has in hand: said only of the
    /// machine that would go first, where it says a count.
    #[serde(skip_serializing_if = "Option::is_none")]
    in_hand: Option<u32>,
    /// What keeps this node from stopping it.
    why: Why,
    /// The machine that why is about, where it is about another:
    /// the node stood down to, the first one unknown, or the one the
    /// watch counts one fewer of.
    #[serde(skip_serializing_if = "Option::is_none")]
    of: Option<String>,
    /// For how many seconds the watch has counted one fewer of it,
    /// where that isn't yet long enough.
    #[serde(skip_serializing_if = "Option::is_none")]
    quiet: Option<i64>,
}

/// What a look's reading says of the machines, taken before the
/// watch holds the reading: each machine's sessions, those stopped,
/// and the pack's own lists.
#[derive(Debug, Default)]
pub(super) struct Weighing {
    sessions: BTreeMap<String, usize>,
    stopped: BTreeSet<String>,
    weighed: Vec<String>,
    kept: Vec<String>,
    refusing: Vec<String>,
    emptiest: Option<Emptiest>,
}

impl Weighing {
    /// What `reading` says of the machines.
    pub(super) fn of(_reading: &Reading) -> Self {
        Self::default()
    }
}

impl Looking {
    /// What the look that made `line` says of each machine the node
    /// `may` stop, in the order of their names, by what its reading
    /// said before the watch took it (`weighing`).
    pub(super) fn whys(&self, _line: &Line, _may: &May, _weighing: &Weighing) -> Vec<Entry> {
        Vec::new()
    }
}

/// A look's line as it is kept: what the look found and, where root
/// armed the node, what it says of each machine it may stop.
#[derive(Debug, Serialize)]
pub(super) struct Said {
    #[serde(flatten)]
    line: Line,
    machines: Vec<Entry>,
}

impl Said {
    /// The `line` of a look that says `machines`, none where the
    /// node only looks.
    pub(super) fn of(line: Line, machines: Vec<Entry>) -> Self {
        Self { line, machines }
    }

    /// Keeps it in `folder` as a look's line is kept ([`keep`]): one
    /// that says no machine is that line and nothing more.
    pub(super) fn keep(&self, folder: &Path) -> io::Result<bool> {
        keep(folder, &self.line)
    }
}
