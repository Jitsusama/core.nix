//! Whether a VM test's pass at a head behind main carries to the merge.
//!
//! A VM test passes only at the head merged, so a head behind main whose
//! `needs` named one took main in and ran it again, and main had moved
//! once more by the time the runs ended: on 7 December a change to the
//! terminal kit spent 16 minutes on `needs` and 17 on its two VM tests
//! at a head that held main, and was refused for being behind it again.
//!
//! Nix says exactly what a VM test is built from. Where a test's
//! derivation at what the head lands as is the very one at the head,
//! it is the same build: nothing main moved reaches it, and its pass at
//! the head stands, which `ready` asks for as of any head (`own.rs`).
//! Where they differ the test is named, and passes only at a head that
//! holds main where a revert comes too late for it: a test `needs`
//! named to run whole (`tools/merge-net/must-run.txt`), the desktop's
//! pace test aside, which that list says a revert mends, and most
//! tests of an area on that list that main itself moved (`late.rs`). Any
//! other test's pass at the head stands while the head is no more than
//! ninety minutes behind main (`STANDS_FOR`), read when `ready` first
//! weighs that pass (`first_weighed`): the pace test's, and that of a
//! test named by its subtests, which owns a file the change touched
//! or pins a module's source it moved. The net runs each after the
//! merge and holds a merge it fails at.
//!
//! The pace test takes 26 minutes, so it can't pass at the main of
//! the minute while main moves every seven, and on 7 December a
//! change nearly every crate reads was refused for it through two
//! hours of runs. A test named by its subtests was held to main all
//! the same, as one a revert comes too late for. On 8 December a
//! change to the shell's own pages had 31 of the desktop's tests
//! named so, fifty minutes of runs, and main moved the shell's
//! folder seven times in six hours: each move sent every one of them
//! to run again, so it found no fifty quiet minutes to merge in.
//!
//! The derivations are asked of nix at the head and at the merge at
//! once, each commit's tests in up to four parts where they are many,
//! no more nix at once than the machine's cores and free memory have
//! room for (`merged/parts.rs`), and each part stopped at a limit that
//! grows with the tests it holds ([`within`]). Whatever nix doesn't
//! say plainly carries nothing, and a nix that was stopped, killed or
//! never ran says to ask again, since it says nothing of the tests.
//!
//! Only the tests `needs` named are asked of: those the change moved
//! from its own base. One that main has since made read the change is
//! not among them, and the net is the first to run it, after the merge,
//! as it is for a head whose `needs` named none.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, PoisonError};

use super::merged::{Nix, STOPPED, UNRUN, lands_as, parts, stopped_within};
use crate::SYSTEM;
use crate::gated::{Heard, Named};
use crate::state::short;

/// Which cause turned a head from being weighed at the merge, of
/// those `overlap.rs` lists. Its name is what a run again keeps
/// (`answers.rs`), so each can be counted: what the writer is told
/// names files and holds git's and nix's own words, and counts as
/// nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The machine builds none of its own checks.
    BuildsNone,
    /// A gate, or a run `ready` started at the head, speaks for it.
    FullRun,
    /// A VM test stands before the merge that no pass speaks for.
    VmTest,
    /// Main moved a manifest or lock that reaches the change.
    Manifest,
    /// The change took a path away.
    PathGone,
    /// The run that passed kept no names.
    NoNames,
    /// It named a check by letters nix isn't handed, or no one check.
    OddName,
    /// Git, nix or a run didn't say what the weighing turns on.
    Unsaid,
}

impl Cause {
    /// Every cause, for a case that holds each name apart.
    #[cfg(test)]
    pub const ALL: [Self; 8] = [
        Self::BuildsNone,
        Self::FullRun,
        Self::VmTest,
        Self::Manifest,
        Self::PathGone,
        Self::NoNames,
        Self::OddName,
        Self::Unsaid,
    ];

