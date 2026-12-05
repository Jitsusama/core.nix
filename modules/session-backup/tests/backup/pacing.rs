//! A copy's pace: no faster than its rate while Joel is at the machine,
//! and while he isn't, no faster than its away rate, or at once without
//! one. Time is the tests' own, so bytes are judged against the time the
//! pacer was given; only the cases that send a copy through a whole run
//! wait on the wall clock, a second for each step of the copy.

use std::cell::Cell;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use serde_json::json;
use session_backup::config::Config;
use session_backup::pace::{Clock, Pace, Paced, Presence, STEP, waited};

use super::{Account, DAY, StandIn};

/// A clock that moves only when the pacer waits.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Duration>>);

/// Longer than any case here waits. A pacer that waits past it would wait
/// for good, so the clock fails the case, which would otherwise never end.
const NO_CASE_WAITS: Duration = Duration::from_hours(24);

impl Clock for Kept {
    fn now(&self) -> Duration {
        self.0.get()
    }

    fn sleep(&mut self, wait: Duration) {
        let now = self.0.get() + wait;
        assert!(
            now <= NO_CASE_WAITS,
            "the pacer has waited {now:?}, so it waits on a rate that earns nothing"
        );
        self.0.set(now);
    }
}

/// Joel at the machine until `leaves`, by the kept clock.
struct Until {
    clock: Kept,
    leaves: Duration,
}

impl Presence for Until {
    fn here(&mut self) -> bool {
        self.clock.now() < self.leaves
    }
}

/// Joel at the machine or away, as the test last told it.
#[derive(Clone, Default)]
struct Told(Rc<Cell<bool>>);

impl Presence for Told {
    fn here(&mut self) -> bool {
        self.0.get()
    }
}

const PER_MINUTE: u64 = 6_000;

/// The away rate the cases pace to: ten times his, so a case can tell
/// which of the two a copy went at.
const AWAY_PER_MINUTE: u64 = 60_000;

/// Reads `paced`, paced to `per_minute`, to its end in reads of `chunk`,
/// checking after each that what it handed out stayed within what the
/// time it took earned, plus the one step's worth it may hold. Answers
/// the bytes read.
fn read_within(
    paced: &mut impl Read,
    clock: &Kept,
    per_minute: u64,
    chunk: usize,
    until: Duration,
) -> usize {
    let step =
        usize::try_from(per_minute * u64::try_from(STEP.as_millis()).unwrap() / 60_000).unwrap();
    let mut buf = vec![0; chunk];
    let mut total = 0;
    loop {
        let read = paced.read(&mut buf).unwrap();
        if read == 0 {
            return total;
        }
        total += read;
        let now = clock.now().min(until);
        let earned = usize::try_from(u128::from(per_minute) * now.as_millis() / 60_000).unwrap();
        assert!(
            clock.now() >= until || total <= earned + step,
            "handed out {total} bytes by {now:?}, past the {earned} its rate earned",
        );
    }
}

#[test]
fn while_joel_is_there_a_copy_goes_no_faster_than_its_rate() {
    let clock = Kept::default();
    let ten_minutes = vec![7; usize::try_from(PER_MINUTE * 10).unwrap()];
    let presence = Until {
        clock: clock.clone(),
        leaves: Duration::MAX,
    };
    let mut paced = Paced::new(
        &ten_minutes[..],
        presence,
        clock.clone(),
        Some(PER_MINUTE),
        None,
    );
    let read = read_within(&mut paced, &clock, PER_MINUTE, 4096, Duration::MAX);
    assert_eq!(read, ten_minutes.len());
    assert!(
        clock.now() >= Duration::from_mins(9),
        "ten minutes' worth went up in {:?}",
        clock.now(),
    );
    assert_eq!(
        paced.held(),
        clock.now(),
        "the kept clock moves only while the pacer waits"
    );
}

#[test]
fn a_step_larger_than_a_read_drains_over_several_reads() {
    let per_minute = 6_000_000;
    let clock = Kept::default();
    let five_minutes = vec![7; 30_000_000];
    let presence = Until {
        clock: clock.clone(),
        leaves: Duration::MAX,
    };
    let mut paced = Paced::new(
        &five_minutes[..],
        presence,
        clock.clone(),
        Some(per_minute),
        None,
    );
    let read = read_within(&mut paced, &clock, per_minute, 4096, Duration::MAX);
    assert_eq!(read, five_minutes.len());
    assert!(
        clock.now() >= Duration::from_mins(4),
        "five minutes' worth went up in {:?}",
        clock.now(),
    );
    // Three hundred steps of 100,000 bytes and the one that finds the end:
    // a pacer that dropped what a step left over would need more.
    assert!(
        clock.now() <= Duration::from_secs(301),
        "five minutes' worth took {:?}, so some of a step's allowance went unused",
        clock.now(),
    );
}

