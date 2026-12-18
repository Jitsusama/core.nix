//! The newest head that is green, said in a line of its own.
//!
//! A round's pass is said of the tests it ran. A test that runs long
//! goes on behind its round (`watch/trailing.rs`), so the round's line
//! names a head whose tests have not all ended: on 14 December the
//! round at ddd4b600 passed with tests behind it, its line was read as
//! the head being green and passed on as the commit to cut from, and
//! vm-desktop-looks then failed there twice. The state's `passed` is
//! no such word either: it is the head the next round compares with,
//! which a round that failed sets too.
//!
//! A round runs only the tests its head moved, so what a head is
//! reaches back past its own round. A head is green once
//!
//! - its round passed;
//! - each test handed to run behind that round passed there, on its
//!   first run or its second, or failed where main keeps it out, as a
//!   round's own tests do;
//! - each test still running behind an earlier round, which this
//!   head's round didn't run, has passed there: its result there is
//!   its result here;
//! - no test is broken that this head's round didn't run: one that
//!   failed or stalled twice, in a round or behind one, or no longer
//!   evaluates, and hasn't passed since; one of which nothing was
//!   heard, below; or one a hold stands on. A stall makes no hold and
//!   a failure makes one only once its search settles, so what broke
//!   is kept here as it is heard.
//!
//! The net says a head green then, once, and keeps it in `green.json`
//! with what it still waits on and what is broken. A head that can't
//! become green is said not to be, once, with why. A green never moves
//! back to an older head: a head that goes green lets go of every head
//! before it.
//!
//! What can't be known is left unsaid. A run no builder took is run
//! again at its head by the next round, unless that round's head
//! moves the test; then, as with a run still waiting when a later
//! round begins, it takes that round's head, so the earlier head hears
//! nothing of it and is never said green. A head after it whose round didn't
//! run that test waits until the test is heard at a head between the
//! two. The newest `KEPT` heads are waited on; a test still unheard
//! at a head let go, and at each head after it, is kept with what is
//! broken, as is a test no builder took in its round, so a head
//! begun later knows of it.
//!
//! A test that broke is forgotten once it passes at that head or a
//! later one, in a round or behind one, is kept out by main at the
//! head of a round that passes there or is no longer a check there:
//! a pass at an older head, whose run ended late, forgets nothing.
//! A break at an older head than one whose round has since passed
//! the test is said and not kept. Only a head a round began at is
//! told of here, so a head with no wait was let go: by a green,
//! whose head judged each test still running there itself, or as
//! the oldest of `KEPT`, which keeps each as unheard.
//!
//! All of this rests on each round comparing with the head before
//! it, which every round that ended does (`watch/handed.rs`). Until
//! 18 December a round that failed with a folder's gate unpassed
//! kept its base, so the next head built the base's tests and not
//! that head's; a file a build of then left may hold such a head,
//! off the chain, and what passed there mends no break and judges
//! no test for a later head (`Wait::chain`).
//!
//! What is kept is said, never obeyed: no hold or search reads it,
//! and a round reads it once, where no round was handed what is
//! broken here (`left_red`). So a file that can't be read or written
//! costs a line in the log and no round. One that isn't there yet,
//! or can't be read, is
//! begun again from the runs behind rounds and the searches the
//! settler still keeps and the holds that stand, which is said of
//! one unread; what had broken with no hold made is forgotten with
//! it. What can't be written is kept in memory until a write lands,
//! and a green isn't said before it.
//!
//! One net writes the file. Two that overlap as one hands over to the
//! other may each write it, and the later write stands.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::state::{State, short};

/// How many heads are waited on. A round takes about an hour and no
/// test runs eight rounds behind one.
const KEPT: usize = 8;

/// What a write that failed left unkept, by the state's folder, with
/// the greens not yet said for it.
type Unkept = BTreeMap<PathBuf, (Kept, Vec<String>)>;

/// One read, change and write of `green.json` at a time: a round and
/// each run behind one end on threads of their own. It holds what
/// couldn't be written, which the next change begins from: the file
/// is older, and a break it never held would be lost.
static WRITING: Mutex<Unkept> = Mutex::new(BTreeMap::new());

