//! A settling asked and what became of it, as the socket reads and
//! writes each: the ask a session puts to its node, the ask a link's
//! end hands the machine left, and the answer, which is of a thing
//! already done, so it reads whole on a key or a word from later.

use serde_json::json;

use super::relayed_ended::{answered_back, asked_back};

// A session names the machine it left and, where it asks of one,
// the tree; the end of a link names the session, and the machine
// that asks where a link proved one. A key none is said for is
// written back as no key.
#[test]
fn an_ask_to_settle_is_read_and_written_as_the_protocol_writes_it() {
    for said in [
        json!({"Settle": {"machine": "skiff"}}),
        json!({"Settle": {"machine": "skiff", "tree": "/trees/w/harbour"}}),
        json!({"SettleAsked": {"session": "s-harbour"}}),
        json!({"SettleAsked": {"session": "s-harbour", "tree": "/trees/w/harbour",
                               "from": "tern"}}),
    ] {
        assert_eq!(asked_back(&said), said, "wanted it written as it was read");
    }
}

// Each word `pi-carry` says of a tree and of a temporary folder is
// written as it was read; how many trees were let go is `let`, and
// an answer that speaks of no folder has no `scratch`.
#[test]
fn a_settled_answer_is_written_in_pi_carrys_words_with_let_and_no_scratch_where_it_names_none() {
    let trees = json!([
        {"path": "w/harbour", "did": "let go"},
        {"path": "w/quay", "did": "gone"},
        {"path": "w/mole", "did": "stays"},
        {"path": "w/pier", "did": "kept", "why": "it holds work"},
    ]);
    let bare = json!({"Settled": {"trees": trees, "let": 1}});
    assert_eq!(
        answered_back(&bare),
        bare,
        "wanted no `scratch` where none is said"
    );
    let with_folders = json!({"Settled": {
        "trees": trees,
        "scratch": [
            {"path": "/scratch/harbour/tmp", "did": "let go", "bytes": 4096},
            {"path": "/temps/harbour", "did": "listed", "bytes": 512},
            {"path": "/scratch/harbour", "did": "stays", "why": "only its tmp goes"},
        ],
        "let": 1,
    }});
    assert_eq!(
        answered_back(&with_folders),
        with_folders,
        "wanted each folder written as it was read"
    );
}

// A later build may say a key more, of the answer, of a tree or of
// a folder: what this build reads of it stands, and the key is not
// written back.
#[test]
fn a_settled_answer_with_a_key_from_later_reads_as_one_without_it() {
    let later = json!({"Settled": {
        "trees": [{"path": "w/harbour", "did": "let go", "took": 12}],
        "scratch": [{"path": "/temps/harbour", "did": "listed", "kept_until": 7}],
        "let": 1,
        "asked_by": "tern",
    }});
    assert_eq!(
        answered_back(&later),
        json!({"Settled": {
            "trees": [{"path": "w/harbour", "did": "let go"}],
            "scratch": [{"path": "/temps/harbour", "did": "listed"}],
            "let": 1,
        }}),
        "wanted what this build reads of it, and no key it doesn't"
    );
}

/// The answer `said` reads as, where it is a settling's.
fn settled(said: &serde_json::Value) -> crate::wire::Settled {
    match serde_json::from_value(said.clone()) {
        Ok(crate::wire::Response::Settled(settled)) => settled,
        other => panic!("wanted {said} to read as a settling's answer: {other:?}"),
    }
}

// The trees are let go by the time the answer is read. A machine
// whose build knows a word more says it of a tree or a folder, and
// an older node that asked reads the answer whole and hands that
// word on as it was said: the session is told what was done, not
// refused an ask that was carried out.
#[test]
fn a_settled_answer_in_a_word_from_later_reads_whole_and_hands_the_word_on() {
    let later = json!({"Settled": {
        "trees": [{"path": "w/harbour", "did": "let go"}, {"path": "w/quay", "did": "burnt"}],
        "scratch": [{"path": "/temps/harbour", "did": "emptied", "bytes": 512}],
        "let": 1,
    }});
    assert_eq!(
        answered_back(&later),
        later,
        "wanted the word from later written as it was read"
    );
    assert!(
        settled(&later).said_within(),
        "a word from later is no more than a session is handed"
    );
}

// What a session is handed is bounded, a word of what became of a
// tree or a folder as much as its path and its why: one of 64 bytes
// is handed on, and one past it is more than a settling says, as is
// one that is empty or holds a control character.
#[test]
fn a_settled_answer_in_no_word_or_one_past_64_bytes_is_more_than_a_session_is_handed() {
    let tree_did = |word: String| json!({"Settled": {"trees": [{"path": "w/harbour", "did": word}], "let": 0}});
    let folder_did = |word: String| {
        json!({"Settled": {"trees": [],
                           "scratch": [{"path": "/temps/harbour", "did": word}], "let": 0}})
    };
    for (what, within, past) in [
        ("a tree", tree_did("b".repeat(64)), tree_did("b".repeat(65))),
        (
            "a folder",
            folder_did("b".repeat(64)),
            folder_did("b".repeat(65)),
        ),
    ] {
        assert!(
            settled(&within).said_within(),
            "{what}: a word of 64 bytes is handed on"
        );
        assert!(
            !settled(&past).said_within(),
            "{what}: a word past 64 bytes is more than a settling says"
        );
    }
    for none in ["", "bur\nnt", "bur\u{1b}nt"] {
        assert!(
            !settled(&tree_did(none.to_owned())).said_within(),
            "a tree: {none:?} is no word to hand on"
        );
        assert!(
            !settled(&folder_did(none.to_owned())).said_within(),
            "a folder: {none:?} is no word to hand on"
        );
    }
}
