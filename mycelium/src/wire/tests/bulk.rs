//! A session's scratch parts sent by the bulk road, as the socket
//! reads the two asks and their answer and writes each back, and
//! the word of a landing with them. Each is said here as the JSON
//! its asker writes, so these cases read the socket's words and no
//! type of this build's.

use serde_json::{Value, json};

use super::bid::unread;
use crate::wire::{Request, Response};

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
