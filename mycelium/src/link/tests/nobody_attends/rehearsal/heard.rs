//! Whether a session of another machine is a rehearsal, as an end
//! of a link keeps it of what the other end said: only of a session
//! a hold there keeps by an id a hold could have, only from an end
//! whose hello says its node keeps the word, and only as true.
//!
//! The word hides a session's wants from the person, so it is kept
//! from nothing that could say it falsely: a session nothing holds
//! was started by no node, and an end from before the word lays
//! none, so one in a presence it sent is the session's own. A stub
//! is another node's word passed on: it says the word beside the
//! hold that joins its session, under a name of its own, and what
//! it says as a presence does is taken off as any session's is.

use super::*;

/// The id of the hold a far end says keeps `session`, which is one a
/// hold could have.
fn hold_of(session: &str) -> String {
    format!("held{session}")
}

/// The presence of `session` as a far end says it, a hold there
/// keeping it where `held`, its body saying `more` beside its id:
/// read as the link's line is.
fn present(session: &str, held: bool, more: &Value) -> Frame {
    present_held_as(session, held.then(|| hold_of(session)), more)
}

/// The presence of `session` as a far end says it, kept there as
/// `held` where it names one, its body saying `more` beside its id.
fn present_held_as(session: &str, held: Option<String>, more: &Value) -> Frame {
    let mut body = json!({"session": session});
    for (word, value) in more.as_object().into_iter().flatten() {
        body[word] = value.clone();
    }
    let mut said = json!({"session": session, "body": body});
    if let Some(held) = held {
        said["held"] = json!(held);
    }
    serde_json::from_value(json!({"Presence": said})).expect("a presence reads")
}

/// A patch to `session`'s presence, a hold there keeping it where
/// `held`, that sets the row's word true and its title to `moved`,
/// by which a case knows it was heard.
fn patched(session: &str, held: bool) -> Frame {
    let set = json!({WRITTEN_AS: true, "title": "moved"});
    let mut said = json!({"session": session, "set": set});
    if held {
        said["held"] = json!(hold_of(session));
    }
    serde_json::from_value(json!({"Patch": said})).expect("a patch reads")
}

/// What skiff keeps of each session once kestrel, saying `hello`,
/// has said `frames` of the `living` and `held` is so of skiff's
/// store.
async fn heard_of_kestrel(
    hello: Hello,
    living: &[&str],
    frames: Vec<Frame>,
    held: impl Fn(&Memory) -> bool,
) -> BTreeMap<String, Value> {
    let skiff = Memory::default();
    let (near, far) = tokio::io::duplex(1 << 16);
    let _skiff_end = end(&skiff, "skiff", near);
    let (_far_reading, mut far_writing) = tokio::io::split(far);
    let have = Frame::Have {
        messages: Vec::new(),
        living: Some(living.iter().map(|id| (*id).to_owned()).collect()),
    };
    says(&mut far_writing, &[Frame::Hello(hello), have]).await;
    says(&mut far_writing, &frames).await;
    until(&skiff, held).await;
    (skiff.presences().into_iter())
        .map(|presence| (presence.session, Value::clone(&presence.body)))
        .collect()
}

/// Whether `store` keeps the session `moved` with the title a patch
/// to it set.
fn moved(store: &Memory, moved: &str) -> bool {
    (store.presences().iter())
        .any(|presence| presence.session == moved && presence.body["title"] == "moved")
}

// The word is kept of a held session as true, and of nothing else an
// end that keeps the word says: a session nothing holds, one held
// by what is no id a hold could have, a stub, a word in another
// shape, or a patch to a session nothing holds. A patch to a held
// session lays it, as the far end's node says it late.
#[tokio::test]
async fn a_rehearsal_is_kept_of_a_held_session_alone_and_only_as_true() {
    let word = json!({WRITTEN_AS: true});
    let stub = json!({WRITTEN_AS: true, "addresses": [], "groups": [], "relayedFrom": "tern"});
    let living = [
        "held", "unheld", "misheld", "stub", "shaped", "late", "never",
    ];
    let frames = vec![
        present("held", true, &word),
        present("unheld", false, &word),
        present_held_as("misheld", Some("no hold's id".to_owned()), &word),
        present("stub", true, &stub),
        present("shaped", true, &json!({WRITTEN_AS: "true"})),
        present("late", true, &json!({})),
        present("never", false, &json!({})),
        patched("late", true),
        patched("never", false),
    ];
    let hello = hello_saying("kestrel", &[WORD], true);
    let kept = heard_of_kestrel(hello, &living, frames, |store| {
        moved(store, "late") && moved(store, "never")
    })
    .await;
    assert!(kept.contains_key("stub"), "the stub is kept: {kept:?}");
    let said = |session: &str| kept[session].get(WRITTEN_AS).cloned();
    assert_eq!(said("unheld"), None, "none of a session nothing holds");
    assert_eq!(said("misheld"), None, "none where its hold's id is none");
    assert_eq!(said("stub"), None, "none of a stub, whatever holds it");
    assert_eq!(said("shaped"), None, "none where it is not true itself");
    assert_eq!(said("never"), None, "none a patch lays where nothing holds");
    assert_eq!(said("held"), Some(json!(true)), "a held session's is kept");
    assert_eq!(said("late"), Some(json!(true)), "and one a patch lays");
}

