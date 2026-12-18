//! What a node says of the folders it keeps, as the socket reads its
//! answer and writes it back.

use crate::wire::Answer;

// The asker of a node's folders reads nodes older and newer than
// itself: one sharing nothing leaves `shares` out, and a later one
// may say a folder this build doesn't know.
#[test]
fn a_nodes_folders_read_with_no_shares_and_with_more_than_is_known() {
    let bare = serde_json::json!({"Ok": {"Keeps": {
        "steers": "/s", "waiting": "/w", "parked": "/p",
        "held": "/h", "mesh": "/m", "state": "/st",
    }}});
    let read: Answer = serde_json::from_value(bare.clone()).expect("a node sharing nothing reads");
    assert_eq!(
        serde_json::to_value(&read).expect("it writes"),
        bare,
        "and is written again as it was said, no shares named"
    );
    let mut known = bare;
    known["Ok"]["Keeps"]["shares"] =
        serde_json::json!({"quests": "/q", "scratch": "/c", "home": "/home"});
    let mut more = known.clone();
    more["Ok"]["Keeps"]["later"] = serde_json::json!("/l");
    more["Ok"]["Keeps"]["shares"]["later"] = serde_json::json!("/l");
    let read: Answer = serde_json::from_value(more).expect("a later node's answer reads");
    assert_eq!(
        serde_json::to_value(&read).expect("it writes"),
        known,
        "what this build doesn't know is passed over, and the rest is kept"
    );
    // Each folder named here is said by every node that answers, so
    // an answer lacking one is no answer, never a folder read empty.
    for folder in ["steers", "waiting", "parked", "held", "mesh", "state"] {
        let mut lacking = known.clone();
        lacking["Ok"]["Keeps"]
            .as_object_mut()
            .expect("the folders")
            .remove(folder);
        assert!(
            serde_json::from_value::<Answer>(lacking).is_err(),
            "an answer lacking its {folder} doesn't read"
        );
    }
    for place in ["quests", "scratch", "home"] {
        let mut lacking = known.clone();
        lacking["Ok"]["Keeps"]["shares"]
            .as_object_mut()
            .expect("the places it shares from")
            .remove(place);
        assert!(
            serde_json::from_value::<Answer>(lacking).is_err(),
            "nor does one whose shares lack their {place}"
        );
    }
}

// A link that comes in never hears its node's start line, so the
// node says the name it is told the machine that keeps copies
// says with its folders (the design row of 9 December 2026).
#[test]
fn a_nodes_folders_carry_the_name_it_is_told_for_copies() {
    let told = serde_json::json!({"Ok": {"Keeps": {
        "steers": "/s", "waiting": "/w", "parked": "/p",
        "held": "/h", "mesh": "/m", "state": "/st", "copies": "tern",
    }}});
    let read: Answer = serde_json::from_value(told.clone()).expect("its answer reads");
    assert_eq!(
        serde_json::to_value(&read).expect("it writes"),
        told,
        "the name is read, and written again as it was said"
    );
}

// A node that the machine that keeps copies dials says that
// name apart, so a link that comes in lets it in by a key whose
// line says so and keeps no record of it (the security seat's
// row on a room, 10 December 2026).
#[test]
fn a_nodes_folders_carry_the_name_of_a_machine_that_keeps_copies_and_dials_it() {
    let told = serde_json::json!({"Ok": {"Keeps": {
        "steers": "/s", "waiting": "/w", "parked": "/p",
        "held": "/h", "mesh": "/m", "state": "/st", "copies_in": "tern",
    }}});
    let read: Answer = serde_json::from_value(told.clone()).expect("its answer reads");
    assert_eq!(
        serde_json::to_value(&read).expect("it writes"),
        told,
        "the name is read, and written again as it was said"
    );
}

// A link another machine dialled is a process of its own and never
// hears its node's start line, so the node says with its folders
// whether it relays: whether its machine's links tell of the
// sessions its other links reach. A node that relays nothing leaves
// the word out, as a node from before the word does, and each is
// read as relaying nothing.
#[test]
fn a_nodes_folders_say_that_it_relays_only_where_it_does() {
    let bare = serde_json::json!({"Ok": {"Keeps": {
        "steers": "/s", "waiting": "/w", "parked": "/p",
        "held": "/h", "mesh": "/m", "state": "/st",
    }}});
    let mut told = bare.clone();
    told["Ok"]["Keeps"]["relays"] = serde_json::json!(true);
    let read: Answer = serde_json::from_value(told.clone()).expect("its answer reads");
    assert_eq!(
        serde_json::to_value(&read).expect("it writes"),
        told,
        "that it relays is read, and written again as it was said"
    );
    let mut untold = bare.clone();
    untold["Ok"]["Keeps"]["relays"] = serde_json::json!(false);
    for said in [untold, bare.clone()] {
        let read: Answer = serde_json::from_value(said).expect("its answer reads");
        assert_eq!(
            serde_json::to_value(&read).expect("it writes"),
            bare,
            "one that relays nothing, or says no such word, writes none"
        );
    }
}
