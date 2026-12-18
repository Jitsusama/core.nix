//! Whether a check that fails at a head of main passes at a main after
//! it, asked before its merge is searched for and before each step of
//! the search.
//!
//! A search is worth its builds only while the check is still red on
//! the main that sessions merge onto. On 17 December
//! mycelium-tests-pass-in-dev failed twice at 275f9c1ffebf at 22:00,
//! and its search waited for room until 23:40, four minutes after the
//! check had passed at 0ba4c52a30ae in the round then under way. The
//! search read no such pass: it asked by a build of its own at main's
//! newest head, 34 minutes long on that machine, beside a first step
//! of builds at older merges. And it asked once, so an answer that no
//! builder took the run, or that the check still failed, stood for
//! every step after it.
//!
//! So a pass the net keeps at a later main is read first, at no
//! build: at main as last fetched, the head the quick look ran at and
//! the heads of the rounds under way and before it. Then the check is
//! built at main's newest head, before the search and before each
//! step of it, anew whenever main has moved to a head that builds the
//! check otherwise. Where it passes, the span is kept as broken and
//! mended with both its ends, the main the failing round compared
//! with and the main the check passes at, and no merge is sought in
//! it: what broke a check already mended is left unnamed.

use std::sync::Mutex;

use serde_json::{Value, json};

use super::{Outcome, World, attempt_together, lock, same_drv, told_fixed};
use crate::state::{Ran, State, now, short};

/// A check failing at a head of main, asked whether a main after it
/// mends it.
pub(super) struct Tip<'a> {
    world: &'a dyn World,
    state: &'a State,
    /// The main the failing round compared with.
    base: &'a str,
    /// The main the check failed twice at.
    head: &'a str,
    test: &'a str,
    asked: Mutex<Asked>,
}

/// What the asks so far came to.
#[derive(Default)]
struct Asked {
    /// Main's newest head the check last failed twice at: a head that
    /// builds it the same fails it the same, and isn't built.
    failed: Option<String>,
    /// What the last ask answered.
    last: Option<Result<bool, String>>,
}

impl<'a> Tip<'a> {
    pub(super) fn new(
        world: &'a dyn World,
        state: &'a State,
        (base, head): (&'a str, &'a str),
        test: &'a str,
    ) -> Self {
        Self {
            world,
            state,
            base,
            head,
            test,
            asked: Mutex::default(),
        }
    }

    /// Whether a main after the head mends the check, or shows it
    /// flaky, which is said and kept as it is found, so that nothing
    /// more is searched for it.
    pub(super) fn mended(&self) -> Result<bool, String> {
        let answer = self.ask();
        lock(&self.asked).last = Some(answer.clone());
        answer
    }

    /// What the last ask answered: not mended where none was made.
    pub(super) fn last(&self) -> Result<bool, String> {
        lock(&self.asked).last.clone().unwrap_or(Ok(false))
    }

    fn ask(&self) -> Result<bool, String> {
        let (world, state, test) = (self.world, self.state, self.test);
        if let Some(later) = self.passed_since() {
            return self.told(&later, Outcome::Passed);
        }
        let newest = world.head()?;
        let failed = lock(&self.asked).failed.clone();
        let unmoved = [Some(self.head), failed.as_deref()]
            .into_iter()
            .flatten()
            .any(|at| at == newest || same_drv(world, &newest, at, test));
        if unmoved {
            return Ok(false);
        }
        let outcome = state.building(|| attempt_together(world, state, &newest, test));
        if outcome == Outcome::Failed {
            lock(&self.asked).failed = Some(newest.clone());
        }
        self.told(&newest, outcome)
    }

    /// A main after the head at which the net keeps a pass of the
    /// check and no failure, the newest it knows of first. Git places
    /// each on main's line; one it can't place is passed over.
    fn passed_since(&self) -> Option<String> {
        let (world, state) = (self.world, self.state);
        let (compared, seen) = state.heads();
        let known = [
            world.fetched(),
            state.quick(),
            state.under_way(),
            seen,
            compared,
        ];
        known.into_iter().flatten().find(|at| {
            let runs = state.runs(at, self.test);
            at.as_str() != self.head
                && runs.contains(&Ran::Passed)
                && !runs.contains(&Ran::Failed)
                && world.before(self.head, at) == Ok(true)
        })
    }

    /// Say and keep what the check came to at `later`, a main after
    /// the head: mended where it passed; flaky where it failed one
    /// run and passed another (`told_fixed`); nothing where it failed
    /// twice or no builder took it.
    fn told(&self, later: &str, outcome: Outcome) -> Result<bool, String> {
        let (world, state, test) = (self.world, self.state, self.test);
        if outcome != Outcome::Passed {
            return told_fixed(world, state, self.head, later, test, None, outcome);
        }
        state.find(&json!({
            "kind": "fixed-forward", "test": test, "commit": self.head,
            "owner_pr": Value::Null, "since": self.base, "fixed_at": later,
            "breaker": "unsought", "at": now(),
        }))?;
        state.say(&format!(
            "no merge is searched for and nothing is held for {test}: it fails at {} and \
             passes at {}, a main after it, so it was broken and mended between {} and {}, \
             and what broke it is left unsought; a branch cut from {} or after has the mend",
            short(self.head),
            short(later),
            short(self.base),
            short(later),
            short(later)
        ));
        Ok(true)
    }
}
