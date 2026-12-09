//! What a node answers a read of whether the person is at the
//! machine that made its own: what that machine last said, as its
//! link's end kept it, and nothing of any other machine.
//!
//! The ask and the word are spelt here as they cross, so these tests
//! name nothing that came with them.

use super::makers::{Keeps, MAKER, a_room};
use super::*;

/// What `room` answers the read, as its line's JSON.
fn asked(room: &Shared<Memory>) -> Value {
    let ask: Request =
        serde_json::from_value(json!("HereMark")).expect("a node's socket takes the ask");
    serde_json::to_value(room.answer(ask)).expect("an answer")
}

/// Keeps in `room`'s store what `machine` said of itself, `mark`
/// with it.
fn said_by(room: &Shared<Memory>, machine: &str, mark: &Value) {
    let measured = facts::measure(machine, &facts::Sources::nowhere());
    let mut said = serde_json::to_value(measured).expect("a machine is JSON");
    said["here_mark"] = mark.clone();
    let said: facts::Machine = serde_json::from_value(said).expect("a machine as it crosses");
    room.store.put_machine(&said).expect("its word is kept");
}

#[tokio::test]
async fn a_room_answers_what_the_machine_that_made_it_said_of_the_person() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (room, _fenced) = a_room(dir.path(), Keeps::AsAWorker, false);
    let none = json!({"Ok": {"HereMark": null}});
    assert_eq!(asked(&room), none, "its maker has said none");
    said_by(
        &room,
        "wren",
        &json!({"mark": "here", "written": 5, "heard": 6}),
    );
    assert_eq!(asked(&room), none, "another machine's is none of it");
    let away = json!({
        "mark": "away", "written": 1_796_835_000_000_i64, "heard": 1_796_835_060_000_i64,
    });
    said_by(&room, MAKER, &away);
    assert_eq!(
        asked(&room),
        json!({"Ok": {"HereMark": away}}),
        "the word, when its file was written and when it was heard here"
    );
    fs::remove_file(dir.path().join("state").join("made-by")).expect("its record goes");
    assert_eq!(asked(&room), none, "a node that reads no maker for itself");
}
