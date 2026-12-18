//! A parked hold its node claimed for a carry, and what the node's
//! own looks do of it meanwhile: nothing. A carry that packs a
//! session at rest starts no program for it, so from the claim until
//! the carry ends the hold is the carry's, and a line or a time that
//! would wake it waits: for the machine the session lands on where
//! the carry goes through, for this one where the claim is lifted.

use std::fs;
use std::path::PathBuf;

use serde_json::json;
use tokio::time::Instant;

use super::rouse::{hold_of, lands, line, looked, parked_worker_machine, woken_for};
use crate::node::Shared;
use crate::store::memory::Memory;

/// The mark of a claim beside hold 5e551011.
fn mark_of(shared: &Shared<Memory>) -> PathBuf {
    shared.held.join("5e551011.claimed")
}

/// Claims hold 5e551011 as its node does for a carry it runs: the
/// mark beside the hold's record, naming the carry, its run and this
/// process as the claimer.
fn claims(shared: &Shared<Memory>) {
    let mark = json!({
        "carry": "carry-0123456789abcdef",
        "run": "packs-05f6-1",
        "pid": std::process::id(),
        "pid_started": 500,
    });
    fs::write(mark_of(shared), mark.to_string()).expect("the mark is laid");
}

// Until a carry could pack a session at rest, a hold was woken by
// whatever reached it first, and the node settled the line it woke
// it for. Under a claim that wake starts nothing, its holder keeping
// it until the mark goes, and the line settled here is one the
// machine the session lands on is then told it took: it lands
// parked and never hears it.
#[tokio::test]
async fn a_line_that_lands_for_a_claimed_hold_wakes_it_only_once_the_claim_is_lifted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    claims(&shared);

    let owed = lands(&shared, &line(1_000, "@3WRKR5", "question")).await;

    assert_eq!(
        woken_for(&wake),
        None,
        "no wake is written for a hold its node claimed, whatever lands for its session"
    );
    let settled = fs::read_to_string(shared.held.join("roused")).unwrap_or_default();
    assert!(
        !settled.contains(&owed),
        "and the line {owed} is settled for nobody while the claim stands: {settled}"
    );

    fs::remove_file(mark_of(&shared)).expect("the claim is lifted");
    shared.rouse(Instant::now());
    looked(&shared).await;

    assert_eq!(
        woken_for(&wake),
        Some(owed),
        "the claim lifted, its session is woken here for the line it was owed all along"
    );
}

// A hold's own time is the node's to keep, and a carry that packs
// its session takes that time with it. Woken here under the claim,
// the time would be spent on a machine the session is leaving.
#[tokio::test]
async fn a_claimed_holds_own_time_is_kept_until_the_claim_is_lifted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    let ago = |minutes: i64| {
        let at = jiff::Timestamp::now().as_millisecond() - minutes * 60_000;
        jiff::Timestamp::from_millisecond(at)
            .expect("a time")
            .to_string()
    };
    let time = shared.held.join("5e551011.wakes");
    fs::write(&time, format!("{}\n{}\n", ago(1), ago(120))).expect("the time is kept");
    let _ = fs::remove_file(shared.held.join("its-time.woke"));
    claims(&shared);

    shared.rouse(Instant::now());

    assert_eq!(
        woken_for(&wake),
        None,
        "a time that came under a claim wakes nothing here"
    );
    assert!(
        time.exists(),
        "and stays kept, so it wakes its session where the carry leaves it"
    );

    fs::remove_file(mark_of(&shared)).expect("the claim is lifted");
    // The look just made is forgotten, so this one lists the folder
    // as one a minute later would.
    let _ = fs::remove_file(shared.held.join("its-time.woke"));
    shared.rouse(Instant::now());

    assert_eq!(
        woken_for(&wake).as_deref(),
        Some("its-time"),
        "the claim lifted, its time wakes it here"
    );
}