/// How a test handed to run behind a round ended there, where it
/// broke nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Came {
    /// It passed, on its first run or its second.
    Passed,
    /// It failed twice where main lists it as quarantined, which fails
    /// no round either.
    KeptOut,
}

/// How a test broke at a head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Broke {
    /// It failed twice.
    Failed,
    /// It was stopped twice before it ended.
    Stalled,
    /// It no longer evaluates, so no round runs it.
    Unread,
}

impl Broke {
    fn word(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Stalled => "stalled",
            Self::Unread => "unread",
        }
    }
}

/// A test of which nothing was heard at its head, as `Broken::how`
/// keeps it.
const UNHEARD: &str = "unheard";

/// What a line that says a head green holds after the head.
const GREEN: &str = " is green: ";

/// The same at a head no later one was compared with: a pass heard
/// there after the head is let go mends nothing.
const ASIDE: &str = "aside";

/// What became of a test kept as `how`, at `head` or, with none, at
/// the head the line is about.
fn told(how: &str, head: Option<&str>) -> String {
    let head = head.map(short);
    match (how, head) {
        (UNHEARD | ASIDE, Some(head)) => format!("nothing was heard of it at {head}"),
        (UNHEARD | ASIDE, None) => "nothing was heard of it there".to_owned(),
        ("unread", Some(head)) => format!("no longer evaluates at {head}"),
        ("unread", None) => "no longer evaluates there".to_owned(),
        (how, Some(head)) => format!("{how} twice at {head}"),
        (how, None) => format!("{how} there twice"),
    }
}

/// A head a round began at.
#[derive(Default)]
struct Wait {
    head: String,
    /// Every test handed to run behind its round.
    behind: Vec<String>,
    /// Those of them with no result at the head yet.
    left: Vec<String>,
    /// Those of them that failed where main keeps them out.
    kept_out: Vec<String>,
    /// The tests its round ran itself that an earlier head handed
    /// behind its own: judged here, whatever they come to there.
    own: Vec<String>,
    /// Whether its round has passed.
    round: bool,
    /// Whether its round ended with the next comparing against this
    /// head: only then does a result here mend a break or judge a
    /// test for a later head.
    chain: bool,
    /// Whether it can no longer become green, which was said.
    dead: bool,
}

impl Wait {
    /// Whether this head judged `test` itself, in its round or behind
    /// it.
    fn ran(&self, test: &str) -> bool {
        self.behind.iter().chain(&self.own).any(|ran| ran == test)
    }

    /// Whether `test` has its result at this head, for the heads
    /// after it: it ran in a round that passed, or behind one and was
    /// heard of, and the next round compared with this head.
    fn judged(&self, test: &str) -> bool {
        self.chain && self.ran(test) && !self.left.iter().any(|left| left == test)
    }

    /// The tests behind its round with a result here.
    fn heard(&self) -> Vec<String> {
        let heard = |test: &&String| !self.left.contains(test);
        self.behind.iter().filter(heard).cloned().collect()
    }
}

/// A test that failed or stalled twice at a head and hasn't passed
/// since.
struct Broken {
    test: String,
    head: String,
    how: String,
}

/// What `green.json` holds.
#[derive(Default)]
struct Kept {
    green: Option<String>,
    /// Oldest first.
    waits: Vec<Wait>,
    broken: Vec<Broken>,
}

