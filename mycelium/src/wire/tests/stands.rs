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
