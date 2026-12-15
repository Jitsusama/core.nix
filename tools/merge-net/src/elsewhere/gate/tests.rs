use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use super::*;

#[test]
fn no_more_build_here_at_once_than_the_most() {
    let gate = Gate::new();
    let (going, most, ran) = (
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    );
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                let place = gate.enter(2);
                assert!(place.is_some(), "a gate of two gave no place");
                let now = going.fetch_add(1, Ordering::SeqCst) + 1;
                most.fetch_max(now, Ordering::SeqCst);
                // Long enough for every other build to be waiting.
                std::thread::sleep(Duration::from_millis(30));
                going.fetch_sub(1, Ordering::SeqCst);
                ran.fetch_add(1, Ordering::SeqCst);
            });
        }
    });
    assert_eq!(
        ran.load(Ordering::SeqCst),
        8,
        "a build was never let through"
    );
    assert_eq!(
        most.load(Ordering::SeqCst),
        2,
        "a gate of two didn't hold eight builds to two at once"
    );
}

#[test]
fn a_gate_of_nought_holds_nobody() {
    let gate = Gate::new();
    let first = gate.enter(1);
    assert!(
        first.is_some(),
        "a gate of one gave its one place to nobody"
    );
    assert!(
        gate.enter(0).is_none(),
        "a gate told nought took a place, or waited for the one held"
    );
    drop(first);
    assert!(
        gate.enter(1).is_some(),
        "a place given back wasn't given again"
    );
}