#[test]
fn a_run_says_its_copies_waited_while_joel_was_there() {
    let google = StandIn::start();
    let mut there = Account::new(&google);
    let mark = there.root.join("someone-at-the-machine");
    fs::write(&mark, "").unwrap();
    // A step of 100 bytes, less than any sealed copy, so a copy must wait.
    there.config.pace = Some(Pace {
        per_minute: Some(PER_MINUTE),
        away_per_minute: None,
        mark: Some(mark),
        seen: None,
        after: Duration::from_secs(600),
        call: Vec::new(),
    });
    there.log(
        "--home-a--",
        "2026-10-01_one.jsonl",
        "{\"one\":1}\n",
        3 * DAY,
    );
    let done = there.run().unwrap();
    assert_eq!(done.sent, 1, "the copy still went");
    assert!(
        done.paced >= STEP,
        "a copy larger than a step said it waited {:?}",
        done.paced
    );
}

#[test]
fn a_run_with_joel_away_and_no_away_rate_says_it_waited_for_nothing() {
    let google = StandIn::start();
    let mut away = Account::new(&google);
    away.config.pace = Some(Pace {
        per_minute: Some(PER_MINUTE),
        away_per_minute: None,
        mark: Some(away.root.join("someone-at-the-machine")),
        seen: None,
        after: Duration::from_secs(600),
        call: Vec::new(),
    });
    away.log(
        "--home-a--",
        "2026-10-01_one.jsonl",
        "{\"one\":1}\n",
        3 * DAY,
    );
    let done = away.run().unwrap();
    assert_eq!(done.sent, 1, "the copy went");
    assert_eq!(done.paced, Duration::ZERO, "nothing held it back");
}

#[test]
fn a_run_with_joel_away_says_its_copies_waited_on_the_away_rate() {
    let google = StandIn::start();
    let mut away = Account::new(&google);
    // An away step of 100 bytes, which a sealed copy is more than twice,
    // so a copy waits for a second step though nothing says he's there.
    // His step is 10,000 bytes, more than the copy, so a copy sent at his
    // rate would wait for the first step alone.
    away.config.pace = Some(Pace {
        per_minute: Some(PER_MINUTE * 100),
        away_per_minute: Some(PER_MINUTE),
        mark: Some(away.root.join("someone-at-the-machine")),
        seen: None,
        after: Duration::from_secs(600),
        call: Vec::new(),
    });
    away.log(
        "--home-a--",
        "2026-10-01_one.jsonl",
        "{\"one\":1}\n",
        3 * DAY,
    );
    let done = away.run().unwrap();
    assert_eq!(done.sent, 1, "the copy still went");
    assert!(
        done.paced >= STEP * 2,
        "a copy larger than two away steps said it waited {:?}",
        done.paced
    );
}

#[test]
fn a_run_with_joel_away_and_no_rate_of_his_still_waits_on_the_away_rate() {
    let google = StandIn::start();
    let mut away = Account::new(&google);
    away.config.pace = Some(Pace {
        per_minute: None,
        away_per_minute: Some(PER_MINUTE),
        mark: Some(away.root.join("someone-at-the-machine")),
        seen: None,
        after: Duration::from_secs(600),
        call: Vec::new(),
    });
    away.log(
        "--home-a--",
        "2026-10-01_one.jsonl",
        "{\"one\":1}\n",
        3 * DAY,
    );
    let done = away.run().unwrap();
    assert_eq!(done.sent, 1, "the copy still went");
    assert!(
        done.paced >= STEP * 2,
        "a copy larger than two away steps said it waited {:?}",
        done.paced
    );
}

#[test]
fn a_run_says_a_short_wait_in_seconds_and_a_long_one_in_minutes() {
    assert_eq!(waited(Duration::from_secs(1)), "1 second");
    assert_eq!(waited(Duration::from_secs(2)), "2 seconds");
    assert_eq!(waited(Duration::from_secs(119)), "119 seconds");
    assert_eq!(waited(Duration::from_mins(2)), "2 minutes");
    assert_eq!(waited(Duration::from_secs(179)), "2 minutes");
    assert_eq!(waited(Duration::from_mins(25)), "25 minutes");
}

