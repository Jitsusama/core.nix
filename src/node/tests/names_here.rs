//! A presence that names the machine reading it, as the node lists
//! it. A link carries what another machine says of its sessions, so
//! the hold, the starter and the holder's count such a presence's
//! body says are no machine's word of it: the node lists it held by
//! nobody, started by nobody and counted by nobody, where one that
//! names another machine is listed as its link wrote it. Whatever
//! host its body says, a room's look chooses no such session: the
//! node saw none run in a fence.

use super::carries_itself::skiff_room;
use super::room_eases::{as_a_room_beside, shares_its_quest};
use super::seated::QUEST;
use super::*;

/// A presence as a link writes one it carried from `machine`: held
/// as `held`, started by `starter` and joined by no terminal, as its
/// body says.
fn carried(session: &str, address: &str, (machine, held, starter): (&str, &str, &str)) -> Value {
    json!({"session": session, "addresses": [address], "groups": [],
           "busy": false, "state": "idle", "machine": machine,
           "at": jiff::Timestamp::now().to_string(),
           "heldAs": held, "startedByAs": starter, "joinedAs": {"joined": 0}})
}

/// What the node lists of `session`: its machine, its hold, its
/// starter and how many terminals are joined to it.
fn listed_of(
    node: &Shared<Memory>,
    session: &str,
) -> (String, Option<String>, Option<String>, Option<u32>) {
    let found = (node.lock().state.sessions().into_iter())
        .find(|one| one.id == session)
        .expect("the session is listed");
    (found.machine, found.held, found.started_by, found.joined)
}

// Read through the store and the node's own listing, where the harm
// was: a presence standing under skiff's own name on skiff claimed
// the hold its body named, and with it that hold's starter.
#[tokio::test]
async fn a_node_lists_no_hold_starter_or_count_of_a_presence_naming_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let present = [("s-kelp", "KELP01", json!({}), true)];
    let (skiff, store) = skiff_woven(dir.path(), &present);
    let reed = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
    store.start_elsewhere("s-reed", "skiff", reed);
    let wren = carried("s-wren", "WREN01", ("tern", "7e4a0b12", "QUAY"));
    store.start_elsewhere("s-wren", "tern", wren);
    skiff.read_sessions();
    assert_eq!(
        listed_of(&skiff, "s-reed"),
        ("skiff".to_owned(), None, None, None),
        "one naming skiff says none of the three on skiff"
    );
    assert_eq!(
        listed_of(&skiff, "s-wren"),
        (
            "tern".to_owned(),
            Some("7e4a0b12".to_owned()),
            Some("QUAY".to_owned()),
            Some(0)
        ),
        "and tern's is listed as its link wrote it, by its own words"
    );
}

// Our council on that listing (000253, 10 December 2026): the look
// keeps a park that no holder or host would wake, and the host is
// the body's own word, whatever machine the presence names. So one
// naming its reader that says a background host passes what keeps a
// session here for its hold and its screen, running or parked. What
// stops it is the fence: a room's node gives one only to a session
// whose hold is its own word, so the look lands such a session
// nowhere.
#[tokio::test]
async fn a_rooms_look_chooses_no_presence_naming_it_whatever_host_it_says() {
    for state in ["idle", "parked"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let store = Memory::default();
        let room = skiff_room(dir.path(), &store);
        shares_its_quest(dir.path());
        let mut says = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
        says["state"] = json!(state);
        says["quest"] = json!(QUEST);
        says["fence"] = json!("none");
        says["driven"] = json!(false);
        says["leases"] = json!({"background": true});
        says["hosted"] = json!({"host": "lantern-background"});
        store.start_elsewhere("s-reed", "skiff", says);
        room.read_sessions();
        over_its_processor(&dir.path().join("work.sock"));
        let line = last_look_beside(&room, &[], as_a_room_beside(dir.path())).await;
        assert_eq!(
            (&line["choice"], &line["why"]),
            (
                &json!("nothing"),
                &json!(
                    "REED01: \"the session doesn't say which fence it runs in, so where it \
                     lands can't be judged\""
                )
            ),
            "{state}, it passes for its host and is landed nowhere for its fence: {line}"
        );
    }
}
