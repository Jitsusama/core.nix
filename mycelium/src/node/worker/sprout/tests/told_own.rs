//! The edges of what a cell is told of the lanes it sprouted
//! (`sprouted_own.rs` holds the body of it): which holds the book
//! names are lanes at all, which of two under one id, what is told
//! of a lane nothing can be read of, how long an end this node
//! relayed keeps a lane out, and that the read writes nothing. Each
//! time here is handed, and no case waits on a clock.

use super::super::lanes::{Looks, ended};
use super::beside::{lane_present, skiff_beside_machines};
use super::ends_with::{AT, lane};
use super::sprouted_own::{answers_each, lanes, sprouts_on_tern, told};
use super::*;
use crate::node::Shared;
use crate::node::ended::lost::{Telling, relayed_in};

/// An hour, in the milliseconds the book dates a start in.
const HOUR: i64 = 3_600_000;

/// Books in `skiff`, as asked at `at`, a start the cell `by` sprouted
/// from hold 5e551011 that landed on `machine` as `held`.
fn booked(skiff: &Shared<Memory>, (machine, held): (&str, &str), by: &str, at: i64) {
    let line = json!({"at": at, "by": {"Agent": "strict"}, "started_by": by,
                      "sprouted_from": "5e551011"});
    let kept: crate::node::starts::Kept =
        serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = skiff.starts.admit(kept).expect("it may start");
    let landed = Ok((machine.to_owned(), held.to_owned()));
    skiff.starts.keep(admitted, landed, 0);
}

/// A lane on `machine` held as `held`, as a cell is told one with no
/// address.
fn unaddressed(machine: &str, held: &str) -> Value {
    json!({"machine": machine, "held": held})
}

/// What a node started in `dir` now keeps of lost lanes, having
/// noted before it began, at `noted`, that tern answered an end of
/// 7e7e7e7e it relayed, where a time is handed.
fn keeping(dir: &Path, noted: Option<jiff::Timestamp>) -> Arc<Telling> {
    let relayed = relayed_in(&dir.join("lost-asked.jsonl"), jiff::Timestamp::now());
    if let Some(at) = noted {
        (relayed.noted("tern", "7e7e7e7e", at)).expect("the end is kept");
    }
    let told = crate::node::idle::Told::keeping_in(dir.join("lost-told.jsonl"));
    Arc::new(Telling::keeping(told, relayed))
}

// Our council 000049, F7: a hold's id is letters and digits alone,
// and one the book holds that is none names no lane: it is told to
// nobody, and no path is made of it to look for its end.
#[tokio::test]
async fn a_hold_the_book_names_by_what_is_no_id_is_told_as_no_lane() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    booked(&skiff, ("tern", "7e7e/../7e"), "4UHC5Q", AT);
    booked(&skiff, ("tern", "9a9a9a9a"), "4UHC5Q", AT);

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([unaddressed("tern", "9a9a9a9a")])),
        "the lane whose hold is an id, and not the one whose is a path"
    );
}

// F10: of two holds the book keeps under one id, the one begun last
// is the lane, whichever machine it is on. The case beside this one
// shows tern's begun last, by the clock as it ran; here each start
// is dated by hand, and each machine's is the later in turn.
#[tokio::test]
async fn of_two_lanes_held_by_one_id_the_later_dated_is_told_on_either_machine() {
    for (terns, wanted) in [
        (
            AT + HOUR,
            json!({"machine": "tern", "held": "7e7e7e7e", "address": "T7E7E7"}),
        ),
        (AT - HOUR, unaddressed("skiff", "7e7e7e7e")),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _given, _book) = skiff_beside_machines(dir.path());
        // Skiff's is dated `AT`.
        lane(&skiff, "7e7e7e7e", "5e551011");
        booked(&skiff, ("tern", "7e7e7e7e"), "4UHC5Q", terns);

        assert_eq!(
            told(&skiff).await,
            lanes(&json!([wanted])),
            "the one dated later alone, tern's being dated {terns} and skiff's {AT}"
        );
    }
}

// F11: a machine beside says nothing over a link of a lane that
// ended there with no end asked through this node, so a lane beside
// in whose hold no session is listed is told still, with no address,
// and so is one whose one session there has ended.
#[tokio::test]
async fn a_lane_beside_with_no_session_listed_or_none_living_is_told_with_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    booked(&skiff, ("tern", "9a9a9a9a"), "4UHC5Q", AT);
    booked(&skiff, ("tern", "9b9b9b9b"), "4UHC5Q", AT);
    lane_present(&skiff.store, "tern", "9b9b9b9b", true);
    skiff.read_sessions();

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([
            unaddressed("tern", "9a9a9a9a"),
            unaddressed("tern", "9b9b9b9b")
        ])),
        "the lane no session is listed in, then the one whose session is parked"
    );
}

