//! How a session stands on a machine, as the socket reads a node's
//! word of it and writes it back.

use crate::wire::Stands;

const SINCE: &str = "2026-12-16T09:00:00Z";

// Whoever asks how a session stands may be a build apart from the
// node that answers, and purges by what it reads, so each way of
// standing is held to the letter here.
#[test]
fn each_way_a_session_stands_is_written_as_it_is_read() {
    let ended = format!(r#"{{"is":"ended","since":"{SINCE}"}}"#);
    let exited = format!(
        r#"{{"is":"ended","since":"{SINCE}","by":["own","seen"],"how":"exited","code":3}}"#
    );
    let asked = format!(r#"{{"is":"ended","since":"{SINCE}","how":"asked","asked_by":"itself"}}"#);
    for said in [
        r#"{"is":"runs"}"#,
        r#"{"is":"parked"}"#,
        r#"{"is":"carried","to":"osprey"}"#,
        ended.as_str(),
        exited.as_str(),
        asked.as_str(),
        r#"{"is":"unknown"}"#,
    ] {
        let read: Stands = serde_json::from_str(said).expect("the word reads");
        assert_eq!(
            serde_json::to_string(&read).expect("it writes"),
            said,
            "{said} is written as it was read"
        );
    }
}

// A node from before an end's code says none, and one whose session
// was asked to end has none to say: each reads as an end with no
// code, and no key is written for it.
#[test]
fn an_end_that_says_no_code_reads_as_one_with_none_and_writes_no_key_for_it() {
    let said = format!(r#"{{"is":"ended","since":"{SINCE}","how":"exited"}}"#);
    let read: Stands = serde_json::from_str(&said).expect("an end with no code reads");
    assert_eq!(
        read,
        Stands::Ended {
            since: SINCE.to_owned(),
            by: Vec::new(),
            how: Some("exited".to_owned()),
            code: None,
            asked_by: None,
        },
        "an end that says no code is one with none"
    );
    assert_eq!(
        serde_json::to_string(&read).expect("it writes"),
        said,
        "and no key is written for a code it has none of"
    );
}

// A program a signal ended may be said with a code below nought by a
// later node, and that reads as the number it is.
#[test]
fn an_ends_code_reads_below_nought_and_past_a_byte() {
    for code in [-1_i32, 0, 255, 256] {
        let said = format!(r#"{{"is":"ended","since":"{SINCE}","how":"exited","code":{code}}}"#);
        let read: Stands = serde_json::from_str(&said).expect("the code reads");
        let Stands::Ended { code: read, .. } = read else {
            panic!("{said} reads as an end");
        };
        assert_eq!(read, Some(code), "the code {code} reads as it was said");
    }
}

// A later node may say more of how a session stands than this build
// knows, and what it knows of it reads all the same.
#[test]
fn a_word_of_how_a_session_stands_with_a_key_from_later_reads_as_one_without_it() {
    let known = format!(r#"{{"is":"ended","since":"{SINCE}","how":"exited","code":3}}"#);
    let more = format!(
        r#"{{"is":"ended","since":"{SINCE}","how":"exited","code":3,"later":["of","it"]}}"#
    );
    let read: Stands = serde_json::from_str(&more).expect("a later node's word reads");
    assert_eq!(
        serde_json::to_string(&read).expect("it writes"),
        known,
        "what this build knows of it is kept, and the key from later is not"
    );
    let runs: Stands =
        serde_json::from_str(r#"{"is":"runs","later":true}"#).expect("one that runs reads too");
    assert_eq!(
        runs,
        Stands::Runs,
        "a session that runs, said with more, runs"
    );
}

// A node from before a carry was said beside how a session stands
// reads each word it knows as it did, whatever is said beside it:
// what purges by the word keeps its claim as before.
#[test]
fn a_parked_or_unknown_session_said_with_a_key_from_later_reads_as_one_without_it() {
    for (said, known) in [
        (r#"{"is":"parked","later":{"of":"it"}}"#, Stands::Parked),
        (r#"{"is":"unknown","later":{"of":"it"}}"#, Stands::Unknown),
    ] {
        let read: Stands = serde_json::from_str(said).expect("a later node's word reads");
        assert_eq!(read, known, "{said} reads as the word it opens with");
    }
}

/// What a node's answer that the session `0e51` stands as `said` is
/// written back as once read, of that session alone.
fn written_back(said: &str) -> String {
    let opens = r#"{"Stands":{"0e51":"#;
    let answer = format!("{opens}{said}}}}}");
    let read: crate::wire::Response = serde_json::from_str(&answer).expect("the answer reads");
    let written = serde_json::to_string(&read).expect("it writes");
    let of_it = written
        .strip_prefix(opens)
        .and_then(|rest| rest.strip_suffix("}}"));
    of_it.expect("it is written as an answer").to_owned()
}

// What is said beside how a session stands rides an answer others
// purge by, so one out of shape or past its bound fails no answer:
// it reads as none said, whole, and the word it rode beside is kept.
#[test]
fn a_carry_said_out_of_shape_reads_as_none_said_and_the_word_beside_it_is_kept() {
    let long = "t".repeat(129);
    let at = "2026-11-15T20:00:00Z";
    let said = [
        r#""tern""#.to_owned(),
        "null".to_owned(),
        "[]".to_owned(),
        "{}".to_owned(),
        r#"{"to":"tern","failed":"start"}"#.to_owned(),
        format!(r#"{{"to":"tern","at":"{at}"}}"#),
        format!(r#"{{"failed":"start","at":"{at}"}}"#),
        format!(r#"{{"to":7,"failed":"start","at":"{at}"}}"#),
        format!(r#"{{"to":"tern","failed":["start"],"at":"{at}"}}"#),
        r#"{"to":"tern","failed":"start","at":1797339027}"#.to_owned(),
        format!(r#"{{"to":"","failed":"start","at":"{at}"}}"#),
        format!(r#"{{"to":"tern","failed":"","at":"{at}"}}"#),
        r#"{"to":"tern","failed":"start","at":""}"#.to_owned(),
        format!(r#"{{"to":"{long}","failed":"start","at":"{at}"}}"#),
        format!(r#"{{"to":"tern","failed":"{long}","at":"{at}"}}"#),
        format!(r#"{{"to":"tern","failed":"start","at":"{long}"}}"#),
    ];
    for carry in said {
        for is in ["runs", "parked", "unknown"] {
            assert_eq!(
                written_back(&format!(r#"{{"is":"{is}","carry":{carry}}}"#)),
                format!(r#"{{"is":"{is}"}}"#),
                "{is} said with the carry {carry} reads as {is} alone"
            );
        }
    }
}

/// A carry to tern that failed at its start step, as a node says one
/// beside how its session stands.
const CARRY: &str = r#"{"to":"tern","failed":"start","at":"2026-11-15T20:00:00Z"}"#;

// A node says beside a session that runs on its machine, is parked
// there or isn't known that the session's newest carry from there
// failed, so whoever asked the carry reads it by the session's id.
// It is written after the word, as it was read, and the word as it
// is without it.
#[test]
fn a_carry_said_beside_how_a_session_stands_is_written_as_it_is_read() {
    for is in ["runs", "parked", "unknown"] {
        let said = format!(r#"{{"is":"{is}","carry":{CARRY}}}"#);
        assert_eq!(
            written_back(&said),
            said,
            "{is} said with a carry is written as it was read"
        );
    }
}

// Each word of a carry is text of 128 bytes at the most: one at the
// bound is kept, and one a byte past it reads as no carry said.
#[test]
fn a_carrys_word_is_kept_at_its_bound_and_one_past_it_reads_as_no_carry_said() {
    let at = "2026-11-15T20:00:00Z";
    for long in [128, 129] {
        let word = "w".repeat(long);
        for carry in [
            format!(r#"{{"to":"{word}","failed":"start","at":"{at}"}}"#),
            format!(r#"{{"to":"tern","failed":"{word}","at":"{at}"}}"#),
            format!(r#"{{"to":"tern","failed":"start","at":"{word}"}}"#),
        ] {
            let said = format!(r#"{{"is":"runs","carry":{carry}}}"#);
            let kept = if long == 128 {
                said.clone()
            } else {
                r#"{"is":"runs"}"#.to_owned()
            };
            assert_eq!(
                written_back(&said),
                kept,
                "a word of {long} bytes in the carry {carry}"
            );
        }
    }
}

/// The line a terminal is shown of the session `0e51`, which a
/// node's answer says stands as `said`.
fn line_of(said: &str) -> String {
    let answer = format!(r#"{{"Stands":{{"0e51":{said}}}}}"#);
    let read: crate::wire::Response = serde_json::from_str(&answer).expect("the answer reads");
    let crate::wire::Response::Stands(stands) = read else {
        panic!("{answer} reads as an answer of how sessions stand");
    };
    stands["0e51"].to_string()
}

// The line a person reads of a session says its failed carry after
// how it stands, the machine and the step as text, and says nothing
// more of one carried on or ended, whatever was said beside it.
#[test]
fn the_line_of_a_session_says_the_carry_said_beside_how_it_stands() {
    let failed = "its newest carry from here, to tern, failed at its start step";
    for (is, line) in [
        ("runs", format!("runs here; {failed}")),
        ("parked", format!("is parked here, to be woken; {failed}")),
        (
            "unknown",
            format!("isn't known to have ended: nothing here says how it stands, but {failed}"),
        ),
    ] {
        let said = format!(r#"{{"is":"{is}","carry":{CARRY}}}"#);
        assert_eq!(line_of(&said), line, "{is} said with a carry");
    }
    let steers = r#"{"is":"runs","carry":{"to":"te\u001b[2Jrn","failed":"st\nart","at":"x"}}"#;
    assert_eq!(
        line_of(steers),
        "runs here; its newest carry from here, to te\\u{1b}[2Jrn, failed at its st\\nart step",
        "what the node named is escaped, so nothing it holds steers a terminal"
    );
    let carried = format!(r#"{{"is":"carried","to":"osprey","carry":{CARRY}}}"#);
    assert_eq!(
        line_of(&carried),
        "was carried to osprey, which started it",
        "one carried on is that machine's to speak of"
    );
}
