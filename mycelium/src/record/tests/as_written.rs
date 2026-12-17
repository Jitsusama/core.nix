//! A record's words read as they were written: a word that is a map
//! of the one name the JSON library keeps to itself is that map,
//! never the text under the name read again, and a word that can't
//! be read at all costs its record that word alone.

use serde_json::{Value, json};

use crate::record::{Message, Session};

/// The one name the library's own reader of a word keeps to itself.
const ITS_OWN: &str = "$serde_json::private::RawValue";

/// When the want here began, as the harness writes a time.
const SINCE: &str = "2026-12-14T07:00:00.000Z";

/// `text` as the one value of a map under the library's own name, as
/// a record's text says it.
fn under_its_own(text: &str) -> String {
    json!({ ITS_OWN: text }).to_string()
}

/// The record of a session at REEF01 whose text says `more` after
/// its state, read from that text and written again.
fn written(more: &str) -> Value {
    let record = format!(
        "{{\"id\":\"019a0000-0000-7000-8000-000000000000\",\"address\":\"REEF01\",\
         \"machine\":\"kestrel\",\"groups\":[],\"state\":\"busy\",{more}\
         \"at\":\"2026-12-14T07:01:00Z\"}}"
    );
    let read: Session = serde_json::from_str(&record)
        .unwrap_or_else(|why| panic!("a record that says {more} reads: {why}"));
    serde_json::to_value(&read).expect("a record is written")
}

// A presence is its session's words, and a record says it whole
// again. The library's own reader took a map of its one name as the
// text under it, read again: a session went by the addresses that
// text named. Such a presence, one that holds such a map and one
// past reading are no presence, and the record stands.
#[test]
fn a_presence_under_the_librarys_own_name_or_past_reading_is_none_and_its_record_stands() {
    let plain = written(r#""presence":{"addresses":["REEF02"]},"#);
    assert_eq!(
        plain["presence"],
        json!({"addresses": ["REEF02"]}),
        "a presence said plainly, as its record says it again"
    );
    for unsaid in [
        under_its_own(r#"{"addresses":["REEF02"]}"#),
        format!(r#"{{"owner":{}}}"#, under_its_own("7")),
        under_its_own("no word at all"),
        "1e999".to_owned(),
    ] {
        let read = written(&format!(r#""presence":{unsaid},"#));
        assert_eq!(
            read.get("presence"),
            None,
            "what a record says again of a presence said as {unsaid}"
        );
        assert_eq!(read["address"], "REEF01", "the record that said {unsaid}");
    }
}

// What a node says of a session's return is read word by word, and a
// word of it under the library's own name was read as the text under
// it: a return nobody said, or one begun by whom that text named.
// The return, or the word, is none, and one past reading costs the
// record its return alone.
#[test]
fn a_return_under_the_librarys_own_name_or_past_reading_is_none_and_its_record_stands() {
    let plain = written(r#""returning":{"state":"waits","was":"h-1","begins":"node"},"#);
    assert_eq!(
        plain["returning"],
        json!({"state": "waits", "was": "h-1", "begins": "node"}),
        "a return said plainly, as its record says it again"
    );
    for unsaid in [
        under_its_own(r#"{"state":"waits","was":"h-1"}"#),
        r#"{"state":"waits","was":"h-1","hold":1e999}"#.to_owned(),
        "1e999".to_owned(),
    ] {
        let read = written(&format!(r#""returning":{unsaid},"#));
        assert_eq!(
            read.get("returning"),
            None,
            "what a record says again of a return said as {unsaid}"
        );
    }
    let begins = under_its_own("\"node\"");
    let read = written(&format!(
        r#""returning":{{"state":"waits","was":"h-1","begins":{begins}}},"#
    ));
    assert_eq!(
        read["returning"],
        json!({"state": "waits", "was": "h-1"}),
        "a return whose `begins` is text under the library's own name"
    );
}

// A want's id, its ask and its marks are read leniently, each a word
// that costs the want itself alone. Under the library's own name
// each was read as the text under it, so a want was answered by
// choices, or marked held, that its session never said so; and one
// past reading cost the session its whole record.
#[test]
fn a_wants_word_under_the_librarys_own_name_or_past_reading_costs_the_want_that_word_alone() {
    let bare = json!({"kind": "question", "since": SINCE, "said": "Which tide?"});
    let ask = under_its_own(r#"{"choices":[{"value":"ebb"}]}"#);
    for more in [
        format!(r#""id":{}"#, under_its_own("\"question@ebb\"")),
        format!(r#""ask":{ask}"#),
        format!(r#""held":{}"#, under_its_own("true")),
        format!(r#""answer":{}"#, under_its_own("true")),
        r#""id":1e999"#.to_owned(),
        r#""ask":1e999"#.to_owned(),
        r#""held":1e999"#.to_owned(),
        r#""answer":1e999"#.to_owned(),
    ] {
        let read = written(&format!(
            r#""wants":{{"kind":"question","since":"{SINCE}","said":"Which tide?",{more}}},"#
        ));
        assert_eq!(
            read["wants"], bare,
            "what a record says again of a want that says {more}"
        );
    }
}

// A message keeps each field this build names no field for and says
// it again to those reading through it. One under the library's own
// name was said again as the text under it, another word than was
// sent, and one whose text was no word cost the whole message. Such
// a field is left out, and the message and its other fields stand.
#[test]
fn a_messages_field_under_the_librarys_own_name_is_left_out_and_the_message_stands() {
    let written = |more: &str| {
        let message = format!(
            r#"{{"id":"m-1","at":"2026-12-14T07:01:00Z","from":"REEF01","groups":[],
                "text":"hello"{more}}}"#
        );
        let read: Message = serde_json::from_str(&message)
            .unwrap_or_else(|why| panic!("a message that says {more} reads: {why}"));
        serde_json::to_value(&read).expect("a message is written")
    };
    let plain = written(r#","starts":"09:00","proposes":{"at":["dawn",{"tide":7}]}"#);
    assert_eq!(
        (&plain["starts"], &plain["proposes"]),
        (&json!("09:00"), &json!({"at": ["dawn", {"tide": 7}]})),
        "fields said plainly, as the message says them again"
    );
    for unsaid in [
        under_its_own("\"09:00\""),
        under_its_own("no word at all"),
        format!(r#"{{"at":{}}}"#, under_its_own("7")),
    ] {
        let read = written(&format!(r#","starts":{unsaid},"ends":"17:00""#));
        assert_eq!(
            read.get("starts"),
            None,
            "what a message says again of a field said as {unsaid}"
        );
        assert_eq!(
            (&read["ends"], &read["text"]),
            (&json!("17:00"), &json!("hello")),
            "the field after it and the message's words, where a field is said as {unsaid}"
        );
    }
}
