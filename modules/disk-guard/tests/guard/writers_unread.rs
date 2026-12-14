//! What a guard says while it can't read who writes, held to the lines
//! its process says.

use crate::daemon::{CALM, Home, Manager, its_scope, left_by_a_failed_freeze, steps_on};
use std::fs;

/// Set where the case runs again to say its lines.
const SAYING: &str = "DISK_GUARD_TEST_WRITERS_UNREAD_SAYS";
const GIB: u64 = 1 << 30;

// A stat that stays unread fails every step's sample and every look
// for what a freeze left behind. The journal is what somebody reads
// with the disk critically full: each failure is said once while it
// lasts, not at every step and every look, and once more when it
// comes again after who writes was read.
#[test]
fn a_guard_says_once_that_who_writes_wont_read_and_once_that_a_look_waits() {
    if std::env::var_os(SAYING).is_some() {
        let home = Home::new();
        let manager = Manager::default();
        let mut guard = left_by_a_failed_freeze(&home, &manager);
        home.writer(700, &its_scope(), 4 * GIB);
        guard.step(&steps_on(1.0), &CALM).unwrap();
        let stat = home.root.join("proc/700/stat");
        // Half a minute apart, so the look falls due at every other.
        for unread in [[2.0, 3.0, 4.0, 5.0], [8.0, 9.0, 10.0, 11.0]] {
            // A folder where the file belongs reads as neither text
            // nor gone.
            fs::remove_file(&stat).unwrap();
            fs::create_dir(&stat).unwrap();
            for step in unread {
                guard.step(&steps_on(step), &CALM).unwrap();
            }
            let left = home.memory()["unfrozen"].as_array().map(Vec::len);
            assert_eq!(
                left,
                Some(1),
                "a writer unread for four steps was forgotten"
            );
            // It reads again for two steps, and then no more.
            fs::remove_dir(&stat).unwrap();
            home.writer(700, &its_scope(), 4 * GIB);
            for step in [unread[3] + 1.0, unread[3] + 2.0] {
                guard.step(&steps_on(step), &CALM).unwrap();
            }
        }
        return;
    }
    let case = "writers_unread::\
                a_guard_says_once_that_who_writes_wont_read_and_once_that_a_look_waits";
    let said = crate::quests_unread::said_in(case, SAYING, "all");
    let of_the_stat = |line: &&str| line.contains("proc/700/stat: ");
    let lines = |what: &str| {
        let about = format!("disk-guard: reading who {what}: ");
        let told = said.lines().filter(|line| line.starts_with(&about));
        told.filter(of_the_stat).count()
    };
    assert_eq!(
        (lines("writes"), lines("runs")),
        (2, 2),
        "four steps unread and their looks, twice with who writes read between, each said \
         their failure other than once a time: {said}"
    );
}

// A look that couldn't read who runs waits its minute as one that
// read does, whatever fails at the steps between: made again at each
// step, it would read every process once more a step for as long as
// one of them won't read, and say each new reason as it went.
#[test]
fn a_look_that_couldnt_read_who_runs_waits_its_minute_before_the_next() {
    if std::env::var_os(SAYING).is_some() {
        let home = Home::new();
        let manager = Manager::default();
        let mut guard = left_by_a_failed_freeze(&home, &manager);
        home.writer(700, &its_scope(), 4 * GIB);
        guard.step(&steps_on(1.0), &CALM).unwrap();
        // The look falls due at this step, and its helper's stat is
        // what won't read at the next, half a minute on.
        for (step, unread) in [(2.0, 700), (3.0, 701)] {
            home.writer(700, &its_scope(), 4 * GIB);
            let stat = home.root.join(format!("proc/{unread}/stat"));
            fs::remove_file(&stat).unwrap();
            fs::create_dir(&stat).unwrap();
            guard.step(&steps_on(step), &CALM).unwrap();
            fs::remove_dir(&stat).unwrap();
        }
        return;
    }
    let case = "writers_unread::\
                a_look_that_couldnt_read_who_runs_waits_its_minute_before_the_next";
    let said = crate::quests_unread::said_in(case, SAYING, "all");
    let looks = |pid: u32| {
        let of_it = format!("proc/{pid}/stat: ");
        let told = said
            .lines()
            .filter(|line| line.starts_with("disk-guard: reading who runs: "));
        told.filter(|line| line.contains(&of_it)).count()
    };
    assert_eq!(
        (looks(700), looks(701)),
        (1, 0),
        "a look due at one step and half a minute short at the next said other than the \
         first's failure alone: {said}"
    );
}
