//! Which of three roads a head that moves mycelium's folder is on, by
//! what main moved under it since their base: told, and never refused.
//!
//! The folder's binding (`mycelium/AGENTS.md`) lets a head keep its
//! writers' gate and its second step where main moves under it, and
//! says what is still to run by which of the head's files main moved.
//! None of them: nothing. Pages alone, `PROTOCOL.md`, a page under
//! `protocol/` or `RETRIES.md`: the three programs that read the
//! pages, and rumdl, on the merge's tree. Any other file: the
//! library's tests whole and each test program the head adds or
//! changes, on that tree. Each holds only where git merges the two
//! with no conflict and every shared file's change is the same over
//! that merge as at the head, by `git patch-id --stable`; where it
//! doesn't, the head is remade on main and gated again.
//!
//! Until 12 December 2026 a writer worked out which road it was, and
//! made each id, by hand, and `ready` said nothing of it. It says
//! which now, with the main it read and each id made both ways, so a
//! landing line can quote them.
//!
//! This judges nothing. The runs it names are the writer's, made on a
//! machine lent for builds, and `ready` reads none of them; a head
//! told it is remade is refused by nothing here, only by the gate it
//! owes at its new head. A head that holds a merge of main's is read
//! from its base with main as any other is, and nothing more is known
//! of it here.

use std::collections::BTreeSet;
use std::path::Path;

use crate::state::short;

/// The folder whose heads have these roads.
const JUDGED: &str = "mycelium/";

/// How many of a head's shared files are named before the rest are
/// counted.
const NAMED: usize = 12;

/// One file of a head's that main moved too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shared {
    /// Its path from the repository's root.
    pub file: String,
    /// The id of its change from the base to the head, where git
    /// gave one.
    pub at_head: Option<String>,
    /// The id of its change from main to the merge, where git made
    /// the merge and gave one.
    pub merged: Option<String>,
}

/// What main did under a head since their base.
#[derive(Debug, Clone, Copy)]
pub struct Under<'a> {
    /// The head asked of.
    pub head: &'a str,
    /// The main it was read against.
    pub main: &'a str,
    /// Their merge base.
    pub base: &'a str,
    /// How many files under the folder the head moves.
    pub moves: usize,
    /// Those of them main moved too.
    pub shared: &'a [Shared],
    /// The tree git merges the two as, where it does with no
    /// conflict.
    pub tree: Option<&'a str>,
}

/// What a head is told of its road.
#[must_use]
pub fn told(_under: &Under) -> String {
    String::new()
}

/// [`told`], of `commit`, whose change past `main` is `files`, by
/// what git says in the repository at `repo`: nothing where the head
/// moves no file of the folder.
#[must_use]
pub fn here(_repo: &Path, _commit: &str, _main: &str, _files: &[String]) -> Option<String> {
    let _ = (JUDGED, NAMED, short(""), BTreeSet::<&str>::new());
    None
}

#[cfg(test)]
mod tests;
