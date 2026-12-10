//! Whether the person is at a machine, as that machine says it with
//! what else it says of itself: kept only of the machine that made
//! this one, over a link a key proved, with when this end heard it.
//!
//! The owner's seat, 9 December 2026 (213d1753): a seat on a room
//! reads none of the files of the machine the person works at, so it
//! couldn't tell here from away. The word is spelt here as it
//! crosses, so these tests name nothing that came with it.

use super::*;

/// `far`'s machine under the model `tag`, saying `mark` of whether
/// the person is at it, as the word crosses.
fn saying(far: Far, tag: &str, mark: &Value) -> Frame {
    let mut machine = facts::measure(far.machine, &facts::Sources::nowhere());
    machine.state = Readiness::Ready;
    machine.attended = far.attended.into();
    machine.declared = far.costs.map(declares);
    machine.model = Some(tag.to_owned());
    let mut said = serde_json::to_value(&machine).expect("a machine is JSON");
    said["here_mark"] = mark.clone();
    Frame::Machine(serde_json::from_value(said).expect("a machine as it crosses"))
}

/// What skiff's record of `far`'s machine keeps of whether the
/// person is at it, once it keeps the machine said under `tag`.
async fn kept_once_said(skiff: &Memory, far: Far, tag: &str) -> Option<Value> {
    let tagged = |store: &Memory| {
        (store.machines().into_iter())
            .find(|one| one.name == far.machine && one.model.as_deref() == Some(tag))
    };
    until(skiff, |store| tagged(store).is_some()).await;
    let kept = tagged(skiff).expect("kept as said");
    let kept = serde_json::to_value(kept).expect("a machine is JSON");
    kept.get("here_mark").cloned()
}

#[tokio::test]
async fn what_its_maker_says_of_the_person_is_kept_with_when_this_end_heard_it() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let written = 1_796_835_000_000_i64;
    let before = now();
    // What it says of when it was heard is none of its to say.
    let away = json!({"mark": "away", "written": written, "heard": 7});
    says(&mut writing, &[saying(HOME, "first", &away)]).await;
    let mark = kept_once_said(&skiff, HOME, "first").await;
    let mark = mark.expect("the mark of the machine that made this one is kept");
    assert_eq!(mark["mark"], "away", "the word as said: {mark}");
    assert_eq!(mark["written"], written, "and when its file was written");
    assert!(
        mark["heard"].as_i64().is_some_and(|heard| heard >= before),
        "heard by this end's own clock, whatever was said: {mark}"
    );

    let here = json!({"mark": "here", "written": written + 1});
    says(&mut writing, &[saying(HOME, "second", &here)]).await;
    let mark = kept_once_said(&skiff, HOME, "second").await;
    assert_eq!(
        mark.as_ref().map(|mark| &mark["mark"]),
        Some(&json!("here")),
        "the word as it moved: {mark:?}"
    );

    // A word that is no mark costs the record only the mark.
    for (tag, word) in [
        ("third", json!({"mark": "asleep", "written": written})),
        ("fourth", json!({"mark": "here"})),
        ("fifth", json!("here")),
    ] {
        says(&mut writing, &[saying(HOME, tag, &word)]).await;
        assert_eq!(
            kept_once_said(&skiff, HOME, tag).await,
            None,
            "{word} is no mark, and the machine is kept all the same"
        );
    }
}

// Only its maker's, and only over a link a key proved: what any
// other machine says of the person is kept in no record, so a seat
// reads no room's word of where the person is, nor a desk's.
#[tokio::test]
async fn what_any_other_machine_says_of_the_person_is_kept_in_no_record() {
    let said = json!({"mark": "away", "written": 1_796_835_000_000_i64});
    for far in [BY_NO_KEY, DESK, SIBLING] {
        let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
        let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), far).await;
        says(&mut writing, &[saying(far, "marked", &said)]).await;
        assert_eq!(
            kept_once_said(&skiff, far, "marked").await,
            None,
            "{} made nothing here by a key's proof",
            far.machine
        );
    }
}