#[test]
fn a_long_wait_earns_no_more_than_a_step() {
    let clock = Kept::default();
    let all = vec![7; 1 << 20];
    let presence = Until {
        clock: clock.clone(),
        leaves: Duration::MAX,
    };
    let mut paced = Paced::new(&all[..], presence, clock.clone(), Some(PER_MINUTE), None);
    clock.0.set(Duration::from_mins(10));
    let mut buf = vec![0; 1 << 20];
    let read = paced.read(&mut buf).unwrap();
    assert!(
        read <= 100,
        "ten minutes without a read let one take {read} bytes, past a step's 100"
    );
}

#[test]
fn a_long_wait_away_earns_no_more_than_an_away_step() {
    // A line that stalls sends nothing for a while, and what that time
    // earned mustn't go at once when it comes back.
    let clock = Kept::default();
    let all = vec![7; 1 << 20];
    let presence = Until {
        clock: clock.clone(),
        leaves: Duration::ZERO,
    };
    let mut paced = Paced::new(
        &all[..],
        presence,
        clock.clone(),
        Some(PER_MINUTE),
        Some(AWAY_PER_MINUTE),
    );
    clock.0.set(Duration::from_mins(10));
    let mut buf = vec![0; 1 << 20];
    let read = paced.read(&mut buf).unwrap();
    assert!(
        read <= 1_000,
        "ten minutes away without a read let one take {read} bytes, past an away step's 1,000"
    );
}

#[test]
fn a_step_earned_at_his_rate_is_not_spent_at_a_lower_away_rate() {
    // His rate above the away rate: a step of 1,000 bytes earned while he
    // was there is cut to the away step's 100 once he leaves.
    let clock = Kept::default();
    let all = vec![7; 1 << 20];
    let presence = Told::default();
    presence.0.set(true);
    let mut paced = Paced::new(
        &all[..],
        presence.clone(),
        clock.clone(),
        Some(AWAY_PER_MINUTE),
        Some(PER_MINUTE),
    );
    let mut few = [0; 10];
    assert_eq!(paced.read(&mut few).unwrap(), 10, "his step's first bytes");
    presence.0.set(false);
    clock.0.set(clock.now() + STEP);
    let mut buf = vec![0; 1 << 20];
    let read = paced.read(&mut buf).unwrap();
    assert!(
        read <= 100,
        "he left and one read took {read} bytes, earned at his rate"
    );
}

#[test]
fn without_a_rate_of_his_a_copy_is_paced_only_while_he_is_away() {
    let clock = Kept::default();
    let comes_back = Duration::from_mins(1);
    let all = vec![7; usize::try_from(AWAY_PER_MINUTE * 3).unwrap()];
    let presence = Told::default();
    let mut paced = Paced::new(
        &all[..],
        presence.clone(),
        clock.clone(),
        None,
        Some(AWAY_PER_MINUTE),
    );
    let mut buf = vec![0; 4096];
    let mut total = 0;
    while clock.now() < comes_back {
        total += paced.read(&mut buf).unwrap();
        let earned =
            usize::try_from(u128::from(AWAY_PER_MINUTE) * clock.now().as_millis() / 60_000)
                .unwrap();
        assert!(
            total <= earned + 1_000,
            "handed out {total} bytes by {:?} with him away",
            clock.now()
        );
    }
    presence.0.set(true);
    clock.0.set(clock.now() + STEP);
    let mut rest = Vec::new();
    paced.read_to_end(&mut rest).unwrap();
    assert_eq!(total + rest.len(), all.len());
    assert!(
        clock.now() <= comes_back + STEP * 2,
        "the rest waited {:?} with him there and no rate of his",
        clock.now().saturating_sub(comes_back)
    );
}

#[test]
fn while_joel_is_away_a_copy_goes_at_once() {
    let clock = Kept::default();
    let all = vec![7; 1 << 20];
    let presence = Until {
        clock: clock.clone(),
        leaves: Duration::ZERO,
    };
    let mut paced = Paced::new(&all[..], presence, clock.clone(), Some(PER_MINUTE), None);
    let mut read = Vec::new();
    paced.read_to_end(&mut read).unwrap();
    assert_eq!(read.len(), all.len());
    assert_eq!(
        clock.now(),
        Duration::ZERO,
        "a copy waited with nobody at the machine"
    );
    assert_eq!(paced.held(), Duration::ZERO, "nothing held it back");
}

