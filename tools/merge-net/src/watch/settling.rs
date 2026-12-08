//! What a round found, settled beside the rounds after it: the search for
//! the merge that broke a test, the PR that lists a flaky one, the run
//! of a held test at main's newest head that may clear its hold, and a
//! Mac's comparison a merge's gate skipped.
//!
//! A round once waited for both before it ended, and every merge since
//! waited for the next round to begin. Since 9 November rounds spent 30 to
//! 110 minutes settling after their last test, and on 10 November the
//! round begun at 08:13 ran its tests to 09:02 and its searches, checks
//! and two quarantine PRs, one after another, to 10:31. A round now hands
//! them here and ends with its tests.
//!
//! Each job is kept on disk from the moment it's handed until it's done, so
//! a net restarted between rounds, as every switch that changes it does,
//! takes it up again; one that ends in an error stays there, and the next
//! round takes it up.
//!
//! Long because the queue, its lanes and how each kind of job settles
//! share one lock and one record on disk, so a job's rest, hold or end
//! can't be read apart from the queue that takes it up.

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::thread::Scope;
use std::time::Duration;

use serde_json::{Value, json};

use super::{
    Bad, Confirming, Marked, Outcome, SPLITS, World, ask_before_settling, attempt,
    attempt_confirming, breaks_at, clear_hold_of, failed_while_held, fixed_forward, last_failed,
    list_flaky_unless_mended, listed_on_main, lock, mark_failed_again, mark_of, pr_of, same_drv,
    search, searched, searches_in, settle, stands_unplaced, tell,
};
use crate::state::{Owed, Ran, State, now, short};

/// `job`, a test's run behind its round, from the base of `earlier`,
/// another for its test that hasn't ended: nothing has judged the test
/// since that base.
fn since(earlier: &Job, job: &Job) -> Job {
    match (earlier, job) {
        (
            Job::Trail { base, .. },
            Job::Trail {
                head, test, beside, ..
            },
        ) => Job::Trail {
            base: base.clone(),
            head: head.clone(),
            test: test.clone(),
            beside: beside.clone(),
        },
        _ => job.clone(),
    }
}

/// What came of offering a failure owed to its hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Offered {
    /// It stays on the list, to be offered at the hold's next write.
    Stays,
    /// It is written to its hold, or is no hold's any longer.
    Settled,
    /// It is given up, a day after it was first owed.
    GivenUp,
}

/// Something a round found that takes longer than its tests to settle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Job {
    /// Find the merge since `base` that broke `test`, which failed twice at
    /// `head`, hold switching on it and tell its owner.
    Search {
        base: String,
        head: String,
        test: String,
    },
    /// List `test`, which failed and then passed at `head`, as quarantined.
    Flaky {
        head: String,
        test: String,
        owner: Option<u64>,
    },
    /// Run `test`, which is held, at main's newest head `newest`,
    /// and clear the hold if it passes there. `head` is the round's, at
    /// which a held test that changed has run already.
    Forward {
        head: String,
        newest: String,
        test: String,
    },
    /// Run `test`, which runs long enough to go on behind its round
    /// (`trailing.rs`), at the round's `head`, and settle
    /// what it comes to as the round would. `base` is where the test
    /// last stood judged, and `beside` the round's tests, by which a
    /// flaky one's owner is read.
    Trail {
        base: String,
        head: String,
        test: String,
        beside: Vec<String>,
    },
    /// Compare a Mac's checks at `merge`, whose gate skipped it, as the
    /// `check` naming the merge's first parent (`macs.rs`), and tell its
    /// owner if it fails twice; handed at `since`, in seconds since the
    /// epoch.
    Mac {
        merge: String,
        check: String,
        since: u64,
    },
}

impl Job {
    fn test(&self) -> &str {
        match self {
            Self::Search { test, .. }
            | Self::Flaky { test, .. }
            | Self::Forward { test, .. }
            | Self::Trail { test, .. } => test,
            Self::Mac { check, .. } => check,
        }
    }

    fn head(&self) -> &str {
        match self {
            Self::Search { head, .. }
            | Self::Flaky { head, .. }
            | Self::Forward { head, .. }
            | Self::Trail { head, .. } => head,
            Self::Mac { merge, .. } => merge,
        }
    }

    pub(super) fn to_json(&self) -> Value {
        match self {
            Self::Search { base, head, test } => {
                json!({ "kind": "search", "base": base, "head": head, "test": test })
            }
            Self::Flaky { head, test, owner } => {
                json!({ "kind": "flaky", "head": head, "test": test, "owner": owner })
            }
            Self::Forward { head, newest, test } => {
                json!({ "kind": "forward", "head": head, "newest": newest, "test": test })
            }
            Self::Trail {
                base,
                head,
                test,
                beside,
            } => json!({
                "kind": "trail", "base": base, "head": head, "test": test, "beside": beside
            }),
            Self::Mac {
                merge,
                check,
                since,
            } => {
                json!({ "kind": "mac", "merge": merge, "test": check, "since": since })
            }
        }
    }

    fn from_json(kept: &Value) -> Option<Self> {
        let text = |key: &str| kept[key].as_str().map(str::to_owned);
        match kept["kind"].as_str()? {
            "search" => Some(Self::Search {
                base: text("base")?,
                head: text("head")?,
                test: text("test")?,
            }),
            "flaky" => Some(Self::Flaky {
                head: text("head")?,
                test: text("test")?,
                owner: kept["owner"].as_u64(),
            }),
            "forward" => Some(Self::Forward {
                head: text("head")?,
                newest: text("newest")?,
                test: text("test")?,
            }),
            "trail" => Some(Self::Trail {
                base: text("base")?,
                head: text("head")?,
                test: text("test")?,
                beside: kept["beside"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|name| name.as_str().map(str::to_owned))
                    .collect(),
            }),
            "mac" => Some(Self::Mac {
                merge: text("merge")?,
                check: text("test")?,
                since: kept["since"].as_u64().unwrap_or_else(now),
            }),
            _ => None,
        }
    }
}

/// How long a Mac's comparison no Mac takes is tried before it's told as
/// unrun: a day, since a Mac away overnight is usual, and its owner can
/// still compare it by hand.
const UNRUN: u64 = 24 * 60 * 60;

/// How long a failure owed to a hold is kept while git can't place its
/// head against the hold's mark: a day, past which a head that hasn't
/// reached main's line, as one of a branch since rewritten, won't.
const OWED_FOR: u64 = 24 * 60 * 60;

/// What next hands a held test's run at main's head, said where one
/// came to nothing: a round does at each test's end where main's head
/// isn't the one it began at, and not for a move it saw as it began.
const ROUND_HANDS: &str = "a round whose head isn't main's newest hands its run";

/// How long a Mac's comparison that compared nothing rests before it's
/// taken up again: as long as it has waited, from ten minutes to an hour.
/// A round can come a minute after the last, and each comparison holds a
/// lent builder for many minutes, so one rerun each round would spend
/// the builders on a Mac whose network is out all day.
const RESTS: (u64, u64) = (10 * 60, 60 * 60);

/// A failure owed to a test's hold that a head waits on.
struct Past {
    /// Where the test failed.
    head: String,
    /// Why git couldn't say whether the head comes before it, where it
    /// couldn't.
    unplaced: Option<String>,
}

impl Past {
    /// What is said of the head that waits on it.
    fn said(&self) -> String {
        let owed = format!("a failure at {} is owed to its hold", short(&self.head));
        match &self.unplaced {
            Some(why) => {
                format!("{owed}, and git doesn't say whether that comes before it: {why}")
            }
            None => owed,
        }
    }
}

/// How often a net leaving looks again whether the write it waits on only
/// builds or has ended.
const LOOK_AGAIN: Duration = Duration::from_millis(200);

