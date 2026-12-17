//! The checks judged at what a head lands as, whose failure at a tree
//! that doesn't hold origin's main blocks nothing.
//!
//! `tools/merge-net/at-the-merge.txt` names the checks that judge the
//! whole tree. Every change moves each of them, so every run builds
//! them, at the tree it is given. A tree that doesn't hold origin's
//! main isn't what lands, and what such a check says of it is as much
//! the word of the main it was cut from as of its change. On 16
//! December seven heads cut while main stood over the held count of
//! repeated lines failed their run on that count alone once main was
//! mended: five added no repeated line, and two added five and eight
//! under a figure with room for them. Six more failed that day on the
//! size of a folder's rules alone, which main had failed for nineteen
//! minutes. Such a run builds everything else first, 1,922 s of a
//! 32-core machine for one that day, and keeps no pass; the seven were
//! merged by hand, each on a count of what git made of main and it.
//!
//! `merge-net ready` builds those checks at the commit merging the head
//! into main makes, on every way to its yes, and there tells main's own
//! red from the head's (`tools/merge-net/src/ready/merged.rs`). So for a tree
//! that doesn't hold origin's main each of them is built alone, after
//! the rest, as a check main quarantines is (`quarantine.rs`): a
//! failure is said, under the log it failed with, and blocks nothing.
//! A tree that holds origin's main is what lands as far as this run can
//! read, and is held to them as it was.
//!
//! The list is read from origin's main, as the quarantine list is: it
//! is the one main's merge-net builds by, and a change can't add a name
//! to the list that excuses it. A repository with no such list judges
//! none so.
//!
//! What this gives up: a head behind main that fails one of them by its
//! own lines learns it from `ready`, not from this run, and where
//! `ready` is asked on a machine that doesn't build for the checks'
//! system, which weighs nothing at the merge, from the net after it.
//! What it leaves as it was: a check off the list that fails at the
//! head's merge base, and that the change moves too, still fails the
//! run.

use std::process::{Command, Stdio};

use crate::left::{list_at, named};
use crate::quarantine::Held;

/// The list of the checks built at the merge, as the tree keeps it.
const LIST: &str = "tools/merge-net/at-the-merge.txt";

/// Why a failure of one of them blocks nothing, as it is said.
const WHY: &str = "this tree doesn't hold origin's main, and merge-net ready judges the check \
                   at what the head lands as";

/// Whether the tree at `root` is known not to hold `main`: git says
/// its commit doesn't come after it. Where git can't say, as of a main
/// it doesn't know, the tree is held as one that does.
fn behind(root: &str, main: &str) -> bool {
    Command::new("git")
        .args(["-C", root, "merge-base", "--is-ancestor", main, "HEAD"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|ended| ended.code() == Some(1))
}

/// Each check `list` names, held as one whose failure blocks nothing.
fn judged(list: &str) -> impl Iterator<Item = Held> {
    named(list).into_iter().map(|test| Held {
        test,
        listings: Vec::new(),
        judged: Some(WHY),
    })
}

/// `held`, main's quarantine, and after it each check `main` lists as
/// judged at what a head lands as, where the tree at `root` doesn't
/// hold `main`. A check main quarantines too is found by its entry,
/// which comes first.
pub fn beside(mut held: Vec<Held>, root: &str, main: &str) -> Vec<Held> {
    if behind(root, main) {
        held.extend(judged(&list_at(root, main, LIST).unwrap_or_default()));
    }
    held
}

#[cfg(test)]
mod tests;
