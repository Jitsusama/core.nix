//! What a landing's node counted of a scratch laid, as the socket
//! reads and writes it beside the arrival of the ask that the
//! scratch left be taken, and the bounds it is held to.

use serde_json::{Value, json};

use super::relayed_ended::asked_back;
use crate::wire::{CountedPart, FromCounted, Request};

/// A sum as a count says one: `of` sixty-four times.
fn sum(of: char) -> String {
    of.to_string().repeat(FromCounted::SUM_LONG)
}

/// What tern's node counted of the two parts HARBOR's scratch
/// crossed in.
fn counted() -> Value {
    json!({"carry": "2026-11-28T20:00:12.004Z", "parts": [
        {"file": "s-harbour.scratch.0.tar", "entries": 3, "bytes": 4096, "sha256": sum('a')},
        {"file": "s-harbour.scratch.1.tar", "entries": 1, "bytes": 0, "sha256": sum('b')},
    ]})
}

/// What tern's node asks of skiff for HARBOR's session with
/// `counted` beside its arrival.
fn landed_with(counted: &Value) -> Value {
    json!({"SettleLanded": {
        "session": "s-harbour", "arrival": {"whole": true}, "from": "tern",
        "from_counted": counted,
    }})
}

/// `counted` read as a count.
fn count_of(counted: Value) -> FromCounted {
    serde_json::from_value(counted).expect("a count reads")
}

// The count is the node's word and the arrival the session's, so
// the count is read beside the arrival, never in it, and an ask
// that hands none is written with no key for one. A key from later
// in a count could say which of a part was counted, and a node
// that passed it by would hold the part to more than was counted:
// such a count is refused whole.
#[test]
fn what_a_landings_node_counted_is_read_beside_the_arrival_and_no_key_is_written_for_none() {
    let said = landed_with(&counted());
    let read = serde_json::from_value::<Request>(said.clone());
    let Ok(Request::SettleLanded(asked)) = read else {
        panic!("wanted {said} read as an ask to take a scratch, and it read as {read:?}");
    };
    assert_eq!(
        asked.from_counted,
        Some(count_of(counted())),
        "wanted the count read as it was said, each part in its order"
    );
    assert_eq!(asked_back(&said), said, "and written as it was read");
    let none = json!({"SettleLanded": {
        "session": "s-harbour", "arrival": {"whole": true}, "from": "tern",
    }});
    assert_eq!(
        asked_back(&none),
        none,
        "an ask that hands no count is written as one from before the count is"
    );
    for (what, later) in [
        ("in the count", {
            let mut later = counted();
            later["only"] = json!("the first half");
            later
        }),
        ("in a part", {
            let mut later = counted();
            later["parts"][0]["upto"] = json!(2);
            later
        }),
    ] {
        let said = landed_with(&later);
        let read = serde_json::from_value::<Request>(said.clone());
        assert!(
            read.is_err(),
            "a key from later {what}: wanted {said} refused whole, and it read as {read:?}"
        );
    }
}

// What is handed is bounded where it is made: so many parts, each
// named by one plain file name and one sum, and the whole no more
// bytes than an arrival may be. A count says which bound it passes,
// in words for a log, and one that passes any is never read from a
// frame's word.
#[test]
fn a_count_says_which_bound_it_passes_and_one_past_any_is_not_read_from_a_word() {
    let part = |file: &str, sha256: String| CountedPart {
        file: file.to_owned(),
        entries: u64::MAX,
        bytes: u64::MAX,
        sha256,
    };
    let of = |carry: &str, parts: Vec<CountedPart>| FromCounted {
        carry: carry.to_owned(),
        parts,
    };
    let plain = || part("s-harbour.scratch.0.tar", sum('a'));
    let most = FromCounted::PARTS_MOST;
    let fullest = of(
        &"t".repeat(FromCounted::CARRY_MOST),
        vec![part(&"f".repeat(FromCounted::FILE_MOST), sum('f')); most],
    );
    assert_eq!(
        fullest.past(),
        None,
        "the most parts, each named at its longest, is within every bound"
    );
    let written = serde_json::to_vec(&fullest).expect("a count is JSON").len();
    assert!(
        written <= FromCounted::WRITTEN_MOST,
        "and is written in {written} bytes, which is past the most"
    );
    assert_eq!(
        FromCounted::read(json!(fullest)),
        Some(fullest),
        "so it is read from a frame's word as it was said"
    );
    let quoted = "\"".repeat(FromCounted::FILE_MOST);
    for (what, counted, says) in [
        ("no carry", of("", vec![plain()]), "names no carry"),
        (
            "a carry past a time's length",
            of(&"t".repeat(FromCounted::CARRY_MOST + 1), vec![plain()]),
            "names no carry",
        ),
        ("no part", of("t", Vec::new()), "names no part"),
        (
            "one part past the most",
            of("t", vec![plain(); most + 1]),
            "more parts",
        ),
        (
            "a file that is a path",
            of("t", vec![part("bulk/s-harbour.scratch.0.tar", sum('a'))]),
            "no plain name",
        ),
        (
            "a file that climbs",
            of("t", vec![part("..", sum('a'))]),
            "no plain name",
        ),
        (
            "a file named past the longest",
            of(
                "t",
                vec![part(&"f".repeat(FromCounted::FILE_MOST + 1), sum('a'))],
            ),
            "no plain name",
        ),
        (
            "a file whose name holds a line's end",
            of("t", vec![part("s-harbour\n.tar", sum('a'))]),
            "no plain name",
        ),
        (
            "a sum a character short",
            of("t", vec![part("p.tar", "a".repeat(63))]),
            "no SHA-256",
        ),
        (
            "a sum in capitals",
            of("t", vec![part("p.tar", sum('A'))]),
            "no SHA-256",
        ),
        (
            "names that are written in twice their bytes",
            of("t", vec![part(&quoted, sum('a')); most]),
            "more bytes",
        ),
    ] {
        let past = counted.past();
        assert!(
            past.is_some_and(|past| past.contains(says)),
            "{what}: wanted a bound named in words holding {says:?}, and it said {past:?}"
        );
        assert_eq!(
            FromCounted::read(json!(counted)),
            None,
            "{what}: and it isn't read from a frame's word"
        );
    }
    for (what, word) in [
        ("nothing", Value::Null),
        ("a text", json!("whole")),
        ("a list", json!([counted()])),
        ("a count with a key from later", {
            let mut later = counted();
            later["only"] = json!(1);
            later
        }),
    ] {
        assert_eq!(
            FromCounted::read(word),
            None,
            "{what} reads as no count, and costs its frame nothing else"
        );
    }
}
