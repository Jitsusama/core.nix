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
    touched(&mark, 5 * 3600);
    guard.step(&tick_at(60.0), &CALM).unwrap();
    assert!(
        !cold.exists(),
        "a mark last touched five hours ago still held a filling disk's pass"
    );
    // Its holder, longer at work than a mark holds, touches it.
    touched(&mark, 0);
    let cold = home.cold_scratch("run-2");
    guard.step(&tick_at(120.0), &CALM).unwrap();
    assert!(cold.exists(), "a mark touched again held nothing");
    // The pass was due all along, and only the mark kept it off.
    fs::remove_file(&mark).unwrap();
    guard.step(&tick_at(180.0), &CALM).unwrap();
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
// it so, and once more when it is touched and grows too old again.
#[test]
fn a_guard_says_once_of_each_touch_that_a_mark_is_too_old_to_hold() {
    if std::env::var_os(SAYING).is_some() {
        let home = Home::new();
        let mark = laid(&home);
        touched(&mark, 5 * 3600);
        let mut guard = home.guard(held_by(&home, &mark, "0%"));
        for step in 0..3 {
            guard.step(&tick_at(60.0 * f64::from(step)), &CALM).unwrap();
        }
        // Touched since, by a holder that then died as the first did.
        touched(&mark, 6 * 3600);
        for step in 3..5 {
            guard.step(&tick_at(60.0 * f64::from(step)), &CALM).unwrap();
        }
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
        "five steps over a mark too old, touched once between, said this of it: {aged:?}"
    );
}
