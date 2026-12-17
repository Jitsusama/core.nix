//! Whether a move of origin's main under a weighing is one the
//! harness's gate, or the folder that lands, could read another way.
//!
//! A yes weighed at one main stands past a move that left the head
//! alone (`ready/weighed/apart.rs`), and until 17 December a head of
//! the harness's stood past none: its gate reads main, so every move
//! had it weighed again. In the runs kept from 14 to 16 December 30
//! weighings were made again, 22 of them for a head of the harness's,
//! and under none of the 22 had main moved a path of `harness/`. On
//! 17 December a head of one test file was weighed five times in four
//! minutes and told to ask again; four of the six merges under it
//! moved the crate, a module and a page.
//!
//! What the gate's reading asks of main lies under the folder: main's
//! own copy of it, the gate's scripts, the rules a merged run runs
//! and the two lists (`harness.rs`, `merged.rs`, `by_rules.rs`,
//! `stacked.rs`). So a move is read here as one that meets the head
//! where any of five holds, and the head is then weighed again:
//!
//! - Main's `harness/` is another tree after the move. A list of the
//!   gate's or one of its scripts is such a move, by its path.
//! - Main moved an entry the gate refuses outright: the folder's name
//!   but for case, a `node_modules` at the top, the attributes above
//!   the folder.
//! - Main moved a path its list of what the gate judges by names,
//!   should a line of it ever lie beside the folder.
//! - The folder git makes of the head and main is another tree after
//!   the move, as where the head took a file into the folder and main
//!   changed it where it lay.
//! - The pass is read at a join in the head's place (`join.rs`), which
//!   is held to what git makes of the join and main, asked in the
//!   weighing made again.
//!
//! Past any other move each word the reading takes from main is the
//! word it took, and the folder that lands is the one weighed.

use std::ffi::OsString;
use std::path::Path;

use super::{FOLDER, barred, folder_at, join, stacked};

/// Whether origin's main, which `moved` those files from `at` to `is`
/// in the repository at `repo`, met the harness's gate's reading of
/// the head at `commit`, whose pass lies where `named`, the ask's
/// environment, says: what git said where it didn't say.
pub fn by_main(
    repo: &Path,
    commit: &str,
    (at, is): (&str, &str),
    moved: &[String],
    named: &dyn Fn(&str) -> Option<OsString>,
) -> Result<bool, String> {
    if folder_at(repo, at)? != folder_at(repo, is)? || barred(is, moved).is_some() {
        return Ok(true);
    }
    let joined = named(FOLDER)
        .filter(|folder| !folder.is_empty())
        .is_some_and(|folder| Path::new(&folder).join(join::FILE).exists());
    if joined || stacked::moved_a_judge(repo, at, is)? {
        return Ok(true);
    }
    // Two git can't merge make no folder: the weighing made again
    // says so.
    let lands = |main: &str| -> Result<Option<String>, String> {
        match super::super::which::merge_of(repo, main, commit)? {
            Some(made) => folder_at(repo, &made).map(Some),
            None => Ok(None),
        }
    };
    let (before, after) = (lands(at)?, lands(is)?);
    Ok(before.is_none() || before != after)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::super::tests::lay;
    use super::*;
    use crate::tests::{commit, git_in, scratch};

    /// What a file of the case's reads where it was first laid.
    const LINES: &str = "one\ntwo\nthree\nfour\nfive\nsix\n";

    /// A repository whose main holds a gate's script, a list naming
    /// it and `judge.txt` beside the folder, a page and `w.ts`, and a
    /// head cut there that moves a file of the harness's and takes
    /// `w.ts` into the folder: the repository, main and the head.
    fn gated(name: &str) -> (PathBuf, String, String) {
        let repo = scratch(name);
        fs::create_dir_all(repo.join("harness/scripts")).unwrap();
        lay(&repo, "harness/scripts/merge-gate.sh", "true\n");
        let list = "harness/scripts/*.sh\njudge.txt\n";
        lay(&repo, "harness/scripts/judged-by-main.txt", list);
        lay(&repo, "judge.txt", LINES);
        lay(&repo, "page.md", LINES);
        let main = lay(&repo, "w.ts", LINES);
        git_in(&repo, &["checkout", "-q", "-b", "topic"]);
        lay(&repo, "harness/b.ts", "a\n");
        git_in(&repo, &["mv", "w.ts", "harness/w.ts"]);
        let head = commit(&repo, "the head");
        git_in(&repo, &["checkout", "-q", "main"]);
        (repo, main, head)
    }

    /// What [`by_main`] says of [`gated`]'s head once its main laid
    /// `words` as `file`, with no folder named.
    fn met_by(name: &str, file: &str, words: &str) -> Result<bool, String> {
        let (repo, at, head) = gated(name);
        let is = lay(&repo, file, words);
        let moved = [file.to_owned()];
        let said = by_main(&repo, &head, (&at, &is), &moved, &|_| None);
        let _ = fs::remove_dir_all(&repo);
        said
    }

    #[test]
    fn a_main_that_moved_a_page_alone_meets_nothing_of_a_harness_heads_gate() {
        assert_eq!(
            met_by("met-page", "page.md", "another\n"),
            Ok(false),
            "a main that moved one page was read as meeting the harness's gate, so a \
             head of the harness's is weighed again at every move of main"
        );
    }

    // Each by its own name: a later narrowing mustn't lose one.
    #[test]
    fn a_main_that_moved_what_the_gate_reads_or_refuses_meets_a_harness_head() {
        for (name, file, why) in [
            (
                "met-both",
                "harness/scripts/both-moved-by-rules.txt",
                "the list of paths given to the rules alone",
            ),
            (
                "met-gate",
                "harness/scripts/merge-gate.sh",
                "the gate's own script",
            ),
            (
                "met-list",
                "harness/scripts/judged-by-main.txt",
                "the list of what the gate judges by",
            ),
            ("met-file", "harness/c.ts", "a file of the folder's"),
            (
                "met-judge",
                "judge.txt",
                "a path beside the folder that the list names",
            ),
            (
                "met-attributes",
                ".gitattributes",
                "the attributes above the folder",
            ),
            // Git lands main's line in the file the head took in.
            ("met-edge", "w.ts", "a file the head took into the folder"),
        ] {
            assert_eq!(
                met_by(name, file, &format!("{LINES}seven\n")),
                Ok(true),
                "a main that moved {why} was read as leaving a harness head's gate alone"
            );
        }
    }

    #[test]
    fn a_pass_read_at_a_join_or_a_move_git_cant_read_stands_past_no_move() {
        let (repo, at, head) = gated("met-join");
        let is = lay(&repo, "page.md", "another\n");
        let moved = ["page.md".to_owned()];
        let folder = repo.join("gate-out");
        fs::create_dir_all(&folder).unwrap();
        let named = |_: &str| Some(folder.clone().into_os_string());
        let bare = by_main(&repo, &head, (&at, &is), &moved, &named);
        fs::write(folder.join(join::FILE), "").unwrap();
        let joined = by_main(&repo, &head, (&at, &is), &moved, &named);
        let unread = by_main(&repo, &head, (&at, "no-commit"), &moved, &|_| None);
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            (bare, joined, unread.is_err()),
            (Ok(false), Ok(true), true),
            "a folder with no join's file was read as a join's, a pass read at a join \
             stood past a move of main, or a main git couldn't read was read as one \
             that met nothing"
        );
    }
}
