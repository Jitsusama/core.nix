//! A settling asked and what became of it, as the socket reads and
//! writes each: the ask a session puts to its node, the ask a link's
//! end hands the machine left, and the answer, which is of a thing
//! already done, so it reads whole on a key or a word from later.
//! And its fellow turned about, a pass ahead asked laid of the
//! machine a session will land on, and what came of that.
//! And the ask before a carry, whether it would land where it is
//! bound: what a session puts to its node, what a link's end hands
//! the machine it is bound for, and that machine's answer.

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

/// What tern's node asks of skiff for HARBOR's session, with the
/// arrival file it read: the end of the link says tern asks.
fn landed(arrival: &serde_json::Value) -> serde_json::Value {
    json!({"SettleLanded": {"session": "s-harbour", "arrival": arrival, "from": "tern"}})
}

// The node of the machine a carried session landed on hands the
// machine it left the session's arrival file, as it was written:
// whatever the file holds is written back as it was read, since the
// harness there judges it and the node judges nothing of it.
#[test]
fn an_ask_to_take_a_scratch_left_is_read_and_written_with_the_arrival_as_it_was_said() {
    let said = landed(&json!({
        "session": "s-harbour", "at": "2026-11-28T20:00:41Z", "whole": true,
        "scratch": {"laid": true, "files": 3, "bytes": 4096, "stayed": [], "stayedNeeded": 0},
        "from_later": [1, null, {"deep": "word"}],
    }));
    assert_eq!(
        asked_back(&said),
        said,
        "wanted the arrival written as it was read, each key of it"
    );
}

// A key from later could narrow whose scratch is to be taken, or
// which of it, and a node that passed the key by would take more
// than was asked: an ask that says one is refused whole.
#[test]
fn an_ask_to_take_a_scratch_left_that_says_a_key_from_later_is_refused_whole() {
    let mut said = landed(&json!({"whole": true}));
    let known = serde_json::from_value::<crate::wire::Request>(said.clone());
    assert!(
        known.is_ok(),
        "wanted {said} read as an ask, and it was refused: {known:?}"
    );
    said["SettleLanded"]["only"] = json!(["runs"]);
    let read = serde_json::from_value::<crate::wire::Request>(said.clone());
    assert!(
        read.is_err(),
        "wanted {said} refused whole, and it read as {read:?}"
    );
}

// Who asks decides whose scratch may go, so an ask that says no
// machine, or one that is no text, is no ask at all and is never
// read as one a client made; nor is one whose arrival is no object.
#[test]
fn an_ask_to_take_a_scratch_left_with_no_machine_or_no_object_for_an_arrival_is_refused_whole() {
    let read = |said: &serde_json::Value| {
        serde_json::from_value::<crate::wire::Request>(said.clone()).map_err(|why| why.to_string())
    };
    let whole = landed(&json!({"whole": true}));
    assert!(
        read(&whole).is_ok(),
        "an ask that says its session, an arrival and a machine reads: {:?}",
        read(&whole)
    );
    for (what, said) in [
        (
            "no machine",
            json!({"SettleLanded": {"session": "s-harbour", "arrival": {"whole": true}}}),
        ),
        (
            "a machine that is no text",
            json!({"SettleLanded": {"session": "s-harbour", "arrival": {"whole": true},
                                    "from": 7}}),
        ),
        (
            "no arrival",
            json!({"SettleLanded": {"session": "s-harbour", "from": "tern"}}),
        ),
        ("an arrival that is a text", landed(&json!("whole"))),
        (
            "an arrival that is a list",
            landed(&json!([{"whole": true}])),
        ),
    ] {
        assert!(
            read(&said).is_err(),
            "{what}: wanted {said} refused whole, and it read as {:?}",
            read(&said)
        );
    }
}

/// The trees of an ask whether a carry would land: one that says
/// every key and one that says only what a tree must.
fn carried_trees() -> serde_json::Value {
    json!([
        {"path": "~/trees/w/harbour", "origin": "git@forge.example:w/harbour.git",
         "branch": "quay", "head": "0123456789abcdef0123456789abcdef01234567",
         "uncommitted": true, "own": true},
        {"path": "~/trees/w/mole", "origin": "https://forge.example/w/mole",
         "branch": "main", "head": "89abcdef0123456789abcdef0123456789abcdef"},
    ])
}

// A session names the machine its carry is bound for, its quest
// and each tree, and no fence: its node says the one it runs in,
// so a fence a session's ask says is read past, whatever its word.
// The end of a link names the session, the fence its node reads it
// to run in, and the machine that asks where a link proved one. A
// key none is said for, a tree that is clean or not the session's
// own, and no fence are each written back as no key. Between nodes
// a fence in a word that is neither is no ask at all, so none is
// read as an ask that names no fence.
#[test]
fn an_ask_whether_a_carry_would_land_is_read_and_written_as_the_protocol_writes_it() {
    let trees = carried_trees();
    for said in [
        json!({"Lands": {"machine": "skiff", "quest": "QEST-20261126-SKIFF1", "trees": trees}}),
        json!({"Lands": {"machine": "skiff", "quest": "QEST-20261126-SKIFF1", "trees": []}}),
        json!({"LandsAsked": {"session": "s-harbour", "quest": "QEST-20261126-SKIFF1",
                              "trees": trees}}),
        json!({"LandsAsked": {"session": "s-harbour", "quest": "QEST-20261126-SKIFF1",
                              "fence": "fence", "trees": trees, "from": "tern"}}),
    ] {
        assert_eq!(asked_back(&said), said, "wanted it written as it was read");
    }
    for word in [json!("strict"), json!("none"), json!("Strict"), json!(true)] {
        let said = json!({"Lands": {"machine": "skiff", "quest": "QEST-20261126-SKIFF1",
                                    "fence": word, "trees": []}});
        assert_eq!(
            asked_back(&said),
            json!({"Lands": {"machine": "skiff", "quest": "QEST-20261126-SKIFF1", "trees": []}}),
            "a fence a session's ask says as {word} is read past"
        );
    }
    let neither = [
        json!("none"),
        json!("Strict"),
        json!(""),
        json!(true),
        json!(null),
    ];
    for word in neither {
        let said = json!({"LandsAsked": {"session": "s-harbour", "fence": word,
                                         "quest": "QEST-20261126-SKIFF1", "trees": []}});
        assert!(
            serde_json::from_value::<crate::wire::Request>(said.clone()).is_err(),
            "a fence said as {word} is neither fence, and {said} is refused whole"
        );
    }
}