/// Wait `LOOK_AGAIN` before a leaving net, or a write behind it, looks
/// again, parked rather than asleep. A timed park is a futex wait, so the
/// stall guard, which tells a hung net by every thread waiting on a lock,
/// reads a leave looking at a write that never ends as it read one blocked
/// on it, the quick look having ended. A leave that only slept would hide
/// that write, and one that blocked after a while would wait out a
/// Mac's comparison whole, the stall it exists to end.
fn look_again() {
    std::thread::park_timeout(LOOK_AGAIN);
}

/// How many searches waiting for room may ask main's newest head at once
/// whether it fixed their test.
pub(super) const ASKS: usize = 1;

/// What a worker does with the job it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lane {
    Search,
    /// Ask whether main's newest head fixed a search's test, while the
    /// searches have no room for it.
    Ask,
    List,
    Forward,
    /// Compare a Mac's checks a merge's gate skipped, one at a time, since
    /// one Mac takes them.
    Mac,
    /// Run a test behind its round, `trailing::AT_ONCE` at a time.
    Trail,
}

/// The jobs waiting and under way.
#[derive(Default)]
struct Queue {
    waiting: VecDeque<Job>,
    /// The tests of every job waiting or under way, one job a test.
    held: Vec<String>,
    /// The tests waiting whose search asked main's newest head already.
    asked: Vec<String>,
    searching: usize,
    asking: usize,
    /// The lanes under way that take one job at a time: lists, held
    /// tests' runs and a Mac's comparisons.
    alone: Vec<Lane>,
    /// The runs behind their rounds under way.
    trails: Vec<Job>,
    /// The job that takes the turn of each test whose run behind a
    /// round is under way, once that ends: a run behind a later round,
    /// or the search or list the run handed on. It is the job kept on
    /// disk for the test meanwhile.
    after: Vec<Job>,
    closing: bool,
}

impl Queue {
    /// The first job waiting that may start: up to `searches` searches,
    /// `ASKS` asks for searches left without room, one list at a time,
    /// since two lists' PRs change one file, and one held test's run at a
    /// time, however many are held.
    fn next(&mut self, searches: usize) -> Option<(Job, Lane)> {
        let (index, lane) = self.waiting.iter().enumerate().find_map(|(index, job)| {
            let lane = match job {
                Job::Flaky { .. } => self.free(Lane::List),
                Job::Forward { .. } => self.free(Lane::Forward),
                Job::Mac { .. } => self.free(Lane::Mac),
                Job::Trail { .. } => {
                    (self.trails.len() < super::trailing::AT_ONCE).then_some(Lane::Trail)
                }
                Job::Search { .. } if self.searching < searches => Some(Lane::Search),
                Job::Search { test, .. } => (self.asking < ASKS
                    && !self.asked.iter().any(|asked| asked == test))
                .then_some(Lane::Ask),
            };
            lane.map(|lane| (index, lane))
        })?;
        let job = self.waiting.remove(index)?;
        self.turn(lane, true);
        if lane == Lane::Trail {
            self.trails.push(job.clone());
        }
        Some((job, lane))
    }

    /// How many tests have a run behind a round that waits or goes.
    fn behind(&self) -> usize {
        let waits = |job: &&Job| matches!(job, Job::Trail { .. });
        self.trails.len() + self.waiting.iter().filter(waits).count()
    }

    /// `lane`, if it takes one job at a time and has none under way.
    fn free(&self, lane: Lane) -> Option<Lane> {
        (!self.alone.contains(&lane)).then_some(lane)
    }

    fn turn(&mut self, lane: Lane, starts: bool) {
        match (lane, starts) {
            (Lane::Search, true) => self.searching += 1,
            (Lane::Search, false) => self.searching -= 1,
            (Lane::Ask, true) => self.asking += 1,
            (Lane::Ask, false) => self.asking -= 1,
            // Counted by the runs kept in `trails`.
            (Lane::Trail, _) => {}
            (Lane::List | Lane::Forward | Lane::Mac, true) => self.alone.push(lane),
            (Lane::List | Lane::Forward | Lane::Mac, false) => {
                self.alone.retain(|under_way| *under_way != lane);
            }
        }
    }
}

/// Settles what rounds hand it, beside them, on workers of its own.
pub struct Settler<'a> {
    world: &'a dyn World,
    state: &'a State,
    queue: Mutex<Queue>,
    moved: Condvar,
    /// Taken by everything that writes the hold, one at a time.
    writing: Mutex<()>,
    /// Whether a net leaves, so a write not yet begun waits behind it.
    leaving: AtomicBool,
    first_error: Mutex<Option<String>>,
    /// Each failure of a held test owed to its hold (`owe`).
    unwritten: Mutex<Vec<Owed>>,
    /// Each failure owed that this build has said git can't place, a
    /// test and a head, so it is said once and not at every write.
    unplaced: Mutex<Vec<(String, String)>>,
    /// The line this build last said of each held test's run that came
    /// to nothing (`forward`), with the hold it was said of, so the
    /// same one isn't said each time its head is handed again. A line
    /// that says a run begins forgets it (`announce`): the run's end
    /// is then said whatever was said before.
    came_to_nothing: Mutex<BTreeMap<String, (Value, String)>>,
    /// Whether a test may run behind its round here (`trailing`).
    trailing: bool,
}

impl<'a> Settler<'a> {
    pub fn new(world: &'a dyn World, state: &'a State) -> Self {
        Self {
            world,
            state,
            queue: Mutex::default(),
            moved: Condvar::new(),
            writing: Mutex::new(()),
            leaving: AtomicBool::new(false),
            first_error: Mutex::new(None),
            unwritten: Mutex::new(state.unwritten()),
            unplaced: Mutex::default(),
            came_to_nothing: Mutex::default(),
            trailing: true,
        }
    }

    /// This settler, taking a test to run behind its round only where
    /// it `may`. A watch that runs one round and ends answers for that
    /// round's tests by how it exits, so it leaves none behind.
    #[must_use]
    pub fn trailing(mut self, may: bool) -> Self {
        self.trailing = may;
        self
    }

