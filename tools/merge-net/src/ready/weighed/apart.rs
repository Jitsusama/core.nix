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
//! alone is by paths: main moved no path the head moves but a page
//! no build or check reads as data, one it took away or renamed
//! counted as moved, no file either moved names a path the other
//! took away, and git merges the two with no conflict
//! (`apart/names.rs`).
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
//!   head moves: that file's crate is built from it. And of a file
//!   under the folder of a `Cargo.lock` the head moves, or under a
//!   `Cargo.toml` it moves at the tree's top, which would land
//!   built from the head's. A `Cargo.toml` the head moves in a
//!   folder stops no yes so (below).
//! - Of a `Cargo.lock` under `mycelium/` or a file the crate's gate
//!   is made of, under a head that moves a file of `mycelium/`.
//! - Of what the harness is installed from, or its gate reads from
//!   main for every head, refuses or judges by, under a head that
//!   moves a file of `harness/`; and, where main's list of those
//!   judges can't say, a move of a path under `harness/`, or any
//!   move where the line that list can't say by lies outside it
//!   (`ready/harness/met.rs`). A head so met is told how, and the
//!   move is kept as a line of `through.jsonl` under a word for how,
//!   so what meets such a head can be counted by its cause. The
//!   line counts a meet, and not a weighing the meet alone caused:
//!   it is kept whatever else stopped the yes too.
//! - Under a weighing one of whose gates judged nothing of the head
//!   and let it by, its question left to a weighing made again
//!   (`lists.rs`). The head is told which gate, and the move is
//!   kept as a line too, so this stop can be counted.
//! - Of this program's own files. The ask is then handed to the
//!   program main builds (`handed.rs`), which the weighing made
//!   again does.
//! - To a main that doesn't come after the one weighed, or one git
//!   couldn't read the moves of, which is said, ahead of any stop.
//!
//! Whatever else stops a yes, a path, a merge git can't make or a
//! name of a path taken away, the head is told which, and the move
//! is kept as a line under one word with what stopped the yes
//! beside it (`apart/lines.rs`): the stops a night of fast moves
//! repeats most were the ones nobody could count.
//!
//! One move is answered by more than its paths: of the file of held
//! figures (`tests/rules/held-counts.nix`), by main under the
//! weighing or by the head. On 18 December #15215 lowered the
//! figure of repeated lines from 36943 to 36315 while heads were
//! weighed that it never touched. Each stood past the move by its
//! paths, with a count the lower figure no longer held, and main
//! went over until #15236 put the figure back. So the held counts
//! are made again for such a yes, at what the head lands as on the
//! main that is, before it is said to stand (`held/recount.rs`). A
//! count the head raises over its figure there stops the yes, and
//! the move is kept under the word of a stop with what the count
//! said. A count that can't be made leaves standing, said uncounted,
//! the yes of a head that doesn't move the figures, as a kept yes
//! stands (`pull/still.rs`); a head that moves them is weighed
//! again, since nothing else read its figures against that main.
//!
//! What this gives up: two changes that each fit under a whole-tree
//! figure and land within one weighing redden main, where neither
//! they nor main moved the file of figures. The net judges
//! that main after the merge and says its red to both writers, as it
//! does of two that land between a yes and its merge, which no
//! weighing closed. Each yes that stood so is kept as a line of
//! `through.jsonl`, so a red main can be traced to one, a harness
//! head's under a word of its own: its suite's red on main after a
//! merge is laid beside those. One that stood past a page both
//! moved has a word of its own too (`apart/yes.rs`). A crate's head
//! gives up two things more. Two changes of the crate that each
//! pass at the main weighed and don't compile together both land,
//! and what pays for that is the whole run made of main once a
//! writer's change has landed, clippy in it, which says the red to
//! both. And whether a VM test's pass carries to the merge was asked
//! at the main weighed, and isn't asked of what main moved since.
//!
//! A head that moves a crate's manifest in a folder gives up the
//! same of what main moved under that folder, in any crate: main's
//! files land built by a manifest that no check built them by.
//! Until 18 December such a file had the head weighed again, and
//! that day #15193, a head that widened one target of the crate's
//! manifest, passed every term of six weighings and was stopped
//! each time by a file main moved elsewhere in the crate. Main
//! moving the manifest itself or the lock beside it stops the head
//! still, so the two land as they were weighed. The yes says how
//! many files landed so, the first of them and to build the crate
//! on the merge once it lands, and its line is kept under a word
//! of its own (`apart/yes.rs`). A lock the head moves stops it at
//! any file under its folder still: it holds the version every
//! line of the crate runs on, and that is more than a build says.

use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::{heard_through, named};
use crate::ready::harness;
use crate::ready::merged::held::FIGURES;
use crate::ready::merged::held::recount::{Counted, counted_weighed};
use crate::ready::plainly;
use crate::state::{State, now, short};

mod lines;
mod names;
mod yes;