// What the harness says of each entry right in a scratch left is
// answered under a member of its own, beside the trees and the
// temporary folders, in its words, a word from later among them;
// an answer that speaks of none has no such member.
#[test]
fn a_settled_answer_says_each_entry_of_a_scratch_left_in_pi_carrys_words() {
    let taken = json!({"Settled": {
        "trees": [],
        "scratch_left": [
            {"path": "/scratch/harbour/notes", "did": "let go", "bytes": 4096},
            {"path": "/scratch/harbour/runs", "did": "listed", "bytes": 512},
            {"path": "/scratch/harbour/handover", "did": "stays",
             "why": "a process stands in it"},
            {"path": "/scratch/harbour/lab", "did": "burnt"},
        ],
        "let": 0,
    }});
    assert_eq!(
        answered_back(&taken),
        taken,
        "wanted each entry written as it was read"
    );
    assert!(
        settled(&taken).said_within(),
        "such rows are no more than a settling says"
    );
    let long = json!({"Settled": {
        "trees": [],
        "scratch_left": [{"path": "/scratch/harbour/notes", "did": "b".repeat(65)}],
        "let": 0,
    }});
    assert!(
        !settled(&long).said_within(),
        "an entry's word past 64 bytes is more than a settling says"
    );
}

// A scratch is read as taken only by its rows, and what was let go
// is gone by the time the answer is read. So rows that can't be read,
// or more of them than an answer names, read as rows not said, whole:
// the trees and folders the answer names stand, and nothing reads as
// a scratch taken.
#[test]
fn a_scratch_left_said_misshapen_or_past_1024_rows_reads_as_not_said_and_the_rest_stands() {
    let row = json!({"path": "/scratch/harbour/notes", "did": "let go"});
    let trees = json!([{"path": "w/harbour", "did": "let go"}]);
    let said = |left: serde_json::Value| json!({"Settled": {"trees": trees, "scratch_left": left, "let": 1}});
    let most = said(json!(vec![row.clone(); 1024]));
    assert_eq!(answered_back(&most), most, "1024 rows are read, each");
    for (what, left) in [
        ("1025 rows", json!(vec![row.clone(); 1025])),
        ("a text", json!("taken")),
        ("a row that names no entry", json!([row, {"did": "let go"}])),
        (
            "a row whose entry is no text",
            json!([{"path": 7, "did": "let go"}]),
        ),
        (
            "a row with no word",
            json!([{"path": "/scratch/harbour/notes"}]),
        ),
    ] {
        assert_eq!(
            answered_back(&said(left)),
            json!({"Settled": {"trees": trees, "let": 1}}),
            "{what}: wanted no row of the scratch read, and the rest as it was said"
        );
    }
}

// A link says to its node, as it connects, whether it carries the ask
// that a scratch left be taken, under a word of its own: a link from
// before the ask says none and is handed none.
#[test]
fn a_link_says_under_a_word_of_its_own_that_it_carries_an_ask_to_take_a_scratch_left() {
    let said = asked_back(&json!({"Carry": {"machine": "osprey", "settles_landed": true}}));
    assert_eq!(
        said["Carry"]["settles_landed"],
        json!(true),
        "wanted the word written as it was read: {said}"
    );
    let bare = asked_back(&json!({"Carry": {"machine": "osprey"}}));
    assert_eq!(
        bare["Carry"]["settles_landed"],
        json!(false),
        "a link that doesn't say the word carries no such ask: {bare}"
    );
}

// The machine a carry is bound for says each thing that would
// refuse it, in its own words, and how many trees it could tell
// nothing of. Only an empty list that counts none says the carry
// would land, so a count of none is written as no key and one left
// out is read as none.
#[test]
fn an_answer_whether_a_carry_would_land_is_written_as_it_was_read() {
    for said in [
        json!({"WouldLand": {"refusals": []}}),
        json!({"WouldLand": {"refusals": [
            "skiff, ~/trees/w/harbour: its branch quay here has commits the carried one \
             lacks; push them or carry from a head that holds them",
        ]}}),
        json!({"WouldLand": {"refusals": [], "unjudged": 2}}),
        json!({"WouldLand": {"refusals": ["skiff, ~/trees/w/harbour: it holds work no \
                                          commit has; commit it there"],
                             "unjudged": 1}}),
    ] {
        assert_eq!(
            answered_back(&said),
            said,
            "wanted it written as it was read"
        );
    }
    assert_eq!(
        answered_back(&json!({"WouldLand": {"refusals": [], "unjudged": 0}})),
        json!({"WouldLand": {"refusals": []}}),
        "a count of no tree is written as no key"
    );
}