    /// The name kept to count it by.
    pub fn name(self) -> &'static str {
        match self {
            Self::BuildsNone => "builds-none",
            Self::FullRun => "full-run",
            Self::VmTest => "vm-test",
            Self::Manifest => "manifest",
            Self::PathGone => "path-gone",
            Self::NoNames => "no-names",
            Self::OddName => "odd-name",
            Self::Unsaid => "unsaid",
        }
    }

    /// Whether it is this machine's and asks nothing of the writer,
    /// so it isn't said. What follows is said as it was (`stale.rs`),
    /// and the cause would add no step to it. Until 8 December each
    /// was said first.
    pub fn quiet(self) -> bool {
        matches!(self, Self::BuildsNone | Self::NoNames)
    }

    /// A head that takes main in for this cause, `why` saying it.
    pub fn turns(self, why: String) -> Uncarried {
        Uncarried {
            why,
            again: false,
            cause: self,
        }
    }
}

/// Why a VM test's pass doesn't carry, or a head isn't weighed at the
/// merge at all.
#[derive(Clone, Debug, PartialEq)]
pub struct Uncarried {
    /// What whoever asked is told.
    pub why: String,
    /// Whether nothing is known of the tests, as nix was stopped,
    /// killed or never ran: the ask is made again, where otherwise the
    /// head takes main in.
    pub again: bool,
    /// Which cause it is, kept by name where the head is sent to run
    /// again, and unsaid where it asks nothing of the writer
    /// (`Cause::quiet`).
    pub cause: Cause,
}

impl Uncarried {
    /// A head that takes main in, for `why`, which its writer is told:
    /// a check or a VM test the merge would otherwise land unrun, or
    /// something git, nix or a run didn't say. `overlap.rs` names the
    /// cause where it is one of its own.
    pub fn owed(why: String) -> Self {
        Cause::Unsaid.turns(why)
    }

    /// What whoever asked is told as the head is turned from the
    /// merge, if anything.
    pub fn said(&self) -> Option<String> {
        if self.again {
            Some(self.why.clone())
        } else if self.cause.quiet() {
            None
        } else {
            Some(format!(
                "what main moved isn't weighed at the merge, as {}",
                self.why
            ))
        }
    }

    /// Say it to whoever asked, and whether that ends the ask: it does
    /// where asking again is the cure, so that is the last thing said.
    pub fn ends_the_ask(&self) -> bool {
        if let Some(said) = self.said() {
            eprintln!("merge-net: {said}");
        }
        self.again
    }
}

/// Whether a VM test stands before the merge that no pass `ready`
/// asks for speaks for, of a change whose `needs` was `heard` so: any
/// at all where it wasn't heard or its line keeps no names this
/// program can hold, and one it named where the head is `behind` main,
/// whose pass there saw none of main's moves, unless each is `carried`:
/// built at the merge as the head builds it (`carries`), which is
/// asked only then. A head that holds main is what lands, and `ready`
/// asks for each one's pass at the head either way (`own.rs`). Where
/// `carried` couldn't say, nothing is known, and that is given on.
pub fn owes_vm(
    heard: Option<&Heard>,
    behind: bool,
    carried: &dyn Fn(&Named) -> Result<bool, Uncarried>,
) -> Result<bool, Uncarried> {
    let Some(named) = heard.and_then(|heard| heard.named.as_ref()) else {
        return Ok(true);
    };
    let any = !named.whole.is_empty() || !named.subtests.is_empty();
    if behind && any {
        carried(named).map(|carried| !carried)
    } else {
        Ok(false)
    }
}

/// Whether the pass at `commit` of each VM test `named` carries to what
/// it lands on `main` as, saying which way it went, or why nothing is
/// known of it.
pub fn carries(commit: &str, main: &str, named: &Named) -> Result<bool, Uncarried> {
    eprintln!(
        "merge-net: asking nix whether each VM test merge-net needs named is built at the \
         merge as it is at {}, here",
        short(commit)
    );
    carried(commit, at_the_merge(commit, main, named))
}