use lines::{CLASH, counts_said, leant_line, met_line, shared_in_a_crate, stopped_line};
pub(super) use lines::{STOPPED, UNJUDGED};
pub(in crate::ready) use names::ruled;
use names::{
    CRATE, GATED, built_by, in_a_crate, locked, names_a_path_gone, pages_of_both, stopped_by, under,
};
pub(super) use yes::YES;
use yes::{Moves, kept_under, line};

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

/// A head main left alone, what main moved, and, where the head
/// moves the file of held figures or main moved it, whether the
/// head does.
type Alone = (Moves, String, Option<bool>);

/// What a move of main under a weighing did to its head.
enum Left {
    /// It left the head alone.
    Alone(Alone),
    /// It met the harness's gate, so: how, and what main moved.
    Met(harness::met::Met, String),
    /// It moved under a weighing that judged nothing of this, as
    /// the head is told it, and: what main moved.
    Leant(&'static str, String),
    /// Something else stops the yes: what, as the head is told it,
    /// and what main moved.
    Stopped(String, String),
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
    let by_names = stopped_by(&head, &main);
    let stopped = leaning() || by_names.is_some();
    let stop = |why: String| match LEANT.get() {
        Some(of) => Left::Leant(of, named(&main)),
        None => Left::Stopped(why, named(&main)),
    };
    // The names of a main that doesn't come after the one weighed
    // are no move of main's, and it is said here, ahead of any stop:
    // a stop is told and kept as a move of main's that made it.
    crate::git_at(repo, &["merge-base", "--is-ancestor", at, is])
        .map_err(|_| format!("{} doesn't come after {}", short(is), short(at)))?;
    if stopped && !gated {
        return Ok(stop(by_names.unwrap_or_default()));
    }
    // Git writes the merge's tree to answer this. Two it can't merge
    // land no folder, and the weighing made again says so.
    let Some(joined) = crate::earlier::merged_tree(repo, is, commit) else {
        return Ok(stop(by_names.unwrap_or_else(|| CLASH.to_owned())));
    };
    // Asked of a head of the harness's alone, and ahead of what is
    // read below: it reads main's list of judges, and a join's file
    // where one is named, and a file git can't show below mustn't
    // keep a head from hearing what met its gate.
    let met = if gated {
        harness::met::by_main(repo, commit, (at, is), &main, gate)?
    } else {
        None
    };
    if let Some(how) = met {
        // A head something else stops is promised nothing of what
        // the weighing made again asks of it.
        let how = if stopped { how.asked() } else { how };
        return Ok(Left::Met(how, named(&main)));
    }
    if stopped {
        return Ok(stop(by_names.unwrap_or_default()));
    }
    // Read last, and only for a head nothing has stopped: the files
    // each side moved, where the other took a path away, and then
    // the tree the two make, where a page is shared.
    let (sides, pages) = ((&head[..], &main[..]), pages_of_both(&head, &main));
    let naming = names_a_path_gone(repo, (base.as_str(), commit), (at, is), sides)?;
    let why = if naming.is_some() {
        naming
    } else {
        in_a_crate(repo, &joined, &pages)?.map(|page| shared_in_a_crate(&page))
    };
    if let Some(why) = why {
        return Ok(stop(why));
    }
    let kinds = [under(&head, CRATE), gated, locked(&head)];
    let figures = |files: &[String]| files.iter().any(|file| file == FIGURES);
    let counted = (figures(&head) || figures(&main)).then(|| figures(&head));
    Ok(Left::Alone((
        (head.len(), kinds, pages, built_by(&head, &main)),
        named(&main),
        counted,
    )))
}

/// The move of main that one ask's yes, of the head at `commit` in
/// the repository at `repo`, stood past.
pub struct Past<'a> {
    repo: PathBuf,
    commit: &'a str,
    /// The folder the harness's pass lies in, where one is named.
    gate: Option<PathBuf>,
    /// The move of main this ask heard last, as a line is kept of it.
    stood: RefCell<Option<Stood>>,
}

/// A move of main one ask heard, as a line of `through.jsonl` keeps
/// it.
struct Stood {
    /// The main weighed at, and the main that is.
    mains: (String, String),
    /// What main moved, as a line names it.
    moved: String,
    /// The word the line bears: a yes that stood, a harness head's
    /// apart, how the move met the harness's gate, or that it
    /// stopped the yes another way.
    on: &'static str,
    /// What stopped the yes, as the head was told it, where a path,
    /// a merge or a held count did: a move names its first few
    /// files only, so the one that stopped the yes may be none of
    /// them, and one word is kept for every such stop.
    why: Option<String>,
}

impl<'a> Past<'a> {
    /// Of an ask made in the folder it runs in, by its environment.
    pub fn of(commit: &'a str) -> Self {
        Self::of_with(commit, &|word| std::env::var_os(word))
    }

