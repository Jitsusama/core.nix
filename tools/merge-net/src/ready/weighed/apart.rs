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
//! leaves its yes standing, said for the main that was weighed. Left
//! alone is by paths: main moved no path the head moves but a page,
//! one it took away or renamed counted as moved, no file either
//! moved names a path the other took away, and git merges the two
//! with no conflict (`apart/names.rs`).
//!
//! Until 17 December it was by reach, as a kept weighing is asked of
//! a later main (`weighed.rs`), and a crate's head was weighed again
//! at every move of the crate's folder or its module's. That night
//! main moved 70 times in an hour while a weighing took minutes, and
//! asks ended with every term passed and no answer, main having
//! moved under each weighing: #13662, a head of the crate's, was
//! weighed whole and green seven times in seventy minutes.
//!
//! Seven moves have the head weighed again whatever paths they are:
//!
//! - Of `flake.nix` or `flake.lock` at the top, or a list of modules
//!   the flake reads from beside it, under any head: each check's
//!   derivation is read from the first two, so one can change every
//!   build, and a list was lines of `flake.nix` until 17 December.
//! - Of a `Cargo.toml` or `Cargo.lock` in a folder above a file the
//!   head moves: that file's crate is built from it.
//! - Of a `Cargo.lock` under `mycelium/` or a file the crate's gate
//!   is made of, under a head that moves a file of `mycelium/`.
//! - Of what the harness is installed from, or its gate reads from
//!   main for every head, refuses or judges by, under a head that
//!   moves a file of `harness/`; and any move where main's list of
//!   those judges can't say (`ready/harness/met.rs`). A head so met
//!   is told how, and the
//!   move is kept as a line of `through.jsonl` under a word for how,
//!   so what still has such a head weighed again can be counted by
//!   its cause.
//! - Under a weighing one of whose gates judged nothing of the head
//!   and let it by, its question left to a weighing made again
//!   (`lists.rs`). The head is told which gate, so this stop can be
//!   counted too.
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
//! `through.jsonl`, so a red main can be traced to one, a harness
//! head's under a word of its own: its suite's red on main after a
//! merge is laid beside those. A crate's head gives up two things
//! more. Two changes of the crate that each
//! pass at the main weighed and don't compile together both land,
//! and what pays for that is the whole run made of main once a
//! writer's change has landed, clippy in it, which says the red to
//! both. And whether a VM test's pass carries to the merge was asked
//! at the main weighed, and isn't asked of what main moved since.

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::{heard_through, named};
use crate::ready::harness;
use crate::ready::plainly;
use crate::state::{State, now, short};

mod names;

use names::{CRATE, GATED, may_stand, names_a_path_gone, pages_of_both, under};

thread_local! {
    /// The gate of the weighing in hand on this thread that judged
    /// nothing of the head and let it by, its question left to a
    /// weighing made again, where one did.
    static LEANT: Cell<Option<&'static str>> = const { Cell::new(None) };
    /// Whether the weighing in hand on this thread is its ask's last:
    /// a head it has weighed again is then told to ask again, and
    /// not that it is weighed again.
    static LAST: Cell<bool> = const { Cell::new(false) };
}

/// Says a gate of the weighing in hand judged nothing of the head,
/// so no yes of that weighing stands past a move of main: `of` is
/// what it judged nothing of, as the head is told it.
pub fn leant(of: &'static str) {
    LEANT.set(Some(of));
}

/// Whether a gate of the weighing in hand said so.
pub fn leaning() -> bool {
    LEANT.get().is_some()
}

/// Says a weighing begins, its ask's `last` where no other follows
/// it: no gate of it has leant on another yet.
pub fn begun(last: bool) {
    LEANT.set(None);
    LAST.set(last);
}

/// What is told of a head weighed again past main's move from `at`
/// to `is` because the gate for `of` judged nothing in its weighing,
/// said as [`met_line`] is, so the weighings this stop costs can be
/// counted.
fn leant_line(of: &str, (at, is): (&str, &str), last: bool) -> String {
    let then = if last {
        String::new()
    } else {
        format!(
            "; so the head is weighed again at {}, that gate with it",
            short(is)
        )
    };
    format!(
        "origin's main moved from {} to {} while this was weighed, and in that weighing \
         the gate for {of} judged nothing{then}",
        short(at),
        short(is)
    )
}