impl Kept {
    /// What the net waits on where it kept nothing: each run behind
    /// a round the settler still keeps, at its head. Their heads come
    /// in the settler's order, which is by test; none of them had a
    /// round heard of here, so none is said green. A test the settler
    /// still searches for failed twice at its head, and has no hold
    /// until the search settles, so it is kept as broken there; as is
    /// a test a hold stands on, at the head it last failed at or,
    /// where the hold names none, at the merge it blames, since a
    /// run at main's newer head may clear the hold mid-round.
    fn begun(state: &State) -> Self {
        let mut kept = Self::default();
        let mut broken: Vec<Broken> = Vec::new();
        let mut failed = |test: &str, head: &str| {
            if !broken.iter().any(|broken| broken.test == test) {
                broken.push(Broken {
                    test: test.to_owned(),
                    head: head.to_owned(),
                    how: Broke::Failed.word().to_owned(),
                });
            }
        };
        for hold in state.holds() {
            let at = ["fails_at", "failed_at", "head", "bad"];
            let at = at.iter().find_map(|key| hold[*key].as_str());
            if let (Some(test), Some(head)) = (hold["test"].as_str(), at) {
                failed(test, head);
            }
        }
        for job in state.settling() {
            let (Some(head), Some(test)) = (job["head"].as_str(), job["test"].as_str()) else {
                continue;
            };
            if job["kind"] == "search" {
                failed(test, head);
            }
            if job["kind"] != "trail" {
                continue;
            }
            let at = kept.at(head);
            kept.waits[at].behind.push(test.to_owned());
            kept.waits[at].left.push(test.to_owned());
        }
        kept.broken = broken;
        kept
    }

    /// Where `head`'s wait is, made as the newest where there is none.
    fn at(&mut self, head: &str) -> usize {
        if let Some(at) = self.waits.iter().position(|wait| wait.head == head) {
            return at;
        }
        self.waits.push(Wait {
            head: head.to_owned(),
            ..Wait::default()
        });
        self.waits.len() - 1
    }

    /// Whether `one` came after `other`, as the heads were first
    /// heard of. A head no longer waited on is older than each that
    /// is; where `other` is such a head nothing tells, and it is
    /// taken to be the older, which forgets nothing.
    fn after(&self, one: &str, other: &str) -> bool {
        let at = |head: &str| self.waits.iter().position(|wait| wait.head == head);
        if one == other {
            return false;
        }
        match (at(one), at(other)) {
            (Some(one), Some(other)) => one > other,
            (None, Some(_)) => false,
            (_, None) => true,
        }
    }

    /// The tests behind the round at `at` that ended there and didn't
    /// break: one that broke has its result there too, which is no
    /// pass for the round's end to mend by.
    fn ended(&self, at: usize) -> Vec<String> {
        let wait = &self.waits[at];
        let broke = |test: &String| {
            let here = |broken: &Broken| &broken.test == test && broken.head == wait.head;
            self.broken.iter().any(here)
        };
        let heard = wait.heard().into_iter();
        heard.filter(|test| !broke(test)).collect()
    }

    /// Keep `test` as unheard at `head`, as `how`. An entry of an
    /// earlier head moves to this one: the later run is the later
    /// word, and a pass heard at the earlier head says nothing of
    /// it. A break stands against a head off the chain, whose run
    /// judges nothing.
    fn unheard(&mut self, test: &str, head: &str, how: &str) {
        let Some(at) = self.broken.iter().position(|broken| broken.test == test) else {
            self.broken.push(Broken {
                test: test.to_owned(),
                head: head.to_owned(),
                how: how.to_owned(),
            });
            return;
        };
        let unsure = [UNHEARD, ASIDE].contains(&self.broken[at].how.as_str());
        if (unsure || how == UNHEARD) && self.after(head, &self.broken[at].head) {
            head.clone_into(&mut self.broken[at].head);
            how.clone_into(&mut self.broken[at].how);
        }
    }

    /// Forget each broken test that `mended` names, by what was heard
    /// at `head`: one that broke at a later head stays broken.
    fn forget(&mut self, head: &str, mended: &dyn Fn(&str) -> bool) {
        let stays = |broken: &Broken| !mended(&broken.test) || self.after(&broken.head, head);
        let stays: Vec<bool> = self.broken.iter().map(stays).collect();
        let mut stays = stays.into_iter();
        self.broken.retain(|_| stays.next().unwrap_or(true));
    }

