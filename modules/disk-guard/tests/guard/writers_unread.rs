//! What a guard says while it can't read who writes, held to the lines
//! its process says.

use crate::daemon::{CALM, Home, Manager, its_scope, left_by_a_failed_freeze_from, tick, wall};
use disk_guard::band::Space;
use disk_guard::clock::Tick;
use disk_guard::daemon::Guard;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Set where the case runs again to say its lines, to the name of the
/// telling it is to make.
const SAYING: &str = "DISK_GUARD_TEST_WRITERS_UNREAD_SAYS";
const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;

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

/// How many lines among `said` hold `words`.
fn holding(said: &str, words: &str) -> usize {
    said.lines().filter(|line| line.contains(words)).count()
}

/// Whether the case is run again to make `telling`.
fn telling(telling: &str) -> bool {
    std::env::var(SAYING).is_ok_and(|asked| asked == telling)
}

// A stat that stays unread fails every step's sample and every look
// for what a freeze left behind. The journal is what somebody reads
// with the disk critically full: each failure is said once while it
// lasts, where a look said it again each minute, and once more when it
// comes again after who writes was read for a minute. Each outage is
// said to end too, with how many tries it lasted: somebody reading the
// journal after a full disk couldn't tell whether freezing was off for
// a step or for a day.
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
    let writes = "disk-guard: who writes reads again, and a runaway writer is frozen as \
                  before: 4 steps went unread, the first at ";
    let runs = "disk-guard: who runs reads again, and what a freeze left behind is looked \
                for: 2 looks went unread, the first at ";
    assert_eq!(
        (holding(&said, writes), holding(&said, runs)),
        (2, 2),
        "two outages of four steps and two looks each didn't each say once that they \
         ended, and how long they lasted: {said}"
    );
}

// With descriptors short a read fails at one step and not at the next.
// A step that read between two that failed ended the outage, so its
// line was said at every other step, five seconds apart: one read is
// no outage over, and neither it nor the failure after it is said.
#[test]
fn a_step_that_reads_between_two_that_fail_ends_no_outage_and_says_nothing() {
    let name = "a_step_that_reads_between_two_that_fail_ends_no_outage_and_says_nothing";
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
        (lines(&said, 700), holding(&said, "reads again")),
        ((1, 1), 0),
        "two steps and looks unread with one step that read between them weren't said as \
         one outage that lasts: {said}"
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

// The one line left the journal's last page while the failure lasted,
// and nothing else said the guard's last resort was off: so the status
// says who writes is unread for as long as the last step found it so,
// since the first that did, and a day on the journal says it again.
#[test]
fn the_status_says_who_writes_is_unread_and_the_journal_again_a_day_on() {
    let name = "the_status_says_who_writes_is_unread_and_the_journal_again_a_day_on";
    if telling("lasting") {
        let mut left = Left::behind();
        left.step(1.0, &[]);
        let unread = |left: &Left| left.home.status()["writers_unread"].clone();
        assert!(
            unread(&left).is_null(),
            "who writes read, and the status says it didn't: {}",
            unread(&left)
        );
        left.step(2.0, &[700]);
        left.step(3.0, &[700]);
        let (since, why) = (unread(&left)["since"].clone(), unread(&left)["why"].clone());
        assert_eq!(
            since.as_f64(),
            Some(left.start + 90.0),
            "who writes unread for two steps isn't said unread since the first"
        );
        assert!(
            why.as_str()
                .is_some_and(|why| why.contains("proc/700/stat: ")),
            "who writes unread isn't said with the file that wouldn't read: {why}"
        );
        // A day of half-minutes on from the first step unread.
        left.step(2.0 + 2880.0, &[700]);
        left.step(3.0 + 2880.0, &[]);
        assert!(
            unread(&left).is_null(),
            "who writes read at the last step, and the status says it didn't: {}",
            unread(&left)
        );
        return;
    }
    let said = said(name, "lasting");
    let again = "none is frozen until they read, 3 steps unread since ";
    assert_eq!(
        (lines(&said, 700).0, holding(&said, again)),
        (2, 1),
        "who writes unread for a day wasn't said as it began and once more a day on, with \
         its count: {said}"
    );
}

// With every disk healthy nobody is sampled, so no sample would end
// an outage: it ends as the sampling does and says so, and the status
// names nobody unread on a guard that reads nobody.
#[test]
fn an_outage_ends_as_the_sampling_does_once_every_disk_is_healthy() {
    let name = "an_outage_ends_as_the_sampling_does_once_every_disk_is_healthy";
    if telling("healthy") {
        let (home, start) = (Home::new(), wall());
        let free = Arc::new(AtomicU64::new(20));
        let read = Arc::clone(&free);
        // A guard watches the disk of a source that is there.
        fs::create_dir_all(home.root.join("scratch")).unwrap();
        let mut guard = home.guard(home.config("30%", "40%"));
        guard.measure_with(Arc::new(move |_| {
            Ok(Space {
                total: 100 * MIB,
                free: read.load(Ordering::Relaxed) * MIB,
                btrfs: None,
            })
        }));
        home.writer(700, &its_scope(), 4 * GIB);
        // A folder where the file belongs reads as neither text nor gone.
        let its_stat = home.root.join("proc/700/stat");
        fs::remove_file(&its_stat).unwrap();
        fs::create_dir(&its_stat).unwrap();
        for (i, room, unread) in [(1.0, 20, true), (2.0, 20, true), (3.0, 60, false)] {
            free.store(room, Ordering::Relaxed);
            let at = Tick {
                wall: start + 30.0 * i,
                monotonic: 3600.0 + 30.0 * i,
                ..tick()
            };
            guard.step(&at, &CALM).unwrap();
            let status = home.status();
            assert_eq!(
                status["writers_unread"].is_object(),
                unread,
                "at step {i}, with {room} of 100 free, the status says of who writes: {status}"
            );
        }
        return;
    }
    let said = said(name, "healthy");
    let ended = "disk-guard: who writes is read no longer, with every disk healthy: 2 steps \
                 went unread, the first at ";
    assert_eq!(
        (lines(&said, 700).0, holding(&said, ended)),
        (1, 1),
        "an outage of two steps on a disk that turned healthy wasn't said once as it began \
         and once as the sampling ended: {said}"
    );
}
