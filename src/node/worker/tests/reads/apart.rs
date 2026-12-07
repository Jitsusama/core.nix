//! Where the worker socket's reads are answered: the sessions and the
//! machines apart from the thread every link's hearing and sending
//! shares, as the node's own socket answers them, and the builders on
//! it.

use serde_json::json;

use super::{client_of, room};
use crate::node::{ANSWERED_HERE, AS_A_LINE_BEGINS};

// A room's sessions reach the node through the worker socket alone,
// a watch of the cells asking every two seconds, and those answers
// were still made, and written as JSON, on the thread every
// link's hearing and sending shares, as the node's own socket's were.
#[tokio::test]
async fn a_read_through_the_worker_socket_is_answered_apart_from_the_nodes_thread() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let reader = client_of(&room);
    let written = std::rc::Rc::new(std::cell::Cell::new(0_u32));
    AS_A_LINE_BEGINS.set(Some(Box::new({
        let written = written.clone();
        move || written.set(written.get() + 1)
    })));
    let answered = ANSWERED_HERE.get();
    let asked = tokio::task::spawn_blocking(move || {
        let mut reader = reader;
        ["Machines", "Sessions", "Builders"].map(|ask| reader.ask(&json!(ask)))
    })
    .await
    .expect("asked");
    AS_A_LINE_BEGINS.set(None);
    let [machines, sessions, builders] = asked;
    assert!(machines["Ok"]["Machines"].is_array(), "{machines}");
    assert!(sessions["Ok"]["Sessions"].is_array(), "{sessions}");
    assert!(builders["Ok"]["Builders"].is_array(), "{builders}");
    assert_eq!(
        (ANSWERED_HERE.get() - answered, written.get()),
        (1, 1),
        "the builders' alone is made, and written, on the thread every link shares"
    );
}
