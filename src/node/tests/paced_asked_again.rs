//! The tests of a session whose carry failed and whose return here
//! the limits pacing agents refused too: past the returns a node
//! leaves uncounted an hour its own return of a session counts as
//! new work, and where agents had started their most it was paced
//! and its session left closed, with nothing asking again. Its
//! record now keeps that the carry is owed that start and when the
//! limits said there is room, and the first look at or after then
//! asks it again.

use super::carry_failed::{carry_fails, given_and_held, said_to, told_kept};
use super::stop_let_go::{eased, paced_at_its_start, told_times};
use super::*;

/// Has agents bring back, within the hour, as many sessions through
/// skiff's node as it leaves uncounted an hour, each begun to
/// nothing, so the next it brings back counts as new work.
fn agents_resumed_their_most(skiff: &Shared<Memory>) {
    let at = jiff::Timestamp::now().as_millisecond();
    let by = By::Agent(crate::declared::Kind::Fence);
    for nth in 0..starts::RESUMED_AN_HOUR {
        let asked = starts::Kept {
            resumes: Some(format!("s-oar-{nth}")),
            ..starts::Kept::asked(at, by, &start_of_skiff())
        };
        let admitted = (skiff.starts.admit(asked)).expect("each is left uncounted");
        let began_nothing = Err("it began nothing".to_owned());
        skiff.starts.keep(admitted, began_nothing, 0);
    }
}

/// When there is room for the start the failed carry of HARBOR's
/// session ordered at `began` is owed here, as each line of skiff's
/// record that says the limits paced it says, in the record's order.
fn rooms_kept(skiff: &Shared<Memory>, began: jiff::Timestamp) -> Vec<jiff::Timestamp> {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["paced"] == json!(format!("s-harbour:{began}")))
        .map(|line| {
            let room = line["room"].as_str().expect("it says when there is room");
            room.parse().expect("as a time")
        })
        .collect()
}

/// Waits until skiff's record says `times` that the failed carry of
/// HARBOR's session ordered at `began` is owed a start the limits
/// paced.
async fn paced_times(skiff: &Shared<Memory>, began: jiff::Timestamp, times: usize) {
    while rooms_kept(skiff, began).len() < times {
        // The record is a file the node's own task writes: looked
        // at again shortly, under the bound its caller sets.
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// Skiff once its carry of HARBOR's session, made to ease its
/// machine, failed at a start the limits paced, with agents having
/// brought back their most this hour too, so its own return of the
/// session was paced as well; and when that carry was ordered.
async fn return_paced(dir: &Path) -> (Shared<Memory>, jiff::Timestamp) {
    let (skiff, session, began) = eased(dir);
    agents_resumed_their_most(&skiff);
    let why = paced_at_its_start(&skiff).await;
    let failing = carry_fails(&skiff, (&session, began), "node@skiff", ("start", &why));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    (skiff, began)
}

/// The one time skiff's record says there is room for the start
/// that carry is owed.
fn room_kept(skiff: &Shared<Memory>, began: jiff::Timestamp) -> jiff::Timestamp {
    let rooms = rooms_kept(skiff, began);
    let [room] = rooms.as_slice() else {
        panic!("its record keeps once that its session is owed a start here: {rooms:?}");
    };
    *room
}

// A lead's order of 11 December 2026: past the returns a node
// leaves uncounted an hour, its own return of a session whose
// carry failed is new work, and one the limits then paced was told
// of and left closed for good. It is kept as owed that start, with
// the whole minute the limits said they would let it, which lies
// within the hour they count.
#[tokio::test]
async fn a_return_the_limits_paced_is_kept_as_owed_with_when_there_is_room() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = jiff::Timestamp::now();
    let (skiff, began) = Box::pin(return_paced(dir.path())).await;
    let after = jiff::Timestamp::now();
    assert!(
        !dir.path().join("given").exists(),
        "the limits stand, so no holder is given anything"
    );
    assert_eq!(
        told_kept(&skiff, began),
        1,
        "whoever answers for it is told once that it failed"
    );
    let room = room_kept(&skiff, began);
    assert!(room > before, "there is room only later: {room}");
    assert!(
        room.duration_since(after) <= jiff::SignedDuration::from_mins(61),
        "within the hour the limits count from the last start they counted, which was \
         booked before {after}, to the minute: {room}"
    );
    assert_eq!(
        room.as_millisecond() % 60_000,
        0,
        "said as a whole minute, so a look asks of it once a minute at most: {room}"
    );
}

// The same order: a look before the limits said there is room asks
// nothing of the session and tells nobody again, though it is a
// millisecond before; the look at that time brings the
// session back as its carry's failing would have, by this run of
// the node or by one started since, and asks it to go on. The
// looks are handed their time, and the hour the limits count is
// passed by a book that has counted nothing, as the node's is by
// then.
#[tokio::test]
async fn a_look_before_there_is_room_asks_nothing_and_the_look_at_it_brings_it_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    // A node started since knows no failure as its own to tell of.
    skiff.kept_failed = Arc::default();
    let early = room - jiff::SignedDuration::from_millis(1);
    skiff.failed_untold_at(early);
    skiff.failed_untold_at(early);
    assert!(
        !dir.path().join("given").exists(),
        "a look a millisecond before there is room starts nothing"
    );
    assert_eq!(told_kept(&skiff, began), 1, "and tells nobody again");
    assert_eq!(
        rooms_kept(&skiff, began),
        [room],
        "and keeps nothing more of it"
    );
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-an-hour-on")));
    skiff.failed_untold_at(room);
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once to go on: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    assert!(
        asked
            .text
            .contains("You run again here, on skiff, from your log"),
        "{}",
        asked.text
    );
    assert_eq!(
        (told_kept(&skiff, began), rooms_kept(&skiff, began)),
        (2, vec![room]),
        "the record keeps that it was done, and that it is owed no more"
    );
}

// The same order, where the limits still stand at the look that
// asks again: the start is paced once more, so the carry is kept
// as owed again, with when there is room by then, and nobody is
// told of it a second time. Whoever answers for it heard once that
// its node asks again by itself.
#[tokio::test]
async fn a_return_paced_again_as_it_is_asked_is_kept_owed_again_and_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = Box::pin(return_paced(dir.path())).await;
    let room = room_kept(&skiff, began);
    skiff.failed_untold_at(room);
    tokio::time::timeout(PATIENCE, paced_times(&skiff, began, 2))
        .await
        .expect("it is kept as owed a start once more");
    assert!(
        !dir.path().join("given").exists(),
        "the limits stand still, so no holder is given anything"
    );
    assert_eq!(
        told_kept(&skiff, began),
        1,
        "nobody is told of it a second time"
    );
    let rooms = rooms_kept(&skiff, began);
    assert!(
        rooms[1] >= room,
        "with when there is room as the limits say it then: {rooms:?}"
    );
}
