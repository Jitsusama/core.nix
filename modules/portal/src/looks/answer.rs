//! Telling a session he saw the look it wants seen. A look that
//! asks nothing back offers one answer, that it was seen, and his
//! launcher sends it as it opens one (quickshell's launcher/Now.qml,
//! `openLook`), which lowers the want: the session stops needing
//! him and the look leaves his list. The portal sends the same once
//! the page it handed the desktop's opener has opened, so a look
//! opened from either is done with in both.
//!
//! It's sent on a thread of its own, so a key never waits on the
//! node, and how it went is said back. One a presence alone says
//! has no want behind it, and is answered by its own id, which its
//! session's harness takes for a look that asks nothing but to be
//! seen (agentic-harness.pi, `seenSteered`).
//!
//! A look that offers him choices is answered the same way with
//! the one he picks (`picked`), by a key of his in the list of that
//! one look and by nothing else. Its session's harness takes a
//! pick only for the want or the look it names, at the raising it
//! names, and only where the value is one the look offers (read at
//! agentic-harness.pi 659a251e: lib/internal/session/wants.ts,
//! `answer`, and extensions/mesh-workflow/steer.ts,
//! `answerLookSteered`). It skips the raising where none is named,
//! so the raising goes wherever the look says one. Words of his
//! own answer a question that takes them the same way (`worded`),
//! under the steer's `other`, where the harness takes them only of
//! an ask that allows them.
//!
//! An answer to an approval that asks alone goes another road, by
//! the agents daemon where one is there, which vouches the window
//! to the node (keyed.rs).

use std::sync::mpsc::{self, Sender};
use std::thread;

use serde_json::Value;

use super::{Look, todos};
use crate::cells;
use crate::looks::whole::told::Steered;
use crate::node;
use crate::opener::Opened;
use crate::reach::Reach;

mod keyed;

/// The most a raising counts to: the harness counts in JavaScript,
/// whose whole numbers are exact only this far.
pub(super) const RAISED_MOST: u64 = (1 << 53) - 1;

/// The most letters a look's id is taken to have.
const ID_MOST: usize = 128;

/// The most bytes of a choice's value that are sent. A value goes
/// letter for letter, as its session said it, so one past this is
/// never sent cut: it isn't sent.
const VALUE_MOST: usize = 256;

/// The most letters of his own words that are sent: an answer is
/// a line or a few, and words past this are never sent cut.
const WORDS_MOST: usize = 2_000;

/// What tells a session he saw its look: the one value a look that
/// asks nothing offers.
pub(super) const SEEN: &str = "seen";

/// What an answer names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Names {
    /// A want, as the harness names one: its kind, an `@` and since
    /// when, to the thousandth of a second; or a to-do, by its
    /// quest and its id (todos.rs), which is answered as a want is.
    Want(String),
    /// The want of an approval that asks him for a yes or a no,
    /// named as a want is (asked.rs): its answer alone is asked
    /// of the agents daemon, where one is there (keyed.rs).
    Approval(String),
    /// A look no want stands behind, by the id its session's
    /// presence gives it.
    Look(String),
}

/// What he gave a look that asks: a choice of its own that he
/// picked, or words of his.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    Choice {
        /// What its session is told, letter for letter as it said
        /// it.
        value: String,
        /// What it read as where he picked it.
        label: String,
    },
    /// His own words, as he typed them.
    Words(String),
}

impl Pick {
    /// What it reads as on the line that says what he did.
    pub fn said(&self) -> &str {
        match self {
            Self::Choice { label, .. } => label,
            Self::Words(words) => words,
        }
    }
}

/// What tells a session he has seen the look it wants seen, or
/// which of its choices he picked: the answer his launcher sends
/// (modules/agents/src/wants.rs, `answer_of`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answer {
    /// The address of the session's cell.
    pub address: String,
    /// The want or the look it answers.
    pub names: Names,
    /// Which raising of that, where the session counts them.
    pub raised: Option<u64>,
    /// The choice he picked; none where it says only that he saw
    /// the look. Kept apart, so an answer handed to the thread that
    /// sends it stays small.
    pub picked: Option<Box<Pick>>,
}