    /// Start the workers, one for each search and ask that may run, one for
    /// lists, one for held tests' runs, one for a Mac's comparisons and
    /// one for each test that may run behind its round, in `scope`,
    /// which ends once `close` lets them finish.
    pub fn start<'scope>(&'scope self, scope: &'scope Scope<'scope, '_>) {
        for _ in 0..=self.searches() + ASKS + 2 + super::trailing::AT_ONCE {
            scope.spawn(|| self.work());
        }
    }

    /// Let the workers end once every job handed is done.
    pub fn close(&self) {
        lock(&self.queue).closing = true;
        self.moved.notify_all();
    }

    /// End with `end` now, for a build installed after this one, rather than
    /// once every job handed is done: each is kept on disk, and the new build
    /// takes it up. On 10 November a watcher told at 21:32 that another build
    /// was installed tested nothing for 79 minutes, its search waiting on two
    /// 35-minute runs. `end` runs while nothing writes the hold, so none is
    /// left half written, and no job settled but still kept.
    ///
    /// It says when a write holds it and when it goes, since on 16 November
    /// a watcher told at 08:28 hung to 08:33, when it was restarted, and
    /// nothing showed whether a write held it or its own exit did.
    ///
    /// A write that only builds, before anything it decided lands, isn't
    /// waited on: its job is kept on disk, and the next build takes it up.
    /// A break's finding is written before its hold, so a job a net was
    /// stopped in between the two settles again in full rather than being
    /// dropped as held with nobody told. The
    /// guard on the write is held while `end` runs, so an `end` that
    /// returns, as a test's does, leaves the write stopped at its build only
    /// until the guard goes; the watch's own `end` exits.
    ///
    /// A write asked for once the leave waits goes behind it, as a worker's
    /// ending its job would otherwise take the hold each time the write it
    /// waits on lets go, and the leave, looking again only every
    /// `LOOK_AGAIN`, never would.
    pub fn leave<R>(&self, end: impl FnOnce() -> R) -> R {
        self.leaving.store(true, Ordering::SeqCst);
        let ended = self.leave_once_free(end);
        self.leaving.store(false, Ordering::SeqCst);
        ended
    }

    /// Whether a net leaves.
    pub fn leaving(&self) -> bool {
        self.leaving.load(Ordering::SeqCst)
    }

    /// End once nothing but a build writes the hold, as `leave` says.
    fn leave_once_free<R>(&self, end: impl FnOnce() -> R) -> R {
        let mut said = false;
        loop {
            let _writing = match self.writing.try_lock() {
                Ok(writing) => writing,
                Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
                Err(std::sync::TryLockError::WouldBlock) => {
                    if let Some(_building) = self.state.only_building() {
                        self.state.say(
                            "the write to the hold only builds, and nothing it decided has \
                             landed, so this leaves, and the next build takes its job up again",
                        );
                        return end();
                    }
                    if !said {
                        self.state
                            .say("leaving waits for a write to the hold, a settle's or a round's");
                        said = true;
                    }
                    look_again();
                    continue;
                }
            };
            self.state
                .say("nothing writes the hold now, so this leaves");
            return end();
        }
    }

    /// Run `during` while the workers wait for the queue, as a worker
    /// ending a job waits for it before letting the job go.
    #[cfg(test)]
    pub fn holding_the_queue<R>(&self, during: impl FnOnce() -> R) -> R {
        let _queue = lock(&self.queue);
        during()
    }

    /// The first error a job ended in, since the settler was made.
    pub fn error(&self) -> Option<String> {
        lock(&self.first_error).clone()
    }

    /// Whether a test may run behind its round here.
    pub fn leaves_behind(&self) -> bool {
        self.trailing
    }

    /// How many tests have a run behind a round that waits or goes.
    pub fn behind(&self) -> usize {
        lock(&self.queue).behind()
    }

    /// Whether a job for `test` is waiting or under way.
    pub fn holds(&self, test: &str) -> bool {
        lock(&self.queue).held.iter().any(|held| held == test)
    }

    /// Whether a job for `test` is held or kept on disk, as one resting
    /// is, so a round handing it again would write over its rest and day.
    pub fn keeps(&self, test: &str) -> bool {
        self.holds(test) || self.state.keeps_settling(test)
    }

    /// Whether a Mac's comparison `check` at `merge` was told to its owner
    /// and let go, as unrun, failed or fixed forward, so handing it again
    /// would start another day of tries, or tell it again.
    pub fn told(&self, check: &str, merge: &str) -> bool {
        ["mac-unrun", "failed", "fixed-forward"]
            .into_iter()
            .any(|kind| self.state.found(kind, check, merge))
    }

    /// Keep that `test`, held, failed again at `head`, for whatever
    /// writes the hold next to write there first (`pay`). A round that
    /// finds the write taken waits on no settle for it, and where a test
    /// last failed guards every clear of its hold: left unwritten, it let
    /// a run handed earlier, and taken up late at a head between the two,
    /// clear the hold with its pass. It is kept on disk too, so a net
    /// that leaves before the next write hands it to the build after.
    ///
    /// Answers whether it is owed from now: one owed already stays as
    /// it was, so what says it is kept says so once.
    pub fn owe(&self, test: &str, head: &str) -> bool {
        self.owe_since(test, head, now())
    }

    /// `owe`, for a failure first owed at `at`.
    pub(super) fn owe_since(&self, test: &str, head: &str, at: u64) -> bool {
        let mut unwritten = lock(&self.unwritten);
        if unwritten
            .iter()
            .any(|owed| owed.test == test && owed.head == head)
        {
            return false;
        }
        unwritten.push(Owed {
            test: test.to_owned(),
            head: head.to_owned(),
            at,
        });
        self.keep_owed(&unwritten);
        true
    }

    /// Write down that `test`, held, failed again at `head`, as the
    /// hold's writer (`mark_failed_again`). One whose head git can't
    /// place against the hold's mark is owed, wherever it was heard:
    /// until 7 December it stayed owed only where a settle held the
    /// write as a round or look heard it, and was written off where the
    /// write was free.
    ///
    /// One whose write fails is owed too, and tried by the hold's next
    /// write: heard while a settle wrote it stayed owed through such a
    /// failure, and heard with the write free it was kept nowhere.
    pub fn failed_again(&self, test: &str, head: &str) -> Result<(), String> {
        match mark_failed_again(self.world, self.state, test, head) {
            Ok(Marked::Written | Marked::Settled) => Ok(()),
            Ok(Marked::Unplaced(why)) => {
                self.owe(test, head);
                self.say_unplaced(test, head, &why);
                Ok(())
            }
            Err(why) => {
                self.owe(test, head);
                Err(why)
            }
        }
    }

    /// Clear the hold on `test` at `head` (`clear_hold_of`), as the
    /// hold's writer, unless a failure owed to it waits there
    /// (`owed_past`), which is said. What is owed guards every clear as
    /// what is written does: until 7 December only a run taken up late
    /// asked of it, so a round taken up again at an older head cleared
    /// the hold with its pass while the failure waited on git.
    pub fn clear(&self, test: &str, head: &str, how: &str) -> Result<(), String> {
        if let Some(past) = self.owed_past(test, head) {
            self.state.say(&format!(
                "the hold on {test} stands at {}, as {}",
                short(head),
                past.said()
            ));
            return Ok(());
        }
        clear_hold_of(self.world, self.state, test, head, how)
    }

    /// Say that `test`'s failure at `head` stays owed while git can't
    /// place it, and `why`, once in this build: said at every write,
    /// it would fill the log for the day it is kept.
    fn say_unplaced(&self, test: &str, head: &str, why: &str) {
        let mut said = lock(&self.unplaced);
        let owed = (test.to_owned(), head.to_owned());
        if said.contains(&owed) {
            return;
        }
        said.push(owed);
        self.state.say(&format!(
            "that {test} failed again at {} stays owed to its hold, since git doesn't say \
             whether that comes before where it last failed: {why}; each write of the hold \
             tries it again, for a day",
            short(head)
        ));
    }

    /// A failure owed to `test`'s hold that the head `at` comes before,
    /// or that git can't place it against: a run there would be spent,
    /// and a pass there clears nothing, once what is owed is written.
    fn owed_past(&self, test: &str, at: &str) -> Option<Past> {
        // The list is let go before git is asked.
        let heads: Vec<String> = lock(&self.unwritten)
            .iter()
            .filter(|owed| owed.test == test)
            .map(|owed| owed.head.clone())
            .collect();
        heads
            .into_iter()
            .find_map(|head| match self.world.before(at, &head) {
                Ok(true) => Some(Past {
                    head,
                    unplaced: None,
                }),
                Ok(false) => None,
                Err(why) => Some(Past {
                    head,
                    unplaced: Some(why),
                }),
            })
    }

    /// Offer each failure owed to its hold, as the hold's one writer,
    /// and keep those that stay owed (`offer`). The list is let go
    /// while each is offered: an offer asks git and writes the hold,
    /// and `owe` and a late run's ask waited on the list through each.
    /// The hold of one given up is asked of again (`ask_again`).
    fn pay(&self) {
        let offered: Vec<Owed> = lock(&self.unwritten).clone();
        let left: Vec<(&Owed, Offered)> = offered
            .iter()
            .map(|owed| (owed, self.offer(owed)))
            .filter(|(_, offered)| *offered != Offered::Stays)
            .collect();
        if left.is_empty() {
            return;
        }
        let mut unwritten = lock(&self.unwritten);
        unwritten.retain(|owed| !left.iter().any(|(left, _)| *left == owed));
        self.keep_owed(&unwritten);
        drop(unwritten);
        let mut asked: Vec<&str> = Vec::new();
        for (owed, offered) in &left {
            if *offered == Offered::GivenUp && !asked.contains(&owed.test.as_str()) {
                asked.push(&owed.test);
                self.ask_again(&owed.test);
            }
        }
    }

    /// Ask again whether `test`'s hold may clear, by a run at main's
    /// newest head, now that a failure owed to it was given up. While
    /// it was owed it held back every clear (`clear`), each answered as
    /// done: the round went on to its next head and the look to its
    /// next base, and the hold stood, on a test that passes, until a
    /// round next saw main move. One written to the hold needs no ask:
    /// it says where the test fails since, as a round's own write does.
    ///
    /// Where no run can be handed that is said, with why: a line that
    /// said the test runs, for a run then dropped, sent its reader to
    /// look for one.
    fn ask_again(&self, test: &str) {
        let Some(hold) = self.state.hold_of(test) else {
            return;
        };
        // Each such line points its reader at a run to come, a round's
        // or the job's in hand, so that run's end is said whatever was
        // said of the test's run before. Until 7 December only the line
        // for a job in hand forgot, and a round's run that ended as the
        // one before did ended with no word.
        let unasked_until = |why: &str, then: &str| {
            self.state.say(&format!(
                "the hold on {test} isn't asked of again now, though what was owed to it is \
                 given up, as {why}; {then}"
            ));
            self.forget(test);
        };
        let unasked = |why: &str| unasked_until(why, ROUND_HANDS);
        // Main's head as it was last fetched. This runs inside the
        // hold's write, and asked of the remote, a fetch that hung held
        // that write and every write waiting behind it.
        let Some(newest) = self.world.fetched() else {
            return unasked("main's head isn't known here yet");
        };
        // A round's run is let go by the failure still owed as this
        // one would be, so the reader isn't sent to wait for it.
        if let Some(past) = self.owed_past(test, &newest) {
            return unasked_until(
                &past.said(),
                "it is asked of again once that failure is given up, and needs no ask once \
                 it is written",
            );
        }
        // The run is let go where it builds what the test last failed
        // as, so a hold naming no head it failed at gives it nothing
        // to be told from.
        let Some(head) = last_failed(&hold) else {
            return unasked("its hold names no head its test failed at");
        };
        if self.holds(test) {
            return unasked("a job for the test is in hand already");
        }
        self.announce(
            test,
            &format!(
                "{test} runs at main's newest head, {}, as what was owed to its hold and \
                 held back its clear is given up",
                short(&newest)
            ),
        );
        self.hand(Job::Forward {
            head: head.to_owned(),
            newest,
            test: test.to_owned(),
        });
    }

    /// What came of offering `owed` to its hold. It stays owed where
    /// its write failed, which is said, and where git couldn't place its
    /// head against the hold's mark, which says nothing of whether the
    /// failure is the hold's: written off then, it left the mark where
    /// it was for good. One neither written nor placed in `OWED_FOR` is
    /// given up. Each is said as it leaves the list, written or not:
    /// kept with a line, it left with none.
    fn offer(&self, owed: &Owed) -> Offered {
        let Owed { test, head, at } = owed;
        let aged = now().saturating_sub(*at) >= OWED_FOR;
        let failed = format!("that {test} failed again at {}", short(head));
        let leaves = |how: &str, left: Offered| {
            self.state.say(&format!("{failed}{how}"));
            left
        };
        match mark_failed_again(self.world, self.state, test, head) {
            Ok(Marked::Written) => {
                leaves(", owed to its hold, is written to it now", Offered::Settled)
            }
            Ok(Marked::Settled) => leaves(
                " is owed to no hold now: none stands for the test, or its hold names that \
                 head or a later one",
                Offered::Settled,
            ),
            Ok(Marked::Unplaced(why)) if aged => leaves(
                &format!(
                    " is given up as owed to its hold, since git placed it against where \
                     the test last failed at no write in a day: {why}"
                ),
                Offered::GivenUp,
            ),
            Ok(Marked::Unplaced(why)) => {
                self.say_unplaced(test, head, &why);
                Offered::Stays
            }
            Err(why) if aged => leaves(
                &format!(
                    " is given up as owed to its hold, since its write still fails a day \
                     after it was first owed: {why}"
                ),
                Offered::GivenUp,
            ),
            Err(why) => {
                self.state
                    .say(&format!("{failed} stays unwritten to its hold: {why}"));
                Offered::Stays
            }
        }
    }

    /// Keep what is owed on disk, saying so where it can't be.
    fn keep_owed(&self, unwritten: &[Owed]) {
        if let Err(why) = self.state.set_unwritten(unwritten) {
            self.state.say(&format!(
                "what is owed the holds isn't kept for the build after this one: {why}"
            ));
        }
    }

    /// Run `write` while nothing else writes the hold, once what is owed
    /// the holds is written (`owe`).
    pub fn write<R>(&self, write: impl FnOnce() -> R) -> R {
        while self.leaving() {
            look_again();
        }
        let _writing = lock(&self.writing);
        self.state.writing(|| {
            self.pay();
            write()
        })
    }

    /// Run `write` unless a settle is writing the hold, for what a round
    /// only tidies and asks again at its next test or round. A settle can
    /// hold the write through its runs and a quarantine's landing, for half
    /// an hour or more: on 13 November #3972's revert was settled from
    /// 07:52 to 08:22, and earlier ones from 04:53 to 06:57, and every
    /// test of the round that ended meanwhile waited on it before the next
    /// could start, so a merge at 05:26 was found only at 07:56.
    pub fn write_unless_busy<R>(&self, write: impl FnOnce() -> R) -> Option<R> {
        if self.leaving() {
            return None;
        }
        let _writing = match self.writing.try_lock() {
            Ok(writing) => writing,
            Err(std::sync::TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return None,
        };
        Some(self.state.writing(|| {
            self.pay();
            write()
        }))
    }

    /// How many searches run side by side: what the room the net's count
    /// names, or the most of it the searches take, gives `SPLITS` merges
    /// a step each.
    fn searches(&self) -> usize {
        searches_in(self.state.at_once)
    }

    /// How many merges a search's next step tries: the room the net's count
    /// names, 24 at most, shared among the searches under way, and never
    /// fewer than
    /// `SPLITS`. With room for twelve, a search alone tries twelve merges a
    /// step, and leaves a thirteenth.
    fn splits(&self) -> usize {
        (searched(self.state.at_once) / lock(&self.queue).searching.max(1)).max(SPLITS)
    }

    /// Settle `job` beside the rounds, unless one for its test is held:
    /// then it is dropped, but for a held test's run at a newer head
    /// handed while the run before it still waits its turn
    /// (`hand_in_place`).
    ///
    /// A failed test that finds no room to search asks whether main's
    /// newest head fixed it first, rather than waiting to. On 8 November six
    /// tests failed at once at 06fc027e, and their searches ran one after
    /// another from 10:30 to past 15:00, though five of the six were fixed
    /// forward and each was found so within one search step. It asks on a
    /// worker here, not in the round handing it on: on 13 November the
    /// round at b7a81d60bf21 ran its tests to 08:02, then five failed tests
    /// at main's newest head one by one, and ended past 09:30.
    pub fn hand(&self, job: Job) {
        if self.holds(job.test()) {
            self.hand_in_place(job);
            return;
        }
        if let Err(why) = self.state.keep_settling(job.test(), &job.to_json()) {
            self.failed(why);
        }
        let mut queue = lock(&self.queue);
        if queue.held.iter().any(|held| held == job.test()) {
            return;
        }
        queue.held.push(job.test().to_owned());
        queue.waiting.push_back(job);
        drop(queue);
        self.moved.notify_all();
    }

    /// Put `job`, a held test's run, in the place of the run of its
    /// test that still waits its turn, where it names a newer head, so
    /// the turn runs at the newest head handed. One held test's run
    /// goes at a time, and a pass waits on its hold's write, half an
    /// hour or more behind a settle: until 7 December the run handed
    /// for another held test meanwhile, at the head that fixed it, was
    /// dropped behind the one that waited, which then ran at the older
    /// head, and a round hands a head once. A run under way is left
    /// be, as is any other job.
    ///
    /// Nothing orders the hands: a round, the quick look and a hold's
    /// write each read main's head themselves and hand on a thread of
    /// their own, so the run handed last can name the older head. Git
    /// is asked which is newer, and a run at the same head, at an
    /// older one, or at one git can't place leaves the one that waits.
    ///
    /// Git is asked with the queue let go, so no worker waits on it,
    /// and another hand may take the run's place meanwhile. The run
    /// found waiting then is asked of in its turn, so of hands that
    /// cross the newest is the one left waiting, whichever came first.
    fn hand_in_place(&self, job: Job) {
        let Job::Forward { newest, test, .. } = &job else {
            return;
        };
        let waits_at = |queue: &Queue| {
            queue.waiting.iter().find_map(|waits| match waits {
                Job::Forward {
                    test: waiting,
                    newest: at,
                    ..
                } if waiting == test => Some(at.clone()),
                _ => None,
            })
        };
        let mut found = waits_at(&lock(&self.queue));
        while let Some(was) = found {
            match self.world.before(&was, newest) {
                Ok(true) => {}
                Ok(false) => return,
                Err(why) => {
                    self.state.say(&format!(
                        "{test}'s run that waits stays at {}, as git doesn't say whether {} \
                         comes after it: {why}",
                        short(&was),
                        short(newest)
                    ));
                    return;
                }
            }
            let mut queue = lock(&self.queue);
            found = waits_at(&queue);
            // Taken up meanwhile, or its place taken by another hand:
            // only the run git was asked of goes, and one found in its
            // place is asked of next.
            if found.as_ref() != Some(&was) {
                continue;
            }
            let waits = queue.waiting.iter_mut().find(
                |waits| matches!(waits, Job::Forward { test: waiting, .. } if waiting == test),
            );
            let Some(waits) = waits else {
                return;
            };
            // Kept while the queue is held, so no worker takes the run up,
            // and lets its job go, between this and its place in the queue.
            if let Err(why) = self.state.keep_settling(test, &job.to_json()) {
                self.failed(why);
            }
            self.state.say(&format!(
                "{test}'s run, which waits its turn, goes at {}, handed since",
                short(newest)
            ));
            *waits = job;
            return;
        }
    }

    /// Hand `job`, a test's run behind its round (`trailing.rs`):
    /// whether it was taken, so that the round leaves the test to it.
    /// One job a test is kept. Where a run behind an earlier round
    /// still waits its turn, this one takes its place, and where one is
    /// under way, this one goes once it ends: either way from the
    /// earlier one's base, since nothing has judged the test since, and
    /// its job is the one kept on disk from now, so a net restarted
    /// meanwhile runs the test at the newest head handed. Any other
    /// job kept for the test refuses this one, and the round runs the
    /// test itself, as it did before; so does a settler that takes no
    /// test behind its round (`trailing`), and one that holds as many
    /// tests' runs as go behind a round at once, for a test it holds
    /// no run of: with no place, the test would end later behind its
    /// round than in it.
    pub fn trail(&self, job: Job) -> bool {
        if !self.trailing {
            return false;
        }
        let test = job.test().to_owned();
        let same = |other: &Job| matches!(other, Job::Trail { .. }) && other.test() == test;
        let mut queue = lock(&self.queue);
        let waits = queue.waiting.iter().position(&same);
        let behind = queue.after.iter().position(|next| next.test() == test);
        let under_way = queue.trails.iter().find(|run| same(run)).cloned();
        let job = match (waits, behind, under_way) {
            (Some(at), ..) => {
                let next = since(&queue.waiting[at], &job);
                queue.waiting[at] = next.clone();
                next
            }
            // The search or list a run handed on is another job kept
            // for the test, as one a round handed is.
            (None, Some(at), _) if !same(&queue.after[at]) => return false,
            (None, Some(at), _) => {
                let next = since(&queue.after[at], &job);
                queue.after[at] = next.clone();
                next
            }
            (None, None, Some(under_way)) => {
                let next = since(&under_way, &job);
                queue.after.push(next.clone());
                next
            }
            (None, None, None) if queue.held.contains(&test) => return false,
            (None, None, None) => {
                // A run no builder took is kept though nothing holds
                // its test until a round takes it up, and one that ends
                // so between a round's taking up and its hand is this
                // one's earlier run all the same.
                let kept = self.kept_behind(&test);
                if kept.is_none() && queue.behind() >= super::trailing::AT_ONCE {
                    return false;
                }
                let job = match kept {
                    Some(kept) => since(&kept, &job),
                    None => job,
                };
                queue.held.push(test.clone());
                queue.waiting.push_back(job.clone());
                job
            }
        };
        // Kept while the queue is held, so no worker takes the run up,
        // and lets its job go, between this and its place in the queue.
        if let Err(why) = self.state.keep_settling(&test, &job.to_json()) {
            self.failed(why);
        }
        drop(queue);
        self.moved.notify_all();
        true
    }

    /// Let go of the job of `test`'s run behind its round, which ended,
    /// unless a run behind a later round waits for it to: the job kept
    /// on disk is that one's already. The queue is held meanwhile, so
    /// no such run is handed between the look and the letting go.
    pub(super) fn trailed(&self, test: &str) -> Result<(), String> {
        let queue = lock(&self.queue);
        if queue.after.iter().any(|next| next.test() == test) {
            return Ok(());
        }
        self.state.settled(test)
    }

    /// Let go of the job of `test`'s run behind its round, which passed
    /// at `head`. A run behind a later round that waits for it goes
    /// from `head` and not from the earlier base: the test is judged
    /// there, so a break after it is searched for no further back.
    pub(super) fn passed_behind(&self, test: &str, head: &str) -> Result<(), String> {
        let mut queue = lock(&self.queue);
        let Some(next) = queue.after.iter_mut().find(|next| next.test() == test) else {
            return self.state.settled(test);
        };
        if let Job::Trail { base, .. } = next {
            head.clone_into(base);
        }
        self.state.keep_settling(test, &next.to_json())
    }

    /// Hand on `job`, the search or the list `test`'s run behind its
    /// round came to, in that run's place: it takes its turn as the
    /// run ends, on the lane for its kind, so a search goes within the
    /// searches' bound and one list's PR lands at a time, as for a
    /// round's own. Where a run behind a later round waits for this
    /// one to end, nothing is handed on: that run goes from this one's
    /// base, and what the test comes to at the newer head is settled.
    pub(super) fn hand_on(&self, job: Job) -> Result<(), String> {
        let mut queue = lock(&self.queue);
        if queue.after.iter().any(|next| next.test() == job.test()) {
            return Ok(());
        }
        self.state.keep_settling(job.test(), &job.to_json())?;
        queue.after.push(job);
        Ok(())
    }

    /// Whether a run of `test` behind a round waits, goes, or follows
    /// one that goes.
    pub fn trails(&self, test: &str) -> bool {
        let same = |job: &Job| matches!(job, Job::Trail { .. }) && job.test() == test;
        let queue = lock(&self.queue);
        queue.waiting.iter().any(same)
            || queue.trails.iter().any(same)
            || queue.after.iter().any(same)
    }

    /// The run of `test` behind a round that is kept on disk, if one is.
    fn kept_behind(&self, test: &str) -> Option<Job> {
        let kept = self.state.settling();
        kept.iter()
            .filter_map(Job::from_json)
            .find(|kept| matches!(kept, Job::Trail { .. }) && kept.test() == test)
    }

    /// Take up the jobs kept on disk that aren't held: those a restart cut
    /// short, and those that ended in an error.
    pub fn take_up(&self) {
        for kept in self.state.settling() {
            let Some(job) = Job::from_json(&kept) else {
                continue;
            };
            // A rest is at most `RESTS.1`, so one ending further off was
            // set before the clock stepped back, and is due rather than
            // left to rest, untried and untold, for as far as it stepped.
            if kept["after"]
                .as_u64()
                .is_some_and(|after| after > now() && after <= now() + RESTS.1)
            {
                continue;
            }
            // A held net starts no run behind a round (`trailing.rs`),
            // so its job waits on disk, and isn't said taken up at each
            // round the hold outlasts.
            if matches!(job, Job::Trail { .. }) && self.world.held().is_some() {
                continue;
            }
            let mut queue = lock(&self.queue);
            if queue.held.iter().any(|held| held == job.test()) {
                continue;
            }
            self.announce(job.test(), &format!("taking up {} again", job.test()));
            queue.held.push(job.test().to_owned());
            queue.waiting.push_back(job);
        }
        self.moved.notify_all();
    }

    fn work(&self) {
        let mut queue = lock(&self.queue);
        loop {
            if let Some((job, lane)) = queue.next(self.searches()) {
                drop(queue);
                let fixed = lane == Lane::Ask && self.ask(&job);
                let done = if lane == Lane::Ask && fixed {
                    self.let_go(job.test(), || Ok(()))
                } else if lane == Lane::Ask {
                    Ok(())
                } else {
                    self.run(&job)
                };
                queue = lock(&self.queue);
                queue.turn(lane, false);
                if lane == Lane::Ask && !fixed {
                    // Still broken, so it waits its turn to search, first
                    // in line as it was.
                    queue.asked.push(job.test().to_owned());
                    queue.waiting.push_front(job);
                    self.moved.notify_all();
                    continue;
                }
                queue.held.retain(|held| held != job.test());
                queue.asked.retain(|asked| asked != job.test());
                queue.trails.retain(|run| run.test() != job.test());
                // A run behind a later round, handed while this one
                // went, or what this one handed on, takes its turn now.
                if let Some(at) = queue
                    .after
                    .iter()
                    .position(|next| next.test() == job.test())
                {
                    let next = queue.after.remove(at);
                    queue.held.push(next.test().to_owned());
                    queue.waiting.push_back(next);
                }
                if let Err(why) = done {
                    self.failed(why);
                }
                self.moved.notify_all();
                continue;
            }
            if queue.closing && queue.waiting.is_empty() {
                return;
            }
            queue = self
                .moved
                .wait(queue)
                .unwrap_or_else(std::sync::PoisonError::into_inner);
        }
    }

    /// Settle `job`. A test whose turn comes asks again whether it's left
    /// be, since the jobs before it can take an hour: on 9 November main
    /// listed launcher tests at 09:22 that had been waiting since 08:06
    /// behind other searches, each decided to be searched as it failed.
    fn run(&self, job: &Job) -> Result<(), String> {
        let (world, state) = (self.world, self.state);
        if let Job::Forward { head, newest, test } = job {
            return self.forward(head, newest, test);
        }
        if let Job::Mac {
            merge,
            check,
            since,
        } = job
        {
            return self.mac(merge, check, *since);
        }
        if let Job::Trail {
            base,
            head,
            test,
            beside,
        } = job
        {
            return super::trailing::run(self, (world, state), (base, head), test, beside);
        }
        if listed_on_main(world, job.head(), job.test()) || self.held_for(job.test()) {
            return self.let_go(job.test(), || Ok(()));
        }
        match job {
            Job::Search { base, head, test } => {
                let found = search(world, state, base, head, test, &|| self.splits())?;
                if let Some(found) = &found {
                    ask_before_settling(world, state, head, found);
                }
                self.let_go(test, || match found {
                    Some(found) => settle(world, state, base, head, found),
                    None => Ok(()),
                })
            }
            Job::Forward { .. } | Job::Mac { .. } | Job::Trail { .. } => Ok(()),
            Job::Flaky { head, test, owner } => {
                let listed = if state.found("flaky", test, head)
                    || world.quarantined(head).iter().any(|kept| kept == test)
                {
                    Ok(())
                } else {
                    list_flaky_unless_mended(world, state, head, test, *owner)
                };
                self.let_go(test, || listed)
            }
        }
    }

    /// Write what `test`'s job settled, then let the job go in the same
    /// write, since a net leaving waits only for the write. On 14 November
    /// a net left the moment its settle listed shows-then-rests, before
    /// letting the search go, and the next build searched the test again,
    /// ten VM runs. A job whose write fails is kept, to be taken up again.
    fn let_go(&self, test: &str, write: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
        self.write(|| {
            write()?;
            self.state.settled(test)
        })
    }

    /// Run `test` at `newest` and clear the hold if it passes there, unless
    /// the hold no longer names it, or `newest` builds the very derivation
    /// the test last failed as: at the head its hold names (`last_failed`),
    /// which for a hold the quick look made isn't the round's `head`, or
    /// at the round's for a hold that names none. One that fails there
    /// again has that written to its hold, so the next head that builds
    /// it the same isn't run.
    ///
    /// Only a pass lets its job go inside the hold's write (`let_go`),
    /// which clears the hold. A run let go unrun, or one that came to
    /// neither a pass nor a failure, has nothing to write, and lets its
    /// job go at once: until 7 December each waited on the write, half
    /// an hour or more behind a settle, and the run handed at a later
    /// head meanwhile, a fix forward's among them, was dropped behind
    /// its job, with nothing to hand it again that round. A net that
    /// leaves before the job is let go takes it up again, and lets it
    /// go as it did.
    fn forward(&self, head: &str, newest: &str, test: &str) -> Result<(), String> {
        let (world, state) = (self.world, self.state);
        // What is owed the holds is written before this one's is read,
        // where the write is free: read first, a run taken up late spent
        // a whole run whose pass was then refused. Where a settle
        // writes, this run's own write at its end pays first instead.
        self.write_unless_busy(|| ());
        let Some(hold) = state.hold_of(test) else {
            // A round can clear the hold while its run waits, a job a
            // restart cut short among them, which is said to be taken
            // up again.
            state.say(&format!(
                "{test}'s run at {} is let go unrun, as no hold on it stands now",
                short(newest)
            ));
            return self.state.settled(test);
        };
        // A run handed before a later round wrote where the test failed
        // since is taken up at a head from before that one, where a pass
        // clears nothing and a failure is written nowhere. Git is asked
        // first, which costs no evaluation, and the run let go is said:
        // while it waited no other was handed for its test.
        match breaks_at(world, &hold, newest) {
            Ok(true) => {}
            Ok(false) => {
                self.say_came_to_nothing(
                    &hold,
                    format!(
                        "{test}'s run at {} is let go unrun, as its hold says it failed at {} \
                         since",
                        short(newest),
                        short(mark_of(&hold).unwrap_or_default())
                    ),
                );
                return self.state.settled(test);
            }
            Err(why) => {
                self.say_came_to_nothing(&hold, stands_unplaced(&hold, newest, &why));
                return self.state.settled(test);
            }
        }
        // What is owed the hold and couldn't be paid above, a settle
        // writing, is kept in memory all the same.
        if let Some(past) = self.owed_past(test, newest) {
            self.say_came_to_nothing(
                &hold,
                format!(
                    "{test}'s run at {} is let go unrun, as {}",
                    short(newest),
                    past.said()
                ),
            );
            return self.state.settled(test);
        }
        // A failure owed to the hold is where its test last failed,
        // though the hold doesn't say so until a write: a head that
        // builds the test as that one does would run it, two VM runs a
        // head for as long as a settle writes, to hear what the run
        // before said.
        let owed = self.owed_at(test);
        if let Some(like) = owed
            .iter()
            .find(|owed| *owed == newest || same_drv(world, newest, owed, test))
        {
            self.say_came_to_nothing(
                &hold,
                format!(
                    "{test}'s run at {} is let go unrun, as {} builds it as {} does, where \
                     it failed and its hold is owed that",
                    short(newest),
                    short(newest),
                    short(like)
                ),
            );
            return self.state.settled(test);
        }
        // Each way the run ends without a pass or a failure is said: a
        // hold asked of again (`ask_again`) is said to run, and a run
        // let go with no word sent its reader to look for one. Each is
        // said once for a head: a hold that stands is handed its run by
        // every round whose head isn't main's, one taken up again among
        // them, and most heads build a test as the one before did.
        let failed_at = last_failed(&hold).unwrap_or(head);
        let at = short(newest);
        if newest == failed_at {
            self.say_came_to_nothing(
                &hold,
                format!("{test}'s run at {at} is let go unrun, as {at} is where it last failed"),
            );
            return self.state.settled(test);
        }
        if same_drv(world, newest, failed_at, test) {
            self.say_came_to_nothing(
                &hold,
                format!(
                    "{test}'s run at {at} is let go unrun, as {at} builds it as {} does, \
                     where it last failed",
                    short(failed_at)
                ),
            );
            return self.state.settled(test);
        }
        let unsettled = match attempt(world, state, newest, test) {
            Outcome::Passed => return self.let_go(test, || self.passed(test, newest)),
            Outcome::Failed => return self.failed_at_newest(test, newest),
            Outcome::Flaky => "it failed there and then passed",
            Outcome::Unsent => "no builder took it",
            Outcome::Stalled => "it was stopped twice before it ended",
        };
        // A stall or a failure and a pass is read back from the record
        // when the head is handed again, with nothing run. The line
        // speaks for this run alone: a round may have cleared the hold
        // while it waited.
        self.say_came_to_nothing(
            &hold,
            format!(
                "{test}'s run at {at} came to neither a pass nor a failure, as {unsettled}, \
                 so it changes nothing of its hold; {ROUND_HANDS} again"
            ),
        );
        self.state.settled(test)
    }

    /// Keep that `test`, held, failed at `newest`, and let its job go.
    /// The failure is written to the hold, or owed where the write is
    /// taken or the net leaves, as a round's is (`failed_while_held`).
    /// Until 7 December the run waited for the write, half an hour or
    /// more behind a settle, with its failure kept nowhere but its job:
    /// a round's pass at an older head could take the write first and
    /// clear the hold, and a net that left meanwhile owed nothing. One
    /// whose write fails keeps its job, to be taken up again.
    ///
    /// The job is let go outside the hold's write, as each run that
    /// ends without a pass is (`forward`): what it settled is written
    /// by then or owed, which a net that leaves keeps on disk. A head
    /// that builds the test as the one owed does is let go unrun by
    /// what is owed.
    ///
    /// A round can clear the hold while the run goes: nothing is owed
    /// then, which is said, since the run was said to begin.
    fn failed_at_newest(&self, test: &str, newest: &str) -> Result<(), String> {
        if self.state.hold_of(test).is_none() {
            self.state.say(&format!(
                "{test} failed at {}, which is written nowhere, as no hold on it stands now",
                short(newest)
            ));
        }
        failed_while_held(self.state, self, test, newest)?;
        self.state.settled(test)
    }

    /// The heads `test`'s hold is owed a failure at, oldest owed first.
    fn owed_at(&self, test: &str) -> Vec<String> {
        lock(&self.unwritten)
            .iter()
            .filter(|owed| owed.test == test)
            .map(|owed| owed.head.clone())
            .collect()
    }

    /// Clear the hold on `test`, whose run at `newest` passed, as the
    /// hold's writer. A pass that clears nothing says so: the hold as it
    /// stands at the write may be gone, or say the test failed since, a
    /// round having written it while the run went, and `clear` leaves
    /// either with no word.
    fn passed(&self, test: &str, newest: &str) -> Result<(), String> {
        let at = short(newest);
        match self.state.hold_of(test) {
            None => self.state.say(&format!(
                "{test} passed at {at}, which clears nothing, as no hold on it stands now"
            )),
            Some(hold) if matches!(breaks_at(self.world, &hold, newest), Ok(false)) => {
                self.state.say(&format!(
                    "{test} passed at {at}, which clears nothing, as its hold says it failed \
                     at {} since",
                    short(mark_of(&hold).unwrap_or_default())
                ));
            }
            Some(_) => {}
        }
        let passes = format!("passes at main's newest head {at}");
        self.clear(test, newest, &passes)
    }

    /// Say `line` of a run of `hold`'s test, unless it is what this
    /// build last said of a run of that test that came to nothing, and
    /// said of this same hold: one made after it is another break.
    fn say_came_to_nothing(&self, hold: &Value, line: String) {
        let test = hold["test"].as_str().unwrap_or_default();
        let last = (hold.clone(), line);
        let mut said = lock(&self.came_to_nothing);
        if said.get(test) == Some(&last) {
            return;
        }
        self.state.say(&last.1);
        said.insert(test.to_owned(), last);
    }

    /// Say `line`, which says a run of `test` begins, and forget what
    /// was last said of one that came to nothing: said to begin and
    /// then let go with no word, it sent its reader to look for a run.
    fn announce(&self, test: &str, line: &str) {
        self.state.say(line);
        self.forget(test);
    }

    /// Forget what was last said of a run of `test` that came to
    /// nothing, so the next such line is said.
    fn forget(&self, test: &str) {
        lock(&self.came_to_nothing).remove(test);
    }

    /// Compare a Mac's checks at `merge` as `check`, and tell the merge's
    /// owner if they fail twice there, holding no switch: no run at a later
    /// head can say a comparison at `merge` passes, so nothing would clear
    /// a hold on it. One no Mac took, or that compared nothing
    /// (`UNCOMPARED`), is kept, and a round after its rest takes it up
    /// again, until it was handed `UNRUN` ago: then it's told as a finding
    /// naming its PR, and let go. One a builder took that stalled twice is
    /// told the same way at once, since it compared nothing either.
    fn mac(&self, merge: &str, check: &str, since: u64) -> Result<(), String> {
        let (world, state) = (self.world, self.state);
        // A held net starts nothing, so a rested comparison taken up while
        // it's held rests again rather than being sent. Its day is moved on
        // by the rest, so a long hold doesn't use it up and leave one
        // unsent try after it told as a day with no Mac.
        if let Some(held) = world.held() {
            state.say(&format!(
                "{check} at {} waits while the net is held: {}",
                short(merge),
                held.why
            ));
            let since = since.saturating_add(RESTS.0).min(now());
            return rest(state, merge, check, since, RESTS.0);
        }
        // The merge has landed, so a run confirming a failure or a stall
        // can wait out a rest, outside whatever outage the first fell in.
        let before = state.runs(merge, check).len();
        let outcome = attempt_confirming(world, state, merge, check, Confirming::AfterARest);
        // A first failure or stall this attempt saw rests for the run that
        // confirms it even past the day, which a run of two hours begun
        // late in it can end in: told then, a failure would go untold as
        // one and a stall be told as no Mac comparing it.
        let confirms = state.runs(merge, check).len() > before;
        // A failure a Mac saw before the runs that compared nothing is the
        // owner's to read, so the finding names its log.
        let failed = state
            .runs(merge, check)
            .contains(&Ran::Failed)
            .then(|| state.log(merge, check, 1).display().to_string());
        match outcome {
            Outcome::Unsent if !confirms && now().saturating_sub(since) >= UNRUN => {
                state.say(&format!(
                    "no Mac compared {check} at {} in a day: told, and let go",
                    short(merge)
                ));
                // A Mac that took it once and stopped unfinished did
                // compare something, so cadence says so rather than that
                // no Mac compared it, naming the log the stall wrote: each
                // run appends to the log of the failures before it, plus
                // one. Named, the budget keeps it for the owner to read.
                let runs = state.runs(merge, check);
                let stalled = runs.iter().position(|ran| *ran == Ran::Stalled).map(|at| {
                    let failures = runs[..at].iter().filter(|ran| **ran == Ran::Failed).count();
                    let run = u32::try_from(failures + 1).unwrap_or(u32::MAX);
                    state.log(merge, check, run).display().to_string()
                });
                let unrun = json!({
                    "kind": "mac-unrun", "test": check, "commit": merge,
                    "owner_pr": pr_of(&world.subject(merge)), "since": since, "at": now(),
                    "failed_log": failed,
                    "stalled_once": stalled.is_some(),
                    "log": stalled,
                });
                self.let_go(check, || state.find(&unrun).map(|_| ()))
            }
            Outcome::Unsent => {
                let after = now().saturating_sub(since).clamp(RESTS.0, RESTS.1);
                let ran = state.runs(merge, check);
                let why = match ran.last() {
                    Some(Ran::Failed) => "a Mac failed it once, and the run that confirms it",
                    Some(Ran::Stalled) => "it stalled once on a Mac, and the next run",
                    _ => "no Mac compared it, and it",
                };
                state.say(&format!(
                    "{check} at {}: {why} is tried in {} min",
                    short(merge),
                    after / 60
                ));
                rest(state, merge, check, since, after)
            }
            Outcome::Failed => {
                let found = Bad {
                    commit: merge.to_owned(),
                    pr: pr_of(&world.subject(merge)),
                    test: check.to_owned(),
                    log: state.log(merge, check, 2).display().to_string(),
                };
                let before = world.parent(merge)?;
                state.say(&format!(
                    "{check} failed twice on a Mac at {}: whoever merged it fixes it forward \
                     or reverts it, and the net reverts and holds nothing",
                    short(merge)
                ));
                self.let_go(check, || tell(world, state, &found, &before, merge))
            }
            // One a builder took that stalled twice compared nothing, so
            // it's told to its owner as one no Mac compared, which cadence
            // tells, rather than let go as if it had passed, unchecked and
            // unsaid.
            Outcome::Stalled => {
                state.say(&format!(
                    "{check} at {} stalled twice on a Mac: told, and let go",
                    short(merge)
                ));
                // Each run appends to the log of the failures before it,
                // plus one, so the last stall's is one past the failure,
                // if any; named, the budget keeps it for the owner to read.
                let stalled = state.log(merge, check, if failed.is_some() { 2 } else { 1 });
                let unrun = json!({
                    "kind": "mac-unrun", "test": check, "commit": merge, "stalled": true,
                    "owner_pr": pr_of(&world.subject(merge)), "since": since, "at": now(),
                    "failed_log": failed, "log": stalled.display().to_string(),
                });
                self.let_go(check, || state.find(&unrun).map(|_| ()))
            }
            Outcome::Passed | Outcome::Flaky => self.let_go(check, || Ok(())),
        }
    }

    /// Whether main's newest head fixed `job`'s test. An error here is
    /// asked again beside the search's first step, so it's left to that.
    fn ask(&self, job: &Job) -> bool {
        let Job::Search { head, test, .. } = job else {
            return false;
        };
        fixed_forward(self.world, self.state, head, test, None) == Ok(true)
    }

    /// Whether a hold is on `test` already, so its job has nothing left to
    /// settle. A hold a build from before 7 December left mid-revert
    /// settles again: that build told the break only once its revert
    /// landed, so nothing was said of it yet.
    pub(super) fn held_for(&self, test: &str) -> bool {
        self.state
            .hold_of(test)
            .is_some_and(|hold| hold["reverting"] != true)
    }

    fn failed(&self, why: String) {
        self.state.say(&why);
        lock(&self.first_error).get_or_insert(why);
    }
}