// F11: a lane held here whose record and socket can't be looked
// for, as where a file lies in place of the folder of held sessions,
// which no account can search, is taken to live, so its cell is
// told of it and an end asked of it says what stands.
#[test]
fn a_lane_here_that_cant_be_looked_for_is_taken_to_live() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    fs::create_dir(&held).expect("a folder of held sessions");
    let looks = Looks {
        machine: "skiff".to_owned(),
        held: held.clone(),
        lost: keeping(dir.path(), None),
    };
    assert!(
        ended(&looks, "skiff", "c7c7c7c7"),
        "a lane nothing of which lies in a folder that is searched has ended"
    );

    fs::remove_dir(&held).expect("the folder taken away");
    fs::write(&held, "").expect("a file in its place");
    let unsearched = crate::hold::lies(&held, "c7c7c7c7").is_err();
    assert!(unsearched, "what lies under a file can't be looked for");
    assert!(
        !ended(&looks, "skiff", "c7c7c7c7"),
        "one that can't be looked for is taken to live"
    );
}

// F12: an address is said in capitals and the book keeps what it was
// handed, so the starter it names is the asking cell whatever case
// its letters are in.
#[tokio::test]
async fn a_lane_the_book_names_its_starter_of_in_small_letters_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    booked(&skiff, ("tern", "9a9a9a9a"), "4uhc5q", AT);
    booked(&skiff, ("tern", "9c9c9c9c"), "5uhc5q", AT);

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([unaddressed("tern", "9a9a9a9a")])),
        "the lane its own address started in small letters, and not another cell's"
    );
}

// F13: the read writes nothing: the book it reads is as it was, and
// the node's log gains no line, for an answer and for a refusal.
#[tokio::test]
async fn a_read_of_its_lanes_writes_nothing_in_the_book_or_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, book) = skiff_beside_machines(dir.path());
    sprouts_on_tern(&skiff).await;
    lane(&skiff, "c1c1c1c1", "5e551011");
    let written = fs::read(&book).expect("the book of starts");
    let said = crate::lines::said();

    let answered = told(&skiff).await;
    let named = json!({"SproutedOwn": {"held": "c1c1c1c1"}});
    let refused = answers_each(&skiff, &[&named]).await;

    assert_eq!(
        answered
            .pointer("/Ok/SproutedOwn/lanes")
            .and_then(Value::as_array)
            .map(Vec::len),
        Some(2),
        "both its lanes are told: {answered}"
    );
    assert!(
        matches!(refused.as_slice(), [one] if one.get("Err").is_some()),
        "a read that names a hold is refused: {refused:?}"
    );
    assert_eq!(
        fs::read(&book).expect("the book of starts"),
        written,
        "neither wrote in the book of starts"
    );
    assert_eq!(crate::lines::said(), said, "nor said a line in the log");
}

// U30BT9 01fdfc55: this node keeps an end it relayed for two days,
// by this machine's clock, and a lane beside is told no more only
// while it keeps one. So a lane whose end its machine answered is
// told again once two days have passed, if the book names it still.
#[tokio::test]
async fn a_lane_beside_whose_end_was_relayed_is_told_again_two_days_on() {
    let hours = jiff::SignedDuration::from_hours;
    for (ago, wanted) in [
        (hours(47), json!([])),
        (
            hours(49),
            json!([{"machine": "tern", "held": "7e7e7e7e", "address": "T7E7E7"}]),
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
        // An end tern answered, noted as relayed that long ago.
        skiff.lost = keeping(dir.path(), Some(jiff::Timestamp::now() - ago));
        booked(&skiff, ("tern", "7e7e7e7e"), "4UHC5Q", AT);

        assert_eq!(
            told(&skiff).await,
            lanes(&wanted),
            "its end relayed {ago:?} ago"
        );
    }
}

// The same bound holds what is said of an end that went to the link
// unanswered: the lane is told with when its end was asked for two
// days, and after them as any lane no end was asked of.
#[tokio::test]
async fn a_lane_beside_whose_end_went_unanswered_is_told_plainly_two_days_on() {
    let hours = jiff::SignedDuration::from_hours;
    for ago in [hours(47), hours(49)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (mut skiff, _given, _book) = skiff_beside_machines(dir.path());
        skiff.lost = keeping(dir.path(), None);
        booked(&skiff, ("tern", "7e7e7e7e"), "4UHC5Q", AT);
        let asked = jiff::Timestamp::now() - ago;
        skiff.lost.asked_end("tern", "7e7e7e7e", asked);

        let mut wanted = json!({"machine": "tern", "held": "7e7e7e7e", "address": "T7E7E7"});
        if ago < hours(48) {
            wanted["end_asked"] = json!(asked);
        }
        assert_eq!(
            told(&skiff).await,
            lanes(&json!([wanted])),
            "its end asked {ago:?} ago and never answered"
        );
    }
}

// The lanes are told in the order of their machines and then of
// their holds, whatever order the book keeps their starts in.
#[tokio::test]
async fn the_lanes_are_told_by_machine_and_then_by_hold_whatever_order_they_began_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_beside_machines(dir.path());
    for (machine, held) in [
        ("wren", "3e3e3e3e"),
        ("tern", "9c9c9c9c"),
        ("tern", "9a9a9a9a"),
    ] {
        booked(&skiff, (machine, held), "4UHC5Q", AT);
    }
    lane(&skiff, "c1c1c1c1", "5e551011");

    assert_eq!(
        told(&skiff).await,
        lanes(&json!([
            unaddressed("skiff", "c1c1c1c1"),
            unaddressed("tern", "9a9a9a9a"),
            unaddressed("tern", "9c9c9c9c"),
            {"machine": "wren", "held": "3e3e3e3e", "address": "W3E3E3"},
        ])),
        "skiff's, then tern's two by their holds, then wren's"
    );
}