/// What `carries` makes of what nix `said` of the tests at `commit`,
/// saying which way it went: nothing where each is built the same, or
/// the line for a pass that stands though one isn't. Only a nix that
/// said nothing is given on as that: a test built otherwise at a head
/// long behind main is owed, as it was.
fn carried(commit: &str, said: Result<Option<String>, Uncarried>) -> Result<bool, Uncarried> {
    match said {
        Ok(None) => {
            eprintln!(
                "merge-net: each VM test merge-net needs named is built at the merge as it \
                 is at {}, so its pass there stands",
                short(commit)
            );
            Ok(true)
        }
        Ok(Some(stands)) => {
            eprintln!("merge-net: {stands}");
            Ok(true)
        }
        Err(unsaid) if unsaid.again => Err(unsaid),
        Err(Uncarried { why, .. }) => {
            eprintln!("merge-net: {why}");
            Ok(false)
        }
    }
}

/// Whether each VM test `named` builds, at what `commit` lands on `main`
/// as, as the derivation it is at `commit`, or its pass stands though
/// one doesn't, with the line that says so: why not, where neither
/// holds or nix didn't say.
fn at_the_merge(commit: &str, main: &str, named: &Named) -> Result<Option<String>, Uncarried> {
    let top = crate::git(&["rev-parse", "--show-toplevel"]).map_err(Uncarried::owed)?;
    let kept = (crate::state::State::from_env().root, crate::state::now());
    let weighed = (kept.0.as_path(), kept.1);
    let at = (Path::new("."), top.as_str());
    at_the_merge_by(&stopped_within, at, (commit, main), named, weighed)
}

/// When `ready` first weighed a pass that may stand at `commit`, a head
/// that has lacked a merge of main's since `parted`, in seconds since
/// the epoch, kept under the net's state folder at `root`: `now` where
/// it never did, which is kept for the asks that follow.
///
/// How far behind main a head is was read at each weighing. On 8
/// December a change to the terminal kit was 63 minutes behind when
/// `ready` was first asked, main moved under two weighings of ten to
/// eighteen minutes each, and the third found it 93 behind and
/// refused it: `ready`'s own time ran its writer's ninety out, twice
/// that night, three hours in all.
fn first_weighed(root: &Path, commit: &str, parted: u64, now: u64) -> u64 {
    // Only a commit's own name is a file's here.
    if commit.is_empty() || !commit.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return now;
    }
    let folder = root.join("first-weighed");
    let file = folder.join(commit);
    // A file not there, or one that holds no time, says the head was
    // never weighed: this weighing is its first.
    let kept = fs::read_to_string(&file).ok();
    let kept = kept.and_then(|first| first.trim().parse::<u64>().ok());
    // So does a time from before the merge it lacks, kept by a clock
    // since set right: it would say for good that nothing is known.
    if let Some(first) = kept.filter(|first| since(parted, *first).is_some()) {
        // One dated after now is no earlier weighing.
        return first.min(now);
    }
    let keeping = fs::create_dir_all(&folder)
        .map_err(|error| format!("making {}: {error}", folder.display()))
        .and_then(|()| crate::whole::write(&file, &format!("{now}\n")));
    if let Err(error) = keeping {
        eprintln!(
            "merge-net: when {} was first weighed couldn't be kept, so an ask after this \
             one counts from its own time: {error}",
            short(commit)
        );
    }
    forget_old(&folder, now);
    now
}

/// Remove each first weighing kept in `folder` that no ask reads
/// again: one of more than twice `STANDS_FOR` before `now`, long past
/// which its head is owed whatever it says. Until this was here a
/// file stayed for every head ever weighed.
fn forget_old(folder: &Path, now: u64) {
    let old = |first: u64| first.saturating_add(2 * STANDS_FOR) < now;
    forget(folder, &|first| first.trim().parse().is_ok_and(old));
}

