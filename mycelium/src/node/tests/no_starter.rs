//! The tests of what a start's answer says of a start the book names
//! no starter of: an agent's that no session is proved to have asked,
//! told so as the start begins, since no cell ends it after; and no
//! word of it where a proved session or the person asked, where a
//! machine answers a start relayed to it, whose starter its maker's
//! book names, or where the start brings a session its carry's line
//! kept a starter of.

use super::far::{skiff_asking_tern, tern_keeping_what_it_is_asked};
use super::makers::{BESIDE, Keeps, a_machine, booked_last, declaring_none};
use super::*;

// And the starter a carry keeps of a lane the book names none of.
mod relayed_here;
// And what the machine such a lane lands on makes of that starter.
mod left_with;

/// What `skiff`'s node answers a start of `pi` pinned to tern, asked
/// as [`answer_to`] says one is.
async fn begun(skiff: &Shared<Memory>, person: bool, charged: Option<&str>) -> Value {
    let asked = Start {
        work: work(vec![Need::Machine("tern".to_owned())]),
        ..start_of_skiff()
    };
    answer_to(skiff, asked, person, charged).await
}

/// What `skiff`'s node answers `asked`, a start tern takes, asked as
/// an agent's or as the person's where `person`, for the session
/// `charged` its asker was proved as: the start's answer as the
/// socket writes it.
async fn answer_to(
    skiff: &Shared<Memory>,
    asked: Start,
    person: bool,
    charged: Option<&str>,
) -> Value {
    let by = if person {
        By::Person
    } else {
        By::Agent(crate::declared::Kind::None)
    };
    let charged = charged.map(str::to_owned);
    let began = skiff
        .counted((by, charged), asked, 0, Whither::Placed, None)
        .await;
    let Ok(Response::Started(began)) = began else {
        panic!("tern's stand-in answers the start as begun: {began:?}");
    };
    serde_json::to_value(&*began).expect("a start's answer is JSON")
}

/// The cell the newest start's line of the book of starts in `dir`
/// names as having started it, if it names one.
fn started_by_last(dir: &Path) -> Option<Value> {
    named_last(dir, "started_by")
}

/// The cell the newest start's line of the book of starts in `dir`
/// names under `key`, if it names one there.
fn named_last(dir: &Path, key: &str) -> Option<Value> {
    let book = fs::read_to_string(dir.join("starts.jsonl")).expect("the book of its starts");
    let last = starts_said(&book).last().expect("the book holds a start");
    let line: Value = serde_json::from_str(last).expect("a line of the book");
    let named = line.get(key).filter(|cell| !cell.is_null());
    named.cloned()
}

// A road that sprouts each hour from a program no session's claim
// proves: its starts begin, the book names no starter of them, and a
// cell that asks the node to end one after is refused, with nothing
// said at the start. The answer says it then, to whoever asked, so
// the asker knows who ends what it began. An agent proved as a
// session this node doesn't hold is no cell's either.
#[tokio::test]
async fn a_start_no_proved_session_asked_is_answered_as_having_no_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_asking_tern(dir.path(), &store, &["5e55aa01", "5e55aa02"]).await;
    for charged in [None, Some("s-unheld")] {
        let answer = begun(&skiff, false, charged).await;
        assert_eq!(
            (started_by_last(dir.path()), answer.get("no_starter")),
            (None, Some(&json!(true))),
            "an agent's start proved as {charged:?} is booked with no starter and answered so"
        );
    }
}

// The word is said of a start with no starter alone: one a session
// present here asked names that cell, and the person ends whatever
// they began, so neither answer says it.
#[tokio::test]
async fn a_start_a_proved_session_or_the_person_asked_is_answered_with_no_word_of_a_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = skiff_asking_tern(dir.path(), &store, &["5e55aa01", "5e55aa02"]).await;
    let answer = begun(&skiff, false, Some("s-asker")).await;
    assert_eq!(
        (started_by_last(dir.path()), answer.get("no_starter")),
        (Some(json!("KESTRL1")), None),
        "a start the cell present here asked is booked as its and answered with no such word"
    );
    let answer = begun(&skiff, true, None).await;
    assert_eq!(
        answer.get("no_starter"),
        None,
        "the person's start is answered with no such word"
    );
}

// A machine a start is relayed to keeps no starter of it: its
// maker's node, or the node beside that relayed it, proved the asker
// and its book names the cell. So the machine's own answer says
// nothing of a starter, though it takes the start as an agent's and
// books no starter, and the node that counted the start says what
// its own book holds.
#[tokio::test]
async fn a_start_relayed_to_a_machine_is_answered_there_with_no_word_of_a_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (link, fenced) = a_machine(dir.path(), Keeps::AsAWorker, true);
    let relayed = Request::Relayed(crate::wire::RelayedStart {
        from: BESIDE.to_owned(),
        start: declaring_none(&fenced),
        proven: true,
        made: false,
    });
    let Answer::Ok(Response::Started(began)) = answered(&link, Ok(relayed)).await else {
        panic!("a proven relay from the machine beside begins a session");
    };
    let answer = serde_json::to_value(&*began).expect("a start's answer is JSON");
    let (by, from, refused) = booked_last(dir.path());
    assert_eq!(
        (by, from, refused, started_by_last(dir.path())),
        (json!({"Agent": "strict"}), json!(BESIDE), false, None),
        "booked as an agent's start relayed from beside, with no starter"
    );
    assert_eq!(
        answer.get("no_starter"),
        None,
        "a relayed start is answered with no word of a starter: {answer}"
    );
}

// A carry moves a hold and starts none, so the arrival of a session
// whose carry's line kept a starter names that cell in the book,
// whoever asks it. Asked by an agent no session is proved behind, it
// has a starter all the same, and its answer says nothing of having
// none.
#[tokio::test]
async fn an_arrival_whose_carry_kept_a_starter_is_answered_with_no_word_of_a_starter() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = skiff_asking_tern(dir.path(), &store, &[]).await;
    let _relayed = tern_keeping_what_it_is_asked(dir.path());
    skiff.carries = dir.path().join("carries.jsonl");
    let quest = "QEST-20261107-HARBOR";
    let arrival = ordered_start(quest, "s-ferry", ("skiff", "tern"), "to spread load");
    let ordered = crate::carry::ordered_arrival(&arrival.command).expect("an ordered arrival");
    // The one carry this node kept to tern, as that order says it, of
    // a session its book said OSPREY started.
    let (ordered, now) = ((ordered.by, ordered.why), jiff::SignedDuration::ZERO);
    let mut ferrys = carry_line(quest, "s-ferry", "tern", ordered, now);
    ferrys["starter"] = json!("OSPREY");
    fs::write(&skiff.carries, format!("{ferrys}\n")).expect("its carry is kept");
    let answer = answer_to(&skiff, arrival, false, None).await;
    assert_eq!(
        (
            started_by_last(dir.path()),
            named_last(dir.path(), "left_started_by"),
            answer.get("no_starter")
        ),
        (None, Some(json!("OSPREY")), None),
        "booked as no cell's asking, its session left with OSPREY, and answered with no such word"
    );
}
