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
//! leaves its yes standing. Left alone is what a kept weighing is
//! asked of a later main (`weighed.rs`), with nothing let by: main
//! moved no file that reaches the change, and git merges the two with
//! no conflict. Five moves have the head weighed again whatever they
//! reach:
//!
//! - Of a file of `harness/`, or of anything else the harness's gate
//!   reads of main or that changes the folder git lands, under a head
//!   that moves a file of `harness/` (`ready/harness/met.rs`). Past
//!   any other move the folder lands as it was weighed. Until 17
//!   December such a head was weighed again at every move: 22 of the
//!   30 weighings made again in three days' kept runs were its, and
//!   under none had main moved a path of the folder. A head so met
//!   is told how, and the move is kept as a line of `through.jsonl`
//!   under a word for how, so what still has such a head weighed
//!   again can be counted by its cause.
//! - Of a file of `mycelium/` or `modules/mycelium/`, under a head
//!   that moves a file of `mycelium/`. The crate's gates read both
//!   folders and compile what the two make, so a move of either is
//!   one they haven't met. Past any other move the crate's folder
//!   lands as it was weighed, and its yes stands as any head's does.
//!   Weighed again at every move, a crate's head met asks that
//!   ended with every term passed and no answer, main having moved
//!   under each weighing.
//! - Under a weighing one of whose gates judged nothing of the head
//!   and let it by, its question left to a weighing made again
//!   (`lists.rs`).
//! - Of this program's own files. The ask is then handed to the
//!   program main builds (`handed.rs`), which the weighing made
//!   again does.
//! - To a main that doesn't come after the one weighed, or one git
//!   couldn't read the moves of, which is said.
//!
//! What this gives up: two changes that each fit under a whole-tree
//! figure and land within one weighing redden main. The net judges
//! that main after the merge and says its red to both writers, as it
//! does of two that land between a yes and its merge, which no
//! weighing closed. Each yes that stood so is kept as a line of
//! `through.jsonl`, so a red main can be traced to one. A crate's
//! head gives up one thing more: whether a VM test's pass carries to
//! the merge was asked at the main weighed, and isn't asked of what
//! main moved since.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::{heard_through, named, reached_since};
use crate::ready::built::FOLDER;
use crate::ready::harness;
use crate::ready::plainly;
use crate::state::{State, now, short};

/// The harness's folder: a head of it is weighed again where main
/// moved a file of it, or met its gate another way (`left_alone`).
const GATED: &str = "harness/";

/// The crate's folder and its module's: a head of the first is
/// weighed again where main moved a file of either.
const CRATE: [&str; 2] = ["mycelium/", "modules/mycelium/"];

thread_local! {
    /// Whether a gate of the weighing in hand on this thread judged
    /// nothing of the head and let it by, its question left to a
    /// weighing made again.
    static LEANT: Cell<bool> = const { Cell::new(false) };
    /// Whether the weighing in hand on this thread is its ask's last:
    /// a head it has weighed again is then told to ask again, and
    /// not that nothing is asked of it.
    static LAST: Cell<bool> = const { Cell::new(false) };
}

/// Says a gate of the weighing in hand judged nothing of the head,
/// so no yes of that weighing stands past a move of main.
pub fn leant() {
    LEANT.set(true);
}

/// Whether a gate of the weighing in hand said so.
pub fn leaning() -> bool {
    LEANT.get()
}

/// Says a weighing begins, its ask's `last` where no other follows
/// it: no gate of it has leant on another yet.
pub fn begun(last: bool) {
    LEANT.set(false);
    LAST.set(last);
}

/// Whether one of `files` lies under `folder`.
fn under(files: &[String], folder: &str) -> bool {
    files.iter().any(|file| file.starts_with(folder))
}

/// Whether a head that moves `head` may stand past a main that moved
/// `main`, by their names alone: the head moves a file, main moved
/// none of this program's own, and none of [`CRATE`] under a head of
/// the crate's. A head of the harness's is asked after by more than
/// names, and told what met it (`left_alone`).
fn may_stand(head: &[String], main: &[String]) -> bool {
    let met = under(head, CRATE[0]) && CRATE.iter().any(|folder| under(main, folder));
    !head.is_empty() && !met && !under(main, FOLDER)
}

