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
//!
//! What speaks as him is no steer of the server's own: a talk and an
//! answer are asked of the launcher's daemon, as the launcher asks them.
//! A talk is his words, and words that came by a page say so: the
//! server says `page` on the ask, and the daemon has the node lay the
//! surface `page` on the steer (`modules/agents/src/by_page.rs`), which
//! only takes away from what a session does on the line. No page says
//! the field: the server writes the ask whole.
//! An answer has the daemon find the want, hold the answer to the
//! raising it names and have the node keep what a choice bids of a post
//! in his name before it steers (modules/agents/src/wants.rs). So a pick
//! from a page goes by the one road that keeps a bidding, or not at
//! all. A page gives only a pick of a choice the session offered: an
//! answer in his own words is given in the launcher.

use std::fmt;
use std::time::Duration;

use serde_json::{Value, json};

/// Every act a feed may take for a page: each a steer the node knows by
/// the same name, but a talk, which is words the launcher's daemon has
/// steered. An answer names the want
/// it answers by the id a cell's own record says it by. None of the
/// steers that move a session or its work (`carry`, `move`, `fill`) is
/// one.
pub const ACTS: [&str; 8] = [
    "pause", "resume", "wake", "park", "stop", "close", TALK, ANSWER,
];

/// The act that says words to a session.
pub const TALK: &str = "talk";

/// The act that answers what a session asks.
pub const ANSWER: &str = "answer";

/// The feed whose daemon a talk and an answer are asked of: the
/// launcher's own.
pub const ANSWERED_BY: &str = "agents";

/// The acts that speak as the person, his words and his answer, which a
/// session may act on in his name: a server that proves no browser takes
/// neither (config.rs's `unspoken`).
pub const SPOKEN: [&str; 2] = [TALK, ANSWER];

/// The most characters of the want an answer names and of the choice's
/// value it gives: what the node keeps of each in a session's record
/// (`NAME_MOST` in mycelium/src/record/want.rs), so nothing a cell
/// offered is refused for its length.
pub const NAMED_MOST: usize = 200;

/// The most a raising counts to, as the node reads one (`RAISED_MOST`
/// beside it).
pub const RAISED_MOST: u64 = (1 << 53) - 1;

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

/// Whom an act is asked of: how long it has, from the ask, to take the
/// connection and answer, and what a page is told where it took none
/// and where it took the ask and said nothing.
#[derive(Debug, PartialEq, Eq)]
pub struct Road {
    pub patience: Duration,
    pub untaken: &'static str,
    pub silent: &'static str,
}

/// The node, asked every act but a talk and an answer.
pub const NODE: Road = Road {
    patience: PATIENCE,
    untaken: "the node's socket didn't take the connection in five seconds",
    silent: "the node gave none in five seconds",
};

/// The launcher's daemon, asked a talk and an answer. It gives the node five seconds
/// itself, so it has longer, and still less than a page waits
/// (kit/act.ts's WAIT).
pub const DAEMON: Road = Road {
    patience: Duration::from_secs(9),
    untaken: "the launcher's daemon didn't take the connection in nine seconds",
    silent: "the launcher's daemon gave none in nine seconds",
};

/// The most characters of the node's own words a page is told.
const WORDS: usize = 200;

/// What the server asks for an act a page asked, an act on a session or
/// one on the house (house.rs), and how it tells the page what came of
/// it, so both go by the one road: one at a time for whom it is for,
/// counted among the asks, held to its road's patience and kept.
pub trait Asking: Send + 'static {
    /// Whom it is asked of.
    fn road(&self) -> &'static Road;
    /// What a kept line names the act by.
    fn named(&self) -> String;
    /// Whom it is for: a session's address, or a device's id.
    fn whom(&self) -> &str;
    /// What is asked for it at `now`, milliseconds since the epoch.
    fn ask(&self, now: u128) -> Value;
    /// What the page is answered under its `id` from what was `said`.
    fn answer(&self, id: &Value, said: Result<Value, Missed>) -> Value;
}

impl Asking for Act {
    fn road(&self) -> &'static Road {
        Act::road(self)
    }

    fn named(&self) -> String {
        self.name.to_owned()
    }

    fn whom(&self) -> &str {
        &self.address
    }

    fn ask(&self, now: u128) -> Value {
        self.steer(now)
    }

    fn answer(&self, id: &Value, said: Result<Value, Missed>) -> Value {
        Act::answer(self, id, said)
    }
}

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
        (Some(acted), _) if acted.get("kept") == Some(&Value::Bool(true)) => {
            "kept until its session is heard".to_owned()
        }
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
/// session it is for, in capitals, a talk's words or the value of the
/// choice an answer picks, and what an answer answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Act {
    pub name: &'static str,
    pub address: String,
    pub text: Option<String>,
    pub answers: Option<Answers>,
}

