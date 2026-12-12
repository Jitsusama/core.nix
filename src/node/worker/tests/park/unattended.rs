//! Whether nobody attends a hold's session, as the session that runs
//! in it is told beside who started the hold: what its node's book
//! of starts keeps of that start, and nothing a session says.

use serde_json::json;

use super::super::reads::room;
use super::{AT, booked, told};

// The word is a start's own, by the lead's ruling of 11 December
// 2026: a hold started anew under the same id by a start that says
// nothing is told nothing of it, as the newest start under its id
// is the one it runs in.
#[tokio::test]
async fn a_seat_is_told_nothing_of_it_once_a_newer_start_of_its_hold_says_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let said = json!({"at": AT, "by": {"Agent": "strict"}, "started_by": "OSPREY",
                      "unattended": true});
    booked(&room, said, "skiff", "5e551011");
    let unsaid = json!({"at": AT + 5, "by": {"Agent": "strict"}, "started_by": "OSPREY"});
    booked(&room, unsaid, "skiff", "5e551011");
    assert_eq!(
        told(&room).await,
        json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": {"cell": "OSPREY"},
            "at": AT + 5,
        }}}),
        "the newest start of its hold says nothing of it"
    );
}