#[test]
fn while_joel_is_away_a_copy_goes_no_faster_than_its_away_rate() {
    let clock = Kept::default();
    let ten_minutes = vec![7; usize::try_from(AWAY_PER_MINUTE * 10).unwrap()];
    let presence = Until {
        clock: clock.clone(),
        leaves: Duration::ZERO,
    };
    let mut paced = Paced::new(
        &ten_minutes[..],
        presence,
        clock.clone(),
        Some(PER_MINUTE),
        Some(AWAY_PER_MINUTE),
    );
    let read = read_within(&mut paced, &clock, AWAY_PER_MINUTE, 4096, Duration::MAX);
    assert_eq!(read, ten_minutes.len());
    assert!(
        clock.now() >= Duration::from_mins(9),
        "ten minutes' worth at the away rate went up in {:?}",
        clock.now(),
    );
    // Six hundred steps of 1,000 bytes and the one that finds the end: a
    // copy held to his rate while he's away would take ten times as long.
    assert!(
        clock.now() <= Duration::from_secs(601),
        "ten minutes' worth at the away rate took {:?}",
        clock.now(),
    );
    assert_eq!(
        paced.held(),
        clock.now(),
        "the kept clock moves only while the pacer waits"
    );
}

#[test]
fn a_rate_of_nothing_is_no_rate() {
    let all = vec![7; 1 << 20];
    for leaves in [Duration::ZERO, Duration::MAX] {
        let clock = Kept::default();
        let presence = Until {
            clock: clock.clone(),
            leaves,
        };
        let mut paced = Paced::new(&all[..], presence, clock.clone(), Some(0), Some(0));
        let mut read = Vec::new();
        paced.read_to_end(&mut read).unwrap();
        assert_eq!(read.len(), all.len());
        assert_eq!(
            clock.now(),
            Duration::ZERO,
            "a rate of nothing held a copy back, which would never end"
        );
    }
}

#[test]
fn once_joel_leaves_the_rest_goes_at_its_away_rate() {
    let clock = Kept::default();
    let leaves = Duration::from_mins(1);
    let after = 5;
    let all = vec![7; usize::try_from(PER_MINUTE + AWAY_PER_MINUTE * after).unwrap()];
    let presence = Until {
        clock: clock.clone(),
        leaves,
    };
    let mut paced = Paced::new(
        &all[..],
        presence,
        clock.clone(),
        Some(PER_MINUTE),
        Some(AWAY_PER_MINUTE),
    );
    let steps = usize::try_from((PER_MINUTE + AWAY_PER_MINUTE) / 60).unwrap();
    let mut buf = vec![0; 4096];
    let mut total = 0;
    loop {
        let read = paced.read(&mut buf).unwrap();
        if read == 0 {
            break;
        }
        total += read;
        let now = clock.now();
        let his = u128::from(PER_MINUTE) * now.min(leaves).as_millis() / 60_000;
        let away = u128::from(AWAY_PER_MINUTE) * now.saturating_sub(leaves).as_millis() / 60_000;
        let earned = usize::try_from(his + away).unwrap();
        assert!(
            total <= earned + steps,
            "handed out {total} bytes by {now:?}, past the {earned} its two rates earned",
        );
    }
    assert_eq!(total, all.len());
    assert!(
        clock.now() <= leaves + Duration::from_mins(after) + STEP * 2,
        "five minutes' worth at the away rate took {:?} after he left",
        clock.now().saturating_sub(leaves),
    );
}

#[test]
fn a_step_earned_away_is_not_spent_at_his_rate() {
    // His rate earns less than a byte a second here, so the look after he
    // comes back earns nothing, and only holding the allowance on every
    // look keeps the away step's 1,000 bytes from going at once.
    let his = 30;
    let clock = Kept::default();
    let all = vec![7; 1 << 20];
    let presence = Told::default();
    let mut paced = Paced::new(
        &all[..],
        presence.clone(),
        clock.clone(),
        Some(his),
        Some(AWAY_PER_MINUTE),
    );
    let mut few = [0; 10];
    assert_eq!(
        paced.read(&mut few).unwrap(),
        10,
        "an away step's first bytes"
    );
    presence.0.set(true);
    clock.0.set(clock.now() + STEP);
    let mut buf = vec![0; 1 << 20];
    let read = paced.read(&mut buf).unwrap();
    assert!(
        read <= 1,
        "he came back and one read took {read} bytes, earned at the away rate"
    );
}

