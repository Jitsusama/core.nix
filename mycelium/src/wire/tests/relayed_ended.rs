//! How the holds of relayed starts ended, as the socket reads the ask
//! for them, the answer and the telling of them, and writes each back.

use serde_json::{Value, json};

use crate::wire::{Request, Response};

/// `said` read as an ask and written back.
pub(super) fn asked_back(said: &Value) -> Value {
    let read: Request = serde_json::from_value(said.clone())
        .unwrap_or_else(|error| panic!("wanted {said} to read as an ask: {error}"));
    serde_json::to_value(read).expect("an ask is JSON")
}

/// `said` read as an answer and written back.
pub(super) fn answered_back(said: &Value) -> Value {
    let read: Response = serde_json::from_value(said.clone())
        .unwrap_or_else(|error| panic!("wanted {said} to read as an answer: {error}"));
    serde_json::to_value(read).expect("an answer is JSON")
}

#[test]
fn an_ask_for_relayed_starts_ends_is_read_with_its_machine_or_none_and_written_back() {
    for said in [
        json!({"RelayedEnded": {"from": "tern"}}),
        json!({"RelayedEnded": {}}),
    ] {
        assert_eq!(
            asked_back(&said),
            said,
            "wanted the ask written back as it was read"
        );
    }
    let later = json!({"RelayedEnded": {"from": "tern", "later": true}});
    assert_eq!(
        asked_back(&later),
        json!({"RelayedEnded": {"from": "tern"}}),
        "wanted a word a later build adds read past, the rest standing"
    );
}

#[test]
fn an_answer_of_ends_says_each_hold_and_leaves_out_what_it_says_none_of() {
    let whole = json!({"RelayedEnded": {
        "ended": [
            {"held": "aa000002", "after_ms": 12, "signal": 9},
            {"held": "aa000001", "after_ms": 4000, "exit": 78},
        ],
        "cut": 2, "unsettled": 1, "at": 1_700_000_000_000_i64,
    }});
    assert_eq!(
        answered_back(&whole),
        whole,
        "wanted the answer written back as it was read"
    );
    let bare = json!({"RelayedEnded": {"ended": [], "unsettled": 0}});
    assert_eq!(
        answered_back(&bare),
        bare,
        "wanted no `cut` where none is cut and no `at` where none is unsettled"
    );
}

#[test]
fn a_telling_of_ends_is_read_with_the_machine_they_ended_on_and_none_without_it() {
    let ended = json!([{"held": "cc000001", "after_ms": 900, "exit": 3}]);
    let told = json!({"EndedFrom": {"from": "tern", "ended": ended}});
    assert_eq!(
        asked_back(&told),
        told,
        "wanted the telling written back as it was read"
    );
    let unnamed = json!({"EndedFrom": {"ended": ended}});
    let unread = serde_json::from_value::<Request>(unnamed)
        .expect_err("wanted a telling that names no machine to read as no ask")
        .to_string();
    assert!(
        unread.contains("missing field `from`"),
        "wanted the reader to say the machine is missing: {unread}"
    );
}