    /// The tests still running behind rounds before the one at `at`
    /// that its own head didn't judge, and that no head between the
    /// two has judged since: a run that took a later round's head is
    /// heard of there.
    fn before(&self, at: usize) -> Vec<String> {
        let mut still = Vec::new();
        for (from, wait) in self.waits[..at].iter().enumerate() {
            for test in &wait.left {
                let since = self.waits[from + 1..at]
                    .iter()
                    .any(|wait| wait.judged(test));
                if !since && !self.waits[at].ran(test) && !still.contains(test) {
                    still.push(test.clone());
                }
            }
        }
        still
    }

    /// `test` broke as `how` at the head waited on at `at`, which is
    /// said once, as it is of each later head whose round passed
    /// without the test, up to the first that ran it: what it comes
    /// to there is the later word. The break is kept unless a later
    /// head has the test's result already.
    fn breaks(&mut self, at: usize, test: &str, how: Broke) -> Vec<String> {
        let head = self.waits[at].head.clone();
        let newer = |broken: &Broken| broken.test == test && self.after(&broken.head, &head);
        let since = self.waits[at + 1..].iter().any(|later| later.judged(test));
        if !since && !self.broken.iter().any(newer) {
            self.broken.retain(|broken| broken.test != test);
            self.broken.push(Broken {
                test: test.to_owned(),
                head: head.clone(),
                how: how.word().to_owned(),
            });
        }
        let mut said = Vec::new();
        let wait = &mut self.waits[at];
        wait.left.retain(|left| left != test);
        if !wait.dead {
            wait.dead = true;
            let told = told(how.word(), None);
            said.push(format!("{} isn't green: {test} {told}", short(&head)));
        }
        let later = self.waits[at + 1..].iter_mut();
        for later in later.take_while(|later| !(later.chain && later.ran(test))) {
            if later.round && !later.dead {
                later.dead = true;
                said.push(format!(
                    "{} isn't green: {test} {}, and its round didn't run it",
                    short(&later.head),
                    told(how.word(), Some(&head))
                ));
            }
        }
        said
    }

    /// Say the newest head green whose round passed and that waits on
    /// nothing, at its own head or before it, and let go of it and of
    /// every head before it.
    fn settle(&mut self) -> Option<String> {
        let ready = |wait: &Wait| wait.round && !wait.dead && wait.left.is_empty();
        let at = (0..self.waits.len())
            .rev()
            .find(|at| ready(&self.waits[*at]) && self.before(*at).is_empty())?;
        let wait = &self.waits[at];
        // A round begun again at the green head says nothing twice.
        if self.green.as_deref() == Some(wait.head.as_str()) {
            self.waits.drain(..=at);
            return None;
        }
        let passed: Vec<&str> = wait.behind.iter().map(String::as_str).collect();
        let passed: Vec<&str> = passed
            .into_iter()
            .filter(|test| !wait.kept_out.iter().any(|kept| kept == test))
            .collect();
        let mut line = format!("{} is green: its round passed", short(&wait.head));
        if wait.behind.is_empty() {
            line += ", and nothing ran behind it";
        }
        if !passed.is_empty() {
            line += ", and what ran long behind it passed there too: ";
            line += &passed.join(", ");
        }
        if !wait.kept_out.is_empty() {
            line += "; failed there twice, and kept out by main: ";
            line += &wait.kept_out.join(", ");
        }
        self.green = Some(wait.head.clone());
        self.waits.drain(..=at);
        Some(line)
    }

