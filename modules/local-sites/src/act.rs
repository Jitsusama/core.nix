//! An act: the one thing a page may ask done. A page names an act from
//! the closed list here, the session it is for by its address, and words
//! where the act is a talk; the gate decides whether it may (gate.rs), and
//! the steer the node is asked is written here whole, as the launcher's
//! daemon writes its own (modules/agents/src/acts.rs), so nothing a page
//! says beyond those three reaches the node: no `from`, no `by`, no steer
//! of its own making. The node takes the server for the person's own
//! login, so each steer says it is from him, and what a page is answered
//! tells an act never sent from one sent and unanswered, which may have
//! gone.

use std::fmt;
use std::time::Duration;

use serde_json::{Value, json};

/// Every act a feed may take for a page: each a steer the node knows by
/// the same name, but a talk, which is words. Not `answer`, which names
/// what it answers by a field no record a page reads holds yet, and none
/// of the steers that move a session or its work (`carry`, `move`,
/// `fill`).
pub const ACTS: [&str; 7] = ["pause", "resume", "wake", "park", "stop", "close", TALK];

/// The act that says words to a session.
pub const TALK: &str = "talk";

/// The act that carries only when it was asked and by whom.
const PARK: &str = "park";

/// Who every steer written here is from, in the word the launcher's
/// daemon says, which the node reads as the person.
const PERSON: &str = "joel";

/// The most bytes a talk's words may be. The node holds a steer's words
/// to no length (`Steer::new` in mycelium/src/steer.rs counts none, and a
/// line of its daemon interface is read to its end), so the bound is the
/// server's own: the most the node gives a value it does bound, a
/// secret's (`VALUE_MOST` in mycelium/src/wire.rs), which is far past
/// what a person types into a page.
pub const TALK_MOST: usize = 64 * 1024;

/// How long the node has, from the ask, to take the connection and answer
/// an act, as the launcher's daemon gives it: the page waits on the
/// answer to say what happened, and the node answers one in milliseconds.
pub const PATIENCE: Duration = Duration::from_secs(5);

/// The most characters of the node's own words a page is told.
const WORDS: usize = 200;

/// The most characters of an act's name or of its address a kept line
/// holds as a page said them.
const SAID_MOST: usize = 64;

/// What a kept line says where a page named no act or no address.
const UNSAID: &str = "unsaid";

/// The line the server keeps for an act a page asked, taken or not, so
/// that what was done to a session from a page can be read afterwards:
/// the `act` and the `address` as the page said them, the `origin` its
/// handshake said, and what came of it, read from the `answer` the page
/// is given. A talk's words are never in it. Whatever a page said stands
/// on the one line, cut to [`SAID_MOST`] characters a part, so no page
/// writes a line of its own making.
pub fn kept(origin: &str, act: &str, address: &str, answer: &Value) -> String {
    let came = match (answer.get("acted"), answer.get("error")) {
        (Some(acted), _) => acted.get("machine").and_then(Value::as_str).map_or_else(
            || "done".to_owned(),
            |machine| format!("done on {}", lined(machine, SAID_MOST)),
        ),
        (None, Some(error)) => {
            let part = |name| error.get(name).and_then(Value::as_str).unwrap_or(UNSAID);
            format!(
                "{}: {}",
                lined(part("code"), SAID_MOST),
                lined(part("message"), 2 * WORDS)
            )
        }
        (None, None) => "answered neither that it was done nor why not".to_owned(),
    };
    format!(
        "act: {} for {}, asked by a page at {}: {came}",
        lined(act, SAID_MOST),
        lined(address, SAID_MOST),
        lined(origin, SAID_MOST)
    )
}

/// `words` as they stand on one line: `most` characters of them, each
/// that would end or bend a line a space, and [`UNSAID`] where there are
/// none.
fn lined(words: &str, most: usize) -> String {
    let lined: String = words
        .chars()
        .take(most)
        .map(|each| if each.is_control() { ' ' } else { each })
        .collect();
    if lined.trim().is_empty() {
        UNSAID.to_owned()
    } else {
        lined
    }
}

/// An act the gate passed: its name, one of [`ACTS`], the address of the
/// session it is for, in capitals, and a talk's words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Act {
    pub name: &'static str,
    pub address: String,
    pub text: Option<String>,
}

impl Act {
    /// What the node is asked for the act at `now`, milliseconds since the
    /// epoch, and the id of the talk it opens, where it is one. A park
    /// says when it was asked and nothing more, or the node refuses it;
    /// a talk goes under an id of its own, by which what became of its
    /// words is found.
    pub fn steer(&self, now: u128) -> (Value, Option<String>) {
        let (steer, talk) = match (self.name, &self.text) {
            (TALK, Some(text)) => {
                let id = format!("talk-{now}");
                (json!({"text": text, "id": id, "from": PERSON}), Some(id))
            }
            (PARK, _) => {
                let seconds = i64::try_from(now / 1000).unwrap_or(i64::MAX);
                let at = terminal_kit::time::rfc3339(seconds);
                (json!({"act": PARK, "at": at, "from": PERSON}), None)
            }
            (name, _) => (json!({"act": name, "from": PERSON}), None),
        };
        let asked = json!({"ask": "steer", "address": self.address, "steer": steer});
        (asked, talk)
    }

