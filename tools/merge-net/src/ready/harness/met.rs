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
//!
//! The head is told which of the five met it, and a line of
//! `through.jsonl` keeps a word for it, so the moves that still have
//! a harness head weighed again can be counted by their cause. What
//! couldn't be read is no sixth: it is said as unread, and the head
//! is weighed again. That takes in a folder that couldn't be asked
//! for a join's file, which is so read as no folder without one.

use std::path::Path;

use super::{barred, folder_at, join, stacked};
use crate::ready::plainly;

/// How a move of origin's main met the harness's gate's reading of a
/// head, or the folder that lands.
#[derive(Debug, PartialEq, Eq)]
pub enum Met {
    /// Main's `harness/` is another tree.
    Folder,
    /// Main moved this entry, which the gate refuses of a head.
    Refused(String),
    /// The pass is read at a join in the head's place.
    Joined,
    /// Main moved this path, which its list of judges names.
    Judge(String),
    /// The `harness/` git makes of the head and main is another tree.
    Landed,
}

impl Met {
    /// The word a line of `through.jsonl` keeps for it.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Folder => "met-folder",
            Self::Refused(_) => "met-refused",
            Self::Joined => "met-join",
            Self::Judge(_) => "met-judge",
            Self::Landed => "met-landed",
        }
    }

    /// How a head weighed at the main `at` is told of it: each says
    /// what is no longer as it was, and than what.
    pub fn said(&self, at: &str) -> String {
        let at = crate::state::short(at);
        match self {
            Self::Folder => format!(
                "main's harness/ is no longer the tree it was at {at}, where the head was \
                 weighed"
            ),
            Self::Refused(file) => format!(
                "main moved {}, which the harness's gate refuses beside a head's own move \
                 of it",
                plainly(file)
            ),
            Self::Joined => "the gate's pass is read at a join of the head with an earlier \
                             main, and what git makes of that join and main is asked only \
                             in a weighing"
                .to_owned(),
            Self::Judge(file) => {
                format!("main moved {}, which its gate judges by", plainly(file))
            }
            Self::Landed => format!(
                "the harness/ git makes of the head and main is no longer the tree it made \
                 with main at {at}, which was weighed"
            ),
        }
    }
}

/// The `harness/` git makes of the head at `commit` and `main` in
/// the repository at `repo`: what git said where it made none, as
/// of two it can't merge, which no weighing passed.
fn landed(repo: &Path, commit: &str, main: &str) -> Result<String, String> {
    match super::super::which::merge_of(repo, main, commit)? {
        Some(made) => folder_at(repo, &made),
        None => Err(format!(
            "git merges {} and the head only with a conflict",
            crate::state::short(main)
        )),
    }
}