    /// Wait on the newest `KEPT` heads alone. A head let go with a
    /// test still to end there takes with it each later head that
    /// waited on that test, which is said: those before the first
    /// head that ran it, since a head is freed only by one between it
    /// and the head it waits on. Where no later head has judged the
    /// test it is kept as unheard, for the heads begun after this.
    fn trim(&mut self) -> Vec<String> {
        let mut said = Vec::new();
        while self.waits.len() > KEPT {
            let old = self.waits.remove(0);
            let since = |test: &String| self.waits.iter().any(|wait| wait.judged(test));
            let unheard: Vec<&String> = old.left.iter().filter(|test| !since(test)).collect();
            let unheard: Vec<String> = unheard.into_iter().cloned().collect();
            for test in &unheard {
                self.unheard(test, &old.head, if old.chain { UNHEARD } else { ASIDE });
            }
            let ran = |wait: &Wait, test: &String| wait.chain && wait.ran(test);
            let ran = |test: &String| self.waits.iter().position(|wait| ran(wait, test));
            let newest = self.waits.len() - 1;
            let until = old.left.iter();
            let until = until.map(|test| (test, ran(test).unwrap_or(self.waits.len())));
            let until: Vec<(&String, usize)> = until.collect();
            for (at, wait) in self.waits.iter_mut().enumerate() {
                let lost = until.iter().filter(|(_, until)| at < *until);
                let lost: Vec<&str> = lost.map(|(test, _)| test.as_str()).collect();
                // The newest head's round still runs and may yet run
                // the test: its pass reads what is kept as unheard.
                if wait.dead || lost.is_empty() || (at == newest && !wait.round) {
                    continue;
                }
                wait.dead = true;
                said.push(format!(
                    "{} isn't said green: its round didn't run {}, of which nothing was heard \
                     from behind the round at {}",
                    short(&wait.head),
                    lost.join(", "),
                    short(&old.head)
                ));
            }
        }
        said
    }
}

fn path(state: &State) -> PathBuf {
    state.root.join("green.json")
}

fn writing() -> MutexGuard<'static, Unkept> {
    WRITING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The tests a hold stands on.
fn held(state: &State) -> Vec<String> {
    let holds = state.holds();
    let tests = holds.iter().filter_map(|hold| hold["test"].as_str());
    tests.map(str::to_owned).collect()
}

/// Read what is kept, change it, say the lines the change gives and
/// write it. What can't be read is begun again; what can't be written
/// is said, and kept here for the next change. Neither stops what
/// called this.
fn change(state: &State, change: impl FnOnce(&mut Kept) -> Vec<String>) {
    let mut one = writing();
    let (mut kept, unsaid) = match (one.remove(&state.root), Kept::read(state)) {
        (Some(unkept), _) => unkept,
        (None, Ok(Some(kept))) => (kept, Vec::new()),
        (None, Ok(None)) => (Kept::begun(state), Vec::new()),
        (None, Err(why)) => {
            state.say(&format!(
                "green.json can't be read, so what the net kept of its green head is begun \
                 again from the runs it still keeps behind rounds: {why}"
            ));
            (Kept::begun(state), Vec::new())
        }
    };
    let was = kept.green.clone();
    let mut said = unsaid;
    said.extend(change(&mut kept));
    said.extend(kept.trim());
    // A head green but for a count over its figure is never said
    // green bare (`watch/over.rs`).
    let moved = |green: &String| was.as_ref() != Some(green);
    if let Some(green) = kept.green.clone().filter(moved) {
        let says = |line: &&mut String| line.starts_with(short(&green)) && line.contains(GREEN);
        for line in said.iter_mut().filter(says) {
            *line = crate::watch::over::beside(state, &green, std::mem::take(line));
        }
    }
    // A green is said only once it is kept: one said and lost would
    // be said again, or stand beside a break the file never held.
    let written = kept.write(state);
    let (greens, rest): (Vec<String>, Vec<String>) = said
        .into_iter()
        .partition(|line| written.is_err() && line.contains(GREEN));
    for line in rest {
        state.say(&line);
    }
    if let Err(why) = written {
        state.say(&format!(
            "green.json can't be written, so what the net just said of a head is kept in \
             memory alone until a write lands: {why}"
        ));
        one.insert(state.root.clone(), (kept, greens));
    }
}

/// A round begins at `head` with `behind` handed to run behind it:
/// they may end before the round does, so they are waited on from
/// here, and the head takes its place after those heard of before
/// it. A round begun again at the head, as after a restart cut
/// it, adds what is new to what the head waits on; a test with a
/// result there already keeps it.
pub fn handed(state: &State, head: &str, behind: &[String]) {
    change(state, |kept| {
        let at = kept.at(head);
        let wait = &mut kept.waits[at];
        for test in behind {
            if !wait.behind.contains(test) {
                wait.behind.push(test.clone());
                wait.left.push(test.clone());
            }
        }
        wait.round = false;
        Vec::new()
    });
}