    /// What the page is answered under its `id` for the act, whose talk
    /// went under `talk`, from what the node `said`: `acted` with the
    /// machine the steer was put on, or an error saying why not.
    pub fn answer(&self, id: &Value, talk: Option<&str>, said: Result<Value, Missed>) -> Value {
        let error = |code, why: &str| daemon_serve::asks::error(id, code, why);
        let said = match said {
            Ok(said) => said,
            Err(missed) => return error(missed.code(), &missed.to_string()),
        };
        if let Some(refused) = said.get("error") {
            let named = |part| refused.get(part).and_then(Value::as_str);
            let why = named("message").or_else(|| named("code"));
            let why: String = why
                .unwrap_or("it gave no reason")
                .chars()
                .take(WORDS)
                .collect();
            return error("node-refused", &why);
        }
        let Some(steered) = said.get("steered") else {
            return error(
                "unanswered",
                &Missed::sent("the node's answer said neither that it steered nor why not")
                    .to_string(),
            );
        };
        let mut acted = json!({
            "act": self.name,
            "address": self.address,
            "machine": steered.get("machine").and_then(Value::as_str),
        });
        if let Some(talk) = talk {
            acted["talk"] = json!(talk);
        }
        json!({"id": id, "acted": acted})
    }
}

/// Why the node gave an act no answer, and whether the steer had been
/// sent it by then, so it may have been put.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missed {
    sent: bool,
    why: String,
}

impl Missed {
    /// The steer never left: nothing was written to the node.
    pub fn unsent(why: impl fmt::Display) -> Self {
        Self {
            sent: false,
            why: why.to_string(),
        }
    }

    /// The steer was written to the node, which then gave no answer.
    pub fn sent(why: impl fmt::Display) -> Self {
        Self {
            sent: true,
            why: why.to_string(),
        }
    }

    /// The code a page is told it by, as the launcher's daemon names the
    /// two (modules/agents/src/acts.rs).
    fn code(&self) -> &'static str {
        if self.sent { "unanswered" } else { "unsteered" }
    }
}

impl fmt::Display for Missed {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        let how = if self.sent {
            "sent, no answer, so it may have gone"
        } else {
            "never sent"
        };
        write!(to, "{how}: {}", self.why)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An instant, in milliseconds since the epoch, part way through the
    /// second the park's case writes out.
    const NOW: u128 = 1_797_231_723_456;

    fn act(name: &'static str, text: Option<&str>) -> Act {
        Act {
            name,
            address: "SKIFF7".to_owned(),
            text: text.map(str::to_owned),
        }
    }

    #[test]
    fn each_plain_act_is_the_steer_the_node_takes_from_the_person() {
        for name in ["pause", "resume", "wake", "stop", "close"] {
            let written =
                r#"{"address":"SKIFF7","ask":"steer","steer":{"act":"NAME","from":"joel"}}"#;
            assert_eq!(
                act(name, None).steer(NOW).0.to_string(),
                written.replace("NAME", name),
                "{name} is written otherwise than the node takes it"
            );
            assert_eq!(
                act(name, Some("and carry on")).steer(NOW).0.to_string(),
                written.replace("NAME", name),
                "{name} said a page's words, which only a talk says"
            );
            assert_eq!(act(name, None).steer(NOW).1, None, "{name} opens no talk");
        }
    }

    #[test]
    fn a_park_says_when_it_was_asked_and_nothing_more() {
        let (asked, talk) = act("park", Some("sleep")).steer(NOW);
        assert_eq!(
            asked.to_string(),
            concat!(
                r#"{"address":"SKIFF7","ask":"steer","steer":"#,
                r#"{"act":"park","at":"2026-12-14T07:02:03Z","from":"joel"}}"#
            ),
            "a park is written otherwise than the node takes it"
        );
        assert_eq!(talk, None, "a park opens no talk");
    }

    #[test]
    fn a_talk_says_its_words_under_an_id_the_server_mints() {
        let (asked, talk) = act("talk", Some("what now?")).steer(NOW);
        assert_eq!(
            asked.to_string(),
            concat!(
                r#"{"address":"SKIFF7","ask":"steer","steer":"#,
                r#"{"from":"joel","id":"talk-1797231723456","text":"what now?"}}"#
            ),
            "a talk is written otherwise than the node takes it"
        );
        assert_eq!(talk.as_deref(), Some("talk-1797231723456"));
    }

