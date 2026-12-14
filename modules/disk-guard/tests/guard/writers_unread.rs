//! What a guard says while it can't read who writes, held to the lines
//! its process says.

use crate::daemon::{CALM, Home, Manager, its_scope, left_by_a_failed_freeze_from, tick, wall};
use disk_guard::clock::Tick;
use disk_guard::daemon::Guard;
use std::fs;

/// Set where the case runs again to say its lines, to the name of the
/// telling it is to make.
const SAYING: &str = "DISK_GUARD_TEST_WRITERS_UNREAD_SAYS";
const GIB: u64 = 1 << 30;

/// A guard a failed freeze left pid 700 behind by, and its steps half a
/// minute apart from one time read once: a look falls due a minute after
/// the last, so a case here turns on the seconds it gives and never on
/// how long the machine took between two steps.
struct Left {
    home: Home,
    manager: Manager,
    guard: Guard,
    start: f64,
}

impl Left {
    fn behind() -> Self {
        let (home, manager, start) = (Home::new(), Manager::default(), wall());
        let guard = left_by_a_failed_freeze_from(&home, &manager, start);
        Self {
            home,
            manager,
            guard,
            start,
        }
    }

    /// Takes the step `i` half-minutes after the writer was left behind,
    /// with the stat of each of `unread` there and not to be read.
    fn step(&mut self, i: f64, unread: &[u32]) {
        self.home.writer(700, &its_scope(), 4 * GIB);
        let stats = unread
            .iter()
            .map(|pid| self.home.root.join(format!("proc/{pid}/stat")));
        let stats: Vec<_> = stats.collect();
        // A folder where the file belongs reads as neither text nor gone.
        for stat in &stats {
            fs::remove_file(stat).unwrap();
            fs::create_dir(stat).unwrap();
        }
        let at = Tick {
            wall: self.start + 30.0 + 30.0 * i,
            monotonic: 3630.0 + 30.0 * i,
            ..tick()
        };
        self.guard.step(&at, &CALM).unwrap();
        for stat in &stats {
            fs::remove_dir(stat).unwrap();
        }
        let left = self.home.memory()["unfrozen"].as_array().map(Vec::len);
        assert_eq!(left, Some(1), "the writer left behind was forgotten");
    }
}

/// What the case `name` says, run again to make `telling`.
fn said(name: &str, telling: &str) -> String {
    crate::quests_unread::said_in(&format!("writers_unread::{name}"), SAYING, telling)
}

/// How many lines among `said` ask for a hand over who writes unread,
/// and how many over who runs unread, each for the stat of pid `pid`.
fn lines(said: &str, pid: u32) -> (usize, usize) {
    let count = |what: &str| {
        let about = format!(
            "{}disk-guard: reading who {what}: ",
            disk_guard::WARNING_LEVEL
        );
        let of_the_stat = format!("proc/{pid}/stat: ");
        let told = said.lines().filter(|line| line.starts_with(&about));
        told.filter(|line| line.contains(&of_the_stat)).count()
    };
    (count("writes"), count("runs"))
}

/// Whether the case is run again to make `telling`.
fn telling(telling: &str) -> bool {
    std::env::var(SAYING).is_ok_and(|asked| asked == telling)
}

// A stat that stays unread fails every step's sample and every look
// for what a freeze left behind. The journal is what somebody reads
// with the disk critically full: each failure is said once while it
// lasts, where a look said it again each minute, and once more when it
// comes again after who writes was read.
#[test]
fn a_guard_says_once_that_who_writes_wont_read_and_once_that_a_look_waits() {
    let name = "a_guard_says_once_that_who_writes_wont_read_and_once_that_a_look_waits";
    if telling("twice") {
        let mut left = Left::behind();
        left.step(1.0, &[]);
        // A look falls due at every other step.
        for unread in [[2.0, 3.0, 4.0, 5.0], [8.0, 9.0, 10.0, 11.0]] {
            for step in unread {
                left.step(step, &[700]);
            }
            // It reads again for two steps, and then no more.
            left.step(unread[3] + 1.0, &[]);
            left.step(unread[3] + 2.0, &[]);
        }
        return;
    }
    let said = said(name, "twice");
    assert_eq!(
        lines(&said, 700),
        (2, 2),
        "four steps unread and their looks, twice with who writes read between, each said \
         their failure other than once a time: {said}"
    );
}

// Who runs is read by each step of a guard short of room as by a look,
// and a look is a minute from the last: so a step that reads between
// two looks that fail ends the first's outage as a look that reads
// would, and the second says its own.
#[test]
fn a_step_that_reads_who_runs_between_two_looks_ends_what_the_first_said() {
    let name = "a_step_that_reads_who_runs_between_two_looks_ends_what_the_first_said";
    if telling("between") {
        let mut left = Left::behind();
        left.step(1.0, &[]);
        left.step(2.0, &[700]);
        left.step(3.0, &[]);
        left.step(4.0, &[700]);
        return;
    }
    let said = said(name, "between");
    assert_eq!(
        lines(&said, 700),
        (2, 2),
        "two looks unread with a step that read between them: {said}"
    );
}

// A guard with room samples nobody at its steps, so only a look reads
// who runs: one that reads ends what the last said, and the next that
// fails says its own.
#[test]
fn a_look_that_reads_who_runs_ends_what_the_last_said_on_a_guard_with_room() {
    let name = "a_look_that_reads_who_runs_ends_what_the_last_said_on_a_guard_with_room";
    if telling("roomy") {
        let mut left = Left::behind();
        left.guard = left.home.roomy(&left.manager);
        // A minute apart, so each step makes a look.
        left.step(2.0, &[700]);
        left.step(4.0, &[]);
        left.step(6.0, &[700]);
        return;
    }
    let said = said(name, "roomy");
    assert_eq!(
        lines(&said, 700),
        (0, 2),
        "two looks unread on a guard with room, with one that read between them: {said}"
    );
}

// With descriptors short, the file that fails is another at each look:
// held to its reason, a look said its line anew each minute. So one
// outage is one line whatever fails in it, and a look that couldn't
// read waits its minute as one that read does, which the rewrite of
// the look could have lost.
#[test]
fn a_look_that_fails_for_another_reason_in_one_outage_says_nothing_more() {
    let name = "a_look_that_fails_for_another_reason_in_one_outage_says_nothing_more";
    if telling("another") {
        let mut left = Left::behind();
        left.step(1.0, &[]);
        // The look falls due at the first and the last of these.
        left.step(2.0, &[700]);
        left.step(3.0, &[701]);
        left.step(4.0, &[701]);
        return;
    }
    let said = said(name, "another");
    assert_eq!(
        (lines(&said, 700), lines(&said, 701)),
        ((1, 1), (0, 0)),
        "one outage, whose looks failed on the writer's stat and then on its helper's: {said}"
    );
}
