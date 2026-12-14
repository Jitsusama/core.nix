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
        self.step_as_it_is(i, unread);
        let left = self.home.memory()["unfrozen"].as_array().map(Vec::len);
        assert_eq!(left, Some(1), "the writer left behind was forgotten");
    }

    /// Takes the step `i` half-minutes on among the processes there
    /// are, with the stat of each of `unread` not to be read.
    fn step_as_it_is(&mut self, i: f64, unread: &[u32]) {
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
// comes again after who writes has read on for a minute. Each outage is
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
        for unread in [[2.0, 3.0, 4.0, 5.0], [10.0, 11.0, 12.0, 13.0]] {
            for step in unread {
                left.step(step, &[700]);
            }
            // It reads on for a minute, three steps, and then no more.
            for read in [1.0, 2.0, 3.0, 4.0] {
                left.step(unread[3] + read, &[]);
            }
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
        // Two steps that read are half a minute of reading.
        left.step(5.0, &[]);
        left.step(6.0, &[]);
        left.step(7.0, &[700]);
        return;
    }
    let said = said(name, "between");
    assert_eq!(
        (lines(&said, 700), holding(&said, "reads again")),
        ((1, 1), 0),
        "three steps unread, and their looks, with one step and then two that read \
         between them, weren't said as one outage that lasts: {said}"
    );
}

// A guard with room samples nobody at its steps, so only a look reads
// who runs, a minute after the last. One look that read between two
// that failed ended the outage, a minute after its failure as it
// always is, so a line was said at every other look: two looks that
// read, a minute of reading, end it, and the next that fails says its
// own.
#[test]
fn two_looks_that_read_end_what_the_last_said_on_a_guard_with_room_and_one_ends_none() {
    let name = "two_looks_that_read_end_what_the_last_said_on_a_guard_with_room_and_one_ends_none";
    if telling("roomy") {
        let mut left = Left::behind();
        left.guard = left.home.roomy(&left.manager);
        // A minute apart, so each step makes a look.
        for (step, unread) in [(2.0, true), (4.0, false), (6.0, true)] {
            left.step(step, if unread { &[700] } else { &[] });
        }
        left.step(8.0, &[]);
        left.step(10.0, &[]);
        left.step(12.0, &[700]);
        return;
    }
    let said = said(name, "roomy");
    let ended = "disk-guard: who runs reads again, and what a freeze left behind is looked \
                 for: 2 looks went unread, the first at ";
    assert_eq!(
        (lines(&said, 700), holding(&said, ended)),
        ((0, 2), 1),
        "two looks unread on a guard with room with one that read between them, then two \
         that read and one unread, weren't said as an outage that ended and another: {said}"
    );
}

