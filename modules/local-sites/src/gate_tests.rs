//! The tests of what a page may ask a feed: what each ask comes to, read,
//! acted or refused in its own words.

use std::collections::BTreeMap;
use std::path::PathBuf;

use super::*;

fn node() -> Feed {
    Feed {
        socket: PathBuf::from("/run/node.sock"),
        kinds: BTreeMap::from([
            ("machine".to_owned(), Kind::default()),
            (
                "session".to_owned(),
                Kind {
                    fields: Some(vec!["title".to_owned(), "presence".to_owned()]),
                    deep: None,
                    limit: None,
                },
            ),
        ]),
        silent: None,
        acts: Vec::new(),
        answers: None,
    }
}

/// What a line comes to for a page on a plain name, which reads.
fn pass(feed: &Feed, line: &str) -> Passed {
    super::pass(feed, Some(PLAIN), line)
}

/// What a page on a plain name is told when it asks an act.
const PLAIN: &str = "only a page at http://live.localhost:8484 may act";

/// The node's feed, taking `acts` for a page.
fn taking(acts: &[&str]) -> Feed {
    Feed {
        acts: acts.iter().map(|act| (*act).to_owned()).collect(),
        ..node()
    }
}

/// What `asked` comes to on `feed` for a page the acting name served:
/// the act passed, or the words it is refused in.
fn acted(feed: &Feed, asked: &Value) -> Result<Act, String> {
    match super::pass(feed, None, &asked.to_string()) {
        Passed::Act { id, act } if id == asked["id"] => Ok(act),
        Passed::Refused(answer) if answer["error"]["code"] == "refused" => {
            Err(answer["error"]["message"].as_str().unwrap_or("").to_owned())
        }
        other => Err(format!("neither an act nor refused: {other:?}")),
    }
}

fn code(passed: &Passed) -> &str {
    match passed {
        Passed::Refused(answer) => answer["error"]["code"].as_str().unwrap_or(""),
        _ => "",
    }
}

