//! Each day's least use of each disk: which readings a day keeps, how
//! long days are kept, since when a disk has been past a line by them,
//! and that each guard keeps them at its heartbeat.

use disk_guard::least::{Days, FILE, Keeper, Least, STEP, Since, load, note, of, since};
use std::fs;

const GIB: u64 = 1 << 30;
const DAY: f64 = 86_400.0;

/// Midnight in UTC as 9 December 2026 began.
const DECEMBER_9: f64 = 1_796_774_400.0;

/// Two disks, as the guard numbers them.
const ONE: u64 = 7;
const OTHER: u64 = 8;

fn days(kept: &[(&str, u64)]) -> Days {
    kept.iter()
        .map(|(day, least)| ((*day).to_owned(), *least))
        .collect()
}

#[test]
fn a_day_keeps_a_disks_first_reading_and_then_only_one_a_step_under_its_least() {
    let mut least = Least::new();
    let noon = DECEMBER_9 + DAY / 2.0;
    assert!(note(&mut least, noon, ONE, 700 * GIB), "a day's first");
    assert!(
        !note(&mut least, noon + 30.0, ONE, 700 * GIB - STEP + 1),
        "a fall under a step isn't written"
    );
    assert!(
        !note(&mut least, noon + 60.0, ONE, 900 * GIB),
        "more than the day's least changes nothing"
    );
    assert!(
        note(&mut least, noon + 90.0, ONE, 700 * GIB - STEP),
        "a whole step under the least is the new least"
    );
    assert!(
        note(&mut least, noon + 120.0, OTHER, 900 * GIB),
        "another disk has a day's first of its own"
    );
    let kept = Least::from([
        (ONE, days(&[("2026-12-09", 700 * GIB - STEP)])),
        (OTHER, days(&[("2026-12-09", 900 * GIB)])),
    ]);
    assert_eq!(least, kept, "one day, each disk at its own least");
}

#[test]
fn each_day_in_utc_has_its_own_least_and_days_past_thirty_go_with_a_disk_left_none() {
    let mut least = Least::new();
    assert!(
        note(&mut least, DECEMBER_9, OTHER, GIB),
        "a disk gone since"
    );
    for day in 0..31_u32 {
        let at = DECEMBER_9 + f64::from(day) * DAY;
        assert!(
            note(&mut least, at, ONE, u64::from(100 - day) * GIB),
            "day {day}: a new day keeps its first, though more than no day before"
        );
    }
    assert_eq!(least.len(), 1, "the disk whose one day went is let go");
    let kept = &least[&ONE];
    assert_eq!(kept.len(), 30, "thirty days, the newest among them");
    assert_eq!(
        kept.keys().next().map(String::as_str),
        Some("2026-12-10"),
        "the oldest went"
    );
    assert_eq!(kept["2027-01-08"], 70 * GIB, "the newest is kept");
    let mut later = least.clone();
    assert!(
        !note(&mut later, DECEMBER_9 + 30.0 * DAY + 60.0, ONE, 70 * GIB),
        "with no day to let go and no new least, nothing is written"
    );
    assert_eq!(later, least, "and nothing changed");
}

#[test]
fn a_disk_past_a_line_was_last_within_it_on_the_newest_day_whose_least_was() {
    let kept = days(&[
        ("2026-12-01", 600 * GIB),
        ("2026-12-02", 667 * GIB),
        ("2026-12-03", 667 * GIB + 1),
        ("2026-12-04", 704 * GIB),
    ]);
    let day = |day: &str| day.to_owned();
    assert_eq!(
        since(&kept, 667 * GIB),
        Some(Since::Within(day("2026-12-02"))),
        "a least at the line is within it, and a byte past it isn't"
    );
    assert_eq!(
        since(&kept, 704 * GIB),
        Some(Since::Within(day("2026-12-04"))),
        "within it today, though past it now"
    );
    assert_eq!(
        since(&kept, 233 * GIB),
        Some(Since::Before(day("2026-12-01"))),
        "no day kept had it within: since before the oldest"
    );
    assert_eq!(
        since(&Days::new(), 233 * GIB),
        None,
        "no day kept says none"
    );
}