/// What is told of a head of the harness's that main's move from
/// `at` to `is` met, `how`: said before the line that says the head
/// is weighed again, or, of a weighing that is its ask's `last`,
/// that it is to be asked again.
fn met_line(how: &harness::met::Met, (at, is): (&str, &str), last: bool) -> String {
    let then = if last {
        String::new()
    } else {
        format!(
            "; so the head is weighed again at {}, and nothing is asked of you",
            short(is)
        )
    };
    format!(
        "origin's main moved from {} to {} while this was weighed and met the harness's \
         gate: {}{then}",
        short(at),
        short(is),
        how.said(at)
    )
}

/// How many files a head moves, whether one is the crate's and
/// whether one is the harness's.
type Moves = (usize, bool, bool);

/// What is said of a head that moves `files` files, one `of_crate`
/// where it moves the crate's and one `gated` where it moves the
/// harness's, and isn't weighed again though main, `at` as it was
/// weighed, is now `is`.
fn line((files, of_crate, gated): Moves, at: &str, is: &str) -> String {
    let reached = if files == 1 {
        "the one file the head moves".to_owned()
    } else {
        format!("the {files} files the head moves")
    };
    let nor_crate = if of_crate {
        format!(", nor any file of {} or {}", CRATE[0], CRATE[1])
    } else {
        String::new()
    };
    let nor_gated = if gated {
        format!(", nor any file of {GATED} or that its gate judges by")
    } else {
        String::new()
    };
    let on = short(at);
    let built = match (of_crate, gated) {
        (false, false) => String::new(),
        (true, false) => format!(
            ": its gates were read on {on}, the crate's folder lands as it was weighed there"
        ),
        (false, true) => format!(
            ": its gate was read on {on}, the harness's folder lands as it was weighed there"
        ),
        (true, true) => format!(
            ": its gates were read on {on}, the crate's folder and the harness's land as \
             they were weighed there"
        ),
    };
    format!(
        "origin's main moved from {} to {} while this was weighed, and with it nothing that \
         reaches {reached}{nor_crate}{nor_gated}; git merges the two with no conflict, so \
         the head isn't weighed again{built}, and what the two make together is the net's \
         to judge after the merge",
        short(at),
        short(is),
    )
}

/// A head main left alone, and what main moved.
type Alone = (Moves, String);

/// What a move of main under a weighing did to its head.
enum Left {
    /// It left the head alone.
    Alone(Alone),
    /// It met the harness's gate, so: how, and what main moved.
    Met(harness::met::Met, String),
    /// It reached the head some other way, which the weighing made
    /// again says.
    Reached,
}

/// What main's move from `at` to `is` did to the head at `commit` in
/// the repository at `repo`, whose harness's pass lies in the folder
/// `gate` where one is named.
fn left_alone(
    repo: &Path,
    commit: &str,
    (at, is): (&str, &str),
    gate: Option<&Path>,
) -> Result<Left, String> {
    let base = crate::git_at(repo, &["merge-base", at, commit])?;
    let head = crate::touched_in(repo, &base, commit)?;
    let main = crate::touched_in(repo, at, is)?;
    // The names cost nothing, and git writes the merge's tree to
    // answer the last.
    let alone = !leaning()
        && may_stand(&head, &main)
        && reached_since(repo, commit, is, at)?.files.is_empty()
        && crate::earlier::merged_tree(repo, is, commit).is_some();
    if !alone {
        return Ok(Left::Reached);
    }
    let gated = under(&head, GATED);
    let moves = (head.len(), under(&head, CRATE[0]), gated);
    // Asked last, and only of a head of the harness's: it has git
    // merge the head with both mains.
    let met = if gated {
        harness::met::by_main(repo, commit, (at, is), &main, gate)?
    } else {
        None
    };
    Ok(match met {
        Some(how) => Left::Met(how, named(&main)),
        None => Left::Alone((moves, named(&main))),
    })
}

