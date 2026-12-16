//! A session's ask for entries said to run looser than strictly
//! fenced, carried over a link: the asking end says the word its
//! node judged, and the answering end hands it to its own node as
//! it came, only with the session that asks.
//!
//! The person asked why only his own login could read the talk of
//! a session he had recorded on another machine. A node reads a
//! session that runs looser than strictly fenced any session it
//! keeps, and the session that asks is often on another of his
//! machines: until these no frame carried what its node judged of
//! it, so the node asked read it only what it had started.

use super::*;
use crate::link::entries::{Asker, Wanted};

/// The session `session` as one that asks, judged looser than
/// strictly fenced where `looser`.
pub(super) fn asking(session: &str, looser: bool) -> Asker {
    Asker {
        session: session.to_owned(),
        looser,
    }
}

/// The session `s-osprey-01` as one that asks, judged looser
/// than strictly fenced where `looser`.
fn osprey(looser: bool) -> Asker {
    asking("s-osprey-01", looser)
}

/// The entries of `session` as an ask names them.
fn entries_of(session: &str) -> crate::wire::Entries {
    serde_json::from_value(json!({ "session": session })).expect("entries asked")
}

/// The frame an end is told for the entries of `s1` asked as `ask`
/// by the session `s-osprey-01`, with what else `more` says.
fn asked_by_a_session(ask: u64, more: &Value) -> Value {
    let mut asked = json!({"ask": ask, "asked": {"session": "s1"}, "asker": "s-osprey-01"});
    for (key, said) in more.as_object().into_iter().flatten() {
        asked[key] = said.clone();
    }
    json!({ "Entries": asked })
}

/// The ask skiff's node is put for the session `s-osprey-01` on
/// kestrel, the machine that made skiff, said looser where
/// `looser`.
fn for_session(looser: bool) -> Value {
    let mut asked = json!({"EntriesAs": {
        "from": "kestrel", "asker": "s-osprey-01", "asked": {"session": "s1"},
        "proven": true, "made": true,
    }});
    if looser {
        asked["EntriesAs"]["looser"] = json!(true);
    }
    asked
}

/// The next ask skiff's node is put.
pub(super) async fn put_next(skiff: &mut Skiff) -> Value {
    tokio::time::timeout(PATIENCE, skiff.asks.recv())
        .await
        .expect("wanted its node put the ask")
        .expect("the node tells")
}

// The answering end judges nothing of who is read what: its node
// does. So it hands the asking node's word on as it came, beside
// the session it is said of, and says nothing of it where the
// frame says nothing or says no. The word is of a session: an ask
// that names none is the machine's, which its node answers as the
// person's own, so there the word buys nothing and is not handed
// on.
#[tokio::test]
async fn a_sessions_ask_said_looser_is_put_to_the_node_saying_so() {
    let mut skiff = skiff_reading(Carrier::Maker, vec![ENTERING.to_owned()], false).await;

    skiff
        .hears(&asked_by_a_session(1, &json!({"looser": true})))
        .await;
    let said_looser = put_next(&mut skiff).await;
    skiff.hears(&asked_by_a_session(2, &json!({}))).await;
    let unsaid = put_next(&mut skiff).await;
    skiff
        .hears(&asked_by_a_session(3, &json!({"looser": false})))
        .await;
    let said_not = put_next(&mut skiff).await;
    let unnamed = json!({"Entries": {"ask": 4, "asked": {"session": "s1"}, "looser": true}});
    skiff.hears(&unnamed).await;
    let the_machines = put_next(&mut skiff).await;

    assert_eq!(
        said_looser,
        for_session(true),
        "wanted the word handed to its node with the session it is said of"
    );
    assert_eq!(
        unsaid,
        for_session(false),
        "wanted an ask that says nothing of it put as before"
    );
    assert_eq!(
        said_not,
        for_session(false),
        "wanted an ask that says no put with the key left out"
    );
    assert_eq!(
        the_machines,
        for_machine("kestrel", true),
        "wanted one that names no session put as the machine's, saying nothing of a fence"
    );
}

// The asking end says the word only where its node judged the
// session so, and leaves the key out otherwise: an end from before
// the word passes over it, and its node reads that session only
// what it started, as it did.
#[tokio::test]
async fn the_asking_end_says_looser_only_of_a_session_its_node_judged_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut lines, _far_writing, asks) =
        skiff_asking_tern(dir.path(), realm("tern").hello()).await;

    let loose = asks.entries("tern", entries_of("s1"), Some(osprey(true)));
    let _loose = tokio::time::timeout(PATIENCE, loose)
        .await
        .expect("the link answers in time")
        .expect("its read is under way");
    let strict = asks.entries("tern", entries_of("s2"), Some(osprey(false)));
    let _strict = tokio::time::timeout(PATIENCE, strict)
        .await
        .expect("the link answers in time")
        .expect("its read is under way");
    let last =
        |frame: &Frame| matches!(frame, Frame::Entries { asked, .. } if asked.session == "s2");
    let heard = heard_until(&mut lines, last).await;

    let said: Vec<Value> = (heard.iter())
        .filter(|frame| matches!(frame, Frame::Entries { .. }))
        .map(|frame| {
            let mut written = serde_json::to_value(frame).expect("a frame is written");
            written["Entries"]
                .as_object_mut()
                .expect("its body")
                .remove("ask");
            written
        })
        .collect();
    assert_eq!(
        said,
        [
            json!({"Entries": {"asked": {"session": "s1"},
                               "asker": "s-osprey-01", "looser": true}}),
            json!({"Entries": {"asked": {"session": "s2"}, "asker": "s-osprey-01"}}),
        ],
        "wanted the word said of the session judged so, and the key left out of the other"
    );
}

// A node and the link that reaches a machine may run apart, the
// ask written between them as a line: the word is kept on it, and
// left out where it isn't so, so a link from before it reads the
// line as it did.
#[test]
fn what_a_node_hands_its_link_keeps_the_word_and_leaves_it_out_when_not() {
    let loose = Wanted::by(Some(osprey(true)), entries_of("s1"));
    let strict = Wanted::by(Some(osprey(false)), entries_of("s1"));
    let unasked = Wanted::by(None, entries_of("s1"));

    let written = serde_json::to_value(&loose).expect("it is written");
    assert_eq!(
        written,
        json!({"session": "s1", "asker": "s-osprey-01", "looser": true}),
        "wanted the word written beside the session that asks"
    );
    assert_eq!(
        serde_json::from_value::<Wanted>(written).expect("it is read"),
        loose,
        "wanted it read back as it was written"
    );
    assert_eq!(
        serde_json::to_value(&strict).expect("it is written"),
        json!({"session": "s1", "asker": "s-osprey-01"}),
        "wanted the key left out of a session not judged so"
    );
    assert_eq!(
        serde_json::to_value(&unasked).expect("it is written"),
        json!({"session": "s1"}),
        "wanted nothing said of a fence where no session asks"
    );
}
