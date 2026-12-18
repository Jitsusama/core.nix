//! What a page may ask a feed. Every page reads: of the daemon interface
//! (docs/daemons.md) it may say `hello`, `get`, `list`, `watch`, `unwatch`
//! and `health`, and only of the kinds and fields its feed declares. One
//! ask more is the server's own, `act`: an act from the closed list its
//! feed declares, the address of the session it is for, and a talk's
//! words. It is passed only for a page the acting name served, by the
//! origin its feed's handshake said (door.rs), on a feed that takes that
//! act, for an address of an address's shape, and a talk with words short
//! enough; each is asked in that order and refused in its own words. What
//! is passed is those three and nothing else of the page's line, and the
//! server writes the steer itself (act.rs). An act on the house, `home`,
//! is weighed by who asks and what the feed takes the same way, and then
//! by its own words (house.rs). Anything else is answered
//! with an error naming why, rather than passed on, so no page can update
//! a machine, carry a session or say whom a steer is from through a
//! daemon that would let a local client do so.
//!
//! The origin tells a page from a document only in a browser. Any process
//! on this machine that reaches the server's port can say any origin, so
//! an act is as open as the port is: what the gate stops is a document a
//! session wrote, and a page elsewhere, acting through Joel's browser.

use serde_json::{Value, json};

use crate::act::{ACTS, ANSWER, Act, Answers, NAMED_MOST, RAISED_MOST, TALK, TALK_MOST};
use crate::config::{Feed, Kind};
use crate::house::{self, House};

/// What one line from a page comes to.
#[derive(Debug, PartialEq)]
pub enum Passed {
    /// Said hello, answered here.
    Hello { id: Value },
    /// A watch of one declared kind, narrowed to these keys and fields.
    Watch {
        id: Value,
        kind: String,
        keys: Option<Vec<String>>,
        fields: Option<Vec<String>>,
    },
    /// The watch with this id ends.
    Unwatch { id: Value },
    /// An ask the daemon answers once, as it's to be sent.
    Once { id: Value, asked: Value },
    /// An act the page may ask, for the server to write as a steer.
    Act { id: Value, act: Act },
    /// An act on the house the page may ask, for the server to write as
    /// net's own ask.
    House { id: Value, house: House },
    /// Refused, with the answer saying why.
    Refused(Value),
}

/// What a page's line `line` comes to on `feed`, for a page that `barred`
/// bars from acting, in the words it says, or that nothing bars.
pub fn pass(feed: &Feed, barred: Option<&str>, line: &str) -> Passed {
    let Ok(said) = serde_json::from_str::<Value>(line) else {
        return Passed::Refused(error(
            &Value::Null,
            "not-an-ask",
            "a line is one JSON object",
        ));
    };
    let id = said.get("id").cloned().unwrap_or(Value::Null);
    let ask = said.get("ask").and_then(Value::as_str).unwrap_or("");
    for unsupported in ["place", "every", "when", "deep"] {
        if said.get(unsupported).is_some() {
            return Passed::Refused(error(
                &id,
                "refused",
                &format!("a page can't ask with {unsupported}; the feed asks what it declares"),
            ));
        }
    }
    match ask {
        "hello" => Passed::Hello { id },
        "unwatch" => Passed::Unwatch { id },
        "health" => Passed::Once {
            asked: json!({"ask": "health"}),
            id,
        },
        "watch" => match one_kind(feed, &said) {
            Err(why) => Passed::Refused(error(&id, "unknown-kind", &why)),
            Ok((kind, declared)) => match fields(declared, &said) {
                Err(why) => Passed::Refused(error(&id, "refused", &why)),
                Ok(fields) => Passed::Watch {
                    id,
                    kind,
                    keys: words(said.get("keys")),
                    fields,
                },
            },
        },
        "list" => match one_kind(feed, &said) {
            Err(why) => Passed::Refused(error(&id, "unknown-kind", &why)),
            Ok((kind, declared)) => match fields(declared, &said) {
                Err(why) => Passed::Refused(error(&id, "refused", &why)),
                Ok(fields) => {
                    let mut asked = json!({"ask": "list", "kind": kind});
                    if let Some(fields) = fields {
                        asked["fields"] = json!(fields);
                    }
                    if let Some(limit) = said.get("limit") {
                        asked["limit"] = limit.clone();
                    }
                    Passed::Once { id, asked }
                }
            },
        },
        "get" => {
            let keys = words(said.get("keys")).unwrap_or_default();
            match keys
                .iter()
                .find(|key| !feed.kinds.contains_key(kind_of(key)))
            {
                Some(key) => Passed::Refused(error(
                    &id,
                    "unknown-kind",
                    &format!("{key} is of a kind this feed doesn't show"),
                )),
                None => Passed::Once {
                    asked: json!({"ask": "get", "keys": keys}),
                    id,
                },
            }
        }
        "act" if said.get("act") == Some(&json!(house::ACT)) => {
            match on_the_house(feed, barred, &said) {
                Ok(house) => Passed::House { id, house },
                Err(why) => Passed::Refused(error(&id, "refused", &why)),
            }
        }
        "act" => match act(feed, barred, &said) {
            Ok(act) => Passed::Act { id, act },
            Err(why) => Passed::Refused(error(&id, "refused", &why)),
        },
        "" => Passed::Refused(error(&id, "not-an-ask", "a line names its ask")),
        other => Passed::Refused(error(
            &id,
            "refused",
            &format!("a page reads, and acts only by the ask `act`, so it can't ask {other}"),
        )),
    }
}

