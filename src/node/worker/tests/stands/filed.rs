//! What a room's node makes of a line its store holds as filed: one
//! a link took as sent further back than that link could bring, and
//! kept in its day's folder saying so ([`crate::link`]). The node
//! finds it only by reading its store whole, since no change is told
//! of it.
//!
//! A node reads its clock, not a test's, so the lines here are sent
//! near now.

use serde_json::json;

use super::rouse::{hold_of, looked, parked_room};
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
async fn a_line_filed_here_wakes_no_seat_when_the_store_is_read_again() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let (shared, _holdings) = parked_room(room.path()).await;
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
