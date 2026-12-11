//! Waiting on what another thread or process does, by what is waited
//! for and never by a time sized to the machine. The guard's count and
//! its measure run at idle priority, and the package's own build runs
//! every case at it: on a builder with more to run than cores such a
//! thread has waited past thirty seconds for a turn, so a wait that
//! gives up after ten fails with nothing wrong.

use std::time::{Duration, Instant};

/// How long a wait goes on before it is taken as hung. No host's pace:
/// a fail-safe far past any turn a thread has waited for, so a case
/// whose event can never come says what it waited for rather than
/// hold a build with no word.
const HUNG: Duration = Duration::from_mins(30);

/// The pause before a wait's second look.
const FIRST: Duration = Duration::from_millis(1);

/// The longest pause between two looks. Each pause is twice the one
/// before up to this, so a wait that steps a guard at each look steps
/// it some twenty times a second however long it goes on, and a
/// guard's own clock, which such a step moves on, stays near what the
/// case means.
const LONGEST: Duration = Duration::from_millis(50);

/// A wait under way: when it began, and how long it pauses next.
pub(crate) struct Waited {
    began: Instant,
    pause: Duration,
}

impl Waited {
    /// A wait that begins now.
    pub(crate) fn begun() -> Self {
        Self {
            began: Instant::now(),
            pause: FIRST,
        }
    }

    /// Lets go of the core before another look, for twice as long as
    /// the time before: what is waited for is often a thread at idle
    /// priority, which a wait that spins starves on a host with more
    /// to run than cores. Fails only where the wait is taken as hung,
    /// with what `unmet` says was still missing.
    pub(crate) fn pauses(&mut self, unmet: impl FnOnce() -> String) {
        self.goes_on(unmet);
        std::thread::sleep(self.pause);
        self.pause = longer(self.pause);
    }

    /// Fails where the wait is taken as hung, with what `unmet` says
    /// was still missing, and does nothing else: for a wait that
    /// pauses its own way between looks.
    pub(crate) fn goes_on(&self, unmet: impl FnOnce() -> String) {
        let waited = self.began.elapsed();
        assert!(!hung(waited), "{}", said(waited, &unmet()));
    }
}

/// The pause after one of `pause`.
fn longer(pause: Duration) -> Duration {
    (pause * 2).min(LONGEST)
}

/// Whether a wait that has gone on for `waited` is taken as hung.
fn hung(waited: Duration) -> bool {
    waited >= HUNG
}

/// What a wait taken as hung after `waited` says, with `unmet` still
/// missing.
fn said(waited: Duration, unmet: &str) -> String {
    format!("taken as hung after {waited:?}, no pace of this machine's: {unmet}")
}

/// Looks for `done` until it is so, pausing between looks, and fails
/// only where the wait for `what` is taken as hung.
pub(crate) fn until(what: &str, mut done: impl FnMut() -> bool) {
    let mut waited = Waited::begun();
    while !done() {
        waited.pauses(|| what.to_owned());
    }
}

#[test]
fn a_wait_ends_at_the_look_that_finds_what_it_waits_for() {
    let mut looks = 0;
    until("a fourth look", || {
        looks += 1;
        looks == 4
    });
    assert_eq!(looks, 4, "it looked on until it was so and no further");
}

#[test]
fn a_wait_pauses_twice_as_long_each_look_up_to_its_longest() {
    let mut pause = FIRST;
    let mut pauses = Vec::new();
    for _ in 0..8 {
        pauses.push(pause.as_millis());
        pause = longer(pause);
    }
    assert_eq!(pauses, [1, 2, 4, 8, 16, 32, 50, 50], "doubling to 50 ms");
}

#[test]
fn a_wait_is_hung_only_far_past_any_hosts_pace_and_says_what_it_waited_for() {
    // Fifty-nine times the longest turn a thread at idle has been
    // seen to wait for is still a wait.
    let slow = Duration::from_secs(30) * 59;
    assert!(!hung(slow), "a slow host's wait is no hang");
    assert!(hung(HUNG), "half an hour is");
    let line = said(HUNG, "the count's second asking");
    assert!(line.contains("the count's second asking"), "{line}");
    assert!(line.contains("1800s"), "and how long it waited: {line}");
}
