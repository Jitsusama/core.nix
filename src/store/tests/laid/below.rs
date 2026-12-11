//! What a store puts away as a node stops, where a presence laid
//! by hand says earlier runs saw its machine gone for less than
//! no time.
//!
//! Not run here: a start's sweep, and a stop's sweep over the
//! memory store, which is asked to put away directly.

use super::ahead::laid_with;
use super::*;
use crate::store::memory;

const MINUTE: i64 = 60 * 1000;

/// The marks of a machine dropped and seen gone at `left`, with
/// `earlier` laid as what earlier runs saw.
fn marks(left: i64, earlier: i64) -> Value {
    json!({"unreachableSince": left, "unreachableSeen": left, "unreachableSeenFor": earlier})
}

/// What the one presence `store` holds says after a put-away at
/// `at`: its seen, and what is put away of all runs less the time
/// from `left` to `at`, which this run saw.
fn put_away(store: &impl Store, left: i64, at: i64) -> (Option<Value>, Option<i64>) {
    let held = store.presences();
    assert_eq!(held.len(), 1, "the one presence reads: {held:?}");
    let said = &held[0].body;
    let all = said.get("unreachableSeenFor").and_then(Value::as_i64);
    (
        said.get("unreachableSeen").cloned(),
        all.map(|all| all - (at - left)),
    )
}

/// The same of the folders, after a stop's sweep ten minutes past
/// the drop.
fn the_folders_put_away_over(earlier: i64) -> (Option<Value>, Option<i64>) {
    let left = now() - 10 * MINUTE;
    let (_dir, store, _file) = laid_with(&marks(left, earlier));
    let at = now();
    crate::store::stop_seeing_out_of_reach(&store, at - 60 * MINUTE, at)
        .expect("swept as a node's stop sweeps");
    put_away(&store, left, at)
}

/// The same of the memory store, asked to put away ten minutes
/// past the drop.
fn the_memory_store_puts_away_over(earlier: i64) -> (Option<Value>, Option<i64>) {
    let left = now() - 10 * MINUTE;
    let mut said = json!({"session": "stray", "addresses": ["LONE01"], "groups": [],
                          "state": "listening"});
    let fields = said.as_object_mut().expect("an object");
    fields.extend(marks(left, earlier).as_object().expect("marks").clone());
    let fake = memory::Memory::default();
    fake.start_elsewhere("stray", "skiff", said);
    let at = left + 10 * MINUTE;
    fake.put_away_unreachable("stray", "skiff", at)
        .expect("put away");
    put_away(&fake, left, at)
}

// The security read of #2540 (2026-12-11): a figure below nothing
// was added to whole, so the sum put away was still short by it.
#[test]
fn a_stop_puts_away_what_its_run_saw_over_a_time_seen_laid_below_nothing() {
    assert_eq!(
        the_folders_put_away_over(5 * MINUTE),
        (None, Some(5 * MINUTE)),
        "five minutes of earlier runs are added to, as they were"
    );
    for below in [-1, -5 * MINUTE, -1_000_000_000_000_000, i64::MIN] {
        assert_eq!(
            the_folders_put_away_over(below),
            (None, Some(0)),
            "{below} laid of earlier runs: what this run saw is put away alone"
        );
    }
}

#[test]
fn the_memory_store_puts_away_what_is_seen_over_a_time_seen_laid_below_nothing() {
    assert_eq!(
        the_memory_store_puts_away_over(5 * MINUTE),
        (None, Some(5 * MINUTE)),
        "five minutes of earlier runs are added to, as they were"
    );
    for below in [-1, -5 * MINUTE, -1_000_000_000_000_000, i64::MIN] {
        assert_eq!(
            the_memory_store_puts_away_over(below),
            (None, Some(0)),
            "{below} laid of earlier runs: what is seen is put away alone"
        );
    }
}
