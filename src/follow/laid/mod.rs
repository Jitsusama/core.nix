//! Laying the records a machine follows, from a branch every machine
//! reaches.
//!
//! Whoever builds and signs the builds machines follow publishes a
//! kind's record as a file at the tip of a branch of its own on the
//! remote the builds are made from, `mycelium.json` and `harness.json`,
//! once the build a record names is signed and where machines fetch
//! builds. `mycelium records` fetches that branch's tip into a store
//! of its own and lays each record it holds in the folder the follower
//! reads ([`super::follow`]), so a machine comes to a build with
//! nothing between the builder and it but the remote: no machine that
//! must be awake to hand the record on, and no hand.
//!
//! A record is laid only where the follower's own reader reads it
//! ([`super::record`]), whole, and only where it differs from the one
//! laid. One the tip doesn't hold, can't be read as, or holds as other
//! than a plain file of a record's size, leaves what is laid as it is:
//! a branch that breaks stops machines where they are and takes none
//! back. A record of mycelium is laid only where the commit it names
//! is on the line its builds are made from, as this run fetched that
//! line, where the run is given one: a branch any hand could push so
//! names no commit that line never held. What the node takes of a path
//! laid is still the node's to judge ([`crate::take`]): a build signed
//! by its key and no older than the one it runs.
//!
//! The branch is any pusher's, so what a run keeps of it is small and
//! short: its tip alone, without its history, in a store made anew
//! each run. The line's history is kept from run to run in a store
//! beside, made anew where a fetch into it fails, since a git that was
//! stopped may leave what fails every fetch after. One run at a time
//! has the stores: a second waits two seconds, then ends saying so.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

use serde::Serialize;

use crate::take::Kind;

/// The most a record published may hold: one line of four words is a
/// few hundred bytes, and what it says more is read past.
pub const AT_MOST: u64 = 64 * 1024;

/// What a branch's tip holds of a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// Nothing of that name.
    Nothing,
    /// A plain file of a record's size, and what it holds.
    File(Vec<u8>),
    /// What is no such file, and why.
    Other(String),
}

/// The branch records are published on, as one run fetched it.
pub trait Published {
    /// What the branch's tip holds as the file `name`.
    ///
    /// # Errors
    ///
    /// Where its store doesn't answer.
    fn held(&mut self, name: &str) -> Result<Held, String>;

    /// Whether the run is given the line the builds are made from.
    fn lined(&self) -> bool;

    /// Whether the commit `sha`, a commit's whole name, is on the
    /// line the builds are made from, as this run fetched it.
    ///
    /// # Errors
    ///
    /// Where its store doesn't answer.
    fn on_line(&mut self, sha: &str) -> Result<bool, String>;
}

/// What a run lays with.
#[derive(Debug, Clone)]
pub struct Given {
    /// The folder the follower reads, a kind's record named
    /// `KIND.json`.
    pub into: PathBuf,
    /// A folder of this program's own, where a record is read as the
    /// follower will read it before it is laid.
    pub staged: PathBuf,
}

/// What a run did with a kind's record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Did {
    /// The branch holds none: what is laid is left.
    Nothing,
    /// The branch holds the record that is laid already.
    Same,
    /// It laid the branch's record.
    Laid,
    /// What the branch holds couldn't be read as a record: what is
    /// laid is left.
    Unread,
    /// The record names a commit that isn't on the line its builds
    /// are made from: what is laid is left.
    Refused,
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
    /// Why it wasn't laid, where it couldn't be read or was refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Line {
    /// Whether the run should end badly for this line: a record the
    /// branch holds that wasn't one to lay.
    #[must_use]
    pub fn failed(&self) -> bool {
        matches!(self.did, Did::Unread | Did::Refused)
    }
}

/// Lays nothing yet.
pub fn lay(_given: &Given, _published: &mut dyn Published) -> Vec<Result<Line, String>> {
    Vec::new()
}

/// A branch fetched by git into stores of this program's own.
#[derive(Debug)]
pub struct Branch {
    /// Held for as long as the stores are read.
    _held: std::fs::File,
}

impl Branch {
    /// Fetches nothing yet.
    ///
    /// # Errors
    ///
    /// Always, yet.
    pub fn fetched(
        _own: &Path,
        _remote: &str,
        _branch: &str,
        _line: Option<&str>,
    ) -> Result<Self, String> {
        Err(why(&ended(Command::new("git"), Duration::ZERO)?))
    }
}

/// Says nothing yet.
fn why(_said: &Output) -> String {
    String::new()
}

/// Runs nothing yet.
fn ended(_program: Command, _within: Duration) -> Result<Output, String> {
    Err(String::new())
}

impl Published for Branch {
    fn held(&mut self, _name: &str) -> Result<Held, String> {
        Ok(Held::Nothing)
    }

    fn lined(&self) -> bool {
        false
    }

    fn on_line(&mut self, _sha: &str) -> Result<bool, String> {
        Ok(false)
    }
}

#[cfg(test)]
mod tests;
