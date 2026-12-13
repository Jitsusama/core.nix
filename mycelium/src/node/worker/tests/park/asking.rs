//! What a hold's seat is told of the asking of its start: how the
//! hold it was asked from stood and what that hold's session said
//! was typed, as the book's line keeps them, and neither of a hold
//! that named another program to start next.

use serde_json::{Value, json};

use super::super::asker::asked;
use super::super::reads::{client_with, worker_machine};
use super::{AT, booked, told};
use crate::node::worker::Holdings;

// The person's word, 11 December 2026: a seat a cell started to do a
// review he typed for waited for a second word from him. Its node
// tells it, with who started it, what the asking cell said he typed
// and how that cell's hold stood as the start was counted, so it can
// tell his terminal was on that cell then.
#[tokio::test]
async fn a_session_is_told_how_its_askers_hold_stood_and_what_that_asker_said_was_typed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    let typed = json!({"line": "7e".repeat(32), "at": AT - 9_000, "changes": ["harbour#12"]});
    let words = "0a".repeat(32);
    let since = "2026-12-11T15:38:00Z";

    // A sprout this node counted for a hold of its own.
    let here = json!({
        "at": AT, "by": {"Agent": "strict"}, "started_by": "OSPREY", "sprouted_from": "b0b0d1ce",
        "asked": {"by": {"cell": "OSPREY"}, "at": AT, "words": words,
                  "joined": 0, "unjoined_since": since, "typed": typed},
    });
    booked(&session, here.clone(), "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(own["by"], json!({"cell": "OSPREY"}), "{answer}");
    assert_eq!(own["typed"], typed, "the asking cell's word: {answer}");
    let stood = json!({"address": "OSPREY", "at": AT, "words": words,
                       "joined": 0, "unjoined_since": since});
    assert_eq!(own["asked_of"], stood, "the node's own reading: {answer}");
    assert_eq!(own.get("asked"), None, "no other node said it: {answer}");

    // Its maker's relay says which machine's node read the hold, and
    // nothing typed where that cell said none.
    let relayed = json!({
        "at": AT + 5, "by": "Person", "started_by": null, "relayed_from": "kestrel",
        "asked": {"by": {"cell": "HERON1"}, "at": AT + 1, "words": words, "joined": 2},
    });
    booked(&session, relayed, "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    let stood = json!({"address": "HERON1", "at": AT + 1, "words": words,
                       "joined": 2, "from": "kestrel"});
    assert_eq!(own["asked_of"], stood, "{answer}");
    assert_eq!(own.get("typed"), None, "{answer}");
    assert_eq!(
        own["asked"]["from"], "kestrel",
        "beside who asked: {answer}"
    );

    // A line that keeps who asked and no count of terminals says
    // nothing of a hold.
    let uncounted = json!({
        "at": AT + 6, "by": "Person", "started_by": null, "relayed_from": "kestrel",
        "asked": {"by": {"cell": "HERON1"}, "at": AT + 2, "words": words},
    });
    booked(&session, uncounted, "skiff", "5e551011");
    let answer = told(&session).await;
    let own = &answer["Ok"]["StartedOwn"];
    assert_eq!(own["asked"]["by"], json!({"cell": "HERON1"}), "{answer}");
    assert_eq!((own.get("asked_of"), own.get("typed")), (None, None));

    // A hold that named another program to start next is told neither:
    // which program asks now is not the node's to tell.
    let mut newest = here;
    newest["at"] = json!(AT + 7);
    booked(&session, newest, "skiff", "5e551011");
    let answer = told(&session).await;
    assert_eq!(
        answer["Ok"]["StartedOwn"]["typed"], typed,
        "told until then"
    );
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "another"]}});
    let (_, named) = asked(client_with(&session, &Holdings::default()), naming).await;
    let answer = told(&session).await;
    let own: &Value = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        (own.get("asked_of"), own.get("typed")),
        (None, None),
        "once it named another ({named}): {answer}"
    );
}