/// `test` broke at `head`, in its round or behind it. The head is not
/// green, and neither is a later head whose round passed without
/// running the test. A head let go is said not to be green and the
/// break kept only where the test was kept as unheard there: a green
/// let go of the others, whose head judged the test itself.
pub fn broke(state: &State, head: &str, test: &str, how: Broke) {
    change(state, |kept| {
        if let Some(at) = kept.waits.iter().position(|wait| wait.head == head) {
            return kept.breaks(at, test, how);
        }
        let unheard = |broken: &&mut Broken| broken.test == test && broken.head == head;
        if let Some(broken) = kept.broken.iter_mut().find(unheard) {
            how.word().clone_into(&mut broken.how);
        }
        let told = told(how.word(), None);
        vec![format!("{} isn't green: {test} {told}", short(head))]
    });
}

/// A round begins at `head`, where `tests` no longer evaluate: no
/// round runs them, so the head is not green, nor a later one until
/// they run again.
pub fn unread(state: &State, head: &str, tests: &[String]) {
    change(state, |kept| {
        let at = kept.at(head);
        let breaks = tests
            .iter()
            .map(|test| kept.breaks(at, test, Broke::Unread));
        breaks.collect::<Vec<_>>().concat()
    });
}

/// `test` ended as `came` at `head`, behind its round. A result that
/// comes before the hand names its test, as one read from the record
/// of a round begun again, is the test's result there all the same.
pub fn heard(state: &State, head: &str, test: &str, came: Came) {
    change(state, |kept| {
        // Before the head's round ends nothing tells whether the next
        // compares with it; the round's end mends by what was heard.
        // A head let go is mended of what was kept as unheard there.
        // Only a pass mends: of a failure main keeps out, the list at
        // the next head whose round passes is asked.
        match kept.waits.iter().find(|wait| wait.head == head) {
            _ if came != Came::Passed => {}
            Some(wait) if wait.chain => kept.forget(head, &|broken| broken == test),
            Some(_) => {}
            None => kept.broken.retain(|broken| {
                broken.test != test || broken.head != head || broken.how != UNHEARD
            }),
        }
        if let Some(wait) = kept.waits.iter_mut().find(|wait| wait.head == head) {
            if !wait.behind.iter().any(|behind| behind == test) {
                wait.behind.push(test.to_owned());
            }
            wait.left.retain(|left| left != test);
            let listed = wait.kept_out.iter().any(|kept_out| kept_out == test);
            if came == Came::KeptOut && !listed {
                wait.kept_out.push(test.to_owned());
            }
        }
        kept.settle().into_iter().collect()
    });
}

