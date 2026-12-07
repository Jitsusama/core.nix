//! The tests of how a take went, as a room's session asks it through
//! the worker socket: what that socket never takes of a build, who is
//! answered, and how an ask of a room beside crosses the link.

use serde_json::{Value, json};
use tokio::task::JoinHandle;

use super::{client_of, room};
use crate::node::Shared;
use crate::store::memory::Memory;
use crate::wire::{NO_SUCH_ASK, Request};

/// What `room` answers this process `ask`, a connection's first line,
/// once it does: asked on a thread of its own, as a seat's command
/// waits on its answer.
fn asked(room: &Shared<Memory>, ask: Value) -> JoinHandle<Value> {
    let mut seat = client_of(room);
    tokio::task::spawn_blocking(move || seat.ask(&ask))
}

/// Why `room` refuses this process `ask`, a connection's first line.
async fn refused(room: &Shared<Memory>, ask: &Value) -> String {
    let answer = asked(room, ask.clone()).await.expect("the seat's run");
    answer["Err"]
        .as_str()
        .unwrap_or_else(|| panic!("{ask} is refused: {answer}"))
        .to_owned()
}

// KP0L6A 4b166023, 7 December 2026: a seat on a room may come to ask
// how a room's take went, and nothing else of a build. So what moves
// one stays no ask of the worker socket, for a hold that reads the
// realm as for any: a take, the mark that holds a room to its build,
// and an update.
#[tokio::test]
async fn the_worker_socket_moves_no_build_and_lays_no_mark() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let build = "/nix/store/bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb-mycelium";
    let moves = [
        json!({"Take": {"machine": "skiff", "kind": "mycelium", "path": build}}),
        json!({"Stays": {"machine": "skiff", "lift": false}}),
        json!({"Stays": {"machine": "skiff", "lift": true}}),
        json!({"Update": {"machine": "skiff"}}),
    ];
    for ask in &moves {
        // Each a line the node's own socket reads, so none is
        // refused for want of reading (council 000198, F9).
        assert!(
            serde_json::from_value::<Request>(ask.clone()).is_ok(),
            "{ask} is an ask of a node's own socket"
        );
        let why = refused(&room, ask).await;
        assert!(
            why.starts_with(NO_SUCH_ASK),
            "{ask} opens no connection of the worker socket: {why}"
        );
    }
    // Nor after a read of the realm, on the connection that read.
    for ask in moves {
        let mut seat = client_of(&room);
        let answers = tokio::task::spawn_blocking(move || {
            let read = seat.ask(&json!("Builders"));
            (read, seat.ask(&ask), ask)
        });
        let (read, after, ask) = answers.await.expect("the seat's run");
        assert_eq!(read, json!({"Ok": {"Builders": []}}), "it reads the realm");
        assert!(
            after["Err"]
                .as_str()
                .is_some_and(|why| why.starts_with("not a read of the realm")),
            "{ask} is no read of the realm: {after}"
        );
    }
}
