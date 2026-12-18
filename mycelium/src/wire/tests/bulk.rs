//! A session's scratch parts sent by the bulk road, as the socket
//! reads the two asks and their answer and writes each back, and
//! the word of a landing with them. Each is said here as the JSON
//! its asker writes, so these cases read the socket's words and no
//! type of this build's.
//!
//! With them, a pass ahead asked sent by that road and what came of
//! it: the ask names its hypha, its session and the machine the
//! session will land on, and the answer says exactly one of the
//! pass that stands there and why none was due.

use serde_json::{Value, json};

use super::bid::unread;
use super::relayed_ended::{answered_back, asked_back};
use crate::wire::{Request, Response, SendAhead, SentAhead};

/// The session whose parts skiff's carry sends to tern.
fn of() -> Value {
    json!({"quest": "QEST-20261216-AAAAAA", "session": "0193-ab", "to": "tern"})
}

/// What a node answers of two parts: the first landed, with the sum
/// tern hashed, and the second given up in `refused` where it says
/// any.
fn answered(refused: Option<&str>) -> Value {
    let mut second = json!({"file": "0193-ab.scratch.2.tar", "bytes": 77, "sent": 40});
    if let Some(refused) = refused {
        second["refused"] = json!(refused);
    }
    let first = json!({
        "file": "0193-ab.scratch.1.tar",
        "bytes": 70000,
        "sent": 70000,
        "landed": "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
    });
    json!({"BulkFared": {"parts": [first, second]}})
}

#[test]
fn each_bulk_ask_is_read_as_a_carry_asks_it_and_written_back_the_same() {
    for ask in ["BulkSend", "BulkFared"] {
        let said = json!({ ask: of() });
        let read =
            serde_json::from_value::<Request>(said.clone()).map_err(|error| error.to_string());
        let written = read.map(|read| serde_json::to_value(&read).expect("the ask writes"));
        assert_eq!(written, Ok(said), "`{ask}` isn't read and written as asked");
    }
}

// The ask names a session and where it goes and, of a pass ahead,
// which pass, and nothing more: which parts are sent is read of the
// done file the node's machine holds, or the ahead file, so a key
// that would say one is no ask at all, never a word left unread.
#[test]
fn a_bulk_ask_that_says_more_than_its_session_and_machine_is_no_ask() {
    for ask in ["BulkSend", "BulkFared"] {
        for more in ["file", "parts", "path", "from", "bytes"] {
            let mut said = json!({ ask: of() });
            let asked = said[ask].as_object_mut().expect("an ask");
            asked.insert(more.to_owned(), json!("0193-ab.scratch.1.tar"));
            assert_eq!(
                unread(said),
                format!("unknown field `{more}`, expected one of `quest`, `session`, `to`, `pass`"),
                "`{ask}` that says its `{more}` is refused for another reason"
            );
        }
        for less in ["quest", "session", "to"] {
            let mut said = json!({ ask: of() });
            said[ask].as_object_mut().expect("an ask").remove(less);
            assert_eq!(
                unread(said),
                format!("missing field `{less}`"),
                "`{ask}` that names no `{less}` is refused for another reason"
            );
        }
    }
}

#[test]
fn how_parts_fared_is_written_as_read_with_a_sum_or_a_refusal_only_where_one_is() {
    let gave_up = "tern's disk is 64% used; free 12 bytes there or carry to another machine";
    for refused in [Some(gave_up), None] {
        let said = answered(refused);
        let read =
            serde_json::from_value::<Response>(said.clone()).map_err(|error| error.to_string());
        let written = read.map(|read| serde_json::to_value(&read).expect("the answer writes"));
        assert_eq!(
            written,
            Ok(said),
            "how parts fared is written otherwise than read, a refusal {refused:?}"
        );
    }
}

