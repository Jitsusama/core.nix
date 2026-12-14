//! A writers' mark too old to hold anything: what the guard does past
//! it and what its log says of it. Linux only, as the guard's steps are.

use crate::daemon::{CALM, Home, held_by, tick_at, wall};
use disk_guard::clock::Tick;
use std::fs;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

/// Sets `mark`'s own modification time to the wall time `at`, in
/// seconds, as its holder touching it then left it. A guard reads a
/// mark's time against its step's clock, so a case that steps at a
/// time of its own dates its marks by that.
pub(crate) fn dated(mark: &Path, at: f64) {
    let file = fs::File::options().write(true).open(mark).unwrap();
    let then = UNIX_EPOCH + Duration::from_secs_f64(at);
    file.set_modified(then).unwrap();
}

/// Lays `mark` as its holder did at the wall time `at`.
pub(crate) fn laid_at(mark: &Path, at: f64) {
    fs::write(mark, "").unwrap();
    dated(mark, at);
}

/// Sets `mark`'s own modification time to `ago` seconds before now.
fn touched(mark: &Path, ago: f64) {
    dated(mark, wall() - ago);
}

/// A mark in `home`, just laid.
fn laid(home: &Home) -> std::path::PathBuf {
    let mark = home.root.join("velocity-hold/disk-writers");
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    fs::write(&mark, "").unwrap();
    mark
}

// A holder that died before it took its mark down left the mark for
// good: of every hold a mark was the one with no end, and a filling
// disk waited on it until it was nearly full.
#[test]
fn a_writers_mark_holds_nothing_once_four_hours_old_until_it_is_touched() {
    let home = Home::new();
    let mark = laid(&home);
    touched(&mark, 3.0 * 3600.0);
    let cold = home.cold_scratch("run-1");
    let mut guard = home.guard(held_by(&home, &mark, "0%"));
    guard.step(&tick_at(0.0), &CALM).unwrap();
    assert!(cold.exists(), "a mark touched three hours ago held nothing");
    // An hour and a minute of the guard's own time on, no clock moved
    // and no file touched, it is past four hours old.
    guard.step(&tick_at(3660.0), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "a mark last touched over four hours ago still held a filling disk's pass"
    );
    // Its holder, longer at work than a mark holds, touches it.
    touched(&mark, 1.0);
    let cold = home.cold_scratch("run-2");
    let later = 3.0 * 3600.0;
    guard.step(&tick_at(later), &CALM).unwrap();
    assert!(cold.exists(), "a mark touched again held nothing");
    // A pass was due at that very time, and only the mark kept it off.
    fs::remove_file(&mark).unwrap();
    guard.step(&tick_at(later), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "no pass was due under the mark touched again, so it showed no hold"
    );
}

/// Set where the case below runs again as a process of its own, since
/// a guard says its log's lines on its process's standard error.
const SAYING: &str = "DISK_GUARD_TEST_MARK_TOO_OLD_SAID";

/// What the case below, run again, says before its mark's path.
const MARK: &str = "the mark is ";

// A mark that holds nothing more is the one hold whose end nobody
// chose, so the log says it: once for the mark, however many steps find
// it so, and once more when it is touched and grows too old again. A
// time set on it that is itself too old to hold renews nothing, and is
// said no more.
#[test]
fn a_guard_says_once_of_each_touch_that_a_mark_is_too_old_to_hold() {
    if std::env::var_os(SAYING).is_some() {
        let home = Home::new();
        let mark = laid(&home);
        touched(&mark, 5.0 * 3600.0);
        let mut guard = home.guard(held_by(&home, &mark, "0%"));
        let mut steps = |from: f64| {
            for step in 0..3 {
                let at = from + 60.0 * f64::from(step);
                guard.step(&tick_at(at), &CALM).unwrap();
            }
        };
        steps(0.0);
        // Touched since, by a holder that then died as the first did:
        // five hours of the guard's own time on it is too old again.
        touched(&mark, 1.0);
        steps(180.0);
        steps(180.0 + 5.0 * 3600.0);
        touched(&mark, 6.0 * 3600.0);
        steps(6.0 * 3600.0);
        // As the guard says its lines, past the harness's capture.
        let line = format!("{MARK}{}", mark.display());
        disk_guard::tell(&mut std::io::stderr(), format_args!("{line}"));
        return;
    }
    let case = "writers_marks::a_guard_says_once_of_each_touch_that_a_mark_is_too_old_to_hold";
    let said = crate::quests_unread::said_in(case, SAYING, "all");
    let mark = (said.lines())
        .find_map(|line| line.strip_prefix(MARK))
        .expect("the case run again said no mark");
    let aged: Vec<_> = (said.lines())
        .filter(|line| line.contains("so it holds nothing until it is touched again"))
        .collect();
    let names = |line: &&str| line.starts_with(&format!("disk-guard: {mark} was last touched "));
    assert!(
        aged.len() == 2 && aged.iter().all(names),
        "steps over a mark too old, touched once to a time that holds and once to one that \
         doesn't, said this of it: {aged:?}"
    );
}

