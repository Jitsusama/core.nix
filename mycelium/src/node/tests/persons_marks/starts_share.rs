//! The share the starts a node began keep their marks in: 256 at
//! most, all together, the oldest going first whether or not a
//! session was answered it.

use super::started::{SESSION, begun, its_pi, was_started};
use super::steered::skiff_listening;
use super::*;

// The store is bounded so nothing asked often grows the node, and a
// start's mark a session was answered is no exception: it counts in
// the starts' share as any does, and goes first where it is the
// oldest, so a node that begins many starts keeps the newest 256.
#[tokio::test]
async fn the_starts_share_lets_its_oldest_mark_go_first_whether_or_not_it_was_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dir = fs::canonicalize(dir.path()).expect("its whole path");
    let skiff = skiff_listening(&dir);
    let pi = its_pi(&skiff);
    let of = |nth: usize| json!({"words": [format!("make tea {nth}")]});
    let (oldest, _held) = begun(&skiff, &dir, of(0)).await;
    let answer = said(&pi, &was_started(SESSION, &oldest)).await;
    assert!(
        answer
            .pointer("/Ok/WasStarted/at")
            .is_some_and(Value::is_i64),
        "wanted the oldest start's mark answered to its session: {answer}"
    );
    let mut next = None;
    for nth in 1..=256 {
        // Each start's holder is let go as the next begins.
        let (sha, _held) = begun(&skiff, &dir, of(nth)).await;
        let _ = next.get_or_insert(sha);
    }
    assert_eq!(
        said(&pi, &was_started(SESSION, &oldest)).await,
        none_of("WasStarted"),
        "wanted the oldest of 257 let go, though its session was answered it"
    );
    let next = next.expect("the second start's sum");
    let answer = said(&pi, &was_started(SESSION, &next)).await;
    assert!(
        answer
            .pointer("/Ok/WasStarted/at")
            .is_some_and(Value::is_i64),
        "wanted the second of 257 kept: {answer}"
    );
}
