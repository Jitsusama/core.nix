//! How a machine's starts cut trees of their own and how one is
//! taken down, as it declares it: the programs it names, each read
//! by itself beside the cut, so one a build can't run spoils no
//! other; and which of them a start's words name after its launcher's
//! ([`TreeProgram`]), each by the key it is declared under.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// How a start cuts a tree of its own here ([`super::Declared::trees`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trees {
    /// The program that cuts one, a whole path: run as `CUT NAME ZONE`
    /// as the session's account, within its launcher, in the folder the
    /// start begins in, it cuts a tree called `NAME` with `ZONE` checked
    /// out and prints the folder to begin in alone; or ends non-zero,
    /// saying why, and the start begins where it would have, but for
    /// a strict one left in its sessions' home, which runs no command.
    pub cut: PathBuf,
    /// The program that makes a sprout's own folder, a whole path,
    /// where this machine's launcher runs its sessions as another
    /// account than the node's, whose home the node can't write: run
    /// as `OWN NAME` as the session's account, within its launcher, it
    /// makes the folder `NAME` under that account's
    /// [`crate::sprout::OWN_ROOT`], closed to every other account,
    /// and prints the whole folder alone; or ends non-zero, saying
    /// why, and the start begins in that account's home, as it does
    /// where none is declared. One that is no whole path is left out,
    /// and spoils nothing else.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "whole_or_none"
    )]
    pub own: Option<PathBuf>,
    /// The program that takes down a tree `cut` made, a whole path:
    /// run as `FELL NAME` as the session's account, within its
    /// launcher, with nothing on its terminal, it takes down the tree
    /// called `NAME` that this machine's `cut` made and prints
    /// nothing; or ends non-zero, saying why, and the tree is left.
    /// It refuses, itself, a tree a session holds and one that holds
    /// work its repository doesn't, since it alone can see the tree.
    /// The node runs it, once, for a tree nothing there may begin in
    /// again: its hold ended for good, or a carry of its session
    /// landed elsewhere; and again, later, only where it ended 75,
    /// as one that can't judge the tree now does. Where none is
    /// declared a tree is left. One that is no whole path is left
    /// out, and spoils nothing else.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "whole_or_none"
    )]
    pub fell: Option<PathBuf>,
    /// The program that cuts a tree of a repository this machine has
    /// a checkout of, a whole path: run as `REPOSITORY NAME SPELLED`
    /// as `cut` is run, SPELLED the repository as a start carries one
    /// ([`crate::sprout::carried`]), it cuts a tree called `NAME` of
    /// this machine's own checkout of that repository, at the trunk
    /// its origin has, and prints the folder to begin in alone; or
    /// ends non-zero, saying why, as where this machine has no
    /// checkout of it, since it clones none. A start begins in such
    /// a tree or, an agent's, nowhere. One that is no whole path is
    /// left out, and spoils nothing else.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "whole_or_none"
    )]
    pub repository: Option<PathBuf>,
}

/// A program of [`Trees`] that a start's words name after its
/// launcher's, so the launcher takes them for a session's start: by
/// the key it is declared under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreeProgram {
    /// The one that cuts a zone's tree ([`Trees::cut`]).
    Cut,
    /// The one that cuts a repository's tree ([`Trees::repository`]).
    Repository,
    /// The one that makes a sprout's own folder ([`Trees::own`]).
    Own,
}

impl fmt::Display for TreeProgram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Cut => "cut",
            Self::Repository => "repository",
            Self::Own => "own",
        })
    }
}

impl Trees {
    /// The program declared under `key`, or none where the machine
    /// declares none there.
    #[must_use]
    pub fn program(&self, key: TreeProgram) -> Option<&Path> {
        match key {
            TreeProgram::Cut => Some(self.cut.as_path()),
            TreeProgram::Repository => self.repository.as_deref(),
            TreeProgram::Own => self.own.as_deref(),
        }
    }
}

#[cfg(test)]
impl Trees {
    /// A machine's trees as one declaring `cut` and no program beside
    /// it has them: what a case's machine declares where it cuts.
    pub(crate) fn cut_by(cut: impl Into<PathBuf>) -> Self {
        Self {
            cut: cut.into(),
            own: None,
            fell: None,
            repository: None,
        }
    }
}

/// How a start cuts a tree here as declared, or none where it isn't in
/// the shape this build reads, or its program isn't a whole path, which
/// spoils only it; with it the program that makes a sprout's own
/// folder, the one that takes a tree down and the one that cuts a
/// repository's tree, each left out alone where it is no whole path.
pub(super) fn trees_or_none<'de, D: serde::Deserializer<'de>>(
    said: D,
) -> Result<Option<Trees>, D::Error> {
    Ok(Option::<serde_json::Value>::deserialize(said)?
        .and_then(|trees| serde_json::from_value::<Trees>(trees).ok())
        .filter(|trees| trees.cut.is_absolute()))
}

/// A program's whole path as `trees` names it beside the cut, or none
/// where it is said in another shape or is no whole path: such a one
/// spoils only itself, never the way to cut a tree.
fn whole_or_none<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<PathBuf>, D::Error> {
    Ok(serde_json::Value::deserialize(said)?
        .as_str()
        .filter(|program| program.starts_with('/'))
        .map(PathBuf::from))
}