/// What an answer answers: the want, by the id its session knows it by,
/// and which raising of it, where the page was shown one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answers {
    pub want: String,
    pub raised: Option<u64>,
}

impl Act {
    /// Whom the act is asked of: the launcher's daemon for what speaks
    /// as the person ([`SPOKEN`]), the node for every other.
    pub fn road(&self) -> &'static Road {
        if SPOKEN.contains(&self.name) {
            &DAEMON
        } else {
            &NODE
        }
    }

    /// What is asked for the act at `now`, milliseconds since the epoch.
    /// A park says when it was asked and nothing more, or the node
    /// refuses it. A talk and an answer are the launcher's daemon's own
    /// asks: a talk's words, said to be a page's so that the daemon
    /// steers them marked so or not at all; an answer's want, the
    /// raising the page was shown, and the one thing it gives.
    pub fn steer(&self, now: u128) -> Value {
        let steer = match (self.name, &self.text, &self.answers) {
            (TALK, Some(text), _) => {
                return json!({"ask": TALK, "address": self.address, "text": text,
                    "page": true});
            }
            (ANSWER, Some(picks), Some(answers)) => {
                let mut asked = json!({"ask": ANSWER, "address": self.address,
                    "want": answers.want, "value": picks});
                if let Some(raised) = answers.raised {
                    asked["raised"] = json!(raised);
                }
                return asked;
            }
            (PARK, _, _) => {
                let seconds = i64::try_from(now / 1000).unwrap_or(i64::MAX);
                let at = terminal_kit::time::rfc3339(seconds);
                json!({"act": PARK, "at": at, "from": PERSON})
            }
            (name, _, _) => json!({"act": name, "from": PERSON}),
        };
        json!({"ask": "steer", "address": self.address, "steer": steer})
    }

    /// What the page is answered under its `id` for the act from what
    /// the node `said`, or for a talk and an answer the launcher's
    /// daemon: `acted` with the machine the steer was put on, or an
    /// error saying why not. What the daemon `kept` for a session
    /// nothing hears now, to give it when it is heard again, is `acted`
    /// and says so.
    pub fn answer(&self, id: &Value, said: Result<Value, Missed>) -> Value {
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
        if said.get("kept").is_some_and(Value::is_string) {
            let (act, address) = (self.name, &self.address);
            return json!({"id": id, "acted": {"act": act, "address": address, "kept": true}});
        }
        let Some(steered) = said.get("steered") else {
            return error(
                "unanswered",
                &Missed::sent("the node's answer said neither that it steered nor why not")
                    .to_string(),
            );
        };
        json!({"id": id, "acted": {
            "act": self.name,
            "address": self.address,
            "machine": steered.get("machine").and_then(Value::as_str),
        }})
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
    pub fn code(&self) -> &'static str {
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
            answers: None,
        }
    }

    /// An answer to SKIFF7's question that picks the choice whose value
    /// is `picks`, for the raising `raised`.
    fn answering(picks: &str, raised: Option<u64>) -> Act {
        let want = "question@2026-12-14T07:02:03.456Z".to_owned();
        Act {
            name: ANSWER,
            address: "SKIFF7".to_owned(),
            text: Some(picks.to_owned()),
            answers: Some(Answers { want, raised }),
        }
    }

    #[test]
    fn each_plain_act_is_the_steer_the_node_takes_from_the_person() {
        for name in ["pause", "resume", "wake", "stop", "close"] {
            let written =
                r#"{"address":"SKIFF7","ask":"steer","steer":{"act":"NAME","from":"joel"}}"#;
            assert_eq!(
                act(name, None).steer(NOW).to_string(),
                written.replace("NAME", name),
                "{name} is written otherwise than the node takes it"
            );
            assert_eq!(
                act(name, Some("and carry on")).steer(NOW).to_string(),
                written.replace("NAME", name),
                "{name} said a page's words, which only a talk says"
            );
            assert_eq!(act(name, None).road(), &NODE, "{name} is the node's");
        }
    }

    #[test]
    fn a_park_says_when_it_was_asked_and_nothing_more() {
        let asked = act("park", Some("sleep")).steer(NOW);
        assert_eq!(
            asked.to_string(),
            concat!(
                r#"{"address":"SKIFF7","ask":"steer","steer":"#,
                r#"{"act":"park","at":"2026-12-14T07:02:03Z","from":"joel"}}"#
            ),
            "a park is written otherwise than the node takes it"
        );
    }

    #[test]
    fn a_talk_is_the_launchers_daemons_own_ask_for_its_words() {
        let asked = act("talk", Some("what now?")).steer(NOW);
        assert_eq!(
            asked.to_string(),
            r#"{"address":"SKIFF7","ask":"talk","page":true,"text":"what now?"}"#,
            "a talk is asked otherwise than the launcher's daemon takes it"
        );
        assert_eq!(
            act("talk", Some("what now?")).road(),
            &DAEMON,
            "a talk went by the node, which lays no surface on a steer the server writes"
        );
    }

    #[test]
    fn an_answer_is_the_launchers_daemons_own_ask_for_a_pick() {
        let asked = answering("yes", Some(3)).steer(NOW);
        assert_eq!(
            asked.to_string(),
            concat!(
                r#"{"address":"SKIFF7","ask":"answer","raised":3,"value":"yes","#,
                r#""want":"question@2026-12-14T07:02:03.456Z"}"#
            ),
            "a pick is asked otherwise than the launcher's daemon takes it"
        );
        let asked = answering("not yet", None).steer(NOW);
        assert_eq!(
            asked.to_string(),
            concat!(
                r#"{"address":"SKIFF7","ask":"answer","value":"not yet","#,
                r#""want":"question@2026-12-14T07:02:03.456Z"}"#
            ),
            "a pick shown no raising names one"
        );
        assert_eq!(answering("yes", None).road(), &DAEMON);
    }

    #[test]
    fn an_answer_kept_for_a_session_unheard_is_told_as_kept() {
        let kept = json!({"id": 2, "kept": "SKIFF7"});
        let told = answering("yes", None).answer(&json!(4), Ok(kept));
        assert_eq!(
            told,
            json!({"id": 4, "acted": {"act": "answer", "address": "SKIFF7", "kept": true}})
        );
        assert_eq!(
            super::kept("http://live.localhost:8484", "answer", "SKIFF7", &told),
            "act: answer for SKIFF7, asked by a page at http://live.localhost:8484: \
             kept until its session is heard"
        );
    }

    #[test]
    fn a_talk_the_daemon_steered_as_a_pages_is_told_as_acted() {
        let talk = act("talk", Some("hello"));
        let laid = json!({"id": 2, "steered": {"machine": "skiff", "surface": "page"}});
        assert_eq!(
            talk.answer(&json!("t"), Ok(laid)),
            json!({"id": "t", "acted": {"act": "talk", "address": "SKIFF7", "machine": "skiff"}}),
            "a talk steered as a page's isn't told as one steered"
        );
    }

    #[test]
    fn what_the_node_steered_is_told_as_acted() {
        let steered = json!({"id": 2, "steered": {"machine": "skiff"}});
        assert_eq!(
            act("pause", None).answer(&json!(7), Ok(steered)),
            json!({"id": 7, "acted": {"act": "pause", "address": "SKIFF7", "machine": "skiff"}})
        );
    }

    #[test]
    fn what_the_node_refused_is_told_with_its_why() {
        let refused = json!({"id": 2, "error": {
            "code": "refused", "message": "no session goes by SKIFF7 now"
        }});
        assert_eq!(
            act("stop", None).answer(&json!(8), Ok(refused)),
            json!({"id": 8, "error": {
                "code": "node-refused", "message": "no session goes by SKIFF7 now"
            }})
        );
        let coded = json!({"id": 2, "error": {"code": "unknown-ask"}});
        let told = act("stop", None).answer(&json!(8), Ok(coded));
        assert_eq!(
            told["error"]["message"], "unknown-ask",
            "a refusal with no words is told by its code"
        );
        let long = json!({"id": 2, "error": {"message": "x".repeat(900)}});
        let told = act("stop", None).answer(&json!(8), Ok(long));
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
        let told = |missed| act("close", None).answer(&json!(9), Err(missed));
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
        let odd = act("close", None).answer(&json!(9), Ok(json!({"id": 2, "ok": true})));
        assert_eq!(
            odd["error"]["code"], "unanswered",
            "an answer out of shape is one sent that may have gone: {odd}"
        );
    }
}
