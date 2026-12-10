//! A presence that names the machine reading it, as the node lists
//! it. A link carries what another machine says of its sessions, so
//! the hold, the starter and the holder's count such a presence's
//! body says are no machine's word of it: the node lists it held by
//! nobody, started by nobody and counted by nobody, where one that
//! names another machine is listed as its link wrote it. Nor is the
//! host its body says read, so a look easing the machine, a room's
//! or home's, chooses no such session: it is held by nobody and
//! hosted by nobody, so whether it is on a person's screen can't be
//! told, and parked, nothing would wake it.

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

// Our council on the host's mend (000256, 10 December 2026): a
// hosted session here is joined by the words its own presence says
// view it, which a launcher opens a window with. One that names
// its reader says no host, so none of its words is given as how to
// join it, where skiff's own session is joined by its own.
#[tokio::test]
async fn a_node_gives_no_words_to_join_a_presence_naming_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let view = ["node", "host-join.ts", "--view", "--session", "s-kelp"];
    let hosted = json!({"host": "work-attended", "conversation": "c-kelp", "view": view});
    let present = [("s-kelp", "KELP01", json!({"hosted": hosted.clone()}), true)];
    let (skiff, store) = skiff_woven(dir.path(), &present);
    let mut reed = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
    reed["hosted"] = hosted;
    store.start_elsewhere("s-reed", "skiff", reed);
    skiff.read_sessions();
    let joined_by = |session: &str| {
        let found = (skiff.lock().state.sessions().into_iter())
            .find(|one| one.id == session)
            .expect("the session is listed");
        skiff.attach(&found)
    };
    assert_eq!(
        joined_by("s-kelp"),
        Some(view.map(str::to_owned).to_vec()),
        "skiff's own is joined by the words its presence says view it"
    );
    assert_eq!(
        joined_by("s-reed"),
        None,
        "one naming skiff is given no words, its own or the node's"
    );
}

// Our councils on that listing (000253 and 000255, 10 December
// 2026): the look keeps a park that no holder or host would wake,
// and the host was the body's own word, whatever machine the
// presence named. So one naming its reader that said a background
// host passed what keeps a session here for its hold and its
// screen. It says no host now, as it says no hold, so the look
// keeps it for exactly that, whatever else its body claims: a
// fence, the wake of a hold the node said fenced, a host in the
// background or on a screen.
#[tokio::test]
async fn a_rooms_look_chooses_no_presence_naming_it_whatever_host_it_says() {
    let cases = [
        (
            "idle",
            "whether REED01 is on the person's screen can't be told",
        ),
        (
            "parked",
            "REED01 is parked where no holder or host would wake it",
        ),
    ];
    for host in ["lantern-background", "lantern"] {
        for (state, why) in cases {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let store = Memory::default();
            let room = skiff_room(dir.path(), &store);
            shares_its_quest(dir.path());
            let mut says = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
            says["state"] = json!(state);
            says["quest"] = json!(QUEST);
            says["fence"] = json!("fence");
            says["wake"] = json!(hold::wake(&room.held, "5e551011"));
            says["driven"] = json!(false);
            says["leases"] = json!({"background": true});
            says["hosted"] = json!({"host": host});
            store.start_elsewhere("s-reed", "skiff", says);
            room.read_sessions();
            over_its_processor(&dir.path().join("work.sock"));
            let line = last_look_beside(&room, &[], as_a_room_beside(dir.path())).await;
            assert_eq!(
                (&line["choice"], &line["why"]),
                (&json!("nothing"), &json!(why)),
                "{state} in {host}, it stays as one nobody holds or hosts: {line}"
            );
        }
    }
}

// The same council asked what a node that serves the quests' record
// does with such a presence, and it chose it: there a session's
// fence is what its body claims unless the node saw it run in a
// stricter one, and one it never saw run shows as unfenced, so a
// claim of the fence the machine beside runs stood, and with a
// background host nothing kept it. The carry was refused as it was
// asked, before anything was kept, and the node then asked no carry
// of any session for five minutes. Skiff's own session, listening
// where no screen can be told, stays as it did.
#[tokio::test]
async fn a_look_at_home_chooses_no_presence_naming_home_that_claims_a_fence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let home = easing_skiff_shared(&socket, &json!({})).await;
    over_its_processor(&socket);
    let mut easing = Easing::after(&[], Vec::new(), 1);
    let mut says = carried("s-reed", "REED01", ("skiff", "5e551011", "HARBOR"));
    says["state"] = json!("parked");
    says["quest"] = json!("QEST-20261115-HARBOR");
    says["fence"] = json!("strict");
    says["driven"] = json!(false);
    says["leases"] = json!({"background": true});
    says["hosted"] = json!({"host": "work-background", "conversation": "c-reed"});
    home.store.start_elsewhere("s-reed", "skiff", says);
    home.read_sessions();
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(12);
    let lines = looks_from(&home, &mut easing, began, (0, 13), true).await;
    let last = lines.last().expect("a line");
    assert_eq!(
        (&last["choice"], &last["why"]),
        (
            &json!("nothing"),
            &json!(
                "whether harbor is on the person's screen can't be told; REED01 is parked \
                 where no holder or host would wake it"
            )
        ),
        "it stays as one nobody holds or hosts: {last}"
    );
    assert!(
        lines.iter().all(|line| line["choice"] != "carry"),
        "and no look on the way chose a carry: {lines:?}"
    );
}
