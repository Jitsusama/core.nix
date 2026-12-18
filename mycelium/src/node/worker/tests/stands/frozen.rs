//! A worker's session whose program is frozen where it stands as it
//! parks: its presence is kept as that of one that quit to park, by
//! the same mark, and taken over by the same program once it thaws.

use std::fs;

use serde_json::json;

use super::super::asker::asked;
use super::super::own::frozen::{holder, machine};
use super::super::reads::client_with;
use super::kept::{rests, said_as};
use super::{connects, stands};
use crate::node::worker::Holdings;

// VTE40Q's term (cb6a0be8): frozen is parked kept warm, and no third
// thing to any reader. The session says its park and closes every
// connection before it asks, so its presence stands as the hold
// still lives; once its holder says the hold parked, the node keeps
// that presence by its own mark, as it does after a quit, without
// waiting for its next look. Thawed, the program presents the same
// session again and takes over what stood.
#[tokio::test]
async fn a_session_frozen_as_it_parks_is_kept_as_one_that_quit_to_park() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = machine(dir.path(), true);
    let holdings = Holdings::default();
    let _holder = holder(&shared.held, "Frozen");
    let hold = shared.held.join("5e551011.json");
    let mark = shared.held.join("5e551011.kept");

    let parking = connects(&shared, &holdings, Some(500));
    said_as(&parking, "parked").expect("it is present, parked");
    parking.leave();
    assert!(
        !mark.exists(),
        "nothing is kept for a hold whose program runs"
    );
    assert!(
        stands(&shared.store, "05f6"),
        "its presence stands meanwhile"
    );

    let (_, parked) = asked(client_with(&shared, &holdings), json!({"ParkOwn": {}})).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "its hold is marked parked");
    let (_, frozen) = asked(client_with(&shared, &holdings), json!({"FreezeOwn": {}})).await;
    assert_eq!(frozen, json!({"Ok": "Frozen"}), "and its program frozen");
    let kept = fs::read_to_string(&mark).unwrap_or_default();
    assert_eq!(
        kept.trim(),
        "05f6",
        "the node marks the presence it keeps, at once"
    );
    assert!(stands(&shared.store, "05f6"), "which stands, parked");

    // Its holder thaws it at a wake: the record says its program runs
    // again, and the program presents as the session it is.
    rests(&hold, false);
    let thawed = connects(&shared, &holdings, Some(500));
    assert_eq!(
        said_as(&thawed, "idle"),
        Ok(()),
        "the same session, taken over"
    );
    assert!(stands(&shared.store, "05f6"), "present as before");
}
