//! A hold marked parked through the worker socket, by the session that
//! runs in it: the node writes the mark, in a folder of holds that is
//! its alone, for the hold the kernel shows its asker below.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use serde_json::json;

use super::super::Holdings;
use super::asker::{asked, present};
use super::leases::refuses;
use super::reads::{client_with, room, room_below, started};

/// What a refusal says of a process that isn't the one that connected.
const TAKEN: &str = "can't be told from one that took its number since";

// 9R6RA6's finding f263790d, 5 December: a holder tells its program
// `MYCELIUM_PARKED`, a path in the node's folder of holds, which no
// session's account may write on a room. So a room's seat that quit to
// park couldn't say so, and the signal that ended a quit that hung
// ended its hold. The node writes the mark for it.
#[tokio::test]
async fn a_rooms_seat_marks_its_hold_parked_through_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let held = dir.path().join("held");
    let mark = crate::hold::parked(&held, "5e551011");
    let others = crate::hold::parked(&held, "b0b0d1ce");
    let parking = json!({"ParkOwn": {}});

    let first = client_with(&room, &Holdings::default());
    let (_, parked) = asked(first, parking.clone()).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "its own hold is marked");
    let written = fs::read(&mark).expect("the mark its holder reads");
    assert!(written.is_empty(), "empty, as a program writes it");
    let mode = fs::metadata(&mark).expect("the mark").permissions().mode();
    assert_eq!(mode & 0o077, 0, "and the node's alone");
    assert!(!others.exists(), "no other hold is marked");

    // Asked again while the mark stands, it is answered the same, and
    // of its asker's own hold whatever the ask goes on to say.
    let naming = json!({"ParkOwn": {"held": "b0b0d1ce"}});
    let (_, parked) = asked(client_with(&room, &Holdings::default()), naming).await;
    assert_eq!(
        parked,
        json!({"Ok": "Parked"}),
        "a mark that stands is left"
    );
    assert!(mark.exists() && !others.exists(), "its own, and no other's");

    // A seat asks on the connection that holds its presence, which
    // goes on after. Its holder took the mark away as the run ended.
    fs::remove_file(&mark).expect("the mark is taken away");
    let seat = present(&room, &Holdings::default(), "01c3").await;
    let (seat, parked) = asked(seat, parking.clone()).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "asked after a presence");
    assert!(mark.exists(), "it is marked again");
    let (_, tidies) = asked(seat, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");

    // What can't be a mark is said, never taken as written: a holder
    // counts none it can't take away, as a folder there.
    fs::remove_file(&mark).expect("the mark is taken away");
    fs::create_dir(&mark).expect("a folder stands in its place");
    let (_, refused) = asked(client_with(&room, &Holdings::default()), parking).await;
    assert!(
        refuses(&refused, "5e551011 couldn't be marked parked: "),
        "no mark is written: {refused}"
    );
}

// The hold is the one the kernel shows the asker below, so a process
// below none marks none.
#[tokio::test]
async fn a_process_in_no_hold_marks_none_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room_below(dir.path(), None, None);
    let held = dir.path().join("held");
    let (_, refused) = asked(
        client_with(&room, &Holdings::default()),
        json!({"ParkOwn": {}}),
    )
    .await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );
    for id in ["5e551011", "b0b0d1ce"] {
        assert!(
            !crate::hold::parked(&held, id).exists(),
            "{id} isn't marked"
        );
    }
}

// A process's number is taken again once it ends, and the one that
// took it may run in another hold: it marks none as the asker's, on a
// connection of its own or on one that holds a presence.
#[tokio::test]
async fn a_process_that_took_an_askers_number_marks_no_hold_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let mark = crate::hold::parked(&dir.path().join("held"), "5e551011");
    let client = client_with(&room, &Holdings::default());
    // The node has read who connected once its task waits on a line,
    // which one yield runs it to on this runtime's one thread.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"ParkOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    let seat = present(&room, &Holdings::default(), "01c3").await;
    started(dir.path(), 502);
    let (_, refused) = asked(seat, json!({"ParkOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process holds the presence by then: {refused}"
    );
    assert!(!mark.exists(), "and the hold isn't marked");
}
