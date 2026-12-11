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
//! choice or wants his words is answered by nothing here. One a
//! presence alone says has no want behind it, and is answered by
//! its own id, which its session's harness takes for a look that
//! asks nothing but to be seen (agentic-harness.pi, `seenSteered`).

use std::sync::mpsc::{self, Sender};
use std::thread;

use serde_json::Value;

use crate::cells;
use crate::node::{self, Node};
use crate::opener::Opened;

/// The most a raising counts to: the harness counts in JavaScript,
/// whose whole numbers are exact only this far.
const RAISED_MOST: u64 = (1 << 53) - 1;

/// The most letters a look's id is taken to have.
const ID_MOST: usize = 128;

/// What an answer names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Names {
    /// A want, as the harness names one: its kind, an `@` and since
    /// when, to the thousandth of a second.
    Want(String),
    /// A look no want stands behind, by the id its session's
    /// presence gives it.
    Look(String),
}

/// What tells a session he has seen the look it wants seen: the
/// answer his launcher sends as it opens one that asks nothing
/// back (modules/agents/src/wants.rs, `answer_of`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The address of the session's cell.
    pub address: String,
    /// The want or the look it answers.
    pub names: Names,
    /// Which raising of that, where the session counts them.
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
        names: Names::Want(format!("{kind}@{second}.{}Z", &parts[..3])),
        raised: raised.filter(|count| (1..=RAISED_MOST).contains(count)),
    })
}

/// What answers a look a presence alone says, as it is `given`
/// there, that he saw it; whose cell it goes to is put in by who
/// knows it. The harness takes that word only for a look that
/// offers no choice and wants no words of his, while it waits or
/// was opened, and only naming the raising the look says where it
/// says one: any other is answered by nothing here, and so is one
/// whose raising is no count or whose id isn't a plain line, a
/// letter that draws nothing or orders those beside it in it.
pub(super) fn stood(given: &Value) -> Option<Answer> {
    let picks = match &given["choices"] {
        Value::Null => false,
        Value::Array(choices) => !choices.is_empty(),
        _ => true,
    };
    let words = !matches!(given["words"], Value::Null | Value::Bool(false));
    let stands = matches!(given["state"].as_str(), Some("waiting" | "opened"));
    let id = given["id"].as_str()?;
    let plain = id.trim() == id && !id.chars().any(crate::journal::unseen);
    let raised = match &given["raised"] {
        Value::Null => None,
        said => Some(said.as_u64().filter(|count| *count <= RAISED_MOST)?),
    };
    // One with no id is no look at all (looks.rs).
    let sized = id.len() <= ID_MOST;
    (!picks && !words && stands && plain && sized).then(|| Answer {
        address: String::new(),
        names: Names::Look(id.to_owned()),
        raised,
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
            names: Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
            raised: Some(3),
        };
        assert_eq!(answer(whole), Some(told.clone()));
        let parts = wanting("s1", ("look", "2026-12-08T11:00:00.7654Z"), &seen, 0);
        let later = Answer {
            names: Names::Want("look@2026-12-08T11:00:00.765Z".to_owned()),
            raised: None,
            ..told
        };
        assert_eq!(answer(parts), Some(later), "a raising that's no count");
        // One that offers more, or nothing, or isn't a cell's here,
        // or names its kind or its instant unplainly, waits for him.
        let since = "2026-12-08T11:00:00Z";
        let (long, longer) = ("k".repeat(64), "k".repeat(65));
        let longest = wanting("s1", (&long, since), &seen, 1);
        let named = answer(longest).map(|answer| answer.names);
        let whole = Names::Want(format!("{long}@2026-12-08T11:00:00.000Z"));
        assert_eq!(named, Some(whole));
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
    fn a_look_only_a_presence_says_is_answered_by_its_id_where_it_asks_only_to_be_seen() {
        let saying = |id: &str, more: Value| {
            let mut look = json!({"id": "L7", "title": "The plan", "kind": "page",
                "target": "https://tern.example/plan", "state": "waiting", "asks": true});
            for (field, said) in more.as_object().expect("fields") {
                look[field] = said.clone();
            }
            json!({"key": format!("session:{id}"), "kind": "session",
                "presence": {"looks": [look]}})
        };
        // Named by its id and the raising it says, whatever it
        // says of asking: what it asks beyond being seen is words.
        let told = Answer {
            address: "MIRROR".to_owned(),
            names: Names::Look("L7".to_owned()),
            raised: Some(3),
        };
        assert_eq!(
            answer(saying("s1", json!({"raised": 3}))),
            Some(told.clone())
        );
        let opened = json!({"state": "opened", "raised": 0, "choices": [], "words": false});
        let counted = Answer {
            raised: Some(0),
            ..told.clone()
        };
        assert_eq!(answer(saying("s1", opened)), Some(counted));
        let uncounted = Answer {
            raised: None,
            ..told
        };
        assert_eq!(answer(saying("s1", json!({}))), Some(uncounted));
        // The longest id and the most raisings there are still go.
        let most = json!({"id": "k".repeat(ID_MOST), "raised": RAISED_MOST});
        let bound = answer(saying("s1", most)).expect("answered at its bounds");
        assert_eq!(
            (bound.names, bound.raised),
            (Names::Look("k".repeat(ID_MOST)), Some(RAISED_MOST)),
            "a look at its bounds is answered as it says"
        );
        // One that offers a choice, wants his words, has left his
        // list, counts its raisings unplainly, isn't named on one
        // plain line or isn't a cell's here waits for him.
        for (id, more) in [
            ("s1", json!({"choices": [{"value": "keep"}]})),
            ("s1", json!({"choices": "keep"})),
            ("s1", json!({"words": true})),
            ("s1", json!({"words": "yes"})),
            ("s1", json!({"state": "answered"})),
            ("s1", json!({"state": null})),
            ("s1", json!({"raised": -1})),
            ("s1", json!({"raised": 1.5})),
            ("s1", json!({"raised": "3"})),
            ("s1", json!({"raised": RAISED_MOST + 1})),
            ("s1", json!({"id": " L7"})),
            ("s1", json!({"id": "L\n7"})),
            ("s1", json!({"id": "L\u{202e}7"})),
            ("s1", json!({"id": "k".repeat(ID_MOST + 1)})),
            ("s2", json!({})),
        ] {
            assert_eq!(answer(saying(id, more.clone())), None, "{id} {more}");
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
                names: Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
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