// With none left behind no look is made, so no look would end an
// outage: it ends as the looking does and says so, and stays open on
// no guard that looks for nobody.
#[test]
fn a_looks_outage_ends_once_nothing_a_freeze_left_behind_is_left() {
    let name = "a_looks_outage_ends_once_nothing_a_freeze_left_behind_is_left";
    if telling("gone") {
        let mut left = Left::behind();
        left.guard = left.home.roomy(&left.manager);
        left.step(2.0, &[700]);
        // The writer ends, and the next look finds it gone.
        fs::remove_dir_all(left.home.root.join("proc/700")).unwrap();
        left.step_as_it_is(4.0, &[]);
        let unfrozen = left.home.memory()["unfrozen"].clone();
        assert_eq!(
            unfrozen.as_array().map(Vec::len),
            Some(0),
            "a writer gone is remembered as left behind still: {unfrozen}"
        );
        return;
    }
    let said = said(name, "gone");
    let ended = "disk-guard: nothing a freeze left behind is left to look for: 1 look went \
                 unread, at ";
    assert_eq!(
        (
            lines(&said, 700),
            holding(&said, ended),
            holding(&said, "reads again")
        ),
        ((0, 1), 1, 0),
        "a look unread and then the writer gone wasn't said as an outage that began and \
         ended with nothing left to look for: {said}"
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
// says who writes is unread for as long as the outage lasts, since its
// first step and for why the journal last said, and a day on the
// journal says it again, of who writes and of who runs. The writer
// seen before an unread step stands as the one that writes.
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
        let seen = left.home.status()["writer"]["pid"].clone();
        left.step(2.0, &[700]);
        assert_eq!(
            (seen.as_u64(), &left.home.status()["writer"]["pid"]),
            (Some(700), &seen),
            "the writer seen before a step unread doesn't stand as the one that writes"
        );
        left.step(3.0, &[701]);
        let told = unread(&left);
        assert_eq!(
            (told["since"].as_f64(), told["freezes"].as_bool()),
            (Some(left.start + 90.0), Some(true)),
            "who writes unread for two steps isn't said unread since the first, on a guard \
             that freezes: {told}"
        );
        assert!(
            told["why"]
                .as_str()
                .is_some_and(|why| why.contains("proc/700/stat: ")),
            "who writes unread isn't said with the file the journal named, which is news \
             at no step after: {told}"
        );
        // A day of half-minutes on from the first step unread.
        left.step(2.0 + 2880.0, &[700]);
        // One step that reads ends no outage, so who writes is unread
        // still, and after a minute of reading it is no longer.
        left.step(3.0 + 2880.0, &[]);
        assert!(
            unread(&left).is_object(),
            "one step read, and the status says who writes is unread no longer: {}",
            unread(&left)
        );
        left.step(4.0 + 2880.0, &[]);
        left.step(5.0 + 2880.0, &[]);
        assert!(
            unread(&left).is_null(),
            "who writes read on for a minute, and the status says it didn't: {}",
            unread(&left)
        );
        return;
    }
    let said = said(name, "lasting");
    let again = "none is frozen until they read, 3 steps unread since ";
    let looks = "what a freeze left behind waits still, 2 looks unread since ";
    assert_eq!(
        (
            lines(&said, 700),
            holding(&said, again),
            holding(&said, looks)
        ),
        ((2, 2), 1, 1),
        "who writes and who runs unread for a day weren't each said as that began and \
         once more a day on, with their counts: {said}"
    );
}

// A guard that freezes nobody samples who writes all the same, to name
// what fills a disk. It said none was frozen until they read, and that
// a runaway writer was frozen as before, of a freeze it never makes.
#[test]
fn a_guard_that_freezes_nobody_says_of_none_that_it_goes_unfrozen() {
    let name = "a_guard_that_freezes_nobody_says_of_none_that_it_goes_unfrozen";
    if telling("unfreezing") {
        let (home, start) = (Home::new(), wall());
        fs::create_dir_all(home.root.join("scratch")).unwrap();
        let mut guard = home.guard(home.config("30%", "40%"));
        guard.measure_with(Arc::new(|_| {
            Ok(Space {
                total: 100 * MIB,
                free: 20 * MIB,
                btrfs: None,
            })
        }));
        home.writer(700, &its_scope(), 4 * GIB);
        let its_stat = home.root.join("proc/700/stat");
        for (i, unread) in [(1.0, true), (2.0, false), (3.0, false), (4.0, false)] {
            if unread {
                // A folder where the file belongs reads as neither
                // text nor gone.
                fs::remove_file(&its_stat).unwrap();
                fs::create_dir(&its_stat).unwrap();
            } else if its_stat.is_dir() {
                fs::remove_dir(&its_stat).unwrap();
                home.writer(700, &its_scope(), 4 * GIB);
            }
            let at = Tick {
                wall: start + 30.0 * i,
                monotonic: 3600.0 + 30.0 * i,
                ..tick()
            };
            guard.step(&at, &CALM).unwrap();
            let told = home.status()["writers_unread"].clone();
            assert_eq!(
                told["freezes"].as_bool(),
                (i < 4.0).then_some(false),
                "at step {i} of one unread and three that read, a guard that freezes nobody \
                 says of who writes: {told}"
            );
        }
        return;
    }
    let said = said(name, "unfreezing");
    let began = format!(
        "{}disk-guard: reading who writes: ",
        disk_guard::WARNING_LEVEL
    );
    let stands = |line: &&str| line.starts_with(&began) && line.ends_with("seen before stand");
    assert_eq!(
        (
            said.lines().filter(stands).count(),
            holding(
                &said,
                "disk-guard: who writes reads again: 1 step went unread, at "
            ),
            holding(&said, "frozen"),
        ),
        (1, 1, 0),
        "a guard that freezes nobody didn't say once that who writes won't read and once \
         that they read again, or said a writer goes unfrozen: {said}"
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