/// Set where the case below runs again as a process of its own.
const UNREAD: &str = "DISK_GUARD_TEST_MARK_UNREAD_SAID";

// A mark that won't read holds nothing, and its holder believes it
// holds: the guard's log says so once, as a warning with why, however
// many steps find it so.
#[test]
fn a_guard_says_once_that_a_mark_won_t_read_and_holds_nothing() {
    if std::env::var_os(UNREAD).is_some() {
        let home = Home::new();
        // A file stands where the mark's folder would.
        let mark = home.root.join("velocity-hold/disk-writers");
        fs::write(mark.parent().unwrap(), "").unwrap();
        let cold = home.cold_scratch("run-1");
        let mut guard = home.guard(held_by(&home, &mark, "0%"));
        for step in 0..3 {
            guard.step(&tick_at(60.0 * f64::from(step)), &CALM).unwrap();
        }
        assert!(!cold.exists(), "a mark that won't read held a pass");
        let line = format!("{MARK}{}", mark.display());
        disk_guard::tell(&mut std::io::stderr(), format_args!("{line}"));
        return;
    }
    let case = "writers_marks::a_guard_says_once_that_a_mark_won_t_read_and_holds_nothing";
    let said = crate::quests_unread::said_in(case, UNREAD, "all");
    let mark = (said.lines())
        .find_map(|line| line.strip_prefix(MARK))
        .expect("the case run again said no mark");
    let unread: Vec<_> = (said.lines())
        .filter(|line| line.contains("so it holds nothing until it does"))
        .collect();
    let warning = disk_guard::WARNING_LEVEL;
    let line = format!(
        "{warning}disk-guard: the writers' mark {mark} won't read (Not a directory (os error \
         20)), so it holds nothing until it does"
    );
    assert_eq!(
        unread,
        [line.as_str()],
        "three steps over a mark that won't read didn't say once, as a warning, that it \
         holds nothing and why"
    );
}

// A guard started again found each mark anew and read its age off the
// clock, the night's sleep and all: a holder that laid its mark in the
// evening and worked on in the morning lost its hold to a switch that
// started the guard again, though it owed no touch for hours yet. A
// mark is as old as the machine was awake for since its file's time,
// by the record the guard before it kept.
#[test]
fn a_guard_started_after_a_night_asleep_counts_none_of_it_against_a_mark() {
    let home = Home::new();
    let mark = home.root.join("velocity-hold/disk-writers");
    let night = 9.0 * 3600.0;
    let evening = wall() - night;
    let at = |wall, monotonic, suspended| Tick {
        wall,
        monotonic,
        suspended,
        boot: "test".into(),
    };
    let mut guard = home.guard(held_by(&home, &mark, "0%"));
    guard.step(&at(evening, 100.0, 0.0), &CALM).unwrap();
    // Laid as the lid closed, a minute after that step.
    laid(&home);
    dated(&mark, evening + 60.0);
    let cold = home.cold_scratch("run-1");
    // The machine wakes, and two hours on a switch starts its guard.
    let awake = 2.0 * 3600.0;
    let mut again = home.guard(held_by(&home, &mark, "0%"));
    let morning = at(evening + night, 100.0 + awake, night - awake);
    again.step(&morning, &CALM).unwrap();
    assert!(
        cold.exists(),
        "a mark laid before a night asleep held nothing for a guard started since"
    );
    // Two hours and a minute more awake, it is past four hours old.
    let on = 7260.0;
    let noon = at(morning.wall + on, morning.monotonic + on, morning.suspended);
    again.step(&noon, &CALM).unwrap();
    assert!(
        !cold.exists(),
        "a mark the machine was awake four hours for still held a filling disk's pass"
    );
}
