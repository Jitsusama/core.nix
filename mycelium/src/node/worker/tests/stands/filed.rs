//! What a worker machine's node makes of a line its store holds as
//! filed: one a link took as sent further back than that link could
//! bring, and kept in its day's folder saying so ([`crate::link`]).
//! The node finds it only by reading its store whole, since no
//! change is told of it.
//!
//! A node reads its clock, not a test's, so the lines here are sent
//! near now.

use serde_json::json;

use super::rouse::{hold_of, looked, parked_worker_machine};
use super::roused::sent;
use crate::store::Store as _;

// A node that reads its store again, as it does where its watch
// lost some lines, takes each line it doesn't hold as one that
// landed while it ran and wakes its session for it, whenever it was
// sent. A filed line is one it never held, so a read that follows a
// filing would wake the session the filing is to leave asleep. The
// node holds a filed line, so no later read opens it again, and
// wakes nobody for it.
#[tokio::test]
async fn a_line_filed_here_wakes_no_session_when_the_store_is_read_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    shared.read_messages();
    looked(&shared).await;
    let mut line = sent(75 * 60_000, &["@3WRKR5"]);
    line["filed"] = json!(true);
    let id = line["id"].as_str().expect("a line's id").to_owned();
    let filed = shared.store.file_message(&id, &line);
    assert!(matches!(filed, Ok(true)), "the line is filed: {filed:?}");
    shared.read_messages();
    looked(&shared).await;
    assert!(!wake.exists(), "a line filed here woke its session");
    assert!(
        shared.lock().state.holds_message(&id),
        "the node holds it, so it reads it no second time"
    );
}

// A line that names another realm is no message of this one, and
// the node holds none found by any other road. A filed one held
// with the rest would be answered as this realm's where a session
// reads what was said lately, so the node holds no such line.
#[tokio::test]
async fn a_filed_line_for_another_realm_is_held_as_no_message_of_this_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    // Read once before, so the read below is one made again, which
    // takes every line it finds whenever it was sent.
    shared.read_messages();
    looked(&shared).await;
    let mut line = sent(75 * 60_000, &["@3WRKR5"]);
    line["filed"] = json!(true);
    line["forRealm"] = json!("home");
    let id = line["id"].as_str().expect("a line's id").to_owned();
    let filed = shared.store.file_message(&id, &line);
    assert!(matches!(filed, Ok(true)), "the line is filed: {filed:?}");
    shared.read_messages();
    looked(&shared).await;
    assert!(
        !wake.exists() && !shared.lock().state.holds_message(&id),
        "a filed line for another realm woke a session or is held as this realm's"
    );
}

// The watch tells of any file laid at the top of the messages
// folder, whatever it holds, and a closed folder reads a line
// behind its copy, so a file any account lays under a filed line's
// id would have the node read the filed line by that one change as
// a line that landed: held, told to every hearer, its session
// woken. A filed line is told to nobody by that road either.
#[tokio::test]
async fn a_filed_line_told_of_as_one_change_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_worker_machine(dir.path()).await;
    let (_, wake, _) = hold_of(&shared);
    shared.read_messages();
    looked(&shared).await;
    let mut line = sent(75 * 60_000, &["@3WRKR5"]);
    line["filed"] = json!(true);
    let id = line["id"].as_str().expect("a line's id").to_owned();
    let filed = shared.store.file_message(&id, &line);
    assert!(matches!(filed, Ok(true)), "the line is filed: {filed:?}");
    shared.read_message(&id);
    looked(&shared).await;
    assert!(
        !wake.exists() && !shared.lock().state.holds_message(&id),
        "a filed line read by one change woke a session or is held as one that landed"
    );
}
