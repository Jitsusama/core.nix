//! The tests of the two names the person's answer says the machines
//! of their stop under, and why those may be too few: `machines`
//! and `machines_short`, and beside them the pair every build
//! before this one said alone. A node says the same value under
//! both, so a reader that knows either reads it, and reads back the
//! later where an answer holds it and the earlier where it doesn't.
//! The earlier pair goes once every reader reads the later.

use super::carried::{asks_to_carry, carried};
use super::machines_stopped::{
    carries, lists, persons, stand, starts, stopped_with_ours, works_here, wren,
};
use super::*;

/// The two names the answer says its list of machines under, the
/// earlier first.
const LIST: [&str; 2] = ["rooms", "machines"];

/// The two names it says why they may be too few under, the earlier
/// first.
const SHORT: [&str; 2] = ["rooms_short", "machines_short"];

/// What the node answers the person's own login asking `act` of the
/// starts agents ask of it, whole, under every name it says.
pub(super) async fn answered_whole(person: &Shared<Memory>, act: &str) -> Value {
    let asked = json!({"Starts": {"act": act}});
    tokio::time::timeout(PATIENCE, asks_to_carry(person, &asked))
        .await
        .expect("the person is answered in time")
}

/// Holds that `answer`, as a node said it or as it is said again,
/// says under each later name what it says under the earlier beside
/// it, or says neither, and takes the later out: what is left is
/// the answer as every build before this one said it, which the
/// cases of the stop hold whole.
pub(super) fn said_twice(answer: &mut Value) {
    let mut places = ["/Ok/Starts", "/Starts"].into_iter();
    let Some(at) = places.find(|at| answer.pointer(at).is_some()) else {
        return;
    };
    let Some(own) = answer.pointer_mut(at).and_then(Value::as_object_mut) else {
        return;
    };
    for [earlier, later] in [LIST, SHORT] {
        let said = own.remove(later);
        assert_eq!(
            said.as_ref(),
            own.get(earlier),
            "`{later}` says what `{earlier}` says, or neither is said"
        );
    }
}

/// `answer` read as a reader of this build reads it and said again.
fn read_and_said(answer: &Value) -> Value {
    let read: Response = serde_json::from_value(answer.clone()).expect("the answer is read whole");
    serde_json::to_value(&read).expect("it is said again")
}

/// An answer that stops, saying `earlier` under the earlier names
/// and `later` under the later, each a list and the word beside it,
/// and neither name of a pair that is none.
fn naming(earlier: Option<&[Value; 2]>, later: Option<&[Value; 2]>) -> Value {
    let mut answer = json!({"Starts": {"stopped": true, "newest": []}});
    for (at, pair) in [earlier, later].into_iter().enumerate() {
        let Some([list, short]) = pair else { continue };
        answer["Starts"][LIST[at]] = list.clone();
        answer["Starts"][SHORT[at]] = short.clone();
    }
    answer
}

// The machines a stop has to do with are said under the later name
// too, letter for letter what the earlier says: a reader that knows
// the later alone, as one will once the earlier goes, is told each.
#[tokio::test]
async fn the_answer_names_each_machine_under_both_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    let mut link = carried(&shared, &carries()).await;
    assert_eq!(starts(&person, "stop").await, stand(true));
    stopped_with_ours(&mut link, 0).await;
    lists(&person, &wren("stopped")).await;
    let answer = answered_whole(&person, "list").await;
    assert_eq!(
        answer["Ok"]["Starts"][LIST[1]],
        wren("stopped"),
        "the list names wren as stopped under the later name too: {answer}"
    );
}

// Why the names may be too few is said under both names too, and
// under neither where it is not said at all.
#[tokio::test]
async fn the_answer_says_its_names_may_be_too_few_under_both_names() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = works_here(dir.path());
    let person = persons(&shared);
    assert_eq!(
        answered_whole(&person, "list").await,
        stand(false),
        "no stop stands, so nothing is said under either name"
    );
    fs::create_dir(dir.path().join("made.jsonl")).expect("a folder where the book would be");
    let stopped = answered_whole(&person, "stop").await;
    let own = &stopped["Ok"]["Starts"];
    assert_eq!(
        SHORT.map(|name| &own[name]),
        [&json!("book-unread"); 2],
        "a book that can't be read is said under both names: {stopped}"
    );
}

// A node from before the later names says the earlier alone. Read
// here and said again, as a node handing an answer on does, it is
// said under both.
#[test]
fn an_answer_under_the_earlier_names_alone_is_read_and_said_under_both() {
    let said = [wren("stopped"), json!("book-slow")];
    assert_eq!(
        read_and_said(&naming(Some(&said), None)),
        naming(Some(&said), Some(&said)),
        "what the earlier names said is said under the later too"
    );
}

// A node from after the earlier names are gone says the later alone,
// and a reader of this build must not read it as naming no machine.
#[test]
fn an_answer_under_the_later_names_alone_is_read_and_said_under_both() {
    let said = [wren("stopped"), json!("book-slow")];
    assert_eq!(
        read_and_said(&naming(None, Some(&said))),
        naming(Some(&said), Some(&said)),
        "what the later names said is read, and said under the earlier too"
    );
}

// Where an answer says a pair that differ, the later is the one
// read: it is the name that stays.
#[test]
fn an_answer_whose_two_names_differ_is_read_by_the_later() {
    let earlier = [wren("left"), json!("book-torn")];
    let later = [wren("stopped"), json!("book-slow")];
    assert_eq!(
        read_and_said(&naming(Some(&earlier), Some(&later))),
        naming(Some(&later), Some(&later)),
        "the later name's value is said under both"
    );
}
