//! A copy's pace: no faster than its rate while Joel is at the machine, at
//! once while he isn't. Time is the tests' own, so bytes are judged against
//! the time the pacer was given, and no case waits on the wall clock.

use std::cell::Cell;
use std::fs;
use std::io::Read;
use std::rc::Rc;
use std::time::Duration;

use serde_json::json;
use session_backup::config::Config;
use session_backup::pace::{Clock, Pace, Paced, Presence, STEP};

/// A clock that moves only when the pacer waits.
#[derive(Clone, Default)]
struct Kept(Rc<Cell<Duration>>);

impl Clock for Kept {
    fn now(&self) -> Duration {
        self.0.get()
    }

    fn sleep(&mut self, wait: Duration) {
        self.0.set(self.0.get() + wait);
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

const PER_MINUTE: u64 = 6_000;

/// Reads `paced` to its end in reads of `chunk`, checking after each
/// that what it handed out stayed within what the time it took earned,
/// plus the one step's worth it may hold. Answers the bytes read.
fn read_within(paced: &mut impl Read, clock: &Kept, chunk: usize, until: Duration) -> usize {
    let step =
        usize::try_from(PER_MINUTE * u64::try_from(STEP.as_millis()).unwrap() / 60_000).unwrap();
    let mut buf = vec![0; chunk];
    let mut total = 0;
    loop {
        let read = paced.read(&mut buf).unwrap();
        if read == 0 {
            return total;
        }
        total += read;
        let now = clock.now().min(until);
        let earned = usize::try_from(u128::from(PER_MINUTE) * now.as_millis() / 60_000).unwrap();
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
    let mut paced = Paced::new(&ten_minutes[..], presence, clock.clone(), PER_MINUTE);
    let read = read_within(&mut paced, &clock, 4096, Duration::MAX);
    assert_eq!(read, ten_minutes.len());
    assert!(
        clock.now() >= Duration::from_secs(9 * 60),
        "ten minutes' worth went up in {:?}",
        clock.now(),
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
    let mut paced = Paced::new(&all[..], presence, clock.clone(), PER_MINUTE);
    let mut read = Vec::new();
    paced.read_to_end(&mut read).unwrap();
    assert_eq!(read.len(), all.len());
    assert_eq!(
        clock.now(),
        Duration::ZERO,
        "a copy waited with nobody at the machine"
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
    let mut paced = Paced::new(&all[..], presence, clock.clone(), PER_MINUTE);
    let read = read_within(&mut paced, &clock, 4096, leaves);
    assert_eq!(read, all.len());
    assert!(
        clock.now() <= leaves + STEP,
        "the pacer still waited {:?} after he left",
        clock.now() - leaves,
    );
}

/// The pace a settings file's `pace` object gives.
fn pace_of(pace: serde_json::Value) -> Option<Pace> {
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
    assert_eq!(pace_of(json!(null)), None);
    assert_eq!(pace_of(json!({ "bytesPerMinute": 0 })), None);
    let pace = pace_of(json!({
        "bytesPerMinute": 6_000_000,
        "mark": "/run/a-mark",
        "seen": "/state/seen",
        "call": ["calls", "--quiet"],
    }))
    .unwrap();
    assert_eq!(pace.per_minute, 6_000_000);
    assert_eq!(pace.after, Duration::from_secs(600));
    assert_eq!(pace.call, ["calls", "--quiet"]);
}

/// Whether the machine's presence says Joel is there, with this mark,
/// rhythm's last minute `ago` seconds back, and this call program.
fn here(marked: bool, ago: Option<u64>, call: &[&str]) -> bool {
    let folder = tempfile::tempdir().unwrap();
    let mark = folder.path().join("someone-at-the-machine");
    if marked {
        fs::write(&mark, "").unwrap();
    }
    let seen = folder.path().join("seen");
    if let Some(ago) = ago {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        fs::write(&seen, format!("{}\n{}\n", now - 86_400, now - ago)).unwrap();
    }
    Pace {
        per_minute: PER_MINUTE,
        mark: Some(mark),
        seen: Some(seen),
        after: Duration::from_secs(600),
        call: call.iter().map(|word| (*word).to_owned()).collect(),
    }
    .presence()
    .here()
}

#[test]
fn joel_is_there_by_the_mark_rhythm_or_a_call() {
    let no_call = ["sh", "-c", "exit 1"];
    assert!(!here(false, None, &no_call), "nothing says he's there");
    assert!(here(true, None, &no_call), "the mark says he's there");
    assert!(
        here(false, Some(60), &no_call),
        "rhythm saw him a minute ago"
    );
    assert!(
        !here(false, Some(3_600), &no_call),
        "rhythm saw him an hour ago"
    );
    assert!(here(false, None, &["sh", "-c", "exit 0"]), "a call is on");
    assert!(
        here(false, None, &["sh", "-c", "exit 3"]),
        "a call program unsure"
    );
    assert!(
        here(false, None, &["/nowhere/calls"]),
        "a call program that won't start"
    );
    assert!(!here(false, None, &[]), "no call program and nothing else");
}