impl Answer {
    /// What its session is told, under the word the steer says it
    /// by: a `value` it offered, or his `other` words.
    pub fn given(&self) -> (&'static str, &str) {
        match self.picked.as_deref() {
            None => ("value", SEEN),
            Some(Pick::Choice { value, .. }) => ("value", value.as_str()),
            Some(Pick::Words(words)) => ("other", words.as_str()),
        }
    }
}

/// What an answer names, and which raising of it where its session
/// counts them: all of an answer but the cell it goes to.
pub type Named = (Names, Option<u64>);

/// What an answer to a want names. The want is named as the harness
/// names it, so one whose kind isn't a plain word or whose instant
/// can't be read is answered by nothing here.
pub(super) fn wanted(wants: &Value) -> Option<Named> {
    let kind = wants["kind"].as_str()?;
    let plain = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let worded = !kind.is_empty() && kind.len() <= 64 && kind.chars().all(plain);
    let since = cells::instant(wants["since"].as_str()?)?;
    let (second, parts) = since.split_once('.')?;
    let raised = wants["ask"]["raised"].as_u64();
    let raised = raised.filter(|count| (1..=RAISED_MOST).contains(count));
    let want = format!("{kind}@{second}.{}Z", &parts[..3]);
    worded.then_some((Names::Want(want), raised))
}

/// What answers a want that he saw its look, where having seen it
/// is the one thing it offers and `address` is its session's cell.
pub(super) fn seen(wants: &Value, address: &str) -> Option<Answer> {
    let choices = wants["ask"]["choices"].as_array()?;
    let [only] = choices.as_slice() else {
        return None;
    };
    let (names, raised) = wanted(wants)?;
    (only["value"] == SEEN).then(|| Answer {
        address: address.to_owned(),
        names,
        raised,
        picked: None,
    })
}

/// What an answer to a look a presence alone says names, as it is
/// `given` there: the look's own id. The harness takes an answer
/// only while the look waits or was opened, and only naming the
/// raising the look says where it says one: any other is answered
/// by nothing here, and so is one whose raising is no count or
/// whose id isn't a plain line, a letter that draws nothing or
/// orders those beside it in it.
pub(super) fn standing(given: &Value) -> Option<Named> {
    let stands = matches!(given["state"].as_str(), Some("waiting" | "opened"));
    let id = given["id"].as_str()?;
    let plain = id.trim() == id && !id.chars().any(crate::journal::unseen);
    let raised = match &given["raised"] {
        Value::Null => None,
        said => Some(said.as_u64().filter(|count| *count <= RAISED_MOST)?),
    };
    // One with no id is no look at all (looks.rs).
    let sized = id.len() <= ID_MOST;
    (stands && plain && sized).then(|| (Names::Look(id.to_owned()), raised))
}

/// What answers a look a presence alone says, as it is `given`
/// there, that he saw it; whose cell it goes to is put in by who
/// knows it. The harness takes that word only for a look that
/// offers no choice and wants no words of his.
pub(super) fn stood(given: &Value) -> Option<Answer> {
    let picks = match &given["choices"] {
        Value::Null => false,
        Value::Array(choices) => !choices.is_empty(),
        _ => true,
    };
    let words = !matches!(given["words"], Value::Null | Value::Bool(false));
    let (names, raised) = standing(given)?;
    (!picks && !words).then(|| Answer {
        address: String::new(),
        names,
        raised,
        picked: None,
    })
}

/// Whether a look's choices are answered from here: it offers some,
/// something here names it to its session and the node holds that
/// session's cell. Any other is still answered in its cell.
pub fn offered(look: &Look) -> bool {
    let named = look.offers.names.is_some() && look.address.is_some();
    named && !look.offers.choices.is_empty()
}

/// Why a choice he picked is sent to nobody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsent {
    /// The look is no longer listed.
    Gone,
    /// The look listed now isn't the one he went in to: its session
    /// raised it again, wants another thing, says other words of
    /// it, points it elsewhere, offers other choices or has another
    /// cell.
    Another,
    /// Nothing here names the look to its session, or the node
    /// holds no cell for that session.
    Unnamed,
    /// The choice's value is longer than is sent.
    Long,
}

