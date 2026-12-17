//! A parked session woken by its node at the time it named as it
//! parked ([`crate::node::worker::timed`]): once, the earliest
//! first, no sooner than an hour after its park, one in five minutes
//! and no more in a day than the machine's most.

use std::fs;
use std::path::Path;

use tokio::time::Instant;

use super::rouse::{hold_of, parked_worker_machine};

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