/// How origin's main, which `moved` those files from `at` to `is` in
/// the repository at `repo`, met the harness's gate's reading of the
/// head at `commit`, whose pass lies in the folder `gate` where one
/// is named: nothing where it met none of it, and what git or the
/// folder said where one of them didn't say.
pub fn by_main(
    repo: &Path,
    commit: &str,
    (at, is): (&str, &str),
    moved: &[String],
    gate: Option<&Path>,
) -> Result<Option<Met>, String> {
    if folder_at(repo, at)? != folder_at(repo, is)? {
        return Ok(Some(Met::Folder));
    }
    let refused = |file: &&String| barred(is, std::slice::from_ref(*file)).is_some();
    if let Some(file) = moved.iter().find(refused) {
        return Ok(Some(Met::Refused(file.clone())));
    }
    // A folder that can't be asked is not one without the file.
    let joined = gate.map_or(Ok(false), |folder| {
        folder.join(join::FILE).try_exists().map_err(|error| {
            format!(
                "whether {} holds a join's file wasn't read: {error}",
                plainly(&folder.display().to_string())
            )
        })
    })?;
    if joined {
        return Ok(Some(Met::Joined));
    }
    if let Some(file) = stacked::moved_a_judge(repo, at, is)? {
        return Ok(Some(Met::Judge(file)));
    }
    let apart = landed(repo, commit, at)? != landed(repo, commit, is)?;
    Ok(apart.then_some(Met::Landed))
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
    fn met_by(name: &str, file: &str, words: &str) -> Result<Option<Met>, String> {
        let (repo, at, head) = gated(name);
        let is = lay(&repo, file, words);
        let moved = [file.to_owned()];
        let said = by_main(&repo, &head, (&at, &is), &moved, None);
        let _ = fs::remove_dir_all(&repo);
        said
    }

    #[test]
    fn a_main_that_moved_a_page_alone_meets_nothing_of_a_harness_heads_gate() {
        assert_eq!(
            met_by("met-page", "page.md", "another\n"),
            Ok(None),
            "a main that moved one page was read as meeting the harness's gate, so a \
             head of the harness's is weighed again at every move of main"
        );
    }

    // Each by its own name, and by the one of the five that holds it:
    // a later narrowing mustn't lose one, nor one stand in for another.
    #[test]
    fn a_main_that_moved_what_the_gate_reads_or_refuses_meets_a_harness_head_and_says_how() {
        let more = format!("{LINES}seven\n");
        let named = |file: &str| file.to_owned();
        for (name, file, words, how) in [
            (
                "met-both",
                "harness/scripts/both-moved-by-rules.txt",
                more.as_str(),
                Met::Folder,
            ),
            (
                "met-gate",
                "harness/scripts/merge-gate.sh",
                more.as_str(),
                Met::Folder,
            ),
            (
                "met-list",
                "harness/scripts/judged-by-main.txt",
                more.as_str(),
                Met::Folder,
            ),
            ("met-file", "harness/c.ts", more.as_str(), Met::Folder),
            // Main lays the file the head lays, word for word: the
            // folder git makes is the same at both mains, and only
            // main's own folder tells the move.
            ("met-same", "harness/b.ts", "a\n", Met::Folder),
            (
                "met-judge",
                "judge.txt",
                more.as_str(),
                Met::Judge(named("judge.txt")),
            ),
            (
                "met-attributes",
                ".gitattributes",
                more.as_str(),
                Met::Refused(named(".gitattributes")),
            ),
            // Git lands main's line in the file the head took in.
            ("met-edge", "w.ts", more.as_str(), Met::Landed),
        ] {
            assert_eq!(
                met_by(name, file, words),
                Ok(Some(how)),
                "a main that moved {file} left a harness head's gate alone, or met it \
                 another way than the one that holds that move"
            );
        }
    }

    #[test]
    fn each_way_a_move_meets_the_gate_is_said_and_kept_by_a_word_of_its_own() {
        let file = || "a/b".to_owned();
        let each = [
            Met::Folder,
            Met::Refused(file()),
            Met::Joined,
            Met::Judge(file()),
            Met::Landed,
        ];
        assert_eq!(
            each.each_ref()
                .map(|met| (met.word(), met.said("0123456789abcdef"))),
            [
                (
                    "met-folder",
                    "main's harness/ is no longer the tree it was at 0123456789ab, where \
                     the head was weighed"
                        .to_owned()
                ),
                (
                    "met-refused",
                    "main moved a/b, which the harness's gate refuses beside a head's own \
                     move of it"
                        .to_owned()
                ),
                (
                    "met-join",
                    "the gate's pass is read at a join of the head with an earlier main, \
                     and what git makes of that join and main is asked only in a weighing"
                        .to_owned()
                ),
                (
                    "met-judge",
                    "main moved a/b, which its gate judges by".to_owned()
                ),
                (
                    "met-landed",
                    "the harness/ git makes of the head and main is no longer the tree it \
                     made with main at 0123456789ab, which was weighed"
                        .to_owned()
                ),
            ],
            "a way main's move met the harness's gate isn't said as ruled, or two are \
             kept by one word"
        );
    }

    // Two git can't merge land no folder to hold to the one weighed.
    #[test]
    fn a_head_git_merges_with_main_only_with_a_conflict_is_said_and_meets_nothing() {
        let (repo, at, _) = gated("met-clash");
        git_in(&repo, &["checkout", "-q", "topic"]);
        let head = lay(&repo, "page.md", "the head's\n");
        git_in(&repo, &["checkout", "-q", "main"]);
        let is = lay(&repo, "page.md", "main's\n");
        let said = by_main(&repo, &head, (&at, &is), &["page.md".to_owned()], None);
        let _ = fs::remove_dir_all(&repo);
        assert!(
            said.as_ref()
                .is_err_and(|why| why.ends_with("and the head only with a conflict")),
            "a head git can't merge with the main that is was read as one main's move \
             met, or as one it left alone: {said:?}"
        );
    }

    #[test]
    fn a_pass_read_at_a_join_or_a_move_git_cant_read_stands_past_no_move() {
        let (repo, at, head) = gated("met-join");
        let is = lay(&repo, "page.md", "another\n");
        let moved = ["page.md".to_owned()];
        let folder = repo.join("gate-out");
        fs::create_dir_all(&folder).unwrap();
        let asked =
            |gate: &Path, main: &str| by_main(&repo, &head, (&at, main), &moved, Some(gate));
        let bare = asked(&folder, &is);
        fs::write(folder.join(join::FILE), "").unwrap();
        let joined = asked(&folder, &is);
        // A file is no folder, so whether it holds one can't be asked.
        let unasked = asked(&repo.join("page.md"), &is);
        let unread = asked(&folder, "no-commit");
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            (bare, joined, unread.is_err()),
            (Ok(None), Ok(Some(Met::Joined)), true),
            "a folder with no join's file was read as a join's, a pass read at a join \
             stood past a move of main, or a main git couldn't read was read as one \
             that met nothing"
        );
        assert!(
            unasked
                .as_ref()
                .is_err_and(|why| why.contains("holds a join's file wasn't read: ")),
            "a folder that couldn't be asked for a join's file was read as one without \
             it: {unasked:?}"
        );
    }
}