/// What he read of `look`: all it says but how long it has stood,
/// what its session is called and what the window says of an
/// answer of his it is back after, which ask him nothing. Two
/// that read the same are the one look.
pub fn read(look: &Look) -> Look {
    let mut read = Look {
        ago: String::new(),
        by: String::new(),
        ..look.clone()
    };
    read.offers.back = None;
    read
}

/// What answers a look with the `nth` choice of it as it was
/// `drawn` when he went in to its choices, where `stands` is the
/// look listed under its key now. A pick is of the one look he
/// read: where that has gone or is another now nothing is sent,
/// since what he picked may be no answer to what stands. The
/// harness holds a pick to the raising it names, but one that
/// counts no raisings can say another question under the same
/// name and the same choices, so all he read is held here.
///
/// # Errors
///
/// Why nothing is sent, where nothing is.
pub fn picked(drawn: &Look, stands: Option<&Look>, nth: usize) -> Result<Answer, Unsent> {
    let stands = stands.ok_or(Unsent::Gone)?;
    let same = read(stands) == read(drawn);
    let choice = drawn.offers.choices.get(nth).filter(|_| same);
    let choice = choice.ok_or(Unsent::Another)?;
    let whose = drawn.offers.names.clone().zip(drawn.address.clone());
    let ((names, raised), address) = whose.ok_or(Unsent::Unnamed)?;
    if choice.value.len() > VALUE_MOST {
        return Err(Unsent::Long);
    }
    let (value, label) = (choice.value.clone(), choice.label.clone());
    Ok(Answer {
        address,
        names,
        raised,
        picked: Some(Box::new(Pick::Choice { value, label })),
    })
}

/// What answers a look with `words` of his own, less the space
/// round them, where it is the look he read as it was `drawn` and
/// `stands` under its key now, as a pick is held to (`picked`).
/// Whether the look takes words is its caller's to say first.
///
/// # Errors
///
/// Why nothing is sent, where nothing is.
pub fn worded(drawn: &Look, stands: Option<&Look>, words: &str) -> Result<Answer, Unsent> {
    let stands = stands.ok_or(Unsent::Gone)?;
    if read(stands) != read(drawn) {
        return Err(Unsent::Another);
    }
    let whose = drawn.offers.names.clone().zip(drawn.address.clone());
    let ((names, raised), address) = whose.ok_or(Unsent::Unnamed)?;
    let words = words.trim();
    if words.chars().count() > WORDS_MOST {
        return Err(Unsent::Long);
    }
    Ok(Answer {
        address,
        names,
        raised,
        picked: Some(Box::new(Pick::Words(words.to_owned()))),
    })
}

/// One answer to send, and what the cell it goes to is called.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tell {
    pub answer: Answer,
    pub by: String,
}

/// How telling a cell he saw its look went, or which of its
/// choices he picked: why not, where it didn't.
#[derive(Debug, PartialEq, Eq)]
pub struct Lowered {
    pub by: String,
    /// The talk the answer went with, where the node handed it on:
    /// the node's record of that talk says what its session made
    /// of it.
    pub went: Result<String, String>,
    /// What the choice he picked read as, where he picked one, or
    /// his own words where he gave those.
    pub picked: Option<String>,
}

/// What comes back of a look he opened: how opening its page went,
/// and after it how telling its session he saw it did, or that
/// his press opened nothing of its file. Words of his own told a
/// session come back apart from a pick, to be said as he gave them.
#[derive(Debug, PartialEq, Eq)]
pub enum Pointed {
    Page(Opened),
    Seen(Lowered),
    Said(Lowered),
    /// A pick that said a to-do is done, and that to-do's key
    /// (todos.rs): its session may turn it back, which is said on
    /// that to-do's row.
    Done(Lowered, String),
    Unopened(Steered),
    /// A line of his said to a session from the window
    /// (node/line.rs): no answer to anything it asked.
    Typed(Lowered),
    /// A session with no screen of pi's asked to take one
    /// (node/moved.rs): no answer to anything it asked either.
    Moved(crate::node::moved::Moved),
}

