//! A machine's own sessions, as the socket reads the ask for them
//! and the answer, and writes each back: every key that may be none
//! left out, a word a later build adds read past, and `unread` kept
//! apart from a key left out.

use serde_json::json;

use super::relayed_ended::{answered_back, asked_back};
use crate::wire::{Request, Response};

#[test]
fn an_ask_for_a_machines_own_sessions_names_the_machine_and_is_written_back() {
    let said = json!({"SessionsOn": {"machine": "tern"}});
    assert_eq!(
        asked_back(&said),
        said,
        "wanted the ask written back as it was read"
    );
    let later = json!({"SessionsOn": {"machine": "tern", "later": true}});
    assert_eq!(
        asked_back(&later),
        said,
        "wanted a word a later build adds read past, the rest standing"
    );
    let unnamed: Result<Request, _> = serde_json::from_value(json!({"SessionsOn": {}}));
    assert!(
        unnamed.is_err(),
        "wanted an ask that names no machine read as none: {unnamed:?}"
    );
}

#[test]
fn an_answer_says_each_session_whole_and_leaves_out_what_it_says_none_of() {
    let whole = json!({"SessionsOn": [{
        "id": "0e51", "address": "REEF01", "machine": "tern",
        "quest": "QEST-20261201-REEF01", "state": "idle", "window": true,
        "wants": {"kind": "question", "since": "2026-12-16T06:00:00Z"},
        "presence": {
            "addresses": ["REEF01", "REEF02"], "state": "parked", "busy": false,
            "driven": true, "ended": "2026-12-16T06:30:00Z",
            "spoken_at": "2026-12-16T07:00:00Z",
            "wanting": [{"kind": "approval", "forPerson": true}, {"kind": "peer"}, {}],
            "wants": {"kind": "question", "since": "2026-12-16T06:00:00Z"},
            "toDos": [{"quest": "QEST-20261201-REEF01", "id": "t-01", "done": "person"}, {}],
            "carry": {"to": "heron", "at": "2026-12-16T08:00:00Z", "state": "refused",
                      "since": "2026-12-16T08:00:05Z"},
        },
    }]});
    assert_eq!(
        answered_back(&whole),
        whole,
        "wanted the answer written back as it was read"
    );
    let bare = json!({"SessionsOn": [
        {"id": "0e52", "address": "REEF03", "machine": "tern", "state": "busy"},
        {"id": "0e53", "address": "REEF04", "machine": "tern", "state": "ended",
         "presence": {}},
    ]});
    assert_eq!(
        answered_back(&bare),
        bare,
        "wanted no key written that a session says nothing under, and a presence that \
         says nothing kept apart from none"
    );
    let none = json!({"SessionsOn": []});
    assert_eq!(
        answered_back(&none),
        none,
        "wanted a machine with no session answered by a list of none"
    );
}

#[test]
fn a_word_a_later_build_adds_to_an_answer_is_read_past() {
    let later = json!({"SessionsOn": [{
        "id": "0e51", "address": "REEF01", "machine": "tern", "state": "idle",
        "later": {"any": "thing"},
        "presence": {"driven": false, "later": 3, "wanting": [{"kind": "question", "later": 1}]},
    }]});
    assert_eq!(
        answered_back(&later),
        json!({"SessionsOn": [{
            "id": "0e51", "address": "REEF01", "machine": "tern", "state": "idle",
            "presence": {"driven": false, "wanting": [{"kind": "question"}]},
        }]}),
        "wanted each word not known read past, the rest standing"
    );
}

// Whoever judges by an answer leaves a session where it is when its
// presence says something no reader takes, and moves one whose
// presence says nothing there: the two are never one.
#[test]
fn what_a_presence_says_that_no_reader_takes_is_read_apart_from_a_key_left_out() {
    let unread = json!({"SessionsOn": [{
        "id": "0e51", "address": "REEF01", "machine": "tern", "state": "idle",
        "presence": {"spoken_at": "unread", "wanting": "unread", "wants": "unread",
                     "toDos": "unread"},
    }]});
    assert_eq!(
        answered_back(&unread),
        unread,
        "wanted `unread` written back under each key it was read under"
    );
    let left_out = json!({"SessionsOn": [{
        "id": "0e51", "address": "REEF01", "machine": "tern", "state": "idle",
        "presence": {},
    }]});
    assert_ne!(
        answered_back(&left_out),
        answered_back(&unread),
        "wanted a key left out never written as `unread`, nor `unread` as left out"
    );
    let other: Result<Response, _> = serde_json::from_value(json!({"SessionsOn": [{
        "id": "0e51", "address": "REEF01", "machine": "tern", "state": "idle",
        "presence": {"wanting": "something else"},
    }]}));
    assert!(
        other.is_err(),
        "wanted no word but `unread` read in a list's place: {other:?}"
    );
}

// Whoever asked judges a machine that was asked nothing, a build
// on the way to it being from before the ask, by another list, and
// one that refused by none: so the first is an answer of its own
// shape, and no other word is read in the list's place.
#[test]
fn a_machine_asked_nothing_is_answered_older_in_the_lists_place_and_by_no_other_word() {
    let older = json!({"SessionsOn": "older"});
    assert_eq!(
        answered_back(&older),
        older,
        "wanted `older` written back as it was read"
    );
    assert_ne!(
        answered_back(&older),
        answered_back(&json!({"SessionsOn": []})),
        "wanted a machine asked nothing never read as one with no session"
    );
    let other: Result<Response, _> = serde_json::from_value(json!({"SessionsOn": "newer"}));
    assert!(
        other.is_err(),
        "wanted no word but `older` read in the list's place: {other:?}"
    );
}