// An end from before the word lays none, so one in a presence it
// sent is the session's own word of itself, and is taken off: of a
// held session too, said whole or by a patch.
#[tokio::test]
async fn a_rehearsal_is_kept_of_no_session_an_end_from_before_the_word_says() {
    let frames = vec![
        present("held", true, &json!({WRITTEN_AS: true})),
        present("late", true, &json!({})),
        patched("late", true),
    ];
    let hello = hello_saying("kestrel", &[WORD], false);
    let kept = heard_of_kestrel(hello, &["held", "late"], frames, |store| {
        moved(store, "late")
    })
    .await;
    for (session, body) in kept {
        assert_eq!(
            body.get(WRITTEN_AS),
            None,
            "an end that never said it keeps the word laid one on {session}: {body}"
        );
    }
}

/// The id of a hold a stub says joins its session.
const JOINS: &str = "5e55ab01";

/// What skiff keeps of each stub kestrel tells of a session living
/// on tern, kestrel's hello saying it keeps the word where `keeps`:
/// `said` with its node's word beside the hold that joins it,
/// `unjoined` with the word and no hold, `misjoined` beside what
/// is no id a hold could have, `shaped` with a word that is not
/// true itself, and `plain` with its hold alone.
async fn stubs_heard(keeps: bool) -> BTreeMap<String, Value> {
    let who = json!({"addresses": [], "groups": [], "relayedFrom": "tern"});
    let stub = |joins: Value| {
        let mut stub = who.clone();
        stub["joins"] = joins;
        stub
    };
    let living = ["said", "unjoined", "misjoined", "shaped", "plain"];
    let frames = vec![
        present(
            "said",
            false,
            &stub(json!({"held": JOINS, "rehearsal": true})),
        ),
        present("unjoined", false, &stub(json!({"rehearsal": true}))),
        present(
            "misjoined",
            false,
            &stub(json!({"held": "no hold's id", "rehearsal": true})),
        ),
        present(
            "shaped",
            false,
            &stub(json!({"held": JOINS, "rehearsal": "true"})),
        ),
        present("plain", false, &stub(json!({"held": JOINS}))),
    ];
    let hello = hello_saying("kestrel", &[WORD], keeps);
    heard_of_kestrel(hello, &living, frames, |store| store.presences().len() == 5).await
}

// A stub's word is kept as the row's where the stub says it true
// beside a hold that joins its session by an id a hold could have,
// so the machine told judges a rehearsal's want by both words as
// the machine that relayed it does; and of no other stub.
#[tokio::test]
async fn a_stubs_word_is_kept_beside_the_hold_that_joins_it_and_only_as_true() {
    let kept = stubs_heard(true).await;
    let said = |session: &str| kept[session].get(WRITTEN_AS).cloned();
    assert_eq!(said("said"), Some(json!(true)), "a stub's word is kept");
    assert_eq!(said("unjoined"), None, "none where no hold joins it");
    assert_eq!(said("misjoined"), None, "none where its hold's id is none");
    assert_eq!(said("shaped"), None, "none where it is not true itself");
    assert_eq!(said("plain"), None, "none where the stub says none");
    assert_eq!(
        kept["said"]["joins"]["held"], JOINS,
        "the hold that joins it is kept as the stub said it"
    );
}

// An end from before the word makes no stub that says it, so one a
// stub it told says is no node's word, and none is laid.
#[tokio::test]
async fn a_stubs_word_is_kept_of_no_stub_an_end_from_before_the_word_tells() {
    for (session, body) in stubs_heard(false).await {
        assert_eq!(
            body.get(WRITTEN_AS),
            None,
            "an end that never said it keeps the word laid one on {session}: {body}"
        );
    }
}