/// What is told of a head of the harness's that main's move from
/// `at` to `is` met, `how`: said before the line that says the head
/// is weighed again, or, of a weighing that is its ask's `last`,
/// that it is to be asked again. It promises nothing of what that
/// weighing asks: one made past a main that moved the harness's
/// folder refuses the gate's pass, and the writer gates again.
fn met_line(how: &harness::met::Met, (at, is): (&str, &str), last: bool) -> String {
    let then = if last {
        String::new()
    } else {
        format!(
            "; so the head is weighed again at {}, and that weighing says what is asked of you",
            short(is)
        )
    };
    format!(
        "origin's main moved from {} to {} while this was weighed and met the harness's \
         gate: {}{then}",
        short(at),
        short(is),
        how.said()
    )
}

/// How many files a head moves, whether one is the crate's and
/// whether one is the harness's, and the pages of its own that
/// main moved too.
type Moves = (usize, bool, bool, Vec<String>);

/// What is said of a head that moves `files` files, one `of_crate`
/// where it moves the crate's and one `gated` where it moves the
/// harness's, and isn't weighed again though main, `at` as it was
/// weighed, is now `is` and moved `pages` of the head's too: what
/// main did move of the head's, what it didn't, and which main the
/// yes is said for.
fn line((files, of_crate, gated, pages): &Moves, at: &str, is: &str) -> String {
    let (own, them) = if *files == 1 {
        ("the one file the head moves".to_owned(), "it")
    } else {
        (format!("the {files} files the head moves"), "one of them")
    };
    let above = "a Cargo.toml or Cargo.lock in a folder above";
    let named: Vec<String> = pages.iter().map(|page| plainly(page)).collect();
    let only = |pages: &str| {
        format!(
            ". Of {own} it moved only the {pages}, and it moved none of these: {above} one \
             of the head's files"
        )
    };
    let (moved, among, joined) = match named.as_slice() {
        [] => (
            format!(", and moved none of these: {own}, {above} {them}"),
            "",
            "",
        ),
        [page] => (
            only(&format!("page {page}")),
            ", that page among them",
            ", the joined page in it,",
        ),
        [first @ .., last] => (
            only(&format!("pages {} and {last}", first.join(", "))),
            ", those pages among them",
            ", the joined pages in it,",
        ),
    };
    let lock = if *of_crate {
        ", a Cargo.lock under mycelium/, a file the crate's gate is made of"
    } else {
        ""
    };
    let read = if *gated {
        ", a file the harness is installed from, or one its gate reads from main for every \
         head, judges by or refuses"
    } else {
        ""
    };
    let on = short(at);
    format!(
        "origin's main moved from {on} to {} while this was weighed{moved}, flake.nix, \
         a list of modules the flake reads, \
         flake.lock, a file of merge-net's own{lock}{read}. No file either moved names a \
         path the other took away, and git merges the two with no conflict{among}, so the \
         yes stands, said for {on}, the main that was weighed; what the two make \
         together{joined} is the net's to judge after the merge",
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
    /// It moved under a weighing that judged nothing of this, as
    /// the head is told it.
    Leant(&'static str),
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
    let gated = under(&head, GATED);
    // The names cost nothing. A head of the harness's is asked on
    // past them, so it is told what met its gate, and the move is
    // counted, whatever else has it weighed again.
    let stopped = leaning() || !may_stand(&head, &main);
    let stop = || LEANT.get().map_or(Left::Reached, Left::Leant);
    if stopped && !gated {
        return Ok(stop());
    }
    // The names of a main that doesn't come after the one weighed
    // are no move of main's, and it is said here.
    crate::git_at(repo, &["merge-base", "--is-ancestor", at, is])
        .map_err(|_| format!("{} doesn't come after {}", short(is), short(at)))?;
    // Git writes the merge's tree to answer this. Two it can't merge
    // land no folder, and the weighing made again says so.
    if crate::earlier::merged_tree(repo, is, commit).is_none() {
        return Ok(Left::Reached);
    }
    // Read after the names that cost nothing: it reads the files
    // each side moved, and only where the other took a path away.
    let sides = (&head[..], &main[..]);
    let gone = names_a_path_gone(repo, (base.as_str(), commit), (at, is), sides)?;
    // Asked last, and only of a head of the harness's: it reads
    // main's list of judges, and a join's file where one is named.
    let met = if gated {
        harness::met::by_main(repo, commit, (at, is), &main, gate)?
    } else {
        None
    };
    Ok(match met {
        Some(how) => Left::Met(how, named(&main)),
        None if stopped || gone => stop(),
        None => {
            let pages = pages_of_both(&head, &main);
            let moves = (head.len(), under(&head, CRATE), gated, pages);
            Left::Alone((moves, named(&main)))
        }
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
    /// the word the line kept of it bears: a yes that stood, a
    /// harness head's apart, or how the move met the harness's gate.
    stood: RefCell<Option<(String, String, String, &'static str)>>,
}

/// The word a line of `through.jsonl` bears for a yes that stood.
pub(super) const YES: &str = "yes";

/// The word it bears for one of a head of the harness's: its
/// suite's red on main after a merge is laid beside these.
const YES_GATED: &str = "yes-harness";

impl<'a> Past<'a> {
    /// Of an ask made in the folder it runs in, by its environment.
    pub fn of(commit: &'a str) -> Self {
        Self::of_with(commit, &|word| std::env::var_os(word))
    }

    /// [`Past::of`], its environment read by `named`: the harness's
    /// pass lies in the folder that gate's own word names, and a word
    /// that is empty names none.
    fn of_with(commit: &'a str, named: &dyn Fn(&str) -> Option<OsString>) -> Self {
        let gate = named(harness::FOLDER).filter(|folder| !folder.is_empty());
        Self {
            gate: gate.map(PathBuf::from),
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
                keep(moved, if files.2 { YES_GATED } else { YES });
                Some(line(&files, at, is))
            }
            Ok(Left::Met(how, moved)) => {
                keep(moved, how.word());
                tell(&met_line(&how, (at, is), LAST.get()));
                None
            }
            Ok(Left::Leant(of)) => {
                tell(&leant_line(of, (at, is), LAST.get()));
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
        let kept = stood.filter(|(.., on)| !on.starts_with(YES) || answer == ExitCode::SUCCESS);
        if let Some((at, is, moved, on)) = kept {
            heard_through(root, (self.commit, &is), (&at, on), &moved, now());
        }
        answer
    }
}

#[cfg(test)]
mod paths;

#[cfg(test)]
mod told;

#[cfg(test)]
mod tests {
    use std::fs;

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
    /// Main keeps a list of judges that names itself alone, so a
    /// head of the harness's is met by no list that can't say.
    pub(super) fn moved(
        name: &str,
        earlier: &[&str],
        on_main: &[&str],
        on_head: &[&str],
    ) -> (PathBuf, String, String, String) {
        let repo = scratch(name);
        let list = "harness/scripts/judged-by-main.txt";
        put(&repo, list, "harness/scripts/*.txt\n");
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
    pub(super) fn told(
        name: &str,
        on_main: &[&str],
        on_head: &[&str],
    ) -> (Option<String>, Vec<String>) {
        let (repo, at, is, head) = moved(name, &[], on_main, on_head);
        let told = RefCell::new(Vec::new());
        let said = Past::of_in(&repo, &head).said(&at, &is, &|line| {
            told.borrow_mut().push(line.to_owned());
        });
        let _ = fs::remove_dir_all(&repo);
        let plain = |line: String| line.replace(short(&at), "AT").replace(short(&is), "IS");
        (said.map(plain), told.into_inner())
    }

    /// What is heard of a yes that stands past a move of main that
    /// moved no file of the head's, with nothing told: `own` is the
    /// head's files as it names them, `them` how it names one, and
    /// `more` what else main didn't move.
    fn stands(own: &str, them: &str, more: &str) -> (Option<String>, Vec<String>) {
        let said = format!(
            "origin's main moved from AT to IS while this was weighed, and moved none of \
             these: {own}, a Cargo.toml or Cargo.lock in a folder above {them}, flake.nix, \
             a list of modules the flake reads, \
             flake.lock, a file of merge-net's own{more}. No file either moved names a \
             path the other took away, and git merges the two with no conflict, so the \
             yes stands, said for AT, the main that was weighed; what the two make \
             together is the net's to judge after the merge"
        );
        (Some(said), vec![])
    }

    /// How a yes that stands names a head's one file, and its two.
    const ONE: (&str, &str) = ("the one file the head moves", "it");
    const TWO: (&str, &str) = ("the 2 files the head moves", "one of them");

    // As on 13 December: main moved in files the head never touched,
    // a lock no head of the crate's is under among them.
    #[test]
    fn a_main_that_moved_other_files_under_a_weighing_leaves_the_yes_standing_and_says_so() {
        let two = told(
            "apart-two",
            &["mycelium/a.rs", "mycelium/Cargo.lock"],
            &["docs/b.md", "modules/c.nix"],
        );
        assert_eq!(
            two,
            stands(TWO.0, TWO.1, ""),
            "a main that moved another file than the head's two had the head weighed again, \
             or the line doesn't say both mains, the head's files and which main the yes \
             is said for"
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
                .is_some_and(|line| line.contains("these: the one file the head moves, ")),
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
            // What the crate is built from, and what every check is.
            (
                "apart-lock",
                &["mycelium/Cargo.lock"][..],
                &["mycelium/src/b.rs", "c"][..],
                "the crate's lock under a head of the crate's",
            ),
            (
                "apart-top-lock",
                &["Cargo.lock"][..],
                &["mycelium/src/b.rs"][..],
                "the top's lock under a head of the crate's",
            ),
            (
                "apart-manifest",
                &["mycelium/Cargo.toml"][..],
                &["mycelium/src/b.rs"][..],
                "the crate's Cargo.toml under a head of the crate's",
            ),
            // Council 000050, F1, F14 and F23: any crate's, not one's.
            (
                "apart-any-lock",
                &["modules/net/Cargo.lock"][..],
                &["modules/net/src/x.rs"][..],
                "the lock of the crate a file of the head's is in",
            ),
            (
                "apart-gate",
                &["mycelium/nix/counts.sh"][..],
                &["mycelium/src/b.rs"][..],
                "a script the crate's gate is made of under a head of the crate's",
            ),
            (
                "apart-flake",
                &["flake.nix"][..],
                &["docs/b.md"][..],
                "the flake's own file",
            ),
            (
                "apart-flake-lock",
                &["flake.lock"][..],
                &["docs/b.md"][..],
                "the flake's lock",
            ),
            (
                "apart-list",
                &["home-modules.nix"][..],
                &["docs/b.md"][..],
                "a list of modules the flake reads",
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

    /// What a yes that stands says main didn't move under a head of
    /// the crate's, and under one of the harness's.
    const LOCK: &str = ", a Cargo.lock under mycelium/, a file the crate's gate is made of";
    const READ: &str = ", a file the harness is installed from, or one its gate reads from main \
                        for every head, judges by or refuses";

    // As on the night of 17 December: main moved other files of the
    // crate's folder and its module's under a crate's head, and a
    // lock of another crate's.
    #[test]
    fn a_crates_head_stands_past_a_main_that_moved_other_files_of_the_crates() {
        let on_main = [
            "mycelium/src/a.rs",
            "modules/mycelium/a.nix",
            "tools/a/Cargo.lock",
        ];
        assert_eq!(
            told("apart-crate-stands", &on_main, &["mycelium/src/b.rs"]),
            stands(ONE.0, ONE.1, LOCK),
            "a crate's head was weighed again though main moved no path it moves and no \
             lock the crate is built from, or the line doesn't name that lock"
        );
    }

    // The same night: main moved paths of the harness's folder that
    // the head never touched, and that its gate reads of no head.
    #[test]
    fn a_harness_head_stands_past_a_main_that_moved_other_files_of_the_harnesss() {
        let on_main = ["docs/b.md", "harness/c.ts", "harness/scripts/measure.ts"];
        assert_eq!(
            told("apart-harness-stands", &on_main, &["harness/b.ts"]),
            stands(ONE.0, ONE.1, READ),
            "a harness head was weighed again though main moved no path it moves and \
             nothing its gate reads from main for every head, or the line doesn't say so"
        );
    }

    /// What [`Past::said`] answers and tells of `past`, of [`moved`]'s
    /// mains, their names read as AT and IS.
    pub(super) fn heard(past: &Past<'_>, at: &str, is: &str) -> (Option<String>, Vec<String>) {
        let plain = |line: &str| line.replace(short(at), "AT").replace(short(is), "IS");
        let told = RefCell::new(Vec::new());
        let said = past.said(at, is, &|line| told.borrow_mut().push(plain(line)));
        (said.map(|line| plain(&line)), told.into_inner())
    }

    /// How a head is told its gate's pass is read at a join.
    pub(super) const JOINED: &str = "the gate's pass is read at a join, and the main that \
                                     join was made with couldn't be read from its file, so \
                                     what main moved since it can't be told";

    /// What a harness head is told where main's move met its gate,
    /// `how`, in a weighing that isn't its ask's last.
    pub(super) fn met_as(how: &str) -> Vec<String> {
        vec![format!(
            "origin's main moved from AT to IS while this was weighed and met the harness's \
             gate: {how}; so the head is weighed again at IS, and that weighing says what \
             is asked of you"
        )]
    }

    /// How a head is told main moved `file`, which its gate reads
    /// from main whatever head it reads.
    pub(super) fn read_as(file: &str) -> String {
        format!("main moved {file}, which the harness's gate reads from main for every head")
    }

    // Each by its own name: the list the merged run's rules are
    // given, the gate's own script, what the package's programs are
    // installed from, and the attributes above the folder.
    #[test]
    fn a_harness_head_main_met_is_weighed_again_and_told_how() {
        for (name, on_main, how) in [
            (
                "apart-harness-list",
                "harness/scripts/both-moved-by-rules.txt",
                read_as("harness/scripts/both-moved-by-rules.txt"),
            ),
            (
                "apart-harness-gate",
                "harness/scripts/merge-gate.sh",
                read_as("harness/scripts/merge-gate.sh"),
            ),
            (
                "apart-harness-lock",
                "harness/pnpm-lock.yaml",
                "main moved harness/pnpm-lock.yaml, which the harness is installed from".to_owned(),
            ),
            (
                "apart-harness-met",
                ".gitattributes",
                "main moved .gitattributes, which the harness's gate refuses beside a head's \
                 own move of it"
                    .to_owned(),
            ),
        ] {
            let (repo, at, is, head) = moved(name, &[], &[on_main], &["harness/b.ts"]);
            let got = heard(&Past::of_in(&repo, &head), &at, &is);
            let _ = fs::remove_dir_all(&repo);
            assert_eq!(
                got,
                (None, met_as(&how)),
                "a harness head's yes stood though main moved {on_main}, or the head \
                 wasn't told how that met its gate"
            );
        }
    }

    #[test]
    fn a_head_of_the_crates_and_the_harnesss_that_stands_names_what_main_left_of_both() {
        let head = ["mycelium/src/b.rs", "harness/b.ts"];
        assert_eq!(
            told("apart-both-stand", &["docs/b.md"], &head),
            stands(TWO.0, TWO.1, &format!("{LOCK}{READ}")),
            "a head of both folders was weighed again though main moved a page alone, \
             or the line doesn't name what main left of both"
        );
    }

    #[test]
    fn a_weighing_one_of_whose_gates_leant_on_another_stands_past_no_move_and_says_which() {
        let (repo, at, is, head) =
            moved("apart-leant", &[], &["docs/b.md"], &["mycelium/src/b.rs"]);
        let past = Past::of_in(&repo, &head);
        leant("the counts");
        let leaning = heard(&past, &at, &is);
        begun(true);
        leant("the counts");
        let ending = heard(&past, &at, &is).1;
        begun(false);
        let begun_again = past.said(&at, &is, &|_| {});
        let _ = fs::remove_dir_all(&repo);
        let judged = "origin's main moved from AT to IS while this was weighed, and in \
                      that weighing the gate for the counts judged nothing";
        assert_eq!(
            (leaning, begun_again.is_some()),
            (
                (
                    None,
                    vec![format!(
                        "{judged}; so the head is weighed again at IS, that gate with it"
                    )]
                ),
                true
            ),
            "a yes stood though a gate of its weighing judged nothing, the head wasn't \
             told which, or a weighing begun after one that leant was held to that \
             one's word"
        );
        assert_eq!(
            ending,
            [judged],
            "an ask's last weighing told a head it is weighed again, though the next \
             line tells it to ask again"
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
}
