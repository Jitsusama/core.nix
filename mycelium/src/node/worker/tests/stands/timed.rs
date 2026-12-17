//! A parked session woken by its node at the time it named as it
//! parked (`src/node/worker/own/timed.rs`): once, the earliest
//! first, no sooner than an hour after its park, one in five minutes
//! and no more in a day than the machine's most.

use std::fs;
use std::path::Path;

use serde_json::{Value, json};
use tokio::time::Instant;

use super::kept::rests;
use super::rouse::{hold_of, parked_worker_machine, woken_for};

/// The time `minutes` before now, as a park keeps one.
fn ago(minutes: i64) -> String {
    let at = jiff::Timestamp::now().as_millisecond() - minutes * 60_000;
    jiff::Timestamp::from_millisecond(at)
        .expect("a time")
        .to_string()
}

/// Keeps for hold 5e551011 in `held`, as its node does at a park
/// made `parked` minutes ago, the time `due` minutes ago, and
/// forgets the looks the node made as the session parked, so the
/// next lists the folder as one a minute later would.
fn named(held: &Path, due: i64, parked: i64) {
    let kept = format!("{}\n{}\n", ago(due), ago(parked));
    fs::write(held.join("5e551011.wakes"), kept).expect("the time is kept");
    let _ = fs::remove_file(held.join("its-time.woke"));
}

/// What the node keeps in `held` of its wakes at a named time.
fn paced(held: &Path) -> Value {
    let said = fs::read(held.join("its-time.woke")).expect("what it keeps of its wakes");
    serde_json::from_slice(&said).expect("which reads")
}

#[tokio::test]
async fn a_parked_session_is_woken_once_at_the_time_it_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    named(&shared.held, 1, 120);

    shared.rouse(Instant::now());

    assert_eq!(
        woken_for(&wake).as_deref(),
        Some("its-time"),
        "its hold's wake says why"
    );
    let said: Value = serde_json::from_slice(&fs::read(&wake).expect("the wake")).expect("reads");
    assert_eq!(said["session"], "05f6", "for the session its node kept");
    assert!(
        !shared.held.join("5e551011.wakes").exists(),
        "the time is taken away, so it wakes it once"
    );
    assert_eq!(paced(&shared.held)["count"], 1, "and is counted in its day");
}

#[tokio::test]
async fn no_session_is_woken_before_its_time_or_inside_an_hour_of_its_park() {
    for (due, parked, why) in [
        (-1, 120, "its time has not come"),
        (1, 59, "it parked under an hour ago"),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = parked_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        named(&shared.held, due, parked);

        shared.rouse(Instant::now());

        assert!(!wake.exists(), "{why}: nothing wakes it");
        assert!(
            shared.held.join("5e551011.wakes").exists(),
            "{why}: and its time is kept"
        );
    }
}

// What woke a hold first leaves it running, and its next park names
// its time anew, so a hold that runs is woken by no time; one that
// is gone leaves its time to be taken away.
#[tokio::test]
async fn a_session_that_runs_is_woken_by_no_time_and_one_that_is_gone_keeps_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (hold, wake, _) = hold_of(&shared);
    named(&shared.held, 1, 120);
    rests(&hold, false);

    shared.rouse(Instant::now());

    assert!(!wake.exists(), "one that runs is not woken");
    assert!(
        shared.held.join("5e551011.wakes").exists(),
        "and keeps its time until it parks again"
    );

    let _ = fs::remove_file(shared.held.join("its-time.woke"));
    fs::remove_file(&hold).expect("its hold ends");
    shared.rouse(Instant::now());

    assert!(!wake.exists(), "one that is gone is not woken");
    assert!(
        !shared.held.join("5e551011.wakes").exists(),
        "and its time goes with it"
    );
}

#[tokio::test]
async fn a_machine_wakes_one_in_five_minutes_and_no_more_in_a_day_than_its_most() {
    let today = jiff::Timestamp::now().to_string()[..10].to_owned();
    let now = jiff::Timestamp::now().as_millisecond();
    for (kept, why) in [
        (
            json!({"looked": 0, "woke": now - 4 * 60_000, "day": today, "count": 1}),
            "one was woken four minutes ago",
        ),
        (
            json!({"looked": 0, "woke": 0, "day": today, "count": 24}),
            "the day has had its most",
        ),
        (
            json!({"looked": now - 30_000, "woke": 0, "day": today, "count": 0}),
            "it looked half a minute ago",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (shared, _holdings) = parked_worker_machine(dir.path()).await;
        let (_, wake, _) = hold_of(&shared);
        named(&shared.held, 1, 120);
        fs::write(shared.held.join("its-time.woke"), kept.to_string()).expect("kept");

        shared.rouse(Instant::now());

        assert!(!wake.exists(), "{why}: nothing is woken");
    }

    // A count kept for a day gone by holds no wake back.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    named(&shared.held, 1, 120);
    let kept = json!({"looked": 0, "woke": 0, "day": "2026-01-01", "count": 24});
    fs::write(shared.held.join("its-time.woke"), kept.to_string()).expect("kept");

    shared.rouse(Instant::now());

    assert_eq!(woken_for(&wake).as_deref(), Some("its-time"));
    assert_eq!(paced(&shared.held)["count"], 1, "counted in the new day");
}
