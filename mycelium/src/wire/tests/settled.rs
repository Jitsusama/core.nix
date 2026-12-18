//! A settling asked and what became of it, as the socket reads and
//! writes each: the ask a session puts to its node, the ask a link's
//! end hands the machine left, and the answer, which is of a thing
//! already done, so it reads whole on a key or a word from later.
//! And its fellow turned about, a pass ahead asked laid of the
//! machine a session will land on, and what came of that.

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

// What asks a pass laid names the hypha, the session and the
// machine it went to; the end of a link names the hypha, the
// session, its fence and the machine that asks where a link proved
// one. `drop` is written only where it is asked.
#[test]
fn an_ask_to_lay_a_pass_ahead_is_read_and_written_as_the_protocol_writes_it() {
    let quest = "QEST-20261115-HARBOR";
    for said in [
        json!({"LayAhead": {"quest": quest, "session": "s-harbour", "to": "skiff"}}),
        json!({"LayAhead": {"quest": quest, "session": "s-harbour", "to": "skiff",
                            "drop": true}}),
        json!({"LayAheadAsked": {"quest": quest, "session": "s-harbour", "fence": "strict"}}),
        json!({"LayAheadAsked": {"quest": quest, "session": "s-harbour", "fence": "none",
                                 "drop": true, "from": "tern"}}),
    ] {
        assert_eq!(asked_back(&said), said, "wanted it written as it was read");
    }
    let unsaid = json!({"LayAhead": {"quest": quest, "session": "s-harbour", "to": "skiff",
                                    "drop": false}});
    assert_eq!(
        asked_back(&unsaid),
        json!({"LayAhead": {"quest": quest, "session": "s-harbour", "to": "skiff"}}),
        "wanted a drop that isn't asked left out"
    );
}

// An ask says where and of which session, so one that leaves the
// hypha, the session, the machine or, at a link's end, the fence
// unsaid is misshapen, and is refused whole rather than read as an
// ask of none. Each ask reads once its names are all said, so what
// is refused is the name left out and not the ask.
#[test]
fn an_ask_to_lay_a_pass_ahead_that_leaves_a_name_unsaid_is_refused_whole() {
    let quest = "QEST-20261115-HARBOR";
    for said in [
        json!({"LayAhead": {"quest": quest, "session": "s-harbour", "to": "skiff"}}),
        json!({"LayAheadAsked": {"quest": quest, "session": "s-harbour", "fence": "strict"}}),
    ] {
        let read = serde_json::from_value::<crate::wire::Request>(said.clone());
        assert!(read.is_ok(), "wanted {said} read: {read:?}");
    }
    for said in [
        json!({"LayAhead": {"session": "s-harbour", "to": "skiff"}}),
        json!({"LayAhead": {"quest": quest, "to": "skiff"}}),
        json!({"LayAhead": {"quest": quest, "session": "s-harbour"}}),
        json!({"LayAhead": {"quest": quest, "session": "s-harbour", "to": 7}}),
        // The word a settling names its machine by names none here.
        json!({"LayAhead": {"quest": quest, "session": "s-harbour", "machine": "skiff"}}),
        json!({"LayAheadAsked": {"quest": quest, "session": "s-harbour"}}),
        json!({"LayAheadAsked": {"quest": quest, "session": "s-harbour", "fence": "open"}}),
    ] {
        let read = serde_json::from_value::<crate::wire::Request>(said.clone());
        assert!(read.is_err(), "wanted {said} refused: {read:?}");
    }
}

// A hypha and a session are each named as a folder is, in 128 bytes
// at the most: one past either is no name, nor is one that would
// read as an option or lead out of the folder it is joined to.
#[test]
fn a_hypha_and_a_session_are_named_as_a_folder_within_128_bytes() {
    use crate::wire::LayAheadAsked;
    let most = "s".repeat(128);
    let past = "s".repeat(129);
    for (quest, session) in [
        (
            "QEST-20261115-HARBOR",
            "0f8e4a1c-6b7d-4c2e-9a3f-5d1b2c3e4f60",
        ),
        ("QEST_1", "s.harbour_1"),
        (most.as_str(), most.as_str()),
    ] {
        assert!(
            LayAheadAsked::named_within(quest, session),
            "{quest:?} and {session:?} are names"
        );
    }
    for (quest, session) in [
        ("", "s-harbour"),
        ("QEST-1", ""),
        (past.as_str(), "s-harbour"),
        ("QEST-1", past.as_str()),
        ("-QEST", "s-harbour"),
        ("QEST-1", "--dropped"),
        ("QEST.1", "s-harbour"),
        ("QEST-1", ".harbour"),
        ("QEST/1", "s-harbour"),
        ("QEST-1", "s/harbour"),
        ("QEST-1", "s harbour"),
        ("QEST-1", "s-h\u{e9}rbour"),
    ] {
        assert!(
            !LayAheadAsked::named_within(quest, session),
            "{quest:?} and {session:?} are not both names"
        );
    }
}

// The pass is laid by the time its answer is read, so the answer
// reads whole at an asker that doesn't know one of its keys, and
// each key is written only where it says something: a pass that
// stands with what it held, a landing dropped, or why neither.
#[test]
fn what_came_of_a_pass_asked_laid_is_written_key_by_key_and_reads_whole_from_later() {
    for said in [
        json!({"LaidAhead": {"pass": 3, "files": 12, "bytes": 4096}}),
        json!({"LaidAhead": {"dropped": true}}),
        json!({"LaidAhead": {"pass": 6, "no_scratch": true, "trees": {"cut": 2}}}),
        json!({"LaidAhead": {"why": "pass 4 needs pass 3", "whole_next": true}}),
        json!({"LaidAhead": {}}),
    ] {
        assert_eq!(
            answered_back(&said),
            said,
            "wanted it written as it was read"
        );
    }
    let later = json!({"LaidAhead": {
        "pass": 3, "took_ms": 1600, "dropped": false, "no_scratch": false, "trees": null,
    }});
    assert_eq!(
        answered_back(&later),
        json!({"LaidAhead": {"pass": 3}}),
        "wanted what this build reads of it, and no key it doesn't"
    );
}

// A why is another machine's program's words, so the machine asked
// cuts it at 240 bytes on a character, with no control character as
// itself, and an asker's node hands on no answer whose why is past
// that.
#[test]
fn a_why_of_a_pass_not_laid_is_cut_at_240_bytes_on_a_character() {
    use crate::wire::LaidAhead;
    assert_eq!(
        LaidAhead::cut("it holds\nwork"),
        "it holds\\nwork",
        "a newline is said as its escape, never as itself"
    );
    let long = format!("{}\u{e9}\u{e9}", "w".repeat(237));
    let cut = LaidAhead::cut(&long);
    assert_eq!(
        cut,
        format!("{}\u{e9}", "w".repeat(237)),
        "239 bytes: the character that would end past 240 is left out whole"
    );
    let within = |why: String| {
        let laid = LaidAhead {
            why: Some(why),
            ..LaidAhead::default()
        };
        laid.said_within()
    };
    assert!(within("w".repeat(240)), "a why of 240 bytes is handed on");
    assert!(!within("w".repeat(241)), "and one past it is not");
    assert!(LaidAhead::default().said_within(), "nor is no why too long");
}
