use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use super::*;

/// Long past any wait a case here makes, so a gate that never lets a
/// thread through fails its case and doesn't hang it.
const TOO_LONG: Duration = Duration::from_secs(20);

/// Run `work` on a thread a round of `most` holds, and give what it
/// answers, or fail where it hasn't answered in time.
fn held<T: Send + 'static>(round: &Arc<Round>, work: impl FnOnce() -> T + Send + 'static) -> T {
    let (answer, answered) = mpsc::channel();
    let round = Arc::clone(round);
    std::thread::spawn(move || {
        held_by(&round);
        let _ = answer.send(work());
    });
    answered
        .recv_timeout(TOO_LONG)
        .expect("a thread at the gate never answered")
}

#[test]
fn no_more_build_here_at_once_than_the_rounds_count() {
    let round = Round::of(2);
    let going = Arc::new(AtomicUsize::new(0));
    let most = Arc::new(AtomicUsize::new(0));
    let (ended, ends) = mpsc::channel();
    for _ in 0..8 {
        let (round, going, most, ended) = (
            Arc::clone(&round),
            Arc::clone(&going),
            Arc::clone(&most),
            ended.clone(),
        );
        std::thread::spawn(move || {
            held_by(&round);
            let place = built(&|| false);
            let now = going.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            // Long enough for every other build to be waiting.
            std::thread::sleep(Duration::from_millis(30));
            going.fetch_sub(1, Ordering::SeqCst);
            let _ = ended.send(matches!(place, Ok(Some(_))));
        });
    }
    let places: Vec<bool> = (0..8)
        .map(|_| {
            ends.recv_timeout(TOO_LONG)
                .expect("a build was never let through")
        })
        .collect();
    assert_eq!(places, [true; 8], "a build held by a round took no place");
    assert_eq!(
        most.load(Ordering::SeqCst),
        2,
        "a round of two didn't hold eight builds to two at once"
    );
}

#[test]
fn a_thread_no_round_holds_waits_for_nothing() {
    let round = Round::of(1);
    let first = Arc::clone(&round)
        .enter(false, ASKS_EVERY, &|| false)
        .expect("a round of one gave its one place to nobody");
    // This thread was never told a round holds it.
    assert!(
        matches!(built(&|| false), Ok(None)),
        "a thread no round holds took a place, or waited for the one held"
    );
    assert!(
        matches!(named(&|| false), Ok(None)),
        "a thread no round holds took a place to name"
    );
    drop(first);
    assert!(
        held(&round, || matches!(built(&|| false), Ok(Some(_)))),
        "a place given back wasn't given again"
    );
}

#[test]
fn naming_and_building_each_keep_a_count_of_their_own() {
    let round = Round::of(1);
    let building = Arc::clone(&round)
        .enter(false, ASKS_EVERY, &|| false)
        .expect("no place to build");
    assert!(
        held(&round, || matches!(named(&|| false), Ok(Some(_)))),
        "a build under way kept a derivation from being named"
    );
    drop(building);
}

#[test]
fn a_run_wanted_no_longer_leaves_the_gate_and_takes_no_place() {
    let round = Round::of(1);
    let first = Arc::clone(&round)
        .enter(false, ASKS_EVERY, &|| false)
        .expect("no place to build");
    let asked = AtomicBool::new(false);
    let second = round.enter(false, Duration::from_millis(10), &|| {
        asked.store(true, Ordering::SeqCst);
        true
    });
    assert_eq!(
        second.err(),
        Some(Unwanted),
        "a run wanted no longer was given a place, or waited on"
    );
    assert!(asked.load(Ordering::SeqCst), "the gate never asked");
    drop(first);
    assert!(
        round.enter(false, ASKS_EVERY, &|| true).is_ok(),
        "a place that is free was kept from a run, which is asked of only while it waits"
    );
}

#[test]
fn the_time_waited_for_a_place_is_told_once() {
    let round = Round::of(1);
    let (none, some, after) = held(&round, {
        let round = Arc::clone(&round);
        move || {
            let none = waited();
            let first = built(&|| false);
            let freed = std::thread::spawn({
                let round = Arc::clone(&round);
                move || {
                    held_by(&round);
                    built(&|| false).is_ok()
                }
            });
            std::thread::sleep(Duration::from_millis(60));
            drop(first);
            assert!(freed.join().unwrap_or(false), "the second build never went");
            // This thread's own wait: a second place behind one it frees late.
            let held = round.enter(false, ASKS_EVERY, &|| false);
            let waiter = std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(60));
                drop(held);
            });
            let second = built(&|| false);
            let _ = waiter.join();
            drop(second);
            (none, waited(), waited())
        }
    });
    assert_eq!(
        none,
        Duration::ZERO,
        "a thread that never waited says it did"
    );
    assert!(
        some >= Duration::from_millis(40),
        "a wait of sixty milliseconds was told as {some:?}"
    );
    assert_eq!(after, Duration::ZERO, "a wait was told twice");
}
