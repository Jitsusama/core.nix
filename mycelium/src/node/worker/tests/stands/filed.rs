//! What a room's node makes of a line its store holds as filed: one
//! a link took as sent further back than that link could bring, and
//! kept in its day's folder saying so ([`crate::link`]). The node
//! finds it only by reading its store whole, since no change is told
//! of it.
//!
//! A node reads its clock, not a test's, so the lines here are sent
//! near now.

use serde_json::json;

use super::rouse::{hold_of, looked, parked_worker_machine};
use super::roused::sent;
use crate::store::Store as _;

// Council 000130 (F17, F23), 8 December 2026: a node that reads its
// store again, as it does where its watch lost some lines, took
// each line it didn't hold as one that landed while it ran and woke
// its seat for it, whenever it was sent. A filed line is one it
// never held, so the read that followed a filing woke the seat the
// filing was to leave asleep. The node holds a filed line, so no
// later read opens it again, and wakes nobody for it.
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
    assert!(!wake.exists(), "a line filed here woke its seat");
    assert!(
        shared.lock().state.holds_message(&id),
        "the node holds it, so it reads it no second time"
    );
}

// Council 000136 (F4, F9): a line that names another realm is no
// message of this one, and the node holds none found by any other
// road. A filed one was held with the rest, where a session's read
// of what was said lately answered it as this realm's.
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
        "a filed line for another realm woke a seat or is held as this realm's"
    );
}

// Council 000137 (F11): the watch tells of any file laid at the top
// of the messages folder, whatever it holds, and a closed folder
// reads a line behind its copy, so a file any account lays under
// a filed line's id had the node read the filed line by that one
// change as a line that landed: held, told to every hearer, its
// seat woken. A filed line is told to nobody by that road either.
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
        "a filed line read by one change woke a seat or is held as one that landed"
    );
}