/// `far`'s machine under the model `tag` as its end says it where
/// its node did not answer: nothing declared, no word that it
/// declares nothing, and no mark.
fn unanswered(far: Far, tag: &str) -> Frame {
    let mut said = serde_json::to_value(saying(far, tag, &Value::Null)).expect("a frame is JSON");
    let machine = said["Machine"].as_object_mut().expect("a machine's words");
    for word in ["declared", "declares_nothing", "here_mark"] {
        machine.remove(word);
    }
    serde_json::from_value(said).expect("a machine as it crosses")
}

// The owner's seat, 10 December 2026 (eb50ded9): an end whose node
// did not answer it in time says its machine as the end measures it,
// which reads no mark. A room that took that as no mark would wipe
// what it held, and none reads as «here» there: while the person is
// away its seats would ask into nothing. So such a word says nothing
// of the mark, and only one the node answered takes it back.
#[tokio::test]
async fn a_word_its_makers_node_did_not_answer_takes_back_no_mark() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let away = json!({"mark": "away", "written": 1_796_835_000_000_i64});
    says(&mut writing, &[saying(HOME, "first", &away)]).await;
    let held = kept_once_said(&skiff, HOME, "first").await;
    assert!(held.is_some(), "the mark its maker said is kept");

    says(&mut writing, &[unanswered(HOME, "second")]).await;
    assert_eq!(
        kept_once_said(&skiff, HOME, "second").await,
        held,
        "a word the node did not answer says nothing of the mark: what was held stands, \
         with when it was heard"
    );

    says(&mut writing, &[saying(HOME, "third", &json!("neither"))]).await;
    assert_eq!(
        kept_once_said(&skiff, HOME, "third").await,
        None,
        "a node that answered and read no word says there is none"
    );
}

// Each word of the maker's machine is stamped with when it was
// heard, so until 10 December 2026 each read as saying more than
// the last written and was written as said: the machines the
// record linked were no longer joined with those said, and a word
// said again unchanged rewrote the whole record (eb50ded9, term 3).
#[tokio::test]
async fn a_mark_said_again_unchanged_moves_only_when_it_was_heard() {
    let (skiff, kept) = (Memory::default(), tempfile::tempdir().expect("a folder"));
    let (_end, _lines, mut writing) = skiff_linking(&skiff, (kept.path(), true), HOME).await;
    let away = json!({"mark": "away", "written": 1_796_835_000_000_i64});
    let Frame::Machine(mut machine) = saying(HOME, "first", &away) else {
        panic!("a machine is said");
    };
    machine.links = vec!["gull".to_owned(), "wren".to_owned()];
    says(&mut writing, &[Frame::Machine(machine.clone())]).await;
    let heard = |mark: Option<Value>| mark.and_then(|mark| mark["heard"].as_i64());
    let first = heard(kept_once_said(&skiff, HOME, "first").await).expect("when it was heard");

    // Long enough that this end's clock reads another millisecond.
    tokio::time::sleep(Duration::from_millis(20)).await;
    machine.links = vec!["wren".to_owned()];
    says(&mut writing, &[Frame::Machine(machine)]).await;
    let tern = |store: &Memory| {
        (store.machines().into_iter())
            .find(|one| one.name == HOME.machine)
            .expect("its maker's machine is kept")
    };
    let heard_again = |store: &Memory| {
        let kept = serde_json::to_value(tern(store)).expect("a machine is JSON");
        heard(kept.get("here_mark").cloned()).is_some_and(|heard| heard > first)
    };
    until(&skiff, heard_again).await;
    assert_eq!(
        tern(&skiff).links,
        ["gull", "wren"],
        "the word is the last written's but for when it was heard, so the machines \
         the record links are joined with those said, as for any word that says no more"
    );
}