/// The round at `head` passed, having run `ran` itself with `behind`
/// handed to run behind it. `gone` gives, of the tests it is asked
/// of, those kept out by main at the head or no check there, which
/// can't be broken there; it may ask a builder, so it is asked once,
/// of what is broken that the round didn't run, before the file is
/// held for the change.
pub fn passed_round(
    state: &State,
    head: &str,
    (behind, ran): (&[String], &[String]),
    gone: &dyn Fn(&[String]) -> Vec<String>,
) {
    let in_round = |test: &str| ran.iter().any(|ran| ran == test);
    let asked = broken(state).into_iter().filter(|test| !in_round(test));
    let asked: Vec<String> = asked.collect();
    let gone = if asked.is_empty() {
        Vec::new()
    } else {
        gone(&asked)
    };
    let gone = |test: &str| gone.iter().any(|gone| gone == test);
    change(state, |kept| {
        let at = kept.at(head);
        kept.waits[at].chain = true;
        let ended = kept.ended(at);
        let ended = |test: &str| ended.iter().any(|ended| ended == test);
        kept.forget(head, &|broken| {
            in_round(broken) || gone(broken) || ended(broken)
        });
        if kept.waits[at].dead {
            return Vec::new();
        }
        let before: Vec<&String> = kept.waits[..at]
            .iter()
            .flat_map(|wait| &wait.behind)
            .collect();
        let own: Vec<String> = ran
            .iter()
            .filter(|ran| before.contains(ran))
            .cloned()
            .collect();
        let wait = &mut kept.waits[at];
        for test in behind {
            if !wait.behind.contains(test) {
                wait.behind.push(test.clone());
                wait.left.push(test.clone());
            }
        }
        wait.own = own;
        wait.round = true;
        let mut unmoved: Vec<String> = Vec::new();
        let unrun = |test: &str| !wait.ran(test) && !in_round(test);
        for broken in kept.broken.iter().filter(|broken| unrun(&broken.test)) {
            let told = told(&broken.how, Some(&broken.head));
            unmoved.push(format!("{} ({told})", broken.test));
        }
        let broke = |test: &String| kept.broken.iter().any(|broken| &broken.test == test);
        for test in held(state) {
            if unrun(&test) && !broke(&test) {
                unmoved.push(format!("{test} (a hold stands on it)"));
            }
        }
        if !unmoved.is_empty() {
            wait.dead = true;
            return vec![format!(
                "{} isn't green: its round passed without running what is broken and hasn't \
                 passed since: {}",
                short(head),
                unmoved.join(", ")
            )];
        }
        let still = kept.before(at);
        if !still.is_empty() {
            return vec![format!(
                "{} isn't said green before these, which its round didn't run and which run \
                 behind rounds before it, end there: {}",
                short(head),
                still.join(", ")
            )];
        }
        kept.settle().into_iter().collect()
    });
}

/// The tests kept as broken, for `passed_round` to ask after.
fn broken(state: &State) -> Vec<String> {
    let one = writing();
    let tests = |kept: &Kept| -> Vec<String> {
        let tests = kept.broken.iter().map(|broken| broken.test.clone());
        tests.collect()
    };
    match one.get(&state.root) {
        Some((kept, _)) => tests(kept),
        None => tests(&Kept::read(state).ok().flatten().unwrap_or_default()),
    }
}

/// The round at `head` failed, which the round says of each test. Of
/// its tests `passed` did, which mends each that was broken, and no
/// builder took `unsent`: the next round compares with this head, and
/// until it has run them at its own they are kept as unheard.
pub fn failed_round(state: &State, head: &str, (passed, unsent): (&[String], &[String])) {
    ended_red(state, head, (passed, unsent), "its round failed");
}

/// The round at `head` ended with nothing failed and `unsent` taken
/// by no builder, `passed` having passed. Its head is the next
/// round's base as a failed round's is, and it isn't green: the
/// next round runs them at its own.
pub fn unsent_round(state: &State, head: &str, (passed, unsent): (&[String], &[String])) {
    let tests = unsent.join(", ");
    let why = format!("no builder took {tests} in its round, so the next round runs each");
    ended_red(state, head, (passed, unsent), &why);
}

/// A round ended at `head` that didn't pass, for `why`, as its
/// line says where nothing said the head not green before.
fn ended_red(state: &State, head: &str, (passed, unsent): (&[String], &[String]), why: &str) {
    change(state, |kept| {
        let at = kept.at(head);
        kept.waits[at].chain = true;
        let ended = kept.ended(at);
        let mended = |test: &str| passed.iter().chain(&ended).any(|passed| passed == test);
        kept.forget(head, &mended);
        for test in unsent {
            kept.unheard(test, head, UNHEARD);
        }
        if kept.waits[at].dead {
            return Vec::new();
        }
        kept.waits[at].dead = true;
        vec![format!("{} isn't green: {why}", short(head))]
    });
}

/// The newest head kept as green, for `status`, which only reads:
/// a file that doesn't read is said to who asked, and the net's log
/// keeps the net's own word of it.
pub fn newest(state: &State) -> Option<String> {
    let _one = writing();
    match Kept::read(state) {
        Ok(kept) => kept.and_then(|kept| kept.green),
        Err(why) => {
            eprintln!("merge-net: green.json can't be read: {why}");
            None
        }
    }
}

mod file;
pub use file::left_red;
#[cfg(test)]
mod tests;