/// Keep a Mac's comparison of `merge` as `check`, handed `since`, to be
/// taken up again `secs` from now.
fn rest(state: &State, merge: &str, check: &str, since: u64, secs: u64) -> Result<(), String> {
    let mut kept = Job::Mac {
        merge: merge.to_owned(),
        check: check.to_owned(),
        since,
    }
    .to_json();
    kept["after"] = json!(now() + secs);
    state.keep_settling(check, &kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    // `/proc` is Linux's alone, and a Mac's dev shell builds merge-net too.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_net_leaving_reads_to_the_stall_guard_as_waiting_on_a_lock() {
        // What `/proc` says, in 10 reads 50 ms apart, that the thread
        // `during` runs on waits in, before `after` lets it end.
        fn waits_of(during: impl FnOnce() + Send + 'static, after: impl FnOnce()) -> Vec<String> {
            let (tell, told) = std::sync::mpsc::channel();
            let running = std::thread::spawn(move || {
                let own = std::fs::read_link("/proc/thread-self")
                    .ok()
                    .and_then(|link| {
                        link.file_name()
                            .map(|tid| tid.to_string_lossy().into_owned())
                    });
                tell.send(own).unwrap();
                during();
            });
            let own = told.recv().unwrap().expect("the thread has no id");
            let mut seen = Vec::new();
            for _ in 0..10 {
                std::thread::sleep(Duration::from_millis(50));
                seen.extend(std::fs::read_to_string(format!("/proc/self/task/{own}/wchan")).ok());
            }
            after();
            running.join().unwrap();
            seen
        }
        // The kernel's own words for a lock vary, so a thread blocked on
        // one shows what they are here.
        let lock = std::sync::Arc::new(Mutex::new(()));
        let held = lock.lock().unwrap();
        let waiting = std::sync::Arc::clone(&lock);
        let blocking = waits_of(move || drop(waiting.lock().unwrap()), || drop(held));
        assert!(
            blocking.iter().any(|wait| crate::stall::on_a_lock(wait)),
            "a thread blocked on a lock isn't read as on one: {blocking:?}"
        );
        // The round rests between rounds in a sleep, which must never read
        // as a lock, or the guard would abort a net at rest.
        let resting = waits_of(|| std::thread::sleep(Duration::from_millis(600)), || {});
        assert!(
            !resting.iter().any(|wait| crate::stall::on_a_lock(wait)),
            "a net resting between rounds reads as on a lock: {resting:?}"
        );
        let leaving = waits_of(
            || {
                for _ in 0..5 {
                    look_again();
                }
            },
            || {},
        );
        assert!(
            leaving.iter().any(|wait| crate::stall::on_a_lock(wait))
                && !leaving.iter().any(|wait| wait.contains("sleep")),
            "a leave looking again reads as resting, so a net hung on its write \
             would never be aborted: {leaving:?}"
        );
    }

    #[test]
    fn a_search_with_no_room_is_asked_once_and_then_waits() {
        // At twelve, four search; at three, the count a machine with less
        // room says, one does.
        for (room, searches) in [(crate::watch::AT_ONCE, 4), (3, 1)] {
            assert_eq!(searches_in(room), searches, "searches with room for {room}");
            a_search_past(searches);
        }
    }

    /// One search more than `searches` is asked once, then waits its turn.
    fn a_search_past(searches: usize) {
        let mut queue = Queue {
            waiting: (0..=searches)
                .map(|n| Job::Search {
                    base: "s".into(),
                    head: "h".into(),
                    test: format!("vm-{n}"),
                })
                .collect(),
            ..Queue::default()
        };
        for _ in 0..searches {
            let lane = queue.next(searches).map(|(_, lane)| lane);
            assert_eq!(lane, Some(Lane::Search), "a search with room didn't start");
        }
        let (asked, lane) = queue
            .next(searches)
            .expect("a search with no room wasn't asked");
        assert_eq!(lane, Lane::Ask, "a search with no room took another lane");
        queue.turn(lane, false);
        queue.asked.push(asked.test().to_owned());
        queue.waiting.push_front(asked);
        assert!(
            queue.next(searches).is_none(),
            "a search asked already was asked again before its turn"
        );
        queue.turn(Lane::Search, false);
        let lane = queue
            .next(searches)
            .map(|(job, lane)| (job.test().to_owned(), lane));
        assert_eq!(
            lane,
            Some((format!("vm-{searches}"), Lane::Search)),
            "the search asked didn't search first once a search ended"
        );
    }
}
