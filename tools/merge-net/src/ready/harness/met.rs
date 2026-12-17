//! Whether a move of origin's main under a weighing is one the
//! harness's gate could read another way.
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
//! That first reading stood a head past a move only where main's
//! `harness/` and the folder git makes of the two were the same
//! trees after it. On the night of 17 December main moved 70 times
//! in an hour, eight paths of `harness/` among one stretch's moves
//! and none that #13718's head moved, and that head was weighed
//! again three times over. So a head of the harness's now stands by
//! paths, as any head does (`ready/weighed/apart.rs`): past a main
//! that moved no path the head moves, where git merges the two with
//! no conflict. What the suite makes of the two together is said of
//! main after the merge. Two heads that share no path and no
//! conflict can so be red together, on main, and that is what this
//! gives up.
//!
//! Beside its own paths, a move is read here as one that meets the
//! head where any of these holds, and the head is then weighed
//! again:
//!
//! - Main moved an entry the gate refuses outright: the folder's name
//!   but for case, a `node_modules` at the top, the attributes above
//!   the folder.
//! - Main moved what the gate's reading takes from main for every
//!   head: a script or a list at the top of `harness/scripts/`, as
//!   the gate's own script, the rules a merged run runs and the two
//!   lists are (`harness.rs`, `merged.rs`, `by_rules.rs`,
//!   `stacked.rs`), or what the package's programs are installed
//!   from, `harness/package.json` and `harness/pnpm-lock.yaml`.
//! - Main moved a path its list of what the gate judges by names.
//! - The pass is read at a join in the head's place (`join.rs`), and
//!   main moved a path the head moves since the main that join was
//!   made with: the paths are asked from that main, an earlier one
//!   than the main weighed. A join whose main can't be read from its
//!   file is met by any move.
//!
//! The head is told which of them met it, and a line of
//! `through.jsonl` keeps a word for it, so the moves that still have
//! a harness head weighed again can be counted by their cause. What
//! couldn't be read is none of them: it is said as unread, and the
//! head is weighed again. That takes in a folder that couldn't be
//! asked for a join's file, which is so read as no folder without
//! one.

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use super::{barred, join, stacked};
use crate::ready::plainly;
use crate::state::short;

/// How a move of origin's main met the harness's gate's reading of a
/// head.
#[derive(Debug, PartialEq, Eq)]
pub enum Met {
    /// Main moved this entry, which the gate refuses of a head.
    Refused(String),
    /// Main moved this file, which the gate reads from main for
    /// every head.
    Read(String),
    /// Main moved this path, which its list of judges names.
    Judge(String),
    /// The pass is read at a join whose main couldn't be read.
    Joined,
    /// Main moved this path, which the head moves too, since the
    /// main the pass's join was made with, named second.
    Since(String, String),
}

impl Met {
    /// The word a line of `through.jsonl` keeps for it.
    pub fn word(&self) -> &'static str {
        match self {
            Self::Refused(_) => "met-refused",
            Self::Read(_) => "met-read",
            Self::Judge(_) => "met-judge",
            Self::Joined => "met-join",
            Self::Since(..) => "met-since",
        }
    }

    /// How a head is told of it: each says what main moved, and why
    /// that meets the head.
    pub fn said(&self) -> String {
        match self {
            Self::Refused(file) => format!(
                "main moved {}, which the harness's gate refuses beside a head's own move \
                 of it",
                plainly(file)
            ),
            Self::Read(file) => format!(
                "main moved {}, which the harness's gate reads from main for every head",
                plainly(file)
            ),
            Self::Judge(file) => {
                format!("main moved {}, which its gate judges by", plainly(file))
            }
            Self::Joined => "the gate's pass is read at a join, and the main that join was \
                             made with couldn't be read from its file, so what main moved \
                             since it can't be told"
                .to_owned(),
            Self::Since(file, main) => format!(
                "the gate's pass is read at a join of the head with main at {}, and main \
                 has since moved {}, which the head moves too",
                short(main),
                plainly(file)
            ),
        }
    }
}

/// Whether the gate's reading takes `file` from main whatever head
/// it reads: a script or a list at the top of the gate's folder of
/// scripts, however its kind is cased, or a file the package's
/// programs are installed from.
fn read_from_main(file: &str) -> bool {
    let script = file.strip_prefix("harness/scripts/").is_some_and(|name| {
        let kind = Path::new(name).extension();
        let read = |as_kind: &str| kind.is_some_and(|kind| kind.eq_ignore_ascii_case(as_kind));
        !name.contains('/') && (read("sh") || read("txt"))
    });
    script || ["harness/package.json", "harness/pnpm-lock.yaml"].contains(&file)
}