#[test]
fn once_joel_leaves_the_rest_goes_at_once() {
    let clock = Kept::default();
    let leaves = Duration::from_secs(60);
    let all = vec![7; usize::try_from(PER_MINUTE * 100).unwrap()];
    let presence = Until {
        clock: clock.clone(),
        leaves,
    };
    let mut paced = Paced::new(&all[..], presence, clock.clone(), Some(PER_MINUTE), None);
    let read = read_within(&mut paced, &clock, PER_MINUTE, 4096, leaves);
    assert_eq!(read, all.len());
    assert!(
        clock.now() <= leaves + STEP,
        "the pacer still waited {:?} after he left",
        clock.now().saturating_sub(leaves),
    );
}

/// The pace a settings file's `pace` object gives.
fn pace_of(pace: &serde_json::Value) -> Option<Pace> {
    Config::from_json(&json!({
        "sessions": "/nowhere/sessions",
        "ledger": "/nowhere/sent.jsonl",
        "folder": "a-folder",
        "machine": "a-machine",
        "recipients": ["age1someone"],
        "credentials": "/nowhere/login.json",
        "pace": pace,
    }))
    .unwrap()
    .pace
}

#[test]
fn a_pace_needs_a_rate() {
    assert_eq!(pace_of(&json!(null)), None);
    assert_eq!(
        pace_of(&json!({ "bytesPerMinute": 0, "awayBytesPerMinute": null })),
        None
    );
    assert_eq!(
        pace_of(&json!({ "bytesPerMinute": null, "awayBytesPerMinute": null })),
        None
    );
    let pace = pace_of(&json!({
        "bytesPerMinute": 6_000_000,
        "awayBytesPerMinute": null,
        "mark": "/run/a-mark",
        "seen": "/state/seen",
        "call": ["calls", "--quiet"],
    }))
    .unwrap();
    assert_eq!(pace.per_minute, Some(6_000_000));
    assert_eq!(pace.away_per_minute, None, "null names no away rate");
    assert_eq!(pace.mark, Some(PathBuf::from("/run/a-mark")));
    assert_eq!(pace.seen, Some(PathBuf::from("/state/seen")));
    assert_eq!(pace.after, Duration::from_secs(600));
    assert_eq!(pace.call, ["calls", "--quiet"]);
}

#[test]
fn a_pace_reads_its_away_rate() {
    let away = |rate: serde_json::Value| {
        pace_of(&json!({ "bytesPerMinute": 6_000_000, "awayBytesPerMinute": rate }))
            .unwrap()
            .away_per_minute
    };
    assert_eq!(away(json!(20_000_000)), Some(20_000_000));
    assert_eq!(away(json!(null)), None, "null paces no away copy");
}

#[test]
fn a_pace_that_loses_its_away_rate_is_held_to_the_default() {
    // Only a null leaves an away copy unpaced: a key the module stopped
    // writing, or a value that is no rate, must not open the line.
    let default = Some(10_000_000);
    let missing = pace_of(&json!({ "bytesPerMinute": 6_000_000 })).unwrap();
    assert_eq!(missing.away_per_minute, default, "the key is missing");
    for no_rate in [json!(0), json!("fast"), json!(-1), json!(1.5)] {
        let pace = pace_of(&json!({
            "bytesPerMinute": 6_000_000,
            "awayBytesPerMinute": no_rate,
        }))
        .unwrap();
        assert_eq!(pace.away_per_minute, default, "{no_rate} is no rate");
    }
}

#[test]
fn an_away_rate_stands_without_a_rate_of_his() {
    for his in [json!(null), json!(0)] {
        let pace = pace_of(&json!({
            "bytesPerMinute": his,
            "awayBytesPerMinute": 10_000_000,
        }))
        .unwrap();
        assert_eq!(pace.per_minute, None, "{his} is no rate of his");
        assert_eq!(pace.away_per_minute, Some(10_000_000));
    }
    let neither = pace_of(&json!({})).unwrap();
    assert_eq!(neither.per_minute, None);
    assert_eq!(
        neither.away_per_minute,
        Some(10_000_000),
        "an object that names neither rate is still held away"
    );
}
