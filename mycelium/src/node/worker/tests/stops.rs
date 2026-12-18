//! A stop's record asked kept or dropped through the worker socket:
//! no ask of that socket, so a session on a worker neither holds nor frees
//! a session there by its machine's stops folder.
//!
//! A worker's node keeps and drops a stop's record at the word of the
//! machine that made it, asked over that machine's link or at the node's
//! own socket ([`crate::stop_kept`]). A session reaches its node by the
//! worker socket alone, whose asks are a list of their own that holds none
//! of a stop.

use std::fs;

use serde_json::json;

use super::*;
use crate::wire::NO_SUCH_ASK;

// A desk's read of 10 December 2026: the worker socket's asks hold no
// `Stops`, read from the source and held by no test.
#[tokio::test]
async fn a_session_that_asks_a_stops_record_kept_or_dropped_is_asked_nothing_of_and_none_changes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let worker = dir.path().join("worker").join("socket");
    let stops = dir.path().join("stops");
    fs::create_dir(&stops).expect("its stops folder stands");
    let standing = stops.join("stop-1.json");
    let kept = "{\"id\":\"stop-1\",\"carried_from\":\"harbour\"}\n";
    fs::write(&standing, kept).expect("a stop stands there");
    let given = Given {
        stops: Some(stops.clone()),
        ..worker_beside(dir.path(), own_uid())
    };
    let (stop, node) = alone_with(&Memory::default(), &socket, given);
    tokio::task::spawn_blocking(move || {
        let dropping = json!({"machine": "skiff", "act": {"drop": "stop-1"}});
        let keeping = json!({"machine": "skiff", "act": {"keep": {"id": "stop-2"}}});
        // Each round's session is a session of its own, by a name of its
        // own: the node lets a session's presence go only once it has read
        // that session's close, so the same session presented again at once
        // may be refused as living still.
        let mut number = 0;
        for act in [dropping, keeping] {
            // As a client of the node's own socket says it, and as a
            // link's end hands it on for the machine that made this.
            let mut handed = act.clone();
            handed["from"] = json!("harbour");
            for asked in [act, handed] {
                let mut client = Client::connect(&worker);
                let refused = client.ask(&json!({"Stops": asked}));
                let why = refused["Err"].as_str().unwrap_or_default();
                assert!(
                    why.starts_with(NO_SUCH_ASK),
                    "before it is present: {refused}"
                );

                let mut client = Client::connect(&worker);
                number += 1;
                let (session, address) = (format!("01b{number}"), format!("7WRKR{number}"));
                let present = json!({"Presence": {"presence": presence(&session, &address)}});
                assert_eq!(client.ask(&present), json!({"Ok": "Present"}));
                let refused = client.ask(&json!({"Stops": asked}));
                let why = refused["Err"].as_str().unwrap_or_default();
                assert!(
                    why.starts_with(NO_SUCH_ASK),
                    "once it is present: {refused}"
                );
            }
        }
    })
    .await
    .expect("the seat's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");

    let names: Vec<_> = fs::read_dir(&stops)
        .expect("the folder is read")
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    assert_eq!(
        names,
        ["stop-1.json"],
        "nothing is kept and nothing dropped"
    );
    let read = fs::read_to_string(&standing).expect("the stop still stands");
    assert_eq!(read, kept, "as it stood");
}