// What a later node says more of a part, or of the send, is its own
// to say: a carry of this build reads the five words it knows and
// passes over the rest, and a send of no part is read as one.
#[test]
fn a_key_a_later_node_says_of_a_part_is_read_past_and_no_parts_are_none() {
    let mut later = answered(None);
    later["BulkFared"]["queued"] = json!(true);
    later["BulkFared"]["parts"][1]["tries"] = json!(2);
    let read = serde_json::from_value::<Response>(later).map_err(|error| error.to_string());
    let written = read.map(|read| serde_json::to_value(&read).expect("the answer writes"));
    assert_eq!(
        written,
        Ok(answered(None)),
        "a key of a later node's isn't read past"
    );

    let none = serde_json::from_value::<Response>(json!({"BulkFared": {}}));
    let none = none.map(|read| serde_json::to_value(&read).expect("the answer writes"));
    assert_eq!(
        none.map_err(|error| error.to_string()),
        Ok(json!({"BulkFared": {"parts": []}})),
        "an answer that names no parts isn't read as a send of none"
    );
}

// The word names a session and where its parts came from and nothing
// more: the node reads for itself whether they landed, of the done
// file its own machine holds, so a key that would say so is no word.
#[test]
fn the_word_of_a_landing_is_read_as_a_landing_end_says_it_and_says_nothing_more() {
    let of = json!({"quest": "QEST-20261216-AAAAAA", "session": "0193-ab", "from": "kestrel"});
    let said = json!({"BulkLanded": of});
    let read = serde_json::from_value::<Request>(said.clone()).map_err(|error| error.to_string());
    let written = read.map(|read| serde_json::to_value(&read).expect("the word writes"));
    assert_eq!(
        written,
        Ok(said.clone()),
        "`BulkLanded` isn't read and written as said"
    );

    for more in ["file", "parts", "bytes", "to", "landed"] {
        let mut said = said.clone();
        let word = said["BulkLanded"].as_object_mut().expect("a word");
        word.insert(more.to_owned(), json!("0193-ab.scratch.1.tar"));
        assert_eq!(
            unread(said),
            format!("unknown field `{more}`, expected one of `quest`, `session`, `from`"),
            "a landing that says its `{more}` is refused for another reason"
        );
    }
    for less in ["quest", "session", "from"] {
        let mut said = said.clone();
        said["BulkLanded"]
            .as_object_mut()
            .expect("a word")
            .remove(less);
        assert_eq!(
            unread(said),
            format!("missing field `{less}`"),
            "a landing that names no `{less}` is refused for another reason"
        );
    }
}

// A pass ahead is asked by the same two asks with which pass said,
// the one key more either reads: a number, and none in words.
#[test]
fn each_bulk_ask_of_a_pass_ahead_is_read_with_its_pass_and_written_back_the_same() {
    for ask in ["BulkSend", "BulkFared"] {
        let mut said = json!({ ask: of() });
        said[ask]["pass"] = json!(3);
        let read =
            serde_json::from_value::<Request>(said.clone()).map_err(|error| error.to_string());
        let written = read.map(|read| serde_json::to_value(&read).expect("the ask writes"));
        assert_eq!(
            written,
            Ok(said.clone()),
            "`{ask}` of a pass isn't read and written as asked"
        );

        said[ask]["pass"] = json!("3");
        assert_eq!(
            unread(said),
            "invalid type: string \"3\", expected u64",
            "`{ask}` that says its pass in words is refused for another reason"
        );
    }
}

/// The ask for a pass ahead sent that these cases name.
fn asked(quest: &str, session: &str, to: &str) -> SendAhead {
    SendAhead {
        quest: quest.to_owned(),
        session: session.to_owned(),
        to: to.to_owned(),
    }
}

#[test]
fn a_pass_asked_sent_is_read_and_written_as_the_protocol_writes_it() {
    let said = json!({"SendAhead": {
        "quest": "QEST-20261112-HARBOR",
        "session": "0193-ab",
        "to": "tern",
    }});

    assert_eq!(asked_back(&said), said, "wanted it written as it was read");
}

