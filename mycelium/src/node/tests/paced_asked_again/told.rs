//! What whoever ordered a carry is told of a return the limits
//! paced or the person's stop held.
//!
//! Told as the return is held, the telling is held whole; told
//! late, once what held the return is gone, it is held by how it
//! opens. Each says the machine by its name, since whoever reads
//! it may run on another.

use super::super::carry_failed::{QUEST, carried_on};
use super::super::stop_let_go::eases;
use super::*;

/// Why WCJQSG's carry of HARBOR's session fails at its share, in
/// the cases that hold what WCJQSG is then told.
const UNSHARED: &str = "tern hasn't said it holds the done file";

/// What WCJQSG, who ordered the carry of HARBOR's session that
/// failed at its share, is told up to why skiff's node didn't bring
/// the session back.
fn told_until_why() -> String {
    format!(
        "The carry of HARBOR ({QUEST}) to tern that you ordered failed at its share step, \
         and skiff's node carries it no further: {UNSHARED}. Nothing was started on \
         tern, and HARBOR doesn't run again here, on skiff: "
    )
}

/// The one thing skiff's node told WCJQSG.
fn told_whole(skiff: &Shared<Memory>) -> String {
    let said = said_to(skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("whoever ordered the carry is told once: {said:?}");
    };
    told.text.clone()
}

// The limits' refusal ends by telling its asker to tell its
// orchestrator, and the asker of the start that brings a session
// back is the node: told with that ending, whoever was told the
// session rests closed read an order given to nobody they are.
// What they are told is held whole: the refusal with that ending
// off it, then that the node, said by its machine's name since
// whoever is told may stand on another, asks again by itself and
// from which minute: the first whole one at or after an hour from
// when the book was filled, laid here and not read off the node's
// record. The minutes the refusal counts are from when it was
// asked, between the two times read here, and its clock is laid in
// the zone the refusal's maker lays it in, the system's.
// Either of the tellings those two reads allow passes, since the
// refusal reads its own clock and a minute may turn between them.
#[tokio::test]
async fn whoever_ordered_a_carry_is_told_whole_of_a_return_the_limits_paced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    agents_resumed_their_most(&skiff);
    // To the millisecond, as the book keeps a start's time: a finer
    // one a hair past a whole minute would round up a minute late.
    let filled = jiff::Timestamp::now().as_millisecond();
    let filled = jiff::Timestamp::from_millisecond(filled).expect("a time");
    agents_started_their_most_at(&skiff, filled);
    let before = jiff::Timestamp::now();
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    let after = jiff::Timestamp::now();
    let room = filled + jiff::SignedDuration::from_hours(1);
    let minutes = |from: jiff::Timestamp| {
        let left = room.duration_since(from).as_millis();
        u64::try_from(left).unwrap_or(0).div_ceil(60_000)
    };
    let clock = room
        .to_zoned(jiff::tz::TimeZone::system())
        .strftime("%H:%M");
    let up = jiff::TimestampRound::new()
        .smallest(jiff::Unit::Minute)
        .mode(jiff::RoundMode::Ceil);
    let from = room.round(up).expect("a whole minute");
    let from = from.strftime("%H:%MZ");
    let wholes: Vec<String> = (minutes(after)..=minutes(before))
        .map(|minutes| {
            format!(
                "{}agents started {most} sessions through this node in the last hour, and \
                 they start at most {most} an hour; there is room again in {minutes} minutes, \
                 at {clock}, so ask again then. That was said to skiff's node, which asked \
                 the start: it asks it again by itself at its first look from {from} on, so \
                 nothing is asked of whoever reads this.",
                told_until_why(),
                most = starts::NODE_AN_HOUR
            )
        })
        .collect();
    let told = told_whole(&skiff);
    assert!(
        wholes.contains(&told),
        "told whole, the refusal's order to its asker off it: {told}; where one of \
         these was wanted: {wholes:?}"
    );
}

// The same of the person's stop: its refusal ends the same way,
// and the node asks again by itself once the stop is let go.
#[tokio::test]
async fn whoever_ordered_a_carry_is_told_whole_of_a_return_the_persons_stop_held() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    let whole = format!(
        "{}the person stopped agents starting sessions, and only they resume it, with \
         `mycelium starts resume`. That was said to skiff's node, which asked the start: \
         it asks it again by itself at its first look after the person resumes them, so \
         nothing is asked of whoever reads this.",
        told_until_why()
    );
    assert_eq!(told_whole(&skiff), whole, "told whole");
}

