//! The net's round: for each new head of main, run every check the merges
//! since the last head it passed changed, VM tests and the rest, and hold
//! switches on the merge that broke one, telling whoever merged it.
//!
//! The checks other than VM tests run too, and first, since they take
//! seconds: on 8 November four of them were red on main by 11:00, each
//! named by changed-checks at its merge and none caught, as the net ran
//! only VM tests and a branch built them before rebasing, or not at all.
//!
//! A test fails for real when it fails twice at the same commit, which is
//! the same input. One that fails and then passes is flaky: it goes on the
//! quarantine list with the PR of the newest merge that moved it, and not
//! the whole system with it, as its owner, and no merge is searched for
//! or held for it, nor for a quarantined test that fails, listed at the
//! round's head or at main's newest. A test failing at the round's base as
//! well as its head goes on the list too, owned by the PR that last took
//! it off the list. A run the builder never took
//! (`nix-offload` exits 75), or whose builder couldn't fetch the commit's
//! source, is tried again later, and is no failure, and so is one stopped
//! before it ended, for running too long or going silent: twice at a commit, and the test is left there with a
//! finding, blaming no merge. A test that passed at a commit never runs
//! there again.
//!
//! The round talks to git, nix and GitHub through `World`, so each of
//! those choices is tested against a stand-in (the tests below).

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use serde_json::{Value, json};

use crate::holds::Held;
use crate::movers;
use crate::running;
use crate::state::{Ran, State, now, short};
use crate::subtests;

pub mod built;
mod folded;
pub mod over;
mod settling;
mod trailing;
mod unwatched;
use settling::Job;
pub use settling::Settler;
pub use unwatched::heard as unended;

/// What `nix-offload` exits with when no builder took the build.
pub const UNSENT: i32 = 75;

/// What `nix-offload` ends with when no builder for the system answers.
pub const UNREACHED: i32 = 69;

/// What a Mac's comparison is read as when it compared nothing though it
/// was sent: it never started, was stopped before a builder took it, or
/// failed on the network alone (`world.rs`'s `mac_ending`). Unlike
/// `UNSENT`, which is refused at once and sent again in the same round,
/// it may have taken minutes, so it waits for the next round. No process
/// exits with a negative code, so none is mistaken for it.
pub const UNCOMPARED: i32 = -75;

/// What a build is read as when a hold came while it waited its turn to
/// be built here in a round wider than its count (`elsewhere/gate.rs`):
/// nothing of it ran, so it is no outcome, as a test a held round never
/// began is none. No process exits with a negative code.
pub const UNSTARTED: i32 = -76;

/// The moment a run begins, with nothing yet waited for a place to be
/// built here.
fn begun() -> std::time::Instant {
    let _ = crate::elsewhere::gate::waited();
    std::time::Instant::now()
}

/// The seconds a run that `began` then has gone, less what it waited
/// for a place to be built here: a wait is none of how long a test
/// takes.
fn ran_for(began: std::time::Instant) -> u64 {
    began
        .elapsed()
        .saturating_sub(crate::elsewhere::gate::waited())
        .as_secs()
}

/// Whether a run that exited `code` was one no builder or evaluator took,
/// so it checked nothing.
pub fn untaken(code: Option<i32>) -> bool {
    matches!(code, Some(UNSENT | UNREACHED))
}

/// How a quarantine whose checks no builder took fails, which its
/// finding says as it is: nothing tries it again, and its test is listed
/// the next time it is found flaky at another head.
pub const UNCHECKED: &str = "no builder took its checks";

/// How a change of the net's fails that GitHub refused to merge because
/// main moved after its checks ran. On 13 November #4049 lost that race
/// at 05:49.
pub const MOVED: &str = "main moved before it merged";

/// Why a test went unlisted: every quarantined test has an owner who mends
/// it and takes it off, and on 15 November the net listed five subtests
/// owned by nobody, so nobody was told.
const NO_OWNER: &str = "it has no owner to mend it and take it off, since no merge since the \
                        round's base moved it alone and no PR took it off the list, so the \
                        net lists nothing; the watcher names one and lists it";

/// Put `test` on the quarantine list owned by `owner`, or refuse with
/// `NO_OWNER` where there is none.
fn quarantine_owned(
    world: &dyn World,
    test: &str,
    subtests: &BTreeSet<String>,
    owner: Option<u64>,
    head: &str,
    reason: &str,
) -> Result<Merged, String> {
    let owner = owner.ok_or_else(|| NO_OWNER.to_owned())?;
    world.quarantine(test, subtests, owner, head, reason)
}

/// How many times a run the builder never took is sent again, two minutes
/// apart, before the round leaves it for the next.
const SENDS: u32 = 15;

/// How many times a test fails at a commit, and passes not once, before
/// it counts as broken there.
const FAILURES: usize = 2;

/// How many runs of a test at a commit may be stopped before they end,
/// for running too long or going silent, before the net leaves the test
/// there: a builder that hangs on it would hang again.
const STALLS: usize = 2;

/// How many VM tests run at once: the room three VM builders have for
/// them, at nix-offload's `VM_ROOM` each. The net's runs go as bulk, which
/// every other run goes before, so taking the room costs a session's run
/// nothing. On 6 November a round of 33 tests, about ten minutes each,
/// took 85 minutes at four at once, filling only the first of six VM
/// builders and sending every run without a wait, while 13 merges landed
/// behind it untested; at twelve, a round lasts about as long as its
/// longest test. A machine with less room says another count in the
/// net's environment (`take_count`).
pub const AT_ONCE: usize = 12;

/// The variable a machine sets in the net's environment to run another
/// count of VM tests at once than `AT_ONCE`. On 5 December the net shared
/// a machine with a gate and a train: each run opens connections to the
/// machine's nix store, which took 64, and twelve runs with their
/// searches beside them went past it, while the count could only change
/// with a new build.
pub const AT_ONCE_SAID: &str = "MERGE_NET_AT_ONCE";

/// The most a machine may say: four times `AT_ONCE`. A count past it
/// is a slip, as 120 for 12. It was twice `AT_ONCE`, six builders'
/// room, until 8 December: a room of 96 cores then ran 24 at a load
/// mean of 33, its rounds bound by how many tests went at once, and 32
/// was to be tried, which the net cut to 24.
const AT_MOST: usize = 48;

/// The most of the net's count that its searches take. Past it only
/// the round and the quick look beside it grow with the count: each
/// run opens a connection to the machine's nix store, a sandbox's door
/// to it takes 256 callers (`modules/nix-daemon/nixos.nix`), and a run
/// the door shuts out ends a search with nobody blamed. Searches at 32
/// would make the most a machine may see 280, and at 48, 458;
/// held to this, it is 222 and 254.
const SEARCHED: usize = 24;

/// The room the searches take of a net that runs `count` at once.
const fn searched(count: usize) -> usize {
    if count > SEARCHED { SEARCHED } else { count }
}

/// Take the count the net's environment says, once, as the net starts:
/// `state` carries it to everything that runs by it, and the net's log
/// and `merge-net status` say the count `state` then carries, so neither
/// can say one count while the net runs another. A count the net can't
/// keep runs the nearest it can, with a line saying why. It doesn't stop
/// the net: its unit starts it again each minute, so a refusal would
/// leave main unwatched with nothing in the net's log to say so.
pub fn take_count(state: &mut State) {
    let (count, wrong) = counted(std::env::var_os(AT_ONCE_SAID).as_deref());
    state.at_once = count;
    count_told(state, wrong.as_deref());
}

/// Say in the net's log how many VM tests `state` runs at once in a round
/// and the most runs a machine may then see at once, and before it what
/// was `wrong` with the count its environment said; and write both down
/// for `merge-net status`, since the log says them once, as a net starts,
/// and a net runs for days.
fn count_told(state: &State, wrong: Option<&str>) {
    let count = state.at_once;
    if let Some(wrong) = wrong {
        state.say(&format!(
            "{wrong}, so the net runs {count}: say a count from {SPLITS} to {AT_MOST} and start \
             its unit again to change it"
        ));
    }
    state.say(&format!(
        "runs {count} VM tests at once in a round, and up to {} runs at once with the quick \
         look, the searches and what settles beside it",
        most(count)
    ));
    if let Err(error) = state.set_count(wrong) {
        state.say(&format!(
            "couldn't write the count down for status: {error}"
        ));
    }
}

/// The count `said` names, and what was wrong with it where the net can't
/// keep it. Nothing said is `AT_ONCE`, and so is only space, as a unit
/// says to take a count back, though that is said, since an empty value
/// is also what a count that was never filled in leaves. A count under
/// `SPLITS`, which a search's step tries at once whatever the room, is
/// `SPLITS`, the least the net keeps, and more than was said. One over
/// `AT_MOST` is `AT_MOST`, still under what was said. What is no number
/// is `SPLITS`: nobody can say what was meant.
fn counted(said: Option<&std::ffi::OsStr>) -> (usize, Option<String>) {
    let Some(said) = said else {
        return (AT_ONCE, None);
    };
    let Some(said) = said.to_str().map(str::trim) else {
        // Its bytes escaped, so a terminal reading the log acts on none.
        let bytes = said.as_encoded_bytes().escape_ascii();
        let wrong = format!("{AT_ONCE_SAID} is \"{bytes}\", which is no count");
        return (SPLITS, Some(wrong));
    };
    if said.is_empty() {
        return (AT_ONCE, Some(format!("{AT_ONCE_SAID} is set to nothing")));
    }
    match said.parse::<usize>() {
        Ok(count) if count < SPLITS => {
            let wrong = format!(
                "{AT_ONCE_SAID} is {count}, under the {SPLITS} merges one step of a search tries \
                 at once"
            );
            (SPLITS, Some(wrong))
        }
        Ok(count) if count > AT_MOST => {
            let wrong = format!("{AT_ONCE_SAID} is {count}, over the {AT_MOST} the net takes");
            (AT_MOST, Some(wrong))
        }
        Ok(count) => (count, None),
        Err(error) => {
            let wrong = format!("{AT_ONCE_SAID} is {said:?}, which is no count: {error}");
            (SPLITS, Some(wrong))
        }
    }
}

/// The most runs a machine may see at once from a net whose rounds run
/// `count` VM tests at once, for a machine to size against: the round's
/// `count`, as many again for the quick look beside it, the searches',
/// and what settles beside them. A search's step tries the merges
/// `Settler::splits` gives it, `FAILURES` runs to a merge, and keeps them
/// until its slowest ends, so searches that start one after another take
/// `count` or `SEARCHED` where that is less, then half of it, then a
/// third, each at least `SPLITS`; each
/// also asks main's newest head beside its first step, as one search
/// waiting for room does (`ASKS`). A flaky test's listing runs `FAILURES`
/// more, a held test's run and a Mac's comparison one each, and the
/// tests that run behind their rounds `trailing::AT_ONCE`, which a
/// round of more tests than `count` has beside it from its start. On
/// 5 December the count was said to buy four times itself, which holds
/// for no count: three buys 28.
fn most(count: usize) -> usize {
    let room = searched(count);
    let searches = searches_in(count);
    let merges: usize = (1..=searches)
        .map(|under_way| (room / under_way).max(SPLITS))
        .sum();
    let alone = FAILURES * settling::ASKS + FAILURES + 2 + trailing::AT_ONCE;
    2 * count + FAILURES * (merges + searches) + alone
}

/// How many merges a bisect tries at once, spread evenly over what's left,
/// so each step leaves a quarter of it rather than a half. A step waits on
/// its slowest merge, and one that fails runs twice in a row, so halving a
/// hundred merges took seven steps of up to two VM runs each, hours in
/// which main stayed broken; by quarters it takes four. Its runs go as
/// bulk, so they take no room another session's run is waiting for. It is
/// the least a step tries: a search alone takes the room `at_once` names,
/// shared with the others under way (`Settler::splits`).
const SPLITS: usize = 3;

/// How many failed tests' searches run side by side, each trying at least
/// `SPLITS` merges a step, so together they fill the room the net's count
/// names (`State::at_once`), or the most of it they take (`SEARCHED`):
/// as many as get `SPLITS` merges a step each, and one at least. On 9
/// November a round's failures were searched one
/// after another, about an hour each, and the round at 7b2252da was three
/// hours old with four still to search.
const fn searches_in(room: usize) -> usize {
    let searches = searched(room) / SPLITS;
    if searches == 0 { 1 } else { searches }
}

/// What changed-checks named between two heads.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Changed {
    /// The checks added or changed, VM tests and the rest.
    pub moved: Vec<String>,
    /// The checks that no longer evaluate.
    pub broken: Vec<String>,
}

impl Changed {
    /// Read changed-checks' lines, `kind name` each.
    pub fn parse(said: &str) -> Self {
        let mut changed = Self::default();
        for line in said.lines() {
            let mut words = line.split_whitespace();
            match (words.next(), words.next()) {
                (Some("added" | "changed"), Some(name)) => changed.moved.push(name.to_owned()),
                (Some("broken"), Some(name)) => changed.broken.push(name.to_owned()),
                _ => {}
            }
        }
        changed
    }

    /// The VM tests among those that moved.
    pub fn vm_tests(&self) -> Vec<String> {
        self.moved
            .iter()
            .filter(|name| name.starts_with("vm-"))
            .cloned()
            .collect()
    }

    /// Every check that moved, the others before the VM tests, which take
    /// minutes each where the others take seconds, so a broken one is
    /// found before the round's VM tests fill the builders.
    pub fn checks(&self) -> Vec<String> {
        let (tests, others): (Vec<String>, Vec<String>) = self
            .moved
            .iter()
            .cloned()
            .partition(|name| name.starts_with("vm-"));
        others.into_iter().chain(tests).collect()
    }
}

/// A merge that broke a test, and what its owner is told of it.
#[derive(Debug, Clone)]
pub struct Bad {
    pub commit: String,
    pub pr: Option<u64>,
    pub test: String,
    pub log: String,
}

/// A change the net made and merged on main.
#[derive(Debug, Clone)]
pub struct Merged {
    pub pr: u64,
}

/// What the round asks of git, nix and GitHub.
pub trait World: Sync {
    /// Why nothing may start now, if something says so: a pause, or a
    /// hold on the whole machine, and who it's from.
    fn held(&self) -> Option<Held>;
    /// Fetch main and give its head.
    fn head(&self) -> Result<String, String>;
    /// Main's head as it was last fetched, without asking the remote.
    fn fetched(&self) -> Option<String>;
    /// The first-parent commits after `base` up to `head`, oldest first.
    fn merges(&self, base: &str, head: &str) -> Result<Vec<String>, String>;
    /// Whether `head` comes before `commit` on main's line, so holds
    /// nothing `commit` brought.
    fn before(&self, head: &str, commit: &str) -> Result<bool, String>;
    /// A commit's subject line.
    fn subject(&self, commit: &str) -> String;
    /// A commit's first parent: main as it was before the merge.
    fn parent(&self, commit: &str) -> Result<String, String>;
    /// What changed-checks names between `base` and `head`.
    fn changed(&self, base: &str, head: &str) -> Result<Changed, String>;
    /// Whether `merge` merged a head whose gate skipped a Mac's comparison
    /// (`macs.rs`).
    fn mac_skipped(&self, merge: &str) -> bool;
    /// The files main moved after `base` up to `head` that a Mac's
    /// checks read, by their names (`macs::reads`).
    fn mac_reads(&self, base: &str, head: &str) -> Result<Vec<String>, String>;
    /// Whether any file under `folder` differs between `base` and `head`.
    fn moved_under(&self, base: &str, head: &str, folder: &str) -> Result<bool, String>;
    /// The text of the file at `path` as `commit` holds it, none where
    /// it holds no such file.
    fn text_at(&self, commit: &str, path: &str) -> Result<Option<String>, String>;
    /// Which of `checks` `commit` has no check of, asked of a builder
    /// once for them all.
    fn lacking(&self, commit: &str, checks: &[String]) -> Result<Vec<String>, String>;
    /// Whether `commit` has the check at all.
    fn has_check(&self, commit: &str, check: &str) -> Result<bool, String>;
    /// The derivation a check builds at a commit, which names everything
    /// it runs.
    fn drv(&self, commit: &str, check: &str) -> Result<String, String>;
    /// Build a check at a commit, its log written to `log`, and give its
    /// exit, none when it was stopped. A Mac's comparison gives `UNSENT`
    /// when no Mac took it and `UNCOMPARED` when it compared nothing.
    fn build(&self, commit: &str, check: &str, log: &Path) -> Option<i32>;
    /// The tests quarantined whole at `head`.
    fn quarantined(&self, head: &str) -> Vec<String>;
    /// The subtests of `test` quarantined at `head`, none when it's listed
    /// whole or not at all.
    fn listed_subtests(&self, head: &str, test: &str) -> BTreeSet<String>;
    /// The PR whose merge, at or before `head`, last took off the
    /// quarantine list what fails in `test` now, the `failing` subtests or
    /// where none are named the test, if one did.
    fn unlisted_by(&self, test: &str, failing: &BTreeSet<String>, head: &str) -> Option<u64>;
    /// Put a flaky test on the quarantine list through a merged PR,
    /// excusing only `subtests` of it where any are named.
    fn quarantine(
        &self,
        test: &str,
        subtests: &BTreeSet<String>,
        owner: u64,
        commit: &str,
        reason: &str,
    ) -> Result<Merged, String>;
    /// Whether the machine already runs `commit`, false when that can't be
    /// told, so a hold stands.
    fn runs(&self, commit: &str) -> bool;
    /// Wait this many seconds.
    fn wait(&self, seconds: u64);
    /// Stop the runs of `check` at `commit` under way, and any begun until
    /// `keep_runs`, since nothing needs what they'd find: each ends as
    /// stopped.
    fn drop_runs(&self, commit: &str, check: &str);
    /// Let runs of `check` at `commit` go on again after `drop_runs`.
    fn keep_runs(&self, commit: &str, check: &str);
    /// Whether runs of `check` at `commit` are dropped now.
    fn dropped(&self, commit: &str, check: &str) -> bool;
    /// Whether another build of the net is installed, so this one hands
    /// over to it once its round ends.
    fn superseded(&self) -> bool;
    /// The tests with a pass at `commit` counted from another machine,
    /// each with the machine (`elsewhere.rs`).
    fn elsewhere(&self, commit: &str) -> Vec<(String, String)>;
    /// Whether the whole of `check` goes to another machine, where the
    /// plan sends it (`elsewhere.rs`). A round starts such a test ahead
    /// of its longest (`longest_first`).
    fn sent_away(&self, check: &str) -> bool;
    /// How many more tests a round runs at once than its own count,
    /// since other machines take that many where the plan sends every
    /// test of a kind (`elsewhere.rs`): none where it doesn't. What
    /// such a round builds here keeps to its count all the same
    /// (`attempt_all`).
    fn widen(&self) -> usize {
        0
    }
    /// Whether the last failure of the whole of `check` at `commit` was
    /// made on another machine and counted there (`elsewhere.rs`). Its
    /// second run is whole and goes there too, alone.
    fn failed_away(&self, commit: &str, check: &str) -> bool {
        let _ = (commit, check);
        false
    }
}

/// How a test ended at a commit, over every run of it there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    /// Failed, then passed, at the same commit.
    Flaky,
    /// Failed twice at the same commit.
    Failed,
    /// The builder never took it, or a run that would confirm a failure
    /// or a stall waits out a rest first (`Confirming::AfterARest`).
    Unsent,
    /// Stopped twice at the same commit before it ended, so it says
    /// nothing of the merge.
    Stalled,
}

/// What a round came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Round {
    /// Nothing new to look at, or held.
    Idle,
    /// Every test the head changed passed, so it's the next base.
    Passed(String),
    /// A test failed for real at the head.
    Failed(String),
    /// Some test wasn't taken, so the head is looked at again.
    Unfinished(String),
}

/// Run `check` at `commit` until it has passed or failed twice there,
/// counting the runs it had before. A run stopped before it ended counts
/// towards neither, and two of them at a commit leave the test there.
/// A second failure is first looked for on the subtests the first failed
/// in alone (`confirmed_apart`). Runs of it there already going, for a
/// round or a search, are waited for and counted rather than run again
/// beside them.
pub fn attempt(world: &dyn World, state: &State, commit: &str, check: &str) -> Outcome {
    attempt_confirming(world, state, commit, check, Confirming::AtOnce)
}

/// When a run that would confirm a failure or a stall goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confirming {
    /// In the same attempt, for whoever needs the answer now.
    AtOnce,
    /// In a later attempt, the first ending `Unsent`, for a merge that has
    /// landed and can wait out a rest: run at once, it would fall in the
    /// same outage as the first, which no list of the network's words
    /// names whole.
    AfterARest,
}

/// `attempt`, its confirming run going as `confirming` says.
pub fn attempt_confirming(
    world: &dyn World,
    state: &State,
    commit: &str,
    check: &str,
    confirming: Confirming,
) -> Outcome {
    let turn = state.turn(commit, check);
    let _turn = turn
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    attempt_in_turn(world, state, commit, check, confirming)
}

/// `attempt_confirming`, by one holding the turn of `check` at `commit`.
fn attempt_in_turn(
    world: &dyn World,
    state: &State,
    commit: &str,
    check: &str,
    confirming: Confirming,
) -> Outcome {
    let before = state.runs(commit, check);
    let mut failures = before.iter().filter(|ran| **ran == Ran::Failed).count();
    let mut stalls = before.iter().filter(|ran| **ran == Ran::Stalled).count();
    if before.contains(&Ran::Passed) {
        return if failures > 0 {
            Outcome::Flaky
        } else {
            Outcome::Passed
        };
    }
    let mut apart_tried = false;
    while failures < FAILURES {
        if stalls >= STALLS {
            return Outcome::Stalled;
        }
        if failures + 1 == FAILURES && !apart_tried {
            apart_tried = true;
            match confirmed_apart(world, state, commit, check) {
                None => return Outcome::Unsent,
                Some(true) => {
                    failures += 1;
                    continue;
                }
                Some(false) => {}
            }
        }
        // Every run before was a failure, so the next is one past them; a
        // stall's log is the next run's to write over.
        let Some(ran) = run_once(world, state, commit, check, failures + 1) else {
            return Outcome::Unsent;
        };
        if ran == Ran::Passed {
            return if failures > 0 {
                Outcome::Flaky
            } else {
                Outcome::Passed
            };
        }
        if ran == Ran::Stalled {
            stalls += 1;
            state.say(&format!(
                "{check} stalled at {} ({stalls} of {STALLS}): it was stopped before it ended, \
                 so it isn't counted as a failure",
                short(commit)
            ));
        } else {
            failures += 1;
            state.say(&format!(
                "{check} failed at {} ({failures} of 2)",
                short(commit)
            ));
        }
        if confirming == Confirming::AfterARest && failures < FAILURES && stalls < STALLS {
            return Outcome::Unsent;
        }
    }
    Outcome::Failed
}

/// Run `check` once at `commit`, its log numbered `run`, sending it again
/// while no builder takes it, and record how it ended; none when no
/// builder ever took it.
fn run_once(
    world: &dyn World,
    state: &State,
    commit: &str,
    check: &str,
    run: usize,
) -> Option<Ran> {
    let log = state.log(commit, check, u32::try_from(run).unwrap_or(0));
    let mut sends = 0;
    let (code, took, wrote_from) = loop {
        let began = begun();
        let wrote_from = built::length(&log);
        let code = world.build(commit, check, &log);
        // A run stopped because nothing needs it now is no outcome, and no
        // stall: the test ran fine as far as it went. Nor is one a hold
        // kept from starting.
        if world.dropped(commit, check) || code == Some(UNSTARTED) {
            return None;
        }
        if code == Some(UNCOMPARED) {
            state.say(&format!(
                "{check} at {} compared nothing; {} says why",
                short(commit),
                log.display()
            ));
            return None;
        }
        if code != Some(UNSENT) {
            break (code, ran_for(began), wrote_from);
        }
        sends += 1;
        if sends >= SENDS {
            state.say(&format!("no builder took {check} at {}", short(commit)));
            return None;
        }
        world.wait(120);
    };
    over::began(state, commit, (check, run), wrote_from);
    let ran = match code {
        Some(0) => Ran::Passed,
        Some(_) if excused(world, state, commit, check, &log) => Ran::Passed,
        Some(_) => Ran::Failed,
        None => Ran::Stalled,
    };
    // A pass that built nothing says nothing of how long its check
    // runs (`built.rs`), and is said, so that words nix changes show
    // in the net's log the day they do.
    let kept = if code == Some(0) && built::nothing(&log, wrote_from, took) {
        state.say(&format!(
            "{check} passed at {} having built nothing, so it says nothing of how long it runs",
            short(commit)
        ));
        state.record_unbuilt(commit, check, &log, took)
    } else {
        state.record(commit, check, ran, code, &log, took)
    };
    if let Err(why) = kept {
        state.say(&why);
    }
    Some(ran)
}

/// Whether `check`'s last failure at `commit` is confirmed by running the
/// subtests it failed in alone, as a search's steps do, and failing again:
/// none when nothing needs it now. On 14 November the second whole run of
/// vm-desktop-launcher-waits-on-joel took 630 s before its search began,
/// where its failed subtest alone takes about 45. What this can't confirm,
/// a narrowed check, a run naming no subtest, one that passes alone or
/// can't be built or selected, is left to a whole run, so a flake is still
/// told from a break only by the whole test passing.
fn confirmed_apart(world: &dyn World, state: &State, commit: &str, check: &str) -> Option<bool> {
    // A Mac's comparison is its changed checks against a base, which no
    // subtest narrows: a narrowed name would reach the Mac as a base git
    // can't read, and fail for that, so only a second whole run confirms it.
    if !subtests::subtests_of(check).is_empty() || crate::macs::base_of(check).is_some() {
        return Some(false);
    }
    // A failure another machine made is confirmed by the whole test on a
    // machine to itself (`elsewhere/second.rs`): its subtests alone are
    // built here, beside the round, which is what the first run wasn't.
    if world.failed_away(commit, check) {
        return Some(false);
    }
    let listed = world
        .fetched()
        .map(|newest| world.listed_subtests(&newest, check))
        .unwrap_or_default();
    let first = state.log(commit, check, 1);
    let failed = &subtests::failed_in(crate::world::lines_of(&first)) - &listed;
    let narrowed = subtests::narrowed(check, &[failed]);
    if narrowed == check {
        return Some(false);
    }
    // The run is logged as the whole test's second, where a search reads
    // which subtests failed in both, and a whole run writes over it.
    let log = state.log(commit, check, 2);
    let began = begun();
    let code = world.build(commit, &narrowed, &log);
    if world.dropped(commit, check) || code == Some(UNSTARTED) {
        return None;
    }
    let lines: Vec<String> = crate::world::lines_of(&log).collect();
    // One no builder took, or that compared nothing, didn't fail: it's
    // left to a whole run, which rests it rather than telling the merge.
    let failed = matches!(code, Some(code) if code != 0 && code != UNSENT && code != UNCOMPARED)
        && !subtests::none_selected(&lines)
        && !subtests::unbuildable(&lines);
    if !failed {
        // Kept as the subtests' pass, so a search on them needn't begin
        // where they already passed alone (`narrowed_at`).
        if code == Some(0)
            && let Err(why) =
                state.record(commit, &narrowed, Ran::Passed, code, &log, ran_for(began))
        {
            state.say(&why);
        }
        state.say(&format!(
            "{check} didn't fail again at {} on {} alone, so it runs whole",
            short(commit),
            subtests::subtests_of(&narrowed).join(", ")
        ));
        return Some(false);
    }
    let took = ran_for(began);
    // Kept for the subtests too, so a search on them that blames this
    // commit needn't run them here again (`alone_at_head`).
    for kept in [check, narrowed.as_str()] {
        if let Err(why) = state.record(commit, kept, Ran::Failed, code, &log, took) {
            state.say(&why);
        }
    }
    state.say(&format!(
        "{check} failed at {} (2 of 2), on {} alone",
        short(commit),
        subtests::subtests_of(&narrowed).join(", ")
    ));
    Some(true)
}

/// Whether a failed run of `check` at `commit`, its log at `log`, failed
/// only in subtests main's list names for its test, so it counts as
/// passed and what follows a pass follows (quarantine.rs). The list is
/// main's as last fetched, which its owners keep, rather than the
/// commit's: a search runs at commits from before an entry was written.
fn excused(world: &dyn World, state: &State, commit: &str, check: &str, log: &Path) -> bool {
    let Some(newest) = world.fetched() else {
        return false;
    };
    let test = subtests::whole(check);
    let listed = world.listed_subtests(&newest, test);
    let failing = subtests::failed_in(crate::world::lines_of(log));
    if !crate::quarantine::excuses(&listed, &failing) {
        return false;
    }
    state.say(&format!(
        "{check} failed at {} only in subtests main lists as quarantined ({}), so it counts \
         as passed",
        short(commit),
        failing.into_iter().collect::<Vec<_>>().join(", ")
    ));
    true
}

/// The subtests that failed in `test`'s runs at `commit`, which the net
/// lists it by when it quarantines it: none where no run's log names one,
/// and then the whole test is listed.
fn failing_at(state: &State, commit: &str, test: &str) -> BTreeSet<String> {
    (1..=FAILURES)
        .filter_map(|run| u32::try_from(run).ok())
        .flat_map(|run| subtests::failed_in(crate::world::lines_of(&state.log(commit, test, run))))
        .collect()
}

/// Whether each failed run of `check` at `commit` ran to pytest's end and
/// failed only in subtests other than `aimed`, those failing at a search's
/// head, so it fails there for something else than what broke the head.
/// On 14 November #4404 was blamed for vm-desktop-launcher-finds-sessions
/// failing at the head in
/// `test_quickshell_warned_of_nothing_it_drew_all_along`, from two runs
/// at #4404 where a slow kitty failed another subtest; that one passed in
/// each, and #4429 had broken it. A run cut
/// off before its end says nothing of the subtests it never ran.
fn failed_otherwise(state: &State, commit: &str, check: &str, aimed: &BTreeSet<String>) -> bool {
    !aimed.is_empty()
        && (1..=FAILURES)
            .filter_map(|run| u32::try_from(run).ok())
            .all(|run| {
                let lines: Vec<String> =
                    crate::world::lines_of(&state.log(commit, check, run)).collect();
                let failed = subtests::failed_in(&lines);
                subtests::finished(&lines) && !failed.is_empty() && failed.is_disjoint(aimed)
            })
}

/// The subtests main lists `test` by as quarantined, as last fetched.
fn listed_subtests_of(world: &dyn World, test: &str) -> BTreeSet<String> {
    world
        .fetched()
        .map(|newest| world.listed_subtests(&newest, test))
        .unwrap_or_default()
}

/// The subtests a search for `test` at `head` looks for the break of:
/// those `narrowed` names, or where it runs the whole test, every one that
/// failed in a run there and main doesn't list.
fn aimed_at(
    state: &State,
    head: &str,
    test: &str,
    narrowed: &str,
    listed: &BTreeSet<String>,
) -> BTreeSet<String> {
    if narrowed == test {
        &failing_at(state, head, test) - listed
    } else {
        subtests::subtests_of(narrowed)
            .into_iter()
            .map(str::to_owned)
            .collect()
    }
}

/// Like `attempt`, but every run still needed to call `check` broken at
/// `commit` starts at once, for a search and a fix-forward check, where
/// a failure is likely and the search waits on it. A failure is then
/// confirmed in one run's time rather than two in a row, which on
/// 7 November was about five minutes of each step; the cost is a run
/// beside the first where the first passes. A stall leaves the rest to
/// `attempt`, one at a time.
fn attempt_together(world: &dyn World, state: &State, commit: &str, check: &str) -> Outcome {
    let turn = state.turn(commit, check);
    let _turn = turn
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let before = state.runs(commit, check);
    let failures = before.iter().filter(|ran| **ran == Ran::Failed).count();
    if !before.contains(&Ran::Passed) && failures + 1 < FAILURES {
        let ended: Vec<Option<Ran>> = std::thread::scope(|scope| {
            let runs: Vec<_> = (failures + 1..=FAILURES)
                .map(|run| scope.spawn(move || run_once(world, state, commit, check, run)))
                .collect();
            runs.into_iter()
                .map(|run| run.join().unwrap_or(None))
                .collect()
        });
        if ended.contains(&None) {
            return Outcome::Unsent;
        }
        let failed = ended
            .iter()
            .filter(|ran| **ran == Some(Ran::Failed))
            .count();
        state.say(&format!(
            "{check} failed {failed} of the {} runs at once at {}",
            ended.len(),
            short(commit)
        ));
    }
    attempt_in_turn(world, state, commit, check, Confirming::AtOnce)
}

/// Run each check at `commit`, `at_once` at a time, those another machine
/// takes first and then the longest (`longest_first`), and
/// give each outcome in the order asked. `then` hears each outcome the moment its check
/// ends, on the thread that ran it, while the others still run.
pub fn attempt_all(
    world: &dyn World,
    state: &State,
    commit: &str,
    checks: &[String],
    then: &(dyn Fn(&str, Outcome) + Sync),
) -> Vec<Outcome> {
    let next = Mutex::new(0_usize);
    let order = longest_first(checks, &state.lasted(), &|check| world.sent_away(check));
    let outcomes = Mutex::new(vec![Outcome::Unsent; checks.len()]);
    // As many more as other machines take at once: a test waiting on
    // one of them costs this machine nothing. What such a round builds
    // here keeps to its own count, by a gate made here and so the
    // round's alone: nothing asked or read after these lines widens or
    // narrows it, and no thread but the round's waits at it.
    let wide = world.widen();
    let held = (wide > 0).then(|| crate::elsewhere::gate::Round::of(state.at_once));
    std::thread::scope(|scope| {
        for _ in 0..(state.at_once + wide).min(checks.len()) {
            scope.spawn(|| {
                if let Some(round) = &held {
                    crate::elsewhere::gate::held_by(round);
                }
                loop {
                    let nth = {
                        let mut next = next
                            .lock()
                            .unwrap_or_else(std::sync::PoisonError::into_inner);
                        let nth = *next;
                        *next += 1;
                        nth
                    };
                    let Some(&index) = order.get(nth) else {
                        break;
                    };
                    let check = &checks[index];
                    // A held net starts nothing more. A replaced one runs
                    // on and hands over after its round (`rounds`): on 15
                    // November stopping for a new build sent nothing at
                    // 25cc40362bf1 from about 08:25 to 09:03, while core's
                    // merges each took a new build. One that must take over
                    // sooner than a round's end is a restart away.
                    if world.held().is_some() {
                        continue;
                    }
                    let outcome = attempt(world, state, commit, check);
                    then(check, outcome);
                    outcomes
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)[index] = outcome;
                }
            });
        }
    });
    outcomes
        .into_inner()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Find the merge among `merges` (oldest first, the last failing `check`)
/// that broke it, the commit before the first being where it passed. A
/// commit without the check counts as passing it, so what it finds is
/// checked by `before` before it's blamed. None when a run wasn't taken, so it
/// can't be told, or when `go_on`, asked before each step after the first,
/// says to stop. Each step tries as many merges as `splits` says then.
/// A merge failing only in other subtests than `aimed`, those failing at
/// the head, counts as passing (`failed_otherwise`).
pub fn bisect(
    world: &dyn World,
    state: &State,
    merges: &[String],
    check: &str,
    aimed: &BTreeSet<String>,
    go_on: &dyn Fn() -> bool,
    splits: &dyn Fn() -> usize,
) -> Option<String> {
    // `good` is how many of the merges are known to pass, `bad` the index
    // of the first known to fail.
    let (mut good, mut bad) = known(state, merges, check, aimed)?;
    let mut first = true;
    while good < bad {
        if !std::mem::take(&mut first) && !go_on() {
            return None;
        }
        let tried = spread(good, bad, splits());
        let passed = step(world, state, merges, check, aimed, &tried)?;
        // The first merge tried that fails is where it may have broken, and
        // the last before it to pass is past where it can have. A pass after
        // a failure tells nothing, since the failure already bounds it, and
        // a run there may have been stopped for that.
        if let Some(first) = passed.iter().position(|ok| *ok == Some(false)) {
            bad = tried[first];
        }
        if let Some(&last) = tried
            .iter()
            .zip(&passed)
            .rev()
            .find(|&(&index, &ok)| ok == Some(true) && index < bad)
            .map(|(index, _)| index)
        {
            good = last + 1;
        }
    }
    merges.get(bad).cloned()
}

/// Whether `check` passes at each of the `tried` merges, run side by side,
/// none where a run past the first failure was stopped. Once a merge fails,
/// those after it can't move where the step finds it broke, so their runs
/// are stopped rather than waited for: on 14 November a step's runs at
/// four merges past the failure ran 12 minutes longer on crowded builders
/// before vm-desktop-says-what-happens' search could go on. None when a
/// run before the first failure wasn't taken or couldn't be told.
fn step(
    world: &dyn World,
    state: &State,
    merges: &[String],
    check: &str,
    aimed: &BTreeSet<String>,
    tried: &[usize],
) -> Option<Vec<Option<bool>>> {
    let (told, heard) = std::sync::mpsc::channel();
    let (passed, dropped) = std::thread::scope(|scope| {
        for (nth, &index) in tried.iter().enumerate() {
            let told = told.clone();
            scope.spawn(move || {
                let _ = told.send((nth, passes(world, state, &merges[index], check, aimed)));
            });
        }
        drop(told);
        let mut passed = vec![None; tried.len()];
        let mut dropped = vec![false; tried.len()];
        for (nth, ok) in heard {
            passed[nth] = ok;
            if ok != Some(false) {
                continue;
            }
            let later = tried
                .iter()
                .zip(&passed)
                .zip(dropped.iter_mut())
                .skip(nth + 1);
            for ((&index, ran), stopped) in later {
                if ran.is_none() && !*stopped {
                    world.drop_runs(&merges[index], check);
                    *stopped = true;
                }
            }
        }
        (passed, dropped)
    });
    for (&index, _) in tried.iter().zip(&dropped).filter(|(_, stopped)| **stopped) {
        world.keep_runs(&merges[index], check);
    }
    let first_failure = passed
        .iter()
        .position(|ok| *ok == Some(false))
        .unwrap_or(tried.len());
    passed[..first_failure]
        .iter()
        .all(Option::is_some)
        .then_some(passed)
}

/// Up to `splits` indices between `good` and `bad`, spread evenly and each
/// one different: one is the middle, as a bisect's halving takes it.
fn spread(good: usize, bad: usize, splits: usize) -> Vec<usize> {
    let left = bad - good;
    let tried = splits.min(left);
    (1..=tried)
        .map(|nth| good + left * nth / (tried + 1))
        .collect()
}

/// Whether `check` passes at `commit` for a bisect, a commit without it
/// passing, as does one failing only in other subtests than `aimed`; None
/// when a run wasn't taken or it couldn't be told.
fn passes(
    world: &dyn World,
    state: &State,
    commit: &str,
    check: &str,
    aimed: &BTreeSet<String>,
) -> Option<bool> {
    match world.has_check(commit, check) {
        Ok(false) => Some(true),
        Ok(true) => match attempt_together(world, state, commit, check) {
            Outcome::Passed | Outcome::Flaky => Some(true),
            Outcome::Failed if over::as_before(state, commit, check, aimed) => Some(true),
            Outcome::Failed if failed_otherwise(state, commit, check, aimed) => {
                state.say(&format!(
                    "{check} failed at {} only in {}, none of what it fails in at the head \
                     ({}), so it counts as passed there for this search",
                    short(commit),
                    failing_at(state, commit, check)
                        .into_iter()
                        .collect::<Vec<_>>()
                        .join(", "),
                    aimed.iter().cloned().collect::<Vec<_>>().join(", ")
                ));
                Some(true)
            }
            Outcome::Failed => Some(false),
            Outcome::Unsent | Outcome::Stalled => None,
        },
        Err(why) => {
            state.say(&format!(
                "couldn't tell whether {} has {check}: {why}",
                short(commit)
            ));
            None
        }
    }
}

/// Where a bisect over `merges` starts: just after the last merge where
/// `check` is recorded passing, and at the first after that recorded
/// failing twice, or else the last merge. A test that passed at a merge and
/// fails at one before it now fails for something no merge did, such as the
/// date, and searching the merges before the pass would blame one of them.
fn known(
    state: &State,
    merges: &[String],
    check: &str,
    aimed: &BTreeSet<String>,
) -> Option<(usize, usize)> {
    let last = merges.len().checked_sub(1)?;
    let runs: Vec<Vec<Ran>> = merges
        .iter()
        .map(|commit| state.runs(commit, check))
        .collect();
    // A pass of the whole test at a commit is a pass of any of its subtests.
    let whole = subtests::whole(check);
    let good = runs
        .iter()
        .zip(merges)
        .rposition(|(ran, commit)| {
            ran.contains(&Ran::Passed)
                || (whole != check && state.runs(commit, whole).contains(&Ran::Passed))
        })
        .map_or(0, |index| (index + 1).min(last));
    let bad = (good..=last)
        .find(|&index| {
            runs[index]
                .iter()
                .filter(|&&ran| ran == Ran::Failed)
                .count()
                >= FAILURES
                && !failed_otherwise(state, &merges[index], check, aimed)
                && !over::as_before(state, &merges[index], check, aimed)
        })
        .unwrap_or(last);
    Some((good, bad))
}

/// How a test did just before the merge a bisect found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Before {
    Passed,
    Failed,
    /// The check didn't exist before it.
    Absent,
    /// The merge didn't change the check, so it can't have broken it.
    Unchanged,
    Unsent,
}

/// How `check` did at the first parent of `commit`, the merge a bisect
/// found, before it's blamed: the bisect counts its start as passing
/// without a run there, and a commit without the check as passing it, so
/// a test failing since before the start, or a split that only moved a
/// failing case under a new name, would otherwise be blamed on a good
/// merge. So would one that began failing for something outside the code,
/// such as the date, at every commit after its last pass: the bisect then
/// finds the merge just after that pass, which changed nothing it runs.
fn before(
    world: &dyn World,
    state: &State,
    commit: &str,
    check: &str,
    aimed: &BTreeSet<String>,
) -> Result<Before, String> {
    let parent = world.parent(commit)?;
    if !world.has_check(&parent, check)? {
        return Ok(Before::Absent);
    }
    // Only the one test is compared: changed-checks would evaluate every
    // check at both commits, which on 5 November took the laptop over an
    // hour while the round waited.
    if world.drv(&parent, check)? == world.drv(commit, check)? {
        return Ok(Before::Unchanged);
    }
    Ok(match attempt(world, state, &parent, check) {
        Outcome::Passed | Outcome::Flaky => Before::Passed,
        Outcome::Failed if failed_otherwise(state, &parent, check, aimed) => Before::Passed,
        Outcome::Failed if over::as_before(state, &parent, check, aimed) => Before::Passed,
        Outcome::Failed => Before::Failed,
        Outcome::Unsent | Outcome::Stalled => Before::Unsent,
    })
}

/// Tell the owner that `test` fails at `commit`, the merge a bisect found,
/// which `before` says didn't break it, and hold nothing.
fn blames_none(
    world: &dyn World,
    state: &State,
    test: &str,
    commit: &str,
    log: &str,
    not_broken_here: Before,
) -> Result<(), String> {
    let (kind, why) = match not_broken_here {
        Before::Absent => (
            "failed-at-birth",
            "the first merge to have it, so it may only have moved a case already failing, \
             as a split does",
        ),
        Before::Unchanged => (
            "failed-unchanged",
            "a merge that didn't change it, so something outside the code broke it, such as \
             the date or the builders",
        ),
        _ => (
            "failed-before",
            "and before it too, so no merge since broke it",
        ),
    };
    // No merge is to blame for a test failing unchanged, so its finding
    // names no owner.
    let owner = (not_broken_here != Before::Unchanged)
        .then(|| pr_of(&world.subject(commit)))
        .flatten();
    state.find(&json!({
        "kind": kind, "test": test, "commit": commit,
        "owner_pr": owner, "log": log, "at": now(),
    }))?;
    state.say(&format!(
        "{test} fails at {}, {why}: nothing is held",
        short(commit)
    ));
    Ok(())
}

/// Whether `test`, failing at `head`, passes at main's newest head, so a
/// fix forward has landed since; if so its owner is told. `commit` is the
/// merge a search found broke it, none before the search. A round and its
/// search take hours while merges keep landing: on 5 November both tests
/// the round at b74ab91b searched for were fixed forward, and the search
/// held the net nine hours behind main. So it is asked beside a search,
/// which it then stops, and again before its merge is held and told,
/// which a fix since makes needless. A newest head that builds the test's very
/// derivation fails it as `head` does, so it isn't run there: on 7 November
/// two such runs took 28 minutes of a search.
///
/// A test that fails one of its runs at the newest head isn't fixed but
/// flaky there, so it is listed, as a round lists one, and still nothing
/// is searched for or held. On 9 November vm-desktop-captures failed
/// both runs at 06483ebf3aea and one of two at the newest head, was taken
/// as fixed forward, and went on failing 7 of 10 runs on sessions' branches.
fn fixed_forward(
    world: &dyn World,
    state: &State,
    head: &str,
    test: &str,
    commit: Option<&str>,
) -> Result<bool, String> {
    let newest = world.head()?;
    if newest == head || same_drv(world, &newest, head, test) {
        return Ok(false);
    }
    let outcome = state.building(|| attempt_together(world, state, &newest, test));
    told_fixed(world, state, head, &newest, test, commit, outcome)
}

/// Whether `outcome`, `test`'s at main's newest head `newest`, says it
/// was fixed forward since failing at `head`, or broken by `commit`; if so
/// its owner is told, and a test flaky there is listed.
fn told_fixed(
    world: &dyn World,
    state: &State,
    head: &str,
    newest: &str,
    test: &str,
    commit: Option<&str>,
    outcome: Outcome,
) -> Result<bool, String> {
    if !matches!(outcome, Outcome::Passed | Outcome::Flaky) {
        return Ok(false);
    }
    let owner = commit.and_then(|commit| pr_of(&world.subject(commit)));
    if outcome == Outcome::Flaky {
        if !state.found("flaky", test, newest)
            && !world.quarantined(newest).contains(&test.to_owned())
        {
            list_flaky(world, state, newest, test, owner)?;
        }
        state.say(&format!(
            "{test} {} at {}, and fails one of two runs at main's newest head {}, so it is \
             flaky there, not broken: nothing is searched for or held",
            if commit.is_some() { "broke" } else { "fails" },
            short(commit.unwrap_or(head)),
            short(newest)
        ));
        return Ok(true);
    }
    // Before a search no merge is known, so the finding names the head it
    // failed at and no owner.
    state.find(&json!({
        "kind": "fixed-forward", "test": test, "commit": commit.unwrap_or(head),
        "owner_pr": owner,
        "fixed_at": newest, "at": now(),
    }))?;
    let what = if commit.is_some() { "broke" } else { "fails" };
    state.say(&format!(
        "{test} {what} at {}, but passes at main's newest head {}, so it was fixed forward: \
         nothing is searched for or held",
        short(commit.unwrap_or(head)),
        short(newest)
    ));
    Ok(true)
}

/// The PR that owns `test` in a round from `base` to `head`: the newest
/// merge in it that moved the test's derivation, or added the test, since
/// that is what the round ran it for. The round's head may have touched
/// nothing of it, as when the net's own quarantine PR was the head.
///
/// A merge that moves the whole system moves every VM test's derivation,
/// so it is passed over when it also moved a test of another family among
/// the round's `tests` (`vm-desktop-*` against `vm-install-*`): on 6
/// November #2048, a change to docs/design.md alone, which the aesthetic
/// skill installs, was named owner of every flaky desktop test. None when
/// no merge since `base` moved it alone. Each merge asks for two
/// derivations, or four, so it's read only for an outcome that names an
/// owner.
pub(crate) fn owner_of(
    world: &dyn World,
    base: &str,
    head: &str,
    test: &str,
    tests: &[String],
) -> Option<u64> {
    owner_read(world, base, head, test, tests).0
}

/// `owner_of`, and the first of what couldn't be read while looking: the
/// merges git couldn't list, a merge whose parent it couldn't read, or a
/// derivation that didn't evaluate at a merge, which leaves that merge
/// unjudged. The watch reads only the owner, as ever.
pub(crate) fn owner_read(
    world: &dyn World,
    base: &str,
    head: &str,
    test: &str,
    tests: &[String],
) -> (Option<u64>, Option<String>) {
    let unread = std::cell::RefCell::new(None);
    let note = |why: String| {
        unread.borrow_mut().get_or_insert(why);
    };
    let other = tests.iter().find(|other| family(other) != family(test));
    let merges = match world.merges(base, head) {
        Ok(merges) => merges,
        Err(why) => return (None, Some(format!("git couldn't list the merges: {why}"))),
    };
    let owner = merges.iter().rev().find_map(|merge| {
        let before = world
            .parent(merge)
            .map_err(|why| {
                note(format!(
                    "git couldn't read {}'s parent: {why}",
                    short(merge)
                ));
            })
            .ok()?;
        let moves = |which: &str| {
            moved(world, merge, &before, which).unwrap_or_else(|why| {
                note(format!(
                    "{which} didn't evaluate at {}: {why}",
                    short(merge)
                ));
                false
            })
        };
        let everything = other.is_some_and(|other| moves(other));
        (moves(test) && !everything)
            .then(|| pr_of(&world.subject(merge)))
            .flatten()
    });
    (owner, unread.into_inner())
}

/// Whether `merge` moved `test`'s derivation from the commit `before` it,
/// or added the test; why not where its derivation at `merge` didn't
/// evaluate. A test `merge` doesn't have, from before it was added, was
/// never moved by it: told as unevaluated, a search that reached a merge
/// that old was said not to have read it.
fn moved(world: &dyn World, merge: &str, before: &str, test: &str) -> Result<bool, String> {
    match (world.drv(merge, test), world.drv(before, test)) {
        (Ok(now), Ok(was)) => Ok(now != was),
        (Ok(_), Err(_)) => Ok(true),
        (Err(why), _) => match world.has_check(merge, test) {
            Ok(false) => Ok(false),
            Ok(true) | Err(_) => Err(why),
        },
    }
}

/// A VM test's family, the words its name opens with: `vm-desktop` for
/// `vm-desktop-opens-and-sets`, whose tests share a machine.
fn family(test: &str) -> &str {
    test.match_indices('-')
        .nth(1)
        .map_or(test, |(at, _)| &test[..at])
}

/// The PR a merge commit's subject names, as GitHub writes it.
pub fn pr_of(subject: &str) -> Option<u64> {
    let rest = subject.strip_prefix("Merge pull request #")?;
    rest.split_whitespace().next()?.parse().ok()
}

/// Whether `test` builds the same derivation at both commits, so it does
/// there what it does here; not when either fails to evaluate.
fn same_drv(world: &dyn World, one: &str, other: &str, test: &str) -> bool {
    matches!(
        (world.drv(one, test), world.drv(other, test)),
        (Ok(one), Ok(other)) if one == other
    )
}

/// The merges from `base` to `head` that could have broken `test`, said
/// when there are several to search.
fn to_search(
    world: &dyn World,
    state: &State,
    base: &str,
    head: &str,
    test: &str,
) -> Result<Vec<String>, String> {
    let all = world.merges(base, head)?;
    let merges = movers::movers(world, &all, test);
    if merges.len() > 1 {
        state.say(&format!(
            "finding which of {} merges broke {test}, the {} that changed it",
            all.len(),
            merges.len()
        ));
    }
    Ok(merges)
}

/// Tell the owner of `head` of any check that no longer evaluates there:
/// the round runs none of them, so the head isn't green (`green.rs`).
fn find_broken(
    world: &dyn World,
    state: &State,
    changed: &Changed,
    base: &str,
    head: &str,
) -> Result<(), String> {
    if changed.broken.is_empty() {
        return Ok(());
    }
    crate::green::unread(state, head, &changed.broken);
    state.find(&json!({
        "kind": "broken",
        "test": changed.broken.join(" "),
        "commit": head,
        "since": base,
        "owner_pr": pr_of(&world.subject(head)),
        "at": now(),
    }))?;
    Ok(())
}

/// One round, and everything it found settled before it answers, as the
/// tests want. The first error it or a job it handed ended in is its
/// answer.
#[cfg(test)]
fn round(world: &dyn World, state: &State, start: &str) -> Result<Round, String> {
    let settler = Settler::new(world, state);
    let round = std::thread::scope(|scope| {
        settler.start(scope);
        let round = round_beside(world, state, start, &settler);
        settler.close();
        round
    })?;
    settler.error().map_or(Ok(round), Err)
}

/// Remove the logs of runs over three days old, and the oldest past the
/// budget, saying how many went.
fn age_out_logs(state: &State) {
    let budget = crate::state::LOGS_BUDGET;
    let aged = state.age_out_logs(std::time::SystemTime::now(), budget);
    if aged.old + aged.over > 0 {
        state.say(&format!(
            "removed {} logs over three days old and {} past the {} GiB the net keeps",
            aged.old,
            aged.over,
            budget >> 30
        ));
    }
}

/// Remove the fetcher caches that pin asks ended early left in the state
/// folder over an hour ago, saying how many went: a round comes sooner
/// than the next pin ask, which may be days off, and nothing else ages
/// that folder. One that can't be removed is said by the ask that next
/// meets it, not here every round.
fn sweep_pin_caches(state: &State) {
    let swept = crate::earlier::pin_caches_swept(&state.root);
    if swept.removed > 0 {
        state.say(&format!(
            "removed {} fetcher caches that pin asks ended early left over an hour ago",
            swept.removed
        ));
    }
}

/// Hand `settler` a Mac's comparison at each merge since `base` up to
/// `head` whose gate skipped one, against the merge's first parent, so its
/// blame is the merge's alone. Of 13 records a day on 15 November that kept
/// one skipped, 12 were kept out by `--lent-only` and one ran past 20
/// minutes, and none was compared before or after its merge. It gives
/// the merges whose gate skipped one, handed now or before.
fn hand_skipped_macs(
    world: &dyn World,
    settler: &Settler,
    base: &str,
    head: &str,
) -> Result<Vec<String>, String> {
    let mut skipped = Vec::new();
    for merge in world.merges(base, head)? {
        if world.mac_skipped(&merge) {
            skipped.push(merge.clone());
            let check = crate::macs::check(&world.parent(&merge)?);
            // A round that ended unfinished hands its merges again, and one
            // resting would lose its rest and its day; one already told and
            // let go would start another day of tries.
            if settler.keeps(&check) || settler.told(&check, &merge) {
                continue;
            }
            settler.hand(Job::Mac {
                merge,
                check,
                since: crate::state::now(),
            });
        }
    }
    Ok(skipped)
}

/// The files a Mac's checks read by name that the merges from `base` up
/// to `head` moved, each once, those of the merges `marked` apart: a
/// comparison handed for a marked merge is against that merge's own
/// first parent, and speaks for no other merge of its round. Until 7
/// December one marked merge left a whole round's files unsaid.
fn moved_unmarked(
    world: &dyn World,
    base: &str,
    head: &str,
    marked: &[String],
) -> Result<Vec<String>, String> {
    let mut read: Vec<String> = Vec::new();
    for merge in world.merges(base, head)? {
        if marked.contains(&merge) {
            continue;
        }
        for file in world.mac_reads(&world.parent(&merge)?, &merge)? {
            if !read.contains(&file) {
                read.push(file);
            }
        }
    }
    Ok(read)
}

/// Say, and keep for a reader (`macs::UNWEIGHED`), that merges from
/// `base` to `head`, those `marked` apart, moved files a Mac's checks
/// read and the net asked no Mac to compare them. A comparison is
/// handed only for a merge whose gate marked one skipped in the net's
/// own state. Since 7 December each writer gates on a room of its own,
/// on Linux, where no Mac is asked and no mark reaches the net: it
/// compared nothing and said nothing, and a change that broke a Mac's
/// checks was found when the Mac next switched. No Mac builds for the
/// net, so nothing is handed here; the line and the file say how long
/// that has stood. The line says what the net knows: a gate that did
/// reach a Mac, and passed there, leaves no mark either.
fn say_macs_unweighed(world: &dyn World, state: &State, base: &str, head: &str, marked: &[String]) {
    let read = match moved_unmarked(world, base, head, marked) {
        Ok(read) => read,
        Err(why) => {
            state.say(&format!(
                "whether main moved what a Mac's checks read from {} to {} isn't known: {why}",
                short(base),
                short(head)
            ));
            return;
        }
    };
    let Some(first) = read.first() else {
        return;
    };
    let more = match read.len() - 1 {
        0 => String::new(),
        more => format!(" and {more} more"),
    };
    match crate::macs::keep_unweighed(&state.root, base, head, read.len()) {
        Ok(Some(since)) => state.say(&format!(
            "main moved {first}{more} from {} to {}, which a Mac's checks read, in merges no \
             gate left the net to compare on a Mac, so the net asked none: unless a gate's \
             own Mac compared them, a Mac's checks stand unweighed since {}",
            short(base),
            short(head),
            short(&since)
        )),
        // A round cut short and taken up again said it at this head.
        Ok(None) => {}
        Err(why) => state.say(&format!(
            "that a Mac's checks stand unweighed at {} couldn't be kept: {why}",
            short(head)
        )),
    }
}

/// One round: look at main's head, if there's something new to look at.
/// `start` is the base of the first round, before any head has passed.
/// What takes longer than its tests to settle goes to `settler`, and the
/// round ends with its tests.
pub fn round_beside(
    world: &dyn World,
    state: &State,
    start: &str,
    settler: &Settler,
) -> Result<Round, String> {
    settler.take_up();
    age_out_logs(state);
    sweep_pin_caches(state);
    if let Some(Held { why, from }) = world.held() {
        state.say(&format!("held, starting nothing: {why}"));
        if let Err(error) = state.held(&why, from.as_deref()) {
            state.say(&error);
        }
        return Ok(Round::Idle);
    }
    let (passed, seen) = state.heads();
    // A round cut short, as every switch that changes the net cuts one,
    // takes up the head it began on, whose runs are recorded. At main's
    // newest head each test would run again, for hours, and on 5 November
    // three switches in a row cut the round before its search for a bad
    // merge began.
    let head = match state.under_way() {
        Some(began) if passed.as_deref() != Some(began.as_str()) => began,
        _ => world.head()?,
    };
    // Switches are let through a hold whose merge the machine has come to
    // run. A settle under way writes the hold itself, so the round leaves
    // that to the next round rather than waiting on it.
    settler
        .write_unless_busy(|| running::let_through_once_it_runs(world, state))
        .unwrap_or(Ok(()))?;
    let base = passed.clone().unwrap_or_else(|| start.to_owned());
    if seen.as_deref() == Some(head.as_str()) || base == head {
        return Ok(Round::Idle);
    }
    state.begin(&head)?;
    state.say(&format!("comparing {} with {}", short(&base), short(&head)));
    let changed = world.changed(&base, &head)?;
    let marked = hand_skipped_macs(world, settler, &base, &head)?;
    say_macs_unweighed(world, state, &base, &head, &marked);
    let holds = clear_what_mended(world, state, settler, &changed, &head)?;
    find_broken(world, state, &changed, &base, &head)?;
    // A held test runs again with the rest, since a merge since may have
    // fixed it. So does each check a folder's own gate is owed, moved
    // or not (`folded.rs`).
    let owed = folded::owed(world, state, &changed, (&base, &head))?;
    let tests: Vec<String> = owed.beside(changed.checks());
    let quarantined = world.quarantined(&head);
    let on_hold = |test: &str| holds.iter().any(|hold| hold["test"] == test);
    let owner_in = |test: &str| owner_of(world, &base, &head, test, &tests);
    let left_be = |test: &str| {
        quarantined.iter().any(|kept| kept == test)
            || on_hold(test)
            || listed_on_main(world, &head, test)
    };
    // A test that runs long goes on behind the round, which ends on
    // the rest (`trailing.rs`); one owed to a folder's gate never does.
    let in_the_round = |test: &str| owed.names(test) || left_be(test);
    let (behind, ran) = trailing::hand(state, settler, (&base, &head), &tests, &in_the_round);
    let breaking = Breaking::new(world, state, settler, &base, &head, left_be);
    let outcomes = attempt_all(world, state, &head, &ran, &|test, outcome| {
        breaking.heard(test, outcome);
    });
    let listed = newest_known(world)
        .map(|newest| world.quarantined(&newest))
        .unwrap_or_default();
    // A folder's gate refused fails the round; one not passed keeps the
    // round's base.
    let gate = folded::settle(world, state, &owed, &head, (&ran, &outcomes))?;
    let (mut failed, mut unfinished) = (gate == folded::Gate::Refused, false);
    for (test, &outcome) in ran.iter().zip(&outcomes) {
        let listed_here = quarantined.contains(test) || listed.contains(test);
        match outcome {
            Outcome::Passed => {
                if on_hold(test) {
                    let how = format!("passes again at {}", short(&head));
                    settler.write(|| settler.clear(test, &head, &how))?;
                }
            }
            Outcome::Flaky if !listed_here && !state.found("flaky", test, &head) => {
                settler.hand(Job::Flaky {
                    head: head.clone(),
                    test: test.clone(),
                    owner: owner_in(test),
                });
            }
            Outcome::Flaky => {}
            Outcome::Failed if listed_here && !owed.names(test) => {
                state.find(&json!({
                    "kind": "failed-in-quarantine",
                    "test": test,
                    "commit": head,
                    "owner_pr": owner_in(test),
                    "log": state.log(&head, test, 2).display().to_string(),
                    "at": now(),
                }))?;
            }
            // Its merge was found as it failed, above. A held test's
            // failure was written to its hold or owed as it was heard
            // (`Breaking::heard`); asked again here, a write that
            // failed then ends the round. The hold is read as it
            // stands now: a settle can make one after its test was
            // heard, and the holds the round began with missed it.
            // A count over its figure alone fails no round (`over.rs`),
            // but where a hold stands on its check, read as it stands
            // now: its own search may have made one meanwhile.
            Outcome::Failed if over::stood(state, (&base, &head), test) => {}
            Outcome::Failed => {
                failed = true;
                failed_twice(state, settler, test, &head)?;
            }
            Outcome::Unsent => unfinished = true,
            // A test that stalls twice at the head is held like one that
            // fails there, so it runs again only once its inputs change,
            // but no merge is blamed for it.
            Outcome::Stalled => {
                failed = true;
                stalled(state, &head, test, owner_in(test))?;
            }
        }
    }
    if unfinished && !failed {
        return Ok(Round::Unfinished(head));
    }
    // A head that failed is the next base all the same: the test that
    // failed is held, and what mends it, a fix forward or a revert, changes
    // it, so the
    // next head runs it again, while the tests that passed here aren't
    // run again at every head until it's fixed.
    if failed {
        // But one that left a folder's gate unpassed: the base stays the
        // last good main, whose list judges the next (`folded.rs`).
        state.set_heads(gate.base_after(&base, &head), &head)?;
        trailing::failed_round(state, &head, (&ran, &outcomes), gate.keeps_base());
        return Ok(Round::Failed(head));
    }
    state.set_heads(&head, &head)?;
    trailing::passed_round((world, state), &head, (&behind, &ran));
    Ok(Round::Passed(head))
}

/// The indices of `checks` in the order they start: those that took
/// longest (`State::lasted`) first, and before them those never seen
/// to pass, which may be as long. A round takes as long as its last test to end,
/// and started by name, on 14 November the round from 05:18 began
/// vm-guide-installs, 26 minutes long, 46 minutes in, and ended with it.
///
/// Ahead of them all go those `away` says another machine takes: such
/// a test waits on that machine and on none of this one's builders,
/// so each minute it waits its turn here is a minute the round ends
/// later. On 10 December the round at aa98a7391195 sent
/// vm-desktop-keeps-pace 9 minutes in and
/// vm-desktop-keeps-pace-in-places 25 minutes in, each at its turn
/// by length, and ended with the second.
fn longest_first(
    checks: &[String],
    lasted: &std::collections::HashMap<String, u64>,
    away: &dyn Fn(&str) -> bool,
) -> Vec<usize> {
    let mut order: Vec<usize> = (0..checks.len()).collect();
    // The key is made once a check, since `away` may read a file.
    order.sort_by_cached_key(|&index| {
        let check = &checks[index];
        let took = lasted.get(check).copied().unwrap_or(u64::MAX);
        std::cmp::Reverse((away(check), took))
    });
    order
}

/// How long the quick look rests between looks at main's head.
const QUICK_EVERY: std::time::Duration = std::time::Duration::from_secs(300);

/// Look quickly at main's head, again and again, until the rounds are done.
pub fn quick(world: &dyn World, state: &State, settler: &Settler, done: &AtomicBool) {
    while looks_on(done, settler) {
        if let Err(why) = quick_beside(world, state, settler) {
            state.say(&format!("a quick look failed: {why}"));
        }
        let rested = std::time::Instant::now();
        // Rested in short steps, so the rounds ending isn't kept waiting
        // for the rest of a look's five minutes.
        while rested.elapsed() < QUICK_EVERY && looks_on(done, settler) {
            std::thread::sleep(std::time::Duration::from_secs(5));
        }
    }
}

/// Whether the quick look goes on: until the rounds are done, or the net
/// leaves. It rests in a sleep, so while it went on through a leave the
/// stall guard never read every thread waiting on a lock, and a leave
/// hung on its write was never aborted.
fn looks_on(done: &AtomicBool, settler: &Settler) -> bool {
    !done.load(Ordering::Relaxed) && !settler.leaving()
}

/// One quick look: run the checks other than VM tests that main's head
/// moved since the last head they ran at, beside the round, and search for
/// and tell the merge that broke one as the round does. A round keeps
/// one head for its hour or two of VM tests, so on 11 November a merge at
/// 06:33 that broke the-launcher-names-the-parts-it-builds, a check of
/// seconds, waited behind the round begun at 06:01 with nothing running
/// it, while each gate that included it failed on main's defect. The VM
/// tests stay the round's. A held check that passes at the head has its
/// hold cleared, as a round clears one: a check the look held and a
/// plain revert then mended builds at the next round's head what it built
/// at the round's base, so no round runs it, and one that fails there
/// again has that written to its hold, or owed, as a round's does
/// (`failed_while_held`). It gives the head it looked at, or none when
/// there was nothing new, it was held, a check wasn't taken, or a settle
/// was writing a hold its pass would clear, so the next look asks again
/// from the same base.
pub fn quick_beside(
    world: &dyn World,
    state: &State,
    settler: &Settler,
) -> Result<Option<String>, String> {
    if world.held().is_some() {
        return Ok(None);
    }
    let head = world.head()?;
    let Some(base) = state.quick().or_else(|| state.heads().0) else {
        return Ok(None);
    };
    if base == head {
        return Ok(None);
    }
    let checks: Vec<String> = world
        .changed(&base, &head)?
        .moved
        .into_iter()
        .filter(|name| !name.starts_with("vm-"))
        .collect();
    let holds = state.holds();
    let quarantined = world.quarantined(&head);
    let left_be = |test: &str| {
        quarantined.iter().any(|kept| kept == test)
            || holds.iter().any(|hold| hold["test"] == test)
            || listed_on_main(world, &head, test)
    };
    let breaking = Breaking::new(world, state, settler, &base, &head, left_be);
    let outcomes = attempt_all(world, state, &head, &checks, &|test, ran| {
        breaking.heard(test, ran);
    });
    let mut unwritten = false;
    for (check, outcome) in checks.iter().zip(&outcomes) {
        match outcome {
            // A pass clears a hold the look began with.
            Outcome::Passed if holds.iter().any(|hold| hold["test"] == *check) => {}
            // Written to its hold or owed as it was heard
            // (`Breaking::heard`), so the look keeps no base to ask
            // again from. Until 7 December it owed the failure a second
            // time here, said a second line, and kept its base. It is
            // asked again here all the same: a write that failed then
            // ends the look, and the hold is read as it stands now,
            // since a settle can make one after its check was heard.
            Outcome::Failed => {
                failed_while_held(state, settler, check, &head)?;
                continue;
            }
            _ => continue,
        }
        let how = format!("passes again at {}", short(&head));
        let wrote = settler.write_unless_busy(|| settler.clear(check, &head, &how));
        // A settle can hold the write through its runs, for half an hour
        // or more, and the look would wait on it with main unwatched. A
        // net that leaves takes no write either. The look goes on to the
        // held checks after this one: ended here, it left a later one's
        // failure unasked of.
        let Some(wrote) = wrote else {
            state.say(&format!(
                "the hold can't be written now, as a settle writes it or the net leaves, so \
                 what {check} did at {} is written at the next look, which asks again from {}",
                short(&head),
                short(&base)
            ));
            unwritten = true;
            continue;
        };
        wrote?;
    }
    if unwritten || outcomes.contains(&Outcome::Unsent) {
        return Ok(None);
    }
    state.set_quick(&head)?;
    let failed = outcomes
        .iter()
        .filter(|&&ran| ran == Outcome::Failed)
        .count();
    state.say(&format!(
        "a quick look at {} ran the {} checks besides VM tests it moved since {}: {failed} \
         failed",
        short(&head),
        checks.len(),
        short(&base)
    ));
    Ok(Some(head))
}

/// A test that fails for real has its merge found and told the moment
/// it does, while the round's other tests still run. On 7 November
/// vm-checks-go-first failed twice at 12:46, but the search for its merge
/// waited 34 minutes behind the round's slower desktop tests, and main
/// stayed broken 113 minutes in all. The search goes to the settler, which
/// runs up to `searches` side by side and settles what each found one at a
/// time, since each writes the hold.
struct Breaking<'a, 's, F> {
    world: &'a dyn World,
    state: &'a State,
    settler: &'a Settler<'s>,
    base: &'a str,
    head: &'a str,
    /// Tests whose failure is searched for no merge: quarantined, or
    /// already held.
    left_be: F,
    /// Main's newest head a held test was last run at.
    tried: Mutex<Option<String>>,
}

impl<'a, 's, F: Fn(&str) -> bool> Breaking<'a, 's, F> {
    fn new(
        world: &'a dyn World,
        state: &'a State,
        settler: &'a Settler<'s>,
        base: &'a str,
        head: &'a str,
        left_be: F,
    ) -> Self {
        Self {
            world,
            state,
            settler,
            base,
            head,
            left_be,
            tried: Mutex::new(None),
        }
    }

    /// A failed test has its merge searched for at once, beside the round,
    /// unless one for it is under way from a round before.
    fn heard(&self, test: &str, outcome: Outcome) {
        if outcome == Outcome::Failed {
            if !(self.left_be)(test) {
                self.settler.hand(Job::Search {
                    base: self.base.to_owned(),
                    head: self.head.to_owned(),
                    test: test.to_owned(),
                });
            }
            self.keep_while_held(test);
        }
        self.fixed_forward_since();
    }

    /// A test that fails while a hold on it stands has that written to
    /// the hold, or owed, the moment it is heard. Until 7 December the
    /// round did so once every test of it had ended, an hour or more
    /// later at most heads, and a run handed earlier and taken up late
    /// could clear the hold with its pass in between. The hold is read
    /// as it stands now, so one a settle made since the round began
    /// counts. The round meets the failure again as it ends, and is the
    /// one a failed write ends; here it is said.
    fn keep_while_held(&self, test: &str) {
        if let Err(why) = failed_while_held(self.state, self.settler, test, self.head) {
            self.state.say(&format!(
                "that {test} failed again at {} couldn't be written to its hold: {why}",
                short(self.head)
            ));
        }
    }

    /// Each test's end also runs each held test at main's newest head, once
    /// a head, and clears its hold when it passes there. Only a
    /// round's start asked before: on 8 November #2381 fixed the held
    /// vm-desktop-launcher-goes-places forward at 12:10, while the round
    /// begun at 09:30 ran on, and every merge waited off the machine behind
    /// the hold. The run goes to the settler: run here, it held the thread
    /// that ended a test for a VM test's minutes before its next test.
    fn fixed_forward_since(&self) {
        let Ok(mut tried) = self.tried.try_lock() else {
            return;
        };
        let held = held_tests(self.state);
        if held.is_empty() {
            return;
        }
        let Ok(newest) = self.world.head() else {
            return;
        };
        if newest == self.head || tried.as_deref() == Some(newest.as_str()) {
            return;
        }
        *tried = Some(newest.clone());
        for test in held {
            self.settler.hand(Job::Forward {
                head: self.head.to_owned(),
                newest: newest.clone(),
                test,
            });
        }
    }
}

/// The tests held, each of which a run at main's newest head may clear.
fn held_tests(state: &State) -> Vec<String> {
    state
        .holds()
        .iter()
        .filter_map(|hold| hold["test"].as_str().map(str::to_owned))
        .collect()
}

/// Write `hold` beside the holds that stand on other tests, and in the
/// place of one on its own test. The net mends nothing itself, so a
/// second break can come while the first still stands, and writing over
/// the first would leave its test red with nothing held for it. Which
/// stands first is the state's to keep (`state/holds.rs`): a hold that
/// lets switches go on never stands before one that stops them.
fn hold_on(state: &State, hold: Value) -> Result<(), String> {
    let mut holds = state.holds();
    match holds
        .iter_mut()
        .find(|standing| standing["test"] == hold["test"])
    {
        Some(standing) => *standing = hold,
        None => holds.push(hold),
    }
    state.set_holds(holds)
}

/// Clear the hold on `test`, wherever it stands among the holds, and
/// tell that it is mended since the head its break was told since, and
/// `how`, so whoever was told can stop asking. The finding is written
/// first: a net stopped between the two clears the hold again, where a
/// hold gone with nothing said would leave them asking. A hold whose
/// break `head` doesn't hold is left (`holds_the_break`), asked here of
/// the hold as it stands at the write, since the one a caller read
/// before its run may have been written again since.
fn clear_hold_of(
    world: &dyn World,
    state: &State,
    test: &str,
    head: &str,
    how: &str,
) -> Result<(), String> {
    let holds = state.holds();
    let Some(hold) = holds.iter().find(|hold| hold["test"] == test) else {
        return Ok(());
    };
    if !holds_the_break(world, state, hold, head) {
        return Ok(());
    }
    state.find(&json!({
        "kind": "mended", "test": test, "commit": head, "head": head,
        "since": hold["since"], "how": how, "at": now(),
    }))?;
    let left: Vec<Value> = holds
        .iter()
        .filter(|hold| hold["test"] != test)
        .cloned()
        .collect();
    let stands = left
        .iter()
        .filter_map(|hold| hold["test"].as_str())
        .collect::<Vec<_>>()
        .join(", ");
    state.set_holds(left)?;
    if stands.is_empty() {
        state.say(&format!("{test} {how}, so the hold is cleared"));
    } else {
        state.say(&format!(
            "{test} {how}, so its hold is cleared, and the hold on {stands} stands"
        ));
    }
    Ok(())
}

/// The value behind `mutex`, even one a panicking thread left, since what
/// each guards is whole between writes.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// The head `hold`'s test was last seen failing at: where a run since
/// failed again (`failed_again`), else where the hold was made.
fn last_failed(hold: &Value) -> Option<&str> {
    ["fails_at", "failed_at", "head"]
        .iter()
        .find_map(|key| hold[*key].as_str())
}

/// Whether `head` holds the break `hold` stands for, so what its test
/// does there says whether the break is mended: not a head from before
/// the one the test was last seen failing at, or, for a hold an older
/// build left naming none, from before the merge that broke it. A round
/// taken up again, after ending unfinished or a restart, runs at its own
/// older head while the quick look holds breaks at main's newest, and
/// there the test passes, or isn't on main yet, with its break still to
/// come. The failing head is asked before the merge, since a test can
/// pass between the merge a search blamed and the head it failed at,
/// where a fix and a second break both came between. Where git can't
/// say, it doesn't, and that is said, so a hold that outstays its mend
/// has a line to be found by.
fn holds_the_break(world: &dyn World, state: &State, hold: &Value, head: &str) -> bool {
    breaks_at(world, hold, head).unwrap_or_else(|why| {
        unplaced(state, hold, head, &why);
        false
    })
}

/// Say that `hold` stands at `head` since git doesn't place it against
/// the hold's mark, and `why`, so a hold that outstays its mend has a
/// line to be found by.
fn unplaced(state: &State, hold: &Value, head: &str, why: &str) {
    state.say(&stands_unplaced(hold, head, why));
}

/// The line `unplaced` says.
fn stands_unplaced(hold: &Value, head: &str, why: &str) -> String {
    format!(
        "the hold on {} stands at {}, since git doesn't say whether that comes before its \
         break {}: {why}",
        hold["test"].as_str().unwrap_or("a test"),
        short(head),
        short(mark_of(hold).unwrap_or_default())
    )
}

/// The commit `hold`'s break is placed by: where its test last failed,
/// or, for a hold an older build left naming none, the merge blamed.
fn mark_of(hold: &Value) -> Option<&str> {
    last_failed(hold).or_else(|| hold["bad"].as_str())
}

/// Whether `head` holds the break `hold` stands for (`holds_the_break`),
/// or why git can't say.
fn breaks_at(world: &dyn World, hold: &Value, head: &str) -> Result<bool, String> {
    let Some(broke) = mark_of(hold) else {
        return Ok(true);
    };
    world.before(head, broke).map(|before| !before)
}

/// What became of a failure offered to its test's hold.
enum Marked {
    /// It was written to the hold.
    Written,
    /// It is no part of a hold: none stands for the test, or its hold
    /// names that head already, or one the head comes before.
    Settled,
    /// Git couldn't place the head against the hold's mark, and why: it
    /// may yet be the hold's.
    Unplaced(String),
}

/// Write down that `test`, held, failed again at `head`, so its hold
/// says where it was last seen failing, and answer what became of it,
/// saying nothing (`Settler::failed_again`). The run at main's newest
/// head is skipped where that head builds the test as it last failed,
/// and a hold that named only where it first failed had the test run
/// again at every head since that built it otherwise, mended or not.
///
/// The mark moves only forward: a failure at a head from before the one
/// it names, as a run handed earlier and taken up late hears, or at one
/// git can't place against it, is written nowhere, since a pass between
/// the two would then clear the hold.
fn mark_failed_again(
    world: &dyn World,
    state: &State,
    test: &str,
    head: &str,
) -> Result<Marked, String> {
    let mut holds = state.holds();
    let Some(hold) = holds.iter_mut().find(|hold| hold["test"] == test) else {
        return Ok(Marked::Settled);
    };
    if hold["fails_at"] == head {
        return Ok(Marked::Settled);
    }
    match breaks_at(world, hold, head) {
        Ok(true) => {}
        Ok(false) => return Ok(Marked::Settled),
        Err(why) => return Ok(Marked::Unplaced(why)),
    }
    hold["fails_at"] = json!(head);
    state.set_holds(holds)?;
    Ok(Marked::Written)
}

/// Run each held test at the new head before anything else, and clear its
/// hold the moment it passes. Every merge waits off the machine
/// while main is held, and on 6 November a fix forward merged two minutes
/// after a hold sat behind 18 minutes of older failures' checks and a whole
/// round in name order. The loop after reuses this run, as it's recorded.
///
/// A hold clears too when main lists its test as quarantined at the head,
/// or no longer has it: a break mended by listing, removing, renaming or
/// splitting its test never passes, and nothing else ends a hold now that
/// no revert does. A hold whose break the head doesn't hold yet is left
/// be (`holds_the_break`). Answers the holds as they stand afterwards.
fn clear_what_mended(
    world: &dyn World,
    state: &State,
    settler: &Settler,
    changed: &Changed,
    head: &str,
) -> Result<Vec<Value>, String> {
    let listed = world.quarantined(head);
    let moved = changed.checks();
    for hold in state.holds() {
        let Some(test) = hold["test"].as_str().map(str::to_owned) else {
            continue;
        };
        if !holds_the_break(world, state, &hold, head) {
            continue;
        }
        let how = if listed.contains(&test) {
            "is listed as quarantined at"
        } else if moved.contains(&test) {
            match attempt(world, state, head, &test) {
                Outcome::Passed => PASSES,
                Outcome::Failed => {
                    failed_while_held(state, settler, &test, head)?;
                    continue;
                }
                _ => continue,
            }
        } else {
            match world.has_check(head, &test) {
                Ok(false) => "is gone from main at",
                Ok(true) => continue,
                Err(why) => {
                    state.say(&format!(
                        "the hold on {test} stands at {}, since no builder said whether main \
                         still has it: {why}",
                        short(head)
                    ));
                    continue;
                }
            }
        };
        // Only a pass is weighed against a failure owed to the hold:
        // no head would ever pass a test main lists or no longer has,
        // and a failure of it says nothing that doesn't.
        let passed = how == PASSES;
        let how = format!("{how} {}", short(head));
        settler.write(|| {
            if passed {
                settler.clear(&test, head, &how)
            } else {
                clear_hold_of(world, state, &test, head, &how)
            }
        })?;
    }
    Ok(state.holds())
}

/// `test` failed twice at `head`, in its round or behind it: it is
/// broken there by what the net says of a green head (`green.rs`), and
/// the failure is written to a hold that stands on it.
fn failed_twice(state: &State, settler: &Settler, test: &str, head: &str) -> Result<(), String> {
    crate::green::broke(state, head, test, crate::green::Broke::Failed);
    failed_while_held(state, settler, test, head)
}

/// Write down that `test` failed again at a round's `head`, where a
/// hold stands on it. The round waits on no settle's write for this,
/// half an hour or more at most heads a hold stands at. It guards
/// every clear of the hold, so where the write is taken it is owed,
/// which is said the once, and whatever writes the hold next writes it
/// first.
///
/// The hold is read here, as it stands now, and not by what calls
/// this: a run at main's newest head read its hold as it began, and one
/// a round cleared while the run went was owed a failure all the same,
/// said as kept and then dropped with a second line by the next write.
fn failed_while_held(
    state: &State,
    settler: &Settler,
    test: &str,
    head: &str,
) -> Result<(), String> {
    let Some(hold) = state.hold_of(test) else {
        return Ok(());
    };
    // The hold says already that its test last failed here: heard
    // before, as the test ended or in its run before the rest, and
    // written then, or the hold was made at this head. Nothing is owed
    // for it.
    if last_failed(&hold) == Some(head) {
        return Ok(());
    }
    let wrote = settler.write_unless_busy(|| settler.failed_again(test, head));
    if wrote.is_none() && settler.owe(test, head) {
        state.say(&format!(
            "the hold can't be written now, as a settle writes it or the net leaves, so \
             that {test} failed again at {} is kept, and written with the hold's next write",
            short(head)
        ));
    }
    wrote.transpose()?;
    Ok(())
}

/// How a held test that passes at a round's head is said to clear.
const PASSES: &str = "passes again at";

/// Whether main's newest head, other than the round's `head`, lists `test`
/// as quarantined. A round reads the list at its own head, but runs for
/// hours: on 9 November the round at f18ef97a began at 02:35, its owner
/// listed vm-desktop-launcher-moves-windows at 04:13, and the round went on
/// evaluating the test at 139 merges to search for one it would revert.
fn listed_on_main(world: &dyn World, head: &str, test: &str) -> bool {
    newest_known(world).is_some_and(|newest| {
        newest != head && world.quarantined(&newest).iter().any(|kept| kept == test)
    })
}

/// Main's newest head, or where it can't be fetched, its head as last
/// fetched. On 9 November the net came up five seconds before the
/// network, the round it took up heard vm-desktop-captures' recorded
/// failures at once, and a failed fetch read as main listing nothing, so a
/// search of seven steps went after a test main listed.
fn newest_known(world: &dyn World) -> Option<String> {
    world.head().ok().or_else(|| world.fetched())
}

/// List `test`, flaky at `head`, where main's newest head runs it as
/// `head` did, or where it is flaky there too. On 14 November a round
/// fifty minutes behind main listed vm-reboot-cannot-hang for a broken
/// pipe at a merge from 05:18, though #4319 had mended that very failure
/// on main at 05:54, and the list cost a merge, a switch and the subtest's
/// coverage. So where main has moved what the test runs, it is asked
/// there first: passing both runs, it was mended and isn't listed;
/// failing both, it is a break the next round searches for, since that
/// round runs the test it moved. Only where no builder answers is it
/// listed on what `head` said.
fn list_flaky_unless_mended(
    world: &dyn World,
    state: &State,
    head: &str,
    test: &str,
    owner: Option<u64>,
) -> Result<(), String> {
    let Some(newest) =
        newest_known(world).filter(|newest| newest != head && !same_drv(world, newest, head, test))
    else {
        return list_flaky(world, state, head, test, owner);
    };
    let left = match attempt_together(world, state, &newest, test) {
        Outcome::Flaky => {
            if state.found("flaky", test, &newest)
                || world.quarantined(&newest).contains(&test.to_owned())
            {
                return Ok(());
            }
            return list_flaky(world, state, &newest, test, owner);
        }
        Outcome::Unsent => return list_flaky(world, state, head, test, owner),
        Outcome::Passed => "passes both runs there, so it was mended",
        Outcome::Failed | Outcome::Stalled => {
            "doesn't pass there, so the next round searches for what broke it"
        }
    };
    state.say(&format!(
        "{test} failed, then passed, at {}, but main's newest head {} runs it otherwise and \
         {left}: it isn't listed",
        short(head),
        short(&newest)
    ));
    Ok(())
}

/// List `test`, which failed and then passed at `head`, as quarantined
/// with its owner, and tell the owner.
fn list_flaky(
    world: &dyn World,
    state: &State,
    head: &str,
    test: &str,
    owner: Option<u64>,
) -> Result<(), String> {
    let reason = format!("failed, then passed, at {}", short(head));
    let failing = failing_at(state, head, test);
    let made = (!listed_by_subtests_on_main(world, test, &failing))
        .then(|| quarantine_owned(world, test, &failing, owner, head, &reason));
    // On 10 November a refused merge was kept only in the finding, and the
    // list it would have landed sat unmerged for an hour and a half.
    match &made {
        Some(Ok(landed)) => {
            state.say(&format!("listed {test} as quarantined in #{}", landed.pr));
        }
        Some(Err(why)) => state.say(&format!("{test} isn't listed as quarantined: {why}")),
        None => state.say(&format!(
            "{test} failed, then passed, at {}, and main lists it by subtests already, so \
             its list stays as it is",
            short(head)
        )),
    }
    state.find(&json!({
        "kind": "flaky",
        "test": test,
        "commit": head,
        "owner_pr": owner,
        "log": state.log(head, test, 1).display().to_string(),
        "quarantine_pr": made.as_ref().and_then(|made| made.as_ref().ok().map(|it| it.pr)),
        "quarantine_error": made.as_ref().and_then(|made| made.as_ref().err()),
        "at": now(),
    }))?;
    Ok(())
}

/// Whether main's newest head lists `test` by subtests that hold what
/// failed in it: every subtest named in `failing`, or any, where the
/// failure named none, as a run that timed out names none. A list never
/// lists whole a test it lists by subtests (quarantine.rs), so listing
/// one again changes nothing: at 20:11 on 13 November git refused that
/// empty change for vm-desktop-launcher-finds-sessions, and the net said
/// its listing had failed.
fn listed_by_subtests_on_main(world: &dyn World, test: &str, failing: &BTreeSet<String>) -> bool {
    newest_known(world).is_some_and(|newest| {
        let listed = world.listed_subtests(&newest, test);
        !listed.is_empty() && failing.is_subset(&listed)
    })
}

/// Tell `test`'s owner that it stalled twice at `head`, where it is
/// broken by what the net says of a green head (`green.rs`): a stall
/// makes no hold, so nothing else keeps it past its round.
fn stalled(state: &State, head: &str, test: &str, owner: Option<u64>) -> Result<(), String> {
    crate::green::broke(state, head, test, crate::green::Broke::Stalled);
    state.find(&json!({
        "kind": "stalled",
        "test": test,
        "commit": head,
        "owner_pr": owner,
        "log": state.log(head, test, 1).display().to_string(),
        "at": now(),
    }))?;
    Ok(())
}

/// Whether `test` failed twice at the round's `base`. It failed then
/// before every merge since, so no search over them can find what broke
/// it, and `before` clears the merge one finds only after all its runs. On
/// 9 November vm-desktop-looks failed twice at the base while it was
/// listed, came off the list still failing, and its search took four runs
/// of 25 minutes each. A merge that broke it again after another fixed it
/// in the same round goes unblamed, which costs less than such a search.
///
/// A run there that failed only in subtests main listed then counted as a
/// pass, so it is judged again by main's list as it is now, and one the
/// list no longer excuses failed there. On 15 November
/// vm-screens-keep-the-launcher's base 93b1a9bc was excused so, #4658 took
/// the entry off, and the search blamed #4615 for what failed before it.
fn failed_at_base(world: &dyn World, state: &State, base: &str, test: &str) -> bool {
    let listed = listed_subtests_of(world, test);
    let excused_no_longer = state.excused_logs(base, test).iter().any(|log| {
        let failing = subtests::failed_in(crate::world::lines_of(log));
        log.exists() && !crate::quarantine::excuses(&listed, &failing)
    });
    excused_no_longer
        || state
            .runs(base, test)
            .iter()
            .filter(|&&ran| ran == Ran::Failed)
            .count()
            >= FAILURES
}

/// List `test`, which failed twice at the round's `base` and fails at its
/// `head`, as quarantined, owned by the PR that last took off the list what
/// fails in it now, unless main lists it now. No merge since is to blame, so nothing else
/// names an owner: on 10 November vm-desktop-launcher-reads-mail and
/// keeps-up came off the list still failing, by #2603 and #2602, and failed
/// at every head for hours with nobody told.
fn list_still_red(
    world: &dyn World,
    state: &State,
    base: &str,
    head: &str,
    test: &str,
    log: &str,
) -> Result<(), String> {
    let failing = failing_at(state, head, test);
    let owner = world.unlisted_by(test, &failing, head);
    let reason = format!("failed at {}, and at {} after it", short(base), short(head));
    let by_subtests = listed_by_subtests_on_main(world, test, &failing);
    let listed = (!by_subtests && !listed_on_main(world, head, test))
        .then(|| quarantine_owned(world, test, &failing, owner, head, &reason));
    state.find(&json!({
        "kind": "failed-before", "test": test, "commit": head, "since": base,
        "owner_pr": owner, "log": log,
        "quarantine_pr": listed.as_ref().and_then(|made| made.as_ref().ok().map(|it| it.pr)),
        "quarantine_error": listed.as_ref().and_then(|made| made.as_ref().err()),
        "at": now(),
    }))?;
    let what = owner.map_or_else(|| "no PR".to_owned(), |pr| format!("#{pr}"));
    let after = match &listed {
        Some(Ok(made)) => format!("listed as quarantined in #{}, owned by {what}", made.pr),
        Some(Err(why)) => format!("listing it as quarantined failed: {why}"),
        None if by_subtests => {
            "main lists it by subtests already, so its list stays as it is".to_owned()
        }
        None => "main lists it as quarantined now".to_owned(),
    };
    state.say(&format!(
        "{test} fails at {}, and failed at {} before it, so no merge since broke it: \
         nothing is held, and it's {after}",
        short(head),
        short(base)
    ));
    Ok(())
}

/// What a search found for a test that failed for real, for the round to
/// settle one at a time, since each writes the hold.
enum Found {
    /// The merge that broke it.
    Merge(Bad),
    /// None: it failed twice at the round's base, so before every merge
    /// since; `log` is the failure at the head.
    Before { test: String, log: String },
    /// A run the search needed stalled or no builder took, so it couldn't
    /// tell which merge broke `test`; `log` is the failure at the head.
    Unsettled { test: String, log: String },
}

/// Find the merge since `base` that broke `test` at `head`, writing only
/// findings that hold nothing, so searches for other tests can run beside
/// it. None when nothing is to be held or listed: it was fixed
/// forward, or no merge is to blame.
fn search(
    world: &dyn World,
    state: &State,
    base: &str,
    head: &str,
    test: &str,
    splits: &dyn Fn() -> usize,
) -> Result<Option<Found>, String> {
    // A round taken up again after a restart hears its failures again, and
    // one already found fixed forward was searched a second time on
    // 8 November, where runs stalled and held main.
    if state.found("fixed-forward", test, head) {
        return Ok(None);
    }
    // A base over a held figure alone, under a head that fails for
    // more, didn't fail as the head does (`over.rs`).
    let crossed = over::crossed_since(state, (base, head), test);
    if crossed.is_none() && failed_at_base(world, state, base, test) {
        return Ok(Some(Found::Before {
            test: test.to_owned(),
            log: state.log(head, test, 2).display().to_string(),
        }));
    }
    let merges = to_search(world, state, base, head, test)?;
    let narrowed = narrowed_at(world, state, head, test);
    let listed = listed_subtests_of(world, test);
    let aimed = crossed.unwrap_or_else(|| aimed_at(state, head, test, &narrowed, &listed));
    // Whether main's newest head fixed it is asked beside the search's first
    // step, and the search waits for the answer before its second. On
    // 7 November asking first took 16 minutes, two VM runs one after the
    // other, before the search began; a fix forward now costs at most one
    // step's runs.
    let (told, answered) = std::sync::mpsc::channel();
    let answer: Mutex<Option<Result<bool, String>>> = Mutex::new(None);
    let fixed = || {
        answer
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .get_or_insert_with(|| {
                answered.recv().unwrap_or_else(|_| {
                    Err(format!("asking whether {test} was fixed forward failed"))
                })
            })
            .clone()
    };
    let bad = std::thread::scope(|scope| {
        scope.spawn(|| told.send(fixed_forward(world, state, head, test, None)));
        if merges.len() == 1 {
            merges.first().cloned()
        } else {
            bisect(
                world,
                state,
                &merges,
                &narrowed,
                &aimed,
                &|| fixed() == Ok(false),
                splits,
            )
        }
    });
    if fixed()? {
        return Ok(None);
    }
    // The bisect counts the last merge to change the test as failing, run
    // or not, and that is often not the head: on 14 November #4426 was
    // blamed for vm-desktop-launcher-waits-on-joel so, its subtest having
    // passed alone at every merge run and at the head itself, where the
    // merge before it, #4429, had broken the test.
    let (bad, narrowed) = if narrowed != test && bad.is_some() && bad.as_ref() == merges.last() {
        alone_at_head(
            world,
            state,
            &merges,
            test,
            narrowed,
            &|| fixed() == Ok(false),
            splits,
        )
    } else {
        (bad, narrowed)
    };
    let bad = bad.filter(|commit| !never_built(state, commit, &narrowed));
    let failing = bad.clone().unwrap_or_else(|| head.to_owned());
    let log = state.log(&failing, &narrowed, 2);
    let log = if log.exists() {
        log
    } else {
        state.log(&failing, test, 2)
    };
    let log = log.display().to_string();
    let bad = match bad {
        Some(commit) => match before(world, state, &commit, &narrowed, &aimed)? {
            Before::Passed => Some(commit),
            Before::Unsent => None,
            not_broken_here => {
                blames_none(world, state, test, &commit, &log, not_broken_here)?;
                return Ok(None);
            }
        },
        None => None,
    };
    // A merge already found fixed forward stays settled when main's newest
    // head can't say now. On 14 November a net moving builds left such a
    // search kept, and the next took it up, found no builder for the newest
    // head, and quarantined vm-reboot-cannot-hang in #4312, seven minutes
    // after it had passed there. Whether main's newest head has fixed it
    // since is asked once, by `settle`, just before it is held: asked here
    // too, on 14 November each answer came at a head merged while the one
    // before was run, and #4311's revert waited 29 minutes on two in a row.
    if let Some(commit) = &bad
        && state.found("fixed-forward", test, commit)
    {
        return Ok(None);
    }
    let Some(commit) = bad else {
        return Ok(Some(Found::Unsettled {
            test: test.to_owned(),
            log,
        }));
    };
    let pr = pr_of(&world.subject(&commit));
    Ok(Some(Found::Merge(Bad {
        commit,
        pr,
        test: test.to_owned(),
        log,
    })))
}

/// The check a search for `test` failing at `head` runs: only the subtests
/// that failed in both runs there (subtests.rs), less those main lists as
/// quarantined, since they excuse a run; the whole test where none can be
/// named. What it finds is checked at its parent the same way.
fn narrowed_at(world: &dyn World, state: &State, head: &str, test: &str) -> String {
    let listed = listed_subtests_of(world, test);
    let at_head: Vec<_> = (1..=2)
        .map(|run| {
            &subtests::failed_in(crate::world::lines_of(&state.log(head, test, run))) - &listed
        })
        .collect();
    let narrowed = subtests::narrowed(test, &at_head);
    // Subtests that passed alone at the head fail only beside the others,
    // so no step run on them alone can say where they broke. On
    // 14 November vm-desktop-launcher-waits-on-joel's passed alone there
    // at 15:23 and its search still ran them alone at six merges.
    if narrowed != test && state.runs(head, &narrowed).contains(&Ran::Passed) {
        state.say(&format!(
            "{} passed alone at {}, so the search runs {test} whole",
            subtests::subtests_of(&narrowed).join(", "),
            short(head)
        ));
        return test.to_owned();
    }
    if narrowed != test {
        state.say(&format!(
            "searching {test} on the subtests that failed in both its runs at {}: {}",
            short(head),
            subtests::subtests_of(&narrowed).join(", ")
        ));
    }
    narrowed
}

/// The merge to blame and the check that found it, once a search narrowed
/// to `narrowed` blamed the last of `merges`, the head or the last merge
/// before it to change the test. A bisect counts
/// its last merge as failing without a run there, so subtests that pass
/// alone even at the head, failing only after the others run, put the
/// blame on it. On 14 November vm-desktop-launcher-waits-on-joel's two
/// passed alone at the four merges before #4364, which was blamed, and
/// its revert mended nothing. So the subtests are run at the head too: if
/// they fail there the head stands, and if they pass alone the whole test
/// is searched instead. None to blame when no run there was taken.
fn alone_at_head(
    world: &dyn World,
    state: &State,
    merges: &[String],
    test: &str,
    narrowed: String,
    go_on: &dyn Fn() -> bool,
    splits: &dyn Fn() -> usize,
) -> (Option<String>, String) {
    let Some(head) = merges.last() else {
        return (None, narrowed);
    };
    let aimed = aimed_at(state, head, test, &narrowed, &BTreeSet::new());
    // Failing alone there already, as a failure confirmed on them does
    // (`confirmed_apart`), says so without another run.
    let failed = if state.runs(head, &narrowed).contains(&Ran::Failed) {
        Some(false)
    } else {
        passes(world, state, head, &narrowed, &aimed)
    };
    match failed {
        Some(false) => (Some(head.clone()), narrowed),
        None => (None, narrowed),
        Some(true) => {
            state.say(&format!(
                "{} passes alone at {}, so the search runs {test} whole",
                subtests::subtests_of(&narrowed).join(", "),
                short(head)
            ));
            let bad = if merges.len() == 1 {
                Some(head.clone())
            } else {
                bisect(world, state, merges, test, &aimed, go_on, splits)
            };
            (bad, test.to_owned())
        }
    }
}

/// Whether every failed run of `subtests` at `commit` stopped at a build
/// of something it needs, before the test ran. A search narrowed to the
/// subtests that failed at its head looks for what broke those, and a
/// merge where nothing ran says nothing of them. On 12 November
/// vm-desktop-launcher-moves-windows' kitty trial counted too many
/// letters at the head, and the four merges after its last pass didn't
/// build, #3613 having broken slack-people, so the search blamed #3613,
/// whose break was reverted already, rather than say it couldn't tell.
fn never_built(state: &State, commit: &str, subtests: &str) -> bool {
    if !subtests.contains("::") {
        return false;
    }
    let runs: Vec<Vec<String>> = (1..=FAILURES)
        .map(|run| {
            let run = u32::try_from(run).unwrap_or(0);
            crate::world::lines_of(&state.log(commit, subtests, run)).collect()
        })
        .collect();
    let built_none = runs.iter().all(|lines| {
        lines.iter().any(|line| line.contains("Cannot build"))
            && !lines.iter().any(|line| line.starts_with("vm-test-run"))
    });
    if built_none {
        state.say(&format!(
            "{subtests} never ran at {}, where something it needs didn't build, so that \
             merge isn't blamed for it",
            short(commit)
        ));
    }
    built_none
}

/// Run `found`'s test at main's newest head as `settle` will ask there,
/// before the write it is settled in, so that write reads what was
/// recorded rather than running it, unless main moved again meanwhile. A
/// net leaving waits for that write: on 14 November a watcher told at
/// 17:18 that another build was installed waited to 18:19 on settles
/// running their tests at main's newest head inside theirs.
fn ask_before_settling(world: &dyn World, state: &State, head: &str, found: &Found) {
    let test = match found {
        Found::Merge(found) if !listed_on_main(world, head, &found.test) => &found.test,
        Found::Before { test, .. } => test,
        Found::Merge(_) | Found::Unsettled { .. } => return,
    };
    let Ok(newest) = world.head() else {
        return;
    };
    if newest != head && !same_drv(world, &newest, head, test) {
        attempt_together(world, state, &newest, test);
    }
}

/// Hold switching on what a search found and tell its owner, list a test
/// that failed at the base too, or keep a test whose search couldn't tell
/// to run again at the next head. A test main's newest head passes is none
/// of these: what a search found is settled one at a time, so it can wait
/// behind another's write while main moves on. On 10 November
/// vm-desktop-launcher-moves-windows' search ended at 02:47 with the test
/// still failing at main's head of then, waited 8 minutes for
/// vm-guide-recovers' revert to land, and held switches at 02:55 on that
/// answer, though #2770 had fixed it at 02:44. So it is asked once more
/// here, at no cost when main hasn't moved, since the runs at a commit are
/// kept.
fn settle(
    world: &dyn World,
    state: &State,
    base: &str,
    head: &str,
    found: Found,
) -> Result<(), String> {
    // A search ends with no merge only when a run it needed stalled or no
    // builder took it, so the test is kept to run again at the next head
    // without holding switches.
    let found = match found {
        Found::Merge(found) => found,
        Found::Before { test, log } => {
            if fixed_forward(world, state, head, &test, None)?
                || over::goes_on(state, (base, head), &test)
            {
                return Ok(());
            }
            return list_still_red(world, state, base, head, &test, &log);
        }
        Found::Unsettled { test, log } => {
            // Told before it is held, as a break is (`hold_and_tell`).
            state.find(&json!({
                "kind": "failed", "test": test, "commit": head, "owner_pr": Value::Null,
                "log": log, "since": base, "failed_at": head,
                "merged_since": merged_since(world, base, head)?,
                "why": "couldn't tell which merge broke it", "at": now(),
            }))?;
            hold_on(
                state,
                json!({
                    "test": test, "bad": Value::Null, "since": base, "head": head, "at": now(),
                    "unsettled": true,
                }),
            )?;
            state.say(&format!(
                "{test} fails at {}, but its search couldn't tell which merge broke it, since a \
                 run stalled, no builder took it, or it didn't build where the search needed \
                 it: switches go on, and it runs again at the next head",
                short(head)
            ));
            return Ok(());
        }
    };
    let (commit, test, log) = (&found.commit, &found.test, &found.log);
    // A search can take hours, and the owner may have listed the test
    // meanwhile, so the list as main has it now is read again.
    if listed_on_main(world, head, test) {
        state.find(&json!({
            "kind": "failed-in-quarantine", "test": test, "commit": commit,
            "owner_pr": found.pr, "log": log, "at": now(),
        }))?;
        state.say(&format!(
            "{test} broke at {}, but main lists it as quarantined now: nothing is held",
            short(commit)
        ));
        return Ok(());
    }
    if fixed_forward(world, state, head, test, Some(commit))?
        || over::told(world, state, &found, (base, head))?
    {
        return Ok(());
    }
    hold_and_tell(world, state, &found, base, head)
}

/// What the net says as it writes the hold on `found`, failing at `head`:
/// whether the hold lets switches through, as one on a merge the machine
/// `already_runs` does, and whose the mending is. On 5 December a net
/// stopped between a search's end and what it did next left a hold that
/// no line of its log accounted for: the log went from the search to the
/// next start.
fn holds_said(found: &Bad, head: &str, already_runs: bool) -> String {
    let holds = if already_runs {
        "keeps a hold that lets switches through"
    } else {
        "holds switches"
    };
    let pr = found.pr.map_or_else(String::new, |pr| format!(" (#{pr})"));
    format!(
        "{holds} for {}: {}{pr} broke it and it fails at {}; whoever merged it fixes it \
         forward or reverts it, and the net reverts nothing",
        found.test,
        short(&found.commit),
        short(head)
    )
}

/// Tell `found`'s owner, and whoever merged after `since`, the head the
/// round compared from and the last the net judged before the break, up to
/// `head`, where its test fails: a finding naming the merge, both heads
/// and each pull request merged between them. Where main was green at
/// `since` it is the last green; where another test was red there, the
/// break is still among the merges after it. The net mends nothing: by Joel's ruling of 6 December a red main
/// is said to whoever merged since the last green, and the one who broke
/// it fixes it forward or reverts it. Until then the net reverted the
/// merge itself, through a pull request merged on its own checks, and
/// listed the test as quarantined where the revert wouldn't apply.
pub(super) fn tell(
    world: &dyn World,
    state: &State,
    found: &Bad,
    since: &str,
    head: &str,
) -> Result<(), String> {
    state.find(&json!({
        "kind": "failed", "test": found.test, "commit": found.commit, "owner_pr": found.pr,
        "log": found.log, "since": since, "failed_at": head,
        "merged_since": merged_since(world, since, head)?, "at": now(),
    }))?;
    Ok(())
}

/// The pull requests merged after `since` up to `head`, oldest first: who
/// a red at `head` is said to where no one merge is known to have made it.
fn merged_since(world: &dyn World, since: &str, head: &str) -> Result<Vec<u64>, String> {
    Ok(world
        .merges(since, head)?
        .iter()
        .filter_map(|merge| pr_of(&world.subject(merge)))
        .collect())
}

/// Tell `found`'s owner and hold switching on it, until its test passes
/// at a head of main again. The finding is written first: a net stopped
/// between the two leaves a job that settles again, where a hold with no
/// finding would end the job as settled with nobody told. Whether the
/// machine runs the merge is asked before either, since reading a week of
/// its switches has taken most of a minute, in which a break told and not
/// yet held would stop no switch. A hold on another test stands beside
/// this one (`hold_on`).
fn hold_and_tell(
    world: &dyn World,
    state: &State,
    found: &Bad,
    since: &str,
    head: &str,
) -> Result<(), String> {
    let (commit, test) = (&found.commit, &found.test);
    let already_runs = world.runs(commit);
    tell(world, state, found, since, head)?;
    hold_on(
        state,
        json!({
            "test": test, "bad": commit, "bad_pr": found.pr, "since": since, "failed_at": head,
            "at": now(), "already_runs": already_runs,
        }),
    )?;
    state.say(&holds_said(found, head, already_runs));
    if already_runs {
        state.say(&running::lets_through(commit, test));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Owed, Scratch};
    use std::collections::HashMap;
    use std::fs;
    use std::sync::Condvar;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    mod count_over;

    /// The exit the stand-in gives for a run stopped before it ended.
    const STALL: i32 = -1;

    /// A stand-in world: each (commit, check) gives the exits listed, in
    /// turn, the last again once they run out; checks named in `missing`
    /// don't exist at a commit.
    #[derive(Default)]
    struct Stand {
        head: String,
        merges: Vec<String>,
        /// Each range `merges` was asked for.
        ranges: Mutex<Vec<(String, String)>>,
        /// Checks no builder answers whether a commit has.
        unasked: Vec<(String, String)>,
        /// Commits git can't place on main's line.
        unplaced: Vec<String>,
        /// What happens as git is asked which of two commits comes
        /// first, as another hand does while one waits on git.
        as_git_is_asked: Option<Box<dyn Fn() + Send + Sync>>,
        changed: Changed,
        exits: Mutex<HashMap<(String, String), Vec<i32>>>,
        built: Mutex<Vec<(String, String)>>,
        /// Each commit and check a derivation was asked for.
        derived: Mutex<Vec<(String, String)>>,
        /// What happens as each run begins, as a round's write does
        /// while a run goes.
        as_it_builds: Option<Box<dyn Fn() + Send + Sync>>,
        /// How many runs are under way, and the most that were at once.
        going: Mutex<(usize, usize)>,
        missing: Vec<(String, String)>,
        /// Checks that don't exist at a commit, which say so as nix does
        /// when asked for their derivation there, as `missing` doesn't.
        unprovided: Vec<(String, String)>,
        /// Merges that change no check since the commit before them.
        same: Vec<String>,
        /// Merges that leave the one check named with them unchanged.
        still: Vec<(String, String)>,
        quarantined: Vec<String>,
        /// Tests main's newest head lists as quarantined besides those.
        listed_since: Vec<String>,
        /// What every fetch of main fails with, as before the network is
        /// up, so only its head as last fetched is known.
        fetch_fails: Option<String>,
        /// Whether a run at main's newest head ends only once the search
        /// has run one at an older merge, or after a while without, when
        /// it's put in `waited_out`.
        newest_waits_for_search: bool,
        /// Commits whose each run waits for a second run there to start,
        /// or after a while without, when it's put in `waited_out`.
        pairs: Vec<String>,
        /// How long each run takes, as a VM test takes minutes.
        runs_for: Duration,
        /// How many runs begin at main's newest head before the first of
        /// them ends: each waits for that many to have begun there, or
        /// after a while without, when it's put in `waited_out` with its
        /// commit. Runs begun once that many have don't wait. With none,
        /// no run there waits.
        full_at_newest: usize,
        /// How many runs begin at any commit but the head before the
        /// first of them ends, as `full_at_newest` is at the head: the
        /// first step of a search, and no step after it.
        full_before: usize,
        /// How long every other run takes to begin, as a loaded machine
        /// starts a thread late.
        begins_late: Duration,
        /// How many runs were asked for, which says the ones that are
        /// late.
        asked: AtomicUsize,
        /// Checks whose each run at main's newest head waits for every one
        /// of them to start there, or after a while without, when it's put
        /// in `waited_out`.
        together_at_newest: Vec<String>,
        /// Checks whose each run at a merge before the round's last waits
        /// for every one of them to have run at one, as their searches do
        /// side by side, or after a while without, when it's put in
        /// `waited_out`.
        searched_together: Vec<String>,
        build_seen: Condvar,
        waited_out: Mutex<Vec<String>>,
        /// A commit main's newest head builds every check as.
        newest_builds_as: Option<String>,
        /// Commits whose each run goes on until it's dropped, or after a
        /// while without, when the commit is put in `waited_out`.
        slow: Vec<String>,
        dropped: Mutex<BTreeSet<(String, String)>>,
        put_in_quarantine: Mutex<Vec<String>>,
        /// The subtests each test put in quarantine was listed by.
        quarantine_subtests: Mutex<Vec<BTreeSet<String>>>,
        /// Tests listed by their subtests, at every commit.
        listed_by_subtest: Vec<(String, Vec<String>)>,
        /// The reason each test put in quarantine was listed for.
        quarantine_reasons: Mutex<Vec<String>>,
        /// The owner each test put in quarantine was listed with.
        quarantine_owners: Mutex<Vec<u64>>,
        /// The PR that last took a test off the list.
        unlisted_by: Option<u64>,
        /// The failing subtests each owner was asked for by.
        unlisted_for: Mutex<Vec<BTreeSet<String>>>,
        held: Option<String>,
        /// Whether another build of the net is installed.
        superseded: AtomicBool,
        /// Each commit and test with a pass counted from another machine,
        /// and the machine.
        elsewhere: Vec<(String, String, String)>,
        /// The tests another machine takes.
        sent_away: Vec<String>,
        /// How many more tests a round runs at once than its own count.
        wide: usize,
        /// The tests whose failure another machine made and the net
        /// counted.
        failed_away: Vec<String>,
        /// How often it was asked how much wider a round runs.
        widened: Mutex<usize>,
        /// Whether only the first asking widens, as where the plan goes
        /// while a round runs.
        widens_once: bool,
        /// Whether a build takes its place to be built here first, as
        /// the net's own does (`elsewhere/gate.rs`).
        built_here: bool,
        /// A pause that came since the stand-in was made.
        paused: Mutex<Option<String>>,
        /// The head main has moved to since the stand-in was made.
        moved: Mutex<Option<String>>,
        /// The heads main's newest answers in turn, the last kept, as main
        /// moves on while each answer is run.
        newest: Mutex<Vec<String>>,
        /// The merges the machine runs already.
        running: Vec<String>,
        /// The subtest pytest names in each failed run's log.
        fails_in: Option<String>,
        /// The subtest pytest names in a failed run's log at a commit, in
        /// place of `fails_in` there.
        fails_at: Vec<(String, String)>,
        /// Commits where a failed run's log says only that something it
        /// needs didn't build, so the test never ran.
        unbuilt: Vec<String>,
        /// Merges of heads whose gate skipped a Mac's comparison.
        mac_skipped: Vec<String>,
        /// The files each of a round's merges moved that a Mac's checks
        /// read, or that `mac_moved_by` alone did where it names one.
        mac_reads: Vec<String>,
        mac_moved_by: Option<String>,
        /// Why git doesn't say which files those are, where it doesn't.
        mac_unread: Option<String>,
        /// Each base and head between which a file under mycelium's
        /// folder differs.
        folder_moved: Vec<(String, String)>,
        /// Each base and head between which a file under the second
        /// folder with a gate of its own differs.
        second_moved: Vec<(String, String)>,
        /// How many times a builder was asked which checks a commit lacks.
        asked_lacking: AtomicUsize,
        /// The text of each file a commit holds, by commit and path.
        texts: Vec<(String, String, String)>,
    }

    impl Stand {
        fn exits(self, commit: &str, check: &str, exits: &[i32]) -> Self {
            self.exits
                .lock()
                .unwrap()
                .insert((commit.to_owned(), check.to_owned()), exits.to_vec());
            self
        }
        fn built(&self) -> Vec<(String, String)> {
            self.built.lock().unwrap().clone()
        }
        /// Waits while `waiting` says so of the runs begun, at most ten
        /// seconds, putting `what` in `waited_out` when the time runs out.
        fn wait_while(&self, waiting: impl FnMut(&mut Vec<(String, String)>) -> bool, what: &str) {
            let built = self.built.lock().unwrap();
            let (built, waited) = self
                .build_seen
                .wait_timeout_while(built, Duration::from_secs(10), waiting)
                .unwrap();
            drop(built);
            if waited.timed_out() {
                self.waited_out.lock().unwrap().push(what.to_owned());
            }
        }
        /// Holds every other run back by `begins_late` before it's
        /// counted or listed as begun.
        fn begin_late(&self) {
            if self.asked.fetch_add(1, Ordering::SeqCst) % 2 == 1 {
                // As long as the test says a slow machine takes to start it.
                std::thread::sleep(self.begins_late);
            }
        }
        /// Waits for as many runs to have begun as `full_at_newest` says
        /// of the head, or `full_before` of every other commit, whichever
        /// `commit` is, putting the commit and the check in `waited_out`
        /// when the time runs out.
        fn wait_to_fill(&self, commit: &str, check: &str) {
            let at_newest = commit == self.head;
            let full = if at_newest {
                self.full_at_newest
            } else {
                self.full_before
            };
            if full > 0 {
                let short = |built: &mut Vec<(String, String)>| {
                    let begun = built
                        .iter()
                        .filter(|(at, _)| (*at == self.head) == at_newest);
                    begun.count() < full
                };
                self.wait_while(short, &format!("{check} at {commit}"));
            }
        }
    }

    impl World for Stand {
        fn held(&self) -> Option<Held> {
            // A hold is a session's, and a pause, as the pause file is, no one's.
            let hold = self.held.clone().map(|why| Held {
                why,
                from: Some("P9R1KI".to_owned()),
            });
            hold.or_else(|| {
                self.paused
                    .lock()
                    .unwrap()
                    .clone()
                    .map(|why| Held { why, from: None })
            })
        }
        fn head(&self) -> Result<String, String> {
            if let Some(error) = &self.fetch_fails {
                return Err(error.clone());
            }
            let mut newest = self.newest.lock().unwrap();
            if newest.len() > 1 {
                return Ok(newest.remove(0));
            }
            if let Some(last) = newest.first() {
                return Ok(last.clone());
            }
            drop(newest);
            Ok(self
                .moved
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_else(|| self.head.clone()))
        }
        fn fetched(&self) -> Option<String> {
            (!self.head.is_empty()).then(|| self.head.clone())
        }
        /// Those of `merges` after `base` up to `head`, where each is the
        /// start `s` or one of them, and its whole list otherwise.
        fn merges(&self, base: &str, head: &str) -> Result<Vec<String>, String> {
            self.ranges
                .lock()
                .unwrap()
                .push((base.to_owned(), head.to_owned()));
            let at = |named: &str| {
                let merged = self.merges.iter().position(|merge| merge == named);
                merged
                    .map(|at| at + 1)
                    .or_else(|| (named == "s").then_some(0))
            };
            Ok(match (at(base), at(head)) {
                (Some(base), Some(head)) => self
                    .merges
                    .iter()
                    .skip(base)
                    .take(head.saturating_sub(base))
                    .cloned()
                    .collect(),
                _ => self.merges.clone(),
            })
        }
        /// By where each stands: the start `s`, each of `merges` in
        /// turn, then `head`. A commit named nowhere among them is an
        /// error, as one git doesn't have is, so a case whose hold
        /// names a break off the line fails rather than clears.
        fn before(&self, head: &str, commit: &str) -> Result<bool, String> {
            if let Some(happens) = &self.as_git_is_asked {
                happens();
            }
            if self.unplaced.iter().any(|lost| lost == commit) {
                return Err(format!("bad revision '{commit}'"));
            }
            let at = |named: &str| {
                let merged = self.merges.iter().position(|merge| merge == named);
                merged
                    .map(|at| at + 1)
                    .or_else(|| (named == "s").then_some(0))
                    .or_else(|| (named == self.head).then_some(self.merges.len() + 1))
            };
            match (at(head), at(commit)) {
                (Some(head), Some(commit)) => Ok(head < commit),
                _ => Err(format!("bad revision '{head}' or '{commit}'")),
            }
        }
        fn subject(&self, commit: &str) -> String {
            format!("Merge pull request #{} from someone/branch", commit.len())
        }
        /// The merge before in `merges`, or the start every test round
        /// here begins at, `s`, before the first.
        fn parent(&self, commit: &str) -> Result<String, String> {
            let at = self.merges.iter().position(|merge| merge == commit);
            Ok(at
                .and_then(|at| at.checked_sub(1))
                .map_or_else(|| "s".to_owned(), |before| self.merges[before].clone()))
        }
        fn changed(&self, _: &str, _: &str) -> Result<Changed, String> {
            Ok(self.changed.clone())
        }
        fn mac_skipped(&self, merge: &str) -> bool {
            self.mac_skipped.iter().any(|skipped| skipped == merge)
        }
        fn mac_reads(&self, _: &str, head: &str) -> Result<Vec<String>, String> {
            match &self.mac_unread {
                Some(why) => Err(why.clone()),
                None if self.mac_moved_by.as_ref().is_some_and(|by| by != head) => Ok(Vec::new()),
                None => Ok(self.mac_reads.clone()),
            }
        }
        fn moved_under(&self, base: &str, head: &str, folder: &str) -> Result<bool, String> {
            let between = (base.to_owned(), head.to_owned());
            let moved = match folded::FOLDERS {
                [first, ..] if folder == first.folder => &self.folder_moved,
                [_, second, ..] if folder == second.folder => &self.second_moved,
                _ => return Ok(false),
            };
            Ok(moved.contains(&between))
        }
        fn lacking(&self, commit: &str, checks: &[String]) -> Result<Vec<String>, String> {
            self.asked_lacking.fetch_add(1, Ordering::SeqCst);
            let mut lacks = Vec::new();
            for check in checks {
                if !self.has_check(commit, check)? {
                    lacks.push(check.clone());
                }
            }
            Ok(lacks)
        }
        fn text_at(&self, commit: &str, path: &str) -> Result<Option<String>, String> {
            let held = |(at, file, _): &&(String, String, String)| at == commit && file == path;
            Ok(self
                .texts
                .iter()
                .find(held)
                .map(|(_, _, text)| text.clone()))
        }
        fn has_check(&self, commit: &str, check: &str) -> Result<bool, String> {
            let at = (commit.to_owned(), check.to_owned());
            if self.unasked.contains(&at) {
                return Err("no builder answered".to_owned());
            }
            Ok(!self.missing.contains(&at) && !self.unprovided.contains(&at))
        }
        /// A merge in `same`, or in `still` with this check, builds what
        /// the merge before it built.
        fn drv(&self, commit: &str, check: &str) -> Result<String, String> {
            self.derived
                .lock()
                .unwrap()
                .push((commit.to_owned(), check.to_owned()));
            if self
                .unprovided
                .contains(&(commit.to_owned(), check.to_owned()))
            {
                return Err(format!(
                    "error: flake 'github:someone/core/{commit}' does not provide attribute \
                     'checks.x86_64-linux.{check}.drvPath'"
                ));
            }
            if let Some(like) = &self.newest_builds_as
                && commit == self.head
            {
                return self.drv(like, check);
            }
            let still = (commit.to_owned(), check.to_owned());
            if self.same.iter().any(|same| same == commit) || self.still.contains(&still) {
                return self.drv(&self.parent(commit)?, check);
            }
            Ok(format!("{commit}-{check}"))
        }
        fn build(&self, commit: &str, check: &str, log: &Path) -> Option<i32> {
            let _place = self
                .built_here
                .then(|| crate::elsewhere::gate::built(&|| false));
            self.begin_late();
            // Counted before it's listed as begun, so every run `built`
            // holds is one `going` has counted already.
            {
                let mut going = self.going.lock().unwrap();
                going.0 += 1;
                going.1 = going.1.max(going.0);
            }
            self.built
                .lock()
                .unwrap()
                .push((commit.to_owned(), check.to_owned()));
            self.build_seen.notify_all();
            if let Some(happens) = &self.as_it_builds {
                happens();
            }
            self.wait_to_fill(commit, check);
            // Long enough for a second asker to come while a run goes.
            std::thread::sleep(self.runs_for);
            self.going.lock().unwrap().0 -= 1;
            if self.slow.iter().any(|slow| slow == commit) {
                let began = std::time::Instant::now();
                while !self.dropped(commit, check) {
                    if began.elapsed() > Duration::from_secs(10) {
                        self.waited_out.lock().unwrap().push(commit.to_owned());
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                if self.dropped(commit, check) {
                    return None;
                }
            }
            if self.newest_waits_for_search && commit == self.head {
                let searched = |built: &mut Vec<(String, String)>| {
                    !built
                        .iter()
                        .any(|(at, _)| self.merges[..self.merges.len() - 1].contains(at))
                };
                self.wait_while(searched, check);
            }
            if commit == self.head && self.together_at_newest.iter().any(|one| one == check) {
                let apart = |built: &mut Vec<(String, String)>| {
                    !self
                        .together_at_newest
                        .iter()
                        .all(|one| built.iter().any(|(at, ran)| at == commit && ran == one))
                };
                self.wait_while(apart, check);
            }
            let older = |at: &str| self.merges[..self.merges.len() - 1].iter().any(|m| m == at);
            if self.searched_together.iter().any(|one| one == check) && older(commit) {
                let apart = |built: &mut Vec<(String, String)>| {
                    !self
                        .searched_together
                        .iter()
                        .all(|one| built.iter().any(|(at, ran)| older(at) && ran == one))
                };
                self.wait_while(apart, check);
            }
            if self.pairs.iter().any(|paired| paired == commit) {
                let alone = |built: &mut Vec<(String, String)>| {
                    built.iter().filter(|(at, _)| at == commit).count() < 2
                };
                self.wait_while(alone, commit);
            }
            let mut exits = self.exits.lock().unwrap();
            let left = exits
                .entry((commit.to_owned(), check.to_owned()))
                .or_insert_with(|| vec![0]);
            let exit = if left.len() > 1 {
                left.remove(0)
            } else {
                left[0]
            };
            if exit != 0 && self.unbuilt.iter().any(|at| at == commit) {
                let _ = fs::write(log, "error: Cannot build '/nix/store/x-needed.drv'.\n");
            } else if let Some(subtest) = self
                .fails_at
                .iter()
                .find(|(at, _)| at == commit)
                .map(|(_, subtest)| subtest)
                .or(self.fails_in.as_ref())
                .filter(|_| exit != 0)
            {
                let line = format!(
                    "vm-test-run> FAILED vm-pytest-ab/t.py::{subtest} - Error\n\
                     vm-test-run> ======= 1 failed, 9 passed in 1.00s =======\n"
                );
                let _ = fs::write(log, line);
            }
            (exit != STALL).then_some(exit)
        }
        fn quarantined(&self, commit: &str) -> Vec<String> {
            let mut listed = self.quarantined.clone();
            if commit == self.head {
                listed.extend(self.listed_since.iter().cloned());
            }
            listed
        }
        fn listed_subtests(&self, _: &str, test: &str) -> BTreeSet<String> {
            self.listed_by_subtest
                .iter()
                .filter(|(listed, _)| listed == test)
                .flat_map(|(_, subtests)| subtests.iter().cloned())
                .collect()
        }
        fn unlisted_by(&self, _: &str, failing: &BTreeSet<String>, _: &str) -> Option<u64> {
            self.unlisted_for.lock().unwrap().push(failing.clone());
            self.unlisted_by
        }
        fn quarantine(
            &self,
            test: &str,
            subtests: &BTreeSet<String>,
            owner: u64,
            _: &str,
            reason: &str,
        ) -> Result<Merged, String> {
            self.put_in_quarantine.lock().unwrap().push(test.to_owned());
            self.quarantine_subtests
                .lock()
                .unwrap()
                .push(subtests.clone());
            self.quarantine_reasons
                .lock()
                .unwrap()
                .push(reason.to_owned());
            self.quarantine_owners.lock().unwrap().push(owner);
            Ok(Merged { pr: 8 })
        }
        fn runs(&self, commit: &str) -> bool {
            self.running.iter().any(|it| it == commit)
        }
        fn wait(&self, _: u64) {}
        fn drop_runs(&self, commit: &str, check: &str) {
            let run = (commit.to_owned(), check.to_owned());
            self.dropped.lock().unwrap().insert(run);
        }
        fn keep_runs(&self, commit: &str, check: &str) {
            let run = (commit.to_owned(), check.to_owned());
            self.dropped.lock().unwrap().remove(&run);
        }
        fn dropped(&self, commit: &str, check: &str) -> bool {
            let run = (commit.to_owned(), check.to_owned());
            self.dropped.lock().unwrap().contains(&run)
        }
        fn superseded(&self) -> bool {
            self.superseded.load(Ordering::Relaxed)
        }
        fn elsewhere(&self, commit: &str) -> Vec<(String, String)> {
            self.elsewhere
                .iter()
                .filter(|(at, _, _)| at == commit)
                .map(|(_, test, machine)| (test.clone(), machine.clone()))
                .collect()
        }
        fn sent_away(&self, check: &str) -> bool {
            self.sent_away.iter().any(|sent| sent == check)
        }
        fn widen(&self) -> usize {
            let mut asked = self.widened.lock().unwrap();
            *asked += 1;
            if self.widens_once && *asked > 1 {
                0
            } else {
                self.wide
            }
        }
        fn failed_away(&self, _commit: &str, check: &str) -> bool {
            self.failed_away.iter().any(|failed| failed == check)
        }
    }

    /// A state of the test's own, gone when the test passes.
    fn state(name: &str) -> Scratch {
        Scratch::named(&format!("watch-{name}"))
    }

    fn names(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    fn changed(text: &str) -> Changed {
        Changed {
            moved: names(text),
            broken: Vec::new(),
        }
    }

    /// Run rounds from `base` until no Mac comparison rests, ending each
    /// rest at once, at most `rounds` of them; the rounds run.
    fn rounds_past_rests(world: &Stand, state: &State, base: &str, rounds: usize) -> usize {
        for ran in 1..=rounds {
            round(world, state, base).unwrap();
            let resting = state.settling();
            if resting.is_empty() {
                return ran;
            }
            for mut job in resting {
                job["after"] = json!(0);
                let check = job["test"].as_str().unwrap_or_default().to_owned();
                state.keep_settling(&check, &job).unwrap();
            }
        }
        rounds
    }

    fn findings(state: &State) -> Vec<Value> {
        let mut found: Vec<Value> = fs::read_dir(state.root.join("findings"))
            .unwrap()
            .map(|entry| {
                serde_json::from_str(&fs::read_to_string(entry.unwrap().path()).unwrap()).unwrap()
            })
            .collect();
        found.sort_by_key(|finding| finding["kind"].as_str().unwrap_or_default().to_owned());
        found
    }

    #[test]
    fn changed_checks_lines_are_read_by_their_kind() {
        let read = Changed::parse(
            "added    vm-a\nchanged  b\nremoved  vm-c\nbroken   vm-d\nchanged  vm-e\n",
        );
        assert_eq!(read.vm_tests(), names("vm-a vm-e"));
        assert_eq!(read.broken, names("vm-d"));
    }

    #[test]
    fn a_merge_subject_names_its_pr() {
        assert_eq!(
            pr_of("Merge pull request #1660 from someone/branch"),
            Some(1660)
        );
        assert_eq!(pr_of("fix(zsh): something"), None);
    }

    #[test]
    fn a_merge_whose_gate_skipped_a_mac_is_compared_there_and_told_failing_twice() {
        let state = state("mac-skipped");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[1, 1])
        .exits("h", &check, &[1, 1]);
        round(&world, &state, "s").unwrap();
        assert!(
            world.built().contains(&("m1".to_owned(), check.clone())),
            "the Mac's comparison m1's gate skipped wasn't run at m1: {:?}",
            world.built()
        );
        // The run that confirms it waits out a rest, outside whatever
        // outage the first fell in.
        assert!(
            blamed(&state).is_empty()
                && state
                    .settling()
                    .iter()
                    .any(|job| job["after"].as_u64().unwrap_or(0) >= now() + 9 * 60),
            "a Mac's failure was confirmed without a rest first"
        );
        rounds_past_rests(&world, &state, "s", 3);
        assert_eq!(
            blamed(&state),
            names("m1"),
            "m1, whose Mac's comparison failed twice there, wasn't told"
        );
    }

    /// What the net keeps of a Mac's checks standing unweighed, for a
    /// reader: `since`, `head` and `files`.
    fn macs_unweighed(state: &State) -> Option<(Value, Value, Value)> {
        // None where the net kept nothing, which a case tells by.
        let kept = fs::read_to_string(state.root.join("mac-unweighed.json")).ok()?;
        let kept: Value = serde_json::from_str(&kept).unwrap();
        Some((
            kept["since"].clone(),
            kept["head"].clone(),
            kept["files"].clone(),
        ))
    }

    #[test]
    fn a_round_that_moved_what_a_macs_checks_read_says_no_mac_compared_it() {
        // The net compares a Mac's checks only at a merge whose gate
        // marked one skipped, in the net's own state. Since 7 December
        // each writer gates on a room of its own, on Linux, so no mark
        // reaches the net: it compared nothing on a Mac, and said
        // nothing of it.
        let state = state("mac-unweighed");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_reads: names("flake.lock modules/zsh/home.nix"),
            ..Stand::default()
        };
        round(&world, &state, "s").unwrap();
        let log = said(&state);
        assert_eq!(
            (
                log.matches(
                    "main moved flake.lock and 1 more from s to h, which a Mac's checks read"
                )
                .count(),
                macs_unweighed(&state)
            ),
            (1, Some((json!("s"), json!("h"), json!(2)))),
            "a round that moved files a Mac's checks read, with no Mac to compare them, \
             said or kept nothing of it: {log}"
        );
    }

    #[test]
    fn a_later_round_keeps_where_a_macs_checks_have_stood_unweighed_since() {
        let state = state("mac-unweighed-since");
        let moved = |head: &str, files: &str| Stand {
            head: head.into(),
            merges: names(head),
            changed: changed("vm-a"),
            mac_reads: names(files),
            ..Stand::default()
        };
        round(&moved("h", "flake.lock"), &state, "s").unwrap();
        // A round that moved none of those files leaves what is kept.
        round(&moved("j", ""), &state, "s").unwrap();
        assert_eq!(
            macs_unweighed(&state),
            Some((json!("s"), json!("h"), json!(1))),
            "a round that moved nothing a Mac's checks read wrote what is kept again"
        );
        round(&moved("k", "flake.nix tools/a/package.nix"), &state, "s").unwrap();
        let log = said(&state);
        assert_eq!(
            (
                log.matches("a Mac's checks stand unweighed since s")
                    .count(),
                log.contains("main moved flake.nix and 1 more from j to k, which"),
                macs_unweighed(&state)
            ),
            (2, true, Some((json!("s"), json!("k"), json!(2)))),
            "a later round lost where a Mac's checks stand unweighed since, or said one \
             that moved none of their files: {log}"
        );
    }

    #[test]
    fn a_round_says_nothing_of_a_mac_where_none_is_left_uncompared() {
        // Nothing a Mac's checks read moved; a gate marked the
        // comparison skipped at the one merge that moved any, so the
        // net compares it; or the round was cut short and taken up
        // again, having said it at this head.
        let unmoved = Stand::default();
        let marked = Stand {
            mac_skipped: names("m1"),
            mac_reads: names("flake.lock"),
            mac_moved_by: Some("m1".into()),
            ..Stand::default()
        };
        for (name, world) in [("unmoved", unmoved), ("marked", marked)] {
            let state = state(&format!("mac-weighed-{name}"));
            let world = Stand {
                head: "h".into(),
                merges: names("m1 h"),
                changed: changed("vm-a"),
                ..world
            };
            round(&world, &state, "s").unwrap();
            assert_eq!(
                (said(&state).contains("unweighed"), macs_unweighed(&state)),
                (false, None),
                "a round with {name} said a Mac's checks stand unweighed: {}",
                said(&state)
            );
        }
        let state = state("mac-unweighed-again");
        let world = Stand {
            merges: names("h"),
            mac_reads: names("flake.lock"),
            ..Stand::default()
        };
        say_macs_unweighed(&world, &state, "s", "h", &[]);
        say_macs_unweighed(&world, &state, "s", "h", &[]);
        assert_eq!(
            said(&state).matches("stand unweighed since s").count(),
            1,
            "a round taken up again said twice that a Mac's checks stand unweighed"
        );
    }

    #[test]
    fn a_marked_merge_speaks_for_no_other_merge_of_its_round() {
        // The comparison handed for a marked merge is against that
        // merge's own first parent. One mark quieted the whole round,
        // so what the merge after it moved was compared by no Mac and
        // said by no line.
        let state = state("mac-unweighed-beside-marked");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            mac_reads: names("flake.lock"),
            mac_moved_by: Some("h".into()),
            ..Stand::default()
        };
        round(&world, &state, "s").unwrap();
        assert_eq!(
            macs_unweighed(&state),
            Some((json!("s"), json!("h"), json!(1))),
            "what an unmarked merge moved beside a marked one went unsaid: {}",
            said(&state)
        );
        // A marked merge whose comparison is kept or told already is
        // marked still, when its round is taken up again.
        let settler = Settler::new(&world, &state);
        let first = hand_skipped_macs(&world, &settler, "s", "h");
        let again = hand_skipped_macs(&world, &settler, "s", "h");
        assert_eq!(
            (first, again),
            (Ok(names("m1")), Ok(names("m1"))),
            "a marked merge handed before wasn't given as marked again"
        );
    }

    #[test]
    fn each_merge_of_a_round_is_asked_what_it_moved_by_itself() {
        // Asked of the round's head alone, what a merge before it
        // moved would go unheard.
        let state = state("mac-unweighed-each-merge");
        let world = Stand {
            merges: names("m0 h"),
            mac_reads: names("flake.lock"),
            mac_moved_by: Some("m0".into()),
            ..Stand::default()
        };
        say_macs_unweighed(&world, &state, "s", "h", &[]);
        assert_eq!(
            macs_unweighed(&state),
            Some((json!("s"), json!("h"), json!(1))),
            "what a merge before the round's head moved went unsaid: {}",
            said(&state)
        );
        // A file two merges moved is one file.
        let both = Stand {
            merges: names("m0 h"),
            mac_reads: names("flake.lock"),
            ..Stand::default()
        };
        assert_eq!(
            moved_unmarked(&both, "s", "h", &[]),
            Ok(names("flake.lock")),
            "a file two merges of a round moved was listed twice"
        );
    }

    #[test]
    fn a_round_goes_on_where_what_a_mac_reads_isnt_known_or_cant_be_kept() {
        // The line and the file are for a reader, and hold nothing: a
        // round that failed for them would leave main unwatched.
        let unknown = state("mac-unweighed-unknown");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_unread: Some("bad object s".into()),
            ..Stand::default()
        };
        let round_ended = round(&world, &unknown, "s");
        assert_eq!(
            (
                round_ended,
                said(&unknown).contains(
                    "whether main moved what a Mac's checks read from s to h isn't known: \
                     bad object s"
                ),
                macs_unweighed(&unknown)
            ),
            (Ok(Round::Passed("h".into())), true, None),
            "a round git told nothing of a Mac's files failed, or said nothing: {}",
            said(&unknown)
        );
        let unkept = state("mac-unweighed-unkept");
        // A folder where the file goes takes no write of it.
        fs::create_dir_all(unkept.root.join("mac-unweighed.json")).unwrap();
        let world = Stand {
            mac_unread: None,
            mac_reads: names("flake.lock"),
            ..world
        };
        let round_ended = round(&world, &unkept, "s");
        assert_eq!(
            (
                round_ended,
                said(&unkept)
                    .matches("that a Mac's checks stand unweighed at h couldn't be kept: ")
                    .count()
            ),
            (Ok(Round::Passed("h".into())), 1),
            "a round that couldn't keep that a Mac's checks stand unweighed failed, or said \
             nothing: {}",
            said(&unkept)
        );
    }

    #[test]
    fn a_mac_comparison_no_mac_takes_is_kept_for_a_later_round() {
        let state = state("mac-unsent");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[UNSENT; SENDS as usize]);
        round(&world, &state, "s").unwrap();
        let kept: Vec<Value> = state.settling();
        assert!(
            kept.iter()
                .any(|job| job["kind"] == "mac" && job["merge"] == "m1"),
            "a Mac's comparison no Mac took wasn't kept to try again: {kept:?}"
        );
        assert!(
            blamed(&state).is_empty(),
            "a merge was told as broken for a comparison that never ran"
        );
    }

    #[test]
    fn a_mac_comparison_no_mac_took_for_a_day_is_told_and_let_go() {
        let state = state("mac-unrun");
        let check = crate::macs::check("s");
        state.set_heads("h", "h").unwrap();
        state
            .keep_settling(
                &check,
                &json!({"kind": "mac", "merge": "m1", "test": check, "since": 0}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m1", &check, &[UNSENT; SENDS as usize]);
        round(&world, &state, "s").unwrap();
        let told: Vec<Value> = findings(&state)
            .into_iter()
            .filter(|finding| finding["kind"] == "mac-unrun")
            .collect();
        assert!(
            told.iter().any(|finding| finding["commit"] == "m1"),
            "a Mac's comparison no Mac took for a day wasn't told: {told:?}"
        );
        assert!(
            state.settling().is_empty(),
            "a Mac's comparison told as unrun was still kept to try again"
        );
    }

    #[test]
    fn a_mac_comparison_that_compared_nothing_for_a_day_is_told_and_let_go() {
        let state = state("mac-uncompared-day");
        let check = crate::macs::check("s");
        state.set_heads("h", "h").unwrap();
        state
            .keep_settling(
                &check,
                &json!({"kind": "mac", "merge": "m1", "test": check, "since": 0, "after": 0}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m1", &check, &[UNCOMPARED]);
        round(&world, &state, "s").unwrap();
        assert!(
            findings(&state)
                .iter()
                .any(|finding| finding["kind"] == "mac-unrun" && finding["commit"] == "m1"),
            "a Mac's comparison that compared nothing for a day wasn't told"
        );
        assert!(
            state.settling().is_empty(),
            "a Mac's comparison told as unrun was still kept to try again"
        );
    }

    #[test]
    fn a_failure_a_mac_saw_before_a_day_of_comparing_nothing_is_told_with_its_log() {
        // A Mac failed it once, then the network went for the rest of the
        // day: the owner is told of the failure, not of a hang.
        let state = state("mac-failed-then-uncompared");
        let check = crate::macs::check("s");
        state.set_heads("h", "h").unwrap();
        state
            .keep_settling(
                &check,
                &json!({"kind": "mac", "merge": "m1", "test": check, "since": 0, "after": 0}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m1", &check, &[1, UNCOMPARED]);
        rounds_past_rests(&world, &state, "s", 3);
        let log = state.log("m1", &check, 1).display().to_string();
        let told = findings(&state);
        assert!(
            told.iter().any(|finding| finding["kind"] == "mac-unrun"
                && finding["commit"] == "m1"
                && finding["failed_log"] == log.as_str()
                && finding.get("stalled").is_none()
                && finding["stalled_once"] == false),
            "a failure a Mac saw before a day of comparing nothing wasn't told with its log, \
             or was told as a stall: {told:?}"
        );
        assert!(
            blamed(&state).is_empty(),
            "a merge was told as broken on one failure and a run that compared nothing"
        );
    }

    #[test]
    fn a_stall_before_a_day_of_comparing_nothing_is_told_as_one() {
        // A Mac took it once and the run stopped unfinished, then nothing
        // compared it for the day: the owner hears a Mac took it, not that
        // none did.
        let state = state("mac-stalled-then-uncompared");
        let check = crate::macs::check("s");
        state.set_heads("h", "h").unwrap();
        state
            .keep_settling(
                &check,
                &json!({"kind": "mac", "merge": "m1", "test": check, "since": 0, "after": 0}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m1", &check, &[STALL, UNCOMPARED]);
        rounds_past_rests(&world, &state, "s", 3);
        let told = findings(&state);
        let log = state.log("m1", &check, 1).display().to_string();
        assert!(
            told.iter().any(|finding| finding["kind"] == "mac-unrun"
                && finding["commit"] == "m1"
                && finding["stalled_once"] == true
                && finding["log"] == log.as_str()
                && finding.get("stalled").is_none()),
            "a stall before a day of comparing nothing was told as no Mac comparing it, as \
             two stalls, or without the log it wrote, {log}: {told:?}"
        );
    }

    #[test]
    fn a_stall_after_a_failure_names_the_log_it_wrote() {
        // Each run appends to the log of the failures before it, plus one,
        // so a stall after a failure wrote the second.
        let state = state("mac-failed-then-stalled");
        let check = crate::macs::check("s");
        state.set_heads("h", "h").unwrap();
        state
            .keep_settling(
                &check,
                &json!({"kind": "mac", "merge": "m1", "test": check, "since": 0, "after": 0}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m1", &check, &[1, STALL, UNCOMPARED]);
        rounds_past_rests(&world, &state, "s", 4);
        let (failed, stalled) = (
            state.log("m1", &check, 1).display().to_string(),
            state.log("m1", &check, 2).display().to_string(),
        );
        let told = findings(&state);
        assert!(
            told.iter().any(|finding| finding["kind"] == "mac-unrun"
                && finding["failed_log"] == failed.as_str()
                && finding["stalled_once"] == true
                && finding["log"] == stalled.as_str()),
            "a stall after a failure wasn't told with both logs, {failed} and {stalled}: \
             {told:?}"
        );
    }

    #[test]
    fn a_first_failure_or_stall_past_the_day_is_still_confirmed() {
        // A run begun late in the day can end past it: its failure is
        // confirmed and told, and its stall told as one, rather than
        // either told as no Mac comparing it.
        for (kind, exits) in [("failed", [1, 1]), ("stalled", [STALL, STALL])] {
            let state = state(&format!("mac-late-{kind}"));
            let check = crate::macs::check("s");
            state.set_heads("h", "h").unwrap();
            state
                .keep_settling(
                    &check,
                    &json!({"kind": "mac", "merge": "m1", "test": check, "since": 0, "after": 0}),
                )
                .unwrap();
            let world = Stand {
                head: "h".into(),
                merges: names("h"),
                changed: changed("vm-a"),
                ..Stand::default()
            }
            .exits("m1", &check, &exits)
            // Main's head still fails, so it wasn't fixed forward.
            .exits("h", &check, &[1, 1]);
            round(&world, &state, "s").unwrap();
            assert!(
                findings(&state).is_empty() && !state.settling().is_empty(),
                "a first {kind} run past the day was told rather than rested"
            );
            rounds_past_rests(&world, &state, "s", 3);
            let told = findings(&state);
            let broke = blamed(&state);
            if kind == "failed" {
                assert!(
                    !broke.is_empty() && told.iter().all(|finding| finding["kind"] != "mac-unrun"),
                    "a failure confirmed past the day wasn't told, or was told as unrun: \
                     {told:?}"
                );
            } else {
                assert!(
                    broke.is_empty()
                        && told
                            .iter()
                            .any(|finding| finding["kind"] == "mac-unrun"
                                && finding["stalled"] == true),
                    "two stalls past the day weren't told as a stall: {told:?}"
                );
            }
        }
    }

    #[test]
    fn a_mac_comparison_is_never_narrowed_to_its_subtests() {
        // A narrowed name would reach the Mac as a base git can't read, so
        // a failure there is confirmed only by a second whole run, and one
        // that compared nothing confirms nothing.
        let state = state("mac-uncompared-apart");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("m1", &check, &[1, UNCOMPARED]);
        round(&world, &state, "s").unwrap();
        let mut rested = state.settling().remove(0);
        rested["after"] = json!(0);
        state.keep_settling(&check, &rested).unwrap();
        round(&world, &state, "s").unwrap();
        let narrowed: Vec<(String, String)> = world
            .built()
            .into_iter()
            .filter(|(_, built)| built.contains("::"))
            .collect();
        assert!(
            narrowed.is_empty(),
            "a Mac's comparison was narrowed to its subtests: {narrowed:?}"
        );
        assert_eq!(
            world
                .built()
                .iter()
                .filter(|(_, built)| *built == check)
                .count(),
            2,
            "a Mac's failure wasn't confirmed by a second whole run: {:?}",
            world.built()
        );
        assert!(
            blamed(&state).is_empty(),
            "a merge was told as broken for a second run that compared nothing"
        );
        assert!(
            state.settling().iter().any(|job| job["merge"] == "m1"),
            "a comparison whose second run compared nothing wasn't kept to try again"
        );
    }

    #[test]
    fn a_rest_further_off_than_the_longest_is_due() {
        // A clock that stepped back leaves a rest set before it far ahead.
        let state = state("mac-rest-stepped");
        let check = crate::macs::check("s");
        state.set_heads("h", "h").unwrap();
        state
            .keep_settling(
                &check,
                &json!({
                    "kind": "mac", "merge": "m1", "test": check, "since": now(),
                    "after": now() + 10 * 24 * 60 * 60,
                }),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m1", &check, &[0]);
        round(&world, &state, "s").unwrap();
        assert!(
            world.built().contains(&("m1".to_owned(), check.clone())),
            "a rest ten days off, past the longest, wasn't taken up: {:?}",
            world.built()
        );
    }

    #[test]
    fn a_mac_comparison_that_stalled_twice_is_told_to_its_owner() {
        // A comparison a builder took that stalled twice compared nothing,
        // and was let go as if it had passed, unchecked and unsaid.
        let state = state("mac-stalled");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[STALL, STALL]);
        round(&world, &state, "s").unwrap();
        assert!(
            findings(&state).is_empty() && !state.settling().is_empty(),
            "a Mac's first stall was told, or not rested before the next run"
        );
        rounds_past_rests(&world, &state, "s", 3);
        let told: Vec<Value> = findings(&state)
            .into_iter()
            .filter(|finding| finding["kind"] == "mac-unrun" && finding["stalled"] == true)
            .collect();
        assert!(
            told.iter()
                .any(|finding| finding["commit"] == "m1" && finding["owner_pr"] == 2),
            "a Mac's comparison that stalled twice wasn't told to its owner: {told:?}"
        );
        let stalled = state.log("m1", &check, 1).display().to_string();
        assert!(
            told.iter()
                .all(|finding| finding["log"] == stalled.as_str()),
            "a stall was told without the log of its last run, {stalled}: {told:?}"
        );
        assert!(
            state.settling().is_empty(),
            "a Mac's comparison told as stalled was still kept to try again"
        );
        assert!(
            blamed(&state).is_empty(),
            "a merge was told as broken for a comparison that compared nothing"
        );
    }

    #[test]
    fn a_mac_comparison_that_compared_nothing_rests_before_it_is_tried_again() {
        // On 17 November a hold on the Mac's load stopped 135 comparisons
        // before a builder took them, and 65 merges were let go unchecked.
        let state = state("mac-uncompared");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[UNCOMPARED]);
        round(&world, &state, "s").unwrap();
        let sent = world
            .built()
            .iter()
            .filter(|(commit, built)| commit == "m1" && *built == check)
            .count();
        assert_eq!(
            sent, 1,
            "a comparison that compared nothing was sent again in the same round"
        );
        let kept: Vec<Value> = state.settling();
        assert!(
            kept.iter().any(|job| job["kind"] == "mac"
                && job["merge"] == "m1"
                && job["after"]
                    .as_u64()
                    .is_some_and(|after| (now() + 9 * 60..=now() + 10 * 60).contains(&after))),
            "a comparison that compared nothing wasn't kept to rest ten minutes: {kept:?}"
        );
        round(&world, &state, "s").unwrap();
        assert_eq!(
            world
                .built()
                .iter()
                .filter(|(commit, built)| commit == "m1" && *built == check)
                .count(),
            1,
            "a comparison resting was taken up again by the next round"
        );
        assert!(
            findings(&state).is_empty(),
            "a comparison that compared nothing was told as a finding at once"
        );
        assert!(
            blamed(&state).is_empty(),
            "a merge was told as broken for a comparison that compared nothing"
        );
    }

    #[test]
    fn a_failure_a_mac_saw_before_two_stalls_is_told_with_its_log() {
        let state = state("mac-failed-then-stalled");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[1, STALL, STALL]);
        rounds_past_rests(&world, &state, "s", 4);
        let log = state.log("m1", &check, 1).display().to_string();
        let stalled = state.log("m1", &check, 2).display().to_string();
        let told = findings(&state);
        assert!(
            told.iter().any(|finding| finding["kind"] == "mac-unrun"
                && finding["stalled"] == true
                && finding["failed_log"] == log.as_str()
                && finding["log"] == stalled.as_str()),
            "a failure a Mac saw before two stalls wasn't told with its log and the \
             stalls' last, {stalled}: {told:?}"
        );
    }

    #[test]
    fn a_resting_mac_comparison_keeps_its_rest_when_its_merge_is_handed_again() {
        // A round that ends unfinished hands its merges again from the same
        // base, and one resting would lose its rest and its day.
        let state = state("mac-rest-kept");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[UNCOMPARED]);
        round(&world, &state, "s").unwrap();
        let resting = state.settling();
        let settler = Settler::new(&world, &state);
        hand_skipped_macs(&world, &settler, "s", "h").unwrap();
        assert!(
            !settler.holds(&check),
            "a resting comparison was handed again and queued"
        );
        assert_eq!(
            state.settling(),
            resting,
            "a resting comparison handed again lost its rest or its day"
        );
    }

    #[test]
    fn a_held_net_rests_a_mac_comparison_rather_than_sending_it() {
        let state = state("mac-held");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[UNCOMPARED]);
        round(&world, &state, "s").unwrap();
        let mut rested = state.settling().remove(0);
        // Handed three hours ago, so the hold's rest moves its day on.
        let since = now() - 3 * 60 * 60;
        rested["since"] = json!(since);
        rested["after"] = json!(0);
        state.keep_settling(&check, &rested).unwrap();
        *world.paused.lock().unwrap() = Some("a hold".into());
        round(&world, &state, "s").unwrap();
        assert_eq!(
            world
                .built()
                .iter()
                .filter(|(commit, built)| commit == "m1" && *built == check)
                .count(),
            1,
            "a held net sent a rested comparison"
        );
        let kept = state.settling();
        assert!(
            kept.iter().any(|job| job["merge"] == "m1"
                && job["since"] == since + 10 * 60
                && job["after"]
                    .as_u64()
                    .is_some_and(|after| (now() + 9 * 60..=now() + 10 * 60).contains(&after))),
            "a rested comparison a held net took up wasn't rested ten minutes again, its day \
             moved on by the rest: {kept:?}"
        );
    }

    #[test]
    fn a_mac_comparison_rests_longer_the_longer_it_has_waited_up_to_an_hour() {
        // Tried every ten minutes all day, a Mac outage would keep the
        // builders busy with comparisons that compare nothing.
        let state = state("mac-rest-grows");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[UNCOMPARED, UNCOMPARED, UNCOMPARED]);
        round(&world, &state, "s").unwrap();
        let mut rested = state.settling().remove(0);
        rested["since"] = json!(now() - 30 * 60);
        rested["after"] = json!(0);
        state.keep_settling(&check, &rested).unwrap();
        round(&world, &state, "s").unwrap();
        let after = state.settling()[0]["after"].as_u64().unwrap_or(0);
        assert!(
            (now() + 29 * 60..=now() + 31 * 60).contains(&after),
            "a comparison half an hour unanswered didn't rest half an hour: {} s",
            after.saturating_sub(now())
        );
        let mut rested = state.settling().remove(0);
        rested["since"] = json!(now() - 2 * 60 * 60);
        rested["after"] = json!(0);
        state.keep_settling(&check, &rested).unwrap();
        round(&world, &state, "s").unwrap();
        let after = state.settling()[0]["after"].as_u64().unwrap_or(0);
        assert!(
            (now() + 59 * 60..=now() + 60 * 60).contains(&after),
            "a comparison two hours unanswered didn't rest an hour: {} s",
            after.saturating_sub(now())
        );
        let sent = world.built().len();
        round(&world, &state, "s").unwrap();
        assert_eq!(
            world.built().len(),
            sent,
            "a comparison resting an hour was sent again before its rest ended"
        );
    }

    #[test]
    fn a_mac_comparison_told_and_let_go_is_not_handed_again() {
        // A round from the same base hands its merges again: one told
        // after a day would start another day of tries, and one told as
        // failed or let go as fixed forward would be compared and told
        // again.
        for kind in ["mac-unrun", "failed", "fixed-forward"] {
            let state = state(&format!("mac-told-kept-{kind}"));
            let check = crate::macs::check("s");
            let world = Stand {
                head: "h".into(),
                merges: names("m1 h"),
                changed: changed("vm-a"),
                mac_skipped: names("m1"),
                ..Stand::default()
            };
            state
                .find(&json!({
                    "kind": kind, "test": check, "commit": "m1", "since": 0, "at": now(),
                }))
                .unwrap();
            let settler = Settler::new(&world, &state);
            hand_skipped_macs(&world, &settler, "s", "h").unwrap();
            assert!(
                !settler.holds(&check) && state.settling().is_empty(),
                "a comparison with a {kind} finding was handed again"
            );
        }
    }

    #[test]
    fn a_merge_whose_gate_compared_a_mac_is_not_compared_again() {
        let state = state("mac-compared");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        round(&world, &state, "s").unwrap();
        let compared: Vec<(String, String)> = world
            .built()
            .into_iter()
            .filter(|(_, check)| crate::macs::base_of(check).is_some())
            .collect();
        assert!(
            compared.is_empty(),
            "a Mac's checks were compared where no gate skipped them: {compared:?}"
        );
    }

    #[test]
    fn the_net_runs_the_count_its_environment_says() {
        let said = |text: &str| counted(Some(std::ffi::OsStr::new(text)));
        assert_eq!(counted(None), (AT_ONCE, None), "with nothing said");
        assert_eq!(said("6"), (6, None), "a count said wasn't taken");
        assert_eq!(said(" 24\n"), (24, None), "space round a count");
        assert_eq!(said("32"), (32, None), "the count of 8 December's trial");
        assert_eq!(said("48"), (AT_MOST, None), "the most a machine may say");
        assert_eq!(said("3"), (SPLITS, None), "a search's own step");
        // Each count the net can't keep, the count it runs, and the
        // reason it gives: a wrong reason sends whoever reads it to
        // raise a count that was already too high.
        for (wrong, runs, reason) in [
            ("0", SPLITS, "is 0, under the 3 merges"),
            ("2", SPLITS, "is 2, under the 3 merges"),
            ("49", AT_MOST, "is 49, over the 48"),
            ("120", AT_MOST, "is 120, over the 48"),
            (
                "18446744073709551615",
                AT_MOST,
                "is 18446744073709551615, over the 48",
            ),
            ("-1", SPLITS, "is \"-1\", which is no count"),
            ("six", SPLITS, "is \"six\", which is no count"),
            ("6.5", SPLITS, "is \"6.5\", which is no count"),
            ("", AT_ONCE, "is set to nothing"),
            (" \n", AT_ONCE, "is set to nothing"),
        ] {
            let (count, why) = said(wrong);
            assert_eq!(count, runs, "what {wrong:?} runs");
            let why = why.expect("a count the net can't keep went unsaid");
            assert!(
                why.starts_with(AT_ONCE_SAID) && why.contains(reason),
                "what's said of {wrong:?} doesn't name what to set and why: {why}"
            );
        }
        // A value that isn't text is escaped as it's said, as any other
        // that is no number, so a terminal reading the log acts on none
        // of it.
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let (count, why) = counted(Some(std::ffi::OsStr::from_bytes(b"\x1b\xff")));
            assert_eq!(count, SPLITS, "a value that isn't text");
            let why = why.expect("a value that isn't text went unsaid");
            assert!(
                why.contains("which is no count") && !why.contains('\x1b'),
                "what's said of bytes that are no text: {why:?}"
            );
        }
        // Each search still gets a step's merges, and one always runs.
        // Past 24 no more search side by side than at it.
        let rooms = [
            (12, 4),
            (6, 2),
            (5, 1),
            (3, 1),
            (24, 8),
            (32, 8),
            (48, 8),
            (2, 1),
            (0, 1),
        ];
        for (room, searches) in rooms {
            assert_eq!(
                searches_in(room),
                searches,
                "searches side by side with room for {room}"
            );
        }
    }

    #[test]
    fn the_nets_log_and_its_state_say_the_count_it_runs_and_what_a_machine_may_see() {
        // The net's own log is where its day is read from: a count said on
        // standard error alone left it silent on which count a net ran at.
        // What a machine may see is worked out here by hand for each count:
        // the round, the quick look, each search's merges twice over with
        // its ask of main's newest head, the six that settle alone and
        // the eight behind their rounds.
        let log =
            |state: &State| fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        for (count, at_most) in [
            (3, 3 + 3 + 2 * (3 + 1) + 6 + 8),
            (6, 6 + 6 + 2 * (6 + 3 + 2) + 6 + 8),
            (12, 12 + 12 + 2 * (12 + 6 + 4 + 3 + 4) + 6 + 8),
            (
                24,
                24 + 24 + 2 * (24 + 12 + 8 + 6 + 4 + 4 + 3 + 3 + 8) + 6 + 8,
            ),
            // Past 24 the searches take no more, so only the round and
            // the quick look grow.
            (
                32,
                32 + 32 + 2 * (24 + 12 + 8 + 6 + 4 + 4 + 3 + 3 + 8) + 6 + 8,
            ),
            (
                48,
                48 + 48 + 2 * (24 + 12 + 8 + 6 + 4 + 4 + 3 + 3 + 8) + 6 + 8,
            ),
        ] {
            assert_eq!(most(count), at_most, "the most at once at {count}");
            let state = state("count-said").at_once(count);
            count_told(&state, None);
            let said = log(&state);
            assert_eq!(said.lines().count(), 1, "{said}");
            assert!(
                said.contains(&format!("runs {count} VM tests at once"))
                    && said.contains(&format!("up to {at_most} runs at once")),
                "the log doesn't say the count and what a machine may see: {said}"
            );
            assert_eq!(state.count(), Some((count as u64, None)), "kept for status");
        }
        for count in 3..=AT_MOST {
            assert!(
                most(count) <= 256,
                "the most a machine may see at {count} passes the 256 callers a \
                 sandbox's door to the nix store takes: {}",
                most(count)
            );
        }
        let (count, why) = counted(Some(std::ffi::OsStr::new("2")));
        let wrong = state("count-wrong").at_once(count);
        count_told(&wrong, why.as_deref());
        let said = log(&wrong);
        let lines: Vec<&str> = said.lines().collect();
        assert_eq!(lines.len(), 2, "{said}");
        assert!(
            lines[0].contains("MERGE_NET_AT_ONCE is 2, under the 3")
                && lines[0].contains("so the net runs 3: say a count from 3 to 48")
                && lines[0].contains("start its unit again"),
            "the log doesn't say first what was wrong and what to do: {said}"
        );
        assert!(lines[1].contains("runs 3 VM tests at once"), "{said}");
        assert_eq!(
            wrong.count(),
            Some((3, why)),
            "what was wrong, kept for status"
        );
    }

    #[test]
    fn a_round_runs_as_many_at_once_as_its_state_says() {
        // On 5 December a machine with less room was to say three, and no
        // test ran a round at any count but twelve: a reader of the count
        // that took twelve whatever was said would have gone unseen.
        // The first runs each wait for as many as were told to have begun,
        // so a loaded machine that starts them slowly counts them all the
        // same: every other run here begins later than a run lasts, which
        // reads a run short where none waits. A count too high is still
        // seen only while the runs last.
        for count in [3, 6] {
            let state = state("count-round").at_once(count);
            let tests: Vec<String> = (0..=2 * count).map(|n| format!("vm-{n}")).collect();
            let world = Stand {
                head: "h".into(),
                merges: names("h"),
                changed: changed(&tests.join(" ")),
                runs_for: Duration::from_millis(100),
                begins_late: Duration::from_millis(150),
                full_at_newest: count,
                ..Stand::default()
            };
            round(&world, &state, "s").unwrap();
            assert_eq!(world.built().len(), tests.len(), "every test ran once");
            assert!(
                world.waited_out.lock().unwrap().is_empty(),
                "a round told {count} never had as many begun before one ended: {:?}",
                world.waited_out.lock().unwrap()
            );
            let most = world.going.lock().unwrap().1;
            assert_eq!(most, count, "a round told {count} ran {most} at once");
        }
    }

    #[test]
    fn a_round_runs_wider_by_as_many_as_other_machines_take_at_once() {
        // Where the plan sends every test of a kind, a test waiting on
        // another machine takes none of the net's own count: the round
        // runs that count and as many more as the plan has out at once.
        let (count, wide) = (3, 2);
        let state = state("count-wide").at_once(count);
        let tests: Vec<String> = (0..=2 * (count + wide))
            .map(|n| format!("vm-{n}"))
            .collect();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed(&tests.join(" ")),
            runs_for: Duration::from_millis(100),
            begins_late: Duration::from_millis(150),
            full_at_newest: count + wide,
            wide,
            ..Stand::default()
        };
        round(&world, &state, "s").unwrap();
        assert_eq!(world.built().len(), tests.len(), "every test ran once");
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "a round {wide} wider than {count} never had as many begun before one ended: {:?}",
            world.waited_out.lock().unwrap()
        );
        let most = world.going.lock().unwrap().1;
        assert_eq!(
            most,
            count + wide,
            "a round told {count}, and {wide} wider, ran {most} at once"
        );
        assert_eq!(
            *world.widened.lock().unwrap(),
            1,
            "a round asks how much wider it runs once, as it begins"
        );
    }

    #[test]
    fn a_wider_round_builds_no_more_here_at_once_than_its_own_count() {
        // On a day no other machine takes a run, every test of the wider
        // round is built here after all: its count holds them.
        let (count, wide) = (3, 2);
        let state = state("count-wide-here").at_once(count);
        let tests: Vec<String> = (0..=2 * (count + wide))
            .map(|n| format!("vm-{n}"))
            .collect();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed(&tests.join(" ")),
            runs_for: Duration::from_millis(100),
            wide,
            built_here: true,
            ..Stand::default()
        };
        round(&world, &state, "s").unwrap();
        assert_eq!(world.built().len(), tests.len(), "every test ran once");
        let most = world.going.lock().unwrap().1;
        assert_eq!(
            most, count,
            "a round told {count}, and {wide} wider, built {most} here at once"
        );
    }

    #[test]
    fn a_rounds_count_holds_whatever_is_asked_or_read_after_it_began() {
        // The plan can go while a wide round runs, and the quick look
        // beside it then asks and is told nothing is wider. The round's
        // builds keep to its count all the same, and the quick look's,
        // which no wide round holds, to its own.
        let (count, wide) = (3, 2);
        let state = state("count-wide-kept").at_once(count);
        let names = |opens: &str| -> Vec<String> {
            (0..4 * (count + wide))
                .map(|n| format!("{opens}-{n}"))
                .collect()
        };
        let (round, beside) = (names("vm"), names("quick"));
        let world = Stand {
            head: "h".into(),
            runs_for: Duration::from_millis(60),
            wide,
            widens_once: true,
            built_here: true,
            // The round's first builds end only once one more than its
            // count has begun, which is a build of the quick look's.
            full_at_newest: count + 1,
            ..Stand::default()
        };
        std::thread::scope(|scope| {
            scope.spawn(|| attempt_all(&world, &state, "h", &round, &|_, _| {}));
            // Asked after the round, so the round is the one widened.
            while *world.widened.lock().unwrap() == 0 {
                std::thread::sleep(Duration::from_millis(1));
            }
            scope.spawn(|| attempt_all(&world, &state, "h", &beside, &|_, _| {}));
        });
        assert_eq!(
            world.built().len(),
            round.len() + beside.len(),
            "every test of both ran once"
        );
        let most = world.going.lock().unwrap().1;
        assert!(
            most <= 2 * count,
            "a round of {count}, {wide} wider, and a quick look of {count} beside it built \
             {most} here at once"
        );
        // A quick look that waited at the round's gate would leave the
        // round's first builds waiting out their time for it, and the
        // two together at the round's own count.
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "a quick look beside a round of {count} began no build while the round's went: {:?}",
            world.waited_out.lock().unwrap()
        );
        assert!(
            most > count,
            "a quick look beside a round of {count} waited for the round's builds: {most} \
             were built here at once"
        );
    }

    #[test]
    fn a_search_alone_tries_as_many_merges_a_step_as_its_state_says() {
        // A search alone takes the round's room for its step, two runs to
        // a merge: at three, three merges of the twelve behind the head.
        // Past 24 it takes 24, of the 29 behind the head. On 10 December
        // a machine at a load of 225 on 96 cores had begun 46 of the 48
        // runs when the first ended, a tenth of a second in, and the test
        // failed a change that touched none of this: each run of the
        // first step now waits for that step's whole count to have begun,
        // which is where the most at once is read, no later step being
        // larger. Every other run begins later than a run lasts, which
        // reads the step short where none waits.
        for (count, behind, tries) in [(3, 13, 3), (6, 13, 6), (32, 30, 24)] {
            let state = state("count-search").at_once(count);
            state.set_heads("s", "s").unwrap();
            let merges: Vec<String> = (1..=behind).map(|n| format!("m{n}")).collect();
            let mut world = Stand {
                head: format!("m{behind}"),
                merges: merges.clone(),
                changed: changed("vm-a"),
                runs_for: Duration::from_millis(100),
                begins_late: Duration::from_millis(150),
                full_before: FAILURES * tries,
                ..Stand::default()
            };
            for commit in &merges {
                world = world.exits(commit, "vm-a", &[1, 1]);
            }
            assert_eq!(
                round(&world, &state, "s").unwrap(),
                Round::Failed(format!("m{behind}"))
            );
            assert!(
                world.waited_out.lock().unwrap().is_empty(),
                "a search told {count} never had a step's runs begun before one ended: {:?}",
                world.waited_out.lock().unwrap()
            );
            let most = world.going.lock().unwrap().1;
            assert_eq!(
                most,
                FAILURES * tries,
                "a search told {count} ran {most} at once"
            );
        }
    }

    #[test]
    fn a_round_starts_its_longest_tests_first() {
        // On 14 November the round from 05:18 started vm-guide-installs,
        // 26 minutes long, 46 minutes in, by its name, and ended with it.
        let state = state("longest-first");
        let log = state.log("s", "vm-a", 1);
        let quick = names("vm-a vm-b vm-c vm-d vm-e vm-f vm-g vm-h vm-i vm-j vm-k vm-l");
        for test in &quick {
            state
                .record("s", test, Ran::Passed, Some(0), &log, 60)
                .unwrap();
        }
        state
            .record("s", "vm-m", Ran::Passed, Some(0), &log, trailing::FROM - 1)
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed(&format!("{} vm-m vm-n", quick.join(" "))),
            runs_for: Duration::from_millis(200),
            ..Stand::default()
        };
        round(&world, &state, "s").unwrap();
        let built = world.built();
        let first: Vec<&str> = built[..state.at_once]
            .iter()
            .map(|(_, test)| test.as_str())
            .collect();
        assert!(
            first.contains(&"vm-m"),
            "vm-m, the longest, waited for a quick test to end: {first:?}"
        );
        assert!(
            first.contains(&"vm-n"),
            "vm-n, never seen to pass, waited for a quick test to end: {first:?}"
        );
    }

    #[test]
    fn a_round_starts_a_test_another_machine_takes_ahead_of_its_longest() {
        // 10 December: the round at aa98a7391195 sent its second test
        // for another machine 25 minutes in, at its turn by length,
        // and ended with it, 16 minutes after the first was sent.
        let state = state("away-first");
        let log = state.log("s", "vm-a", 1);
        let slower = names("vm-a vm-b vm-c vm-d vm-e vm-f vm-g vm-h vm-i vm-j vm-k vm-l vm-m");
        for test in &slower {
            state
                .record("s", test, Ran::Passed, Some(0), &log, 600)
                .unwrap();
        }
        state
            .record("s", "vm-far", Ran::Passed, Some(0), &log, 60)
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed(&format!("{} vm-far", slower.join(" "))),
            runs_for: Duration::from_millis(200),
            sent_away: names("vm-far"),
            ..Stand::default()
        };
        assert!(
            slower.len() > state.at_once,
            "the round would start every test at once, and so shows nothing"
        );
        round(&world, &state, "s").unwrap();
        let place = world.built().iter().position(|(_, test)| test == "vm-far");
        assert!(
            place.is_some_and(|place| place < state.at_once),
            "vm-far, which another machine takes, waited its turn by length: {place:?}"
        );
    }

    #[test]
    fn the_order_tests_start_in_puts_those_sent_away_first_then_the_unseen_then_the_longest() {
        let checks = names("vm-quick vm-far vm-long vm-new vm-far-too");
        let lasted: std::collections::HashMap<String, u64> = [
            ("vm-quick", 60),
            ("vm-far", 30),
            ("vm-long", 890),
            ("vm-far-too", 700),
        ]
        .into_iter()
        .map(|(test, took)| (test.to_owned(), took))
        .collect();
        let order = longest_first(&checks, &lasted, &|check| check.starts_with("vm-far"));
        let started: Vec<&str> = order.iter().map(|&index| checks[index].as_str()).collect();
        assert_eq!(
            started,
            ["vm-far-too", "vm-far", "vm-new", "vm-long", "vm-quick"],
            "the tests started in another order"
        );
    }

    #[test]
    fn a_head_whose_checks_pass_is_the_next_base_and_runs_every_check_it_moved() {
        let state = state("passes");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a b vm-c"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        let mut built = world.built();
        built.sort();
        assert_eq!(
            built,
            vec![
                ("h".into(), "b".into()),
                ("h".into(), "vm-a".into()),
                ("h".into(), "vm-c".into())
            ]
        );
        assert_eq!(state.heads(), (Some("h".into()), Some("h".into())));
        assert_eq!(round(&world, &state, "s").unwrap(), Round::Idle);
        assert_eq!(
            world.built().len(),
            3,
            "a head already passed runs nothing again"
        );
    }

    #[test]
    fn the_checks_other_than_vm_tests_go_first() {
        assert_eq!(changed("vm-a b vm-c d").checks(), names("b d vm-a vm-c"));
    }

    /// One quick look, with what it found settled before it answers.
    fn quick(world: &dyn World, state: &State) -> Option<String> {
        let settler = Settler::new(world, state);
        let looked = std::thread::scope(|scope| {
            settler.start(scope);
            let looked = quick_beside(world, state, &settler);
            settler.close();
            looked
        });
        assert_eq!(settler.error(), None, "settling what it found failed");
        looked.expect("the quick look failed")
    }

    #[test]
    fn a_quick_look_tells_a_merge_that_breaks_a_check_and_leaves_vm_tests_be() {
        let state = state("quick");
        state.set_heads("s", "s").unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("each-mark-means-one-thing vm-b"),
            ..Stand::default()
        }
        .exits("h", "each-mark-means-one-thing", &[1, 1]);
        assert_eq!(quick(&world, &state), Some("h".into()));
        assert!(
            world.built().iter().all(|(_, check)| check != "vm-b"),
            "a quick look ran a VM test: {:?}",
            world.built()
        );
        assert_eq!(
            blamed(&state),
            names("h"),
            "the merge that broke the check wasn't told"
        );
        assert_eq!(
            state.quick(),
            Some("h".into()),
            "the head looked at isn't kept"
        );
        assert_eq!(
            state.heads(),
            (Some("s".into()), Some("s".into())),
            "a quick look moved the round's heads"
        );
        let built = world.built().len();
        assert_eq!(
            quick(&world, &state),
            None,
            "a head looked at was looked at again"
        );
        assert_eq!(
            world.built().len(),
            built,
            "a second look at one head ran something"
        );
    }

    #[test]
    fn a_quick_look_with_a_check_no_builder_took_asks_again_from_its_base() {
        let state = state("quick-unsent");
        state.set_heads("s", "s").unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("b"),
            ..Stand::default()
        }
        .exits("h", "b", &[UNSENT]);
        assert_eq!(quick(&world, &state), None);
        assert_eq!(
            state.quick(),
            None,
            "a look with a check not taken was kept"
        );
    }

    #[test]
    fn a_check_other_than_a_vm_test_that_fails_twice_has_its_merge_told() {
        let state = state("fails-other");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("each-mark-means-one-thing vm-b"),
            ..Stand::default()
        }
        .exits("h", "each-mark-means-one-thing", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("h"));
        assert_eq!(state.hold().unwrap()["test"], "each-mark-means-one-thing");
        assert!(
            state.hold_file().exists(),
            "a merge not yet running holds switches"
        );
    }

    #[test]
    fn a_hold_on_a_merge_the_machine_runs_lets_switches_through_and_is_still_told() {
        // 10 November: the net held main at 09:55 on #2798, which the
        // machine had run since 08:02, and kept three fixes off it.
        let state = state("already-runs");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("each-mark-means-one-thing"),
            running: names("h"),
            ..Stand::default()
        }
        .exits("h", "each-mark-means-one-thing", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("h"));
        assert!(!state.hold_file().exists(), "a switch read a hold");
        assert_eq!(state.hold().unwrap()["already_runs"], true);
    }

    #[test]
    fn a_hold_lets_switches_through_once_the_machine_runs_its_merge() {
        let state = state("comes-to-run");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "b" }))
            .unwrap();
        let mut world = Stand::default();
        crate::running::let_through_once_it_runs(&world, &state).unwrap();
        assert!(state.hold_file().exists(), "the machine doesn't run b yet");
        world.running = names("b");
        crate::running::let_through_once_it_runs(&world, &state).unwrap();
        assert!(!state.hold_file().exists(), "a switch still reads the hold");
        assert_eq!(state.hold().unwrap()["bad"], "b", "the hold is kept");
    }

    #[test]
    fn a_round_cut_short_takes_up_the_head_it_began_on() {
        let state = state("taken-up");
        state.set_heads("s", "s").unwrap();
        state.begin("h1").unwrap();
        let world = Stand {
            head: "h2".into(),
            merges: names("h1"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h1".into())
        );
        assert_eq!(world.built(), vec![("h1".into(), "vm-a".into())]);
        assert_eq!(
            state.under_way(),
            None,
            "a finished round is under way no longer"
        );
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h2".into())
        );
    }

    #[test]
    fn a_round_begun_is_written_down_until_it_ends() {
        let state = state("begun");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[UNSENT; SENDS as usize]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Unfinished("h".into())
        );
        assert_eq!(state.under_way(), Some("h".into()));
    }

    #[test]
    fn a_test_that_passed_at_a_commit_never_runs_there_again() {
        let state = state("never-again");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        assert_eq!(attempt(&world, &state, "h", "vm-a"), Outcome::Passed);
        assert_eq!(attempt(&world, &state, "h", "vm-a"), Outcome::Passed);
        assert_eq!(world.built().len(), 1);
    }

    #[test]
    fn a_run_no_builder_took_is_sent_again_and_is_no_failure() {
        let state = state("unsent");
        let world = Stand::default().exits("h", "vm-a", &[UNSENT, UNSENT, 0]);
        assert_eq!(attempt(&world, &state, "h", "vm-a"), Outcome::Passed);
        assert_eq!(state.runs("h", "vm-a"), vec![Ran::Passed]);
        let world = Stand::default().exits("h", "vm-b", &[UNSENT]);
        assert_eq!(attempt(&world, &state, "h", "vm-b"), Outcome::Unsent);
        assert_eq!(state.runs("h", "vm-b"), vec![]);
    }

    #[test]
    fn a_run_held_from_starting_is_no_outcome_of_its_test() {
        // A hold that lands while a test waits for its place keeps the
        // run from starting: nothing of the test ran, so nothing of it
        // is written, counted or said.
        let state = state("unstarted");
        let world = Stand::default().exits("h", "vm-a", &[UNSTARTED]);
        assert_eq!(
            attempt(&world, &state, "h", "vm-a"),
            Outcome::Unsent,
            "what a first run never started came to"
        );
        assert_eq!(
            state.runs("h", "vm-a"),
            vec![],
            "a run never started was written as one"
        );
        let world = Stand::default().exits("h", "vm-b", &[1, UNSTARTED]);
        assert_eq!(
            attempt(&world, &state, "h", "vm-b"),
            Outcome::Unsent,
            "what a second run never started came to"
        );
        assert_eq!(
            state.runs("h", "vm-b"),
            vec![Ran::Failed],
            "a second run never started was written beside the first's failure"
        );
        // The second run of a failure that names a subtest is that
        // subtest alone, which waits for a place as a whole test does.
        let world = Stand {
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("h", "vm-c", &[1])
        .exits("h", "vm-c::test_b", &[UNSTARTED]);
        assert_eq!(
            attempt(&world, &state, "h", "vm-c"),
            Outcome::Unsent,
            "what a subtest's run never started came to"
        );
        assert_eq!(
            state.runs("h", "vm-c"),
            vec![Ran::Failed],
            "a subtest's run never started was written beside the first's failure"
        );
        let said = said(&state);
        assert!(
            said.matches("(1 of 2)").count() == 2 && !said.contains("(2 of 2)"),
            "a run never started was said as a failure: {said}"
        );
    }

    #[test]
    fn a_test_that_fails_then_passes_is_quarantined_and_blames_no_merge() {
        let state = state("flaky");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 0]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(*world.put_in_quarantine.lock().unwrap(), names("vm-a"));
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert_eq!(findings(&state)[0]["kind"], "flaky");
        assert!(state.hold().is_none());
    }

    #[test]
    fn a_failure_is_confirmed_on_the_subtests_that_failed_alone() {
        let state = state("confirmed-apart");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 0])
        .exits("h", "vm-a::test_b", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into()),
            "test_b failing again alone confirms the failure"
        );
        let at_head: Vec<String> = world
            .built()
            .into_iter()
            .filter(|(commit, _)| commit == "h")
            .map(|(_, check)| check)
            .collect();
        assert_eq!(
            at_head,
            names("vm-a vm-a::test_b"),
            "the second run is test_b alone, not the whole test again"
        );
        assert_eq!(
            state.runs("h", "vm-a"),
            vec![Ran::Failed, Ran::Failed],
            "both runs count towards the whole test"
        );
    }

    #[test]
    fn a_failure_counted_on_another_machine_is_confirmed_by_a_whole_run() {
        // The subtests alone are built here, where a net that sends its
        // tests away has built nothing of the test: the second run is
        // the whole test, which the plan lays for a machine alone.
        let state = state("confirmed-away");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            failed_away: names("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("h", "vm-a::test_b", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into()),
            "the whole test failing again confirms the failure"
        );
        let at_head: Vec<String> = world
            .built()
            .into_iter()
            .filter(|(commit, _)| commit == "h")
            .map(|(_, check)| check)
            .collect();
        // The search that follows a failure made twice builds test_b
        // alone, after the two runs that made it.
        assert_eq!(
            at_head.get(..2),
            Some(names("vm-a vm-a").as_slice()),
            "the second run of a failure made on another machine wasn't the whole test"
        );
    }

    #[test]
    fn a_search_runs_whole_where_its_subtests_passed_alone_at_the_head() {
        let state = state("searched-whole-once-passed-apart");
        state.set_heads("s", "s").unwrap();
        state.make().unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("h", "vm-a::test_b", &[0])
        .exits("m2", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("m2"), "vm-a broke at m2");
        let alone: Vec<(String, String)> = world
            .built()
            .into_iter()
            .filter(|(_, check)| check == "vm-a::test_b")
            .collect();
        assert_eq!(
            alone,
            vec![("h".to_owned(), "vm-a::test_b".to_owned())],
            "test_b passed alone at the head, so the search ran vm-a whole from its first step"
        );
    }

    #[test]
    fn a_whole_search_takes_no_failure_in_other_subtests_than_the_heads_for_the_break() {
        // On 14 November #4404 was blamed for vm-desktop-launcher-finds-
        // sessions failing at the head in one subtest, from two runs at
        // #4404 where a slow kitty failed another.
        let state = state("failed-otherwise");
        state.set_heads("s", "s").unwrap();
        state.make().unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            fails_at: vec![("m1".into(), "test_c".into())],
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("h", "vm-a::test_b", &[0])
        .exits("m1", "vm-a", &[1, 1])
        .exits("m2", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(
            blamed(&state),
            names("m2"),
            "m1 failed only in test_c, not in test_b as at the head, so m2 broke vm-a"
        );
    }

    #[test]
    fn a_subtest_that_passes_alone_leaves_the_whole_test_to_say() {
        let state = state("unconfirmed-apart");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 0])
        .exits("h", "vm-a::test_b", &[0]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into()),
            "the whole test passing again makes it flaky"
        );
        let at_head: Vec<String> = world
            .built()
            .into_iter()
            .filter(|(commit, _)| commit == "h")
            .map(|(_, check)| check)
            .collect();
        assert_eq!(
            at_head,
            names("vm-a vm-a::test_b vm-a"),
            "test_b alone passed, so the whole test ran again to say"
        );
        assert!(
            blamed(&state).is_empty(),
            "a subtest that passes alone blames no merge"
        );
    }

    #[test]
    fn a_test_that_fails_twice_holds_the_switch_on_its_merge() {
        let state = state("fails");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("h"));
        let hold = state.hold().unwrap();
        assert_eq!(hold["bad"], "h");
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "failed");
        assert_eq!(found[0]["owner_pr"], 1);
        assert_eq!(
            state.heads(),
            (Some("h".into()), Some("h".into())),
            "the held test moves the base on"
        );
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Idle,
            "a head is failed once"
        );
    }

    /// The merges the net told as breaking a test, in the order of their
    /// names.
    fn blamed(state: &State) -> Vec<String> {
        let mut blamed: Vec<String> = told(state, "failed")
            .iter()
            .filter(|finding| finding["why"].is_null())
            .filter_map(|finding| finding["commit"].as_str().map(str::to_owned))
            .collect();
        blamed.sort();
        blamed
    }

    /// The findings of `kind` the net wrote.
    fn told(state: &State, kind: &str) -> Vec<Value> {
        let mut told = findings(state);
        told.retain(|finding| finding["kind"] == kind);
        told
    }

    #[test]
    fn a_break_is_told_with_every_merge_since_the_last_green_and_nothing_is_reverted() {
        let state = state("says-a-red");
        let world = Stand {
            head: "ccc".into(),
            merges: names("a bb ccc"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("bb", "vm-a", &[1])
        .exits("ccc", "vm-a", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("ccc".into())
        );
        let told = told(&state, "failed");
        assert_eq!(told.len(), 1, "a break wasn't told once: {told:?}");
        let told = &told[0];
        assert_eq!(
            (&told["test"], &told["commit"], &told["owner_pr"]),
            (&json!("vm-a"), &json!("bb"), &json!(2)),
            "the break wasn't told of the merge that made it: {told}"
        );
        assert_eq!(
            (&told["since"], &told["failed_at"], &told["merged_since"]),
            (&json!("s"), &json!("ccc"), &json!([1, 2, 3])),
            "the break wasn't told with the head the round compared from, the head it fails \
             at and every pull request merged between them: {told}"
        );
        assert!(
            world
                .ranges
                .lock()
                .unwrap()
                .contains(&("s".to_owned(), "ccc".to_owned())),
            "who merged since was read from another range than the round's"
        );
        let unmended = |kept: &Value| {
            ["revert_pr", "revert_error", "quarantine_pr", "reverting"]
                .iter()
                .all(|key| kept.get(key).is_none())
        };
        assert!(unmended(told), "the finding speaks of a revert: {told}");
        let hold = state.hold().expect("a break held no switch");
        assert_eq!(
            (&hold["test"], &hold["bad"], &hold["since"]),
            (&json!("vm-a"), &json!("bb"), &json!("s")),
            "the hold names another break: {hold}"
        );
        assert!(unmended(&hold), "the hold speaks of a revert: {hold}");
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains(
                "holds switches for vm-a: bb (#2) broke it and it fails at ccc; whoever merged \
                 it fixes it forward or reverts it, and the net reverts nothing"
            ),
            "the net didn't say whose the mending is: {log}"
        );
    }

    #[test]
    fn a_held_test_that_passes_again_is_told_as_mended_since_the_same_green() {
        let state = state("mended");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "b", "since": "s" }))
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("b h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert!(state.hold().is_none(), "a test that passes again is held");
        let told = told(&state, "mended");
        assert_eq!(told.len(), 1, "a mended test wasn't told once: {told:?}");
        assert_eq!(
            (&told[0]["test"], &told[0]["since"], &told[0]["head"]),
            (&json!("vm-a"), &json!("s"), &json!("h")),
            "a mended test wasn't told with the green its break was told since and the head \
             it passes at: {told:?}"
        );
    }

    #[test]
    fn a_macs_failure_is_told_to_its_merge_and_holds_no_switch() {
        let state = state("mac-told");
        let check = crate::macs::check("s");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            mac_skipped: names("m1"),
            ..Stand::default()
        }
        .exits("m1", &check, &[1, 1])
        .exits("h", &check, &[1, 1]);
        round(&world, &state, "s").unwrap();
        rounds_past_rests(&world, &state, "s", 3);
        let told = told(&state, "failed");
        assert_eq!(told.len(), 1, "a Mac's failure wasn't told once: {told:?}");
        assert_eq!(
            (&told[0]["test"], &told[0]["commit"], &told[0]["owner_pr"]),
            (&json!(check), &json!("m1"), &json!(2)),
            "a Mac's failure wasn't told of the merge it was compared at: {told:?}"
        );
        assert_eq!(
            (&told[0]["since"], &told[0]["failed_at"]),
            (&json!("s"), &json!("m1")),
            "a Mac's failure wasn't told since the commit its merge was compared with: {told:?}"
        );
        // No run at a later head can say a comparison at m1 passes, so a
        // hold on it would never clear.
        assert!(
            state.hold().is_none(),
            "a Mac's failure held switches: {:?}",
            state.hold()
        );
    }

    #[test]
    fn a_hold_said_names_the_merge_its_pull_request_and_where_it_fails() {
        let found = |pr| Bad {
            commit: "1b76ffc7eb210c0a464593e4ca72d1d7d1cfa409".to_owned(),
            pr,
            test: "vm-a".to_owned(),
            log: String::new(),
        };
        let head = "26912c0251d5b6c44340f7a65d9491df53e76f1c";
        let whose = "whoever merged it fixes it forward or reverts it, and the net reverts nothing";
        assert_eq!(
            holds_said(&found(Some(8188)), head, false),
            format!(
                "holds switches for vm-a: 1b76ffc7eb21 (#8188) broke it and it fails at \
                 26912c0251d5; {whose}"
            ),
            "a hold on a merge with a pull request was said otherwise"
        );
        assert_eq!(
            holds_said(&found(None), head, false),
            format!(
                "holds switches for vm-a: 1b76ffc7eb21 broke it and it fails at 26912c0251d5; \
                 {whose}"
            ),
            "a hold on a merge with no pull request was said otherwise"
        );
        // A hold on a merge the machine runs holds no switch, and the
        // line after it says why.
        assert_eq!(
            holds_said(&found(Some(8188)), head, true),
            format!(
                "keeps a hold that lets switches through for vm-a: 1b76ffc7eb21 (#8188) broke \
                 it and it fails at 26912c0251d5; {whose}"
            ),
            "a hold that lets switches through was said to hold them"
        );
    }

    #[test]
    fn a_hold_that_lets_switches_through_isnt_said_to_hold_them() {
        let state = state("hold-said-running");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            running: names("h"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        round(&world, &state, "s").unwrap();
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains("keeps a hold that lets switches through for vm-a: h (#1)")
                && !log.contains("holds switches"),
            "a hold on a merge the machine runs was said to hold switches: {log}"
        );
    }

    #[test]
    fn whether_main_s_newest_head_fixed_it_is_asked_beside_the_search() {
        let state = state("forward-beside-search");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m1 m2 h"),
            changed: changed("vm-a"),
            newest_waits_for_search: true,
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("n", "vm-a", &[1, 1])
        .exits("m2", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("m2"));
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "the search began while main's newest head was still being tried"
        );
    }

    #[test]
    fn tests_failing_while_another_is_searched_for_ask_main_meanwhile() {
        let state = state("fixed-forward-meanwhile");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("a b c d e f g h"),
            changed: changed("vm-a vm-b"),
            together_at_newest: names("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("h", "vm-b", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "one test's search held the other's ask of main's newest head"
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert_eq!(state.hold(), None);
        let fixed: Vec<Value> = findings(&state)
            .into_iter()
            .filter(|found| found["kind"] == "fixed-forward")
            .map(|found| found["test"].clone())
            .collect();
        assert_eq!(fixed.len(), 2, "both tests are found fixed forward");
    }

    #[test]
    fn tests_failing_at_once_are_searched_side_by_side_and_each_told() {
        let state = state("side-by-side");
        state.set_heads("s", "s").unwrap();
        let mut world = Stand {
            head: "h".into(),
            merges: names("a b c d e f g h"),
            changed: changed("vm-a vm-b"),
            searched_together: names("vm-a vm-b"),
            ..Stand::default()
        };
        for commit in names("c d e f g h") {
            world = world.exits(&commit, "vm-a", &[1, 1]);
        }
        for commit in names("f g h") {
            world = world.exits(&commit, "vm-b", &[1, 1]);
        }
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "one test's search waited for another's to end"
        );
        assert_eq!(blamed(&state), names("c f"), "each test's merge is told");
    }

    #[test]
    fn a_test_failing_one_run_at_mains_newest_head_is_found_flaky_there() {
        // Before a search no merge is known to own it, so it goes to the
        // watcher unlisted rather than onto the list with nobody to mend it.
        let state = state("flaky-at-newest");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("n", "vm-a", &[1, 0]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "a test no merge owns was listed"
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert_eq!(state.hold(), None);
        let found = findings(&state);
        assert_eq!(
            (&found[0]["kind"], &found[0]["commit"]),
            (&json!("flaky"), &json!("n"))
        );
        assert!(
            found[0]["quarantine_error"]
                .as_str()
                .is_some_and(|why| why.contains("no owner")),
            "the finding didn't say why it went unlisted: {}",
            found[0]
        );
    }

    #[test]
    fn a_test_fixed_forward_since_its_round_began_holds_nothing() {
        let state = state("fixed-forward");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert_eq!(state.hold(), None);
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "fixed-forward");
        assert_eq!(found[0]["fixed_at"], "n");

        let state = super::tests::state("fixed-before-the-search");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("a b c d e f g h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        let mut built = world.built();
        built.sort();
        assert_eq!(
            built,
            [
                ("a", "vm-a"),
                ("a", "vm-a"),
                ("b", "vm-a"),
                ("b", "vm-a"),
                ("c", "vm-a"),
                ("c", "vm-a"),
                ("d", "vm-a"),
                ("d", "vm-a"),
                ("e", "vm-a"),
                ("e", "vm-a"),
                ("f", "vm-a"),
                ("f", "vm-a"),
                ("g", "vm-a"),
                ("g", "vm-a"),
                ("h", "vm-a"),
                ("h", "vm-a"),
                ("n", "vm-a"),
                ("n", "vm-a"),
            ]
            .map(|(commit, check)| (commit.to_owned(), check.to_owned())),
            "the search stops after its first step once main's head passes, each of its \
             commits and main's head run twice at once"
        );
        assert_eq!(
            state.heads(),
            (Some("h".into()), Some("h".into())),
            "the next round starts from the head and runs to main's newest"
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert_eq!(state.hold(), None);
        let found = findings(&state);
        assert_eq!(
            (&found[0]["kind"], &found[0]["commit"]),
            (&json!("fixed-forward"), &json!("h"))
        );

        let state = super::tests::state("still-broken");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("n", "vm-a", &[1, 1]);
        round(&world, &state, "s").unwrap();
        assert_eq!(blamed(&state), names("h"));
    }

    #[test]
    fn a_flaky_test_main_has_moved_is_listed_only_if_it_flakes_at_main_too() {
        // A round at h, behind main's newest head n, finds vm-a flaky.
        fn flaky_at_h(name: &str, at_n: &[i32]) -> (Stand, Scratch) {
            let state = state(name);
            state.set_heads("s", "s").unwrap();
            state.begin("h").unwrap();
            let world = Stand {
                head: "n".into(),
                merges: names("h"),
                changed: changed("vm-a"),
                ..Stand::default()
            }
            .exits("h", "vm-a", &[1, 0])
            .exits("n", "vm-a", at_n);
            round(&world, &state, "s").unwrap();
            (world, state)
        }

        let (world, _) = flaky_at_h("flaky-mended", &[0, 0]);
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "vm-a, flaky at h but passing at main's newest head n, was listed on h's word"
        );

        let (world, state) = flaky_at_h("flaky-still", &[1, 0]);
        assert_eq!(
            *world.put_in_quarantine.lock().unwrap(),
            names("vm-a"),
            "vm-a, flaky at h and at main's newest head n, wasn't listed"
        );
        assert_eq!(
            findings(&state)[0]["commit"],
            "n",
            "vm-a was listed on h's word, not n's"
        );
    }

    #[test]
    fn a_flaky_test_is_owned_by_the_newest_merge_that_moved_it() {
        let state = state("flaky-owner");
        // The stand-in's PR is a merge's name's length: bb is #2, ccc #3.
        let world = Stand {
            head: "ccc".into(),
            merges: names("a bb ccc"),
            changed: changed("vm-a"),
            same: names("ccc"),
            ..Stand::default()
        }
        .exits("ccc", "vm-a", &[1, 0]);
        round(&world, &state, "s").unwrap();
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "flaky");
        assert_eq!(
            found[0]["owner_pr"], 2,
            "not the head's #3, which moved nothing"
        );
    }

    #[test]
    fn a_merge_that_moved_the_whole_system_owns_no_flaky_test() {
        // bb moved every test, as a change to the system all tests boot
        // does; a moved the desktop tests alone.
        let round_of = |merges: &str, name: &str| {
            let state = state(name);
            let world = Stand {
                head: "bb".into(),
                merges: names(merges),
                changed: changed("vm-desktop-a vm-install-b"),
                still: vec![("a".into(), "vm-install-b".into())],
                ..Stand::default()
            }
            .exits("bb", "vm-desktop-a", &[1, 0]);
            round(&world, &state, "s").unwrap();
            findings(&state)[0]["owner_pr"].clone()
        };
        assert_eq!(
            round_of("a bb", "whole-system-passed-over"),
            1,
            "a, which moved the desktop alone, not bb"
        );
        assert_eq!(
            round_of("bb", "whole-system-alone"),
            Value::Null,
            "no merge moved it alone"
        );
    }

    #[test]
    fn a_flaky_test_no_merge_owns_is_told_not_listed() {
        // On 15 November five subtests of vm-desktop-launcher-finds-sessions
        // were listed at 2c22e609 owned by nobody, since only merges moving
        // the whole system had moved them, so nobody was told to mend them.
        let state = state("flaky-unowned");
        let world = Stand {
            head: "bb".into(),
            merges: names("bb"),
            changed: changed("vm-desktop-a vm-install-b"),
            still: vec![("a".into(), "vm-install-b".into())],
            ..Stand::default()
        }
        .exits("bb", "vm-desktop-a", &[1, 0]);
        round(&world, &state, "s").unwrap();
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "a flaky test with no owner was listed"
        );
        let found = findings(&state);
        assert!(
            found[0]["quarantine_error"]
                .as_str()
                .is_some_and(|why| why.contains("no owner")),
            "the finding didn't say it went unlisted for want of an owner: {}",
            found[0]
        );
    }

    #[test]
    fn a_test_s_family_is_the_words_its_name_opens_with() {
        assert_eq!(family("vm-desktop-opens-and-sets"), "vm-desktop");
        assert_eq!(family("vm-install"), "vm-install");
    }

    #[test]
    fn a_quarantined_test_that_fails_holds_nothing() {
        let state = state("quarantined");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            quarantined: names("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert_eq!(findings(&state)[0]["kind"], "failed-in-quarantine");
    }

    #[test]
    fn a_test_failing_only_in_its_listed_subtests_passes() {
        let state = state("listed-subtest");
        state.set_heads("s", "s").unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            listed_by_subtest: vec![("vm-a".into(), names("test_b"))],
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into()),
            "test_b, which failed, is listed"
        );
        assert!(
            blamed(&state).is_empty(),
            "a run failing only in a listed subtest was told as a break"
        );
        assert!(
            world.built().iter().all(|(at, _)| at == "h"),
            "nothing is searched: {:?}",
            world.built()
        );
    }

    #[test]
    fn a_listed_test_failing_in_a_subtest_it_doesnt_list_is_searched() {
        let state = state("unlisted-subtest");
        state.set_heads("s", "s").unwrap();
        state.make().unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 m3 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            listed_by_subtest: vec![("vm-a".into(), names("test_old"))],
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("h", "vm-a::test_b", &[1])
        .exits("m2", "vm-a::test_b", &[1, 1])
        .exits("m3", "vm-a::test_b", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(
            blamed(&state),
            names("m2"),
            "only test_old is listed, and test_b broke at m2"
        );
    }

    #[test]
    fn a_flaky_test_is_listed_by_the_subtest_that_failed() {
        let state = state("flaky-subtest");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 0]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(*world.put_in_quarantine.lock().unwrap(), names("vm-a"));
        assert_eq!(
            *world.quarantine_subtests.lock().unwrap(),
            [names("test_b").into_iter().collect::<BTreeSet<_>>()],
            "only test_b failed, so only it is listed"
        );
    }

    #[test]
    fn a_flaky_test_main_lists_by_subtests_failing_in_none_named_is_told_not_listed() {
        // At 20:11 on 13 November vm-desktop-launcher-finds-sessions timed
        // out once, naming no subtest, while main listed two of its
        // subtests; a list never lists such a test whole, so the change
        // came out empty, git refused it, and the net said it had failed.
        let state = state("flaky-held-subtest");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            listed_by_subtest: vec![("vm-a".into(), names("test_b"))],
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 0]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "main lists vm-a by test_b, yet the net listed it again"
        );
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "flaky", "its owner isn't told: {found:?}");
        assert!(
            found[0]["quarantine_error"].is_null(),
            "a test main lists was said to have failed listing: {found:?}"
        );
    }

    #[test]
    fn a_test_main_lists_is_left_be_while_main_cant_be_fetched() {
        let state = state("listed-unreachable");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("a b h"),
            changed: changed("vm-a"),
            listed_since: names("vm-a"),
            fetch_fails: Some("could not resolve host: github.com".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert!(
            world.built().iter().all(|(at, _)| at == "h"),
            "nothing is searched: {:?}",
            world.built()
        );
        assert_eq!(findings(&state)[0]["kind"], "failed-in-quarantine");
    }

    #[test]
    fn a_test_main_lists_since_its_round_began_holds_nothing() {
        let state = state("listed-since");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("a b h"),
            changed: changed("vm-a"),
            listed_since: names("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("n", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert_eq!(state.hold(), None);
        assert!(
            world.built().iter().all(|(at, _)| at == "h"),
            "nothing is searched: {:?}",
            world.built()
        );
        assert_eq!(findings(&state)[0]["kind"], "failed-in-quarantine");
    }

    /// A check that doesn't exist at a merge was never moved by it, so a
    /// search that reaches a merge from before a check was added says it
    /// read every merge, not that one didn't evaluate: the train told such
    /// a search as unread, never as one that found no owner. Here another
    /// family's test came in at m2, beside the test itself, so the search
    /// passes m2 over and reaches m1, where neither the other test nor,
    /// in the second world, the test itself is there yet.
    #[test]
    fn a_check_absent_at_an_older_merge_leaves_the_search_read() {
        let tests = ["vm-desktop-a".to_owned(), "vm-install-b".to_owned()];
        let unprovided = |checks: &[&str]| {
            ["s", "m1"]
                .iter()
                .flat_map(|commit| {
                    checks
                        .iter()
                        .map(|check| ((*commit).into(), (*check).into()))
                })
                .collect()
        };
        let other_new = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            unprovided: unprovided(&["vm-install-b"]),
            still: vec![("m1".into(), "vm-desktop-a".into())],
            ..Stand::default()
        };
        assert_eq!(
            owner_read(&other_new, "s", "m2", "vm-desktop-a", &tests),
            (None, None),
            "another family's test absent at an older merge was said not to evaluate"
        );
        let both_new = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            unprovided: unprovided(&["vm-install-b", "vm-desktop-a"]),
            ..Stand::default()
        };
        assert_eq!(
            owner_read(&both_new, "s", "m2", "vm-desktop-a", &tests),
            (None, None),
            "the test absent at a merge before it was added was said not to evaluate"
        );
    }

    #[test]
    fn a_bisect_starts_after_the_last_merge_known_to_pass() {
        let state = state("known");
        let log = state.log("m4", "vm-a", 1);
        state
            .record("m4", "vm-a", Ran::Passed, Some(0), &log, 0)
            .unwrap();
        let world = Stand {
            head: "m6".into(),
            merges: names("m1 m2 m3 m4 m5 m6"),
            changed: changed("vm-a"),
            missing: vec![("s".into(), "vm-a".into())],
            ..Stand::default()
        }
        .exits("m1", "vm-a", &[1, 1])
        .exits("m2", "vm-a", &[1, 1])
        .exits("m3", "vm-a", &[1, 1])
        .exits("m5", "vm-a", &[1, 1])
        .exits("m6", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m6".into())
        );
        assert_eq!(
            blamed(&state),
            names("m5"),
            "what fails before a recorded pass now is no merge's doing"
        );
    }

    #[test]
    fn the_merge_that_broke_a_test_is_found_among_several() {
        let state = state("bisect");
        let world = Stand {
            head: "m5".into(),
            merges: names("m1 m2 m3 m4 m5"),
            changed: changed("vm-a"),
            missing: vec![("s".into(), "vm-a".into())],
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1])
        .exits("m3", "vm-a", &[1])
        .exits("m4", "vm-a", &[1])
        .exits("m5", "vm-a", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m5".into())
        );
        assert_eq!(blamed(&state), names("m2"));
        assert!(
            world.built().contains(&("m1".into(), "vm-a".into())),
            "m1, before m2, passes"
        );
    }

    #[test]
    fn a_search_whose_subtests_pass_alone_at_its_head_runs_the_whole_test() {
        let state = state("subtests-pass-alone");
        state.set_heads("s", "s").unwrap();
        state.make().unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("m2", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(
            blamed(&state),
            names("m2"),
            "test_b passes alone even at the head, so only the whole test can say m2 broke it"
        );
    }

    #[test]
    fn subtests_that_pass_alone_at_the_last_merge_to_change_the_test_send_it_whole() {
        let state = state("subtests-pass-alone-before-head");
        state.set_heads("s", "s").unwrap();
        state.make().unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 m3 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            still: vec![("h".to_owned(), "vm-a".to_owned())],
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("m3", "vm-a", &[1, 1])
        .exits("m2", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(
            blamed(&state),
            names("m2"),
            "test_b passes alone at m3, the last merge to change vm-a, so only the whole test \
             can say m2 broke it"
        );
    }

    #[test]
    fn a_search_runs_only_the_subtest_that_failed_at_its_head() {
        let state = state("searches-a-subtest");
        state.set_heads("s", "s").unwrap();
        state.make().unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 m3 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("h", "vm-a::test_b", &[1])
        .exits("m2", "vm-a::test_b", &[1, 1])
        .exits("m3", "vm-a::test_b", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("m2"), "test_b broke at m2");
        let searched: Vec<(String, String)> = world
            .built()
            .into_iter()
            .filter(|(commit, _)| ["m1", "m2", "m3"].contains(&commit.as_str()))
            .collect();
        assert!(
            !searched.is_empty() && searched.iter().all(|(_, check)| check == "vm-a::test_b"),
            "each step ran only the subtest that failed in both runs at the head: {searched:?}"
        );
    }

    #[test]
    fn only_the_merges_that_changed_a_test_are_searched() {
        let state = state("searches-what-moved");
        state.set_heads("s", "s").unwrap();
        let unmoved = names("m1 m2 m4 m5 m6 m7 h");
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 m3 m4 m5 m6 m7 h"),
            changed: changed("vm-a"),
            still: unmoved
                .iter()
                .map(|merge| (merge.clone(), "vm-a".to_owned()))
                .collect(),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("m3"));
        let searched: Vec<String> = world
            .built()
            .into_iter()
            .map(|(commit, _)| commit)
            .filter(|commit| !["h", "m1", "m2"].contains(&commit.as_str()))
            .collect();
        assert!(
            searched.is_empty(),
            "only m3 changed vm-a, so nothing is run but the first merge and the one before m3: \
             {searched:?}"
        );
    }

    #[test]
    fn a_newest_head_building_the_failing_test_unchanged_isn_t_run() {
        let state = state("newest-unchanged");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            newest_builds_as: Some("h".into()),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert_eq!(blamed(&state), names("h"));
        assert!(
            !world.built().contains(&("n".into(), "vm-a".into())),
            "main's newest head builds vm-a as h does, so it fails there too"
        );
    }

    fn search_for(test: &str) -> Job {
        Job::Search {
            base: "s".into(),
            head: "h".into(),
            test: test.into(),
        }
    }

    #[test]
    fn a_test_main_lists_by_its_turn_is_not_searched() {
        let state = state("listed-by-its-turn");
        let world = Stand {
            head: "n".into(),
            merges: names("a b h"),
            changed: changed("vm-b"),
            listed_since: names("vm-b vm-w1 vm-w2 vm-w3 vm-w4"),
            ..Stand::default()
        }
        .exits("n", "vm-b", &[1, 1]);
        let settler = Settler::new(&world, &state);
        for test in names("vm-w1 vm-w2 vm-w3 vm-w4") {
            settler.hand(search_for(&test));
        }
        settler.hand(search_for("vm-b"));
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        assert!(
            world.built().iter().all(|(at, _)| at == "n"),
            "the test whose turn came after main listed it is searched"
        );
        assert!(
            blamed(&state).is_empty(),
            "a test main listed had a merge told as breaking it"
        );
        assert!(state.settling().is_empty(), "a job settled is still kept");
    }

    #[test]
    fn a_test_with_no_room_to_search_is_asked_beside_the_round() {
        // 13 November: the round at b7a81d60bf21 ran its tests to 08:02,
        // then ran five failed tests at main's newest head one by one as
        // it handed each on, and ended past 09:30.
        let state = state("asked-beside");
        let world = Stand {
            head: "n".into(),
            merges: names("a b h"),
            changed: changed("vm-b"),
            // So the four searches before it end at their turn.
            listed_since: names("vm-w1 vm-w2 vm-w3 vm-w4"),
            ..Stand::default()
        }
        .exits("n", "vm-b", &[0, 0]);
        let settler = Settler::new(&world, &state);
        for test in names("vm-w1 vm-w2 vm-w3 vm-w4") {
            settler.hand(search_for(&test));
        }
        settler.hand(search_for("vm-b"));
        assert!(
            world.built().is_empty(),
            "handing a test on ran it at main's newest head in the round's thread"
        );
        assert!(
            settler.holds("vm-b"),
            "the test with no room wasn't handed on"
        );
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        assert!(
            world.built().contains(&("n".to_owned(), "vm-b".to_owned())),
            "the test with no room wasn't asked at main's newest head"
        );
        assert!(
            blamed(&state).is_empty(),
            "a test fixed forward had a merge told as breaking it"
        );
    }

    #[test]
    fn a_round_ends_with_its_tests_while_its_search_waits() {
        // 10 November: the round begun at 08:13 ran its tests to 09:02 and
        // what they found to 10:31, and every merge since waited for it.
        let state = state("ends-with-its-tests");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        assert_eq!(
            round_beside(&world, &state, "s", &settler).unwrap(),
            Round::Failed("h".into())
        );
        assert!(blamed(&state).is_empty(), "the round waited for its search");
        assert!(settler.holds("vm-a"), "the search wasn't handed on");
        assert_eq!(state.heads().0.as_deref(), Some("h"));
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        assert_eq!(blamed(&state), names("h"));
        assert!(state.settling().is_empty(), "a job settled is still kept");
    }

    /// Keep one more pass of `test`, which took `seconds`: how long a
    /// test runs is read from its newest few (`State::lasted`).
    fn lasting(state: &State, test: &str, seconds: u64) {
        let log = state.log("s", test, 1);
        state
            .record("s", test, Ran::Passed, Some(0), &log, seconds)
            .unwrap();
    }

    /// As many tests as `count`, the first just long enough to run
    /// behind its round and each a second longer than the one before,
    /// by one pass kept in `state`.
    fn longs(state: &State, count: usize) -> Vec<String> {
        let tests: Vec<String> = (0..count).map(|n| format!("vm-long-{n}")).collect();
        for (longer, test) in (0..).zip(&tests) {
            lasting(state, test, trailing::FROM + longer);
        }
        tests
    }

    /// A state in which vm-long's one pass took long enough to go on
    /// behind its round, and vm-a's a second less.
    fn long(name: &str) -> Scratch {
        let state = state(name);
        lasting(&state, "vm-long", trailing::FROM);
        lasting(&state, "vm-a", trailing::FROM - 1);
        state
    }

    /// A head that moved vm-a and vm-long.
    fn long_at(head: &str) -> Stand {
        Stand {
            head: head.into(),
            merges: names(head),
            changed: changed("vm-a vm-long"),
            ..Stand::default()
        }
    }

    /// vm-long's run behind the round that compared `base` with `head`.
    fn behind(base: &str, head: &str) -> Job {
        Job::Trail {
            base: base.into(),
            head: head.into(),
            test: "vm-long".into(),
            beside: names("vm-a vm-long"),
        }
    }

    /// Let `settler` work through what it holds.
    fn settled(settler: &Settler) {
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
    }

    #[test]
    fn a_test_that_runs_long_goes_on_behind_its_round() {
        // 7 December: vm-desktop-keeps-pace took 26 minutes in a round
        // whose other tests took half that, the round took 65, and a
        // merge waited an hour to be judged.
        let state = long("trails");
        let world = long_at("h");
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        assert_eq!(
            (round, world.built(), settler.holds("vm-long")),
            (
                Ok(Round::Passed("h".into())),
                vec![("h".into(), "vm-a".into())],
                true
            ),
            "a round waited for a test that runs long, left a quicker one behind, or \
             handed the long one to no one"
        );
        settled(&settler);
        let log = said(&state);
        assert!(
            log.contains(
                "h passed every check it changed in the round, and isn't said green before \
                 these, which run long behind it, end there: vm-long"
            ) && log.contains("vm-long passed at h, behind its round"),
            "a round that left a test behind didn't say which, or its pass wasn't said: {log}"
        );
        assert_eq!(
            (world.built().last().cloned(), state.settling()),
            (Some(("h".into(), "vm-long".into())), Vec::new()),
            "a test left behind its round didn't run at the round's head, or kept its job"
        );
    }

    #[test]
    fn a_round_names_the_machine_a_run_was_counted_from() {
        // 9 December: the two tests that measure pace go to a machine
        // that runs little else, and whoever reads a round's line is
        // told which of its passes came from there.
        let state = long("elsewhere-named");
        let ran = |at: &str, test: &str, on: &str| (at.to_owned(), test.to_owned(), on.to_owned());
        let world = Stand {
            elsewhere: vec![
                ran("h", "vm-a", "one"),
                ran("h", "vm-long", "two"),
                ran("g", "vm-a", "four"),
            ],
            ..long_at("h")
        };
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        assert_eq!(
            round,
            Ok(Round::Passed("h".into())),
            "the round didn't pass"
        );
        settled(&settler);
        let log = said(&state);
        assert!(
            log.contains(
                "end there: vm-long; a pass of these was counted from another machine: \
                 vm-a on one, vm-long on two"
            ),
            "the round's line doesn't name the machines its runs were counted from, or names \
             one of another commit: {log}"
        );
        assert!(
            log.contains("vm-long passed at h, behind its round, on two"),
            "a pass behind its round doesn't name the machine it was counted from: {log}"
        );
    }

    #[test]
    fn a_pass_behind_a_round_that_goes_on_says_so_and_what_it_compares() {
        // 8 December: four lines "… passed at 75866ffc, behind its
        // round" came thirteen minutes before that round passed, and
        // were read as the round being past it.
        let state = long("trails-on");
        let world = long_at("h");
        let settler = Settler::new(&world, &state);
        let beside = names("vm-a vm-long");
        let passes = |base: &str, head: &str| {
            trailing::run(&settler, (&world, &state), (base, head), "vm-long", &beside).unwrap();
            let log = said(&state);
            let line = log.lines().last().unwrap_or_default();
            line[line.find("vm-long passed").unwrap_or(0)..].to_owned()
        };
        // The round at h, begun from s, goes on.
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let on = passes("s", "h");
        // It is over, as at most passes: no round is under way.
        state.set_heads("h", "h").unwrap();
        let over = passes("s", "h");
        // And the next round, at i, goes on, which isn't the test's.
        state.begin("i").unwrap();
        let next = passes("s", "h");
        assert_eq!(
            [on, over, next],
            [
                "vm-long passed at h, behind its round, which goes on still, comparing s \
                 with it",
                "vm-long passed at h, behind its round",
                "vm-long passed at h, behind its round",
            ],
            "a pass behind a round that goes on didn't say so with what the round \
             compares, or one behind a round that is over said it goes on"
        );
    }

    #[test]
    fn the_long_test_of_8_december_trails_and_the_next_longest_does_not() {
        // 8 December, the round at 953f2a19: vm-desktop-looks took
        // 1165 s and the next longest test 795 s. From twenty minutes
        // the round waited for the first; from ten the second and seven
        // like it would go behind a round, where four run at once.
        // Passes that built nothing make the first no shorter: that
        // day vm-desktop-keeps-pace passed in 5 s so, ran in the next
        // round as its shortest test, began last, and the round stood
        // 22 minutes for it alone.
        let state = state("trails-eighth");
        lasting(&state, "vm-long", 1165);
        let log = state.log("s", "vm-long", 1);
        for _ in 0..crate::state::NEWEST {
            state.record_unbuilt("s", "vm-long", &log, 5).unwrap();
        }
        lasting(&state, "vm-a", 795);
        let world = long_at("h");
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        assert_eq!(
            (
                round,
                world.built(),
                settler.holds("vm-long"),
                settler.holds("vm-a")
            ),
            (
                Ok(Round::Passed("h".into())),
                vec![("h".into(), "vm-a".into())],
                true,
                false
            ),
            "a round waited for a test of 1165 s, though its newest passes took 5 s, or \
             left one of 795 s behind it"
        );
        settled(&settler);
    }

    /// The head the net keeps as green, as `green.json` holds it.
    fn green(state: &State) -> serde_json::Value {
        fs::read_to_string(state.root.join("green.json"))
            .ok()
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .map_or(serde_json::Value::Null, |kept| kept["green"].clone())
    }

    #[test]
    fn a_head_is_green_only_once_what_ran_behind_its_round_passed_there() {
        // 14 December: the round at ddd4b600 passed with tests behind
        // it, its line was read as the head being green and said so to
        // those who cut from it, and vm-desktop-looks then failed
        // there twice.
        let state = long("green-after-its-tail");
        let world = long_at("h");
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        assert_eq!(
            (green(&state), said(&state).contains("is green")),
            (serde_json::Value::Null, false),
            "a head was kept or said as green while a test still ran behind its round"
        );
        settled(&settler);
        let log = said(&state);
        assert_eq!(
            (
                green(&state),
                log.contains(
                    "h is green: its round passed, and what ran long behind it passed there \
                     too: vm-long"
                )
            ),
            (json!("h"), true),
            "a head whose round passed, and the test behind it, wasn't kept and said as \
             green: {log}"
        );
    }

    #[test]
    fn a_head_with_nothing_behind_its_round_is_green_as_the_round_passes() {
        let state = state("green-at-once");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        let log = said(&state);
        assert_eq!(
            (
                green(&state),
                log.contains("h is green: its round passed, and nothing ran behind it")
            ),
            (json!("h"), true),
            "a head whose round passed with no test behind it wasn't kept and said as \
             green: {log}"
        );
    }

    #[test]
    fn a_head_where_a_check_no_longer_evaluates_isnt_green() {
        // Such a check is a finding and the round passes on the rest.
        let state = state("green-unevaluated");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: Changed {
                moved: names("vm-a"),
                broken: names("vm-b"),
            },
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        let log = said(&state);
        assert_eq!(
            (
                round,
                green(&state),
                log.contains("h isn't green: vm-b no longer evaluates there")
            ),
            (Ok(Round::Passed("h".into())), serde_json::Value::Null, true),
            "a head where a check no longer evaluates was kept as green: {log}"
        );
    }

    #[test]
    fn a_test_mended_in_a_round_another_test_fails_is_broken_no_more() {
        // A stall makes no hold, so the next round leaves the test be
        // unless its head moves it: g does, and mends it, in a round
        // another test stalls in; m mends that one.
        let state = state("green-mended-in-failed");
        let at = |head: &str, moved: &str| Stand {
            head: head.into(),
            merges: names(head),
            changed: changed(moved),
            ..Stand::default()
        };
        let world = at("f", "vm-t").exits("f", "vm-t", &[STALL, STALL]);
        let settler = Settler::new(&world, &state);
        let first = round_beside(&world, &state, "s", &settler);
        settled(&settler);
        let world = at("g", "vm-t vm-x").exits("g", "vm-x", &[STALL, STALL]);
        let settler = Settler::new(&world, &state);
        let second = round_beside(&world, &state, "f", &settler);
        settled(&settler);
        let world = at("m", "vm-x");
        let settler = Settler::new(&world, &state);
        let third = round_beside(&world, &state, "g", &settler);
        let log = said(&state);
        assert_eq!(
            ((first, second, third), green(&state)),
            (
                (
                    Ok(Round::Failed("f".into())),
                    Ok(Round::Failed("g".into())),
                    Ok(Round::Passed("m".into()))
                ),
                json!("m")
            ),
            "a test that passed in a round another test failed in stayed broken: {log}"
        );
    }

    #[test]
    fn a_test_no_builder_took_in_a_round_that_fails_is_kept_as_unheard_there() {
        // The next round compares with f, so nothing runs vm-t again
        // unless a later head moves it.
        let state = state("green-unsent-in-failed");
        let world = Stand {
            head: "f".into(),
            merges: names("f"),
            changed: changed("vm-t vm-x"),
            ..Stand::default()
        }
        .exits("f", "vm-t", &[UNSENT; SENDS as usize])
        .exits("f", "vm-x", &[STALL, STALL]);
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        let kept = fs::read_to_string(state.root.join("green.json")).unwrap_or_default();
        let kept: serde_json::Value = serde_json::from_str(&kept).unwrap_or_default();
        let broken = kept["broken"].as_array().cloned().unwrap_or_default();
        let unheard: Vec<_> = broken.iter().filter(|one| one["test"] == "vm-t").collect();
        assert_eq!(
            (round, unheard),
            (
                Ok(Round::Failed("f".into())),
                vec![&json!({"test": "vm-t", "head": "f", "how": "unheard"})]
            ),
            "a test no builder took in a round that failed wasn't kept as unheard: {}",
            said(&state)
        );
    }

    #[test]
    fn a_head_isnt_green_where_a_test_behind_its_round_fails_or_stalls_twice() {
        let state = long("green-failed-behind");
        let world = long_at("h").exits("h", "vm-long", &[1, 1]);
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        settled(&settler);
        let log = said(&state);
        assert_eq!(
            (
                green(&state),
                log.contains("h isn't green: vm-long failed there twice")
            ),
            (serde_json::Value::Null, true),
            "a head where a test failed twice behind its round was kept as green, or \
             wasn't said not to be: {log}"
        );
        let state = long("green-stalled-behind");
        let world = long_at("h").exits("h", "vm-long", &[STALL, STALL]);
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        settled(&settler);
        let log = said(&state);
        assert_eq!(
            (
                green(&state),
                log.contains("h isn't green: vm-long stalled there twice")
            ),
            (serde_json::Value::Null, true),
            "a head where a test stalled twice behind its round was kept as green, or \
             wasn't said not to be: {log}"
        );
    }

    #[test]
    fn a_head_whose_round_failed_isnt_green_though_what_ran_behind_it_passed() {
        let state = long("green-round-failed");
        let world = long_at("h").exits("h", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        assert_eq!(
            round_beside(&world, &state, "s", &settler),
            Ok(Round::Failed("h".into())),
            "a round whose quick test failed twice didn't fail"
        );
        settled(&settler);
        let log = said(&state);
        assert_eq!(
            (
                log.contains("vm-long passed at h, behind its round"),
                green(&state),
                log.contains("is green")
            ),
            (true, serde_json::Value::Null, false),
            "a head whose round failed was kept or said as green once the test behind it \
             passed, or that test didn't pass: {log}"
        );
    }

    #[test]
    fn a_test_that_passes_on_its_second_run_behind_its_round_leaves_the_head_green() {
        // A failure that passes on its second run is a sighting, as in
        // a round, which it doesn't fail.
        let state = long("green-flaky-behind");
        let world = Stand {
            changed: changed("vm-long"),
            ..long_at("h")
        }
        .exits("h", "vm-long", &[1, 0]);
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        settled(&settler);
        assert_eq!(
            green(&state),
            json!("h"),
            "a head whose one test behind its round passed on a second run wasn't kept as \
             green: {}",
            said(&state)
        );
    }

    #[test]
    fn a_round_that_keeps_its_base_tells_green_no_pass_of_its_own() {
        // The gate's refusal keeps the base, so the next head builds
        // the base's vm-t, which stalled there, and not this head's.
        let state = state("green-aside-round");
        let world = Stand::default();
        crate::green::handed(&state, "g", &[]);
        crate::green::broke(&state, "g", "vm-t", crate::green::Broke::Stalled);
        trailing::failed_round(&state, "g", (&[], &[]), false);
        crate::green::handed(&state, "j", &[]);
        trailing::failed_round(&state, "j", (&names("vm-t"), &[Outcome::Passed]), true);
        crate::green::handed(&state, "m", &[]);
        trailing::passed_round((&world, &state), "m", (&[], &names("vm-b")));
        let log = said(&state);
        assert_eq!(
            (green(&state), log.contains("vm-t (stalled twice at g)")),
            (serde_json::Value::Null, true),
            "a pass in a round that kept its base mended a break for the next head: {log}"
        );
    }

    #[test]
    fn what_is_broken_is_asked_of_a_builder_once_and_gone_only_by_its_word() {
        // Each ask alone is an evaluation on the round's own thread,
        // and a builder that doesn't answer says nothing is gone.
        for (name, answers) in [("green-gone-said", true), ("green-gone-unsaid", false)] {
            let state = state(name);
            let gone = |test: &str| ("j".to_owned(), test.to_owned());
            let world = Stand {
                missing: vec![gone("vm-a"), gone("vm-c")],
                unasked: if answers {
                    Vec::new()
                } else {
                    vec![gone("vm-c")]
                },
                ..Stand::default()
            };
            crate::green::handed(&state, "g", &[]);
            crate::green::broke(&state, "g", "vm-a", crate::green::Broke::Failed);
            crate::green::broke(&state, "g", "vm-c", crate::green::Broke::Stalled);
            crate::green::handed(&state, "j", &[]);
            trailing::passed_round((&world, &state), "j", (&[], &names("vm-b")));
            assert_eq!(
                (
                    green(&state) == json!("j"),
                    world.asked_lacking.load(Ordering::SeqCst)
                ),
                (answers, 1),
                "what is broken wasn't asked of a builder once, or was taken as gone \
                 without its word: {}",
                said(&state)
            );
        }
    }

    #[test]
    fn a_run_behind_its_round_no_builder_took_leaves_its_head_unsaid() {
        // Its job goes to the next round's head, so nothing is heard
        // of the test at this one.
        let state = long("green-unsent-behind");
        let world = long_at("h").exits("h", "vm-long", &[UNSENT]);
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        settled(&settler);
        let log = said(&state);
        assert_eq!(
            (
                green(&state),
                log.contains("is green"),
                log.contains("isn't green")
            ),
            (serde_json::Value::Null, false, false),
            "a head was said green, or not green, by a run no builder took: {log}"
        );
    }

    #[test]
    fn a_test_that_passes_behind_a_round_begun_again_counts_for_its_head() {
        // A round no builder took a test of is begun again at its
        // head. What passed behind the first is heard once, before
        // any round there passed, so the head waits on it from the
        // hand and not from the pass.
        let state = long("green-begun-again");
        let world = long_at("h").exits("h", "vm-a", &[UNSENT; SENDS as usize]);
        let settler = Settler::new(&world, &state);
        let first = round_beside(&world, &state, "s", &settler);
        // What `green.json` keeps of the tests a head still waits on.
        let left = || {
            let kept = fs::read_to_string(state.root.join("green.json")).unwrap_or_default();
            let kept: serde_json::Value = serde_json::from_str(&kept).unwrap_or_default();
            json!([kept["waits"][0]["head"], kept["waits"][0]["left"]])
        };
        let handed = left();
        settled(&settler);
        assert_eq!(
            (handed, left()),
            (json!(["h", ["vm-long"]]), json!(["h", []])),
            "a head didn't wait on the test behind its round from the hand, or didn't hear \
             it pass before a round there had: {}",
            said(&state)
        );
        let world = long_at("h");
        let settler = Settler::new(&world, &state);
        let second = round_beside(&world, &state, "s", &settler);
        settled(&settler);
        let log = said(&state);
        assert_eq!(
            (
                (first, second),
                green(&state),
                log.contains(
                    "h is green: its round passed, and what ran long behind it passed there \
                     too: vm-long"
                )
            ),
            (
                (
                    Ok(Round::Unfinished("h".into())),
                    Ok(Round::Passed("h".into()))
                ),
                json!("h"),
                true
            ),
            "a test that passed behind a round begun again wasn't counted for its head: {log}"
        );
    }

    #[test]
    fn a_test_that_fails_in_its_round_keeps_the_next_head_from_green_until_it_runs() {
        // A round runs only what its head moved, so the round after
        // one that failed can pass at a head as broken.
        let state = state("green-broke-in-round");
        let world = Stand {
            head: "g".into(),
            merges: names("g"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("g", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let failed = round_beside(&world, &state, "s", &settler);
        settled(&settler);
        let world = Stand {
            head: "j".into(),
            merges: names("j"),
            changed: changed("vm-b"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let passed = round_beside(&world, &state, "g", &settler);
        let log = said(&state);
        assert_eq!(
            (
                (failed, passed),
                green(&state),
                log.matches("g isn't green").count(),
                log.contains("g isn't green: vm-a failed there twice"),
                log.contains(
                    "j isn't green: its round passed without running what is broken and \
                     hasn't passed since: vm-a (failed twice at g)"
                )
            ),
            (
                (Ok(Round::Failed("g".into())), Ok(Round::Passed("j".into()))),
                serde_json::Value::Null,
                1,
                true,
                true
            ),
            "a head whose round didn't run a test that failed in the round before was \
             green, or the failure wasn't said once of its own head: {log}"
        );
    }

    #[test]
    fn a_test_that_fails_twice_behind_its_round_has_its_merge_held_and_told() {
        let state = long("trails-failing");
        let world = long_at("h").exits("h", "vm-long", &[1, 1]);
        let settler = Settler::new(&world, &state);
        assert_eq!(
            round_beside(&world, &state, "s", &settler),
            Ok(Round::Passed("h".into())),
            "a round waited for a test that runs long to fail"
        );
        settled(&settler);
        assert_eq!(
            (
                blamed(&state),
                state.hold().map(|hold| hold["test"].clone()),
                state.settling(),
                settler.error()
            ),
            (names("h"), Some(json!("vm-long")), Vec::new(), None),
            "a test that failed twice behind its round wasn't searched for, held and told, \
             or kept its job"
        );
    }

    #[test]
    fn a_flaky_or_stalled_test_behind_its_round_is_listed_or_told() {
        let state = long("trails-flaky");
        // Alone in its round, so the merge that moved it owns it.
        let world = Stand {
            changed: changed("vm-long"),
            ..long_at("h")
        }
        .exits("h", "vm-long", &[1, 0]);
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        settled(&settler);
        assert_eq!(
            (
                world.put_in_quarantine.lock().unwrap().clone(),
                state.settling()
            ),
            (names("vm-long"), Vec::new()),
            "a test flaky behind its round wasn't listed, or kept its job"
        );
        let state = long("trails-stalled");
        let world = long_at("h").exits("h", "vm-long", &[STALL, STALL]);
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        settled(&settler);
        assert_eq!(
            (told(&state, "stalled").len(), state.settling()),
            (1, Vec::new()),
            "a test that stalled twice behind its round wasn't told, or kept its job"
        );
    }

    #[test]
    fn a_run_behind_its_round_no_builder_took_is_taken_up_by_the_next_round() {
        let state = long("trails-unsent");
        let world = long_at("h").exits("h", "vm-long", &[UNSENT]);
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        settled(&settler);
        let kept = state.settling();
        assert_eq!(
            (kept.len(), settler.error(), settler.holds("vm-long")),
            (1, None, false),
            "a run no builder took behind its round let its job go, or ended in an error"
        );
        // The next build reads the job as it was kept, and runs it.
        let world = long_at("h");
        let settler = Settler::new(&world, &state);
        settler.take_up();
        settled(&settler);
        assert_eq!(
            (world.built(), state.settling()),
            (vec![("h".into(), "vm-long".into())], Vec::new()),
            "a run kept behind its round wasn't taken up again as it was kept: {kept:?}"
        );
    }

    #[test]
    fn a_test_left_be_or_with_another_job_kept_runs_in_its_round() {
        let both = vec![("h".into(), "vm-a".into()), ("h".into(), "vm-long".into())];
        let state = long("trails-left-be");
        let world = Stand {
            quarantined: names("vm-long"),
            ..long_at("h")
        };
        let settler = Settler::new(&world, &state);
        round_beside(&world, &state, "s", &settler).unwrap();
        let mut built = world.built();
        built.sort();
        assert_eq!(
            (built, settler.holds("vm-long")),
            (both.clone(), false),
            "a quarantined test that runs long was left behind its round"
        );
        let state = long("trails-searched");
        let world = long_at("h");
        let settler = Settler::new(&world, &state);
        settler.hand(search_for("vm-long"));
        round_beside(&world, &state, "s", &settler).unwrap();
        let mut built = world.built();
        built.sort();
        assert_eq!(
            (built, state.settling()[0]["kind"].clone()),
            (both, json!("search")),
            "a test a search is kept for was left behind its round, or took the search's job"
        );
    }

    #[test]
    fn a_later_round_takes_the_place_of_a_run_that_waits_behind_an_earlier_one() {
        let state = long("trails-replaced");
        let (first, second) = (long_at("h"), long_at("k"));
        let settler = Settler::new(&second, &state);
        round_beside(&first, &state, "s", &settler).unwrap();
        round_beside(&second, &state, "s", &settler).unwrap();
        let kept = state.settling();
        settled(&settler);
        let ran: Vec<(String, String)> = second
            .built()
            .into_iter()
            .filter(|(_, test)| test == "vm-long")
            .collect();
        assert_eq!(
            (
                kept.len(),
                kept[0]["base"].clone(),
                kept[0]["head"].clone(),
                ran
            ),
            (
                1,
                json!("s"),
                json!("k"),
                vec![("k".into(), "vm-long".into())]
            ),
            "a run that waited behind an earlier round wasn't replaced by the later round's, \
             from the earlier one's base"
        );
    }

    /// What a stand-in does as it builds so that its run goes on until
    /// `handed` is set, and a case races no window: ten seconds bound a
    /// machine too loaded to set it, where the case fails.
    fn until(handed: &std::sync::Arc<AtomicBool>) -> Box<dyn Fn() + Send + Sync> {
        let waits = std::sync::Arc::clone(handed);
        Box::new(move || {
            for _ in 0..2000 {
                if waits.load(Ordering::Relaxed) {
                    break;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
        })
    }

    /// Whether `began` within moments of a settler's start: ten seconds
    /// allow for a loaded machine, and a case fails rather than waits on
    /// where it never does.
    fn begins(began: impl Fn() -> bool) -> bool {
        (0..2000).any(|_| {
            let began = began();
            if !began {
                std::thread::sleep(Duration::from_millis(5));
            }
            began
        })
    }

    /// What comes of two later rounds' runs of vm-long, handed while
    /// its run at h, which exits as `exits`, is under way: the job kept
    /// as they are handed, the heads run, and the job kept at the end.
    fn handed_while_under_way(name: &str, exits: &[i32]) -> (Vec<Value>, Vec<String>, Vec<Value>) {
        let state = long(name);
        let handed = std::sync::Arc::new(AtomicBool::new(false));
        // The run at h goes on until both later runs are handed. No
        // builder takes the run at k, so its job is kept past its end.
        let world = Stand {
            as_it_builds: Some(until(&handed)),
            ..long_at("h")
        }
        .exits("h", "vm-long", exits)
        .exits("k", "vm-long", &[UNSENT]);
        let settler = Settler::new(&world, &state);
        assert!(settler.trail(behind("s", "h")), "a run was refused");
        let (mut under_way, mut taken, mut kept) = (false, Vec::new(), Vec::new());
        std::thread::scope(|scope| {
            settler.start(scope);
            under_way = begins(|| !world.built().is_empty());
            taken = vec![
                settler.trail(behind("h", "j")),
                settler.trail(behind("j", "k")),
            ];
            kept = state.settling();
            handed.store(true, Ordering::Relaxed);
            settler.close();
        });
        assert!(under_way, "the run at h never began");
        assert_eq!(
            taken,
            [true, true],
            "a run handed while one went was refused"
        );
        let mut ran: Vec<String> = world.built().into_iter().map(|(at, _)| at).collect();
        ran.dedup();
        (kept, ran, state.settling())
    }

    #[test]
    fn a_run_behind_a_later_round_goes_once_the_one_under_way_ends() {
        let ends = |kept: &[Value]| {
            kept.first().map(|job| {
                (
                    job["kind"].clone(),
                    job["base"].clone(),
                    job["head"].clone(),
                )
            })
        };
        let trail = |base: &str| Some((json!("trail"), json!(base), json!("k")));
        // A pass at h judges the test there. A run no builder took, or
        // one that failed twice, judges nothing: the run at k goes from
        // the earliest base, in place of a search for the failure at h.
        for (name, exits, base) in [
            ("trails-after-a-pass", vec![0], "h"),
            ("trails-after-unsent", vec![UNSENT], "s"),
            ("trails-after-failing", vec![1, 1], "s"),
        ] {
            let (kept, ran, left) = handed_while_under_way(name, &exits);
            assert_eq!(
                (ends(&kept), ran, ends(&left)),
                (trail("s"), names("h k"), trail(base)),
                "a run handed while one that exits {exits:?} went wasn't kept from that \
                 one's base at the newest head, didn't go once it ended from the head last \
                 judged, lost its job as the first ended, or one in between ran"
            );
        }
    }

    #[test]
    fn a_run_no_builder_took_gives_its_base_to_the_next_run_handed() {
        let state = long("trails-unsent-base");
        let world = long_at("h").exits("h", "vm-long", &[UNSENT]);
        let settler = Settler::new(&world, &state);
        assert!(settler.trail(behind("s", "h")), "a run was refused");
        settled(&settler);
        // Its job is kept, and nothing holds its test until a round
        // takes it up: a hand that comes first finds it on disk.
        let settler = Settler::new(&world, &state);
        assert!(settler.trail(behind("h", "k")), "a run was refused");
        let kept = state.settling();
        assert_eq!(
            (kept.len(), kept[0]["base"].clone(), kept[0]["head"].clone()),
            (1, json!("s"), json!("k")),
            "a run handed over one no builder took didn't go from that one's base"
        );
    }

    #[test]
    fn a_test_with_a_run_behind_a_round_goes_on_behind_the_next_however_quick() {
        // Run in the round, what it came to there would find the run's
        // job in its way, and a search for its failure would be dropped.
        let state = long("trails-quicker");
        let world = long_at("k");
        let settler = Settler::new(&world, &state);
        assert!(settler.trail(behind("s", "h")), "a run was refused");
        for _ in 0..crate::state::NEWEST {
            lasting(&state, "vm-long", trailing::FROM - 1);
        }
        round_beside(&world, &state, "h", &settler).unwrap();
        let kept = state.settling();
        assert_eq!(
            (
                world.built(),
                kept[0]["base"].clone(),
                kept[0]["head"].clone()
            ),
            (vec![("k".into(), "vm-a".into())], json!("s"), json!("k")),
            "a test with a run behind an earlier round ran in the next, or its run didn't \
             take the newer head"
        );
    }

    #[test]
    fn a_pass_behind_its_round_clears_a_hold_made_since_its_test_was_handed() {
        let state = long("trails-clears");
        let world = Stand {
            merges: names("b k"),
            ..long_at("k")
        };
        let settler = Settler::new(&world, &state);
        assert!(settler.trail(behind("h", "k")), "a run was refused");
        state
            .set_hold(&json!({ "test": "vm-long", "bad": "b", "since": "s" }))
            .unwrap();
        settled(&settler);
        assert_eq!(
            (state.hold(), told(&state, "mended").len(), state.settling()),
            (None, 1, Vec::new()),
            "a pass behind its round left a hold on its test, told no mend, or kept its job"
        );
    }

    #[test]
    fn a_watch_of_one_round_leaves_no_test_behind_it() {
        // How it exits answers for the round's tests, a long one too.
        let state = long("trails-once");
        let world = long_at("h").exits("h", "vm-long", &[1, 1]);
        let settler = Settler::new(&world, &state).trailing(false);
        assert_eq!(
            (
                round_beside(&world, &state, "s", &settler),
                settler.trails("vm-long")
            ),
            (Ok(Round::Failed("h".into())), false),
            "a watch of one round left a test behind it, or passed a round whose long test \
             failed twice"
        );
        let told = said(&state);
        assert!(
            !told.contains("no place behind the round"),
            "a watch of one round said its long test was refused a place: {told}"
        );
    }

    /// Whether vm-a is said to run any while after a round ran it
    /// once, where that run wrote `said` to its log after what an
    /// earlier run that built it left there, what the round came to,
    /// and what the net's log says.
    fn lasted_after_a_run_that_says(name: &str, said: &'static str) -> (bool, Round, String) {
        use std::io::Write;
        let state = state(name);
        let log = state.log("h", "vm-a", 1);
        std::fs::create_dir_all(log.parent().unwrap()).unwrap();
        std::fs::write(&log, "building '/nix/store/abc-vm-test-run-a.drv'...\n").unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            as_it_builds: Some(Box::new(move || {
                let mut log = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
                log.write_all(said.as_bytes()).unwrap();
            })),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler).unwrap();
        let lasted = state.lasted().contains_key("vm-a");
        (lasted, round, self::said(&state))
    }

    #[test]
    fn a_run_that_built_nothing_passes_and_says_nothing_of_how_long_its_test_runs() {
        let built = lasted_after_a_run_that_says(
            "lasted-built",
            "building '/nix/store/abc-vm-test-run-a.drv'...\n",
        );
        let unbuilt = lasted_after_a_run_that_says(
            "lasted-unbuilt",
            "nix-offload: checks.x86_64-linux.vm-a passed at h already, so it isn't built again\n",
        );
        let passed = || Round::Passed("h".into());
        let line = "vm-a passed at h having built nothing, so it says nothing of how long it runs";
        assert_eq!(
            (built.0, built.1, built.2.contains(line)),
            (true, passed(), false),
            "a run that built its test wasn't counted in how long it runs, wasn't a pass, \
             or was said to have built nothing"
        );
        assert_eq!(
            (unbuilt.0, unbuilt.1, unbuilt.2.contains(line)),
            (false, passed(), true),
            "a run that built nothing was counted in how long its test runs, wasn't a \
             pass, or wasn't said in the net's log: {}",
            unbuilt.2
        );
    }

    #[test]
    fn a_round_beside_more_kept_runs_than_go_at_once_says_how_many() {
        // A net handed more kept runs than the bound, as by a build
        // without it, gives a further long test no place, and its line
        // says how far over the runs are.
        let state = state("trails-over");
        let kept = longs(&state, trailing::AT_ONCE + 1);
        for test in &kept {
            let job = Job::Trail {
                base: "s".into(),
                head: "g".into(),
                test: test.clone(),
                beside: kept.clone(),
            };
            state.keep_settling(test, &job.to_json()).unwrap();
        }
        lasting(&state, "vm-further", trailing::FROM);
        let world = Stand {
            head: "h".into(),
            merges: names("g h"),
            changed: changed("vm-further"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        settler.take_up();
        let round = round_beside(&world, &state, "g", &settler);
        let told = said(&state);
        assert_eq!(
            (round, world.built()),
            (
                Ok(Round::Passed("h".into())),
                vec![("h".into(), "vm-further".into())]
            ),
            "a round beside more kept runs than go at once didn't run its own long test"
        );
        assert!(
            told.contains(
                "running long with no place behind the round, where 9 tests' runs wait or \
                 go and 8 go at once, these run in it: vm-further"
            ),
            "a round didn't say how many runs wait or go where they are over the bound: \
             {told}"
        );
        settled(&settler);
    }

    #[test]
    fn no_more_run_behind_their_rounds_at_once_than_the_bound() {
        // More runs than go at once are kept where a net that left
        // every long test behind its round hands over to this one.
        let state = state("trails-at-once");
        let tests: Vec<String> = (0..=trailing::AT_ONCE)
            .map(|n| format!("vm-long-{n}"))
            .collect();
        for test in &tests {
            let job = Job::Trail {
                base: "s".into(),
                head: "h".into(),
                test: test.clone(),
                beside: tests.clone(),
            };
            state.keep_settling(test, &job.to_json()).unwrap();
        }
        let handed = std::sync::Arc::new(AtomicBool::new(false));
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            as_it_builds: Some(until(&handed)),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        settler.take_up();
        let (mut began, mut more) = (false, true);
        std::thread::scope(|scope| {
            settler.start(scope);
            began = begins(|| world.built().len() == trailing::AT_ONCE);
            // A run begun beside as many as go at once would begin
            // within moments, as the others did: it is looked for a
            // fifth of a second, which load can only make too short
            // to see one, never long enough to fail the case.
            more = (0..40).any(|_| {
                std::thread::sleep(Duration::from_millis(5));
                world.built().len() > trailing::AT_ONCE
            });
            handed.store(true, Ordering::Relaxed);
            settler.close();
        });
        assert!(began, "the runs kept never began as many as go at once");
        assert_eq!(
            (more, world.built().len()),
            (false, tests.len()),
            "more runs went behind their rounds at once than the bound, or a test kept \
             didn't run once"
        );
    }

    #[test]
    fn a_round_leaves_behind_it_only_the_longest_tests_that_have_a_place() {
        // 8 December, the round at 0ab2fb2f: fourteen tests had passed
        // in fifteen minutes or more on a loaded machine the round
        // before, and all fourteen were left behind the round, four at
        // a time, so the last of them was judged later than its round
        // would have judged it.
        let state = state("trails-places");
        let tests = longs(&state, trailing::AT_ONCE + 2);
        lasting(&state, "vm-b", trailing::FROM + 9);
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed(&format!("vm-b {}", tests.join(" "))),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        // A search that waits is no run behind a round, and takes no
        // place of theirs; its test, the longest here, is refused for
        // the search and not for want of a place.
        settler.hand(search_for("vm-b"));
        let round = round_beside(&world, &state, "s", &settler);
        let behind: Vec<bool> = tests.iter().map(|test| settler.holds(test)).collect();
        let mut built = world.built();
        built.sort();
        assert_eq!(
            (round, built, behind),
            (
                Ok(Round::Passed("h".into())),
                vec![
                    ("h".into(), "vm-b".into()),
                    ("h".into(), "vm-long-0".into()),
                    ("h".into(), "vm-long-1".into())
                ],
                [vec![false; 2], vec![true; trailing::AT_ONCE]].concat()
            ),
            "a round left more tests behind it than run there at once, or not its longest"
        );
        let told = said(&state);
        assert!(
            told.contains(
                "running long with no place behind the round, where 8 tests' runs wait or \
                 go and 8 go at once, these run in it: vm-long-0, vm-long-1"
            ),
            "a round that ran its long tests with no place didn't say which: {told}"
        );
        settled(&settler);
        let long = |(_, test): &(String, String)| test.starts_with("vm-long");
        assert_eq!(
            world.built().into_iter().filter(long).count(),
            tests.len(),
            "a test left behind its round, or one the round ran, didn't run once"
        );
    }

    #[test]
    fn a_long_test_with_no_place_that_fails_in_its_round_is_searched() {
        // Refused its place, the test has no job in the way of the
        // search its round hands for it.
        let state = state("trails-unplaced");
        let tests = longs(&state, trailing::AT_ONCE + 1);
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed(&tests.join(" ")),
            ..Stand::default()
        }
        .exits("h", "vm-long-0", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        settled(&settler);
        let held = state.hold().map(|hold| hold["test"].clone());
        assert_eq!(
            (round, blamed(&state), held, settler.error()),
            (
                Ok(Round::Failed("h".into())),
                names("h"),
                Some(json!("vm-long-0")),
                None
            ),
            "a long test with no place behind its round failed twice in it and wasn't \
             searched for and held"
        );
    }

    #[test]
    fn runs_under_way_behind_a_round_leave_no_place_for_another_test() {
        let state = state("trails-full");
        let tests: Vec<String> = (0..trailing::AT_ONCE + 2)
            .map(|n| format!("vm-long-{n}"))
            .collect();
        let run = |test: &String, head: &str| Job::Trail {
            base: "s".into(),
            head: head.into(),
            test: test.clone(),
            beside: tests.clone(),
        };
        let (under, rest) = tests.split_at(trailing::AT_ONCE - 1);
        // A run no builder took is kept though no settler holds it:
        // its test goes behind a round whatever places are taken, as
        // what the test came to in the round would find that job in
        // its way.
        state
            .keep_settling(&rest[2], &run(&rest[2], "g").to_json())
            .unwrap();
        let handed = std::sync::Arc::new(AtomicBool::new(false));
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            as_it_builds: Some(until(&handed)),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let first: Vec<bool> = under
            .iter()
            .map(|test| settler.trail(run(test, "h")))
            .collect();
        let (mut under_way, mut later) = (false, Vec::new());
        std::thread::scope(|scope| {
            settler.start(scope);
            under_way = begins(|| world.built().len() == under.len());
            later = vec![
                // A place is a test's: the run that follows one under
                // way takes none, so the last is free for another.
                settler.trail(run(&under[0], "j")),
                settler.trail(run(&rest[0], "h")),
                // The kept run comes in over the bound, and a test new
                // here is refused over it as at it.
                settler.trail(run(&rest[2], "h")),
                settler.trail(run(&rest[1], "h")),
            ];
            handed.store(true, Ordering::Relaxed);
            settler.close();
        });
        assert!(under_way, "the runs at h never all began");
        assert_eq!(
            (first, later),
            (
                vec![true; trailing::AT_ONCE - 1],
                vec![true, true, true, false]
            ),
            "a test was refused a free place behind a round, a run that follows one under \
             way took a place, one more was taken than run there at once, or a test with \
             a run kept was refused"
        );
    }

    #[test]
    fn a_held_net_starts_no_run_behind_a_round_and_keeps_its_job() {
        let state = long("trails-held");
        let world = Stand {
            held: Some("a switch goes on".into()),
            ..long_at("h")
        };
        let settler = Settler::new(&world, &state);
        assert!(settler.trail(behind("s", "h")), "a run was refused");
        settled(&settler);
        assert_eq!(
            (world.built(), state.settling().len()),
            (Vec::new(), 1),
            "a held net ran a test behind its round, or let its job go unrun"
        );
        // Each round the hold outlasts takes up what is kept.
        let later = Settler::new(&world, &state);
        later.take_up();
        assert!(
            !later.holds("vm-long") && !said(&state).contains("taking up"),
            "a held net took up a run behind a round it won't start: {}",
            said(&state)
        );
    }

    #[test]
    fn a_round_runs_on_while_a_settle_writes_the_hold() {
        // 13 November: #3972's revert was settled from 07:52 to 08:22, and
        // the round's tests waited on it, one by one, as each ended.
        let state = state("beside-a-settle");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[0])
        .exits("h", "vm-b", &[0]);
        let settler = Settler::new(&world, &state);
        let (held, holding) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        let (ended, ending) = std::sync::mpsc::channel();
        let writer = &settler;
        std::thread::scope(|scope| {
            scope.spawn(move || {
                writer.write(|| {
                    held.send(()).unwrap();
                    let _ = released.recv();
                });
            });
            holding.recv().unwrap();
            scope.spawn(|| {
                let _ = ended.send(round_beside(&world, &state, "s", &settler));
            });
            let round = ending.recv_timeout(Duration::from_secs(5));
            release.send(()).unwrap();
            assert_eq!(
                round.ok().and_then(Result::ok),
                Some(Round::Passed("h".into())),
                "the round waited on the settle writing the hold"
            );
        });
    }

    #[test]
    fn a_net_handing_over_leaves_its_search_under_way_to_the_next() {
        // 10 November: a watcher told at 21:32 that another build was
        // installed waited on its search's runs and tested nothing to 22:51.
        let state = state("hands-over");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            runs_for: Duration::from_millis(500),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        settler.hand(search_for("vm-a"));
        let left = std::thread::scope(|scope| {
            settler.start(scope);
            world.wait_while(|built| built.is_empty(), "the search's runs");
            let left = settler.leave(|| (settler.holds("vm-a"), state.settling().len()));
            settler.close();
            left
        });
        assert!(
            left.0,
            "the net waited for its search to end before it left"
        );
        assert_eq!(left.1, 1, "the search wasn't kept for the next build");
    }

    #[test]
    fn a_net_leaving_waits_on_no_run_at_main_s_newest_head_a_settle_asks() {
        // 14 November: a watcher told at 17:18 that another build was
        // installed waited to 18:19 on its settles, which ran their tests
        // at main's newest head in their writes.
        let state = state("leaves-before-newest");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            runs_for: Duration::from_millis(300),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        settler.hand(search_for("vm-a"));
        let recorded = std::thread::scope(|scope| {
            settler.start(scope);
            world.wait_while(|built| built.is_empty(), "the search's runs");
            *world.moved.lock().unwrap() = Some("n".into());
            world.wait_while(
                |built| !built.iter().any(|(commit, _)| commit == "n"),
                "the run at main's newest head",
            );
            let recorded = settler.leave(|| state.runs("n", "vm-a").len());
            settler.close();
            recorded
        });
        assert_eq!(
            recorded, 0,
            "the net leaving waited for the settle's runs at main's newest head to end"
        );
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "main's newest head was never run"
        );
    }

    #[test]
    fn a_net_leaving_says_it_waits_on_a_write_and_when_it_leaves() {
        // 16 November: a watcher told at 08:28 that another build was
        // installed hung until it was restarted at 08:33, and its log said
        // nothing of whether a write held it or its own exit did.
        let state = state("leaving-says");
        let world = Stand::default();
        let settler = Settler::new(&world, &state);
        let log = || fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        let (held, holding) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        let writer = &settler;
        let said_while_held = std::thread::scope(|scope| {
            scope.spawn(move || {
                writer.write(|| {
                    held.send(()).unwrap();
                    let _ = released.recv();
                });
            });
            holding.recv().unwrap();
            let leaving = scope.spawn(|| settler.leave(|| ()));
            let until = std::time::Instant::now() + Duration::from_secs(5);
            while !log().contains("leaving waits") && std::time::Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
            let said = log();
            release.send(()).unwrap();
            leaving.join().unwrap();
            said
        });
        assert!(
            said_while_held.contains("leaving waits for a write to the hold"),
            "the net didn't say a write held it as it left: {said_while_held}"
        );
        assert!(
            log().contains("nothing writes the hold now, so this leaves"),
            "the net didn't say it left once the write ended: {}",
            log()
        );
    }

    /// Run `during` while a write holds the hold and a net leaves, once
    /// it has said it waits on the write, then let the write go and wait
    /// for the leave, which runs `left`.
    fn while_a_leave_waits<'a>(
        settler: &'a Settler<'a>,
        state: &State,
        left: impl FnOnce() + Send + 'a,
        during: impl for<'s> FnOnce(&'s std::thread::Scope<'s, 'a>),
    ) {
        let log = || fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        let (held, holding) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                settler.write(|| {
                    held.send(()).unwrap();
                    let _ = released.recv();
                });
            });
            holding.recv().unwrap();
            let leaving = scope.spawn(move || settler.leave(left));
            let until = std::time::Instant::now() + Duration::from_secs(5);
            while !log().contains("leaving waits") && std::time::Instant::now() < until {
                std::thread::sleep(Duration::from_millis(10));
            }
            during(scope);
            release.send(()).unwrap();
            leaving.join().unwrap();
        });
    }

    #[test]
    fn a_write_asked_for_while_a_net_leaves_waits_behind_the_leave() {
        // A leave looks again every 200 ms, so a write that queued on the
        // hold behind the one it waited on took it first, and the next,
        // for as long as the workers kept ending jobs (council 10's F221).
        let state = state("leaving-first");
        let world = Stand::default();
        let settler = Settler::new(&world, &state);
        let order = Mutex::new(Vec::new());
        let order = &order;
        while_a_leave_waits(
            &settler,
            &state,
            move || order.lock().unwrap().push("left"),
            |scope| {
                let settler = &settler;
                scope.spawn(move || settler.write(|| order.lock().unwrap().push("wrote")));
                std::thread::sleep(Duration::from_millis(50));
            },
        );
        assert_eq!(
            *order.lock().unwrap(),
            ["left", "wrote"],
            "a write asked for while a net left took the hold ahead of the leave"
        );
    }

    #[test]
    fn the_quick_look_ends_once_a_net_leaves() {
        // The quick look slept between its looks through a leave, so the
        // stall guard never read every thread waiting on a lock, and a
        // leave hung on its write was never aborted (council 10's F205).
        let state = state("leaving-quick");
        let world = Stand::default();
        let settler = Settler::new(&world, &state);
        let done = AtomicBool::new(false);
        assert!(
            looks_on(&done, &settler),
            "the quick look ended with nothing leaving"
        );
        let looking = Mutex::new(None);
        while_a_leave_waits(
            &settler,
            &state,
            || (),
            |_| *looking.lock().unwrap() = Some(looks_on(&done, &settler)),
        );
        assert_eq!(
            *looking.lock().unwrap(),
            Some(false),
            "the quick look went on while the net left"
        );
    }

    #[test]
    fn a_build_outside_a_write_lets_no_leaving_net_past_one() {
        let state = state("leaves-after-landing");
        let world = Stand::default();
        let settler = Settler::new(&world, &state);
        let (held, holding) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        let (building, built) = std::sync::mpsc::channel();
        let (finish, finished) = std::sync::mpsc::channel::<()>();
        let (writer, builder) = (&settler, &state);
        let left_early = std::thread::scope(|scope| {
            scope.spawn(move || {
                writer.write(|| {
                    held.send(()).unwrap();
                    let _ = released.recv();
                });
            });
            holding.recv().unwrap();
            scope.spawn(move || {
                builder.building(|| {
                    building.send(()).unwrap();
                    let _ = finished.recv();
                });
            });
            built.recv().unwrap();
            let leaving = scope.spawn(|| settler.leave(|| ()));
            std::thread::sleep(Duration::from_millis(500));
            let left_early = leaving.is_finished();
            release.send(()).unwrap();
            finish.send(()).unwrap();
            leaving.join().unwrap();
            left_early
        });
        assert!(
            !left_early,
            "a net left mid-write, which may land, since a build outside any write went"
        );
    }

    #[test]
    fn a_write_past_its_builds_lets_no_leaving_net_end() {
        // A write past its builds lands what it decided, pushing and merging
        // a quarantine's change, and a net ending then would leave it half
        // landed.
        let state = state("leaves-while-landing");
        let world = Stand::default();
        let settler = Settler::new(&world, &state);
        let (held, holding) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel::<()>();
        let (writer, builder) = (&settler, &state);
        let left_early = std::thread::scope(|scope| {
            scope.spawn(move || {
                writer.write(|| {
                    builder.building(|| ());
                    held.send(()).unwrap();
                    let _ = released.recv();
                });
            });
            holding.recv().unwrap();
            let leaving = scope.spawn(|| settler.leave(|| ()));
            std::thread::sleep(Duration::from_millis(500));
            let left_early = leaving.is_finished();
            release.send(()).unwrap();
            leaving.join().unwrap();
            left_early
        });
        assert!(
            !left_early,
            "a net left a write landing after its builds, which may leave it half landed"
        );
    }

    #[test]
    fn a_net_leaving_as_a_settle_ends_keeps_nothing_it_settled() {
        // 14 November: a watcher told at 02:55 that another build was
        // installed left the moment its settle listed shows-then-rests in
        // #4288, at 03:08, before letting the search go, and the next
        // build searched the test again, ten VM runs to 03:21.
        let state = state("leaves-settled");
        state
            .set_hold(&json!({ "test": "vm-z", "bad": "s" }))
            .unwrap();
        let world = Stand {
            head: "n".into(),
            runs_for: Duration::from_millis(200),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        settler.hand(Job::Forward {
            head: "h".into(),
            newest: "n".into(),
            test: "vm-z".into(),
        });
        let kept = std::thread::scope(|scope| {
            settler.start(scope);
            world.wait_while(|built| built.is_empty(), "the held test's run");
            // The worker lets the job go only once it has the queue, so a
            // net leaving between the two finds the job as it was left.
            let kept = settler.holding_the_queue(|| {
                let until = std::time::Instant::now() + Duration::from_secs(10);
                while state.hold().is_some() && std::time::Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(10));
                }
                assert!(state.hold().is_none(), "the pass never cleared the hold");
                settler.leave(|| state.settling().len())
            });
            settler.close();
            kept
        });
        assert_eq!(
            kept, 0,
            "a job settled as the net left was kept for the next build to do again"
        );
    }

    #[test]
    fn a_hold_an_older_build_left_mid_revert_is_settled_and_told_again() {
        // A build from before 7 December held a break while its revert
        // landed and told it only after. Installed over one, this build
        // dropped the kept search as already held, and the break was
        // never told.
        let state = state("left-mid-revert");
        state.set_heads("h", "h").unwrap();
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "h", "reverting": true }))
            .unwrap();
        state
            .keep_settling(
                "vm-a",
                &json!({"kind": "search", "base": "s", "head": "h", "test": "vm-a"}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(round(&world, &state, "s").unwrap(), Round::Idle);
        assert_eq!(
            blamed(&state),
            names("h"),
            "a break held mid-revert by an older build was never told"
        );
        let hold = state.hold().unwrap();
        assert!(
            hold["test"] == "vm-a" && hold["reverting"].is_null(),
            "the hold still says a revert is landing: {hold}"
        );
    }

    #[test]
    fn a_search_kept_for_a_test_held_since_is_let_go_unrun() {
        let state = state("held-since");
        state.set_heads("h", "h").unwrap();
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "h", "since": "s" }))
            .unwrap();
        state
            .keep_settling(
                "vm-a",
                &json!({"kind": "search", "base": "s", "head": "h", "test": "vm-a"}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(round(&world, &state, "s").unwrap(), Round::Idle);
        assert_eq!(
            (world.built(), findings(&state)),
            (Vec::new(), Vec::new()),
            "a test held already was searched or told again"
        );
        assert!(state.settling().is_empty(), "a job let go is still kept");
    }

    #[test]
    fn a_search_cut_short_by_a_restart_is_taken_up_again() {
        let state = state("search-taken-up");
        state.set_heads("h", "h").unwrap();
        state
            .keep_settling(
                "vm-a",
                &json!({"kind": "search", "base": "s", "head": "h", "test": "vm-a"}),
            )
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(round(&world, &state, "s").unwrap(), Round::Idle);
        assert_eq!(blamed(&state), names("h"));
        assert!(state.settling().is_empty(), "a job settled is still kept");
    }

    #[test]
    fn a_test_whose_search_is_under_way_is_not_handed_again() {
        let state = state("not-handed-again");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        settler.hand(search_for("vm-a"));
        settler.hand(Job::Search {
            base: "h".into(),
            head: "n".into(),
            test: "vm-a".into(),
        });
        assert_eq!(state.settling().len(), 1);
        assert_eq!(
            state.settling()[0]["head"],
            "h",
            "the second search replaced the first"
        );
    }

    #[test]
    fn a_merge_s_two_runs_in_a_search_start_together() {
        let state = state("together");
        let world = Stand {
            head: "m5".into(),
            merges: names("m1 m2 m3 m4 m5"),
            changed: changed("vm-a"),
            missing: vec![("s".into(), "vm-a".into())],
            pairs: names("m2"),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1])
        .exits("m3", "vm-a", &[1])
        .exits("m4", "vm-a", &[1])
        .exits("m5", "vm-a", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m5".into())
        );
        assert_eq!(blamed(&state), names("m2"));
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "m2's second run starts beside its first, not after it fails"
        );
    }

    #[test]
    fn runs_going_at_a_commit_are_waited_for_not_run_again() {
        let state = state("shared");
        let world = Stand {
            head: "h".into(),
            runs_for: Duration::from_millis(300),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1]);
        let (searched, rounded) = std::thread::scope(|scope| {
            let search = scope.spawn(|| attempt_together(&world, &state, "h", "vm-a"));
            world.wait_while(|built| built.is_empty(), "the search's runs");
            let round = scope.spawn(|| attempt(&world, &state, "h", "vm-a"));
            (search.join().unwrap(), round.join().unwrap())
        });
        assert_eq!((searched, rounded), (Outcome::Failed, Outcome::Failed));
        assert_eq!(
            world.built().len(),
            2,
            "the round counts the search's two runs rather than running its own beside them"
        );
    }

    #[test]
    fn a_bisect_step_tries_merges_spread_over_what_is_left() {
        assert_eq!(spread(0, 14, 3), vec![3, 7, 10]);
        assert_eq!(spread(8, 10, 3), vec![8, 9], "each merge left once");
        assert_eq!(spread(4, 5, 3), vec![4]);
        assert_eq!(spread(2, 9, 1), vec![5], "one is the middle");
    }

    #[test]
    fn a_bisect_over_many_merges_narrows_by_quarters() {
        let state = state("quarters");
        let mut world = Stand {
            head: "m15".into(),
            merges: names("m1 m2 m3 m4 m5 m6 m7 m8 m9 m10 m11 m12 m13 m14 m15"),
            changed: changed("vm-a"),
            missing: vec![("s".into(), "vm-a".into())],
            ..Stand::default()
        };
        for broken in 11..=15 {
            world = world.exits(&format!("m{broken}"), "vm-a", &[1]);
        }
        // Searches that share the room each try the least a step does.
        let found = search(&world, &state, "s", "m15", "vm-a", &|| SPLITS).unwrap();
        settle(&world, &state, "s", "m15", found.unwrap()).unwrap();
        assert_eq!(blamed(&state), names("m11"));
        let built = world.built();
        for tried in ["m4", "m8", "m9", "m10", "m11"] {
            assert!(
                built.contains(&(tried.into(), "vm-a".into())),
                "{tried} is tried: {built:?}"
            );
        }
        assert!(
            !built.contains(&("m12".into(), "vm-a".into())),
            "a halving's second step, m12, is never needed: {built:?}"
        );
    }

    #[test]
    fn a_bisect_step_stops_the_runs_after_a_merge_that_fails() {
        // m3's and m4's runs would go on long after m2 failed, as on
        // 14 November, when four runs past the failure took 12 minutes more.
        let state = state("stops-the-rest");
        let world = Stand {
            head: "m5".into(),
            merges: names("m1 m2 m3 m4 m5"),
            changed: changed("vm-a"),
            slow: names("m3 m4"),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1, 1]);
        let found = bisect(
            &world,
            &state,
            &world.merges,
            "vm-a",
            &BTreeSet::new(),
            &|| true,
            &|| SPLITS,
        );
        assert_eq!(found.as_deref(), Some("m2"), "the bisect didn't find m2");
        assert!(
            world.waited_out.lock().unwrap().is_empty(),
            "runs after m2's failure went on to their end: {:?}",
            world.waited_out.lock().unwrap()
        );
        assert!(
            state.runs("m3", "vm-a").is_empty(),
            "a stopped run at m3 was kept as an outcome"
        );
        assert!(!world.dropped("m3", "vm-a"), "m3's runs stay dropped");
    }

    #[test]
    fn a_stopped_run_is_no_failure() {
        let state = state("stopped");
        let world = Stand::default().exits("h", "vm-a", &[STALL, 1, 0]);
        assert_eq!(attempt(&world, &state, "h", "vm-a"), Outcome::Flaky);
        assert_eq!(
            state.runs("h", "vm-a"),
            vec![Ran::Stalled, Ran::Failed, Ran::Passed]
        );
    }

    #[test]
    fn a_test_stalling_twice_blames_no_merge() {
        let state = state("stalls");
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1, STALL]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m2".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert!(state.hold().is_none());
        assert_eq!(findings(&state)[0]["kind"], "stalled");
        assert_eq!(
            world.built.lock().unwrap().len(),
            3,
            "one failure and two stalls, and no bisect"
        );
    }

    #[test]
    fn a_search_its_runs_stalled_through_holds_no_switch() {
        let state = state("search-stalls");
        let world = Stand {
            head: "m3".into(),
            merges: names("m1 m2 m3"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m3", "vm-a", &[1, 1])
        .exits("m1", "vm-a", &[STALL, STALL])
        .exits("m2", "vm-a", &[STALL, STALL]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m3".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert!(
            !state.hold_file().exists(),
            "nothing is known broken, so a switch isn't held"
        );
        let kept = state.hold().expect("the test is kept to run again");
        assert_eq!(kept["test"], "vm-a");
        assert_eq!(kept["unsettled"], true);
        // No one merge is known to have made it, so it is said to every
        // pull request merged since the last green head.
        let told = told(&state, "failed");
        assert_eq!(
            told.len(),
            1,
            "a red no search could place wasn't told: {told:?}"
        );
        assert_eq!(
            (
                &told[0]["owner_pr"],
                &told[0]["since"],
                &told[0]["merged_since"]
            ),
            (&Value::Null, &json!("s"), &json!([2, 2, 2])),
            "a red no search could place wasn't told to whoever merged since the last \
             green: {told:?}"
        );
    }

    #[test]
    fn a_merge_where_the_failing_subtest_never_built_is_blamed_for_none() {
        let state = state("search-unbuilt");
        state.set_heads("s", "s").unwrap();
        state.make().unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("m1 m2 m3 h"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            unbuilt: names("m1 m2"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("h", "vm-a::test_b", &[1])
        .exits("m1", "vm-a::test_b", &[1, 1])
        .exits("m2", "vm-a::test_b", &[1, 1])
        .exits("m3", "vm-a::test_b", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        assert!(
            blamed(&state).is_empty(),
            "m1 failed only to build, which says nothing of test_b, so it's blamed for none"
        );
        assert!(
            !state.hold_file().exists(),
            "no merge is known to have broken test_b, so a switch isn't held"
        );
        let kept = state.hold().expect("the test is kept to run again");
        assert_eq!(kept["unsettled"], true, "{kept}");
    }

    #[test]
    fn a_failure_already_found_fixed_forward_is_not_searched_again() {
        let state = state("heard-again");
        state
            .find(&json!({ "kind": "fixed-forward", "test": "vm-a", "commit": "m2" }))
            .unwrap();
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        let found = search(&world, &state, "s", "m2", "vm-a", &|| SPLITS).unwrap();
        assert!(found.is_none(), "it found something to hold");
        assert!(world.built.lock().unwrap().is_empty(), "nothing runs");
        assert!(state.hold().is_none());
    }

    #[test]
    fn a_merge_already_found_fixed_forward_is_not_told_when_the_newest_head_cant_say() {
        let state = state("fixed-before-it-was-taken-up");
        state
            .find(&json!({ "kind": "fixed-forward", "test": "vm-a", "commit": "m1" }))
            .unwrap();
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m1", "vm-a", &[1, 1])
        .exits("m2", "vm-a", &[1, 1]);
        let found = search(&world, &state, "s", "m2", "vm-a", &|| SPLITS).unwrap();
        assert!(
            found.is_none(),
            "m1, found fixed forward before, was blamed again"
        );
    }

    #[test]
    fn a_test_born_failing_blames_no_merge() {
        let state = state("born");
        let world = Stand {
            head: "m3".into(),
            merges: names("m1 m2 m3"),
            changed: changed("vm-a"),
            missing: vec![("s".into(), "vm-a".into()), ("m1".into(), "vm-a".into())],
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1])
        .exits("m3", "vm-a", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m3".into())
        );
        assert!(
            blamed(&state).is_empty(),
            "a split may only have moved a failing case"
        );
        assert!(state.hold().is_none());
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "failed-at-birth");
        assert_eq!(found[0]["commit"], "m2");
    }

    #[test]
    fn a_test_failing_before_the_start_blames_no_merge() {
        let state = state("before");
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("s", "vm-a", &[1])
        .exits("m1", "vm-a", &[1])
        .exits("m2", "vm-a", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m2".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert!(state.hold().is_none());
        assert_eq!(findings(&state)[0]["kind"], "failed-before");
    }

    #[test]
    fn a_test_the_base_failed_twice_in_none_named_is_left_where_main_lists_it() {
        // A run killed at its timeout names no subtest, and a list never
        // lists whole a test it lists by subtests, so listing it made an
        // empty change git refused, as for a flaky one at 20:11 on 13
        // November.
        let state = state("still-red-held-subtest");
        let log = state.log("s", "vm-a", 1);
        for _ in 0..FAILURES {
            state
                .record("s", "vm-a", Ran::Failed, Some(1), &log, 0)
                .unwrap();
        }
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            listed_by_subtest: vec![("vm-a".into(), names("test_b"))],
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1, 1]);
        round(&world, &state, "s").unwrap();
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "main lists vm-a by test_b, yet the net listed it again"
        );
        let found = findings(&state);
        assert_eq!(
            found[0]["kind"], "failed-before",
            "its owner isn't told: {found:?}"
        );
        assert!(
            found[0]["quarantine_error"].is_null(),
            "a test main lists was said to have failed listing: {found:?}"
        );
    }

    #[test]
    fn a_test_the_base_failed_twice_is_searched_no_further() {
        let state = state("base-failed");
        let log = state.log("s", "vm-a", 1);
        for _ in 0..FAILURES {
            state
                .record("s", "vm-a", Ran::Failed, Some(1), &log, 0)
                .unwrap();
        }
        let world = Stand {
            head: "m4".into(),
            merges: names("m1 m2 m3 m4"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m4", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m4".into())
        );
        let searched: Vec<_> = world
            .built()
            .into_iter()
            .filter(|(commit, _)| commit != "m4")
            .collect();
        assert!(
            searched.is_empty(),
            "it searched merges after a base that already failed: {searched:?}"
        );
        assert!(
            blamed(&state).is_empty(),
            "a merge was blamed for what failed before it"
        );
        assert!(state.hold().is_none(), "switches were held");
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "failed-before");
        assert_eq!(found[0]["since"], "s");
    }

    #[test]
    fn a_base_excused_by_an_entry_since_taken_off_failed_there() {
        // On 15 November vm-screens-keep-the-launcher failed at the base
        // 93b1a9bc only in a subtest main listed, so it counted as passed;
        // #4658 took the entry off, the head failed in it, and the search
        // blamed #4615 for what failed before it. An excused run is the
        // only one a round makes there, as a pass is.
        let state = state("base-excused");
        let log = state.log("s", "vm-a", 1);
        fs::write(
            &log,
            "vm-test-run> FAILED vm-pytest-ab/t.py::test_b - Error\n\
             vm-test-run> ======= 1 failed, 9 passed in 1.00s =======\n",
        )
        .unwrap();
        state
            .record("s", "vm-a", Ran::Passed, Some(1), &log, 0)
            .unwrap();
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            unlisted_by: Some(4658),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1, 1]);
        round(&world, &state, "s").unwrap();
        assert!(
            blamed(&state).is_empty(),
            "a merge was blamed for what failed at the base"
        );
        let found = findings(&state);
        assert_eq!(
            found[0]["kind"], "failed-before",
            "a base excused only by an entry since taken off was taken as passing: {}",
            found[0]
        );
        assert_eq!(found[0]["owner_pr"], 4658, "not owned by who took it off");
    }

    #[test]
    fn a_test_the_base_failed_twice_is_listed_owned_by_the_pr_that_took_it_off() {
        let state = state("still-red");
        let log = state.log("s", "vm-a", 1);
        for _ in 0..FAILURES {
            state
                .record("s", "vm-a", Ran::Failed, Some(1), &log, 0)
                .unwrap();
        }
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            fails_in: Some("test_b".into()),
            unlisted_by: Some(2603),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1, 1]);
        round(&world, &state, "s").unwrap();
        assert_eq!(
            *world.unlisted_for.lock().unwrap(),
            [names("test_b").into_iter().collect::<BTreeSet<_>>()],
            "its owner wasn't asked for by the subtest failing now, so one who took off only \
             their own entry goes unfound"
        );
        assert_eq!(
            *world.put_in_quarantine.lock().unwrap(),
            names("vm-a"),
            "a test red at its base and its head was left off the list, owned by nobody"
        );
        assert_eq!(*world.quarantine_owners.lock().unwrap(), vec![2603]);
        let found = findings(&state);
        assert_eq!(found[0]["owner_pr"], 2603);
        assert_eq!(found[0]["quarantine_pr"], 8);
    }

    #[test]
    fn a_break_main_fixed_before_it_is_settled_holds_and_tells_nothing() {
        let state = state("fixed-meanwhile");
        let world = Stand {
            head: "m3".into(),
            merges: names("m1 m2 m3"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1])
        .exits("m3", "vm-a", &[1]);
        let found = search(&world, &state, "s", "m3", "vm-a", &|| SPLITS).unwrap();
        assert!(
            matches!(&found, Some(Found::Merge(bad)) if bad.commit == "m2"),
            "the search blames m2"
        );
        // Main moves on to a fix while the find waits to be settled.
        *world.moved.lock().unwrap() = Some("m4".into());
        settle(&world, &state, "s", "m3", found.unwrap()).unwrap();
        assert!(
            state.hold().is_none(),
            "switches were held for a break main's newest head had fixed"
        );
        assert!(blamed(&state).is_empty(), "m2 was told as a break");
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "fixed-forward");
        assert_eq!(found[0]["fixed_at"], "m4");
    }

    #[test]
    fn main_s_newest_head_is_asked_once_between_a_search_finding_a_merge_and_its_hold() {
        // Main moves on each time its newest head is asked, as it did on
        // 14 November while each answer took a VM run.
        let state = state("asked-once");
        let world = Stand {
            head: "m3".into(),
            merges: names("m1 m2 m3"),
            changed: changed("vm-a"),
            newest: Mutex::new(names("m3 m4 m5")),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1, 1])
        .exits("m3", "vm-a", &[1, 1])
        .exits("m4", "vm-a", &[1, 1])
        .exits("m5", "vm-a", &[1, 1]);
        let found = search(&world, &state, "s", "m3", "vm-a", &|| SPLITS).unwrap();
        settle(&world, &state, "s", "m3", found.unwrap()).unwrap();
        let newest: Vec<_> = world
            .built()
            .into_iter()
            .filter(|(commit, _)| commit == "m4" || commit == "m5")
            .map(|(commit, _)| commit)
            .collect();
        assert!(
            newest.len() == 2 && newest[0] == newest[1],
            "main's newest head was asked again as soon as it had answered: {newest:?}"
        );
        assert_eq!(blamed(&state), names("m2"), "m2 wasn't told");
    }

    #[test]
    fn a_test_red_at_its_base_that_main_fixed_since_is_not_listed() {
        let state = state("still-red-fixed");
        let log = state.log("s", "vm-a", 1);
        for _ in 0..FAILURES {
            state
                .record("s", "vm-a", Ran::Failed, Some(1), &log, 0)
                .unwrap();
        }
        let world = Stand {
            head: "m2".into(),
            merges: names("m1 m2"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("m2", "vm-a", &[1, 1]);
        let found = search(&world, &state, "s", "m2", "vm-a", &|| SPLITS).unwrap();
        *world.moved.lock().unwrap() = Some("m3".into());
        settle(&world, &state, "s", "m2", found.unwrap()).unwrap();
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "a test main's newest head passes was listed"
        );
    }

    #[test]
    fn a_test_failing_after_a_merge_that_left_it_alone_blames_none() {
        let state = state("unchanged");
        let world = Stand {
            head: "m3".into(),
            merges: names("m1 m2 m3"),
            changed: changed("vm-a"),
            same: names("m1"),
            ..Stand::default()
        }
        .exits("m1", "vm-a", &[1])
        .exits("m2", "vm-a", &[1])
        .exits("m3", "vm-a", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("m3".into())
        );
        assert_eq!(blamed(&state), Vec::<String>::new());
        assert!(state.hold().is_none());
        let found = findings(&state);
        assert_eq!(found[0]["kind"], "failed-unchanged");
        assert_eq!(found[0]["commit"], "m1");
        assert_eq!(found[0]["owner_pr"], Value::Null);
    }

    #[test]
    fn a_second_break_is_held_behind_the_first_and_stands_once_it_is_mended() {
        let state = state("behind");
        let first = json!({ "test": "vm-a", "bad": "s", "since": "s" });
        state.set_hold(&first).unwrap();
        let world = Stand {
            head: "hh".into(),
            merges: names("hh"),
            changed: changed("vm-b"),
            ..Stand::default()
        }
        .exits("hh", "vm-b", &[1, 1]);
        assert_eq!(
            round(&world, &state, "b").unwrap(),
            Round::Failed("hh".into())
        );
        let hold = state.hold().expect("a second break held no switch");
        assert_eq!(
            (
                &hold["test"],
                &hold["behind"]["test"],
                &hold["behind"]["bad"]
            ),
            (&json!("vm-a"), &json!("vm-b"), &json!("hh")),
            "the second break's hold doesn't stand behind the first: {hold}"
        );
        // The first is mended; the second is still red, and still held.
        clear_hold_of(&world, &state, "vm-a", "hh", "passes again at hh").unwrap();
        let hold = state
            .hold()
            .expect("the second break's hold went with the first");
        assert!(
            state.hold_file().exists() && hold["test"] == "vm-b" && hold.get("behind").is_none(),
            "the second break's hold didn't stand alone once the first was mended: {hold}"
        );
        clear_hold_of(&world, &state, "vm-b", "hh", "passes again at hh").unwrap();
        assert!(state.hold().is_none(), "a hold outlived both its tests");
        let mended: Vec<Value> = told(&state, "mended")
            .iter()
            .map(|finding| finding["test"].clone())
            .collect();
        assert!(
            mended.len() == 2 && mended.contains(&json!("vm-a")) && mended.contains(&json!("vm-b")),
            "each test wasn't told as mended once: {mended:?}"
        );
    }

    #[test]
    fn a_search_that_couldnt_tell_leaves_a_hold_on_another_test_holding_switches() {
        let state = state("unsettled-behind");
        let first = json!({ "test": "vm-a", "bad": "b", "since": "s" });
        state.set_hold(&first).unwrap();
        let unsettled = json!({ "test": "vm-b", "bad": null, "unsettled": true });
        hold_on(&state, unsettled.clone()).unwrap();
        let hold = state.hold().expect("the hold was lost");
        assert!(
            state.hold_file().exists() && hold["test"] == "vm-a" && hold["behind"] == unsettled,
            "a hold that lets switches go on took the place of one that holds them: {hold}"
        );
        // The same test held again keeps what stood behind it.
        hold_on(&state, json!({ "test": "vm-a", "bad": "c" })).unwrap();
        let hold = state.hold().expect("the hold was lost");
        assert_eq!(
            (&hold["bad"], &hold["behind"]),
            (&json!("c"), &unsettled),
            "a hold written again for its own test lost what stood behind it: {hold}"
        );
        // A second one that lets switches go on goes behind them all.
        hold_on(&state, json!({ "test": "vm-d", "unsettled": true })).unwrap();
        let hold = state.hold().expect("the hold was lost");
        assert_eq!(
            (
                &hold["test"],
                &hold["behind"]["test"],
                &hold["behind"]["behind"]["test"]
            ),
            (&json!("vm-a"), &json!("vm-b"), &json!("vm-d")),
            "a hold put behind took the place of one already there: {hold}"
        );
    }

    /// The tests held, the one a switch reads first, as the hold's file
    /// nests them.
    fn held(state: &State) -> Vec<String> {
        let mut tests = Vec::new();
        let mut next = state.hold();
        while let Some(hold) = next {
            tests.extend(hold["test"].as_str().map(str::to_owned));
            next = Some(hold["behind"].clone()).filter(Value::is_object);
        }
        tests
    }

    /// Two breaks held at once, vm-b's over vm-a's.
    fn two_held(state: &State) {
        state
            .set_hold(&json!({
                "test": "vm-b", "bad": "s", "since": "s",
                "behind": { "test": "vm-a", "bad": "s", "since": "s" },
            }))
            .unwrap();
    }

    #[test]
    fn a_hold_kept_behind_another_clears_when_its_test_passes_first() {
        // Whoever broke the first is told first, and may well mend first.
        // A hold that waited behind for its turn to be looked at stood
        // again, on a green test, once the other was mended.
        let state = state("behind-mends-first");
        two_held(&state);
        let world = Stand {
            head: "n".into(),
            merges: names("n"),
            changed: changed("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("n", "vm-b", &[1]);
        assert_eq!(
            round(&world, &state, "c").unwrap(),
            Round::Failed("n".into())
        );
        assert_eq!(
            held(&state),
            names("vm-b"),
            "a hold kept behind outlived its test's pass"
        );
        assert!(state.hold_file().exists(), "the hold left stops no switch");
        let mended = told(&state, "mended");
        assert!(
            mended.len() == 1 && mended[0]["test"] == "vm-a" && mended[0]["head"] == "n",
            "a test mended behind another's hold wasn't told as mended: {mended:?}"
        );
    }

    #[test]
    fn a_test_held_behind_another_that_still_fails_is_searched_no_more() {
        let state = state("behind-left-be");
        two_held(&state);
        let world = Stand {
            head: "n".into(),
            merges: names("m n"),
            changed: changed("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[1])
        .exits("n", "vm-b", &[1]);
        assert_eq!(
            round(&world, &state, "c").unwrap(),
            Round::Failed("n".into())
        );
        let found: Vec<Value> = findings(&state)
            .iter()
            .map(|finding| finding["kind"].clone())
            .collect();
        assert!(
            found.is_empty(),
            "a test already held was searched and told again: {found:?}"
        );
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "a test already held was listed as quarantined"
        );
        assert_eq!(
            held(&state),
            names("vm-b vm-a"),
            "the holds didn't stand as they were"
        );
    }

    #[test]
    fn a_round_taken_up_before_a_holds_break_leaves_the_hold_though_its_test_passes() {
        // A round that ended unfinished is taken up again at its own
        // head, while the quick look holds breaks at main's newest. The
        // test passes at the older head, where its break isn't yet, and
        // the hold was cleared as mended with main still red. A hold
        // whose merge no search found is placed by the head it failed at.
        let found = json!({ "test": "vm-a", "bad": "m", "since": "h", "failed_at": "q" });
        let unsettled = json!({ "test": "vm-a", "bad": null, "since": "h", "head": "q" });
        for (name, hold) in [("before-the-break", found), ("before-it-failed", unsettled)] {
            let state = state(name);
            state.set_heads("s", "s").unwrap();
            state.begin("h").unwrap();
            state.set_hold(&hold).unwrap();
            let world = Stand {
                head: "q".into(),
                merges: names("h m q"),
                changed: changed("vm-a"),
                ..Stand::default()
            }
            .exits("q", "vm-a", &[1, 1]);
            assert_eq!(
                round(&world, &state, "s").unwrap(),
                Round::Passed("h".into())
            );
            assert_eq!(
                (held(&state), told(&state, "mended")),
                (names("vm-a"), Vec::new()),
                "a hold was cleared at a head from before its break: {hold}"
            );
        }
    }

    #[test]
    fn a_test_not_yet_on_main_at_a_rounds_head_keeps_the_hold_its_break_left() {
        // The same round, where the held check was added after its head:
        // it read as gone from main.
        let state = state("before-the-check");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        state
            .set_hold(&json!({ "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" }))
            .unwrap();
        let world = Stand {
            head: "q".into(),
            merges: names("h m q"),
            changed: changed("vm-a"),
            missing: vec![("h".into(), "check-c".into())],
            ..Stand::default()
        }
        .exits("q", "check-c", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(
            (held(&state), told(&state, "mended")),
            (names("check-c"), Vec::new()),
            "a hold was cleared as gone at a head from before its check was added"
        );
    }

    #[test]
    fn a_held_check_that_passes_at_a_quick_look_has_its_hold_cleared() {
        // A check the quick look held, then mended by a plain revert,
        // builds at the next round's head what it built at the round's
        // base, so no round runs it, and the look that ran it only
        // counted failures: the hold stood on a green main.
        let state = state("quick-clears");
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        state
            .set_hold(&json!({ "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c vm-b"),
            ..Stand::default()
        };
        assert_eq!(quick(&world, &state), Some("r".into()));
        assert_eq!(
            held(&state),
            Vec::<String>::new(),
            "a held check that passed at a quick look kept its hold"
        );
        let mended = told(&state, "mended");
        assert!(
            mended.len() == 1 && mended[0]["test"] == "check-c" && mended[0]["head"] == "r",
            "a check mended at a quick look wasn't told as mended there: {mended:?}"
        );
    }

    #[test]
    fn a_held_test_is_run_at_a_newest_head_that_builds_what_the_rounds_head_did() {
        // The run at main's newest head was skipped where it builds the
        // test as the round's head did, taken as where it failed. A hold
        // the quick look made failed elsewhere, and a revert builds the
        // test as the round's head did. A hold whose merge no search
        // found names the head it failed at as its `head`.
        let found = json!({ "test": "vm-z", "bad": "m", "since": "h", "failed_at": "q" });
        let unsettled = json!({ "test": "vm-z", "bad": null, "since": "h", "head": "q" });
        for (name, hold) in [
            ("forward-as-found", found),
            ("forward-unsettled", unsettled),
        ] {
            let state = state(name);
            state.set_heads("s", "s").unwrap();
            state.begin("h").unwrap();
            state.set_hold(&hold).unwrap();
            let world = Stand {
                head: "r".into(),
                merges: names("h m q"),
                changed: changed("vm-a"),
                newest_builds_as: Some("h".into()),
                ..Stand::default()
            };
            assert_eq!(
                round(&world, &state, "s").unwrap(),
                Round::Passed("h".into())
            );
            assert_eq!(
                held(&state),
                Vec::<String>::new(),
                "a held test wasn't run at a head that builds it other than where it failed: \
                 {hold}"
            );
            let mended = told(&state, "mended");
            assert!(
                mended.len() == 1 && mended[0]["head"] == "r",
                "a test mended at main's newest head wasn't told as mended there: {mended:?}"
            );
        }
    }

    #[test]
    fn a_held_check_that_fails_at_a_quick_look_keeps_its_hold() {
        let state = state("quick-still-red");
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        state
            .set_hold(&json!({ "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c"),
            ..Stand::default()
        }
        .exits("r", "check-c", &[1, 1]);
        assert_eq!(quick(&world, &state), Some("r".into()));
        assert_eq!(
            (held(&state), told(&state, "mended")),
            (names("check-c"), Vec::new()),
            "a quick look cleared the hold on a check that failed at its head"
        );
        let hold = state.hold().expect("the hold was lost");
        assert_eq!(
            (&hold["failed_at"], &hold["fails_at"]),
            (&json!("q"), &json!("r")),
            "a held check that failed again didn't have where written to its hold: {hold}"
        );
    }

    #[test]
    fn a_pass_between_the_merge_blamed_and_the_head_it_failed_at_leaves_the_hold() {
        // A fix and a second break can both come between the merge a
        // search blamed and the head the test failed at, so a pass at a
        // head between them says nothing of that head.
        let state = state("between");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "q" }))
            .unwrap();
        let world = Stand {
            head: "q".into(),
            merges: names("m h q"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("q", "vm-a", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(
            (held(&state), told(&state, "mended")),
            (names("vm-a"), Vec::new()),
            "a hold was cleared at a head from before the one its test failed at"
        );
        // Asked of the clear itself, which a run at main's newest head
        // reaches with no guard of its caller's.
        clear_hold_of(&world, &state, "vm-a", "h", "passes at h").unwrap();
        assert_eq!(
            held(&state),
            names("vm-a"),
            "the clear itself took a hold at a head from before its break"
        );
    }

    #[test]
    fn a_held_test_that_fails_again_is_not_run_at_a_newest_head_that_builds_it_the_same() {
        // The hold says where the test first failed, and the head since
        // that moved it failed it again: main's newest head builds it
        // as that one did, which differs from the first, and ran it
        // twice more at every such head.
        let state = state("fails-again");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        state
            .set_hold(&json!({ "test": "vm-z", "bad": "g", "since": "s", "failed_at": "g" }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("g h"),
            changed: changed("vm-a vm-z"),
            newest_builds_as: Some("h".into()),
            ..Stand::default()
        }
        .exits("h", "vm-z", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into())
        );
        let hold = state.hold().expect("the hold was lost");
        assert_eq!(
            (&hold["failed_at"], &hold["fails_at"]),
            (&json!("g"), &json!("h")),
            "a held test that failed again didn't have where written to its hold: {hold}"
        );
        let built = world.built.lock().unwrap().clone();
        assert!(
            !built.contains(&("r".to_owned(), "vm-z".to_owned())),
            "a held test was run at a newest head that builds it as it last failed: {built:?}"
        );
    }

    #[test]
    fn a_held_test_that_fails_at_a_head_from_before_its_break_moves_nothing_back() {
        // A round taken up at an older head runs no held test whose
        // break it doesn't hold: a failure there, written as where the
        // test last failed, would let a head between the two clear it.
        let state = state("fails-before");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "h", "failed_at": "q" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "q".into(),
            merges: names("h m q"),
            changed: changed("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1, 1])
        .exits("q", "vm-a", &[1, 1]);
        round(&world, &state, "s").unwrap();
        assert_eq!(
            state.hold(),
            Some(hold),
            "a hold was written again at a head from before its break"
        );
    }

    #[test]
    fn a_quick_look_waits_on_no_settles_write_and_asks_again_at_the_next() {
        // A settle can hold the write through its runs, for half an hour
        // or more. The look leaves what it found unwritten and its head
        // unkept, so the next look finds it again.
        let state = state("quick-busy");
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        state
            .set_hold(&json!({ "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let looked = settler.write(|| quick_beside(&world, &state, &settler));
        assert_eq!(looked, Ok(None), "a look that couldn't write kept its head");
        assert_eq!(
            (held(&state), state.quick()),
            (names("check-c"), Some("q".into())),
            "a look that couldn't write cleared the hold all the same, or won't ask again"
        );
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains("as a settle writes it or the net leaves, so what check-c did at r is"),
            "a look that left a hold unwritten said nothing of it: {log}"
        );
    }

    /// A hold on check-c made at q, a look last at q, and a world at r
    /// where check-c fails twice.
    fn check_c_held_fails_at_r(name: &str) -> (Scratch, Stand) {
        let state = state(name);
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        state
            .set_hold(&json!({ "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c"),
            ..Stand::default()
        }
        .exits("r", "check-c", &[1, 1]);
        (state, world)
    }

    #[test]
    fn a_look_that_owes_a_held_checks_failure_says_so_once_and_moves_on() {
        // The look owed a held check's failure as it heard it, and said
        // so. Its own end then owed it again with a second line, and
        // asked again from the same base for a failure already kept.
        let (state, world) = check_c_held_fails_at_r("quick-owes-once");
        let settler = Settler::new(&world, &state);
        let looked = while_a_settle_writes(&settler, || quick_beside(&world, &state, &settler));
        let log = said(&state);
        assert_eq!(
            (
                looked,
                log.matches("that check-c failed again at r is kept")
                    .count(),
                log.matches("what check-c did at r").count()
            ),
            (Ok(Some("r".into())), 1, 0),
            "a look said twice that a held check's failure is kept, or asks again for it: {log}"
        );
    }

    #[test]
    fn a_look_whose_check_has_no_hold_asks_for_no_write_of_its_pass() {
        // A pass clears a hold, so one of a check with none has nothing
        // to write: asked for all the same, it would find the write
        // taken while a settle runs, and keep the look at its base for
        // every check main moved.
        let (state, world) = check_c_held_fails_at_r("quick-pass-unheld");
        // Main moved check-d alone, which no hold is on, and it passes.
        let world = Stand {
            changed: changed("check-d"),
            ..world
        };
        let settler = Settler::new(&world, &state);
        let looked = while_a_settle_writes(&settler, || quick_beside(&world, &state, &settler));
        let log = said(&state);
        assert_eq!(
            (looked, log.matches("what check-d did at r").count()),
            (Ok(Some("r".into())), 0),
            "a look waited on the hold's write for a check that has no hold: {log}"
        );
    }

    #[test]
    fn a_failure_a_look_left_unwritten_is_written_by_the_next_that_may_write() {
        let (state, world) = check_c_held_fails_at_r("quick-busy-owed");
        let settler = Settler::new(&world, &state);
        let looked = while_a_settle_writes(&settler, || quick_beside(&world, &state, &settler));
        assert_eq!(
            looked,
            Ok(Some("r".into())),
            "a look that owed a failure asks again for it"
        );
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(Value::Null),
            "a look wrote the hold while a settle did, or waited to"
        );
        // A write that waits on none writes what is owed first, as one
        // that waits does.
        assert_eq!(settler.write_unless_busy(|| ()), Some(()));
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("r")),
            "the next write that found the hold free left a look's failure unwritten"
        );
    }

    #[test]
    fn a_look_owes_each_held_check_it_couldnt_write_and_not_the_first_alone() {
        // The look ended at the first hold it couldn't write, so a
        // second held check that failed at the same head was neither
        // written nor owed.
        let state = state("quick-busy-two");
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        state
            .set_hold(&json!({
                "test": "check-d", "bad": "m", "since": "h", "failed_at": "q",
                "behind": { "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" },
            }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c check-d"),
            ..Stand::default()
        }
        .exits("r", "check-c", &[1, 1])
        .exits("r", "check-d", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let looked = while_a_settle_writes(&settler, || quick_beside(&world, &state, &settler));
        assert_eq!(
            (looked, state.quick()),
            (Ok(Some("r".into())), Some("r".into())),
            "a look that owed two failures asks again for them"
        );
        assert_eq!(settler.write_unless_busy(|| ()), Some(()));
        let marks: Vec<Value> = state
            .holds()
            .iter()
            .map(|hold| hold["fails_at"].clone())
            .collect();
        assert_eq!(
            marks,
            [json!("r"), json!("r")],
            "a look owed only the first held check whose failure it couldn't write"
        );
    }

    #[test]
    fn a_held_test_that_fails_at_mains_newest_head_has_that_written_to_its_hold() {
        let state = state("fails-at-newest");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        state
            .set_hold(&json!({ "test": "vm-z", "bad": "g", "since": "s", "failed_at": "g" }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("g h"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("r", "vm-z", &[1, 1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        let hold = state.hold().expect("the hold was lost");
        assert_eq!(
            (held(&state), &hold["fails_at"]),
            (names("vm-z"), &json!("r")),
            "a held test that failed at main's newest head didn't have that written: {hold}"
        );
    }

    #[test]
    fn a_run_handed_at_a_head_from_before_the_last_failure_moves_nothing_back() {
        // A run at main's newest head is handed when its round hears
        // the failure, and may be taken up after a later round wrote
        // where the test failed since. Its failure at the older head,
        // written as the last, let a pass between the two clear the
        // hold, and a pass there clears nothing, so it isn't run.
        let state = state("forward-late");
        let hold = json!({
            "test": "vm-z", "bad": "g", "since": "s", "failed_at": "g", "fails_at": "n",
        });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("g h m"),
            ..Stand::default()
        }
        .exits("m", "vm-z", &[1, 1]);
        let settler = Settler::new(&world, &state);
        settler.hand(Job::Forward {
            head: "h".into(),
            newest: "m".into(),
            test: "vm-z".into(),
        });
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        assert_eq!(
            (state.hold(), world.built()),
            (Some(hold.clone()), Vec::new()),
            "a run handed at an older head ran, or moved where the test last failed back"
        );
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains("vm-z's run at m is let go unrun, as its hold says it failed at n since"),
            "a run let go unrun, which kept any other from being handed, said nothing: {log}"
        );
        assert!(
            !log.contains("git doesn't"),
            "a run git placed before its hold's mark was said as one git couldn't place: {log}"
        );
        let settler = Settler::new(&world, &state);
        settler.failed_again("vm-z", "m").unwrap();
        assert_eq!(
            state.hold(),
            Some(hold),
            "a failure at an older head, however it was heard, moved the mark back"
        );
        settler.failed_again("vm-z", "elsewhere").unwrap();
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("n")),
            "a failure at a head git can't place against the mark moved it"
        );
    }

    /// Run `asked` while another thread holds the settler's write, as a
    /// settle does through its runs. It lets go once `asked` ends, or
    /// after ten seconds should `asked` wait on it, so a case that waits
    /// fails by what was written rather than hanging, and one on a busy
    /// machine isn't let through to the write before it asks.
    fn while_a_settle_writes<R>(settler: &Settler, asked: impl FnOnce() -> R) -> R {
        while_a_settle_writes_until(settler, &|| false, asked)
    }

    /// Run `asked` while another thread holds the settler's write, as
    /// `while_a_settle_writes` does, which lets go as soon as `seen`
    /// holds too: for what `asked` does before it waits on the write.
    fn while_a_settle_writes_until<R>(
        settler: &Settler,
        seen: &(dyn Fn() -> bool + Sync),
        asked: impl FnOnce() -> R,
    ) -> R {
        use std::sync::mpsc::RecvTimeoutError::Timeout;
        let (holds, held) = std::sync::mpsc::channel();
        let (ended, end) = std::sync::mpsc::channel::<()>();
        std::thread::scope(|scope| {
            scope.spawn(move || {
                settler.write(|| {
                    holds.send(()).unwrap();
                    let until = Instant::now() + Duration::from_secs(10);
                    // What `seen` looks for wakes nothing, so it is asked
                    // every few milliseconds, between waits on `asked`.
                    while Instant::now() < until && !seen() {
                        if end.recv_timeout(Duration::from_millis(5)) != Err(Timeout) {
                            break;
                        }
                    }
                });
            });
            held.recv().unwrap();
            let done = asked();
            let _ = ended.send(());
            done
        })
    }

    /// What the net has said, as its log keeps it.
    fn said(state: &State) -> String {
        fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default()
    }

    #[test]
    fn a_round_waits_on_no_settles_write_to_say_a_held_test_failed_again() {
        // A held test fails again at most heads while its hold stands,
        // and a settle can hold the write through its runs, for half an
        // hour or more: the round's start waited on it each time.
        let state = state("round-busy");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m n"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let moved = changed("vm-a");
        let holds = while_a_settle_writes(&settler, || {
            clear_what_mended(&world, &state, &settler, &moved, "n")
        });
        assert_eq!(
            holds,
            Ok(vec![hold]),
            "a round waited on a settle's write to say a held test failed again"
        );
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains("that vm-a failed again at n is kept, and written with the hold's next"),
            "a round that left a failure unwritten said nothing of it: {log}"
        );
    }

    #[test]
    fn a_held_test_that_fails_with_the_rest_of_a_round_is_written_to_its_hold() {
        // A round runs a held test first, and where no builder took
        // that run it runs again with the rest. Failing there, it was
        // written to no hold and owed to none, so nothing kept a pass
        // at a head before it from clearing the hold.
        let state = state("round-fails-with-the-rest");
        let world = untaken_before_the_rest(&state, "vm-a", None);
        let round = round(&world, &state, "s");
        assert_eq!(
            (round, state.hold().map(|hold| hold["fails_at"].clone())),
            (Ok(Round::Failed("k".into())), Some(json!("k"))),
            "a held test's failure among a round's other tests wasn't written: {}",
            said(&state)
        );
    }

    /// A hold on vm-a, and a world at k where no builder takes vm-a's
    /// run before the round's other tests and it fails twice among them,
    /// the tests that changed being `moved`.
    fn untaken_before_the_rest(
        state: &State,
        moved: &str,
        as_it_builds: Option<Box<dyn Fn() + Send + Sync>>,
    ) -> Stand {
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let mut exits = vec![UNSENT; SENDS as usize];
        exits.extend([1, 1]);
        Stand {
            head: "k".into(),
            merges: names("m k"),
            changed: changed(moved),
            as_it_builds,
            ..Stand::default()
        }
        .exits("k", "vm-a", &exits)
    }

    #[test]
    fn a_held_test_failing_with_the_rest_is_kept_before_the_rest_end() {
        // The round kept the failure once every test of it had ended,
        // an hour or more after hearing it, and a run handed earlier and
        // taken up late could clear the hold with a pass in between.
        let state = state("round-keeps-as-heard").at_once(1);
        let file = state.root.join("hold.json");
        let seen = std::sync::Arc::new(Mutex::new(Vec::new()));
        let notes = std::sync::Arc::clone(&seen);
        // What the hold says as each build begins: vm-b's is the last.
        let looks = move || {
            let hold = fs::read_to_string(&file).unwrap_or_default();
            let hold: Value = serde_json::from_str(&hold).unwrap_or_default();
            notes.lock().unwrap().push(hold["fails_at"].clone());
        };
        let world = untaken_before_the_rest(&state, "vm-a vm-b", Some(Box::new(looks))).exits(
            "k",
            "vm-b",
            &[0],
        );
        let round = round(&world, &state, "s");
        let last = seen.lock().unwrap().last().cloned();
        assert_eq!(
            (round, last),
            (Ok(Round::Failed("k".into())), Some(json!("k"))),
            "vm-b began with vm-a's failure at k not yet written to its hold: {}",
            said(&state)
        );
    }

    /// A hold on vm-a made at m, and a world whose head is k.
    fn held_since_m(name: &str) -> (Scratch, Stand) {
        let state = state(name);
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "k".into(),
            merges: names("m k"),
            ..Stand::default()
        };
        (state, world)
    }

    #[test]
    fn a_hold_made_since_the_round_began_is_written_as_its_test_fails() {
        // A round reads the holds as it begins, and a settle of an
        // earlier round's search can make one while it runs: the test
        // isn't among those the round leaves be, and its hold stands.
        let (state, world) = held_since_m("round-hold-made-since");
        let settler = Settler::new(&world, &state);
        Breaking::new(&world, &state, &settler, "s", "k", |_: &str| false)
            .heard("vm-a", Outcome::Failed);
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("k")),
            "a failure at k wasn't written to a hold made since its round began: {}",
            said(&state)
        );
    }

    #[test]
    fn a_test_with_no_hold_that_fails_while_a_settle_writes_is_owed_nothing() {
        let (state, world) = held_since_m("round-heard-unheld");
        let settler = Settler::new(&world, &state);
        while_a_settle_writes(&settler, || {
            Breaking::new(&world, &state, &settler, "s", "k", |_: &str| true)
                .heard("vm-b", Outcome::Failed);
        });
        assert_eq!(
            owed(&state),
            Vec::new(),
            "a failure of vm-b, which no hold stands on, was owed: {}",
            said(&state)
        );
    }

    #[test]
    fn a_failure_heard_whose_write_fails_is_said_and_stays_owed() {
        let (state, world) = held_since_m("round-heard-unwritable");
        let settler = Settler::new(&world, &state);
        let Some(shut) = unwritable(&state) else {
            return;
        };
        Breaking::new(&world, &state, &settler, "s", "k", |_: &str| true)
            .heard("vm-a", Outcome::Failed);
        drop(shut);
        let log = said(&state);
        settler.write(|| ());
        assert_eq!(
            (
                log.contains("that vm-a failed again at k couldn't be written to its hold: "),
                state.hold().map(|hold| hold["fails_at"].clone())
            ),
            (true, Some(json!("k"))),
            "a failure heard whose write failed went unsaid, or wasn't written next: {log}"
        );
    }

    /// How often a round says vm-a's failure at k is kept, and what is
    /// owed after, having heard it twice while a settle writes: `written`
    /// has it heard once before that, with the write free.
    fn kept_heard_twice(name: &str, written: bool) -> (usize, Vec<(String, String)>) {
        let (state, world) = held_since_m(name);
        let settler = Settler::new(&world, &state);
        if written {
            failed_while_held(&state, &settler, "vm-a", "k").unwrap();
        }
        while_a_settle_writes(&settler, || {
            for _ in 0..2 {
                failed_while_held(&state, &settler, "vm-a", "k").unwrap();
            }
        });
        let kept = "that vm-a failed again at k is kept";
        (said(&state).matches(kept).count(), owed(&state))
    }

    #[test]
    fn a_round_that_owes_a_failure_twice_says_it_is_kept_once() {
        // The round hears a held test fail before the rest and again
        // with them, and a settle can hold the write through both.
        assert_eq!(
            kept_heard_twice("round-owes-once", false),
            (1, vec![("vm-a".to_owned(), "k".to_owned())]),
            "a failure owed twice by one round was said twice, or not owed"
        );
    }

    #[test]
    fn a_failure_its_hold_says_already_is_owed_no_more_when_heard_again() {
        // The round's first run wrote it, and a settle holds the write
        // as the round meets it again: it was owed, and said as kept,
        // though the hold said it.
        assert_eq!(
            kept_heard_twice("round-written-once", true),
            (0, Vec::new()),
            "a failure the hold says already was said as kept, or owed again"
        );
    }

    #[test]
    fn a_failure_at_the_head_its_hold_was_made_at_is_owed_nothing() {
        // A hold made at k says its test failed there, though it names
        // no later failure: met again at k while a settle writes, that
        // was owed and said as kept.
        let (state, world) = held_since_m("round-held-at-this-head");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "k" });
        state.set_hold(&hold).unwrap();
        let settler = Settler::new(&world, &state);
        while_a_settle_writes(&settler, || {
            failed_while_held(&state, &settler, "vm-a", "k").unwrap();
        });
        assert_eq!(
            (said(&state).matches("is kept").count(), owed(&state)),
            (0, Vec::new()),
            "a failure at the head its hold was made at was said as kept, or owed"
        );
    }

    #[test]
    fn a_failure_owed_as_heard_is_written_as_the_round_ends_once_the_write_is_free() {
        // The write was taken as the round heard vm-a fail, and free
        // again by the round's end: asked again there, the failure is
        // written then and waits on no later write of the hold.
        let state = state("round-end-asks-again").at_once(1);
        let freed = FreedOnceOwed::new(&state, "vm-a");
        let world = untaken_before_the_rest(&state, "vm-a vm-b", Some(freed.waits()));
        let settler = Settler::new(&world, &state);
        let round = freed.around(&settler, || round_beside(&world, &state, "s", &settler));
        assert_eq!(
            (
                round,
                state.hold().map(|hold| hold["fails_at"].clone()),
                owed(&state)
            ),
            (Ok(Round::Failed("k".into())), Some(json!("k")), Vec::new()),
            "a failure owed as it was heard waited past its round's end to be written: {}",
            said(&state)
        );
        // Written as it was heard, the settle having let go too soon,
        // it would say nothing of being kept, and prove nothing here.
        assert_eq!(
            said(&state)
                .matches("that vm-a failed again at k is kept")
                .count(),
            1,
            "the failure wasn't owed as it was heard, so the round's end had nothing to write"
        );
    }

    #[test]
    fn a_failure_a_look_owed_as_heard_is_written_as_the_look_ends_once_the_write_is_free() {
        let (state, world) = check_c_held_fails_at_r("quick-end-asks-again");
        let state = state.at_once(1);
        let freed = FreedOnceOwed::new(&state, "check-c");
        let world = Stand {
            changed: changed("check-c check-d"),
            as_it_builds: Some(freed.waits()),
            ..world
        };
        let settler = Settler::new(&world, &state);
        let looked = freed.around(&settler, || quick_beside(&world, &state, &settler));
        assert_eq!(
            (
                looked,
                state.hold().map(|hold| hold["fails_at"].clone()),
                owed(&state)
            ),
            (Ok(Some("r".into())), Some(json!("r")), Vec::new()),
            "a failure owed as it was heard waited past its look's end to be written: {}",
            said(&state)
        );
        assert_eq!(
            said(&state)
                .matches("that check-c failed again at r is kept")
                .count(),
            1,
            "the failure wasn't owed as it was heard, so the look's end had nothing to write"
        );
    }

    /// A settle that holds the hold's write until a failure of `test`
    /// is owed, and the wait a build after that makes for it to let
    /// go: what hears the failure finds the write taken, and what comes
    /// after the next build finds it free. The tests run one at a time.
    struct FreedOnceOwed {
        kept: std::path::PathBuf,
        test: &'static str,
        gone: std::sync::Arc<AtomicBool>,
    }

    impl FreedOnceOwed {
        fn new(state: &State, test: &'static str) -> Self {
            Self {
                kept: state.root.join("unwritten.json"),
                test,
                gone: std::sync::Arc::default(),
            }
        }

        /// Whether the state whose owed failures `kept` holds owes one
        /// of `test`.
        fn owes(kept: &Path, test: &str) -> bool {
            fs::read_to_string(kept).is_ok_and(|kept| kept.contains(test))
        }

        /// What the world runs as each build begins: nothing until the
        /// failure is owed, and from then a wait for the settle to let
        /// the write go, ten seconds at most.
        fn waits(&self) -> Box<dyn Fn() + Send + Sync> {
            let (kept, test) = (self.kept.clone(), self.test);
            let gone = std::sync::Arc::clone(&self.gone);
            Box::new(move || {
                let until = Instant::now() + Duration::from_secs(10);
                while Self::owes(&kept, test)
                    && !gone.load(Ordering::SeqCst)
                    && Instant::now() < until
                {
                    // The settle's leaving wakes nothing here, so it
                    // is asked each millisecond.
                    std::thread::sleep(Duration::from_millis(1));
                }
            })
        }

        /// Run `asked` with the settle holding the write, which it lets
        /// go once the failure is owed, or after ten seconds, so a case
        /// that owes nothing fails by what was written and doesn't hang.
        fn around<R>(&self, settler: &Settler, asked: impl FnOnce() -> R) -> R {
            let (holds, held) = std::sync::mpsc::channel();
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    settler.write(|| {
                        holds.send(()).unwrap();
                        let until = Instant::now() + Duration::from_secs(10);
                        while !Self::owes(&self.kept, self.test) && Instant::now() < until {
                            // The file's change wakes nothing, so it is
                            // read each millisecond.
                            std::thread::sleep(Duration::from_millis(1));
                        }
                    });
                    self.gone.store(true, Ordering::SeqCst);
                });
                held.recv().unwrap();
                asked()
            })
        }
    }

    #[test]
    fn a_held_test_main_lists_since_its_round_began_has_its_failure_kept() {
        // Listed at main's newest head and not at the round's, a held
        // test that fails with the round's others is filed as failing
        // in quarantine as the round ends, which asks nothing of its
        // hold: only what hears the test end keeps the failure.
        let state = state("held-listed-since");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let mut exits = vec![UNSENT; SENDS as usize];
        exits.extend([1, 1]);
        let world = Stand {
            head: "n".into(),
            merges: names("m h"),
            changed: changed("vm-a"),
            listed_since: names("vm-a"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &exits);
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        assert_eq!(
            (
                round,
                state.hold().map(|hold| hold["fails_at"].clone()),
                findings(&state)[0]["kind"].clone()
            ),
            (
                Ok(Round::Passed("h".into())),
                Some(json!("h")),
                json!("failed-in-quarantine")
            ),
            "a held test main lists since didn't have its failure at h kept: {}",
            said(&state)
        );
    }

    #[test]
    fn a_hold_made_after_its_test_was_heard_is_written_as_the_round_ends() {
        // A settle of an earlier round's search can make a hold after
        // this round heard its test fail and before the round ends: the
        // round asked only of the holds it began with, so the failure
        // at its head was written nowhere.
        let state = state("round-hold-made-after").at_once(1);
        let made = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        let world = Stand {
            head: "k".into(),
            merges: names("m k"),
            changed: changed("vm-a vm-b"),
            as_it_builds: Some(made_at_the_third_build(&state, &made)),
            ..Stand::default()
        }
        .exits("k", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        assert_eq!(
            (
                round,
                state.hold().map(|hold| hold["fails_at"].clone()),
                built_in_turn(&world).as_str()
            ),
            (
                Ok(Round::Failed("k".into())),
                Some(json!("k")),
                "vm-a vm-a vm-b"
            ),
            "a failure at k wasn't written to a hold made after it was heard, or the hold \
             wasn't made as vm-b began: {}",
            said(&state)
        );
    }

    /// What a world runs as each build begins, which writes `made` as
    /// the hold when the third begins: after a first test's two runs,
    /// where the tests run one at a time. A case that leans on that
    /// order asserts it (`built_in_turn`), since a hold made before
    /// the test is heard is written as it is heard.
    fn made_at_the_third_build(state: &State, made: &Value) -> Box<dyn Fn() + Send + Sync> {
        let file = state.root.join("hold.json");
        let made = made.to_string();
        let builds = std::sync::atomic::AtomicUsize::new(0);
        Box::new(move || {
            if builds.fetch_add(1, Ordering::SeqCst) == 2 {
                fs::write(&file, &made).unwrap();
            }
        })
    }

    /// The checks `world` built, in the order their builds began.
    fn built_in_turn(world: &Stand) -> String {
        let built: Vec<String> = world.built().into_iter().map(|(_, check)| check).collect();
        built.join(" ")
    }

    #[test]
    fn a_hold_made_after_its_check_was_heard_is_written_as_the_look_ends() {
        // As a round's end did, the look's asked only of the holds the
        // look began with, so a hold a settle made while its other
        // checks ran left the failure at the look's head unwritten.
        let state = state("quick-hold-made-after").at_once(1);
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        let made = json!({ "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" });
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c check-d"),
            as_it_builds: Some(made_at_the_third_build(&state, &made)),
            ..Stand::default()
        }
        .exits("r", "check-c", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let looked = quick_beside(&world, &state, &settler);
        assert_eq!(
            (
                looked,
                state.hold().map(|hold| hold["fails_at"].clone()),
                built_in_turn(&world).as_str()
            ),
            (
                Ok(Some("r".into())),
                Some(json!("r")),
                "check-c check-c check-d"
            ),
            "a failure at r wasn't written to a hold made after it was heard, or the hold \
             wasn't made as check-d began: {}",
            said(&state)
        );
    }

    #[test]
    fn a_held_test_failing_in_a_round_at_a_head_git_cant_place_is_owed() {
        // The round's first run of a held test is left out where git
        // can't place the head against the hold's mark, so its failure
        // is heard only with the rest.
        let state = state("round-fails-unplaced");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "k".into(),
            merges: names("m k"),
            changed: changed("vm-a"),
            unplaced: names("m"),
            ..Stand::default()
        }
        .exits("k", "vm-a", &[1, 1]);
        let round = round(&world, &state, "s");
        assert_eq!(
            (round, owed(&state)),
            (
                Ok(Round::Failed("k".into())),
                vec![("vm-a".to_owned(), "k".to_owned())]
            ),
            "a held test's failure at a head git can't place wasn't owed: {}",
            said(&state)
        );
    }

    #[test]
    fn a_run_at_mains_newest_head_that_fails_while_a_settle_writes_is_owed() {
        // The run waited for the settle's write, half an hour or more
        // at most heads, with its failure kept nowhere but its job: a
        // round's pass at an older head could take the write first and
        // clear the hold. A round and the quick look owe it there.
        let (state, world) = held_since_m("forward-fails-busy");
        let world = world.exits("k", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        while_a_settle_writes(&settler, || handed(&settler, "m", "k"));
        assert_eq!(
            (
                owed(&state),
                state.hold().map(|hold| hold["fails_at"].clone()),
                state.keeps_settling("vm-a")
            ),
            (
                vec![("vm-a".to_owned(), "k".to_owned())],
                Some(Value::Null),
                false
            ),
            "a run at main's newest head waited on a settle's write to keep its failure, or \
             kept its job once the failure was owed: {}",
            said(&state)
        );
        // The net started next writes what this one owed.
        Settler::new(&world, &state).write(|| ());
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("k")),
            "a failure owed by a run at main's newest head wasn't written by the next write"
        );
    }

    #[test]
    fn a_run_at_mains_newest_head_that_fails_with_its_hold_gone_is_owed_nothing() {
        // The run reads its hold as it begins, and a round can clear
        // the hold while it goes: the failure was owed all the same,
        // said as kept, then dropped with a second line by the next
        // write. It is said once, as written nowhere.
        let (state, world) = held_since_m("forward-fails-hold-gone");
        let file = state.root.join("hold.json");
        let world = Stand {
            as_it_builds: Some(Box::new(move || fs::write(&file, "null").unwrap())),
            ..world
        }
        .exits("k", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        while_a_settle_writes(&settler, || handed(&settler, "m", "k"));
        let log = said(&state);
        assert_eq!(
            (
                owed(&state),
                log.matches("is kept").count(),
                log.matches("vm-a failed at k, which is written nowhere, as no hold on it")
                    .count(),
                state.keeps_settling("vm-a")
            ),
            (Vec::new(), 0, 1, false),
            "a run that failed with its hold cleared meanwhile was owed its failure, or \
             ended with no word: {log}"
        );
    }

    #[test]
    fn a_hold_left_unasked_for_naming_no_head_has_its_next_runs_end_said() {
        // Each line that leaves a hold unasked sends its reader to a
        // run to come, and only the one for a job in hand forgot what
        // was last said of the test: a round's run that then ended as
        // the one before did ended with no word.
        let state = state("forward-unasked-no-mark");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "k".into(),
            merges: names("m h k"),
            newest_builds_as: Some("h".into()),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        handed(&settler, "h", "k");
        settler.owe_since("vm-a", "n", 5);
        handed(&settler, "h", "k");
        let log = said(&state);
        assert_eq!(
            (
                log.matches("its hold names no head its test failed at")
                    .count(),
                log.matches("vm-a's run at k is let go unrun, as k builds it as h does")
                    .count()
            ),
            (1, 2),
            "a hold left unasked for naming no head didn't have its next run's end said: {log}"
        );
    }

    #[test]
    fn a_run_owed_at_mains_newest_head_isnt_run_again_at_the_next_as_a_settle_writes() {
        // The hold says where its test last failed only once a write
        // lands what is owed. While a settle wrote, each head of main
        // that built the test as the head owed did, and not as the
        // hold's stale mark did, ran it again, two VM runs a head, to
        // hear what the run before said.
        let (state, world) = held_since_m("forward-owed-next-head");
        let world = Stand {
            merges: names("m k n"),
            same: names("n"),
            ..world
        }
        .exits("k", "vm-a", &[1, 1])
        .exits("n", "vm-a", &[1, 1]);
        let owed_at_k = || !owed(&state).is_empty();
        let (handed, at_n, hold) = handed_k_then_n(&state, &world, &owed_at_k);
        assert_eq!(
            (handed, at_n, hold.map(|hold| hold["fails_at"].clone())),
            (true, 0, Some(json!("k"))),
            "a held test owed at k ran again at n, which builds it as k does, while the \
             settle wrote: {}",
            said(&state)
        );
    }

    #[test]
    fn a_head_that_builds_a_held_test_otherwise_is_run_though_a_failure_is_owed() {
        // A fix forward lands while a settle writes: its head builds
        // the test as no head owed does, so its run isn't a repeat, and
        // a job for the head before that waited on the write would have
        // had it dropped unrun.
        let (state, world) = held_since_m("forward-owed-fixed-next");
        let world = Stand {
            merges: names("m k n"),
            ..world
        }
        .exits("k", "vm-a", &[1, 1])
        .exits("n", "vm-a", &[0]);
        let owed_at_k = || !owed(&state).is_empty();
        let (handed, at_n, hold) = handed_k_then_n(&state, &world, &owed_at_k);
        assert_eq!(
            (handed, at_n, hold),
            (true, 1, None),
            "a fix forward at n, landed while a settle wrote, wasn't run, or didn't clear \
             the hold once the write was free: {}",
            said(&state)
        );
    }

    #[test]
    fn a_failure_owed_to_another_tests_hold_lets_no_run_of_this_one_go() {
        // What is owed is kept by test: that vm-b failed at k says
        // nothing of how vm-a ends there.
        let (state, world) = held_since_m("forward-owed-to-another");
        let world = world.exits("k", "vm-a", &[1, 1]);
        let settler = Settler::new(&world, &state);
        while_a_settle_writes(&settler, || {
            settler.owe("vm-b", "k");
            handed(&settler, "m", "k");
        });
        let built = world.built();
        let at_k = built.iter().filter(|(commit, _)| commit == "k").count();
        assert!(
            at_k > 0,
            "vm-a's run at k was let go unrun for a failure owed to vm-b's hold there: {}",
            said(&state)
        );
    }

    #[test]
    fn a_held_tests_run_that_waits_its_turn_runs_at_the_newer_head_handed() {
        // One held test's run goes at a time, and a pass waits on its
        // hold's write, half an hour or more behind a settle. Another
        // held test's run waited its turn behind it, and the run a
        // later round handed for it, at the head that fixed it, was
        // dropped: the turn ran at the older head, and a round hands
        // a head once.
        assert_eq!(
            handed_before_a_worker("forward-waiting-takes-newer", &["k", "n"]),
            (names("n"), None),
            "a run that waited its turn ran at the head first handed, not the newer one \
             handed since, which fixed it"
        );
    }

    #[test]
    fn a_run_handed_at_an_older_head_takes_no_newer_runs_place() {
        // A round, the quick look and a hold's write each read main's
        // head themselves and hand on a thread of their own, so the
        // run handed last can name the older head: it took the newer
        // one's place, and the turn ran at a head from before the fix.
        assert_eq!(
            handed_before_a_worker("forward-in-place-older", &["n", "k"]),
            (names("n"), None),
            "a run handed late at an older head took the place of the one that waited at \
             the head that fixed its test"
        );
    }

    /// Hands vm-a's run at each of `heads` in turn, before any worker
    /// starts, on a main of `m k n` where vm-a, held since `m`, fails
    /// at `k` and passes at `n`. Gives the heads it was built at and
    /// the hold left.
    fn handed_before_a_worker(name: &str, heads: &[&str]) -> (Vec<String>, Option<Value>) {
        let state = state(name);
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m k n"),
            ..Stand::default()
        }
        .exits("k", "vm-a", &[1, 1])
        .exits("n", "vm-a", &[0]);
        let settler = Settler::new(&world, &state);
        // None is under way: a settler not yet started only queues.
        for newest in heads {
            settler.hand(Job::Forward {
                head: "m".into(),
                newest: (*newest).into(),
                test: "vm-a".into(),
            });
        }
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        let at = world.built().into_iter().map(|(commit, _)| commit);
        (at.collect(), state.hold())
    }

    #[test]
    fn a_run_handed_in_place_of_one_that_waits_is_kept_and_said_once() {
        // The job kept on disk is what a net that leaves takes up
        // again, so it names the newer head too.
        let state = state("forward-in-place-kept");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m k n"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let run_of = |test: &str, newest: &str| Job::Forward {
            head: "m".into(),
            newest: newest.into(),
            test: test.into(),
        };
        let search_of = |test: &str| Job::Search {
            base: "s".into(),
            head: "n".into(),
            test: test.into(),
        };
        settler.hand(run_of("vm-a", "k"));
        // Another test's run takes no test's place, the same run
        // handed again changes nothing, a search takes no run's place
        // and a run takes no search's.
        settler.hand(run_of("vm-b", "k"));
        settler.hand(run_of("vm-a", "k"));
        settler.hand(search_of("vm-a"));
        settler.hand(search_of("vm-c"));
        settler.hand(run_of("vm-c", "n"));
        let newest_kept = || -> Vec<(String, String)> {
            let mut kept: Vec<_> = state
                .settling()
                .iter()
                .map(|job| {
                    let said = |key: &str| job[key].as_str().unwrap_or_default().to_owned();
                    (said("test"), said("newest"))
                })
                .collect();
            kept.sort();
            kept
        };
        let pair = |test: &str, newest: &str| (test.to_owned(), newest.to_owned());
        assert_eq!(
            (newest_kept(), said(&state)),
            (
                vec![pair("vm-a", "k"), pair("vm-b", "k"), pair("vm-c", "")],
                String::new()
            ),
            "a job that took no run's place was kept or said as one that did"
        );
        settler.hand(run_of("vm-a", "n"));
        assert_eq!(
            newest_kept(),
            [pair("vm-a", "n"), pair("vm-b", "k"), pair("vm-c", "")],
            "the job kept for a run handed in another's place names the older head"
        );
        assert!(
            said(&state).ends_with("vm-a's run, which waits its turn, goes at n, handed since\n"),
            "a run handed in the place of one that waits wasn't said: {}",
            said(&state)
        );
        // The same head handed by another round, an older head and
        // one git can't place each leave the run that waits be.
        settler.hand(Job::Forward {
            head: "k".into(),
            newest: "n".into(),
            test: "vm-a".into(),
        });
        settler.hand(run_of("vm-a", "k"));
        settler.hand(run_of("vm-a", "x"));
        assert_eq!(
            (
                newest_kept(),
                said(&state).matches("waits its turn").count()
            ),
            (
                vec![pair("vm-a", "n"), pair("vm-b", "k"), pair("vm-c", "")],
                1
            ),
            "a run at no newer head took the place of the one that waited, or was said to"
        );
        // Only the head git can't place is said: a net that reads no
        // line of it couldn't tell a fix dropped from an older head.
        let unsaid =
            "vm-a's run that waits stays at n, as git doesn't say whether x comes after it";
        assert_eq!(
            (
                said(&state).matches(unsaid).count(),
                said(&state).matches("stays at").count()
            ),
            (1, 1),
            "a run git couldn't place wasn't said to be left out, or another was: {}",
            said(&state)
        );
    }

    #[test]
    fn of_two_hands_that_cross_as_git_is_asked_the_newest_is_left_waiting() {
        // Git is asked with the queue let go, so a second hand can swap
        // the run that waits while the first hand's ask is out. The
        // first then found another run in the place it asked of: it
        // gave up, and where it named the newest head, that head, which
        // a round hands once, was dropped for one between the two.
        for (name, first, second) in [("first-newest", "p", "n"), ("first-older", "n", "p")] {
            let state = state(&format!("forward-in-place-cross-{name}"));
            let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
            state.set_hold(&hold).unwrap();
            // The first ask of git waits, at most ten seconds, until
            // the second hand is through: it is looked for every few
            // milliseconds, as nothing wakes the one that waits.
            let asks = std::sync::Arc::new((AtomicBool::new(false), AtomicBool::new(false)));
            let waits = std::sync::Arc::clone(&asks);
            let world = Stand {
                head: "p".into(),
                merges: names("m k n p"),
                as_git_is_asked: Some(Box::new(move || {
                    if waits.0.swap(true, Ordering::SeqCst) {
                        return;
                    }
                    let until = Instant::now() + Duration::from_secs(10);
                    while !waits.1.load(Ordering::SeqCst) && Instant::now() < until {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                })),
                ..Stand::default()
            }
            .exits("k", "vm-a", &[1, 1])
            .exits("n", "vm-a", &[1, 1])
            .exits("p", "vm-a", &[0]);
            let settler = Settler::new(&world, &state);
            let run_at = |newest: &str| Job::Forward {
                head: "m".into(),
                newest: newest.into(),
                test: "vm-a".into(),
            };
            // None is under way: a settler not yet started only queues.
            settler.hand(run_at("k"));
            std::thread::scope(|scope| {
                scope.spawn(|| settler.hand(run_at(first)));
                // Until the first hand's ask of git is out, or ten
                // seconds at most, so a hand that never asks fails the
                // case below and doesn't hang it.
                let until = Instant::now() + Duration::from_secs(10);
                while !asks.0.load(Ordering::SeqCst) && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(5));
                }
                settler.hand(run_at(second));
                asks.1.store(true, Ordering::SeqCst);
            });
            std::thread::scope(|scope| {
                settler.start(scope);
                settler.close();
            });
            let at: Vec<String> = world
                .built()
                .into_iter()
                .map(|(commit, _)| commit)
                .collect();
            assert_eq!(
                (at, state.hold()),
                (names("p"), None),
                "{name}: of two hands that crossed, the run left waiting wasn't at the \
                 newest head: {}",
                said(&state)
            );
        }
    }

    #[test]
    fn a_run_handed_takes_the_place_of_its_own_tests_run_alone() {
        // No hold stands, so each run that has its turn says the head
        // it was let go at, in the order of the turns, and one whose
        // place was taken says none.
        let (first, second) = (("vm-a", "k"), ("vm-b", "k"));
        for (name, hands, turns) in [
            (
                "forward-in-place-last",
                [second, first],
                ["vm-b's run at k", "vm-a's run at n"],
            ),
            (
                "forward-in-place-apart",
                [("vm-b", "n"), first],
                ["vm-b's run at n", "vm-a's run at n"],
            ),
            (
                "forward-in-place-first",
                [first, second],
                ["vm-a's run at n", "vm-b's run at k"],
            ),
        ] {
            let state = state(name);
            let world = Stand {
                head: "n".into(),
                merges: names("m k n"),
                ..Stand::default()
            };
            let settler = Settler::new(&world, &state);
            for (test, newest) in hands.into_iter().chain([("vm-a", "n")]) {
                settler.hand(Job::Forward {
                    head: "m".into(),
                    newest: newest.into(),
                    test: test.into(),
                });
            }
            std::thread::scope(|scope| {
                settler.start(scope);
                settler.close();
            });
            let said = said(&state);
            let let_go = |run: &str| said.find(&format!("{run} is let go unrun"));
            assert!(
                let_go(turns[0]).is_some()
                    && let_go(turns[0]) < let_go(turns[1])
                    && let_go("vm-a's run at k").is_none(),
                "{name}: a run handed took another test's place, none, or the back of the \
                 line: {said}"
            );
        }
    }

    #[test]
    fn a_run_handed_while_another_tests_pass_waits_on_the_write_takes_the_newer_head() {
        // How the net comes to it: one held test's pass has the one
        // lane and waits on its hold's write behind a settle, another
        // held test's run waits its turn, and a round hands that test
        // again at the head that fixed it.
        let state = state("forward-in-place-live");
        let hold = |test: &str| json!({ "test": test, "bad": "m", "since": "s", "failed_at": "m" });
        state.set_holds(vec![hold("vm-a"), hold("vm-b")]).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m k n"),
            ..Stand::default()
        }
        .exits("k", "vm-a", &[0])
        .exits("k", "vm-b", &[1, 1])
        .exits("n", "vm-b", &[0]);
        let settler = Settler::new(&world, &state);
        let run_of = |test: &str, newest: &str| Job::Forward {
            head: "m".into(),
            newest: newest.into(),
            test: test.into(),
        };
        let handed = AtomicBool::new(false);
        while_a_settle_writes_until(&settler, &|| handed.load(Ordering::SeqCst), || {
            settler.hand(run_of("vm-a", "k"));
            std::thread::scope(|scope| {
                settler.start(scope);
                // vm-a's pass keeps the lane until the write is let go,
                // which is once both of vm-b's runs are handed. Looked
                // for every few milliseconds, for ten seconds at most,
                // so a build that never runs it fails and doesn't hang.
                let until = Instant::now() + Duration::from_secs(10);
                while world.built().is_empty() && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(5));
                }
                let taken = !world.built().is_empty();
                settler.hand(run_of("vm-b", "k"));
                settler.hand(run_of("vm-b", "n"));
                settler.hand(run_of("vm-b", "k"));
                handed.store(true, Ordering::SeqCst);
                settler.close();
                assert!(
                    taken,
                    "vm-a's run never took the lane, so no run waited behind it"
                );
            });
        });
        let built = world.built();
        let of_b = built.iter().filter(|(_, check)| check == "vm-b");
        let at: Vec<&str> = of_b.map(|(commit, _)| commit.as_str()).collect();
        assert_eq!(
            (at, state.hold()),
            (vec!["n"], None),
            "a held test's run that waited behind another's pass ran at the older head, or \
             a hold stood after both passed: {}",
            said(&state)
        );
    }

    #[test]
    fn a_run_let_go_unrun_keeps_no_job_behind_a_settles_write() {
        // A run at the head its hold says the test last failed at is
        // let go with nothing to write. Its job waited on the hold's
        // write all the same, half an hour or more behind a settle,
        // and the run handed at the next head, a fix forward's, was
        // dropped behind it, with nothing to hand it again that round.
        let state = state("forward-unrun-frees-its-job");
        let hold = json!({
            "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m", "fails_at": "k",
        });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m k n"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[0]);
        let unrun_at_k = || said(&state).contains("as k is where it last failed");
        let (handed, at_n, hold) = handed_k_then_n(&state, &world, &unrun_at_k);
        assert_eq!(
            (handed, at_n, hold),
            (true, 1, None),
            "a fix forward at n wasn't run while a settle wrote, behind the job of a run \
             at k that was let go unrun, or didn't clear the hold once the write was free: {}",
            said(&state)
        );
    }

    #[test]
    fn each_run_that_ends_with_nothing_to_write_lets_its_job_go_as_a_settle_writes() {
        let hold = |fails_at: Option<&str>| {
            let mut hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
            if let Some(at) = fails_at {
                hold["fails_at"] = json!(at);
            }
            Some(hold)
        };
        // Its name, its hold, the head that builds vm-a as k does, the
        // commit git can't place, the head run, the head owed, and
        // some of what is said.
        let ends = [
            (
                "no-hold",
                None,
                "",
                "",
                "k",
                None,
                "as no hold on it stands now",
            ),
            (
                "past",
                hold(Some("n")),
                "",
                "",
                "k",
                None,
                "it failed at n since",
            ),
            (
                "unplaced",
                hold(Some("x")),
                "",
                "x",
                "k",
                None,
                "bad revision 'x'",
            ),
            (
                "owed-past",
                hold(None),
                "",
                "",
                "k",
                Some("n"),
                "at n is owed to its hold",
            ),
            (
                "as-it-failed",
                hold(Some("k")),
                "n",
                "",
                "n",
                None,
                "n builds it as k does",
            ),
            (
                "neither",
                hold(Some("k")),
                "",
                "",
                "n",
                None,
                "neither a pass nor a failure",
            ),
        ];
        for (name, hold, same, unplaced, newest, owed, line) in ends {
            let state = state(&format!("forward-unwritten-{name}"));
            if let Some(hold) = &hold {
                state.set_hold(hold).unwrap();
            }
            let world = Stand {
                head: "n".into(),
                merges: names("m k n"),
                same: names(same),
                unplaced: names(unplaced),
                ..Stand::default()
            }
            .exits("n", "vm-a", &[1, 0]);
            let settler = Settler::new(&world, &state);
            // The run is over before the settle's write is: a job
            // that waited on it would end only once it was let go.
            let (written, kept) = while_a_settle_writes(&settler, || {
                if let Some(head) = owed {
                    settler.owe("vm-a", head);
                }
                handed(&settler, "m", newest);
                let written = settler.write_unless_busy(|| ()).is_some();
                (written, settler.keeps("vm-a"))
            });
            assert!(
                !written && !kept && said(&state).contains(line),
                "{name}: a run with nothing to write kept its job to the hold's write, or \
                 ended otherwise: {}",
                said(&state)
            );
        }
    }

    /// Runs vm-a at k while a settle writes; hands its run at n once
    /// `after` holds and k's job is gone; and lets the settle's write
    /// go once n's job is gone, or n is built, whose pass waits on the
    /// write. Gives whether n was handed, how often it was built, and
    /// the hold once a write has landed what is owed.
    fn handed_k_then_n(
        state: &State,
        world: &Stand,
        after: &(dyn Fn() -> bool + Sync),
    ) -> (bool, usize, Option<Value>) {
        let settler = Settler::new(world, state);
        let run_at = |newest: &str| Job::Forward {
            head: "m".into(),
            newest: newest.into(),
            test: "vm-a".into(),
        };
        let at_n = || {
            let built = world.built();
            built.iter().filter(|(commit, _)| commit == "n").count()
        };
        let (ended, end) = std::sync::mpsc::channel();
        let handed = AtomicBool::new(false);
        let next = || {
            if handed.load(Ordering::SeqCst) {
                let done = !settler.keeps("vm-a") || at_n() > 0;
                if done {
                    let _ = ended.send(());
                }
                return done;
            }
            // Handed while k's job is held, n's would be dropped.
            if after() && !settler.keeps("vm-a") {
                settler.hand(run_at("n"));
                handed.store(true, Ordering::SeqCst);
            }
            false
        };
        while_a_settle_writes_until(&settler, &next, || {
            settler.hand(run_at("k"));
            std::thread::scope(|scope| {
                settler.start(scope);
                // Closed whatever was heard, so a case that never
                // hands n fails by what it asserts and doesn't hang.
                let _ = end.recv_timeout(Duration::from_secs(10));
                settler.close();
            });
        });
        settler.write(|| ());
        (handed.load(Ordering::SeqCst), at_n(), state.hold())
    }

    /// A hold on vm-a whose test first failed at `m`, a main of `m k n`
    /// where it fails at `n` and passes at `k`, and a round at `n` that
    /// found the hold's write taken, so left that failure unwritten.
    fn left_unwritten(name: &str) -> (Scratch, Stand) {
        let state = state(name);
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m k n"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[1, 1])
        .exits("k", "vm-a", &[0]);
        let settler = Settler::new(&world, &state);
        let moved = changed("vm-a");
        let holds = while_a_settle_writes(&settler, || {
            clear_what_mended(&world, &state, &settler, &moved, "n")
        });
        assert_eq!(holds, Ok(vec![hold]), "the round wrote, or waited to");
        assert_eq!(owed(&state), [("vm-a".to_owned(), "n".to_owned())]);
        (state, world)
    }

    /// Each failure the net's state keeps as owed to a hold: its test
    /// and the head it failed at.
    fn owed(state: &State) -> Vec<(String, String)> {
        let kept = fs::read_to_string(state.root.join("unwritten.json")).unwrap_or_default();
        serde_json::from_str::<Vec<Value>>(&kept)
            .unwrap_or_default()
            .iter()
            .map(|owed| {
                let said = |key: &str| owed[key].as_str().unwrap_or_default().to_owned();
                (said("test"), said("head"))
            })
            .collect()
    }

    #[test]
    fn a_pass_from_before_a_failure_left_unwritten_leaves_the_hold() {
        // Where a test last failed guards every clear of its hold. Left
        // where it was by a round that found the write taken, it let a
        // run handed earlier, and taken up late at a head between the
        // two, clear the hold with its pass.
        let (state, world) = left_unwritten("owed-then-passes");
        let settler = Settler::new(&world, &state);
        settler.hand(Job::Forward {
            head: "m".into(),
            newest: "k".into(),
            test: "vm-a".into(),
        });
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("n")),
            "a pass at a head from before a failure a round left unwritten cleared the \
             hold, or the failure was never written to it"
        );
        // What is owed is written before the run reads its hold, so a
        // whole VM run whose pass would be refused isn't spent.
        assert!(
            !world.built().contains(&("k".to_owned(), "vm-a".to_owned())),
            "a run taken up late ran at a head from before a failure owed to its hold"
        );
    }

    #[test]
    fn a_lifting_that_follows_a_failure_left_unwritten_reads_it_first() {
        // A round's own lifting takes the write as a late run's does.
        let (state, world) = left_unwritten("owed-then-lifted");
        let settler = Settler::new(&world, &state);
        settler
            .write(|| clear_hold_of(&world, &state, "vm-a", "k", "passes at k"))
            .unwrap();
        assert_eq!(
            (held(&state), owed(&state)),
            (names("vm-a"), Vec::new()),
            "a lifting at a head from before a failure owed to the hold lifted it, or left \
             the failure owed"
        );
    }

    #[test]
    fn a_failure_owed_already_is_owed_once() {
        // A look asks at the same head again while a settle keeps the
        // write, and finds the same failure each time.
        let (state, world) = left_unwritten("owed-twice");
        Settler::new(&world, &state).owe("vm-a", "n");
        assert_eq!(
            owed(&state),
            [("vm-a".to_owned(), "n".to_owned())],
            "a failure owed already was owed a second time"
        );
    }

    #[test]
    fn a_failure_owed_stays_owed_while_git_cant_place_it() {
        // Git failing to place a head against the mark says nothing of
        // whether the failure belongs to the hold. Written off as though
        // it had been written, it left the mark where it was for good.
        let (state, world) = left_unwritten("owed-unplaced");
        let lost = Stand {
            unplaced: names("m"),
            ..world
        };
        Settler::new(&lost, &state).write(|| ());
        assert_eq!(
            owed(&state),
            [("vm-a".to_owned(), "n".to_owned())],
            "a failure git couldn't place against its hold's mark was written off"
        );
        let found = Stand {
            unplaced: Vec::new(),
            ..lost
        };
        Settler::new(&found, &state).write(|| ());
        assert_eq!(
            (
                state.hold().map(|hold| hold["fails_at"].clone()),
                owed(&state)
            ),
            (Some(json!("n")), Vec::new()),
            "a failure kept while git couldn't place it wasn't written once git could"
        );
    }

    #[test]
    fn a_failure_owed_a_day_that_git_cant_place_is_given_up_and_said() {
        // A head that never reaches main's line, as one of a branch
        // since rewritten, is placed by no later ask.
        let state = state("owed-a-day");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let aged = json!([{ "test": "vm-a", "head": "n", "at": 1 }]);
        fs::write(state.root.join("unwritten.json"), aged.to_string()).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m n"),
            unplaced: names("m"),
            ..Stand::default()
        };
        Settler::new(&world, &state).write(|| ());
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert_eq!(
            (state.hold(), owed(&state)),
            (Some(hold), Vec::new()),
            "a failure a day old that git can't place wasn't given up, or was written"
        );
        assert!(
            log.contains("that vm-a failed again at n is given up as owed to its hold"),
            "a failure given up as owed said nothing of it: {log}"
        );
    }

    #[test]
    fn a_look_owes_a_failure_git_cant_place_though_the_write_was_free() {
        // Whether such a failure stayed owed turned on whether a settle
        // happened to hold the write when it was heard: heard with the
        // write free, it was said and written off. A round hears one
        // only where git's answer fails between its two asks, since it
        // leaves be a hold whose mark git can't place.
        let state = state("quick-unplaced");
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        state
            .set_hold(&json!({
                "test": "check-c", "bad": "m", "since": "h", "failed_at": "q", "fails_at": "gone",
            }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c"),
            unplaced: names("gone"),
            ..Stand::default()
        }
        .exits("r", "check-c", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let looked = quick_beside(&world, &state, &settler);
        assert_eq!(
            (looked.is_ok(), owed(&state)),
            (true, vec![("check-c".to_owned(), "r".to_owned())]),
            "a look that heard a failure git couldn't place, the write free, wrote it off"
        );
        // Each write of the hold offers it again, and says nothing more.
        settler.write(|| ());
        settler.write(|| ());
        assert_eq!(
            said(&state)
                .matches("that check-c failed again at r stays owed to its hold")
                .count(),
            1,
            "a failure kept as owed while git can't place it wasn't said once: {}",
            said(&state)
        );
        let found = Stand {
            unplaced: Vec::new(),
            merges: names("m q gone r"),
            ..world
        };
        Settler::new(&found, &state).write(|| ());
        assert_eq!(
            (
                state.hold().map(|hold| hold["fails_at"].clone()),
                owed(&state)
            ),
            (Some(json!("r")), Vec::new()),
            "a failure kept while git couldn't place it wasn't written once git could"
        );
    }

    #[test]
    fn a_run_taken_up_while_a_settle_writes_isnt_spent_before_a_failure_owed() {
        // A settle's write pays what is owed as it begins, so a failure
        // is owed while it writes, and can't be paid before a run taken
        // up then reads its hold. The net keeps it in memory, yet a run
        // at a head from before it was spent all the same, its pass
        // refused.
        let state = state("owed-busy-late");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m k n"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[1, 1])
        .exits("k", "vm-a", &[0]);
        let settler = Settler::new(&world, &state);
        let moved = changed("vm-a");
        let let_go = || said(&state).contains("vm-a's run at k is let go unrun");
        while_a_settle_writes_until(&settler, &let_go, || {
            clear_what_mended(&world, &state, &settler, &moved, "n").unwrap();
            settler.hand(Job::Forward {
                head: "m".into(),
                newest: "k".into(),
                test: "vm-a".into(),
            });
            std::thread::scope(|scope| {
                settler.start(scope);
                settler.close();
            });
        });
        assert!(
            !world.built().contains(&("k".to_owned(), "vm-a".to_owned())),
            "a run taken up while a settle wrote ran at a head from before a failure owed"
        );
        assert!(
            said(&state)
                .contains("vm-a's run at k is let go unrun, as a failure at n is owed to its hold"),
            "a run let go for what is owed its hold said nothing: {}",
            said(&state)
        );
        // The run let go waits on no write, so the hold's next write
        // is what lands the failure owed.
        settler.write(|| ());
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("n")),
            "the failure owed wasn't written once the settle let the write go"
        );
    }

    #[test]
    fn a_failure_owed_whose_write_fails_stays_owed() {
        let (state, world) = left_unwritten("owed-unwritable");
        let settler = Settler::new(&world, &state);
        let Some(shut) = unwritable(&state) else {
            return;
        };
        settler.write(|| ());
        drop(shut);
        assert!(
            said(&state).contains("that vm-a failed again at n stays unwritten to its hold"),
            "a failure owed whose write failed said nothing: {}",
            said(&state)
        );
        settler.write(|| ());
        assert_eq!(
            (
                state.hold().map(|hold| hold["fails_at"].clone()),
                owed(&state)
            ),
            (Some(json!("n")), Vec::new()),
            "a failure owed whose write failed wasn't written by the next write"
        );
    }

    #[test]
    fn what_is_owed_is_kept_with_when_it_was_first_owed() {
        // The day a failure git can't place stays owed is counted from
        // here, across each build of the net.
        let (state, _world) = left_unwritten("owed-at");
        let kept = fs::read_to_string(state.root.join("unwritten.json")).unwrap_or_default();
        let kept: Value = serde_json::from_str(&kept).unwrap_or_default();
        let at = kept[0]["at"].as_u64();
        assert!(
            at.is_some_and(|at| at > 0 && at <= crate::state::now()),
            "a failure owed wasn't kept with when it was first owed: {kept}"
        );
        assert_eq!(
            state.unwritten().first().map(|owed| owed.at),
            at,
            "when a failure was first owed wasn't read back as kept"
        );
    }

    #[test]
    fn a_failure_owed_another_tests_hold_lets_no_run_go() {
        let state = state("owed-other");
        two_held(&state);
        let world = Stand {
            head: "n".into(),
            merges: names("k n"),
            ..Stand::default()
        }
        .exits("n", "vm-b", &[1, 1])
        .exits("k", "vm-a", &[0]);
        let settler = Settler::new(&world, &state);
        let moved = changed("vm-b");
        let ran = || world.built().contains(&("k".to_owned(), "vm-a".to_owned()));
        while_a_settle_writes_until(&settler, &ran, || {
            clear_what_mended(&world, &state, &settler, &moved, "n").unwrap();
            settler.hand(Job::Forward {
                head: "s".into(),
                newest: "k".into(),
                test: "vm-a".into(),
            });
            std::thread::scope(|scope| {
                settler.start(scope);
                settler.close();
            });
        });
        assert_eq!(
            (ran(), owed(&state)),
            (true, Vec::new()),
            "a failure owed to vm-b's hold let vm-a's run go unrun, or stayed owed past \
             the settle's write"
        );
    }

    /// A hold on vm-a whose test first failed at `m`, on a main of `m`
    /// then `k`, where it passes at `k`, and a failure at `n`, a commit
    /// git can't place, owed to the hold.
    fn owed_unplaced(name: &str) -> (Scratch, Stand) {
        let state = state(name);
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "k".into(),
            merges: names("m k"),
            ..Stand::default()
        }
        .exits("k", "vm-a", &[0]);
        Settler::new(&world, &state).owe("vm-a", "n");
        (state, world)
    }

    #[test]
    fn a_pass_git_cant_place_against_a_failure_owed_leaves_the_hold() {
        // A failure owed to a hold let a late run go, and no clear of
        // the hold asked of it: a round taken up again at an older head
        // cleared the hold with its pass while the failure waited on git.
        let (state, world) = owed_unplaced("owed-guards-clear");
        let settler = Settler::new(&world, &state);
        let holds = clear_what_mended(&world, &state, &settler, &changed("vm-a"), "k");
        assert_eq!(
            holds.map(|holds| holds.len()),
            Ok(1),
            "a pass at a head git can't place against a failure owed cleared the hold: {}",
            said(&state)
        );
        assert!(
            said(&state).contains(
                "the hold on vm-a stands at k, as a failure at n is owed to its hold, and git \
                 doesn't say whether that comes before it: bad revision"
            ),
            "a hold left for a failure owed to it said nothing: {}",
            said(&state)
        );
    }

    #[test]
    fn a_round_leaves_a_hold_a_failure_owed_guards_at_each_of_its_clears() {
        // A round runs a held test first, and again with the rest, and
        // clears its hold at either pass.
        let (state, world) = owed_unplaced("owed-guards-round");
        let world = Stand {
            changed: changed("vm-a"),
            ..world
        };
        round(&world, &state, "s").unwrap();
        assert!(
            state.hold().is_some(),
            "a round's pass cleared a hold a failure owed, unplaced, guards: {}",
            said(&state)
        );
        assert_eq!(
            said(&state)
                .matches("the hold on vm-a stands at k, as a failure at n is owed")
                .count(),
            2,
            "a round didn't leave the hold at each of its two clears: {}",
            said(&state)
        );
    }

    #[test]
    fn a_look_leaves_a_hold_a_failure_owed_guards() {
        let state = state("quick-owed-guards");
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        let hold = json!({ "test": "check-c", "bad": "m", "since": "h", "failed_at": "q" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c"),
            ..Stand::default()
        }
        .exits("r", "check-c", &[0]);
        let settler = Settler::new(&world, &state);
        settler.owe("check-c", "n");
        let looked = quick_beside(&world, &state, &settler);
        assert_eq!(
            (looked.is_ok(), state.hold()),
            (true, Some(hold)),
            "a look's pass cleared a hold a failure owed, unplaced, guards: {}",
            said(&state)
        );
    }

    #[test]
    fn a_run_let_go_where_git_cant_place_what_is_owed_says_so() {
        // The line read as a failure placed after the run's head, and
        // git's word for why it couldn't say was dropped.
        let (state, world) = owed_unplaced("owed-unplaced-run");
        let settler = Settler::new(&world, &state);
        settler.hand(Job::Forward {
            head: "s".into(),
            newest: "k".into(),
            test: "vm-a".into(),
        });
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        assert!(
            !world.built().contains(&("k".to_owned(), "vm-a".to_owned())),
            "a run git couldn't place against a failure owed ran all the same"
        );
        assert!(
            said(&state).contains(
                "vm-a's run at k is let go unrun, as a failure at n is owed to its hold, and \
                 git doesn't say whether that comes before it: bad revision"
            ),
            "a run let go where git couldn't say read as one placed: {}",
            said(&state)
        );
    }

    #[test]
    fn a_failure_owed_from_a_time_to_come_is_owed_from_now() {
        // The day a failure stays owed is counted from a time read from
        // a file: one in the future never came of age, and let every
        // late run of its test go for as long.
        let state = state("owed-future");
        let kept = json!([{ "test": "vm-a", "head": "n", "at": u64::MAX }]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        let at = state.unwritten().first().map(|owed| owed.at);
        assert!(
            at.is_some_and(|at| at <= crate::state::now()),
            "a failure owed from a time to come wasn't owed from now: {at:?}"
        );
    }

    #[test]
    fn entries_that_dont_read_are_named_and_said_by_one_read_alone() {
        // The count alone left nothing to mend the file by, and where
        // nothing else was owed the entries stayed, said at every build.
        let state = state("owed-entry-named");
        let kept = json!([{ "test": "vm-a", "head": "n", "at": 5 }, { "test": "vm-b" }, 7]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        assert_eq!(
            state.unwritten(),
            state.unwritten(),
            "what reads read otherwise the second time"
        );
        let log = said(&state);
        assert_eq!(
            log.matches("entries of what was owed the holds don't read")
                .count(),
            1,
            "entries that don't read were said at every read: {log}"
        );
        assert!(
            log.contains("{\"test\":\"vm-b\"}; 7"),
            "entries that don't read weren't named: {log}"
        );
        assert_eq!(
            owed(&state),
            [("vm-a".to_owned(), "n".to_owned())],
            "entries that don't read stayed in the file"
        );
    }

    /// The state's folder shut to new files until dropped, so a hold's
    /// write, made whole beside it and moved over it, fails.
    struct Shut(std::path::PathBuf, fs::Permissions);

    impl Drop for Shut {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, self.1.clone());
        }
    }

    /// Shut `state`'s folder, or none where the mode stops nothing, as
    /// for root, and a case has nothing to ask.
    fn unwritable(state: &State) -> Option<Shut> {
        use std::os::unix::fs::PermissionsExt;
        let open = fs::metadata(&state.root).unwrap().permissions();
        fs::set_permissions(&state.root, fs::Permissions::from_mode(0o555)).unwrap();
        let shut = Shut(state.root.clone(), open);
        let probe = state.root.join("probe");
        if fs::write(&probe, "").is_ok() {
            let _ = fs::remove_file(&probe);
            return None;
        }
        Some(shut)
    }

    #[test]
    fn a_failure_whose_write_fails_with_the_write_free_is_owed() {
        // Heard while a settle wrote, the same failure stayed owed
        // through a write of it that failed. Heard with the write free,
        // its failed write ended the round and nothing kept it.
        let state = state("owed-unwritable-free");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m n"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let Some(shut) = unwritable(&state) else {
            return;
        };
        // As a round hears it, which ends on the write's failure.
        let wrote = failed_while_held(&state, &settler, "vm-a", "n");
        drop(shut);
        assert!(
            wrote.is_err(),
            "the hold's write didn't fail in a folder shut to it, or the round wasn't told"
        );
        settler.write(|| ());
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("n")),
            "a failure whose write failed, the write free, wasn't written by the next"
        );
    }

    #[test]
    fn a_failure_no_write_took_in_a_day_is_given_up_with_a_line() {
        let state = state("owed-unwritable-aged");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let kept = json!([{ "test": "vm-a", "head": "n", "at": 5 }]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m n"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        let Some(shut) = unwritable(&state) else {
            return;
        };
        settler.write(|| ());
        drop(shut);
        assert!(
            said(&state).contains(
                "that vm-a failed again at n is given up as owed to its hold, since its \
                 write still fails a day after it was first owed"
            ),
            "a failure no write took in a day stayed owed, or left unsaid: {}",
            said(&state)
        );
        assert!(
            said(&state).contains("vm-a runs at main's newest head, n,"),
            "a hold whose owed failure no write took wasn't asked of again: {}",
            said(&state)
        );
        settler.write(|| ());
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(Value::Null),
            "a failure given up was written all the same"
        );
    }

    #[test]
    fn a_run_from_after_a_failure_owed_is_run() {
        // What is owed lets a run go only at a head from before it.
        let state = state("owed-before-run");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("m k n"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[0]);
        let settler = Settler::new(&world, &state);
        let ran = || world.built().contains(&("n".to_owned(), "vm-a".to_owned()));
        while_a_settle_writes_until(&settler, &ran, || {
            settler.owe("vm-a", "k");
            settler.hand(Job::Forward {
                head: "s".into(),
                newest: "n".into(),
                test: "vm-a".into(),
            });
            std::thread::scope(|scope| {
                settler.start(scope);
                settler.close();
            });
        });
        assert_eq!(
            (ran(), state.hold()),
            (true, None),
            "a run from after a failure owed was let go, or its pass cleared nothing: {}",
            said(&state)
        );
    }

    #[test]
    fn a_build_after_says_once_what_stays_owed_while_git_cant_place_it() {
        let (state, world) = owed_unplaced("owed-unplaced-after");
        let settler = Settler::new(&world, &state);
        settler.write(|| ());
        settler.write(|| ());
        assert_eq!(
            said(&state)
                .matches("that vm-a failed again at n stays owed to its hold")
                .count(),
            1,
            "a build that found a failure owed, unplaced still, didn't say so once: {}",
            said(&state)
        );
    }

    #[test]
    fn a_failure_written_leaves_the_list_though_another_stays_owed() {
        let (state, world) = owed_unplaced("owed-one-leaves");
        let settler = Settler::new(&world, &state);
        settler.owe("vm-a", "k");
        settler.write(|| ());
        assert_eq!(
            owed(&state),
            vec![("vm-a".to_owned(), "n".to_owned())],
            "a failure written stayed on the list beside one git can't place, or took it off: {}",
            said(&state)
        );
    }

    #[test]
    fn a_hold_a_failure_owed_stood_before_is_asked_of_again_once_it_leaves() {
        // A clear held back for a failure owed was answered as done, and
        // nothing asked again once the failure left the list: the hold
        // stood, on a test passing at main's head, until its derivation
        // next moved.
        let (state, world) = owed_unplaced("owed-leaves-asks");
        // First owed long ago, so this build gives it up.
        let kept = json!([{ "test": "vm-a", "head": "n", "at": 5 }]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        let settler = Settler::new(&world, &state);
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.write(|| ());
            settler.close();
        });
        assert!(
            state.hold().is_none(),
            "a hold whose owed failure left the list wasn't asked of again at main's head, \
             where its test passes: {}",
            said(&state)
        );
        assert!(
            said(&state).contains(
                "vm-a runs at main's newest head, k, as what was owed to its hold and held \
                 back its clear is given up"
            ),
            "the run that asked again of the hold went unsaid: {}",
            said(&state)
        );
    }

    /// What the net says as it asks again of a hold.
    const ASKED_AGAIN: &str = "runs at main's newest head";

    #[test]
    fn a_failure_written_to_its_hold_asks_for_no_run() {
        // Written, it says where the test fails since, and a pass at
        // main's head would be a pass from before it.
        let (state, world) = left_unwritten("owed-written-asks-none");
        let settler = Settler::new(&world, &state);
        settler.write(|| ());
        assert_eq!(owed(&state), [], "the failure owed wasn't written");
        assert!(
            !said(&state).contains(ASKED_AGAIN),
            "a failure written to its hold asked for a run as one given up does: {}",
            said(&state)
        );
    }

    #[test]
    fn a_hold_another_failure_owed_still_guards_is_asked_of_by_no_run() {
        // The run would be let go by the one that stays owed.
        let (state, world) = owed_unplaced("owed-leaves-another-stays");
        let kept = json!([
            { "test": "vm-a", "head": "n", "at": 5 },
            { "test": "vm-a", "head": "p", "at": now() },
        ]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        let settler = Settler::new(&world, &state);
        settler.write(|| ());
        assert_eq!(
            owed(&state),
            [("vm-a".to_owned(), "p".to_owned())],
            "the older failure stayed owed, or the newer left"
        );
        assert!(
            !said(&state).contains(ASKED_AGAIN),
            "a hold a failure owed still guards was asked of by a run: {}",
            said(&state)
        );
        assert!(
            said(&state).contains(&format!("{UNASKED}a failure at p is owed to its hold")),
            "a hold left unasked for another failure owed was left so in silence: {}",
            said(&state)
        );
        // A round that sees main move hands a run this failure lets go
        // too, so the line sending its reader to wait for one misled.
        let line = said(&state);
        let line = line.lines().find(|line| line.contains(UNASKED));
        // Written, the failure says where the test fails since, and no
        // run is asked for it.
        assert!(
            line.is_some_and(|line| {
                line.ends_with(
                    "; it is asked of again once that failure is given up, and needs no ask \
                     once it is written",
                )
            }),
            "a hold another failure owed guards was said to wait on a round's run, which \
             that failure lets go as well: {line:?}"
        );
    }

    /// Hands vm-a's run at `newest` twice to one settler, each to its
    /// end, as a round taken up again at its older head does: what a
    /// round tried is forgotten with the round.
    fn handed_twice(world: &Stand, state: &State, head: &str, newest: &str) {
        let settler = Settler::new(world, state);
        for _ in 0..2 {
            handed(&settler, head, newest);
        }
    }

    /// Hands vm-a's run at `newest` to `settler`, and runs it to its end.
    fn handed(settler: &Settler, head: &str, newest: &str) {
        settler.hand(Job::Forward {
            head: head.into(),
            newest: newest.into(),
            test: "vm-a".into(),
        });
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
    }

    #[test]
    fn a_run_let_go_unrun_twice_at_one_head_says_so_once() {
        // A hold that stands is handed a run each time a round sees
        // main's head differ from its own, and most heads build a test
        // as the one before did: said each time, the line filled the
        // log with one fact. The head named is where the test last
        // failed, which isn't the head the job was handed with.
        let (state, world) = builds_as_it_failed("forward-same-drv-twice");
        handed_twice(&world, &state, "h", "k");
        let log = said(&state);
        assert_eq!(
            (
                log.matches("vm-a's run at k is let go unrun").count(),
                log.matches("as k builds it as f does, where it last failed")
                    .count(),
                world.built(),
            ),
            (1, 1, Vec::new()),
            "a run let go twice at one head was said other than once, named another head \
             than where the test last failed, or ran: {log}"
        );
    }

    /// A hold on vm-a that last failed at `f`, and a main at `k` that
    /// builds it as `f` does, so its run there is let go unrun.
    fn builds_as_it_failed(name: &str) -> (Scratch, Stand) {
        let state = state(name);
        let hold = json!({
            "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m", "fails_at": "f",
        });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "k".into(),
            merges: names("m f h k"),
            newest_builds_as: Some("f".into()),
            ..Stand::default()
        };
        (state, world)
    }

    const UNRUN_AT_K: &str = "vm-a's run at k is let go unrun, as k builds it as f does";

    #[test]
    fn a_run_taken_up_again_says_how_it_ends_though_it_said_so_before() {
        // "taking up vm-a again" says a run begins. Followed by nothing,
        // where the line was the last said, it sent its reader to look
        // for a run, as the line this memory was made for once did.
        let (state, world) = builds_as_it_failed("forward-taken-up");
        let settler = Settler::new(&world, &state);
        handed(&settler, "h", "k");
        let kept = json!({ "kind": "forward", "head": "h", "newest": "k", "test": "vm-a" });
        state.keep_settling("vm-a", &kept).unwrap();
        settler.take_up();
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        let log = said(&state);
        assert_eq!(
            (
                log.matches("taking up vm-a again").count(),
                log.matches(UNRUN_AT_K).count()
            ),
            (1, 2),
            "a run said to be taken up again ended with no word: {log}"
        );
    }

    #[test]
    fn a_run_asked_again_says_how_it_ends_though_it_said_so_before() {
        // A failure first owed long ago is given up by a write, which
        // says the test runs at main's head: the head a round's run
        // was let go at before the failure was heard.
        let (state, world) = builds_as_it_failed("forward-asked-again");
        let settler = Settler::new(&world, &state);
        handed(&settler, "h", "k");
        settler.owe_since("vm-a", "n", 5);
        // The write hands the run before a worker starts: one started
        // on a settler closed before, with no job yet, leaves at once.
        settler.write(|| ());
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        let log = said(&state);
        assert_eq!(
            (
                log.matches(ASKED_AGAIN).count(),
                log.matches(UNRUN_AT_K).count()
            ),
            (1, 2),
            "a run said to be asked again ended with no word: {log}"
        );
    }

    #[test]
    fn a_hold_left_unasked_for_a_job_in_hand_has_that_jobs_end_said() {
        // The job in hand is the one whose own write gives the failure
        // up: the line that points at it was followed by no word where
        // its end was what was last said of the test.
        let (state, world) = builds_as_it_failed("forward-in-hand");
        let settler = Settler::new(&world, &state);
        handed(&settler, "m", "m");
        settler.owe_since("vm-a", "n", 5);
        handed(&settler, "m", "m");
        let log = said(&state);
        assert_eq!(
            (
                log.matches("a job for the test is in hand already").count(),
                log.matches("vm-a's run at m is let go unrun, as its hold says it failed at f")
                    .count()
            ),
            (1, 2),
            "a hold left unasked for a job in hand didn't have that job's end said: {log}"
        );
    }

    #[test]
    fn a_run_taken_up_again_whose_hold_is_gone_says_so() {
        // A round clears a hold and leaves the job kept for its run,
        // which a restart then takes up again.
        let state = state("forward-hold-gone");
        let world = Stand {
            head: "k".into(),
            merges: names("m k"),
            ..Stand::default()
        };
        let kept = json!({ "kind": "forward", "head": "m", "newest": "k", "test": "vm-a" });
        state.keep_settling("vm-a", &kept).unwrap();
        let settler = Settler::new(&world, &state);
        settler.take_up();
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        let log = said(&state);
        assert!(
            log.contains("taking up vm-a again\n")
                && log.contains("vm-a's run at k is let go unrun, as no hold on it stands now"),
            "a run taken up again with its hold gone ended with no word: {log}"
        );
    }

    #[test]
    fn a_pass_that_clears_nothing_says_so() {
        // While a run goes a round can write that its test failed at a
        // later head, or clear the hold: the pass then cleared nothing,
        // and the run said to begin ended with no word.
        let hold = json!({
            "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m", "fails_at": "j",
        });
        let ends = [
            (
                "moved",
                hold.to_string(),
                "its hold says it failed at j since",
            ),
            ("gone", "null".to_owned(), "no hold on it stands now"),
        ];
        for (name, written, why) in ends {
            let state = state(&format!("forward-pass-{name}"));
            let before = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
            state.set_hold(&before).unwrap();
            let file = state.root.join("hold.json");
            let world = Stand {
                head: "j".into(),
                merges: names("m k j"),
                as_it_builds: Some(Box::new(move || fs::write(&file, &written).unwrap())),
                ..Stand::default()
            }
            .exits("k", "vm-a", &[0]);
            handed(&Settler::new(&world, &state), "m", "k");
            let log = said(&state);
            assert!(
                log.contains(&format!("vm-a passed at k, which clears nothing, as {why}"))
                    && !log.contains("cleared"),
                "a pass that cleared nothing, its hold {name}, went unsaid: {log}"
            );
        }
    }

    #[test]
    fn a_line_is_remembered_and_forgotten_for_its_own_test_alone() {
        // Several holds stand at once, and each is handed its run by
        // every round whose head isn't main's.
        let (state, world) = builds_as_it_failed("forward-two-held");
        let other = json!({
            "test": "vm-b", "bad": "m", "since": "s", "failed_at": "m", "fails_at": "f",
        });
        let both = state.hold().into_iter().chain([other]).collect();
        state.set_holds(both).unwrap();
        let settler = Settler::new(&world, &state);
        let hand = |test: &str| {
            settler.hand(Job::Forward {
                head: "h".into(),
                newest: "k".into(),
                test: test.into(),
            });
            std::thread::scope(|scope| {
                settler.start(scope);
                settler.close();
            });
        };
        for test in ["vm-a", "vm-b", "vm-a", "vm-b"] {
            hand(test);
        }
        let kept = json!({ "kind": "forward", "head": "h", "newest": "k", "test": "vm-a" });
        state.keep_settling("vm-a", &kept).unwrap();
        settler.take_up();
        hand("vm-b");
        let log = said(&state);
        assert_eq!(
            (
                log.matches(UNRUN_AT_K).count(),
                log.matches("vm-b's run at k is let go unrun").count()
            ),
            (2, 1),
            "one test's line was said or forgotten for another's: {log}"
        );
    }

    #[test]
    fn a_run_let_go_before_its_mark_or_unplaced_twice_says_so_once() {
        // Each is the steady state of a hold that stands, as the others
        // are: a run taken up at a head from before the hold's mark,
        // and one at a head git can't place against it.
        let (state, world) = builds_as_it_failed("forward-before-twice");
        let settler = Settler::new(&world, &state);
        for _ in 0..2 {
            handed(&settler, "m", "m");
        }
        let log = said(&state);
        assert_eq!(
            log.matches("vm-a's run at m is let go unrun, as its hold says it failed at f since")
                .count(),
            1,
            "a run let go twice at one head before its hold's mark was said twice: {log}"
        );

        let (state, world) = builds_as_it_failed("forward-unplaced-twice");
        let world = Stand {
            unplaced: names("f"),
            ..world
        };
        let settler = Settler::new(&world, &state);
        for _ in 0..2 {
            handed(&settler, "h", "k");
        }
        let log = said(&state);
        assert_eq!(
            log.matches("the hold on vm-a stands at k, since git doesn't say")
                .count(),
            1,
            "a run let go twice at one head git can't place was said twice: {log}"
        );
    }

    #[test]
    fn a_run_let_go_for_a_failure_owed_twice_at_one_head_says_so_once() {
        // A failure stays owed for up to a day, and every round whose
        // head isn't main's hands the run again meanwhile.
        let (state, world) = builds_as_it_failed("forward-owed-twice");
        let world = Stand {
            unplaced: names("n"),
            ..world
        };
        let settler = Settler::new(&world, &state);
        settler.owe("vm-a", "n");
        for _ in 0..2 {
            handed(&settler, "h", "k");
        }
        let log = said(&state);
        assert_eq!(
            log.matches("vm-a's run at k is let go unrun, as a failure at n is owed")
                .count(),
            1,
            "a run let go twice at one head for a failure owed was said twice: {log}"
        );
    }

    #[test]
    fn a_line_said_of_a_hold_is_said_again_of_the_hold_made_after() {
        // The memory is of a hold's run: a hold cleared and made again
        // on the same test is another break, whose first run let go in
        // silence would read as never handed.
        let (state, world) = builds_as_it_failed("forward-hold-remade");
        let settler = Settler::new(&world, &state);
        handed(&settler, "h", "k");
        let anew = json!({
            "test": "vm-a", "bad": "f", "since": "m", "failed_at": "f", "fails_at": "f",
        });
        state.set_hold(&anew).unwrap();
        for _ in 0..2 {
            handed(&settler, "h", "k");
        }
        let log = said(&state);
        assert_eq!(
            log.matches(UNRUN_AT_K).count(),
            2,
            "a line said of one hold wasn't said once more of the hold made after: {log}"
        );
    }

    #[test]
    fn a_run_let_go_unrun_at_a_later_head_is_said_for_that_head_too() {
        // What is remembered is the line, not that the test had one: a
        // head main moves to next is another fact.
        let state = state("forward-same-drv-then-later");
        let hold = json!({
            "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m", "fails_at": "f",
        });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "j".into(),
            merges: names("m f h k j"),
            same: names("h k j"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        for newest in ["k", "k", "j", "j"] {
            handed(&settler, "h", newest);
        }
        let log = said(&state);
        assert_eq!(
            (
                log.matches("vm-a's run at k is let go unrun, as k builds it as f does")
                    .count(),
                log.matches("vm-a's run at j is let go unrun, as j builds it as f does")
                    .count(),
                world.built(),
            ),
            (1, 1, Vec::new()),
            "a run let go at one head and then at a later one wasn't said once for each: {log}"
        );
    }

    #[test]
    fn a_run_handed_at_the_head_its_test_last_failed_at_is_let_go_as_that() {
        // The quick look makes a hold at main's newest head, and a round
        // under way at an older one then hands a run at that very head.
        let state = state("forward-where-it-failed");
        let hold = json!({ "test": "vm-a", "bad": "k", "since": "s", "failed_at": "k" });
        state.set_hold(&hold).unwrap();
        // Nix isn't asked what the one head builds against itself,
        // which costs an evaluation at each handing.
        let world = Stand {
            head: "k".into(),
            merges: names("m k"),
            ..Stand::default()
        };
        handed_twice(&world, &state, "m", "k");
        let log = said(&state);
        assert_eq!(
            (
                log.matches("vm-a's run at k is let go unrun, as k is where it last failed")
                    .count(),
                log.matches("vm-a").count(),
                world.built(),
                world.derived.into_inner().unwrap(),
            ),
            (1, 1, Vec::new(), Vec::new()),
            "a run at the head its test last failed at wasn't let go as that, once, or \
             nix was asked of it: {log}"
        );
    }

    #[test]
    fn a_run_that_settles_nothing_twice_at_one_head_says_so_once() {
        // A run that stalled twice, or failed and then passed, is read
        // back from the record when its head is handed again, with
        // nothing run: said again, it read as a second run stopped.
        // One no builder took is sent again each time, and its sends
        // say so themselves; that it changed nothing is said the once.
        let ends: [(&str, &[i32], &str, usize); 3] = [
            (
                "stalled",
                &[STALL, STALL],
                "it was stopped twice before it ended",
                2,
            ),
            ("flaky", &[1, 0], "it failed there and then passed", 2),
            (
                "unsent",
                &[UNSENT],
                "no builder took it",
                2 * SENDS as usize,
            ),
        ];
        for (name, exits, how, runs) in ends {
            let state = state(&format!("forward-{name}-twice"));
            let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
            state.set_hold(&hold).unwrap();
            let world = Stand {
                head: "k".into(),
                merges: names("m k"),
                ..Stand::default()
            }
            .exits("k", "vm-a", exits);
            handed_twice(&world, &state, "m", "k");
            let log = said(&state);
            assert_eq!(
                (
                    log.matches("came to neither a pass nor a failure").count(),
                    world.built().len()
                ),
                (1, runs),
                "a run that ended {name}, handed again at its head, was said twice, or \
                 ran other than {runs} times: {log}"
            );
            // A round can clear the hold while the run waits, and a move
            // of main seen as a round begins hands nothing: the line
            // says only what this run did and what hands the next.
            assert!(
                log.contains(&format!(
                    "vm-a's run at k came to neither a pass nor a failure, as {how}, so it \
                     changes nothing of its hold; a round whose head isn't main's newest \
                     hands its run again"
                )),
                "a run that ended {name} promised more than it knows: {log}"
            );
        }
    }

    /// Gives up the failure at `n` owed to `state`'s hold on vm-a, first
    /// owed long ago, and runs what that hands to its end.
    fn asked_again(world: &Stand, state: &State) {
        let kept = json!([{ "test": "vm-a", "head": "n", "at": 5 }]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        let settler = Settler::new(world, state);
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.write(|| ());
            settler.close();
        });
    }

    #[test]
    fn a_run_asked_again_and_let_go_unrun_says_why() {
        // The line that said the test runs sent its reader to look for
        // a run: where main's head builds the test as it last failed,
        // the run was let go with no word.
        let (state, world) = owed_unplaced("owed-leaves-same-drv");
        let world = Stand {
            newest_builds_as: Some("m".into()),
            ..world
        };
        asked_again(&world, &state);
        assert!(
            state.hold().is_some() && !world.built().contains(&("k".into(), "vm-a".into())),
            "a test main's head builds as it last failed was run, or its hold cleared"
        );
        assert!(
            said(&state).contains(
                "vm-a's run at k is let go unrun, as k builds it as m does, where it last failed"
            ),
            "a run let go for building what last failed went unsaid: {}",
            said(&state)
        );
    }

    #[test]
    fn a_run_asked_again_that_neither_passes_nor_fails_says_its_hold_stands() {
        // The ask is made once: a run that came to nothing left the
        // hold as it was, and nothing said so.
        let ends: [(&str, &[i32], &str); 3] = [
            ("unsent", &[UNSENT; SENDS as usize], "no builder took it"),
            (
                "stalled",
                &[STALL, STALL],
                "it was stopped twice before it ended",
            ),
            ("flaky", &[1, 0], "it failed there and then passed"),
        ];
        for (name, exits, how) in ends {
            let state = state(&format!("owed-leaves-{name}"));
            let hold = json!({ "test": "vm-a", "bad": "m", "since": "s", "failed_at": "m" });
            state.set_hold(&hold).unwrap();
            let world = Stand {
                head: "k".into(),
                merges: names("m k"),
                ..Stand::default()
            }
            .exits("k", "vm-a", exits);
            asked_again(&world, &state);
            assert!(
                state.hold().is_some(),
                "a run that ended {name} cleared the hold"
            );
            assert!(
                said(&state).contains(&format!(
                    "vm-a's run at k came to neither a pass nor a failure, as {how}, so it \
                     changes nothing of its hold"
                )),
                "a run that ended {name} left the hold with no word of how: {}",
                said(&state)
            );
        }
    }

    /// What the net says of `state`'s hold on vm-a once the failure at
    /// `n` owed to it, first owed long ago, is given up by a write.
    fn said_once_given_up(world: &Stand, state: &State, before: impl FnOnce(&Settler)) -> String {
        let kept = json!([{ "test": "vm-a", "head": "n", "at": 5 }]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        let settler = Settler::new(world, state);
        before(&settler);
        settler.write(|| ());
        let said = said(state);
        assert!(
            said.contains("that vm-a failed again at n is given up as owed to its hold"),
            "the failure owed wasn't given up: {said}"
        );
        said
    }

    /// What the net says where it gives a failure up and hands no run.
    const UNASKED: &str = "the hold on vm-a isn't asked of again now, though what was owed \
                           to it is given up, as ";

    #[test]
    fn a_hold_is_asked_of_again_at_mains_head_as_last_fetched_and_asks_no_remote() {
        // The ask runs inside the hold's write: a fetch that hung there
        // held that write and every write waiting behind it.
        let (state, world) = owed_unplaced("owed-leaves-no-fetch");
        let world = Stand {
            fetch_fails: Some("no route to the host".into()),
            ..world
        };
        let said = said_once_given_up(&world, &state, |_| ());
        assert!(
            said.contains("vm-a runs at main's newest head, k,"),
            "a hold wasn't asked of again though main's head was known: {said}"
        );

        // A remote that answers isn't asked either: each ask of it
        // takes a head from those it has to give, and gives another.
        let (state, world) = owed_unplaced("owed-leaves-no-ask");
        let world = Stand {
            newest: Mutex::new(names("x k")),
            ..world
        };
        let said = said_once_given_up(&world, &state, |_| ());
        assert!(
            said.contains("vm-a runs at main's newest head, k,"),
            "a hold was asked of again at a head the remote gave: {said}"
        );
        assert_eq!(
            *world.newest.lock().unwrap(),
            names("x k"),
            "the remote was asked for main's head inside the hold's write"
        );
    }

    /// What a hold left unasked is said to wait on, where a round's run
    /// isn't let go by what left it so.
    const HANDS: &str = "; a round whose head isn't main's newest hands its run\n";

    #[test]
    fn a_hold_isnt_asked_of_again_where_no_run_can_be_handed_and_each_says_why() {
        let (state, world) = owed_unplaced("owed-leaves-no-head");
        let world = Stand {
            head: String::new(),
            ..world
        };
        let said = said_once_given_up(&world, &state, |_| ());
        assert!(
            said.contains(&format!("{UNASKED}main's head isn't known here yet{HANDS}"))
                && !said.contains(ASKED_AGAIN),
            "a hold left unasked for want of main's head was left so in silence: {said}"
        );

        // A run in hand for the test: handed another, it was dropped
        // with no word after a line that said the test runs.
        let (state, world) = owed_unplaced("owed-leaves-in-hand");
        let said = said_once_given_up(&world, &state, |settler| {
            settler.hand(Job::Forward {
                head: "m".into(),
                newest: "k".into(),
                test: "vm-a".into(),
            });
        });
        assert!(
            said.contains(&format!(
                "{UNASKED}a job for the test is in hand already{HANDS}"
            )) && !said.contains(ASKED_AGAIN),
            "a run was said to be handed where one for the test was in hand: {said}"
        );

        // A hold naming no head its test failed at: its run would be
        // held against main's head itself, and let go unrun.
        let (state, world) = owed_unplaced("owed-leaves-no-mark");
        let hold = json!({ "test": "vm-a", "bad": "m", "since": "s" });
        state.set_hold(&hold).unwrap();
        let said = said_once_given_up(&world, &state, |_| ());
        assert!(
            said.contains(&format!(
                "{UNASKED}its hold names no head its test failed at{HANDS}"
            )) && !said.contains(ASKED_AGAIN),
            "a run that can only be let go was said to be handed: {said}"
        );
    }

    #[test]
    fn a_time_filled_in_beside_one_that_reads_is_written_back_and_the_other_kept() {
        let state = state("owed-refilled-beside");
        let file = state.root.join("unwritten.json");
        let kept = json!([
            { "test": "vm-a", "head": "n", "at": 5 },
            { "test": "vm-b", "head": "p" },
        ]);
        fs::write(&file, kept.to_string()).unwrap();
        let read: Vec<u64> = state.unwritten().iter().map(|owed| owed.at).collect();
        let kept: Vec<Value> = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(
            kept.iter()
                .map(|entry| entry["at"].as_u64())
                .collect::<Vec<_>>(),
            [Some(5), Some(read[1])],
            "one time that reads kept the other from being written back, or was moved"
        );
    }

    #[test]
    fn a_test_main_no_longer_has_clears_its_hold_whatever_is_owed_to_it() {
        let (state, world) = owed_unplaced("owed-gone-clears");
        let world = Stand {
            missing: vec![("k".to_owned(), "vm-a".to_owned())],
            ..world
        };
        let settler = Settler::new(&world, &state);
        let holds = clear_what_mended(&world, &state, &settler, &changed(""), "k");
        assert_eq!(
            holds.map(|holds| holds.len()),
            Ok(0),
            "a failure owed to its hold kept a test main no longer has held: {}",
            said(&state)
        );
    }

    #[test]
    fn a_time_filled_in_at_a_read_is_kept_in_the_file() {
        // Filled in or brought back to now in memory alone, the time
        // was read anew by each build, which counted its day again: a
        // net replaced within the day never gave the failure up.
        let entries = [
            (
                "owed-refilled-to-come",
                json!({ "test": "vm-a", "head": "n", "at": u64::MAX }),
            ),
            ("owed-refilled-none", json!({ "test": "vm-b", "head": "p" })),
        ];
        for (name, entry) in entries {
            let state = state(name);
            let file = state.root.join("unwritten.json");
            fs::write(&file, json!([entry]).to_string()).unwrap();
            let read: Vec<Option<u64>> =
                state.unwritten().iter().map(|owed| Some(owed.at)).collect();
            let kept: Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
            let kept: Vec<Option<u64>> = kept
                .as_array()
                .map(|kept| kept.iter().map(|entry| entry["at"].as_u64()).collect())
                .unwrap_or_default();
            assert_eq!(
                kept, read,
                "{name}: the time wasn't kept as the time it was read as"
            );
        }
    }

    #[test]
    fn a_list_whose_times_read_is_left_as_it_was_written() {
        let state = state("owed-read-as-kept");
        let file = state.root.join("unwritten.json");
        let kept = "[ { \"test\": \"vm-a\", \"head\": \"n\", \"at\": 5 } ]";
        fs::write(&file, kept).unwrap();
        assert_eq!(state.unwritten().len(), 1, "the entry didn't read");
        assert_eq!(
            fs::read_to_string(&file).ok().as_deref(),
            Some(kept),
            "a list read as it was kept was written again"
        );
    }

    #[test]
    fn a_test_main_lists_clears_its_hold_whatever_is_owed_to_it() {
        // No head would ever pass a test main lists as quarantined, and
        // a failure of it says nothing its listing doesn't.
        let (state, world) = owed_unplaced("owed-listed-clears");
        let world = Stand {
            quarantined: names("vm-a"),
            ..world
        };
        let settler = Settler::new(&world, &state);
        let holds = clear_what_mended(&world, &state, &settler, &changed("vm-a"), "k");
        assert_eq!(
            holds.map(|holds| holds.len()),
            Ok(0),
            "a failure owed to its hold kept a test main lists held: {}",
            said(&state)
        );
    }

    #[test]
    fn a_failure_owed_again_keeps_when_it_was_first_owed() {
        // The day is counted from the first time: counted from the
        // last, a failure heard at every look would never come of age.
        let (state, world) = owed_unplaced("owed-first");
        let kept = json!([{ "test": "vm-a", "head": "n", "at": 5 }]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        let settler = Settler::new(&world, &state);
        settler.owe("vm-a", "n");
        settler.owe("vm-a", "p");
        assert_eq!(
            state
                .unwritten()
                .iter()
                .map(|owed| (owed.head.as_str(), owed.at == 5))
                .collect::<Vec<_>>(),
            [("n", true), ("p", false)],
            "a failure owed again was owed from then, or another wasn't kept beside it"
        );
    }

    #[test]
    fn a_failure_owed_is_said_as_it_leaves_the_list() {
        // One kept as owed was said then, and left the list with no
        // word of whether it was written or found no hold to be written
        // to.
        let (state, world) = left_unwritten("owed-closing");
        let settler = Settler::new(&world, &state);
        settler.owe("vm-b", "n");
        settler.write(|| ());
        let log = said(&state);
        assert!(
            log.contains("that vm-a failed again at n, owed to its hold, is written to it now"),
            "a failure owed that was written left the list unsaid: {log}"
        );
        assert!(
            log.contains("that vm-b failed again at n is owed to no hold now"),
            "a failure owed that found no hold left the list unsaid: {log}"
        );
        assert_eq!(owed(&state), Vec::new(), "what was settled stayed owed");
    }

    #[test]
    fn an_entry_of_what_is_owed_that_doesnt_read_is_said() {
        let state = state("owed-entry-unread");
        let kept = json!([{ "test": "vm-a", "head": "n", "at": 5 }, { "test": "vm-b" }, 7]);
        fs::write(state.root.join("unwritten.json"), kept.to_string()).unwrap();
        assert_eq!(
            state.unwritten(),
            [Owed {
                test: "vm-a".into(),
                head: "n".into(),
                at: 5
            }],
            "an entry that reads wasn't read as kept, when it was first owed with it"
        );
        assert!(
            said(&state).contains("entries of what was owed the holds don't read: 2"),
            "entries of what is owed that didn't read were dropped unsaid: {}",
            said(&state)
        );
    }

    #[test]
    fn what_is_owed_that_doesnt_read_is_said() {
        let state = state("owed-unread");
        fs::write(state.root.join("unwritten.json"), "[{ cut sho").unwrap();
        let world = Stand::default();
        let _settler = Settler::new(&world, &state);
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains("what was owed the holds doesn't read, so nothing of it is written"),
            "a list of what is owed that didn't read was taken as empty, unsaid: {log}"
        );
    }

    #[test]
    fn each_failure_a_round_leaves_unwritten_is_owed_and_written() {
        let state = state("owed-two");
        two_held(&state);
        let world = Stand {
            head: "n".into(),
            merges: names("n"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[1, 1])
        .exits("n", "vm-b", &[1, 1]);
        let settler = Settler::new(&world, &state);
        let moved = changed("vm-a vm-b");
        while_a_settle_writes(&settler, || {
            clear_what_mended(&world, &state, &settler, &moved, "n")
        })
        .unwrap();
        assert_eq!(
            owed(&state).len(),
            2,
            "each held test's failure wasn't owed"
        );
        settler.write(|| ());
        let marks: Vec<Value> = state
            .holds()
            .iter()
            .map(|hold| hold["fails_at"].clone())
            .collect();
        assert_eq!(
            (marks, owed(&state)),
            (vec![json!("n"), json!("n")], Vec::new()),
            "one of two failures owed wasn't written to its hold, or stayed owed"
        );
    }

    #[test]
    fn a_failure_left_unwritten_is_written_by_the_holds_next_write() {
        // The next write may be another net's: one that left, as for a
        // newer build, takes what it knew with it.
        let (state, world) = left_unwritten("owed-then-written");
        let settler = Settler::new(&world, &state);
        settler.write(|| ());
        assert_eq!(
            state.hold().map(|hold| hold["fails_at"].clone()),
            Some(json!("n")),
            "the hold's next write left a failure a round couldn't write unwritten"
        );
        let left = fs::read_dir(&state.root)
            .unwrap()
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.contains("unwritten"))
            .collect::<Vec<_>>();
        assert_eq!(
            left,
            Vec::<String>::new(),
            "a failure written to its hold was still kept as unwritten"
        );
    }

    #[test]
    fn a_failure_left_unwritten_is_written_to_no_hold_made_since() {
        // The hold it was owed to was lifted, and another made on the
        // same test at a later head: the older failure is no part of it.
        let (state, world) = left_unwritten("owed-then-held-anew");
        let anew = json!({ "test": "vm-a", "bad": "p", "since": "n", "failed_at": "p" });
        state.set_hold(&anew).unwrap();
        let world = Stand {
            head: "p".into(),
            merges: names("m k n p"),
            ..world
        };
        let settler = Settler::new(&world, &state);
        settler.write(|| ());
        assert_eq!(
            (state.hold(), owed(&state)),
            (Some(anew), Vec::new()),
            "a failure owed to a hold since lifted was written to the one made after, or \
             stayed owed"
        );
    }

    #[test]
    fn a_run_git_cant_place_against_its_holds_mark_is_let_go_and_said_once() {
        let state = state("forward-unplaced");
        let hold = json!({
            "test": "vm-z", "bad": "g", "since": "s", "failed_at": "g", "fails_at": "gone",
        });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "m".into(),
            merges: names("g h m"),
            unplaced: names("gone"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        settler.hand(Job::Forward {
            head: "h".into(),
            newest: "m".into(),
            test: "vm-z".into(),
        });
        std::thread::scope(|scope| {
            settler.start(scope);
            settler.close();
        });
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert_eq!(
            (state.hold(), world.built(), log.matches("vm-z").count()),
            (Some(hold), Vec::new(), 1),
            "a run git couldn't place against its hold's mark ran, moved the hold, or was \
             said other than once: {log}"
        );
    }

    #[test]
    fn a_failure_is_written_to_the_hold_of_its_test_and_no_other() {
        let state = state("fails-among-holds");
        two_held(&state);
        let world = Stand {
            head: "n".into(),
            merges: names("n"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[1, 1])
        .exits("n", "vm-b", &[1, 1]);
        let settler = Settler::new(&world, &state);
        clear_what_mended(&world, &state, &settler, &changed("vm-a"), "n").unwrap();
        let (over, behind) = (
            state.hold().expect("the holds were lost"),
            state.hold_of("vm-a"),
        );
        assert_eq!(
            (
                &over["test"],
                &over["fails_at"],
                behind.map(|hold| hold["fails_at"].clone())
            ),
            (&json!("vm-b"), &Value::Null, Some(json!("n"))),
            "a held test's failure was written to another's hold, or lost the one behind"
        );
    }

    #[test]
    fn a_pass_between_where_a_test_first_failed_and_where_it_failed_again_leaves_the_hold() {
        // The hold says where the test failed again, after where it
        // first did: only a head not before that one clears it.
        let state = state("fails-at-guards");
        let hold = json!({
            "test": "vm-a", "bad": "g", "since": "s", "failed_at": "g", "fails_at": "q",
        });
        state.set_hold(&hold).unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("g m q"),
            ..Stand::default()
        };
        clear_hold_of(&world, &state, "vm-a", "m", "passes again at m").unwrap();
        assert_eq!(
            state.hold(),
            Some(hold),
            "a pass before where the test failed again cleared its hold"
        );
        clear_hold_of(&world, &state, "vm-a", "q", "passes again at q").unwrap();
        assert_eq!(
            held(&state),
            Vec::<String>::new(),
            "a pass where the test failed again left its hold"
        );
    }

    #[test]
    fn a_quick_look_leaves_a_hold_whose_break_git_cant_place() {
        let state = state("quick-unplaced");
        state.set_heads("h", "h").unwrap();
        state.set_quick("q").unwrap();
        state
            .set_hold(&json!({ "test": "check-c", "bad": "gone", "since": "h" }))
            .unwrap();
        let world = Stand {
            head: "r".into(),
            merges: names("m q r"),
            changed: changed("check-c"),
            unplaced: names("gone"),
            ..Stand::default()
        };
        assert_eq!(quick(&world, &state), Some("r".into()));
        assert_eq!(
            (held(&state), told(&state, "mended")),
            (names("check-c"), Vec::new()),
            "a quick look cleared a hold where git couldn't say its head holds the break"
        );
    }

    #[test]
    fn a_hold_stands_where_no_builder_says_whether_main_has_its_test() {
        let state = state("unasked");
        state
            .set_hold(&json!({ "test": "check-c", "bad": "s", "since": "s" }))
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            unasked: vec![("h".into(), "check-c".into())],
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(
            (held(&state), told(&state, "mended")),
            (names("check-c"), Vec::new()),
            "a hold was cleared as gone where nothing said its test was"
        );
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains(
                "the hold on check-c stands at h, since no builder said whether main still has \
                 it: no builder answered"
            ),
            "a hold left for what no builder said was left with nothing said: {log}"
        );
    }

    #[test]
    fn a_hold_stands_and_says_so_where_git_cant_place_its_break() {
        let state = state("unplaced");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "gone", "since": "s" }))
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            unplaced: names("gone"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert_eq!(
            (held(&state), told(&state, "mended")),
            (names("vm-a"), Vec::new()),
            "a hold was cleared where git couldn't say the head holds its break"
        );
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains(
                "the hold on vm-a stands at h, since git doesn't say whether that comes before \
                 its break gone: bad revision 'gone'"
            ),
            "a hold left for what git couldn't say was left with nothing said: {log}"
        );
    }

    /// A state whose findings can't be written, a file standing where
    /// their folder would.
    fn tells_nothing(name: &str) -> Scratch {
        let state = state(name);
        let findings = state.root.join("findings");
        let _ = fs::remove_dir_all(&findings);
        fs::write(&findings, "").unwrap();
        state
    }

    #[test]
    fn a_break_that_cant_be_told_is_not_held() {
        // The finding is written before the hold: a net stopped between
        // the two settles the break again, where a hold with no finding
        // would end the search as settled with nobody told.
        let state = tells_nothing("told-first");
        let world = Stand {
            head: "ccc".into(),
            merges: names("a bb ccc"),
            changed: changed("vm-a"),
            ..Stand::default()
        }
        .exits("bb", "vm-a", &[1])
        .exits("ccc", "vm-a", &[1]);
        assert!(
            round(&world, &state, "s").is_err(),
            "a finding that couldn't be written was no error"
        );
        assert_eq!(state.hold(), None, "a break was held before it was told");
    }

    #[test]
    fn a_mend_that_cant_be_told_leaves_the_hold() {
        let state = tells_nothing("mended-first");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "s", "since": "s" }))
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        assert!(
            round(&world, &state, "s").is_err(),
            "a finding that couldn't be written was no error"
        );
        assert_eq!(
            held(&state),
            names("vm-a"),
            "a hold was cleared before its mend was told"
        );
    }

    #[test]
    fn a_break_the_machine_already_runs_leaves_another_holding_switches() {
        // A hold that lets switches through must never take the place of
        // one that stops them: switches would go on to the first break.
        let state = state("already-runs-behind");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "b", "since": "s" }))
            .unwrap();
        hold_on(
            &state,
            json!({ "test": "vm-b", "bad": "c", "already_runs": true }),
        )
        .unwrap();
        assert!(
            state.hold_file().exists() && held(&state) == names("vm-a vm-b"),
            "a hold the machine already runs took the place of one that stops switches: {:?}",
            state.hold()
        );
    }

    #[test]
    fn a_merge_held_behind_that_the_machine_comes_to_run_is_let_through_alone() {
        let state = state("comes-to-run-behind");
        state
            .set_hold(&json!({
                "test": "vm-a", "bad": "b",
                "behind": { "test": "vm-b", "bad": "c" },
            }))
            .unwrap();
        let world = Stand {
            running: names("c"),
            ..Stand::default()
        };
        running::let_through_once_it_runs(&world, &state).unwrap();
        let hold = state.hold().expect("the hold was lost");
        assert!(
            state.hold_file().exists()
                && hold["test"] == "vm-a"
                && hold["already_runs"] != true
                && hold["behind"]["already_runs"] == true,
            "a merge held behind that the machine runs wasn't let through alone: {hold}"
        );
    }

    #[test]
    fn a_hold_let_through_leaves_the_one_behind_it_stopping_switches() {
        let world = Stand {
            running: names("b"),
            ..Stand::default()
        };
        let state = state("comes-to-run-the-top");
        state
            .set_hold(&json!({
                "test": "vm-a", "bad": "b",
                "behind": { "test": "vm-b", "bad": "c" },
            }))
            .unwrap();
        running::let_through_once_it_runs(&world, &state).unwrap();
        assert!(
            state.hold_file().exists() && held(&state) == names("vm-b vm-a"),
            "a hold let through left one behind it stopping no switch: {:?}",
            state.hold()
        );
    }

    #[test]
    fn a_hold_whose_test_main_no_longer_has_is_cleared() {
        // Nothing mends a hold but its test passing, and a break mended by
        // removing, renaming or splitting the test, or by listing it as
        // quarantined, never passes: it held switches for good.
        let state = state("held-test-gone");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "s", "since": "s" }))
            .unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("n"),
            changed: changed("vm-b"),
            missing: vec![("n".into(), "vm-a".into())],
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "b").unwrap(),
            Round::Passed("n".into())
        );
        assert!(
            state.hold().is_none(),
            "a hold stands on a test main no longer has"
        );
        let mended = told(&state, "mended");
        assert!(
            mended.len() == 1 && mended[0]["how"] == "is gone from main at n",
            "a hold cleared for a test that is gone didn't say so: {mended:?}"
        );
    }

    #[test]
    fn a_hold_whose_test_main_lists_whole_is_cleared() {
        let state = state("held-test-listed");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "s", "since": "s" }))
            .unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("n"),
            changed: changed("vm-a"),
            quarantined: names("vm-a"),
            ..Stand::default()
        }
        .exits("n", "vm-a", &[1]);
        round(&world, &state, "b").unwrap();
        assert!(
            state.hold().is_none(),
            "a hold stands on a test main lists as quarantined"
        );
        let mended = told(&state, "mended");
        assert!(
            mended.len() == 1 && mended[0]["how"] == "is listed as quarantined at n",
            "a hold cleared for a listed test didn't say so: {mended:?}"
        );
    }

    #[test]
    fn a_held_test_that_still_fails_keeps_its_hold_and_is_told_no_more() {
        let state = state("pending");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "b", "since": "s" }))
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("b h"),
            changed: changed("vm-a vm-b"),
            ..Stand::default()
        }
        .exits("h", "vm-a", &[1]);
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Failed("h".into()),
            "a head its held test fails at was taken as green"
        );
        assert!(
            world.built().contains(&("h".into(), "vm-b".into())),
            "the round's other test didn't run behind the held one"
        );
        assert_eq!(
            state.hold().map(|hold| hold["test"].clone()),
            Some(json!("vm-a")),
            "a held test that fails at the new head too lost its hold"
        );
        assert!(
            findings(&state).is_empty(),
            "a break told already was told again, or as mended: {:?}",
            findings(&state)
        );
    }

    #[test]
    fn a_test_fixed_forward_clears_its_hold() {
        let state = state("forward");
        state
            .set_hold(&json!({ "test": "vm-a", "bad": "b" }))
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("b h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert!(state.hold().is_none());
    }

    #[test]
    fn a_held_test_fixed_forward_while_a_round_runs_clears_the_hold_before_it_ends() {
        let state = state("forward-mid-round");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        state
            .set_hold(&json!({ "test": "vm-z", "bad": "b" }))
            .unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("b h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        assert!(
            world.built().contains(&("n".into(), "vm-z".into())),
            "{:?}",
            world.built()
        );
        assert!(state.hold().is_none());
        let mended = told(&state, "mended");
        assert!(
            mended.len() == 1 && mended[0]["head"] == "n",
            "a test mended at main's newest head was told as mended elsewhere: {mended:?}"
        );
    }

    #[test]
    fn each_held_test_is_run_at_main_s_newest_head_while_a_round_runs() {
        // Only the first held test was run there in a draft of this: the
        // one behind it, mended first, kept its hold until the next round.
        let state = state("forward-each");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        state
            .set_hold(&json!({
                "test": "vm-y", "bad": "b", "since": "s",
                "behind": { "test": "vm-z", "bad": "b", "since": "s" },
            }))
            .unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("b h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        let built = world.built();
        assert!(
            built.contains(&("n".into(), "vm-y".into()))
                && built.contains(&("n".into(), "vm-z".into())),
            "a held test wasn't run at main's newest head: {built:?}"
        );
        assert_eq!(held(&state), Vec::<String>::new());
        assert_eq!(told(&state, "mended").len(), 2);
    }

    #[test]
    fn a_held_test_is_run_at_the_newest_head_beside_the_round_not_in_it() {
        // 13 November: a round thread that ended a test ran the held test
        // at main's newest head itself, a VM test's minutes, before taking
        // up its next test.
        let state = state("forward-beside");
        state.set_heads("s", "s").unwrap();
        state.begin("h").unwrap();
        state
            .set_hold(&json!({ "test": "vm-z", "bad": "b" }))
            .unwrap();
        let world = Stand {
            head: "n".into(),
            merges: names("b h"),
            changed: changed("vm-a"),
            ..Stand::default()
        };
        let settler = Settler::new(&world, &state);
        assert_eq!(
            round_beside(&world, &state, "s", &settler).unwrap(),
            Round::Passed("h".into())
        );
        assert!(
            !world.built().contains(&("n".into(), "vm-z".into())),
            "the round ran the held test at main's newest head itself: {:?}",
            world.built()
        );
        assert!(
            settler.holds("vm-z"),
            "the held test's run wasn't handed on"
        );
        // A net restarted meanwhile takes the run up again from disk.
        let restarted = Settler::new(&world, &state);
        restarted.take_up();
        std::thread::scope(|scope| {
            restarted.start(scope);
            restarted.close();
        });
        assert!(
            world.built().contains(&("n".into(), "vm-z".into())),
            "the handed run never ran: {:?}",
            world.built()
        );
        assert!(
            state.hold().is_none(),
            "a pass at main's newest head left the hold"
        );
        assert!(state.settling().is_empty(), "a run settled is still kept");
    }

    #[test]
    fn a_held_test_runs_first_and_its_pass_clears_the_hold_at_once() {
        let state = state("first");
        state
            .set_hold(&json!({ "test": "vm-z", "bad": "b" }))
            .unwrap();
        let world = Stand {
            head: "h".into(),
            merges: names("b h"),
            changed: changed("vm-a vm-b vm-z"),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into())
        );
        let built = world.built();
        assert_eq!(built[0], ("h".into(), "vm-z".into()), "{built:?}");
        assert_eq!(built.len(), 3, "the held test's run is reused: {built:?}");
        assert!(state.hold().is_none());
    }

    #[test]
    fn a_held_machine_starts_nothing() {
        let state = state("held");
        let world = Stand {
            head: "h".into(),
            changed: changed("vm-a"),
            held: Some("a reboot".into()),
            ..Stand::default()
        };
        assert_eq!(round(&world, &state, "s").unwrap(), Round::Idle);
        assert_eq!(
            world.built(),
            [] as [(std::string::String, std::string::String); 0]
        );
        let held = fs::read_to_string(state.root.join("held.json")).unwrap_or_default();
        assert!(
            held.contains("a reboot")
                && serde_json::from_str::<Value>(&held).is_ok_and(|held| held["from"] == "P9R1KI"),
            "a held net didn't say so, and who held it, where cadence reads it: {held}"
        );
    }

    // A pin ask ended early leaves its fetcher cache, a copy of the
    // pinned repo, and the next pin ask may be days off: the round
    // removes one left over an hour ago and says how many went, held
    // or not, as a held net is when one would sit longest, and says
    // nothing in a round that found none.
    #[test]
    fn a_round_removes_the_fetcher_caches_pin_asks_left_and_says_how_many() {
        let state = state("sweeps-pin-caches");
        let world = Stand {
            held: Some("a reboot".into()),
            ..Stand::default()
        };
        let caches = state.root.join("pin-caches");
        let (old, young) = (
            caches.join("merge-net-prefetch-1-0-1"),
            caches.join("merge-net-prefetch-2-0-1"),
        );
        for left in [&old, &young] {
            fs::create_dir_all(left.join("nix")).unwrap();
        }
        fs::File::open(&old)
            .unwrap()
            .set_modified(std::time::SystemTime::now() - Duration::from_hours(3))
            .unwrap();
        let said = || {
            fs::read_to_string(state.root.join("logs/net.log"))
                .unwrap_or_default()
                .matches("fetcher caches that pin asks ended early left")
                .count()
        };
        assert_eq!(round(&world, &state, "s").unwrap(), Round::Idle);
        assert!(
            !old.exists() && young.exists(),
            "a round didn't remove the cache left hours ago, or removed one left just now"
        );
        let log = fs::read_to_string(state.root.join("logs/net.log")).unwrap_or_default();
        assert!(
            log.contains("removed 1 fetcher caches that pin asks ended early left"),
            "the round didn't say how many caches it removed: {log}"
        );
        assert_eq!(round(&world, &state, "s").unwrap(), Round::Idle);
        assert_eq!(said(), 1, "a round that removed no cache said it had");
    }

    #[test]
    fn a_net_another_build_replaced_finishes_its_round_and_hands_over_after_it() {
        // On 15 November switch968 installed #4740's build at about 08:25
        // and the net sent nothing more; switch970 put the same build back
        // at 08:50, so it never handed over, and its round at 25cc40362bf1
        // took up the tests it had skipped only at 09:03. A switch that
        // brings a new build pauses the round no longer: the new build
        // takes over between rounds (`rounds`).
        let state = state("superseded");
        let world = Stand {
            head: "h".into(),
            changed: changed("vm-a vm-b"),
            superseded: AtomicBool::new(true),
            ..Stand::default()
        };
        assert_eq!(
            round(&world, &state, "s").unwrap(),
            Round::Passed("h".into()),
            "a replaced net left the round it began unfinished"
        );
        assert_eq!(
            world.built().len(),
            2,
            "a replaced net didn't run its round's tests: {:?}",
            world.built()
        );
    }
    /// The list of what a folder's gate is owed as `base` holds it,
    /// naming each of `checks`.
    fn listing(base: &str, checks: &str) -> (String, String, String) {
        let list = format!("# What the gate is owed.\n{}\n", checks.replace(' ', "\n"));
        (base.to_owned(), folded::FOLDERS[0].list.to_owned(), list)
    }

    /// The second folder's list as `base` holds it, naming each of
    /// `checks`.
    fn second_listing(base: &str, checks: &str) -> (String, String, String) {
        let (base, _, list) = listing(base, checks);
        (base, folded::FOLDERS[1].list.to_owned(), list)
    }

    /// A head that moved the folder since `s`, whose list names gate-a
    /// and gate-b, and moved no check.
    fn folded_at(head: &str) -> Stand {
        Stand {
            head: head.into(),
            merges: names(head),
            folder_moved: vec![("s".into(), head.into())],
            texts: vec![listing("s", "gate-a gate-b")],
            ..Stand::default()
        }
    }

    /// Each check `world` built at `commit`, as often as it built it,
    /// in name order.
    fn built_at(world: &Stand, commit: &str) -> Vec<String> {
        let mut checks: Vec<String> = world
            .built()
            .into_iter()
            .filter(|(at, _)| at == commit)
            .map(|(_, check)| check)
            .collect();
        checks.sort();
        checks
    }

    /// The checks the net found with no pass of a folder's gate, and why.
    fn unpassed(state: &State) -> Vec<(String, String)> {
        let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
        told(state, "gate-unpassed")
            .iter()
            .map(|found| (text(&found["test"]), text(&found["why"])))
            .collect()
    }

    #[test]
    fn a_main_that_moved_the_folder_is_good_only_past_each_check_its_gate_is_owed() {
        // The crate's gate passes on the room that ran it, and no commit
        // says so: the net holds a pass of its own or calls no such main
        // good.
        let state = state("gate-owed");
        let world = folded_at("h");
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Passed("h".into())), Some("h")),
            "a main whose every owed check passed wasn't called good"
        );
        let mut built = world.built();
        built.sort();
        assert_eq!(
            built,
            vec![("h".into(), "gate-a".into()), ("h".into(), "gate-b".into())],
            "the round didn't run each check the gate is owed, which no merge had moved"
        );
        assert_eq!(
            world.asked_lacking.load(Ordering::SeqCst),
            1,
            "a builder wasn't asked once which of the listed checks the head lacks"
        );
        assert!(
            said(&state).contains("h passed each of the 2 checks mycelium/'s gate is owed"),
            "the pass of what was owed wasn't said: {}",
            said(&state)
        );
    }

    /// A head that moved both folders since `s`, the first's list
    /// naming gate-a and gate-b and the second's gate-b and gate-c.
    fn both_folded_at(head: &str) -> Stand {
        Stand {
            second_moved: vec![("s".into(), head.into())],
            texts: vec![
                listing("s", "gate-a gate-b"),
                second_listing("s", "gate-b gate-c"),
            ],
            ..folded_at(head)
        }
    }

    #[test]
    fn a_main_that_moved_two_folders_is_good_past_what_both_gates_are_owed() {
        let state = state("gate-two-folders-pass");
        let world = both_folded_at("h");
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Passed("h".into())), Some("h")),
            "a main past what both gates are owed wasn't called good"
        );
    }

    #[test]
    fn a_main_that_moved_two_folders_is_refused_by_the_one_whose_check_failed() {
        // Each folder is judged alone, by its own list: one whose
        // checks pass is said as passed, and the other's failure keeps
        // the main off the good line and names that folder.
        let state = state("gate-two-folders");
        let world = both_folded_at("h").exits("h", "gate-c", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a main that failed a check the second folder's gate is owed was called good"
        );
        // The check that failed is built at the base too, as the search
        // for its merge asks; what the round owed is what ran at the head.
        // How often each ran is the net's way with a failure, not the
        // folders': a name both lists hold is handed on once, which
        // `folded`'s own cases hold, and built once whatever is handed.
        let mut owed = built_at(&world, "h");
        owed.dedup();
        assert_eq!(
            owed,
            ["gate-a", "gate-b", "gate-c"],
            "the round didn't run at the head each check either list names"
        );
        assert_eq!(
            unpassed(&state),
            vec![("gate-c".to_owned(), "failed".to_owned())],
            "the check that failed wasn't told alone"
        );
        let (first, second) = (folded::FOLDERS[0], folded::FOLDERS[1]);
        assert!(
            said(&state).contains(&format!(
                "h passed each of the 2 checks {}'s gate is owed",
                first.folder
            )),
            "the first folder's pass wasn't said apart: {}",
            said(&state)
        );
        assert!(
            said(&state).contains(&format!(
                "not calling h good: {} moved since s, whose {} names",
                second.folder, second.list
            )),
            "the refusal didn't name the second folder and its list: {}",
            said(&state)
        );
    }

    #[test]
    fn a_main_that_moved_two_folders_is_refused_by_the_first_though_the_second_passed() {
        // The rows are settled together, not by the last: a first folder
        // whose check failed refuses the main whatever the second did.
        let state = state("gate-first-of-two");
        let world = both_folded_at("h").exits("h", "gate-a", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a main that failed a check the first folder's gate is owed became the next \
             round's base, or its round didn't fail"
        );
        assert_eq!(
            unpassed(&state),
            vec![("gate-a".to_owned(), "failed".to_owned())],
            "the check that failed wasn't told alone"
        );
        let (first, second) = (folded::FOLDERS[0], folded::FOLDERS[1]);
        assert!(
            said(&state).contains(&format!(
                "not calling h good: {} moved since s, whose {} names",
                first.folder, first.list
            )),
            "the refusal didn't name the first folder and its list: {}",
            said(&state)
        );
        assert!(
            said(&state).contains(&format!(
                "h passed each of the 2 checks {}'s gate is owed",
                second.folder
            )),
            "the second folder's pass wasn't said apart: {}",
            said(&state)
        );
    }

    #[test]
    fn a_main_that_moved_two_folders_is_refused_where_the_first_lacks_a_check_it_is_owed() {
        // No test fails here, so the folders' gates alone stand between
        // this main and the good line: a settling that kept the second
        // row's pass would call it good, and the next round would read
        // the list this main holds.
        let state = state("gate-first-of-two-lacks");
        let world = Stand {
            missing: vec![("h".into(), "gate-a".into())],
            ..both_folded_at("h")
        };
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a main that lacks a check the first folder's gate is owed was called good"
        );
        assert_eq!(
            unpassed(&state),
            vec![(
                "gate-a".to_owned(),
                "is no check there, or doesn't evaluate".to_owned()
            )],
            "the check the main lacks wasn't told alone"
        );
    }

    #[test]
    fn the_stand_in_moves_each_folder_the_table_holds() {
        // `Stand::moved_under` answers that a folder it wasn't taught
        // never moved, so a row it can't move would land with every
        // case here green and nothing having settled it.
        let world = both_folded_at("h");
        for row in folded::FOLDERS {
            assert_eq!(
                world.moved_under("s", "h", row.folder),
                Ok(true),
                "the folders table holds {}, which these cases can't move: give the \
                 stand-in a way to move it, and a case that settles it beside the others",
                row.folder
            );
        }
    }

    #[test]
    fn a_check_both_folders_are_owed_that_failed_is_told_once_and_refuses_each() {
        // gate-b is on both lists. It is built once and is one finding,
        // and each folder says its own refusal over it.
        let state = state("gate-shared-of-two");
        let world = both_folded_at("h").exits("h", "gate-b", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), unpassed(&state)),
            (
                Ok(Round::Failed("h".into())),
                vec![("gate-b".to_owned(), "failed".to_owned())]
            ),
            "a check both folders are owed, failing, wasn't one finding of a failed round"
        );
        for row in folded::FOLDERS {
            let refusal = format!(
                "not calling h good: {} moved since s, whose {} names",
                row.folder, row.list
            );
            assert!(
                said(&state).contains(&refusal),
                "{} didn't say its own refusal over the check it shares: {}",
                row.folder,
                said(&state)
            );
        }
    }

    #[test]
    fn a_main_that_moved_two_folders_waits_on_the_first_though_the_second_passed() {
        // gate-a is on the first list alone and no builder took it, so
        // the first row waits where the second passed. Beside a test that
        // failed the round ends, and a settling that let the wait fall
        // to the pass would make this head, which never ran what it
        // owed, the base the next round reads its lists at.
        let state = state("gate-first-of-two-waits");
        let world = Stand {
            changed: changed("vm-a"),
            ..both_folded_at("h")
        }
        .exits("h", "gate-a", &[UNSENT; SENDS as usize])
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a head whose first folder's owed check never ran became the base both \
             folders are compared with"
        );
    }

    #[test]
    fn a_second_folder_that_moved_alone_owes_only_its_own_list() {
        let state = state("gate-second-alone");
        let world = Stand {
            head: "h".into(),
            merges: names("h"),
            second_moved: vec![("s".into(), "h".into())],
            texts: vec![listing("s", "gate-a gate-b"), second_listing("s", "gate-c")],
            ..Stand::default()
        };
        assert_eq!(
            (round(&world, &state, "s"), world.built()),
            (
                Ok(Round::Passed("h".into())),
                vec![("h".into(), "gate-c".into())]
            ),
            "a main that moved the second folder alone ran another folder's list, or not its own"
        );
    }

    #[test]
    fn a_main_that_fails_a_check_its_folder_s_gate_is_owed_stays_off_the_good_line() {
        let state = state("gate-failed");
        let world = folded_at("h").exits("h", "gate-b", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads()),
            (
                Ok(Round::Failed("h".into())),
                (Some("s".into()), Some("h".into()))
            ),
            "a main that failed an owed check twice was called good, or became the base"
        );
        assert_eq!(
            unpassed(&state),
            vec![("gate-b".to_owned(), "failed".to_owned())],
            "the owed check that failed wasn't told as the gate's, or another was"
        );
    }

    #[test]
    fn a_round_a_gate_refuses_tells_green_no_pass_of_its_own() {
        // gate-a fails twice at h, so the gate refuses it and the base
        // stays s: gate-b, which passed in that round, mends nothing
        // for the head after, which is compared with s.
        let state = state("green-gate-aside");
        crate::green::handed(&state, "g", &[]);
        crate::green::broke(&state, "g", "gate-b", crate::green::Broke::Stalled);
        trailing::failed_round(&state, "g", (&[], &[]), false);
        let world = folded_at("h").exits("h", "gate-a", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a main a gate refused became the next round's base, or its round didn't fail"
        );
        crate::green::handed(&state, "m", &[]);
        trailing::passed_round((&world, &state), "m", (&[], &names("vm-b")));
        let log = said(&state);
        assert_eq!(
            (green(&state), log.contains("gate-b (stalled twice at g)")),
            (serde_json::Value::Null, true),
            "a pass in a round its gate refused mended a break for the next head: {log}"
        );
    }

    #[test]
    fn a_main_without_checks_its_folder_s_gate_is_owed_is_refused_by_each_name() {
        // The tree that brings the crate in may name its seventeen
        // otherwise than the list: every one is then lacking at once,
        // and each is a finding of its own, a file's name holding one.
        let state = state("gate-missing");
        let many: Vec<String> = (0..17)
            .map(|n| format!("gate-with-a-long-name-{n}"))
            .collect();
        let world = Stand {
            missing: many.iter().map(|name| ("h".into(), name.clone())).collect(),
            texts: vec![listing("s", &format!("gate-a {}", many.join(" ")))],
            ..folded_at("h")
        };
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a main that lacks checks its folder's gate is owed was called good"
        );
        let mut lacking: Vec<String> = unpassed(&state).into_iter().map(|(test, _)| test).collect();
        lacking.sort();
        let mut wanted = many.clone();
        wanted.sort();
        assert_eq!(
            lacking, wanted,
            "the refusal didn't name each check the main lacks, and those alone"
        );
        assert!(
            said(&state).contains("gate-with-a-long-name-16 is no check there"),
            "the refusal wasn't said with the checks' names: {}",
            said(&state)
        );
        // No test failed there, so the round's own word is the one
        // that says its head isn't green.
        let log = said(&state);
        assert_eq!(
            (
                log.matches("h isn't green: its round failed").count(),
                log.contains("is green:")
            ),
            (1, false),
            "a head its folder's gate refused was said green, or not said once: {log}"
        );
    }

    #[test]
    fn a_check_owed_that_no_longer_evaluates_is_refused_by_its_name() {
        // Before this, such a check was a finding and the round passed
        // on the rest.
        let state = state("gate-broken");
        let world = Stand {
            changed: Changed {
                moved: names("gate-a"),
                broken: names("gate-a"),
            },
            ..folded_at("h")
        };
        assert_eq!(
            round(&world, &state, "s"),
            Ok(Round::Failed("h".into())),
            "a main where an owed check no longer evaluates was called good"
        );
        assert_eq!(
            unpassed(&state),
            vec![(
                "gate-a".to_owned(),
                "is no check there, or doesn't evaluate".to_owned()
            )],
            "the refusal didn't name the check that no longer evaluates"
        );
    }

    #[test]
    fn a_name_no_check_is_spelt_by_is_refused_and_asked_of_no_builder() {
        let state = state("gate-misspelt");
        let world = Stand {
            texts: vec![listing("s", "gate-a \"]{}")],
            ..folded_at("h")
        };
        assert_eq!(
            round(&world, &state, "s"),
            Ok(Round::Failed("h".into())),
            "a main was called good past a listed name no check could have"
        );
        assert_eq!(
            unpassed(&state).first().map(|(test, _)| test.as_str()),
            Some("\"]{}"),
            "the name no check is spelt by wasn't the one refused"
        );
    }

    #[test]
    fn no_quarantine_entry_excuses_a_check_a_folder_s_gate_is_owed() {
        let state = state("gate-quarantined");
        let world = Stand {
            quarantined: names("gate-a"),
            listed_since: names("gate-a"),
            ..folded_at("h")
        }
        .exits("h", "gate-a", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a quarantined check that failed twice didn't fail the main its folder moved at"
        );
        assert!(
            told(&state, "failed-in-quarantine").is_empty(),
            "an owed check's failure was told as one in quarantine"
        );
        assert_eq!(
            unpassed(&state),
            vec![("gate-a".to_owned(), "failed".to_owned())],
            "the quarantined check that failed wasn't told as the gate's"
        );
    }

    #[test]
    fn a_check_owed_that_fails_only_in_listed_subtests_is_no_pass_of_the_gate() {
        let state = state("gate-listed-subtest");
        let world = Stand {
            fails_in: Some("test_b".into()),
            listed_by_subtest: vec![("gate-a".into(), names("test_b"))],
            ..folded_at("h")
        }
        .exits("h", "gate-a", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "an owed check failing in a subtest main lists counted as the gate's pass"
        );
        assert_eq!(
            unpassed(&state).first().map(|(test, _)| test.as_str()),
            Some("gate-a"),
            "the check a quarantine entry excused wasn't told as the gate's"
        );
    }

    #[test]
    fn a_check_owed_that_fails_and_then_passes_is_a_pass_listed_once() {
        let state = state("gate-flaky");
        let world = Stand {
            quarantined: names("gate-a"),
            ..folded_at("h")
        }
        .exits("h", "gate-a", &[1, 0]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Passed("h".into())), Some("h")),
            "a main whose owed check passed on its second run wasn't called good"
        );
        assert!(
            world.put_in_quarantine.lock().unwrap().is_empty(),
            "an owed check already listed was handed on to be listed again"
        );
    }

    #[test]
    fn a_check_owed_that_no_builder_took_leaves_the_round_unfinished() {
        let state = state("gate-unsent");
        let world = folded_at("h").exits("h", "gate-a", &[UNSENT; SENDS as usize]);
        assert_eq!(
            (round(&world, &state, "s"), unpassed(&state)),
            (Ok(Round::Unfinished("h".into())), Vec::new()),
            "a round whose owed check no builder took ended, or told it as a refusal"
        );
        // Beside a test that failed the round ends, and the head that
        // never ran what was owed is no base for the next.
        let state = self::state("gate-unsent-beside-a-fail");
        let world = Stand {
            changed: changed("vm-a"),
            ..folded_at("h")
        }
        .exits("h", "gate-a", &[UNSENT; SENDS as usize])
        .exits("h", "vm-a", &[1, 1]);
        assert_eq!(
            (round(&world, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("h".into())), Some("s")),
            "a head whose owed check never ran became the base its folder is compared with"
        );
    }

    #[test]
    fn a_check_owed_that_runs_long_runs_in_its_round() {
        let state = state("gate-long");
        lasting(&state, "gate-a", trailing::FROM + 60);
        let world = folded_at("h");
        let settler = Settler::new(&world, &state);
        let round = round_beside(&world, &state, "s", &settler);
        assert_eq!(
            (round, settler.holds("gate-a"), world.built().len()),
            (Ok(Round::Passed("h".into())), false, 2),
            "an owed check that runs long went on behind a round that called its main good"
        );
    }

    #[test]
    fn a_main_after_one_refused_is_held_to_the_last_good_main_s_list() {
        // The refused head thinned the list and moved nothing more: the
        // base stays the last good main, so the next main is judged by
        // that main's list and against that main's folder.
        let state = state("gate-kept");
        let refused = folded_at("h").exits("h", "gate-a", &[1, 1]);
        assert_eq!(
            round(&refused, &state, "s"),
            Ok(Round::Failed("h".into())),
            "the first main wasn't refused"
        );
        let next = Stand {
            head: "i".into(),
            merges: names("h i"),
            folder_moved: vec![("s".into(), "i".into())],
            texts: vec![listing("s", "gate-a gate-b"), listing("h", "gate-b")],
            ..Stand::default()
        }
        .exits("i", "gate-a", &[1, 1]);
        assert_eq!(
            (round(&next, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Failed("i".into())), Some("s")),
            "a main after a refused one was called good with the owed check still failing"
        );
        let mended = Stand {
            head: "j".into(),
            merges: names("h i j"),
            folder_moved: vec![("s".into(), "j".into())],
            texts: vec![listing("s", "gate-a gate-b")],
            ..Stand::default()
        };
        assert_eq!(
            (round(&mended, &state, "s"), state.heads().0.as_deref()),
            (Ok(Round::Passed("j".into())), Some("j")),
            "a main that passed all that was owed wasn't called good"
        );
        assert!(
            mended.built().contains(&("j".into(), "gate-b".into())),
            "the main that mended one owed check wasn't held to the others: {:?}",
            mended.built()
        );
    }

    #[test]
    fn a_main_that_puts_the_folder_back_after_a_refusal_owes_nothing() {
        // A revert of the merge that moved the folder is the way out of
        // a refusal that no fix forward can pass.
        let state = state("gate-reverted");
        let refused = Stand {
            missing: vec![("h".into(), "gate-b".into())],
            ..folded_at("h")
        };
        assert_eq!(
            round(&refused, &state, "s"),
            Ok(Round::Failed("h".into())),
            "the first main wasn't refused"
        );
        let reverted = Stand {
            head: "i".into(),
            merges: names("h i"),
            texts: vec![listing("s", "gate-a gate-b")],
            ..Stand::default()
        };
        assert_eq!(
            (round(&reverted, &state, "s"), reverted.built()),
            (Ok(Round::Passed("i".into())), Vec::new()),
            "a main with the folder as the last good main held it was refused, or ran the gate"
        );
    }

    #[test]
    fn a_main_that_moved_nothing_in_the_folder_owes_its_gate_nothing() {
        let state = state("gate-unmoved");
        let world = Stand {
            folder_moved: Vec::new(),
            changed: changed("vm-a"),
            ..folded_at("h")
        };
        assert_eq!(
            (round(&world, &state, "s"), world.built()),
            (
                Ok(Round::Passed("h".into())),
                vec![("h".into(), "vm-a".into())]
            ),
            "a main that moved nothing in the folder ran its gate's checks"
        );
    }

    #[test]
    fn a_folder_moved_since_a_base_with_no_list_owes_nothing_and_says_so() {
        for (name, texts) in [
            ("gate-unlisted", Vec::new()),
            ("gate-empty-list", vec![listing("s", "")]),
        ] {
            let state = state(name);
            let world = Stand {
                texts,
                ..folded_at("h")
            };
            assert_eq!(
                round(&world, &state, "s"),
                Ok(Round::Passed("h".into())),
                "a base with no list, or one naming nothing, kept the round from passing"
            );
            assert!(
                said(&state).contains("is absent or names no check"),
                "nothing said that the base's list is absent or empty: {}",
                said(&state)
            );
        }
    }
}