/// Starts the thread that tells each session sent it that he saw
/// its look, in the order sent, and says how each went: by the
/// node `reach` reads from, but an answer to an approval, which
/// is asked of the agents daemon where one is there (keyed.rs).
pub fn telling(reach: &Reach, heard: impl Fn(Pointed) + Send + 'static) -> Sender<Tell> {
    sending(keyed::Roads::of(reach), heard)
}

/// [`telling`] by the `roads` named.
fn sending(roads: keyed::Roads, heard: impl Fn(Pointed) + Send + 'static) -> Sender<Tell> {
    let (said, all) = mpsc::channel::<Tell>();
    thread::spawn(move || {
        let journal = roads.journal();
        for Tell { answer, by } in all {
            let went = if keyed::vouched(&answer.names) {
                roads.told(&journal, &answer)
            } else {
                node::saw(&roads.node, &answer, cells::now())
            };
            let words = matches!(answer.picked.as_deref(), Some(Pick::Words(_)));
            let todo = todos::named(&answer.names);
            let picked = answer.picked.map(|pick| pick.said().to_owned());
            let lowered = Lowered { by, went, picked };
            heard(match todo {
                Some(todo) => Pointed::Done(lowered, todo),
                None if words => Pointed::Said(lowered),
                None => Pointed::Seen(lowered),
            });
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
    use crate::node::Node;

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
            picked: None,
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
            picked: None,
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

    /// The one look of a session that offers `choices`, as the node
    /// lists it and with the one cell this node holds.
    fn offering(session: Value) -> Look {
        let mut looks = among(&[session], 1_796_731_200, |id| {
            (id == "s1").then(|| ("MIRROR".to_owned(), "The Mirror Builds".to_owned()))
        });
        looks.remove(0)
    }

    #[test]
    fn words_of_his_go_trimmed_and_only_while_the_look_he_read_stands() {
        let since = "2026-12-08T11:00:00Z";
        let two = json!([{"value": "keep"}, {"value": "roll-back"}]);
        let drawn = offering(wanting("s1", ("look", since), &two, 2));
        let his = Answer {
            address: "MIRROR".to_owned(),
            names: Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
            raised: Some(2),
            picked: Some(Box::new(Pick::Words("wait for the tide".to_owned()))),
        };
        let sent = worded(&drawn, Some(&drawn), "  wait for the tide ");
        assert_eq!(sent, Ok(his), "less the space round them");
        // One that has gone or was raised again is another.
        let gone = worded(&drawn, None, "wait");
        assert_eq!(gone, Err(Unsent::Gone), "gone");
        let again = offering(wanting("s1", ("look", since), &two, 3));
        let sent = worded(&drawn, Some(&again), "wait");
        assert_eq!(sent, Err(Unsent::Another), "raised again");
        // Words past the most sent are never sent cut.
        let most = "w".repeat(WORDS_MOST);
        let sent = worded(&drawn, Some(&drawn), &most);
        let length = sent.map(|answer| answer.given().1.len());
        assert_eq!(length, Ok(WORDS_MOST), "the most go whole");
        let long = format!("{most}w");
        let sent = worded(&drawn, Some(&drawn), &long);
        assert_eq!(sent, Err(Unsent::Long), "one letter more");
        // One nothing here names to its session is told nothing.
        let mut unnamed = drawn.clone();
        unnamed.address = None;
        let sent = worded(&unnamed, Some(&unnamed), "wait");
        assert_eq!(sent, Err(Unsent::Unnamed), "no cell to tell");
    }

    #[test]
    fn a_pick_goes_as_its_look_said_it_and_only_while_the_look_he_read_stands() {
        let since = "2026-12-08T11:00:00Z";
        let two = json!([{"value": " keep\tit", "label": "Keep It"}, {"value": "roll-back"}]);
        let drawn = offering(wanting("s1", ("look", since), &two, 2));
        // The value goes letter for letter, the want named as the
        // harness names it and at the raising it says.
        let pick = |value: &str, label: &str| Answer {
            address: "MIRROR".to_owned(),
            names: Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
            raised: Some(2),
            picked: Some(Box::new(Pick::Choice {
                value: value.to_owned(),
                label: label.to_owned(),
            })),
        };
        let kept = picked(&drawn, Some(&drawn), 0);
        assert_eq!(kept, Ok(pick(" keep\tit", "Keep It")));
        assert_eq!(kept.expect("sent").given().1, " keep\tit");
        let rolled = picked(&drawn, Some(&drawn), 1);
        assert_eq!(rolled, Ok(pick("roll-back", "roll-back")));
        // A look that has gone, was raised again, began at another
        // instant or offers other choices is another: nothing goes.
        assert_eq!(picked(&drawn, None, 0), Err(Unsent::Gone));
        let other = json!([{"value": " keep\tit", "label": "Keep It"}, {"value": "drop"}]);
        for (now, why) in [
            (wanting("s1", ("look", since), &two, 3), "raised again"),
            (
                wanting("s1", ("look", "2026-12-08T11:00:01Z"), &two, 2),
                "later",
            ),
            (wanting("s1", ("look", since), &other, 2), "other choices"),
            (wanting("s2", ("look", since), &two, 2), "another cell's"),
        ] {
            let stands = offering(now);
            let sent = picked(&drawn, Some(&stands), 0);
            assert_eq!(sent, Err(Unsent::Another), "{why}");
        }
        assert_eq!(picked(&drawn, Some(&drawn), 2), Err(Unsent::Another));
        // So is one that says another title or points elsewhere
        // under the same name, as a session that counts no raisings
        // can; one only older, or whose session was renamed, isn't.
        let retitled = Look {
            title: "Another plan".to_owned(),
            ..drawn.clone()
        };
        let moved = Look {
            target: "https://tern.example/another".to_owned(),
            ..drawn.clone()
        };
        for (stands, why) in [(retitled, "retitled"), (moved, "points elsewhere")] {
            let sent = picked(&drawn, Some(&stands), 0);
            assert_eq!(sent, Err(Unsent::Another), "{why}");
        }
        let later = Look {
            ago: "3 h".to_owned(),
            by: "The Mirror, Renamed".to_owned(),
            ..drawn.clone()
        };
        let sent = picked(&drawn, Some(&later), 0);
        assert_eq!(sent, Ok(pick(" keep\tit", "Keep It")), "only older");
        // One the node holds no cell for, or whose want nothing
        // here names, is told nothing.
        for unnamed in [
            wanting("s2", ("look", since), &two, 2),
            wanting("s1", ("lo ok", since), &two, 2),
        ] {
            let drawn = offering(unnamed);
            assert_eq!(picked(&drawn, Some(&drawn), 0), Err(Unsent::Unnamed));
        }
        // A value is sent whole or not at all.
        let sized = |bytes: usize| {
            let long = json!([{"value": "v".repeat(bytes), "label": "Long"}, {"value": "b"}]);
            let drawn = offering(wanting("s1", ("look", since), &long, 2));
            picked(&drawn, Some(&drawn), 0).map(|answer| answer.given().1.len())
        };
        assert_eq!(sized(VALUE_MOST), Ok(VALUE_MOST));
        assert_eq!(sized(VALUE_MOST + 1), Err(Unsent::Long));
    }

    #[test]
    fn a_pick_of_a_look_only_a_presence_says_names_its_id_and_its_raising() {
        let look = json!({"id": "L7", "title": "The plan", "kind": "page",
            "target": "https://tern.example/plan", "state": "waiting", "asks": true,
            "raised": 4, "choices": [{"label": "Keep It"}, {"label": "Drop It"}]});
        let session = json!({"key": "session:s1", "kind": "session",
            "presence": {"looks": [look]}});
        let drawn = offering(session);
        let sent = picked(&drawn, Some(&drawn), 1).expect("sent");
        assert_eq!(sent.names, Names::Look("L7".to_owned()));
        assert_eq!(sent.raised, Some(4), "the raising its presence says");
        // A presence's choice is told by its label, which is its
        // value in its look's own file.
        assert_eq!(sent.given().1, "Drop It");
        assert_eq!(sent.address, "MIRROR");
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
        let tells = sending(keyed::Roads::by(nowhere, None), move |lowered| {
            let _ = back.send(lowered);
        });
        for by in ["The Mirror Builds", "The Gate"] {
            let answer = Answer {
                address: "MIRROR".to_owned(),
                names: Names::Want("look@2026-12-08T11:00:00.000Z".to_owned()),
                raised: None,
                picked: None,
            };
            let by = by.to_owned();
            tells.send(Tell { answer, by }).expect("the thread stands");
        }
        for by in ["The Mirror Builds", "The Gate"] {
            let lowered = came.recv_timeout(Duration::from_secs(10));
            let went = Err("the node didn't answer".to_owned());
            let (by, picked) = (by.to_owned(), None);
            let told = Pointed::Seen(Lowered { by, went, picked });
            assert_eq!(lowered, Ok(told), "each as it went, in turn");
        }
        // One that says a to-do is done comes back with its key.
        let key = "to-do:QEST-1:sign-in";
        let (value, label) = ("done".to_owned(), "Done".to_owned());
        let answer = Answer {
            address: "MIRROR".to_owned(),
            names: Names::Want(key.to_owned()),
            raised: Some(3),
            picked: Some(Box::new(Pick::Choice { value, label })),
        };
        let by = "The Mirror Builds".to_owned();
        tells.send(Tell { answer, by }).expect("the thread stands");
        let lowered = Lowered {
            by: "The Mirror Builds".to_owned(),
            went: Err("the node didn't answer".to_owned()),
            picked: Some("Done".to_owned()),
        };
        let done = Pointed::Done(lowered, key.to_owned());
        let came = came.recv_timeout(Duration::from_secs(10));
        assert_eq!(came, Ok(done), "a to-do's Done, named");
    }

    #[test]
    fn an_answer_to_an_approval_is_asked_of_the_daemon_and_of_the_node_where_none_is() {
        use crate::sprout::agents::tests::{Does, door};
        // No node is there: one asked of it says it didn't answer,
        // which the daemon's own word is told from.
        let nowhere = || Node {
            socket: PathBuf::from("/nonexistent/portal-test.sock"),
            realm: None,
        };
        let tell = |names: Names| {
            let (value, label) = ("yes-1f0c".to_owned(), "Push It".to_owned());
            let answer = Answer {
                address: "MIRROR".to_owned(),
                names,
                raised: Some(4),
                picked: Some(Box::new(Pick::Choice { value, label })),
            };
            let by = "The Gate".to_owned();
            Tell { answer, by }
        };
        let named = || "approval@2026-12-14T01:00:00.250Z".to_owned();
        let lowered = |went: Result<String, String>| {
            let (by, picked) = ("The Gate".to_owned(), Some("Push It".to_owned()));
            Ok(Pointed::Seen(Lowered { by, went, picked }))
        };
        let steered = json!({"id": 1, "steered": {"machine": "skiff", "surface": "portal"}});
        let daemon = door("answered", Does::Says(vec![steered]));
        let (back, came) = channel();
        let roads = keyed::Roads::by(nowhere(), Some(daemon.socket.clone()));
        let tells = sending(roads, move |lowered| {
            let _ = back.send(lowered);
        });
        // A look's pick is a want of that kind too, and goes to
        // the node as it did, the daemon there or not.
        let looks = tell(Names::Want(named()));
        tells.send(looks).expect("the thread stands");
        let unanswered = || Err("the node didn't answer".to_owned());
        let came_back = || came.recv_timeout(Duration::from_secs(30));
        assert_eq!(came_back(), lowered(unanswered()), "a look's, by the node");
        let asks = tell(Names::Approval(named()));
        tells.send(asks).expect("the thread stands");
        let went = came_back();
        let asked = daemon.asked().expect("the daemon was asked");
        assert_eq!(asked["want"], json!(named()), "the approval's: {asked}");
        let talk = asked["talk"].as_str().unwrap_or_default().to_owned();
        assert!(talk.starts_with("answer-"), "an answer's talk: {asked}");
        assert_eq!(went, lowered(Ok(talk)), "the talk to follow");
        // With no daemon to ask it is the node's to take.
        let (back, came) = channel();
        let tells = sending(keyed::Roads::by(nowhere(), None), move |lowered| {
            let _ = back.send(lowered);
        });
        let asks = tell(Names::Approval(named()));
        tells.send(asks).expect("the thread stands");
        let went = came.recv_timeout(Duration::from_secs(30));
        assert_eq!(went, lowered(unanswered()), "asked of the node");
    }
}
