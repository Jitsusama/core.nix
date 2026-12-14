//! A quest's ask as a node hands it to a link another machine
//! dialled: where the session that asked runs crosses the node's
//! socket with it, each word the node said and no other.

use super::*;

// The machine above a worker judges a session by its own book only
// where it hears which hold the asker runs in, with the session
// listed there where there is one. A worker's link is one the
// machine above dialled, so the hold and the session the worker's
// node names reach it only where they cross this socket.
#[test]
fn where_a_session_runs_crosses_the_nodes_socket_with_its_quests_ask() {
    let by = "the worker's session in 5e551011";
    let whole = json!({
        "quest": "QEST-20261101-OSPREY", "by": by,
        "held": "5e551011", "below": "ab12cd34", "session": "01a1",
    });
    let bare = json!({"quest": "QEST-20261101-OSPREY", "document": "README.md", "by": by});
    for said in [whole, bare] {
        let said = json!({"Hypha": said});
        let carried: Carried = serde_json::from_value(said.clone()).expect("the ask reads");
        assert_eq!(
            crossing(carried.asked().0),
            Some(said),
            "handed on as it was said, with no word where none was"
        );
    }
}
