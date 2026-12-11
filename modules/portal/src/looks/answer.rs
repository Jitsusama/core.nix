//! Telling a session he saw the look it wants seen. A look that
//! asks nothing back offers one answer, that it was seen, and his
//! launcher sends it as it opens one (quickshell's launcher/Now.qml,
//! `openLook`), which lowers the want: the session stops needing
//! him and the look leaves his list. The portal sends the same once
//! the page it handed the desktop's opener has opened, so a look
//! opened from either is done with in both.
//!
//! It's sent on a thread of its own, so a key never waits on the
//! node, and how it went is said back. A look that offers him a
//! choice is answered by nothing here, nor is one a presence alone
//! says: no want stands behind that one.

use std::sync::mpsc::{self, Sender};
use std::thread;

use serde_json::Value;

use crate::cells;
use crate::node::{self, Node};
use crate::opener::Opened;

/// The most a raising counts to: the harness counts in JavaScript,
/// whose whole numbers are exact only this far.
const RAISED_MOST: u64 = (1 << 53) - 1;

/// What tells a session he has seen the look it wants seen: the
/// answer his launcher sends as it opens one that asks nothing
/// back (modules/agents/src/wants.rs, `answer_of`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The address of the session's cell.
    pub address: String,
    /// The want it answers, as the harness names one: its kind, an
    /// `@` and since when, to the thousandth of a second.
    pub want: String,
    /// Which raising of that want, where the session counts them.
    pub raised: Option<u64>,
}

/// What answers a want that he saw its look, where having seen it
/// is the one thing it offers and `address` is its session's cell.
/// The want is named as the harness names it, so one whose kind
/// isn't a plain word or whose instant can't be read is answered
/// by nothing here.
pub(super) fn seen(wants: &Value, address: &str) -> Option<Answer> {
    let choices = wants["ask"]["choices"].as_array()?;
    let [only] = choices.as_slice() else {
        return None;
    };
    let kind = wants["kind"].as_str()?;
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let worded = !kind.is_empty() && kind.len() <= 64 && kind.chars().all(plain);
    let since = cells::instant(wants["since"].as_str()?)?;
    let (second, parts) = since.split_once('.')?;
    let raised = wants["ask"]["raised"].as_u64();
    (only["value"] == "seen" && worded).then(|| Answer {
        address: address.to_owned(),
        want: format!("{kind}@{second}.{}Z", &parts[..3]),
        raised: raised.filter(|count| (1..=RAISED_MOST).contains(count)),
    })
}

/// One answer to send, and what the cell it goes to is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tell {
    pub answer: Answer,
    pub by: String,
}

/// How telling a cell he saw its look went: why not, where it
/// didn't.
#[derive(Debug, PartialEq, Eq)]
pub struct Lowered {
    pub by: String,
    pub went: Result<(), String>,
}

/// What comes back of a look he opened: how opening its page went,
/// and after it how telling its session he saw it did.
#[derive(Debug, PartialEq, Eq)]
pub enum Pointed {
    Page(Opened),
    Seen(Lowered),
}

/// Starts the thread that tells each session sent it that he saw
/// its look, in the order sent, and says how each went.
pub fn telling(node: Node, heard: impl Fn(Lowered) + Send + 'static) -> Sender<Tell> {
    let (said, all) = mpsc::channel::<Tell>();
    thread::spawn(move || {
        for Tell { answer, by } in all {
            let went = node::saw(&node, &answer, cells::now());
            heard(Lowered { by, went });
        }
    });
    said
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    use serde_json::json;

    use super::*;
    use crate::looks::among;

    /// A session that wants a page seen, as the node lists one.
    fn wanting(id: &str, (kind, since): (&str, &str), choices: &Value, raised: u64) -> Value {
        let look = json!({"title": "The tracker", "target": "https://tern.example/plan"});
        json!({"key": format!("session:{id}"), "kind": "session", "wants": {"kind": kind,
            "since": since, "ask": {"look": look, "choices": choices, "raised": raised}}})
    }

    /// What answers the one look of a session, with the one cell
    /// this node holds for a session called by its name.
    fn answer(session: Value) -> Option<Answer> {
        let looks = among(&[session], 1_796_731_200, |id| {
            (id == "s1").then(|| ("MIRROR".to_owned(), "The Mirror Builds".to_owned()))
        });
        looks[0].answer.clone()
    }

    #[test]
    fn a_look_that_asks_only_to_be_seen_carries_the_answer_that_he_saw_it() {
        let seen = json!([{"value": "seen", "label": "Seen"}]);
        // Named as the harness names a want: its kind and since
        // when to the thousandth, however the instant was written.
        let whole = wanting("s1", ("look", "2026-12-08T11:00:00Z"), &seen, 3);
        let told = Answer {
            address: "MIRROR".to_owned(),
            want: "look@2026-12-08T11:00:00.000Z".to_owned(),
            raised: Some(3),
        };
        assert_eq!(answer(whole), Some(told.clone()));
        let parts = wanting("s1", ("look", "2026-12-08T11:00:00.7654Z"), &seen, 0);
        let later = Answer {
            want: "look@2026-12-08T11:00:00.765Z".to_owned(),
            raised: None,
            ..told
        };
        assert_eq!(answer(parts), Some(later), "a raising that's no count");
        // One that offers more, or nothing, or isn't a cell's here,
        // or names its kind or its instant unplainly, waits for him.
        let since = "2026-12-08T11:00:00Z";
        let (long, longer) = ("k".repeat(64), "k".repeat(65));
        let longest = wanting("s1", (&long, since), &seen, 1);
        let named = answer(longest).map(|answer| answer.want);
        assert_eq!(named, Some(format!("{long}@2026-12-08T11:00:00.000Z")));
        let more = json!([{"value": "seen"}, {"value": "keep"}]);
        let other = json!([{"value": "keep"}]);
        for (id, kind, since, choices) in [
            ("s1", "look", since, &more),
            ("s1", "look", since, &other),
            ("s1", "look", since, &json!([])),
            ("s1", "look", since, &Value::Null),
            ("s2", "look", since, &seen),
            ("s1", "", since, &seen),
            ("s1", "lo ok", since, &seen),
            ("s1", &longer, since, &seen),
            ("s1", "look", "2026-12-08T11:00:00+01:00", &seen),
        ] {
            let waits = wanting(id, (kind, since), choices, 1);
            assert_eq!(answer(waits), None, "{id} {kind:?} {since} {choices}");
        }
    }

    #[test]
    fn each_answer_sent_is_told_in_turn_and_how_it_went_said_back() {
        // No node is there to tell: each is said as it went, by the
        // name of the cell it was for, and never taken as told.
        let nowhere = Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        };
        let (back, came) = channel();
        let tells = telling(nowhere, move |lowered| {
            let _ = back.send(lowered);
        });
        for by in ["The Mirror Builds", "The Gate"] {
            let answer = Answer {
                address: "MIRROR".to_owned(),
                want: "look@2026-12-08T11:00:00.000Z".to_owned(),
                raised: None,
            };
            let by = by.to_owned();
            tells.send(Tell { answer, by }).expect("the thread stands");
        }
        for by in ["The Mirror Builds", "The Gate"] {
            let lowered = came.recv_timeout(Duration::from_secs(10));
            let went = Err("the node didn't answer".to_owned());
            let by = by.to_owned();
            assert_eq!(lowered, Ok(Lowered { by, went }));
        }
    }
}
