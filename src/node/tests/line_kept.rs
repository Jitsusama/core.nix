//! The line of a hold, kept as a session is found in it: at the
//! judgement that first finds the seat, and by no clock, the
//! minute's look staying as the sweep that mends one missed.

use super::comes_back::{holds, keeping, line, stands_in};
use super::*;

// What the event rests on: a judgement that finds every seat as the
// one before found it writes nothing, so a line a hand took away
// stays away until the minute's look, which lays it again.
#[tokio::test]
async fn a_judgement_that_finds_no_seat_anew_writes_no_line_and_the_look_mends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = keeping(dir.path(), &store);
    holds(dir.path(), "a1", &json!({}));
    stands_in(&store, dir.path(), ("s-a1", "LANE01"), "a1", &json!({}));
    skiff.read_sessions();
    // Taken by a hand, where one was there to take.
    let _ = fs::remove_file(dir.path().join("comes-back").join("a1.json"));

    skiff.read_sessions();
    assert!(
        line(dir.path(), "a1").is_none(),
        "a judgement that seats nobody anew writes nothing"
    );
    skiff.tell_idle();
    let kept = line(dir.path(), "a1").expect("the look lays it again");
    assert_eq!(kept["session"], json!("s-a1"), "{kept}");
}