// Where whether the person's stop stands can't be told, agents'
// starts are held as the stop holds them, and the node asks the
// start again at its first look once it can tell. That refusal
// ends in no order to its asker, so it was told as it is, and
// whoever read it couldn't tell that anything asks again, nor
// what mends it and where. The book's folder is a file here, so
// nobody can ask after a stop beside it, whoever runs the case;
// the fault is said as the system says it of that very path.
#[tokio::test]
async fn whoever_ordered_a_carry_is_told_whole_of_a_return_held_while_the_stop_cant_be_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    let no_folder = dir.path().join("no-folder");
    fs::write(&no_folder, "").expect("a file where the book's folder would be");
    skiff.starts = Arc::new(starts::Starts::at(no_folder.join("starts")));
    let stop = no_folder.join("starts.stopped");
    let fault = fs::symlink_metadata(&stop).expect_err("no stop can be asked after there");
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    let whole = format!(
        "{}agents' starts are held, since whether the person stopped them can't be told \
         from {}: {fault}. That was said to skiff's node, which asked the start: it asks it \
         again by itself at its first look after it can read that path and finds no stop \
         there. Making the path one skiff's node can read mends it, which is for whoever \
         keeps skiff to do; no call of mycelium's does: {}.",
        told_until_why(),
        stop.display(),
        crate::acts::TELLS
    );
    assert_eq!(told_whole(&skiff), whole, "told whole");
    assert_eq!(
        held_kept(&skiff, began),
        1,
        "and it is kept as owed its start, for the look that can tell to ask"
    );
}

/// Has WCJQSG's carry of HARBOR's session fail at its share on
/// skiff, whose node then does what it does of a failed carry.
async fn share_fails(skiff: &Shared<Memory>, session: &Session, began: jiff::Timestamp) {
    let failing = carry_fails(skiff, (session, began), "WCJQSG", ("share", UNSHARED));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
}

/// What skiff's node tells WCJQSG late of the carry ordered at
/// `began`, once it has brought HARBOR's session back and kept
/// that it told: the opening up to the time its record keeps the
/// carry as failed at, and what follows that time.
async fn told_late(skiff: &Shared<Memory>, dir: &Path, began: jiff::Timestamp) -> (String, String) {
    let telling = Box::pin(told_times(skiff, began, 2));
    let (_given, _let_go) = given_and_held(dir, telling).await;
    let said = said_to(skiff, "WCJQSG");
    let [_, late] = said.as_slice() else {
        panic!("whoever ordered the carry is told a second time, once: {said:?}");
    };
    let (opening, rest) = (late.text.split_once(" failed at "))
        .unwrap_or_else(|| panic!("it says when the carry was kept as failed: {}", late.text));
    let (_at, after) = (rest.split_once(", and "))
        .unwrap_or_else(|| panic!("and what became of what held it: {}", late.text));
    (opening.to_owned(), after.to_owned())
}

// What whoever ordered the carry hears late, once what held the
// return is gone, opens by saying what held it and on which
// machine. Whoever reads it may run on another, where «this
// machine» is its own, so the machine is said by its name. The
// person's stop, let go: the next look of a node started since,
// which knows no failure as its own to tell of, brings the
// session back.
#[tokio::test]
async fn whoever_ordered_a_carry_hears_on_which_machine_the_persons_stop_held_its_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    share_fails(&skiff, &session, began).await;
    skiff.kept_failed = Arc::default();
    skiff.starts.resume().expect("the person lets the stop go");
    skiff.settle_carries();
    let (opening, after) = told_late(&skiff, dir.path(), began).await;
    assert_eq!(
        opening,
        "The person's stop of agents' starts on skiff kept closed the session of a carry its \
         node kept as",
        "it opens by what held the return, and on which machine"
    );
    assert!(
        after.starts_with("is let go now. The carry of HARBOR ("),
        "then that the stop is let go, before what it would have told: {after}"
    );
}

// The same of the limits: the look is handed a time two hours on,
// past the hour they count, and a book that has counted nothing,
// as the node's is by then.
#[tokio::test]
async fn whoever_ordered_a_carry_hears_on_which_machine_the_limits_paced_its_return() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eases(dir.path(), carried_on(dir.path(), "WCJQSG"));
    agents_resumed_their_most(&skiff);
    agents_started_their_most_at(&skiff, jiff::Timestamp::now());
    share_fails(&skiff, &session, began).await;
    skiff.kept_failed = Arc::default();
    skiff.starts = Arc::new(starts::Starts::at(dir.path().join("starts-two-hours-on")));
    skiff.failed_untold_at(jiff::Timestamp::now() + jiff::SignedDuration::from_hours(2));
    let (opening, after) = told_late(&skiff, dir.path(), began).await;
    assert_eq!(
        opening,
        "The limits pacing agents' starts on skiff kept closed the session of a carry its node \
         kept as",
        "it opens by what held the return, and on which machine"
    );
    assert!(
        after.starts_with("have room now. The carry of HARBOR ("),
        "then that the limits have room, before what it would have told: {after}"
    );
}