/// Remove each plain file in `folder` whose words `old` says no ask
/// reads again.
pub(super) fn forget(folder: &Path, old: &dyn Fn(&str) -> bool) {
    // A folder that doesn't list holds nothing to remove.
    let Ok(kept) = fs::read_dir(folder) else {
        return;
    };
    for file in kept.flatten() {
        // Only a plain file is read: a link would be followed, and a
        // pipe waited on.
        if !file.file_type().is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        // A file that doesn't read, or holds no time, is left: another
        // ask may be writing it.
        let Ok(words) = fs::read_to_string(file.path()) else {
            continue;
        };
        if old(&words) {
            // One that stays is asked of again when the next is kept.
            let _ = fs::remove_file(file.path());
        }
    }
}

/// How long a VM test's pass at a head stands for though main has
/// since moved what the test is built from, in seconds, from the first
/// merge main made that the head lacks to `ready`'s first weighing of
/// the head; and how long after that weighing the answer holds for
/// the weighings and asks that follow. On 7 December the desktop's
/// pace test took 26 minutes and a merge's build is allowed an hour.
///
/// What the bound gives: a change lands on a pass made no more than
/// three hours of main's merges ago, so a slowed desktop, or a test
/// the net then fails on main, is one of a few dozen merges to
/// revert, and `ready`'s own weighings never use up the time a writer
/// had when it asked.
pub(super) const STANDS_FOR: u64 = 90 * 60;

/// How far ahead of this machine's clock main's merge may be dated and
/// still be read as made now, in seconds: two clocks drift by seconds,
/// and a date further ahead says nothing of when the merge was made.
const AHEAD: u64 = 5 * 60;

/// How long before `now` the time `at` was, in seconds: none where it
/// is more than `AHEAD` after it.
fn since(at: u64, now: u64) -> Option<u64> {
    (at <= now.saturating_add(AHEAD)).then(|| now.saturating_sub(at))
}

/// When main made the first merge `commit` lacks, in seconds since the
/// epoch, in the repository at `repo`: none where git didn't say.
fn parted_at(repo: &Path, commit: &str, main: &str) -> Option<u64> {
    let since = format!("{commit}..{main}");
    let asked = ["log", "--first-parent", "--reverse", "--format=%ct", &since];
    let said = crate::git_at(repo, &asked).ok()?;
    said.lines().next()?.trim().parse().ok()
}

/// How many minutes behind `main` the commit `passed` was when `ready`
/// first weighed a pass of its that may stand, kept and counted as a
/// VM test's is, under the state folder `weighed.0` as of `weighed.1`
/// seconds since the epoch: why its pass doesn't stand, where that or
/// the weighing's own age is past [`STANDS_FOR`], or git didn't say
/// when main made the first merge it lacks.
pub(super) fn minutes_behind(
    repo: &Path,
    (passed, main): (&str, &str),
    weighed: (&Path, u64),
) -> Result<u64, String> {
    let ((root, now), within) = (weighed, STANDS_FOR / 60);
    let unknown = "how long it has been behind origin's main isn't known";
    let parted = parted_at(repo, passed, main).ok_or(unknown)?;
    let first = first_weighed(root, passed, parted, now);
    let behind = since(parted, first).ok_or(unknown)? / 60;
    let weighing = now.saturating_sub(first) / 60;
    if behind > within {
        return Err(format!(
            "it was {behind} minutes behind origin's main when ready first weighed it, \
             past the {within} a pass stands for"
        ));
    }
    if weighing > within {
        return Err(format!(
            "ready first weighed it {weighing} minutes ago, past the {within} that \
             weighing holds for"
        ));
    }
    Ok(behind)
}

