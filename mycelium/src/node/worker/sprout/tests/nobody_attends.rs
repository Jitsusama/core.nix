//! What a sprout says of who attends its lane, as the worker socket
//! takes it: the start it makes says nobody does only where its asker
//! said so, below its own hold as on a worker beside.

use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::*;

/// A sprout of the words `hello`, named as `named` names it, that
/// says nobody attends its lane where `said_so`.
fn sprout_saying(mut named: Value, said_so: bool) -> Value {
    named["words"] = json!(["hello"]);
    if said_so {
        named["unattended"] = json!(true);
    }
    named
}

// The lead's ruling of 12 December 2026: a cell that starts a lane to
// work with nobody watching says so as it asks, and the lane's start
// carries the word to the node that keeps its session. A sprout that
// says nothing makes a start that says nothing, so every node from
// before the word reads it as it always did.
#[tokio::test]
async fn a_sprout_beside_says_nobody_attends_its_lane_on_the_start_it_asks_and_only_then() {
    for (said_so, kept) in [(true, Some(json!(true))), (false, None)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (machine, _given, _book) = skiff_beside_machines(dir.path());
        let tern = machine.asks.starting_as("tern", "7e7e7e7e");
        let asked = sprout_saying(json!({"on": "tern", "zone": "areas/rows"}), said_so);

        let began = sprouts(&machine, asked.clone()).await;

        assert!(
            began.is_ok(),
            "the sprout {asked} begins on tern: {began:?}"
        );
        let starts = tern.lock().expect("what tern was asked").clone();
        let [start] = starts.as_slice() else {
            panic!("tern is asked one start: {starts:?}");
        };
        let start = serde_json::to_value(start).expect("a start is JSON");
        assert_eq!(
            start.get("unattended"),
            kept.as_ref(),
            "the start tern is asked of the sprout {asked}: {start}"
        );
    }
}

// Below its asker's hold the lane begins here, and this node's book
// keeps the word of its start, where the lane's session reads it.
#[tokio::test]
async fn a_sprout_below_its_hold_is_booked_as_one_nobody_attends_only_where_it_said_so() {
    for (said_so, kept) in [(true, Some(json!(true))), (false, None)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (machine, _given, _) = a_machine(dir.path(), "skiff");
        let book = dir.path().join("mycelium").join("starts.jsonl");
        let asked = sprout_saying(json!({}), said_so);

        let began = sprouts(&machine, asked.clone()).await;

        assert!(began.is_ok(), "the sprout {asked} begins here: {began:?}");
        let kept_here = fs::read_to_string(&book).expect("a book");
        let newest = kept_here.lines().last().expect("a start is booked");
        let booked: Value = serde_json::from_str(newest).expect("a line of the book is JSON");
        assert_eq!(
            booked.get("unattended"),
            kept.as_ref(),
            "the line booked of the sprout {asked}: {booked}"
        );
    }
}

// A rehearsal makes its own hypha, so a sprout that says the word
// and names the hypha its lane works, with or without a gift of it,
// or an id for its hypha to be made under, starts nothing and is
// told which it is: its asks would be kept from the person, and no
// node can tell an id nobody made from one that stands.
#[tokio::test]
async fn a_sprout_that_says_it_is_a_rehearsal_and_names_a_hypha_starts_nothing() {
    let hypha = "QEST-20261107-HARBOR";
    let works = "names the hypha its session works";
    let cases = [
        (json!({"quest": hypha}), works),
        (json!({"quest": hypha, "give": true}), works),
        (json!({"quest_as": hypha}), "names an id for its hypha"),
    ];
    for (mut asked, is) in cases {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (machine, given, _) = a_machine(dir.path(), "skiff");
        (asked["words"], asked["rehearsal"]) = (json!(["hello"]), json!(true));
        let began = sprouts(&machine, asked.clone()).await;
        assert!(
            began.as_ref().is_err_and(|why| why.contains(is)),
            "the sprout {asked} is refused as one that {is}: {began:?}"
        );
        assert!(!given.exists(), "and no holder was begun for {asked}");
    }
}

// The word that a lane is a rehearsal rides the sprout as the word
// that nobody attends it does: said, the start a worker beside is
// asked says it and the book keeps it of a lane below; unsaid,
// neither says anything of it.
#[tokio::test]
async fn a_sprout_says_its_lane_is_a_rehearsal_beside_and_below_only_where_it_said_so() {
    let word = "rehearsal";
    for said_so in [true, false] {
        let kept = said_so.then_some(json!(true));
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (machine, _given, _book) = skiff_beside_machines(dir.path());
        let tern = machine.asks.starting_as("tern", "7e7e7e7e");
        let mut beside = json!({"on": "tern", "zone": "areas/rows", "words": ["hello"]});
        let mut below = json!({"words": ["hello"]});
        if said_so {
            (beside[word], below[word]) = (json!(true), json!(true));
        }
        let began = sprouts(&machine, beside.clone()).await;
        assert!(began.is_ok(), "the sprout {beside} begins: {began:?}");
        let starts = tern.lock().expect("what tern was asked").clone();
        let asked: Vec<Value> = starts.iter().map(|start| json!(start)).collect();
        let said: Vec<Option<&Value>> = asked.iter().map(|start| start.get(word)).collect();
        assert_eq!(
            said,
            [kept.as_ref()],
            "the one start tern is asked of the sprout {beside}: {asked:?}"
        );

        let under = tempfile::tempdir().expect("a second temporary folder");
        let (machine, _given, _) = a_machine(under.path(), "skiff");
        let began = sprouts(&machine, below.clone()).await;
        assert!(began.is_ok(), "the sprout {below} begins here: {began:?}");
        let book = under.path().join("mycelium").join("starts.jsonl");
        let lines = fs::read_to_string(&book).expect("a book");
        let newest = lines.lines().last().expect("a start is booked");
        let booked: Value = serde_json::from_str(newest).expect("a line of the book is JSON");
        assert_eq!(
            booked.get(word),
            kept.as_ref(),
            "the line booked of the sprout {below}: {booked}"
        );
    }
}
