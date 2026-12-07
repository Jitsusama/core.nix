//! Where the worker socket's reads are answered: the sessions and the
//! machines apart from the thread every link's hearing and sending
//! shares, as the node's own socket answers them, and the builders on
//! it.

use std::time::Duration;

use serde_json::json;

use super::{client_of, room};
use crate::node::{ANSWERED_HERE, AS_A_LINE_BEGINS};

/// How long a case waits for an answer that may never come.
const PATIENCE: Duration = Duration::from_secs(30);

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

// Pinned before a reader waiting on its answer is listened to for its
// hanging up: one that ends its sending once it has asked, and reads
// on, has not hung up.
#[tokio::test]
async fn a_reader_that_ends_its_sending_once_it_has_asked_still_hears_its_answer() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&room);
    // Both before the node has run, so it meets them together.
    reader.say(&json!("Machines"));
    reader
        .writing
        .shutdown(std::net::Shutdown::Write)
        .expect("its sending ends");
    let read = tokio::task::spawn_blocking(move || reader.patient(PATIENCE).next())
        .await
        .expect("read");
    assert!(read["Ok"]["Machines"].is_array(), "{read}");
}

// Pinned with it: what a reader sends while its answer is in the making
// is its next ask, answered after it.
#[tokio::test]
async fn asks_sent_together_are_each_answered_in_the_order_sent() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), Some("\"fence\""));
    let mut reader = client_of(&room);
    for ask in ["Sessions", "Builders", "Machines"] {
        reader.say(&json!(ask));
    }
    let read = tokio::task::spawn_blocking(move || {
        let mut reader = reader.patient(PATIENCE);
        [reader.next(), reader.next(), reader.next()]
    })
    .await
    .expect("read");
    let [sessions, builders, machines] = read;
    assert!(sessions["Ok"]["Sessions"].is_array(), "{sessions}");
    assert!(builders["Ok"]["Builders"].is_array(), "{builders}");
    assert!(machines["Ok"]["Machines"].is_array(), "{machines}");
}