#[test]
fn a_keeper_writes_a_days_least_for_any_account_and_the_next_guard_goes_on_from_it() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    fs::create_dir_all(&state).unwrap();
    let mut keeper = Keeper::new(state.clone());
    keeper.beat(DECEMBER_9, []);
    assert!(!state.join(FILE).exists(), "with no disk, nothing is kept");
    keeper.beat(DECEMBER_9 + 30.0, [(ONE, 700 * GIB), (OTHER, 5 * GIB)]);
    let kept = load(&state);
    assert_eq!(kept[&ONE]["2026-12-09"], 700 * GIB, "{kept:?}");
    assert_eq!(kept[&OTHER]["2026-12-09"], 5 * GIB, "{kept:?}");
    let mode = fs::metadata(state.join(FILE)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o644, "an account that isn't root reads it");
    // A guard started again reads more in use, then less the next day.
    let mut keeper = Keeper::new(state.clone());
    keeper.beat(DECEMBER_9 + 60.0, [(ONE, 720 * GIB)]);
    assert_eq!(load(&state), kept, "the day's least stands");
    keeper.beat(DECEMBER_9 + DAY, [(ONE, 650 * GIB)]);
    let kept = load(&state);
    let all = days(&[("2026-12-09", 700 * GIB), ("2026-12-10", 650 * GIB)]);
    assert_eq!(kept[&ONE], all, "a day of its own");
    fs::write(state.join(FILE), "{ not what a guard kept").unwrap();
    assert_eq!(load(&state), Least::new(), "one that won't read is none");
}

#[test]
fn a_disks_days_are_read_from_each_guard_that_kept_them_the_lesser_where_both_did() {
    let dir = tempfile::tempdir().unwrap();
    let (machines, accounts) = (dir.path().join("machine"), dir.path().join("account"));
    for state in [&machines, &accounts] {
        fs::create_dir_all(state).unwrap();
    }
    let mut keeper = Keeper::new(machines.clone());
    keeper.beat(DECEMBER_9, [(ONE, 700 * GIB), (OTHER, GIB)]);
    keeper.beat(DECEMBER_9 + DAY, [(ONE, 650 * GIB)]);
    let mut keeper = Keeper::new(accounts.clone());
    keeper.beat(DECEMBER_9 + 60.0, [(ONE, 690 * GIB)]);
    keeper.beat(DECEMBER_9 + 2.0 * DAY, [(ONE, 710 * GIB)]);
    let all = days(&[
        ("2026-12-09", 690 * GIB),
        ("2026-12-10", 650 * GIB),
        ("2026-12-11", 710 * GIB),
    ]);
    assert_eq!(of(ONE, &[&machines, &accounts]), all, "each day's lesser");
    let missing = dir.path().join("no guard runs");
    assert_eq!(
        of(OTHER, &[&missing, &accounts, &machines]),
        days(&[("2026-12-09", GIB)]),
        "a disk one guard alone watches, and a guard that keeps nothing"
    );
    assert_eq!(of(9, &[&machines]), Days::new(), "a disk none watches");
}

/// How long a guard's own thread has to make its first beat.
#[cfg(target_os = "linux")]
const PATIENCE: std::time::Duration = std::time::Duration::from_secs(10);

/// Waits for the guard whose state folder is `state` to have kept a
/// least, and gives what it kept.
#[cfg(target_os = "linux")]
fn kept_by(state: &std::path::Path) -> Least {
    let began = test_pace::Timed::start();
    while !state.join(FILE).exists() {
        assert!(began.within(PATIENCE), "{}", began.said(PATIENCE));
        // Asked again shortly: the thread's first beat is its own.
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    load(state)
}

#[cfg(target_os = "linux")]
#[test]
fn each_guard_keeps_the_least_of_the_disks_it_watches_at_its_heartbeat() {
    use crate::daemon::{CALM, Home, tick};
    for scope in [
        disk_guard::config::Scope::System,
        disk_guard::config::Scope::User,
    ] {
        let home = Home::new();
        // A source that is there, so the disk it's on is watched.
        fs::create_dir_all(home.root.join("scratch")).unwrap();
        let mut config = home.config("0%", "0%");
        config.scope = scope;
        let mut guard = home.guard(config);
        let state = home.root.join("state");
        guard.beating()();
        assert!(
            !state.join(FILE).exists(),
            "{scope:?}: a beat alone keeps none"
        );
        // Its status, which a step writes, names the disks it watches.
        guard.step(&tick(), &CALM).unwrap();
        guard.beat_always().unwrap();
        let kept = kept_by(&state);
        let disk = disk_guard::pool::pool(&home.root).unwrap();
        let today = kept.get(&disk).and_then(|days| days.values().next());
        let used = home.status()["filesystems"][0]["used"].as_u64().unwrap();
        let near = |least: &u64| least.abs_diff(used) < GIB;
        assert!(
            today.is_some_and(near),
            "{scope:?}: what its disk has in use, {used}, today: {kept:?}"
        );
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_guard_with_no_status_of_its_own_yet_keeps_no_disks_least() {
    use crate::daemon::Home;
    let home = Home::new();
    fs::create_dir_all(home.root.join("scratch")).unwrap();
    let guard = home.guard(home.config("0%", "0%"));
    guard.beat_always().unwrap();
    // Long enough for the thread's first beat, which is made as it
    // starts: the guard has stepped through nothing, so watches none.
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(
        !home.root.join("state").join(FILE).exists(),
        "no least is kept before it has measured a disk"
    );
}
