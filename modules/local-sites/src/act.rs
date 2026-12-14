//! An act a page may ask done, and the steer the node is asked for it.

use std::fmt;
use std::time::Duration;

use serde_json::{Value, json};

/// Every act a feed may take for a page.
pub const ACTS: [&str; 7] = ["pause", "resume", "wake", "park", "stop", "close", TALK];

/// The act that says words to a session.
pub const TALK: &str = "talk";

/// The most bytes a talk's words may be.
pub const TALK_MOST: usize = 64 * 1024;

/// How long the node has to take the connection and answer an act.
pub const PATIENCE: Duration = Duration::from_secs(5);

/// An act the gate passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Act {
    pub name: &'static str,
    pub address: String,
    pub text: Option<String>,
}

impl Act {
    /// What the node is asked for the act at `now`, and its talk's id.
    pub fn steer(&self, _now: u128) -> (Value, Option<String>) {
        (Value::Null, None)
    }

    /// What the page is answered under its `id` for the act.
    pub fn answer(&self, _id: &Value, _talk: Option<&str>, _said: Result<Value, Missed>) -> Value {
        Value::Null
    }
}

/// Why the node gave an act no answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missed;

impl Missed {
    /// The steer never left.
    pub fn unsent(_why: impl fmt::Display) -> Self {
        Self
    }

    /// The steer was written to the node, which then gave no answer.
    pub fn sent(_why: impl fmt::Display) -> Self {
        Self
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
