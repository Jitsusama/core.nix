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
#[path = "gate_tests.rs"]
mod tests;
