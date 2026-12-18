//! A node's answer of what its sessions return, read word by
//! word: one this build can't read costs that word alone, an entry
//! that is no map of words its session alone, a word left out or
//! null is none said, and one it doesn't know is read past; and a
//! rehearsal, said by `true` alone.

use crate::wire::{Response, Returned};

// Our council 000157 (F18), 11 December 2026: a node's answer of
// its sessions' returns was read whole or not at all, so one word
// of one session in a shape this build can't read, as a state a
// later build adds, cost every session the answer named its
// words, and the end that asked read the node as failing. Such a
// word is read as none said, as a frame's is and a record's: it
// costs that word alone.
#[test]
fn a_word_of_a_return_this_build_cant_read_costs_that_word_and_no_other() {
    let said = serde_json::json!({"Returns": {
        "lane01": {
            "held_before": ["hold01"],
            "returning": {"state": "later", "was": "hold01"},
        },
        "lane02": {
            "held_before": "hold01",
            "returning": {"state": "asked", "was": "hold02"},
        },
        "lane03": {"held_before": ["hold03", 4, "hold02"], "returning": 7},
    }});
    let read = match serde_json::from_value::<Response>(said) {
        Ok(Response::Returns(read)) => read,
        other => panic!("the answer is read as one of returns: {other:?}"),
    };
    let was = |lane: &str| read[lane].returning.as_ref().map(|back| back.was.as_str());
    let holds = |lane: &str| read[lane].held_before.join(" ");
    assert_eq!(
        (holds("lane01").as_str(), was("lane01")),
        ("hold01", None),
        "a state this build doesn't know costs the return and not the holds beside it"
    );
    assert_eq!(
        (holds("lane02").as_str(), was("lane02")),
        ("", Some("hold02")),
        "holds that are no list cost the holds and not the return beside them"
    );
    assert_eq!(
        (holds("lane03").as_str(), was("lane03")),
        ("hold03 hold02", None),
        "and what is no string among the holds is left out alone"
    );
}

// KP0L6A's ruling on that change (R2), 11 December 2026: a
// session whose whole entry was no map of words still failed the
// whole answer, so one such entry cost every session its words
// as one word had. It costs that session alone.
#[test]
fn an_entry_of_returns_that_is_no_map_of_words_costs_its_session_and_no_other() {
    let said = serde_json::json!({"Returns": {
        "lane01": "said-some-later-way",
        "lane02": {"held_before": ["hold01"]},
        "lane03": ["hold02"],
    }});
    let read = match serde_json::from_value::<Response>(said) {
        Ok(Response::Returns(read)) => read,
        other => panic!("the answer is read as one of returns: {other:?}"),
    };
    assert_eq!(
        read["lane02"].held_before,
        ["hold01"],
        "a session beside one whose entry can't be read keeps its words"
    );
    let wordless = |lane: &str| {
        read.get(lane)
            .is_none_or(|one| one.held_before.is_empty() && one.returning.is_none())
    };
    assert!(
        wordless("lane01") && wordless("lane03"),
        "and an entry that can't be read says neither word: {read:?}"
    );
}

// Our council 000158 (F2), 11 December 2026: a node leaves a
// word it has none of out of its answer, and nothing held what
// that reads as; nor a word said as null, as some writer may
// say none. Each is none said, the same as a session left out.
#[test]
fn a_word_of_a_return_left_out_or_said_as_null_is_none_said() {
    let said = serde_json::json!({"Returns": {
        "lane01": {},
        "lane02": {"held_before": null, "returning": null},
        "lane03": {"returning": {"state": "asked", "was": "hold03"}},
    }});
    let read = match serde_json::from_value::<Response>(said) {
        Ok(Response::Returns(read)) => read,
        other => panic!("the answer is read as one of returns: {other:?}"),
    };
    assert_eq!(
        (&read["lane01"], &read["lane02"]),
        (&Returned::default(), &Returned::default()),
        "words left out and words said as null are none said"
    );
    assert!(
        read["lane03"].held_before.is_empty() && read["lane03"].returning.is_some(),
        "and holds left out cost the return beside them nothing: {read:?}"
    );
}

// The same council (3FF1KI's c): a return that says a word more
// than this build knows, as a later node's may, is read past
// that word with all it does know.
#[test]
fn a_return_with_a_word_this_build_doesnt_know_is_read_past_that_word() {
    let said = serde_json::json!({"Returns": {"lane01": {
        "later": ["a word of a later build"],
        "returning": {"state": "asked", "was": "hold01", "later": 7},
    }}});
    let read = match serde_json::from_value::<Response>(said) {
        Ok(Response::Returns(read)) => read,
        other => panic!("the answer is read as one of returns: {other:?}"),
    };
    let back = read["lane01"].returning.as_ref();
    assert_eq!(
        back.map(|back| back.was.as_str()),
        Some("hold01"),
        "a word beside the ones this build knows costs none of them: {read:?}"
    );
}

// A node says a session is a rehearsal by `true` alone. `false`, a
// word left out and null say none; any other shape, as a later node
// may say it, is none said and noted by its key, and costs no other
// word of the answer.
#[test]
fn a_return_says_a_rehearsal_by_true_alone_and_notes_any_other_shape_by_its_key() {
    let said = serde_json::json!({"Returns": {
        "lane01": {"rehearsal": true, "held_before": ["hold01"]},
        "lane02": {"rehearsal": false},
        "lane03": {"rehearsal": null},
        "lane04": {"rehearsal": "yes", "held_before": ["hold04"]},
    }});
    let read = match serde_json::from_value::<Response>(said) {
        Ok(Response::Returns(read)) => read,
        other => panic!("the answer is read as one of returns: {other:?}"),
    };
    let word = |lane: &str| {
        let written = serde_json::to_value(&read[lane]).expect("a return writes");
        written.get("rehearsal").cloned()
    };
    let noted = |lane: &str| {
        let keys: Vec<String> = read[lane].unread.iter().map(ToString::to_string).collect();
        keys.join(" ")
    };
    let holds = |lane: &str| read[lane].held_before.join(" ");
    assert_eq!(
        (word("lane01"), noted("lane01"), holds("lane01")),
        (Some(true.into()), String::new(), "hold01".to_owned()),
        "a session said as a rehearsal is written as one, beside its holds"
    );
    for lane in ["lane02", "lane03"] {
        assert_eq!(
            (word(lane), noted(lane)),
            (None, String::new()),
            "{lane}, said as false or null, is none and nothing is noted of it"
        );
    }
    assert_eq!(
        (word("lane04"), noted("lane04"), holds("lane04")),
        (None, "`rehearsal`".to_owned(), "hold04".to_owned()),
        "a word in another shape is none, noted by its key, and its holds stand"
    );
}
