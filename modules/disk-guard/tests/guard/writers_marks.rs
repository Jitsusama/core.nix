//! A writers' mark too old to hold anything: what the guard does past
//! it and what its log says of it. Linux only, as the guard's steps are.

use crate::daemon::{CALM, Home, held_by, tick_at};
use std::fs;
use std::path::Path;

/// Sets `mark`'s own modification time to `ago` seconds before now, as
/// its holder touching it then left it.
pub(crate) fn touched(mark: &Path, ago: u64) {
    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(ago);
    let file = fs::File::options().write(true).open(mark).unwrap();
    file.set_modified(then).unwrap();
}

/// Sets `mark`'s own modification time to ten hours after now, as a
/// holder whose clock ran ahead left it.
pub(crate) fn dated_ahead(mark: &Path) {
    let then = std::time::SystemTime::now() + std::time::Duration::from_hours(10);
    let file = fs::File::options().write(true).open(mark).unwrap();
    file.set_modified(then).unwrap();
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
    touched(&mark, 3 * 3600);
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
    touched(&mark, 1);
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
        touched(&mark, 5 * 3600);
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
        touched(&mark, 1);
        steps(180.0);
        steps(180.0 + 5.0 * 3600.0);
        touched(&mark, 6 * 3600);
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