    /// [`Past::of`], its environment read by `named`: the harness's
    /// pass lies in the folder that gate's own word names, and a word
    /// that is empty names none.
    fn of_with(commit: &'a str, named: &dyn Fn(&str) -> Option<OsString>) -> Self {
        Self {
            gate: harness::gate_named(named),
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
    /// the head weighed again, which is told with `tell`, with what
    /// stopped the yes or that the move couldn't be read. A yes that
    /// stands past a move of the file of held figures has the held
    /// counts made again first, and what they say told.
    pub fn said(&self, at: &str, is: &str, tell: &dyn Fn(&str)) -> Option<String> {
        self.said_by(at, is, tell, &counted_weighed)
    }

    /// [`Past::said`], the held counts made again by `count`, which
    /// is given the head and the main that is.
    fn said_by(
        &self,
        at: &str,
        is: &str,
        tell: &dyn Fn(&str),
        count: &dyn Fn(&str, &str) -> Counted,
    ) -> Option<String> {
        let keep = |moved: String, on: &'static str, why: Option<String>| {
            let mains = (at.to_owned(), is.to_owned());
            let stood = Stood {
                mains,
                moved,
                on,
                why,
            };
            self.stood.replace(Some(stood));
        };
        let stop = |why: String, moved: String| -> Option<String> {
            tell(&stopped_line(&why, (at, is)));
            keep(moved, STOPPED, Some(why));
            None
        };
        match left_alone(&self.repo, self.commit, (at, is), self.gate.as_deref()) {
            Ok(Left::Alone((files, moved, figures))) => {
                // Paths can't say what a move of the figures did to a
                // count, so it is made before the yes is said.
                let counts = figures.map(|heads| counts_said(heads, count(self.commit, is)));
                match counts.transpose() {
                    Ok(said) => {
                        if let Some(said) = said {
                            tell(&said);
                        }
                        keep(moved, kept_under(&files), None);
                        Some(line(&files, at, is))
                    }
                    Err(why) => stop(why, moved),
                }
            }
            Ok(Left::Met(how, moved)) => {
                keep(moved, how.word(), None);
                tell(&met_line(&how, (at, is), LAST.get()));
                None
            }
            Ok(Left::Leant(of, moved)) => {
                keep(moved, UNJUDGED, None);
                tell(&leant_line(of, (at, is), LAST.get()));
                None
            }
            Ok(Left::Stopped(why, moved)) => stop(why, moved),
            Err(why) => {
                let again = if LAST.get() {
                    ""
                } else {
                    ", so the head is weighed again"
                };
                tell(&format!(
                    "whether main's move from {} to {} left the head alone couldn't be \
                     read{again}: {}",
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
    /// that stopped one, whatever the answer, under the word of how
    /// it did.
    pub fn kept(self, answer: ExitCode) -> ExitCode {
        self.kept_in(&State::from_env().root, answer)
    }

    fn kept_in(self, root: &Path, answer: ExitCode) -> ExitCode {
        let stood = self.stood.into_inner();
        let kept = stood.filter(|stood| !stood.on.starts_with(YES) || answer == ExitCode::SUCCESS);
        if let Some(stood) = kept {
            let (at, is) = (stood.mains.0.as_str(), stood.mains.1.as_str());
            let moved = (stood.moved.as_str(), stood.why.as_deref());
            heard_through(root, (self.commit, is), (at, stood.on), moved, now());
        }
        answer
    }
}

#[cfg(test)]
mod counts;

#[cfg(test)]
mod manifests;

#[cfg(test)]
mod paths;

#[cfg(test)]
mod stops;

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
        let got = heard(&Past::of_in(&repo, &head), &at, &is);
        let _ = fs::remove_dir_all(&repo);
        got
    }

    /// What a head is told where main's move stopped its yes, `why`,
    /// in a weighing that isn't its ask's last.
    pub(super) fn stopped_as(why: &str) -> Vec<String> {
        vec![format!(
            "origin's main moved from AT to IS while this was weighed and {why}"
        )]
    }

    /// What is heard of a yes that stands past a move of main that
    /// moved no file of the head's, with nothing told: `own` is the
    /// head's files as it names them, `them` how it names one, and
    /// `more` what else main didn't move.
    pub(super) fn stands(own: &str, them: &str, more: &str) -> (Option<String>, Vec<String>) {
        let said = format!(
            "origin's main moved from AT to IS while this was weighed, and moved none of \
             these: {own}, a Cargo.toml or Cargo.lock in a folder above {them}, flake.nix, \
             a list of modules or the `lib` outputs the flake reads, \
             flake.lock, a file of merge-net's own{more}. No file either moved names a \
             path the other took away, and git merges the two with no conflict, so the \
             yes stands, said for AT, the main that was weighed; what the two make \
             together is the net's to judge after the merge"
        );
        (Some(said), vec![])
    }

    /// How a yes that stands names a head's one file, and its two.
    pub(super) const ONE: (&str, &str) = ("the one file the head moves", "it");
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
    pub(super) const JOINED: &str = "the gate's pass is read at a join, and that join's \
                                     file names no main the one weighed holds for this \
                                     head, so what main moved since the join can't be told";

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
        // Council 000064, F3: main moved a file that stops any head,
        // and its going back is still no move of main's.
        let (repo, at, is, head) = moved("apart-back", &[], &["docs/b.md", "flake.nix"], &["c"]);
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
