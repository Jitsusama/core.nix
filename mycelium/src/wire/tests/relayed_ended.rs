//! How the holds of relayed starts ended, as the socket reads the ask
//! for them, the answer and the telling of them, and writes each back;
//! and, asked by a link's end the same way, the moves a node holds.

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

// A worker's node asks the machine that made it of the moves it
// holds, and the end of their link hands that machine's node the
// ask with the machine it comes from. It names hours and nothing
// else: a word a later build adds would narrow what is read, and a
// node that read past it would answer more than was asked, so an
// ask that says one is refused whole.
#[test]
fn an_ask_of_the_moves_a_node_holds_is_read_with_its_hours_and_refused_a_word_it_cant_read() {
    for said in [
        json!({"MovesFor": {"hours": 24, "from": "tern"}}),
        json!({"MovesFor": {"hours": 336}}),
    ] {
        assert_eq!(
            asked_back(&said),
            said,
            "wanted the ask written back as it was read"
        );
    }
    for said in [
        json!({"MovesFor": {"hours": 24, "from": "tern", "later": true}}),
        json!({"MovesFor": {"from": "tern"}}),
        json!({"MovesFor": {"hours": 70_000}}),
    ] {
        let read = serde_json::from_value::<Request>(said.clone());
        assert!(
            read.is_err(),
            "wanted {said} refused whole, a word it can't read or no hours it can: {read:?}"
        );
    }
}

// The answer is the lines the command prints, written by the node
// that read them, so a worker prints what home prints. It leaves
// out what it says none of, and a word a later build adds is read
// past, the rest standing.
#[test]
fn an_answer_of_moves_says_its_lines_and_leaves_out_what_it_says_none_of() {
    let whole = json!({"Moves": {
        "by": "skiff",
        "line": "2 moves in the last 24 hours, 1 begun by software and 1 asked",
        "moves": ["clock kind=move of=01b2 at=2026-11-28T20:00:41Z end=ok by=asked landed=whole"],
        "left_out": 1,
        "alone": true,
        "why": "tern, which made skiff, wasn't reached, so these are the moves skiff's own \
                node holds and no other machine's: no link reaches tern now",
    }});
    assert_eq!(
        answered_back(&whole),
        whole,
        "wanted the answer written back as it was read"
    );
    let bare = json!({"Moves": {"by": "tern", "moves": []}});
    assert_eq!(
        answered_back(&bare),
        bare,
        "wanted no line where nothing moved, no count where none is left out and no word \
         that they are one machine's alone where they aren't"
    );
    let later = json!({"Moves": {"by": "tern", "moves": [], "later": 3}});
    assert_eq!(
        answered_back(&later),
        bare,
        "wanted a word a later build adds read past, the rest standing"
    );
}

// A link from before the ask reads its line as none of a node's, so
// a link says as it connects whether it carries one, and one that
// doesn't say carries none.
#[test]
fn a_link_says_whether_it_carries_an_ask_of_the_moves_a_machine_holds() {
    for (more, carries) in [
        (json!({"moves": true}), true),
        (json!({"moves": false}), false),
        (json!({}), false),
    ] {
        let mut said = json!({"Carry": {"machine": "tern"}});
        for (word, value) in more.as_object().expect("a map") {
            said["Carry"][word] = value.clone();
        }
        let written = asked_back(&said);
        assert_eq!(
            written.pointer("/Carry/moves"),
            Some(&json!(carries)),
            "wanted a link that says {more} written as carrying one or not: {written}"
        );
    }
}