// A name a path could be made of, one past its bound and none at
// all are each refused whole: read as naming none, an ask would be
// taken for another hypha, session or machine than the one meant.
#[test]
fn a_pass_asked_by_a_name_that_is_none_or_past_its_bound_keeps_no_bounds() {
    let longest = "a".repeat(SendAhead::NAME);
    assert!(
        asked(&longest, &longest, &longest).bounded(),
        "three names at their bound are refused"
    );
    let past = "a".repeat(SendAhead::NAME + 1);
    for amiss in ["", "../harbour", "a b", "a\nb", "-rf", past.as_str()] {
        for (quest, session, to) in [
            (amiss, "0193-ab", "tern"),
            ("HARBOR", amiss, "tern"),
            ("HARBOR", "0193-ab", amiss),
        ] {
            assert!(
                !asked(quest, session, to).bounded(),
                "an ask of {quest:?}, {session:?} to {to:?} keeps its bounds"
            );
        }
    }
}

#[test]
fn a_pass_that_stands_is_written_with_its_number_alone() {
    let stands = serde_json::to_value(Response::SentAhead(SentAhead::stands(4)));

    let said = stands.expect("the answer is written as JSON");

    assert_eq!(
        said,
        json!({"SentAhead": {"pass": 4}}),
        "a pass that stands says a why, or no number"
    );
    assert_eq!(
        answered_back(&said),
        said,
        "it isn't read as it was written"
    );
    assert!(SentAhead::stands(4).says_one(), "one pass is more than one");
}

#[test]
fn no_pass_due_is_written_with_its_why_alone_cut_to_its_bound() {
    let none = SentAhead::none("its scratch holds nothing to send");

    let said = serde_json::to_value(Response::SentAhead(none.clone()));

    assert_eq!(
        said.expect("the answer is written as JSON"),
        json!({"SentAhead": {"why": "its scratch holds nothing to send"}}),
        "no pass due says a pass, or no why"
    );
    assert!(none.says_one(), "one why is more than one");
    let long = SentAhead::none(&format!("its scratch\n{}", "holds nothing ".repeat(400)));
    let why = long.why.as_deref().unwrap_or_default();
    assert!(
        long.says_one() && why.chars().count() <= SentAhead::WHY_MOST,
        "a why past its bound is said whole: {} characters",
        why.chars().count()
    );
    assert!(
        !why.contains('\n'),
        "a control character is said as itself: {why:?}"
    );
}

// What says both, neither, a pass numbered nothing or a why past
// its bound is no answer to a pass asked sent: whoever reads it
// fails the pass, and never takes it as one that stands.
#[test]
fn an_answer_that_says_both_or_neither_or_past_its_bounds_says_no_one_thing() {
    let both = SentAhead {
        pass: Some(4),
        why: Some("none was due".to_owned()),
    };
    let unnumbered = SentAhead::stands(0);
    let wordy = SentAhead {
        pass: None,
        why: Some("w".repeat(SentAhead::WHY_MOST + 1)),
    };
    for (amiss, what) in [
        (both, "both"),
        (SentAhead::default(), "neither"),
        (unnumbered, "a pass numbered nothing"),
        (wordy, "a why past its bound"),
    ] {
        assert!(
            !amiss.says_one(),
            "an answer that says {what} says one thing"
        );
    }
}

// A later build may say a key more of either: what this build reads
// stands, and the key is not written back.
#[test]
fn a_key_from_later_is_read_past_in_the_ask_and_in_its_answer() {
    let asked = json!({"SendAhead": {
        "quest": "HARBOR", "session": "0193-ab", "to": "tern", "whole": true,
    }});
    let answered = json!({"SentAhead": {"pass": 4, "bytes": 512}});

    assert_eq!(
        asked_back(&asked),
        json!({"SendAhead": {"quest": "HARBOR", "session": "0193-ab", "to": "tern"}}),
        "wanted what this build reads of the ask, and no key it doesn't"
    );
    assert_eq!(
        answered_back(&answered),
        json!({"SentAhead": {"pass": 4}}),
        "wanted what this build reads of the answer, and no key it doesn't"
    );
}