#[test]
fn a_watch_of_a_declared_kind_takes_the_fields_it_shows() {
    assert_eq!(
        pass(&node(), r#"{"id": 3, "ask": "watch", "kind": "session"}"#),
        Passed::Watch {
            id: json!(3),
            kind: "session".to_owned(),
            keys: None,
            fields: Some(vec!["title".to_owned(), "presence".to_owned()]),
        }
    );
}

#[test]
fn a_watch_may_narrow_to_keys_and_to_fields_it_shows() {
    let passed = pass(
        &node(),
        &json!({
            "id": 4, "ask": "watch", "kind": ["session"],
            "keys": ["session:a"], "fields": ["title"]
        })
        .to_string(),
    );
    assert_eq!(
        passed,
        Passed::Watch {
            id: json!(4),
            kind: "session".to_owned(),
            keys: Some(vec!["session:a".to_owned()]),
            fields: Some(vec!["title".to_owned()]),
        }
    );
}

#[test]
fn a_field_or_kind_the_feed_doesnt_show_is_refused() {
    let wider = r#"{"id": 5, "ask": "watch", "kind": "session", "fields": ["text"]}"#;
    assert_eq!(code(&pass(&node(), wider)), "refused");
    let other = r#"{"id": 6, "ask": "watch", "kind": "message"}"#;
    assert_eq!(code(&pass(&node(), other)), "unknown-kind");
    let two = r#"{"id": 7, "ask": "watch", "kind": ["machine", "session"]}"#;
    assert_eq!(code(&pass(&node(), two)), "unknown-kind");
}

#[test]
fn an_act_is_refused_and_never_passed_on() {
    for act in ["steer", "update", "settings", "charge-limit"] {
        let line = format!(r#"{{"id": 8, "ask": "{act}"}}"#);
        assert_eq!(code(&pass(&node(), &line)), "refused", "{act}");
    }
}

#[test]
fn a_page_cant_ask_how_the_feed_asks() {
    let deep = r#"{"id": 9, "ask": "watch", "kind": "session", "deep": ["presence"]}"#;
    assert_eq!(code(&pass(&node(), deep)), "refused");
}

#[test]
fn a_get_names_only_keys_of_kinds_it_shows() {
    assert_eq!(
        pass(
            &node(),
            r#"{"id": 10, "ask": "get", "keys": ["machine:kestrel"]}"#
        ),
        Passed::Once {
            id: json!(10),
            asked: json!({"ask": "get", "keys": ["machine:kestrel"]})
        }
    );
    let message = r#"{"id": 11, "ask": "get", "keys": ["machine:kestrel", "message:m1"]}"#;
    assert_eq!(code(&pass(&node(), message)), "unknown-kind");
}

#[test]
fn a_list_asks_for_the_fields_shown() {
    assert_eq!(
        pass(
            &node(),
            r#"{"id": 12, "ask": "list", "kind": "session", "limit": 5}"#
        ),
        Passed::Once {
            id: json!(12),
            asked: json!({
                "ask": "list", "kind": "session", "fields": ["title", "presence"], "limit": 5
            })
        }
    );
}

#[test]
fn a_record_shows_only_its_kinds_declared_fields() {
    let session = json!({"key": "session:a", "title": "A", "cwd": "/home/joel/secret"});
    assert_eq!(
        shown(&node(), &session),
        Some(json!({"key": "session:a", "title": "A"}))
    );
    assert_eq!(
        shown(&node(), &json!({"key": "message:m1", "text": "hi"})),
        None
    );
    assert_eq!(kind_of("summary"), "summary", "a record kept alone");
}

#[test]
fn a_line_that_isnt_an_ask_is_named_so() {
    assert_eq!(code(&pass(&node(), "not json")), "not-an-ask");
    assert_eq!(code(&pass(&node(), r#"{"id": 1}"#)), "not-an-ask");
}

#[test]
fn an_act_is_passed_as_its_name_its_address_and_a_talks_words() {
    let every = taking(&ACTS);
    for name in ["pause", "resume", "wake", "park", "stop", "close"] {
        assert_eq!(
            acted(
                &every,
                &json!({"id": 1, "ask": "act", "act": name, "address": "skiff7"})
            ),
            Ok(Act {
                name,
                address: "SKIFF7".to_owned(),
                text: None,
                answers: None
            }),
            "{name} for an address in small letters goes in its capitals"
        );
    }
    let talk = json!({"id": "t", "ask": "act", "act": "talk", "address": "SKIFF7",
        "text": "what now?"});
    assert_eq!(
        acted(&every, &talk),
        Ok(Act {
            name: "talk",
            address: "SKIFF7".to_owned(),
            text: Some("what now?".to_owned()),
            answers: None
        })
    );
}

#[test]
fn an_answer_is_passed_with_its_want_and_the_choice_it_picks() {
    let want = "question@2026-12-14T07:02:03.456Z";
    let ask = |fields: Value| {
        let mut asked = json!({"id": 1, "ask": "act", "act": "answer", "address": "skiff7"});
        for (name, value) in fields.as_object().into_iter().flatten() {
            asked[name.as_str()] = value.clone();
        }
        acted(&taking(&ACTS), &asked)
    };
    let passed = |raised| {
        let want = want.to_owned();
        Ok(Act {
            name: "answer",
            address: "SKIFF7".to_owned(),
            text: Some("yes".to_owned()),
            answers: Some(Answers { want, raised }),
        })
    };
    assert_eq!(
        ask(json!({"want": want, "raised": 3, "value": "yes", "text": "and more"})),
        passed(Some(3)),
        "a pick goes with its want and the raising the page was shown"
    );
    assert_eq!(
        ask(json!({"want": want, "value": "yes", "other": null})),
        passed(None),
        "and with no raising where it was shown none"
    );
    let unnamed = "an answer names the want it answers, as `want`";
    let unpicked = "an answer picks a choice the session offered, as `value`";
    let long = "an answer's want and its choice say 200 characters at most";
    for (fields, why) in [
        (json!({"value": "yes"}), unnamed),
        (json!({"want": " ", "value": "yes"}), unnamed),
        (json!({"want": want, "value": "yes", "raised": 0}), NO_COUNT),
        (
            json!({"want": want, "value": "yes", "raised": "3"}),
            NO_COUNT,
        ),
        (
            json!({"want": want, "value": "yes", "raised": RAISED_MOST + 1}),
            NO_COUNT,
        ),
        (json!({"want": want}), unpicked),
        (json!({"want": want, "value": " "}), unpicked),
        (json!({"want": want, "other": "not yet"}), OWN_WORDS),
        (
            json!({"want": want, "value": "yes", "other": "no"}),
            OWN_WORDS,
        ),
        (
            json!({"want": "w".repeat(NAMED_MOST + 1), "value": "yes"}),
            long,
        ),
        (
            json!({"want": want, "value": "v".repeat(NAMED_MOST + 1)}),
            long,
        ),
    ] {
        assert_eq!(ask(fields.clone()), Err(why.to_owned()), "of {fields}");
    }
    assert!(
        OWN_WORDS.len() < 240 && OWN_WORDS.ends_with("answer it in the launcher"),
        "a refusal a page says whole is short and ends on a way: {OWN_WORDS}"
    );
}

#[test]
fn nothing_a_page_says_beside_the_four_is_passed_on() {
    let stuffed = json!({"id": 1, "ask": "act", "act": "stop", "address": "SKIFF7",
        "text": "and carry on", "from": "machine", "by": "tern", "now": true,
        "to": "kestrel", "at": "then", "want": "w", "value": "v",
        "steer": {"act": "carry", "to": "kestrel"}});
    assert_eq!(
        acted(&taking(&ACTS), &stuffed),
        Ok(Act {
            name: "stop",
            address: "SKIFF7".to_owned(),
            text: None,
            answers: None
        }),
        "a page's own from, by, steer or words reached an act that isn't a talk"
    );
}

#[test]
fn a_page_on_a_plain_name_reads_and_cant_act() {
    let asked = json!({"id": 1, "ask": "act", "act": "pause", "address": "SKIFF7"});
    assert_eq!(
        super::pass(&taking(&ACTS), Some(PLAIN), &asked.to_string()),
        Passed::Refused(error(&json!(1), "refused", PLAIN)),
        "an act from a page the acting name didn't serve"
    );
    assert_eq!(
        pass(&taking(&ACTS), r#"{"id": 2, "ask": "hello"}"#),
        Passed::Hello { id: json!(2) },
        "and the same page reads"
    );
}

#[test]
fn an_act_is_refused_by_the_first_thing_that_doesnt_hold() {
    let ask = |act: Value, address: Value, text: Value| {
        let mut asked = json!({"id": 1, "ask": "act", "act": act});
        asked["address"] = address;
        asked["text"] = text;
        asked
    };
    let odd = ask(json!("carry"), json!("no address"), json!(""));
    assert_eq!(
        super::pass(&node(), Some(PLAIN), &odd.to_string()),
        Passed::Refused(error(&json!(1), "refused", PLAIN)),
        "who asks is weighed first"
    );
    assert_eq!(
        acted(&node(), &odd),
        Err("this feed takes no act".to_owned()),
        "then whether the feed takes any"
    );
    let one_of = "an act is one of pause, resume, wake, park, stop, close, talk, \
                  answer, home, named as `act`";
    for other in [json!("carry"), json!("move"), json!("fill"), json!(7)] {
        assert_eq!(
            acted(
                &taking(&ACTS),
                &ask(other.clone(), json!("no address"), json!(""))
            ),
            Err(one_of.to_owned()),
            "then that {other} is an act at all"
        );
    }
    assert_eq!(
        acted(
            &taking(&ACTS),
            &json!({"id": 1, "ask": "act", "address": "SKIFF7"})
        ),
        Err(one_of.to_owned()),
        "as one naming none isn't"
    );
    assert_eq!(
        acted(
            &taking(&["pause"]),
            &ask(json!("close"), json!("no address"), json!(""))
        ),
        Err("this feed takes no close".to_owned()),
        "then that the feed takes this one"
    );
    for none in [Value::Null, json!("")] {
        assert_eq!(
            acted(&taking(&ACTS), &ask(json!("talk"), none, json!(""))),
            Err("talk names the session it's for, as `address`".to_owned()),
            "then that it names a session"
        );
    }
    let misshaped = "talk names an address out of shape: one is ASCII letters and digits, \
                     12 at most";
    // The long s capitalises to S: sent on, it would steer SKIFF.
    for odd in [
        json!("\u{17f}kiff"),
        json!("SKI\nFF"),
        json!("SKIFF-1"),
        json!("ABCDEFGHIJKLM"),
        json!(["SKIFF"]),
        json!(7),
    ] {
        assert_eq!(
            acted(&taking(&ACTS), &ask(json!("talk"), odd.clone(), json!(""))),
            Err(misshaped.to_owned()),
            "by an address, which {odd} is none"
        );
    }
    for wordless in [Value::Null, json!(""), json!(" \n"), json!(7)] {
        assert_eq!(
            acted(
                &taking(&ACTS),
                &ask(json!("talk"), json!("SKIFF7"), wordless.clone())
            ),
            Err("a talk has words to say, as `text`".to_owned()),
            "and last that a talk has words, which {wordless} isn't"
        );
    }
}

#[test]
fn a_talk_is_held_to_the_most_words_the_server_sends() {
    let talk = |long: usize| {
        let text = "a".repeat(long);
        acted(
            &taking(&ACTS),
            &json!({"id": 1, "ask": "act", "act": "talk", "address": "SKIFF7", "text": text}),
        )
        .map(|act| act.text.map_or(0, |text| text.len()))
    };
    assert_eq!(talk(TALK_MOST), Ok(TALK_MOST), "the most is taken");
    assert_eq!(
        talk(TALK_MOST + 1),
        Err("a talk says 65536 bytes at most, and this says 65537".to_owned()),
        "and a byte more is refused"
    );
}

/// What `asked` comes to on `feed` for a page the acting name served,
/// where it asks an act on the house.
fn on_the_house(feed: &Feed, asked: &Value) -> Result<House, String> {
    match super::pass(feed, None, &asked.to_string()) {
        Passed::House { id, house } if id == asked["id"] => Ok(house),
        Passed::Refused(answer) if answer["error"]["code"] == "refused" => {
            Err(answer["error"]["message"].as_str().unwrap_or("").to_owned())
        }
        other => Err(format!(
            "neither an act on the house nor refused: {other:?}"
        )),
    }
}

fn heat() -> Value {
    json!({"id": 1, "ask": "act", "act": "home", "do": "set",
        "device": "mac:02:00:00:00:00:0d", "control": "heat", "to": "21.5"})
}

#[test]
fn an_act_on_the_house_passes_only_where_its_feed_takes_it() {
    let passed = on_the_house(&taking(&["home"]), &heat()).map(|house| house.asked());
    assert_eq!(
        passed,
        Ok(
            json!({"ask": "home", "do": "set", "device": "mac:02:00:00:00:00:0d",
            "control": "heat", "to": "21.5"})
        )
    );
    assert_eq!(
        super::pass(&taking(&["home"]), Some(PLAIN), &heat().to_string()),
        Passed::Refused(error(&json!(1), "refused", PLAIN)),
        "a page the acting name didn't serve acted on the house"
    );
    assert_eq!(
        on_the_house(&node(), &heat()),
        Err("this feed takes no act".to_owned())
    );
    assert_eq!(
        on_the_house(&taking(&ACTS), &heat()),
        Err("this feed takes no home".to_owned()),
        "a feed taking every act on a session took one on the house"
    );
    let unsure = json!({"id": 1, "ask": "act", "act": "home", "do": "set",
        "device": "mac:02:00:00:00:00:0a", "control": "bolt", "to": "unlocked"});
    let why = on_the_house(&taking(&["home"]), &unsure).expect_err("an unsure unlock");
    assert!(why.starts_with("unlocking opens the door"), "{why}");
}

#[test]
fn a_refused_act_is_kept_by_whom_it_was_for() {
    assert_eq!(
        act_said(&heat().to_string()),
        Some(("home".to_owned(), "mac:02:00:00:00:00:0d".to_owned())),
        "an act on the house by its device"
    );
    let stop = json!({"ask": "act", "act": "stop", "address": "SKIFF7", "device": "x"});
    assert_eq!(
        act_said(&stop.to_string()),
        Some(("stop".to_owned(), "SKIFF7".to_owned())),
        "an act on a session by its address"
    );
    assert_eq!(act_said(r#"{"ask": "get"}"#), None, "no act");
}