/// What comes of a head `commit` whose VM tests main's moves reach, as
/// `moved` says, `behind` main by so many seconds when `ready` first
/// weighed it, `weighing` seconds ago: each pass stands, with the line
/// that says so, while each is within `STANDS_FOR` by the minute, and
/// is owed past either, or where the time behind isn't known.
fn stands(
    commit: &str,
    moved: &str,
    behind: Option<u64>,
    weighing: u64,
) -> Result<Option<String>, Uncarried> {
    let (head, within) = (short(commit), STANDS_FOR / 60);
    let by = |seconds: u64| {
        let behind = seconds / 60;
        if weighing < 60 {
            format!(
                "{moved}; {head} is {behind} minutes behind origin's main, counted from \
                 the first merge it lacks"
            )
        } else {
            format!(
                "{moved}; {head} was {behind} minutes behind origin's main, counted from \
                 the first merge it lacks, when ready first weighed it, {} minutes ago",
                weighing / 60
            )
        }
    };
    match behind {
        Some(seconds) if seconds / 60 > within => Err(Uncarried::owed(format!(
            "{}, past the {within} a VM test's pass at the head stands for, so each passes \
             only at a head that holds main",
            by(seconds)
        ))),
        Some(seconds) if weighing / 60 > within => Err(Uncarried::owed(format!(
            "{}, past the {within} that weighing holds for, so each passes only at a head \
             that holds main",
            by(seconds)
        ))),
        Some(seconds) => Ok(Some(format!(
            "{}, within the {within} a VM test's pass at the head stands for, so each one's \
             pass there stands, and the net runs them after the merge",
            by(seconds)
        ))),
        None => Err(Uncarried::owed(format!(
            "{moved}, and how long {head} has been behind origin's main isn't known, as git \
             didn't say when main made the first merge it lacks, or dated it ahead of this \
             machine's clock, so each passes only at a head that holds main"
        ))),
    }
}

/// How long nix may take to say a commit's derivations whatever their
/// count, in seconds, and how long more for each VM test asked of
/// ([`within`]). On 7 December it took 8 for two VM tests, and the
/// net's own evaluations take about 16, so five minutes was the whole
/// limit. On 8 December a change to files nearly every desktop test
/// is built from had 32 named: asked by hand, nix took 488 seconds to
/// say them, on 96 cores at a load of 37 to 64, about 15 a test. Under
/// the one limit each ask was stopped at 300, asking again ended the
/// same, and the change's passes went stale behind main while it ran
/// them again at a new head. Twice what a test took under that load
/// is allowed for each.
const WITHIN: usize = 300;
const EACH: usize = 30;

/// The longest nix may take whatever it is asked of, in seconds: an
/// hour, as the builds at the merge have at the most. The count comes
/// from the head's own `needs`, and a wait with no end is no answer.
const AT_MOST: usize = 60 * 60;

/// How many seconds nix may take to say the derivations of `tests` VM
/// tests, as it is told.
fn within(tests: usize) -> String {
    let grown = EACH.saturating_mul(tests).saturating_add(WITHIN);
    grown.min(AT_MOST).to_string()
}

/// At most this many nix say a commit's VM tests, each a part of them,
/// and no part holds fewer than `AT_LEAST` tests where there are that
/// many. Nix evaluates on one core, so the 32 tests of 8 December,
/// eight to a nix, are said in about the time eight take; and main
/// moves about once in six minutes, so an answer that takes eight is
/// of a main already gone.
const PARTS: usize = 4;
const AT_LEAST: usize = 4;

/// The parts `tests` are asked in, in their order: as many as hold
/// [`AT_LEAST`] each, [`PARTS`] at the most, and none more than one
/// test larger than another, so no nix is started for a test or two
/// left over.
fn cut<'a, 'b>(tests: &'a [&'b str]) -> Vec<&'a [&'b str]> {
    let count = (tests.len() / AT_LEAST).clamp(1, PARTS);
    let (each, more) = (tests.len() / count, tests.len() % count);
    let mut left = tests;
    let part = |at: usize| {
        let (part, rest) = left.split_at(each + usize::from(at < more));
        left = rest;
        part
    };
    (0..count).map(part).collect()
}

