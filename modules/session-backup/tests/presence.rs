//! Whether Joel is at the machine, as a copy's pace tells: by
//! swayidle-away's mark, rhythm's minutes, or the call program.
//!
//! A test binary of its own, since asking the call program starts a
//! child, and sealing reaps every child the process has (seal.rs): the
//! backup's tests seal on other threads, and one took the probe's child
//! before it could be asked how it ended. A run never asks while it seals.

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use session_backup::pace::{Pace, Presence};

/// Whether the presence says Joel is there, with this mark, rhythm's last
/// minute `ago` seconds back, and this call program.
fn here(marked: bool, ago: Option<u64>, call: &[&str]) -> bool {
    let folder = tempfile::tempdir().unwrap();
    let mark = folder.path().join("someone-at-the-machine");
    if marked {
        fs::write(&mark, "").unwrap();
    }
    let seen = folder.path().join("seen");
    if let Some(ago) = ago {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        fs::write(&seen, format!("{}\n{}\n", now - 86_400, now - ago)).unwrap();
    }
    Pace {
        per_minute: Some(6_000),
        away_per_minute: None,
        mark: Some(mark),
        seen: Some(seen),
        after: Duration::from_secs(600),
        call: call.iter().map(|word| (*word).to_owned()).collect(),
    }
    .presence()
    .here()
}

const NO_CALL: [&str; 3] = ["sh", "-c", "exit 1"];

#[test]
fn nothing_says_joel_is_there() {
    assert!(!here(false, None, &NO_CALL), "no mark, no minutes, no call");
    assert!(!here(false, None, &[]), "and no call program at all");
}

#[test]
fn the_mark_says_joel_is_there() {
    assert!(here(true, None, &NO_CALL), "the mark alone");
}

#[test]
fn rhythm_says_joel_was_there_lately() {
    assert!(here(false, Some(60), &NO_CALL), "a minute ago");
    assert!(!here(false, Some(3_600), &NO_CALL), "an hour ago");
}

#[test]
fn a_call_or_a_probe_that_cant_tell_keeps_the_line_his() {
    assert!(here(false, None, &["sh", "-c", "exit 0"]), "a call is on");
    assert!(here(false, None, &["sh", "-c", "exit 3"]), "unsure");
    assert!(here(false, None, &["/nowhere/calls"]), "won't start");
}