/// What the join's file in `folder` holds: nothing where the folder
/// holds none, its pass then being one read at the head.
fn join_in(folder: &Path) -> Result<Option<String>, String> {
    // A folder that can't be asked is not one without the file.
    match fs::read_to_string(folder.join(join::FILE)) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "whether {} holds a join's file wasn't read: {error}",
            plainly(&folder.display().to_string())
        )),
    }
}

/// How origin's main, which `moved` those files from `at` to `is` in
/// the repository at `repo`, met the harness's gate's reading of the
/// head at `commit`, which moves the files `own` and whose pass lies
/// in the folder `gate` where one is named: nothing where it met
/// none of it, and what git or the folder said where one of them
/// didn't say. The head's own paths from `at` are its asker's to
/// hold to main's.
pub fn by_main(
    repo: &Path,
    commit: &str,
    (at, is): (&str, &str),
    (own, moved): (&[String], &[String]),
    gate: Option<&Path>,
) -> Result<Option<Met>, String> {
    let refused = |file: &&String| barred(is, std::slice::from_ref(*file)).is_some();
    if let Some(file) = moved.iter().find(refused) {
        return Ok(Some(Met::Refused(file.clone())));
    }
    if let Some(file) = moved.iter().find(|file| read_from_main(file)) {
        return Ok(Some(Met::Read(file.clone())));
    }
    if let Some(file) = stacked::moved_a_judge(repo, at, is)? {
        return Ok(Some(Met::Judge(file)));
    }
    let Some(text) = gate.map(join_in).transpose()?.flatten() else {
        return Ok(None);
    };
    // A join is of this head, with a main the one weighed holds: a
    // file that names another of either, or none git knows, is read
    // as naming no main.
    let known =
        |main: &&str| crate::git_at(repo, &["merge-base", "--is-ancestor", *main, at]).is_ok();
    let named = join::read(&text).filter(|[_, whose, _]| *whose == commit);
    let Some(main) = named.map(|[main, ..]| main).filter(known) else {
        return Ok(Some(Met::Joined));
    };
    let since = crate::touched_in(repo, main, is)?;
    let shared = since.into_iter().find(|file| own.contains(file));
    Ok(shared.map(|file| Met::Since(file, main.to_owned())))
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
        let own = OWN.map(str::to_owned);
        let said = by_main(&repo, &head, (&at, &is), (&own[..], &moved[..]), None);
        let _ = fs::remove_dir_all(&repo);
        said
    }

    /// The paths [`gated`]'s head moves, a file taken into the
    /// folder named where it lay and where it lies.
    const OWN: [&str; 3] = ["harness/b.ts", "harness/w.ts", "w.ts"];

    // As on the night of 17 December: main moved paths of the folder
    // the head never touched. The head's own paths are its asker's to
    // hold to main's, so one of them meets nothing here either.
    #[test]
    fn a_main_that_moved_what_no_head_is_read_by_meets_nothing_of_a_harness_heads_gate() {
        for (name, file) in [
            ("met-page", "page.md"),
            ("met-file", "harness/c.ts"),
            ("met-config", "harness/vitest.config.ts"),
            ("met-measure", "harness/scripts/measure.ts"),
            ("met-own", "harness/b.ts"),
        ] {
            assert_eq!(
                met_by(name, file, "another\n"),
                Ok(None),
                "a main that moved {file} was read as meeting the harness's gate, so a \
                 head of the harness's is weighed again at moves that reach no head"
            );
        }
    }

    // Each by its own name, and by the one that holds it: a later
    // narrowing mustn't lose one, nor one stand in for another.
    #[test]
    fn a_main_that_moved_what_the_gate_reads_or_refuses_meets_a_harness_head_and_says_how() {
        let more = format!("{LINES}seven\n");
        let read = |file: &str| Met::Read(file.to_owned());
        for (name, file, how) in [
            (
                "met-both",
                "harness/scripts/both-moved-by-rules.txt",
                read("harness/scripts/both-moved-by-rules.txt"),
            ),
            (
                "met-gate",
                "harness/scripts/merge-gate.sh",
                read("harness/scripts/merge-gate.sh"),
            ),
            (
                "met-list",
                "harness/scripts/judged-by-main.txt",
                read("harness/scripts/judged-by-main.txt"),
            ),
            (
                "met-cased",
                "harness/scripts/Gate.SH",
                read("harness/scripts/Gate.SH"),
            ),
            (
                "met-package",
                "harness/package.json",
                read("harness/package.json"),
            ),
            (
                "met-lock",
                "harness/pnpm-lock.yaml",
                read("harness/pnpm-lock.yaml"),
            ),
            ("met-judge", "judge.txt", Met::Judge("judge.txt".to_owned())),
            (
                "met-attributes",
                ".gitattributes",
                Met::Refused(".gitattributes".to_owned()),
            ),
        ] {
            assert_eq!(
                met_by(name, file, &more),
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
            Met::Refused(file()),
            Met::Read(file()),
            Met::Judge(file()),
            Met::Joined,
            Met::Since(file(), "0123456789abcdef".to_owned()),
        ];
        assert_eq!(
            each.each_ref().map(|met| (met.word(), met.said())),
            [
                (
                    "met-refused",
                    "main moved a/b, which the harness's gate refuses beside a head's own \
                     move of it"
                        .to_owned()
                ),
                (
                    "met-read",
                    "main moved a/b, which the harness's gate reads from main for every \
                     head"
                        .to_owned()
                ),
                (
                    "met-judge",
                    "main moved a/b, which its gate judges by".to_owned()
                ),
                (
                    "met-join",
                    "the gate's pass is read at a join, and the main that join was made \
                     with couldn't be read from its file, so what main moved since it \
                     can't be told"
                        .to_owned()
                ),
                (
                    "met-since",
                    "the gate's pass is read at a join of the head with main at \
                     0123456789ab, and main has since moved a/b, which the head moves too"
                        .to_owned()
                ),
            ],
            "a way main's move met the harness's gate isn't said as ruled, or two are \
             kept by one word"
        );
    }

    // The join's main, then the main weighed, then the main that is:
    // main moved a path of the head's before the weighing, and only
    // a page after it.
    #[test]
    fn a_pass_read_at_a_join_is_held_to_what_main_moved_since_the_joins_main() {
        let (repo, joined, head) = gated("met-since");
        let own = OWN.map(str::to_owned);
        let early = lay(&repo, "other.md", "another\n");
        let at = lay(&repo, "w.ts", "main's\n");
        let is = lay(&repo, "page.md", "another\n");
        let folder = repo.join("gate-out");
        fs::create_dir_all(&folder).unwrap();
        let asked = |from: &str, of: &str, (at, is): (&str, &str)| {
            let tree = "0".repeat(40);
            let text = format!("main {from}\nhead {of}\ntree {tree}\n");
            fs::write(folder.join(join::FILE), text).unwrap();
            let moved = crate::touched_in(&repo, at, is).unwrap();
            by_main(
                &repo,
                &head,
                (at, is),
                (&own[..], &moved[..]),
                Some(&folder),
            )
        };
        let said = [
            // Nothing of the head's moved from the join's main on.
            asked(&joined, &head, (&joined, &early)),
            asked(&joined, &head, (&at, &is)),
            // The file names another head, and a main the one
            // weighed doesn't hold.
            asked(&joined, &joined, (&at, &is)),
            asked(&is, &head, (&at, &is)),
        ];
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            said,
            [
                Ok(None),
                Ok(Some(Met::Since("w.ts".to_owned(), joined))),
                Ok(Some(Met::Joined)),
                Ok(Some(Met::Joined)),
            ],
            "a pass read at a join wasn't held to the paths main moved since the join's \
             main, or a join's file that names no main to hold it to stood past a move"
        );
    }

    #[test]
    fn a_join_that_cant_be_read_or_a_move_git_cant_read_stands_past_no_move() {
        let (repo, at, head) = gated("met-join");
        let is = lay(&repo, "page.md", "another\n");
        let (own, moved) = (OWN.map(str::to_owned), ["page.md".to_owned()]);
        let folder = repo.join("gate-out");
        fs::create_dir_all(&folder).unwrap();
        let asked = |gate: &Path, main: &str| {
            by_main(
                &repo,
                &head,
                (&at, main),
                (&own[..], &moved[..]),
                Some(gate),
            )
        };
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
            "a folder with no join's file was read as a join's, a join whose file names \
             no main stood past a move of main, or a main git couldn't read was read \
             as one that met nothing"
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