/// How many bytes of free memory a nix wants that says `tests` VM
/// tests: 1 GB for each and one more. On 8 December a nix that said
/// eight of the desktop's held 6.2 GB at its most, and took 90
/// seconds; one that said one held 1.2 GB, and took 15. The 4 GB to
/// a nix that the builds at the merge go by was measured over plain
/// checks, and eight such nix would have held 50 GB between them.
fn memory_to(tests: usize) -> u64 {
    let tests = u64::try_from(tests).unwrap_or(u64::MAX);
    tests.saturating_add(1).saturating_mul(1 << 30)
}

/// Makes the command that runs nix, told how many seconds it may
/// take; by each thread that asks a part of the tests at a commit.
type Timed<'a> = &'a (dyn Fn(&str) -> Command + Sync);

/// The derivation of each of `tests`, in their order, at `revs` of the
/// checkout at `top`, the head and what it lands as or an earlier
/// commit and the head (`before.rs`): both asked at once, each in
/// parts where the tests are many ([`cut`]), since one says nothing
/// of the other and each part has its own limit. No
/// more than `at_once` nix run together, the thread that asked being
/// one, so every part is asked though the machine starts no other. An
/// evaluation of VM tests holds gigabytes, and on 8 December a council
/// found eight started whatever memory was free, in a room whose seats
/// share one limit.
///
/// Once a part fails no part not yet begun is asked. Of those that
/// failed, one nix refused plainly is told before one that was
/// stopped, since asking again mends only the second, or taking `or`.
fn at_both(
    nix: Timed,
    top: &str,
    revs: (&str, &str),
    tests: &[&str],
    (at_once, or): (usize, &str),
) -> Result<(Vec<String>, Vec<String>), Uncarried> {
    let cuts = cut(tests);
    let both = [revs.0, revs.1].into_iter();
    let asks: Vec<(&str, &[&str])> = both
        .flat_map(|rev| cuts.iter().map(move |part| (rev, *part)))
        .collect();
    eprintln!(
        "merge-net: nix is asked in {} parts, {} at once at the most, each stopped where it \
         isn't done within {} seconds",
        asks.len(),
        at_once.clamp(1, asks.len()),
        within(cuts[0].len())
    );
    let (next, failed) = (AtomicUsize::new(0), AtomicBool::new(false));
    let said = Mutex::new(Vec::new());
    // Asks the next part no thread has taken, until none is left or
    // one failed.
    let work = || {
        while !failed.load(Ordering::Relaxed) {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some((rev, part)) = asks.get(at) else {
                break;
            };
            let answer = drvs(nix, (top, *rev), part, or);
            failed.fetch_or(answer.is_err(), Ordering::Relaxed);
            said.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push((at, answer));
        }
    };
    std::thread::scope(|scope| {
        for _ in 1..asks.len().min(at_once) {
            // A thread the machine won't start asks nothing: those
            // begun ask the parts, or the one that asked.
            let begun = std::thread::Builder::new().spawn_scoped(scope, work);
            if begun.is_err() {
                break;
            }
        }
        work();
    });
    let mut said = said.into_inner().unwrap_or_else(PoisonError::into_inner);
    said.sort_by_key(|(at, _)| *at);
    let (mut whole, mut unsaid) = ((Vec::new(), Vec::new()), None::<Uncarried>);
    for (at, answer) in said {
        match answer {
            Ok(drvs) if at < cuts.len() => whole.0.extend(drvs),
            Ok(drvs) => whole.1.extend(drvs),
            Err(why) => {
                if unsaid
                    .as_ref()
                    .is_none_or(|first| first.again && !why.again)
                {
                    unsaid = Some(why);
                }
            }
        }
    }
    // A part is left unasked only after another failed, so with no
    // failure each test has its answer at each commit.
    unsaid.map_or(Ok(whole), Err)
}