    /// Whether `id` can name a talk's file, as the node holds one
    /// (`is_talk` in mycelium/src/steer.rs).
    fn names_a_talk(id: &str) -> bool {
        let fits = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-';
        let mut bytes = id.bytes();
        id.len() <= 64
            && bytes.next().is_some_and(fits)
            && bytes.all(|byte| fits(byte) || byte == b'.')
    }

    #[test]
    fn a_talks_id_is_one_the_node_takes_at_any_time() {
        for now in [0, NOW, u128::MAX] {
            let (_, talk) = act("talk", Some("hello")).steer(now);
            let talk = talk.unwrap_or_default();
            assert!(names_a_talk(&talk), "{talk:?} can't name a talk");
        }
    }

    #[test]
    fn what_the_node_steered_is_told_as_acted() {
        let steered = json!({"id": 2, "steered": {"machine": "skiff"}});
        assert_eq!(
            act("pause", None).answer(&json!(7), None, Ok(steered.clone())),
            json!({"id": 7, "acted": {"act": "pause", "address": "SKIFF7", "machine": "skiff"}})
        );
        assert_eq!(
            act("talk", Some("hello")).answer(&json!("t"), Some("talk-9"), Ok(steered)),
            json!({"id": "t", "acted": {
                "act": "talk", "address": "SKIFF7", "machine": "skiff", "talk": "talk-9"
            }}),
            "a talk is told the id its words went under"
        );
    }

    #[test]
    fn what_the_node_refused_is_told_with_its_why() {
        let refused = json!({"id": 2, "error": {
            "code": "refused", "message": "no session goes by SKIFF7 now"
        }});
        assert_eq!(
            act("stop", None).answer(&json!(8), None, Ok(refused)),
            json!({"id": 8, "error": {
                "code": "node-refused", "message": "no session goes by SKIFF7 now"
            }})
        );
        let coded = json!({"id": 2, "error": {"code": "unknown-ask"}});
        let told = act("stop", None).answer(&json!(8), None, Ok(coded));
        assert_eq!(
            told["error"]["message"], "unknown-ask",
            "a refusal with no words is told by its code"
        );
        let long = json!({"id": 2, "error": {"message": "x".repeat(900)}});
        let told = act("stop", None).answer(&json!(8), None, Ok(long));
        assert_eq!(
            told["error"]["message"].as_str().map(str::len),
            Some(200),
            "the node's words are told to a most"
        );
    }

    #[test]
    fn the_line_kept_for_an_act_says_who_asked_what_and_what_came_of_it() {
        let origin = "http://live.localhost:8484";
        let done = json!({"id": 1, "acted": {"act": "pause", "address": "SKIFF7",
            "machine": "kestrel"}});
        assert_eq!(
            kept(origin, "pause", "SKIFF7", &done),
            "act: pause for SKIFF7, asked by a page at http://live.localhost:8484: \
             done on kestrel"
        );
        let refused = json!({"id": 2, "error": {"code": "refused",
            "message": "this feed takes no stop"}});
        assert_eq!(
            kept(origin, "stop", "SKIFF7", &refused),
            "act: stop for SKIFF7, asked by a page at http://live.localhost:8484: \
             refused: this feed takes no stop"
        );
    }

    #[test]
    fn what_a_page_said_stands_on_the_one_kept_line_and_no_further() {
        let refused = json!({"error": {"code": "refused", "message": "no\nact: forged"}});
        let line = kept(
            "http://localhost:1",
            "stop\nact: close",
            &"A".repeat(90),
            &refused,
        );
        assert_eq!(
            line.lines().count(),
            1,
            "a page wrote a line of its own: {line}"
        );
        assert_eq!(
            line,
            format!(
                "act: stop act: close for {}, asked by a page at http://localhost:1: \
                 refused: no act: forged",
                "A".repeat(64)
            )
        );
        assert_eq!(
            kept("http://localhost:1", "", " ", &json!({})),
            "act: unsaid for unsaid, asked by a page at http://localhost:1: \
             answered neither that it was done nor why not"
        );
    }

    #[test]
    fn an_act_never_sent_is_told_apart_from_one_sent_and_unanswered() {
        let told = |missed| act("close", None).answer(&json!(9), None, Err(missed));
        assert_eq!(
            told(Missed::unsent("No such file or directory")),
            json!({"id": 9, "error": {
                "code": "unsteered", "message": "never sent: No such file or directory"
            }})
        );
        assert_eq!(
            told(Missed::sent("it hung up before answering")),
            json!({"id": 9, "error": {
                "code": "unanswered",
                "message": "sent, no answer, so it may have gone: it hung up before answering"
            }})
        );
        let odd = act("close", None).answer(&json!(9), None, Ok(json!({"id": 2, "ok": true})));
        assert_eq!(
            odd["error"]["code"], "unanswered",
            "an answer out of shape is one sent that may have gone: {odd}"
        );
    }
}