/// The move of main that one ask's yes, of the head at `commit` in
/// the repository at `repo`, stood past.
pub struct Past<'a> {
    repo: PathBuf,
    commit: &'a str,
    /// The folder the harness's pass lies in, where one is named.
    gate: Option<PathBuf>,
    /// The main weighed at, the main that is, what main moved, and
    /// the word the line kept of it bears: a yes that stood, or how
    /// the move met the harness's gate.
    stood: RefCell<Option<(String, String, String, &'static str)>>,
}

/// The word a line of `through.jsonl` bears for a yes that stood.
const YES: &str = "yes";

impl<'a> Past<'a> {
    /// Of an ask made in the folder it runs in.
    pub fn of(commit: &'a str) -> Self {
        let named = std::env::var_os(harness::FOLDER).filter(|folder| !folder.is_empty());
        Self {
            gate: named.map(PathBuf::from),
            ..Self::of_in(Path::new("."), commit)
        }
    }

    fn of_in(repo: &Path, commit: &'a str) -> Self {
        Self {
            repo: repo.to_path_buf(),
            commit,
            gate: None,
            stood: RefCell::new(None),
        }
    }

    /// What is said where the yes weighed at the main `at` stands
    /// though origin's main is now `is`; nothing where main's move has
    /// the head weighed again, which is told with `tell` where the
    /// move met the harness's gate or couldn't be read.
    pub fn said(&self, at: &str, is: &str, tell: &dyn Fn(&str)) -> Option<String> {
        let keep = |moved: String, on: &'static str| {
            self.stood
                .replace(Some((at.to_owned(), is.to_owned(), moved, on)));
        };
        match left_alone(&self.repo, self.commit, (at, is), self.gate.as_deref()) {
            Ok(Left::Alone((files, moved))) => {
                keep(moved, YES);
                Some(line(files, at, is))
            }
            Ok(Left::Met(how, moved)) => {
                keep(moved, how.word());
                tell(&met_line(&how, (at, is), LAST.get()));
                None
            }
            Ok(Left::Reached) => None,
            Err(why) => {
                tell(&format!(
                    "whether main's move from {} to {} left the head alone couldn't be read, \
                     so the head is weighed again: {}",
                    short(at),
                    short(is),
                    plainly(&why)
                ));
                None
            }
        }
    }

    /// `answer`, what the ask came to: a yes that stood past a move
    /// of main is kept as a line of `through.jsonl`, and so is a move
    /// that met the harness's gate, whatever the answer, under the
    /// word of how it did.
    pub fn kept(self, answer: ExitCode) -> ExitCode {
        self.kept_in(&State::from_env().root, answer)
    }

    fn kept_in(self, root: &Path, answer: ExitCode) -> ExitCode {
        let stood = self.stood.into_inner();
        let kept = stood.filter(|(.., on)| *on != YES || answer == ExitCode::SUCCESS);
        if let Some((at, is, moved, on)) = kept {
            heard_through(root, (self.commit, &is), (&at, on), &moved, now());
        }
        answer
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::super::tests::put;
    use super::*;
    use crate::tests::{git_in, scratch};

    /// What a file both a main and a head move reads at their base.
    const BOTH: &str = "1\n2\n3\n4\n5\n6\n7\n8\n";

    /// A repository whose main held `both`, gained each of `earlier`,
    /// where it was weighed, and then each of `on_main`, and a head
    /// cut before all of them that gained each of `on_head`: the
    /// repository, the main weighed at, main as it is and the head.
    /// Main writes a line above what a file held and the head one
    /// below, so `both` moved by the two merges with no conflict.
    fn moved(
        name: &str,
        earlier: &[&str],
        on_main: &[&str],
        on_head: &[&str],
    ) -> (PathBuf, String, String, String) {
        let repo = scratch(name);
        let base = put(&repo, "both", BOTH);
        git_in(&repo, &["branch", "topic"]);
        let lay = |files: &[&str], words: &str| {
            let stood = git_in(&repo, &["rev-parse", "HEAD"]);
            files.iter().fold(stood, |_, file| put(&repo, file, words))
        };
        let mains = format!("main's\n{BOTH}");
        let (at, is) = (lay(earlier, &mains), lay(on_main, &mains));
        git_in(&repo, &["checkout", "-q", "topic"]);
        let head = lay(on_head, &format!("{BOTH}the head's\n"));
        assert_ne!(base, is, "the case's main never moved");
        (repo, at, is, head)
    }

    /// What [`Past::said`] answers of the head and the mains of
    /// [`moved`], the mains' names read as AT and IS, and what it
    /// told.
    fn told(name: &str, on_main: &[&str], on_head: &[&str]) -> (Option<String>, Vec<String>) {
        let (repo, at, is, head) = moved(name, &[], on_main, on_head);
        let told = RefCell::new(Vec::new());
        let said = Past::of_in(&repo, &head).said(&at, &is, &|line| {
            told.borrow_mut().push(line.to_owned());
        });
        let _ = fs::remove_dir_all(&repo);
        let plain = |line: String| line.replace(short(&at), "AT").replace(short(&is), "IS");
        (said.map(plain), told.into_inner())
    }

    fn names(files: &[&str]) -> Vec<String> {
        files.iter().map(|file| (*file).to_owned()).collect()
    }

    // As on 13 December: main moved in files the head never touched.
    #[test]
    fn a_main_that_moved_other_files_under_a_weighing_leaves_the_yes_standing_and_says_so() {
        let two = told(
            "apart-two",
            &["mycelium/a.rs"],
            &["docs/b.md", "modules/c.nix"],
        );
        assert_eq!(
            two,
            (
                Some(
                    "origin's main moved from AT to IS while this was weighed, and with it \
                     nothing that reaches the 2 files the head moves; git merges the two \
                     with no conflict, so the head isn't weighed again, and what the two \
                     make together is the net's to judge after the merge"
                        .to_owned()
                ),
                vec![]
            ),
            "a main that moved another file than the head's two had the head weighed again, \
             or the line doesn't say both mains, the head's files and what is left to the net"
        );
    }

    // Council 000300, F5 and F10: a head cut at the main weighed
    // reads the same whichever base its files are counted from.
    #[test]
    fn a_heads_files_are_counted_from_where_it_left_main_and_not_from_the_main_weighed() {
        let (repo, at, is, head) = moved("apart-base", &["x"], &["y"], &["docs/z.md"]);
        let said = Past::of_in(&repo, &head).said(&at, &is, &|_| {});
        let _ = fs::remove_dir_all(&repo);
        assert!(
            said.as_ref()
                .is_some_and(|line| line.contains("reaches the one file the head moves;")),
            "a head of one file, cut before the main it was weighed at, was weighed again \
             or had what main moved before that counted as its own: {said:?}"
        );
    }

    #[test]
    fn a_main_that_moved_what_may_meet_the_head_or_judges_it_has_the_head_weighed_again() {
        for (name, on_main, on_head, why) in [
            // The two merge with no conflict, as the base's lines lie.
            (
                "apart-same",
                &["both"][..],
                &["both", "c"][..],
                "a file of the head's",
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
            // Council 000300, F1 and F2: each folder's gate reads main.
            (
                "apart-crate",
                &["mycelium/src/a.rs"][..],
                &["mycelium/src/b.rs", "c"][..],
                "a file of the crate's under a head of the crate's",
            ),
            (
                "apart-module",
                &["modules/mycelium/a.nix"][..],
                &["mycelium/src/b.rs"][..],
                "a file of the crate's module under a head of the crate's",
            ),
            // F4, F8, F16 and F23: the ask goes to main's program.
            (
                "apart-program",
                &["tools/merge-net/must-run.txt"][..],
                &["docs/b.md"][..],
                "a file this program is built from",
            ),
        ] {
            assert_eq!(
                told(name, on_main, on_head),
                (None, vec![]),
                "a yes was left standing though main moved {why}, or a move that was read \
                 was told as unread"
            );
        }
    }

    // Main moved beside a crate's head, not under it.
    #[test]
    fn a_crates_head_stands_past_a_main_that_moved_neither_its_folder_nor_its_modules() {
        assert_eq!(
            told("apart-crate-stands", &["docs/b.md"], &["mycelium/src/b.rs"]),
            (
                Some(
                    "origin's main moved from AT to IS while this was weighed, and with it \
                     nothing that reaches the one file the head moves, nor any file of \
                     mycelium/ or modules/mycelium/; git merges the two with no conflict, \
                     so the head isn't weighed again: its gates were read on AT, the \
                     crate's folder lands as it was weighed there, and what the two make \
                     together is the net's to judge after the merge"
                        .to_owned()
                ),
                vec![]
            ),
            "a crate's head was weighed again though main moved a page alone, or the line \
             doesn't say which main its gates were read on"
        );
    }

    // As on 17 December: a head of one test file of the harness's,
    // under a main that moved the crate, a module and a page.
    #[test]
    fn a_harness_head_stands_past_a_main_that_moved_nothing_its_gate_reads() {
        assert_eq!(
            told("apart-harness-stands", &["docs/b.md"], &["harness/b.ts"]),
            (
                Some(
                    "origin's main moved from AT to IS while this was weighed, and with it \
                     nothing that reaches the one file the head moves, nor any file of \
                     harness/ or that its gate judges by; git merges the two with no \
                     conflict, so the head isn't weighed again: its gate was read on AT, \
                     the harness's folder lands as it was weighed there, and what the two \
                     make together is the net's to judge after the merge"
                        .to_owned()
                ),
                vec![]
            ),
            "a harness head was weighed again though main moved a page alone, or the line \
             doesn't say which main its gate was read on"
        );
    }

    /// What [`Past::said`] answers and tells of `past`, of [`moved`]'s
    /// mains, their names read as AT and IS.
    fn heard(past: &Past<'_>, at: &str, is: &str) -> (Option<String>, Vec<String>) {
        let plain = |line: &str| line.replace(short(at), "AT").replace(short(is), "IS");
        let told = RefCell::new(Vec::new());
        let said = past.said(at, is, &|line| told.borrow_mut().push(plain(line)));
        (said.map(|line| plain(&line)), told.into_inner())
    }

    /// How a head is told its gate's pass is read at a join.
    const JOINED: &str = "the gate's pass is read at a join of the head with an earlier \
                          main, and what git makes of that join and main is asked only in \
                          a weighing";

    /// What a harness head is told where main's move met its gate,
    /// `how`, in a weighing that isn't its ask's last.
    fn met_as(how: &str) -> Vec<String> {
        vec![format!(
            "origin's main moved from AT to IS while this was weighed and met the harness's \
             gate: {how}; so the head is weighed again at IS, and nothing is asked of you"
        )]
    }

    // Each by its own name: a file of the folder, the list the merged
    // run's rules are given, the gate's own script, and the
    // attributes above the folder, which no name of it tells.
    #[test]
    fn a_harness_head_main_met_is_weighed_again_and_told_how() {
        let folder =
            "main's harness/ is no longer the tree it was at AT, where the head was weighed";
        for (name, on_main, how) in [
            ("apart-harness", "harness/c.ts", folder),
            (
                "apart-harness-list",
                "harness/scripts/both-moved-by-rules.txt",
                folder,
            ),
            (
                "apart-harness-gate",
                "harness/scripts/merge-gate.sh",
                folder,
            ),
            (
                "apart-harness-met",
                ".gitattributes",
                "main moved .gitattributes, which the harness's gate refuses beside a head's \
                 own move of it",
            ),
        ] {
            let (repo, at, is, head) = moved(name, &[], &[on_main], &["harness/b.ts"]);
            let got = heard(&Past::of_in(&repo, &head), &at, &is);
            let _ = fs::remove_dir_all(&repo);
            assert_eq!(
                got,
                (None, met_as(how)),
                "a harness head's yes stood though main moved {on_main}, or the head \
                 wasn't told how that met its gate"
            );
        }
    }

    #[test]
    fn a_pass_read_at_a_join_is_weighed_again_told_so_and_kept_by_its_word() {
        let (repo, at, is, head) = moved("apart-join", &[], &["docs/b.md"], &["harness/b.ts"]);
        let folder = repo.join("gate-out");
        fs::create_dir_all(&folder).unwrap();
        let mut past = Past::of_in(&repo, &head);
        past.gate = Some(folder.clone());
        let bare = heard(&past, &at, &is).0.is_some();
        fs::write(folder.join("join.txt"), "").unwrap();
        let joined = heard(&past, &at, &is);
        // The ask's last weighing is told to ask again by the line
        // after this one, so this one says no more than how.
        begun(true);
        let ending = heard(&past, &at, &is).1;
        begun(false);
        let state = repo.join("state");
        let answer = past.kept_in(&state, ExitCode::FAILURE);
        let line = fs::read_to_string(state.join("through.jsonl")).unwrap_or_default();
        let line = serde_json::from_str::<serde_json::Value>(&line).unwrap_or_default();
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            (bare, joined),
            (true, (None, met_as(JOINED))),
            "a harness head whose folder holds no join's file was weighed again, or one \
             whose pass is read at a join stood or wasn't told so"
        );
        assert_eq!(
            ending,
            [format!(
                "origin's main moved from AT to IS while this was weighed and met the \
                 harness's gate: {JOINED}"
            )],
            "an ask's last weighing told a head it is weighed again and nothing is \
             asked of it, though the next line tells it to ask again"
        );
        assert_eq!(
            (answer, &line["on"], &line["main"], &line["weighed_at"]),
            (
                ExitCode::FAILURE,
                &json!("met-join"),
                &json!(is),
                &json!(at)
            ),
            "a move that met the harness's gate isn't kept under the word of how it \
             did, with both mains, whatever the answer: {line}"
        );
    }

    #[test]
    fn a_head_of_the_crates_and_the_harnesss_that_stands_says_both_folders_land_as_weighed() {
        let head = ["mycelium/src/b.rs", "harness/b.ts"];
        assert_eq!(
            told("apart-both-stand", &["docs/b.md"], &head),
            (
                Some(
                    "origin's main moved from AT to IS while this was weighed, and with it \
                     nothing that reaches the 2 files the head moves, nor any file of \
                     mycelium/ or modules/mycelium/, nor any file of harness/ or that its \
                     gate judges by; git merges the two with no conflict, so the head \
                     isn't weighed again: its gates were read on AT, the crate's folder \
                     and the harness's land as they were weighed there, and what the two \
                     make together is the net's to judge after the merge"
                        .to_owned()
                ),
                vec![]
            ),
            "a head of both folders was weighed again though main moved a page alone, \
             or the line doesn't name both folders"
        );
    }

    #[test]
    fn a_weighing_one_of_whose_gates_leant_on_another_stands_past_no_move() {
        let (repo, at, is, head) =
            moved("apart-leant", &[], &["docs/b.md"], &["mycelium/src/b.rs"]);
        let past = Past::of_in(&repo, &head);
        leant();
        let leaning = past.said(&at, &is, &|_| {});
        begun(false);
        let begun_again = past.said(&at, &is, &|_| {});
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            (leaning, begun_again.is_some()),
            (None, true),
            "a yes stood though a gate of its weighing judged nothing, or a weighing \
             begun after one that leant was held to that one's word"
        );
    }

    // Council 000300, F6, F12, F19 and F27: the arm that fails closed.
    #[test]
    fn a_move_git_cant_read_or_to_a_main_not_after_the_one_weighed_is_told_and_weighed_again() {
        let (repo, at, is, head) = moved("apart-back", &[], &["docs/b.md"], &["c"]);
        let told = RefCell::new(Vec::new());
        let tell = |line: &str| told.borrow_mut().push(line.replace(short(&at), "AT"));
        let past = Past::of_in(&repo, &head);
        // Main as it was weighed, read after the main that is.
        let back = past.said(&is, &at, &tell);
        let unread = past.said(&at, "no-commit", &tell);
        let kept = past.kept_in(&repo.join("state"), ExitCode::SUCCESS);
        let through = repo.join("state/through.jsonl").exists();
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            (back, unread, kept, through),
            (None, None, ExitCode::SUCCESS, false),
            "a yes stood past a main that went back or a move git couldn't read, or one \
             that stood past nothing was kept as though it had"
        );
        let told = told.into_inner();
        assert!(
            told.len() == 2
                && told
                    .iter()
                    .all(|line| line.contains("so the head is weighed again: "))
                && told[0].contains("doesn't come after")
                && told[1].starts_with("whether main's move from AT to no-commit left"),
            "each move that couldn't be read isn't told once, with its mains and why: {told:?}"
        );
    }

    // Council 000300, F15, F18 and F24: a red main is traced to it.
    #[test]
    fn a_yes_that_stood_past_a_move_is_kept_as_a_line_and_a_no_is_not() {
        let (repo, at, is, head) = moved("apart-kept", &[], &["docs/b.md", "e"], &["c"]);
        let kept = |answer: ExitCode| {
            let state = repo.join(format!("state-{answer:?}"));
            let past = Past::of_in(&repo, &head);
            let said = past.said(&at, &is, &|_| {}).is_some();
            let answer = past.kept_in(&state, answer);
            let line = fs::read_to_string(state.join("through.jsonl")).unwrap_or_default();
            (
                said,
                answer,
                serde_json::from_str::<serde_json::Value>(&line).ok(),
            )
        };
        let (yes, no) = (kept(ExitCode::SUCCESS), kept(ExitCode::FAILURE));
        let _ = fs::remove_dir_all(&repo);
        assert_eq!(
            no,
            (true, ExitCode::FAILURE, None),
            "a no said after main's move left the head alone was kept as a yes that stood"
        );
        let line = yes.2.unwrap_or_default();
        assert_eq!(
            (
                yes.0,
                yes.1,
                &line["head"],
                &line["main"],
                &line["weighed_at"]
            ),
            (
                true,
                ExitCode::SUCCESS,
                &json!(head),
                &json!(is),
                &json!(at)
            ),
            "a yes that stood past a move isn't kept with its head and both mains: {line}"
        );
        assert_eq!(
            (&line["on"], &line["moved"]),
            (&json!("yes"), &json!("docs/b.md, e")),
            "the line doesn't say it was a yes that stood, or what main moved: {line}"
        );
    }

    #[test]
    fn a_head_may_stand_by_its_names_where_no_gate_of_its_folder_or_this_program_moved() {
        let stands = |head: &[&str], main: &[&str]| may_stand(&names(head), &names(main));
        assert_eq!(
            [
                stands(&["a", "docs/b"], &["mycelium/c", "harness/d"]),
                stands(&["a", "mycelium/b"], &["c", "modules/mycelia/d"]),
                stands(&["a", "mycelium/b"], &["mycelium/c"]),
                stands(&["mycelium/b"], &["modules/mycelium/c.nix"]),
                // What met a head of the harness's is asked of git.
                stands(&["harness/a"], &["harness/scripts/merge-gate.sh"]),
                stands(&["harness/a"], &["c", "mycelium/d"]),
                stands(&["a"], &["c", "tools/merge-net/src/main.rs"]),
                stands(&[], &["b"]),
                // A folder named alike is no file under the gated one.
                stands(
                    &["mycelium-site/a", "tools/merge-net/b"],
                    &["tools/merge-nets/c"]
                ),
            ],
            [true, true, false, false, true, true, false, false, true],
            "a head under a main that left this program and, for a crate's head, the \
             crate's folders alone, isn't read as one that may stand by its names, or a \
             crate's head main moved the crate under, a head of no file, or one under a \
             main that moved this program, is"
        );
    }
}