/// As [`at_the_merge`], of the repository `at.0`, whose checkout `nix`
/// reads at `at.1`, for the commit `of.0` and the main `of.1`, its
/// first weighing kept under the state folder `weighed.0` and asked
/// now at `weighed.1`, in seconds since the epoch.
fn at_the_merge_by(
    nix: Timed,
    at: (&Path, &str),
    of: (&str, &str),
    named: &Named,
    weighed: (&Path, u64),
) -> Result<Option<String>, Uncarried> {
    let ((repo, top), (commit, main), (root, now)) = (at, of, weighed);
    let lands = lands_as(repo, main, commit).map_err(Uncarried::owed)?;
    let tests = tests(named);
    let (at_once, by_cores) = parts::at_once_with(memory_to(cut(&tests)[0].len()));
    if at_once < by_cores {
        eprintln!(
            "merge-net: free memory holds the ask to {at_once} nix at once, where this \
             machine's cores allow {by_cores}, so its parts go in turns"
        );
    }
    let (at_head, at_merge) = at_both(nix, top, (commit, &lands), &tests, (at_once, OR))?;
    let moved = moved(&tests, &at_head, &at_merge);
    if moved.is_empty() {
        return Ok(None);
    }
    let said = format!(
        "what main moved reaches what these VM tests are built from: {}",
        moved.join(", ")
    );
    // What a revert comes too late for holds the head to main: a test
    // named whole, or one of an area main itself moved (`late.rs`).
    late::held(repo, (commit, main, &lands), named, (&moved, &said))?;
    // Read here, where a pass that may stand is weighed and not before:
    // an ask that nix didn't answer, or that main's moves don't reach,
    // begins no count.
    let Some(parted) = parted_at(repo, commit, main) else {
        return stands(commit, &said, None, 0);
    };
    let first = first_weighed(root, commit, parted, now);
    stands(
        commit,
        &said,
        since(parted, first),
        now.saturating_sub(first),
    )
}

/// The VM tests `named` holds, whole or by subtests, each once.
fn tests(named: &Named) -> Vec<&str> {
    let mut tests: Vec<&str> = named
        .whole
        .iter()
        .chain(&named.subtests)
        .map(String::as_str)
        .collect();
    tests.sort_unstable();
    tests.dedup();
    tests
}

/// What nix is given to say the derivation of each of `tests`, in their
/// order, at `rev`, a commit of the checkout at `top`: past its
/// evaluation cache, which keeps nothing of what `--apply` says, and
/// whose database changed-checks found busy under two evaluations of
/// one commit at once (`tools/changed-checks/src/evaluating.rs`).
fn drv_args(top: &str, rev: &str, tests: &[&str]) -> Vec<String> {
    let names: Vec<String> = tests.iter().map(|test| format!("\"{test}\"")).collect();
    vec![
        "eval".to_owned(),
        "--json".to_owned(),
        format!("git+file://{top}?rev={rev}#checks.{SYSTEM}"),
        "--apply".to_owned(),
        format!(
            "checks: map (name: checks.${{name}}.drvPath) [ {} ]",
            names.join(" ")
        ),
        "--no-eval-cache".to_owned(),
    ]
}

/// The derivation of each of `tests` at a commit, in their order, as
/// `nix` says them of the checkout and the commit `at`. A name nix
/// wouldn't read as one is refused unasked, since each is written into
/// what nix evaluates. Nix has longer the more tests it is asked of
/// ([`within`]), and one that says nothing names `or` beside asking again.
fn drvs(nix: Timed, at: (&str, &str), tests: &[&str], or: &str) -> Result<Vec<String>, Uncarried> {
    let (top, rev) = at;
    let plain = |name: &str| {
        let letters = |letter: char| letter.is_ascii_alphanumeric() || "-_".contains(letter);
        !name.is_empty() && name.chars().all(letters)
    };
    if let Some(odd) = tests.iter().find(|test| !plain(test)) {
        return Err(Uncarried::owed(format!(
            "merge-net needs named the VM test {odd:?}, which nix can't be handed as a name"
        )));
    }
    let unsaid = |why: &str| {
        format!(
            "nix didn't say how {} builds the VM tests merge-net needs named: {why}",
            short(rev)
        )
    };
    let within = within(tests.len());
    let timed = || nix(&within);
    let said = listed(&timed, &drv_args(top, rev, tests), (&within, or), &unsaid)?;
    let stored = |drv: &String| {
        let path = Path::new(drv);
        path.starts_with("/nix/store") && path.extension().is_some_and(|kind| kind == "drv")
    };
    if said.len() != tests.len() || !said.iter().all(stored) {
        return Err(Uncarried::owed(unsaid(
            "its answer isn't a derivation for each",
        )));
    }
    Ok(said)
}

