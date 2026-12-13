//! Whether a main that moved while a head was weighed left the head
//! alone, so that the yes weighed stands (`stands.rs`).
//!
//! On 13 December a change to one module's page was weighed three
//! times in one ask, on a machine full of other builds, and told to
//! ask again: eighteen minutes for no answer. Main moved under each
//! weighing, in files the change never touched. Each such move makes
//! another tree, so the checks that judge the whole tree are built
//! from nothing, and a head is answered no faster than main stands
//! still: a queue behind every other writer's merge.
//!
//! So a main that moved under a weighing and left the head alone
//! leaves its yes standing: it moved no file the head moves, the two
//! don't both move files under `mycelium/`, whose road reads lines
//! and counts across files (`which/`), and git merges the two with no
//! conflict. Any other move has the head weighed again.
//!
//! What this gives up: two changes that each fit under a whole-tree
//! figure and land within one weighing redden main. The net judges
//! that main after the merge and says its red to both writers, as it
//! does of two that land between a yes and its merge, which no
//! weighing closed.

use std::collections::HashSet;
use std::path::Path;

use crate::state::short;

/// The folder whose heads are asked more than the files both moved
/// say (`which/`).
const ROAD: &str = "mycelium/";

/// Whether a head that moves `head` and a main that moved `main` leave
/// each other alone: the head moves a file, no file is both's, and
/// they don't both move files under [`ROAD`].
fn alone(head: &HashSet<String>, main: &HashSet<String>) -> bool {
    let road = |files: &HashSet<String>| files.iter().any(|file| file.starts_with(ROAD));
    !head.is_empty() && head.is_disjoint(main) && !(road(head) && road(main))
}

/// What is said of a yes that stands as weighed at `at` though main is
/// `is`, of a head that moves `files` files.
fn line(files: usize, at: &str, is: &str) -> String {
    let left = if files == 1 {
        "not the one file the head moves".to_owned()
    } else {
        format!("none of the {files} files the head moves")
    };
    format!(
        "origin's main moved from {} to {is} while this was weighed, and with it {left}; \
         git merges the two with no conflict, so the yes is said as weighed at {}, and \
         what the two make together is the net's to judge after the merge",
        short(at),
        short(at),
        is = short(is),
    )
}

/// What is said where the yes of the head at `commit`, weighed at the
/// main `at`, stands though origin's main is now `is`, in the
/// repository at `repo`; nothing where main's move has the head
/// weighed again.
pub fn said(repo: &Path, commit: &str, at: &str, is: &str) -> Result<Option<String>, String> {
    let moved = |from: &str, to: &str| {
        let asked = ["diff", "--name-only", "--no-renames", "-z", from, to];
        crate::gits::names(repo, &asked)
    };
    let base = crate::git_at(repo, &["merge-base", at, commit])?;
    let (head, main) = (moved(&base, commit)?, moved(at, is)?);
    // Asked last: git writes the merge's tree to answer.
    let stands = alone(&head, &main) && crate::earlier::merged_tree(repo, is, commit).is_some();
    Ok(stands.then(|| line(head.len(), at, is)))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::super::tests::put;
    use super::*;
    use crate::tests::{git_in, scratch};

    /// A repository whose main gained each of `on_main` after a head
    /// cut there gained each of `on_head`: the repository, the main
    /// the head was cut at, main as it is and the head.
    fn moved(name: &str, on_main: &[&str], on_head: &[&str]) -> (PathBuf, String, String, String) {
        let repo = scratch(name);
        let at = put(&repo, "first", "first\n");
        git_in(&repo, &["branch", "head"]);
        let mut is = at.clone();
        for file in on_main {
            is = put(&repo, file, "main's\n");
        }
        git_in(&repo, &["checkout", "-q", "head"]);
        let mut head = at.clone();
        for file in on_head {
            head = put(&repo, file, "the head's\n");
        }
        (repo, at, is, head)
    }

    /// What [`said`] answers of the head and the mains of [`moved`].
    fn told(name: &str, on_main: &[&str], on_head: &[&str]) -> Result<Option<String>, String> {
        let (repo, at, is, head) = moved(name, on_main, on_head);
        let told = said(&repo, &head, &at, &is);
        let _ = std::fs::remove_dir_all(&repo);
        told.map(|line| line.map(|line| line.replace(short(&at), "AT").replace(short(&is), "IS")))
    }

    fn names(files: &[&str]) -> HashSet<String> {
        files.iter().map(|file| (*file).to_owned()).collect()
    }

    // As on 13 December: main moved in files the head never touched.
    #[test]
    fn a_main_that_moved_other_files_under_a_weighing_leaves_the_yes_standing_and_says_so() {
        let two = told(
            "apart-two",
            &["modules/a.nix"],
            &["docs/b.md", "tools/c.rs"],
        );
        assert_eq!(
            two,
            Ok(Some(
                "origin's main moved from AT to IS while this was weighed, and with it none \
                 of the 2 files the head moves; git merges the two with no conflict, so the \
                 yes is said as weighed at AT, and what the two make together is the net's to \
                 judge after the merge"
                    .to_owned()
            )),
            "a main that moved another file than the head's two had the head weighed again, \
             or the line doesn't say both mains, the head's files and what is left to the net"
        );
        // The crate's folder asks more only where both move under it.
        let one = told("apart-one", &["mycelium/src/a.rs"], &["docs/b.md"]);
        assert!(
            one.as_ref().is_ok_and(|line| line
                .as_ref()
                .is_some_and(|line| line.contains("with it not the one file the head moves;"))),
            "a head of one file elsewhere, under a main that moved the crate's folder, was \
             weighed again or its one file is counted otherwise: {one:?}"
        );
    }

    #[test]
    fn a_main_that_moved_what_the_head_may_meet_has_the_head_weighed_again() {
        for (name, on_main, on_head, why) in [
            (
                "apart-same",
                &["docs/b.md"][..],
                &["docs/b.md", "c"][..],
                "a file of the head's",
            ),
            (
                "apart-road",
                &["mycelium/src/a.rs"][..],
                &["mycelium/src/b.rs"][..],
                "the crate's folder, as the head does",
            ),
            // A folder of the head's where main laid a file: no name is
            // both's, and git merges the two only with a conflict.
            (
                "apart-clash",
                &["a"][..],
                &["a/b"][..],
                "a name the head's folder has",
            ),
            (
                "apart-none",
                &["docs/b.md"][..],
                &[][..],
                "under a head that moves nothing",
            ),
        ] {
            assert_eq!(
                told(name, on_main, on_head),
                Ok(None),
                "a yes was left standing though main moved {why}"
            );
        }
    }

    #[test]
    fn a_head_and_a_main_are_alone_where_no_file_is_boths_and_not_both_move_the_crate() {
        let alone = |head: &[&str], main: &[&str]| alone(&names(head), &names(main));
        assert_eq!(
            [
                alone(&["a", "mycelium/b"], &["c", "d"]),
                alone(&["a"], &["mycelium/b", "mycelium/c"]),
                alone(&["a", "b"], &["b"]),
                alone(&["mycelium/a"], &["mycelium/b"]),
                alone(&[], &["b"]),
                // A folder named alike is no file under the crate's.
                alone(&["mycelium-site/a"], &["mycelium/b"]),
            ],
            [true, true, false, false, false, true],
            "a head and a main that share no file and don't both move the crate's folder \
             aren't read as alone, or two that share one, both move it, or a head of no file, \
             are"
        );
    }
}