/// The most letters an address has, as the launcher's daemon holds one
/// (modules/agents/src/address.rs) and the kit reads one (kit/cell.ts).
const ADDRESS_MOST: usize = 12;

/// The act a page's `line` asks and the session it names, or for an act
/// on the house the device, each as the page said it and empty where it
/// said none, where the line asks an act at all: what the server keeps
/// of an act it refuses (`act::kept`).
pub fn act_said(line: &str) -> Option<(String, String)> {
    let said = serde_json::from_str::<Value>(line).ok()?;
    let part = |name| said.get(name).and_then(Value::as_str).unwrap_or("");
    let whom = if part("act") == house::ACT {
        "device"
    } else {
        "address"
    };
    (part("ask") == "act").then(|| (part("act").to_owned(), part(whom).to_owned()))
}

/// The act on the house `said` asks, where the page may ask it of
/// `feed`, or why not: the first of who asks, what the feed takes and
/// the act's own words (house.rs) that doesn't hold.
fn on_the_house(feed: &Feed, barred: Option<&str>, said: &Value) -> Result<House, String> {
    if let Some(why) = barred {
        return Err(why.to_owned());
    }
    if feed.acts.is_empty() {
        return Err("this feed takes no act".to_owned());
    }
    if !feed.acts.iter().any(|act| act == house::ACT) {
        return Err(format!("this feed takes no {}", house::ACT));
    }
    House::from(said)
}

/// The act `said` asks, where the page may ask it of `feed`, or why not:
/// the first of who asks, what the feed takes, whom it is for and what a
/// talk says or an answer gives that doesn't hold. Only the act's name,
/// its address, a talk's words and what an answer answers and gives are
/// read, so nothing else `said` holds is passed on.
fn act(feed: &Feed, barred: Option<&str>, said: &Value) -> Result<Act, String> {
    if let Some(why) = barred {
        return Err(why.to_owned());
    }
    if feed.acts.is_empty() {
        return Err("this feed takes no act".to_owned());
    }
    let named = said.get("act").and_then(Value::as_str);
    let Some(name) = ACTS.into_iter().find(|act| Some(*act) == named) else {
        return Err(format!(
            "an act is one of {}, {}, named as `act`",
            ACTS.join(", "),
            house::ACT
        ));
    };
    if !feed.acts.iter().any(|act| act == name) {
        return Err(format!("this feed takes no {name}"));
    }
    let address = match said.get("address") {
        Some(Value::String(address)) if !address.is_empty() => address,
        None | Some(Value::Null | Value::String(_)) => {
            return Err(format!("{name} names the session it's for, as `address`"));
        }
        Some(_) => return Err(misshaped(name)),
    };
    if address.len() > ADDRESS_MOST || !address.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err(misshaped(name));
    }
    if name == ANSWER {
        let (answers, gives) = answer(said)?;
        return Ok(Act {
            name,
            address: address.to_ascii_uppercase(),
            text: Some(gives),
            answers: Some(answers),
        });
    }
    let text = said.get("text").and_then(Value::as_str);
    let text = match text.filter(|_| name == TALK) {
        Some(text) if text.trim().is_empty() => None,
        Some(text) if text.len() > TALK_MOST => {
            let long = text.len();
            return Err(format!(
                "a talk says {TALK_MOST} bytes at most, and this says {long}"
            ));
        }
        said => said,
    };
    if name == TALK && text.is_none() {
        return Err("a talk has words to say, as `text`".to_owned());
    }
    Ok(Act {
        name,
        address: address.to_ascii_uppercase(),
        text: text.map(str::to_owned),
        answers: None,
    })
}

