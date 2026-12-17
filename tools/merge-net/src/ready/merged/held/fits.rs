//! A head judged by its own rise in a held count against the room at
//! the main its gate was joined on: the shapes its cases are written
//! against, each answering as `ready` did before any main but
//! origin's was read, so the cases beside this fail first.

use std::path::Path;

use super::super::{Build, Ended, Unbuilt};
use super::{CHECK, roomed};

/// What the check of held counts said at a commit.
pub(super) struct There<'a> {
    /// The commit, by its whole name.
    pub at: &'a str,
    /// What the check said there: its log, or what nix echoed of it.
    pub said: &'a str,
}

/// The figure the tree at a commit holds a count at, asked with the
/// commit and the count's name.
pub(super) type Held<'a> = &'a dyn Fn(&str, &str) -> Option<u64>;

/// How a head stands by its own rise in each count over its figure
/// at the merge.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Judged {
    /// Each rise fits the room at the main its gate was joined on:
    /// what is said beside its yes.
    Fits(String),
    /// A rise fits no room: what its refusal goes on to say.
    Short(String),
    /// A count, a figure or a main couldn't be read, or the head
    /// raises nothing: it is refused as it was.
    Unread,
}

/// How a head stands whose merge the check fails for a count alone:
/// as unread, until a main its gate was joined on is read.
pub(super) fn judged(_at_merge: &str, _main: &There, _joins: &[There], _held: Held) -> Judged {
    Judged::Unread
}

/// Whether nix, saying `said` of a build, names a builder that ended
/// as code-health does for a count over its figure: never, yet.
fn ended_over(_said: &str) -> bool {
    false
}

/// The figure `text`, a tree's file of figures, holds `name` at:
/// none, yet.
fn figure_in(_text: &str, _name: &str) -> Option<u64> {
    None
}

/// The figure the tree at the commit `at` holds the count `name` at,
/// in the repository at `repo`: none, yet.
pub(super) fn held_in(_repo: &Path, _at: &str, _name: &str) -> Option<u64> {
    None
}

/// What weighing a head's own rise asks of the machine.
pub(super) struct Asks<'a> {
    /// Builds the checks it is given at the commit it is given.
    pub build: Build<'a>,
    /// What the check of held counts said at a commit, where nix says.
    pub logged: &'a dyn Fn(&str) -> Option<String>,
    /// The figure a commit's tree holds a count at.
    pub held: Held<'a>,
    /// The mains the head's gates were joined on, where they are read.
    pub joined: &'a dyn Fn() -> Option<Vec<String>>,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
}

/// `refused`, the refusal of a head at what it lands on origin's
/// `main` as, ended as [`roomed`] ends it: nothing is taken back yet.
pub(super) fn fitted_by(
    refused: String,
    (_, main): (&str, &str),
    _checks: &[&str],
    asks: &Asks,
) -> Result<(), String> {
    Err(roomed(refused, &|| (asks.logged)(main)))
}

#[cfg(test)]
#[path = "fits_tests.rs"]
mod tests;