/// The list of words `nix` says, `given` what to evaluate under a
/// limit of `bound.0` seconds, or why it said none, worded by
/// `unsaid`. A nix that was stopped, killed or never ran says nothing,
/// so the ask is made again, and `bound.1` names the other way out.
pub(super) fn listed(
    nix: Nix,
    given: &[String],
    bound: (&str, &str),
    unsaid: &dyn Fn(&str) -> String,
) -> Result<Vec<String>, Uncarried> {
    let (within, or) = bound;
    let ran = nix().args(given).output().map_err(|error| Uncarried {
        why: unsaid(&format!(
            "it didn't run here ({error}), {AGAIN} once nix runs{or}"
        )),
        again: true,
        cause: Cause::Unsaid,
    })?;
    if !ran.status.success() {
        let (why, again) = ended(&ran, within, or);
        return Err(Uncarried {
            why: unsaid(&why),
            again,
            cause: Cause::Unsaid,
        });
    }
    serde_json::from_slice(&ran.stdout)
        .map_err(|error| Uncarried::owed(unsaid(&format!("its answer doesn't read: {error}"))))
}

/// What a nix that said nothing of the tests leaves its writer to do.
const AGAIN: &str = "which says nothing of them: ask merge-net ready again";

/// The way out where asking again ends the same each time: a head
/// that holds main is asked for its tests' passes there, and nix for
/// nothing.
const OR: &str = ", or take origin's main in and pass each VM test at that head, which asks \
                  nix nothing";

/// How a nix that `ran` under a limit of `within` seconds and failed
/// ended, for whoever asked, and whether the ask is made again. One
/// stopped at its limit, ended by a signal or never run says nothing
/// of what it was asked, so each says to ask again rather than take
/// main in, and names `or`, the other way out. One that ended by
/// itself gives its last line, each mark a terminal obeys a space,
/// since the tree's own text can write what nix says.
fn ended(ran: &Output, within: &str, or: &str) -> (String, bool) {
    match ran.status.code() {
        Some(code) if STOPPED.contains(&code) => (
            format!("it was stopped, not done within {within} seconds, {AGAIN}{or}"),
            true,
        ),
        Some(code) if UNRUN.contains(&code) => (
            format!("it didn't run here, {AGAIN} once nix runs{or}"),
            true,
        ),
        None => (format!("it was ended by a signal, {AGAIN}{or}"), true),
        Some(_) => {
            let words = String::from_utf8_lossy(&ran.stderr);
            // Said plainly before the last is chosen, so a line of marks
            // no reader sees isn't taken as nix's word.
            let plain = |line: &str| super::plainly(line).trim().to_owned();
            let last = words.lines().rev().map(plain).find(|line| !line.is_empty());
            let said = last.unwrap_or_else(|| "it failed with no word".to_owned());
            (said, false)
        }
    }
}

/// Each of `tests` that is another derivation at the merge than at the
/// head.
fn moved<'a>(tests: &[&'a str], at_head: &[String], at_merge: &[String]) -> Vec<&'a str> {
    let both = at_head.iter().zip(at_merge);
    let moved = tests.iter().zip(both);
    let moved = moved.filter(|(_, (head, merge))| head != merge);
    moved.map(|(test, _)| *test).collect()
}

pub mod before;
mod late;
#[cfg(test)]
mod tests;
