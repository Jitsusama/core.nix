//! How long a reader waits on a look: a look is made on a thread of
//! its own, so the reader whose ask begins one, and one that finds the
//! first under way, each wait no longer than the node's wait for it,
//! and a look past that goes on and is said once.

use std::time::{Duration, Instant};

use super::super::{Hyphae, MOST, Reading};
use super::{KESTRL, README, holds, write};

/// The lines of the log that say a look outlasted a reader's wait.
fn outlasted() -> Vec<String> {
    crate::lines::said()
        .into_iter()
        .filter(|line| line.contains("a look at the quest store is still under way"))
        .collect()
}

#[test]
fn a_reader_waits_on_a_look_under_way_no_longer_than_its_wait_and_the_log_says_so_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    write(dir.path(), &format!("{KESTRL}/README.md"), README);
    let wait = Duration::from_millis(500);
    let hyphae = Hyphae::held_to(Some(dir.path().to_owned()), MOST, wait);
    // A look that never ends, as on a store that stopped answering:
    // this stands in for its thread.
    hyphae.looking().under_way = Some(Instant::now());
    let began = Instant::now();
    assert_eq!(hyphae.ready(began), None);
    let waited = began.elapsed();
    assert!(
        waited >= wait,
        "the first look is waited for as long as the wait: {waited:?}"
    );
    assert!(
        hyphae.records().is_empty() && hyphae.reading() == Reading::NotYet,
        "and nothing is made up of a look that hasn't ended"
    );
    // Past its wait it holds no reader again, however many ask.
    let again = Instant::now();
    for _ in 0..3 {
        assert_eq!(hyphae.ready(Instant::now()), None);
    }
    let waited = again.elapsed();
    assert!(
        waited < wait,
        "a look past its wait is waited on by nobody: {waited:?}"
    );
    let said = outlasted();
    assert_eq!(said.len(), 1, "said once of one look: {said:?}");
}

#[tokio::test]
async fn a_look_goes_on_off_its_readers_thread_once_the_reader_has_waited_its_most() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = dir.path();
    // Enough quests that a look of them is under way still when a
    // reader that waits no time at all is answered.
    for at in 0..1_000 {
        write(store, &format!("QEST-{at:04}/README.md"), "# A Quest\n");
    }
    let hyphae = Hyphae::held_to(Some(store.to_owned()), MOST, Duration::ZERO);
    let mut told = hyphae.told();
    assert_eq!(hyphae.ready(Instant::now()), None);
    assert!(
        hyphae.looking().under_way.is_some(),
        "the look goes on though the reader that began it waits no longer"
    );
    let said = outlasted();
    assert_eq!(said.len(), 1, "and the log says it is under way: {said:?}");
    holds(&hyphae, &mut told, "QEST-0999").await;
    assert_eq!(
        (hyphae.records().len(), hyphae.reading()),
        (1_000, Reading::Read),
        "what it found is held once it ends, with nobody waiting on it"
    );
    // The next outlasts its reader's wait as that one did, and the
    // log isn't told the same of every look.
    assert_eq!(hyphae.ready(Instant::now() + Duration::from_secs(2)), None);
    let said = outlasted();
    assert_eq!(said.len(), 1, "said once while looks stay so: {said:?}");
}