/// Why an answer names no raising by what it says as `raised`.
const NO_COUNT: &str = "an answer's `raised` is the count its ask was shown by";

/// Why a page's answer in the person's own words is taken from none.
const OWN_WORDS: &str = "an answer from a page picks a choice, as `value`: one in his own \
                         words is taken from no page yet, so answer it in the launcher";

/// What the answer `said` asks answers and the value of the choice it
/// picks, or why it is none: it names its want as `want`, the raising
/// the page was shown as `raised` where it was shown one, and the
/// choice as `value`, each held to what the node keeps of it. His own
/// words, `other`, are taken from no page: they are a line of his, and
/// no steer says yet that one came by a page.
fn answer(said: &Value) -> Result<(Answers, String), String> {
    let words = |field: &str| {
        let said = said.get(field).and_then(Value::as_str);
        said.filter(|it| !it.trim().is_empty())
    };
    if said.get("other").is_some_and(|other| !other.is_null()) {
        return Err(OWN_WORDS.to_owned());
    }
    let Some(want) = words("want") else {
        return Err("an answer names the want it answers, as `want`".to_owned());
    };
    let raised = match said.get("raised") {
        None | Some(Value::Null) => None,
        Some(raised) => {
            let count = raised.as_u64().filter(|it| (1..=RAISED_MOST).contains(it));
            Some(count.ok_or(NO_COUNT)?)
        }
    };
    let Some(picks) = words("value") else {
        return Err("an answer picks a choice the session offered, as `value`".to_owned());
    };
    if [want, picks]
        .iter()
        .any(|it| it.chars().count() > NAMED_MOST)
    {
        return Err(format!(
            "an answer's want and its choice say {NAMED_MOST} characters at most"
        ));
    }
    let want = want.to_owned();
    Ok((Answers { want, raised }, picks.to_owned()))
}

/// Why `name` isn't asked for an address that has no address's shape.
fn misshaped(name: &str) -> String {
    format!(
        "{name} names an address out of shape: one is ASCII letters and digits, \
         {ADDRESS_MOST} at most"
    )
}

/// A record trimmed to what its feed shows of its kind: nothing of a kind
/// it doesn't declare, and only the declared fields, besides the key,
/// where it names some.
pub fn shown(feed: &Feed, record: &Value) -> Option<Value> {
    let key = record.get("key").and_then(Value::as_str)?;
    let kind = feed.kinds.get(kind_of(key))?;
    Some(daemon_serve::asks::trimmed(record, kind.fields.as_deref()))
}

/// The kind a key is of: what comes before its first colon, or the key
/// itself where it has none, as a record kept alone is keyed by its kind.
pub fn kind_of(key: &str) -> &str {
    key.split_once(':').map_or(key, |(kind, _)| kind)
}

/// An error answer, by the interface's codes.
pub fn error(id: &Value, code: &str, message: &str) -> Value {
    daemon_serve::asks::error(id, code, message)
}

fn one_kind<'a>(feed: &'a Feed, said: &Value) -> Result<(String, &'a Kind), String> {
    let kinds = words(said.get("kind")).ok_or("a watch or a list names its kind")?;
    let [kind] = kinds.as_slice() else {
        return Err("a page watches or lists one kind at a time".to_owned());
    };
    feed.kinds
        .get(kind)
        .map(|declared| (kind.clone(), declared))
        .ok_or_else(|| format!("this feed shows no {kind}"))
}

/// The fields a page asked, which must be among those its feed shows, or
/// those its feed shows where it asked none.
fn fields(declared: &Kind, said: &Value) -> Result<Option<Vec<String>>, String> {
    let asked = said
        .get("fields")
        .map(|fields| words(Some(fields)).ok_or("fields are names"))
        .transpose()?;
    match (asked, &declared.fields) {
        (None, shown) => Ok(shown.clone()),
        (Some(asked), None) => Ok(Some(asked)),
        (Some(asked), Some(shown)) => match asked.iter().find(|field| !shown.contains(field)) {
            Some(field) => Err(format!("this feed doesn't show {field}")),
            None => Ok(Some(asked)),
        },
    }
}

/// One word or a list of them.
fn words(said: Option<&Value>) -> Option<Vec<String>> {
    match said? {
        Value::String(one) => Some(vec![one.clone()]),
        Value::Array(many) => many
            .iter()
            .map(|word| word.as_str().map(str::to_owned))
            .collect(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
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
}
