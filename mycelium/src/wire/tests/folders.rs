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
