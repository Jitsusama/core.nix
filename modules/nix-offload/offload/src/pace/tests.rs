use super::*;

/// A pace that waits on nothing and keeps each step it was asked about.
#[derive(Default)]
struct Counted(Vec<u64>);

impl Paces for Counted {
    fn before(&mut self, bytes: u64) {
        self.0.push(bytes);
    }
}

#[test]
fn a_minute_of_the_pace_goes_at_once_and_books_the_next_a_minute_on() {
    let now = Duration::from_secs(1_000);
    let (wait, next) = booked(None, now, HERE_PER_MINUTE, HERE_PER_MINUTE);
    assert_eq!(wait, Duration::ZERO, "a step with nothing booked waited");
    assert_eq!(
        next,
        now + Duration::from_mins(1),
        "a minute's bytes didn't take a minute"
    );
}

#[test]
fn a_step_waits_for_every_step_booked_before_it() {
    let now = Duration::from_secs(1_000);
    let booked_until = u64::try_from((now + Duration::from_secs(30)).as_millis()).unwrap();
    let (wait, next) = booked(Some(booked_until), now, 100_000, HERE_PER_MINUTE);
    assert_eq!(
        wait,
        Duration::from_secs(30),
        "a step didn't wait for the steps booked ahead of it"
    );
    assert_eq!(
        next,
        now + Duration::from_secs(31),
        "a 100 KB step at 6 MB a minute didn't take a second"
    );
}

#[test]
fn a_ledger_booked_in_the_past_or_too_far_ahead_is_read_as_now() {
    let now = Duration::from_secs(1_000);
    let past = u64::try_from(Duration::from_secs(10).as_millis()).unwrap();
    let far = u64::try_from((now + Duration::from_hours(1)).as_millis()).unwrap();
    for next in [past, far] {
        let (wait, _) = booked(Some(next), now, 1, HERE_PER_MINUTE);
        assert_eq!(
            wait,
            Duration::ZERO,
            "a ledger at {next} ms held a step back"
        );
    }
}

#[test]
fn the_ledger_keeps_one_copys_steps_behind_anothers() {
    let folder = tempfile::tempdir().expect("no folder for a ledger");
    let ledger = folder.path().join("paced-ledger");
    let per_minute = 60_000_000;
    let first = reserved_in(&ledger, 1_000_000, per_minute).expect("the first step wasn't booked");
    let second = reserved_in(&ledger, 1_000_000, per_minute).expect("the second wasn't booked");
    assert_eq!(
        first,
        Duration::ZERO,
        "the first step on an empty ledger waited"
    );
    assert!(
        second > Duration::from_millis(900) && second <= Duration::from_secs(1),
        "the second step waited {second:?}, not the first's second"
    );
}

#[test]
fn everything_is_passed_on_a_step_at_a_time() {
    let given: Vec<u8> = (0..200_000)
        .map(|at| u8::try_from(at % 251).unwrap())
        .collect();
    let mut passed = Vec::new();
    let mut pace = Counted::default();
    let count = passed_on(given.as_slice(), &mut passed, &mut pace).expect("passing on failed");
    assert_eq!(passed, given, "what was passed on isn't what came in");
    assert_eq!(count, 200_000, "the bytes passed on weren't counted");
    assert_eq!(
        pace.0.iter().sum::<u64>(),
        200_000,
        "the pace wasn't asked about every byte"
    );
    assert!(
        pace.0.iter().all(|step| *step <= 65_536),
        "a step went past 64 KiB: {:?}",
        pace.0
    );
}

#[test]
fn the_mark_says_he_is_there_while_it_stands() {
    let folder = tempfile::tempdir().expect("no folder for a mark");
    let mark = folder.path().join("someone-at-the-machine");
    assert!(!marked(Some(&mark)), "a mark never made said he was there");
    fs::write(&mark, "").expect("no mark made");
    assert!(
        marked(Some(&mark)),
        "a mark standing didn't say he was there"
    );
    assert!(!marked(None), "no mark to read said he was there");
}

#[test]
fn rhythm_sees_him_for_ten_minutes_and_a_minute_it_cant_read_counts_him_there() {
    let folder = tempfile::tempdir().expect("no folder for rhythm's minutes");
    let seen = folder.path().join("seen");
    let now = 1_800_000_000;
    assert!(!seen_within(Some(&seen), now), "minutes never kept saw him");
    for (minutes, there) in [
        ("1799999000\n1799999700\n", true),
        ("1799999700\n1799999000\n", false),
        ("1799999000\nnot a time\n", true),
        ("", true),
    ] {
        fs::write(&seen, minutes).expect("rhythm's minutes weren't written");
        assert_eq!(
            seen_within(Some(&seen), now),
            there,
            "rhythm's minutes {minutes:?} read wrongly"
        );
    }
}

#[test]
fn only_the_call_programs_plain_no_says_no_call_is_on() {
    let folder = tempfile::tempdir().expect("no folder for a call program");
    let program = |name: &str, exits: u8| {
        use std::os::unix::fs::PermissionsExt;
        let at = folder.path().join(name);
        fs::write(&at, format!("#!/bin/sh\nexit {exits}\n")).expect("no call program written");
        fs::set_permissions(&at, fs::Permissions::from_mode(0o755)).expect("not made runnable");
        at
    };
    assert!(!call_on(&program("none", 1)), "a plain no read as a call");
    assert!(call_on(&program("one", 0)), "a call read as none");
    assert!(
        call_on(&program("broken", 2)),
        "a program that failed read as no call"
    );
    assert!(
        call_on(&folder.path().join("missing")),
        "a program that won't start read as no call"
    );
}

#[test]
fn the_real_ssh_is_the_first_runnable_one_on_the_path() {
    use std::os::unix::fs::PermissionsExt;
    let first = tempfile::tempdir().expect("no first folder");
    let second = tempfile::tempdir().expect("no second folder");
    fs::write(first.path().join("ssh"), "").expect("no unrunnable ssh written");
    let real = second.path().join("ssh");
    fs::write(&real, "").expect("no ssh written");
    fs::set_permissions(&real, fs::Permissions::from_mode(0o755)).expect("not made runnable");
    let path = std::env::join_paths([first.path(), second.path()]).expect("no path joined");
    assert_eq!(
        real_ssh(&path),
        Some(real),
        "an ssh that can't run was taken for the real one"
    );
}

#[test]
fn the_stand_in_is_a_link_to_this_program_put_in_place_once() {
    let turns = tempfile::tempdir().expect("no turns folder");
    let folder = standing_in_at(turns.path()).expect("the stand-in wasn't put in place");
    let program = std::env::current_exe().expect("this program can't be found");
    assert_eq!(
        fs::read_link(folder.join("ssh")).ok(),
        Some(program),
        "the stand-in doesn't name this program"
    );
    assert_eq!(
        standing_in_at(turns.path()).ok(),
        Some(folder),
        "a stand-in in place wasn't used again"
    );
}
