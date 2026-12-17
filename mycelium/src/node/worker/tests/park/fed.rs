//! What a hold's session is told its node was fed, where the node
//! asked the hold's start by itself for a desk that had no cell: as
//! the book's line keeps it, beside who started the hold, and no
//! longer once the hold named another program to start next.

use serde_json::{Value, json};

use super::super::asker::asked;
use super::super::reads::{client_with, worker_machine};
use super::{AT, booked, told};
use crate::node::worker::Holdings;

// A session the node started for a desk reads who started its hold
// as any does, and is answered that nobody it may name did. What
// the node was fed is the one word that tells it a desk's start from
// any other agent's no session claimed, and no ask can say it.
#[tokio::test]
async fn a_session_the_node_started_for_a_desk_is_told_what_the_node_was_fed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    let fed = json!({"source": "github", "change": "jsama/tern#12", "reason": "review-asked",
                     "since": "2026-11-18T08:00:00Z",
                     "ground": "unarranged, fed to the desk for the rest"});
    let line = json!({"at": AT, "by": {"Agent": "fence"}, "unattended": true, "fed": fed});
    booked(&session, line, "skiff", "5e551011");

    assert_eq!(
        told(&session).await,
        json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": "unknown",
            "unattended": true,
            "at": AT,
            "fed": fed,
        }}}),
        "what the node was fed, as its book's line keeps it, beside a starter it names none of"
    );

    // What its first program was told is no word of a program the
    // hold named to start next.
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "another"]}});
    let (_, named) = asked(client_with(&session, &Holdings::default()), naming).await;
    let answer = told(&session).await;
    let own: &Value = &answer["Ok"]["StartedOwn"];
    assert_eq!(
        (own.get("fed"), own.get("unattended")),
        (None, Some(&json!(true))),
        "once it named another ({named}) it is told nothing of a feeding, and still that \
         nobody attends it: {answer}"
    );
}
