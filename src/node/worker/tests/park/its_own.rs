//! Which session a hold's own is, where its program names the
//! command the hold starts next: the one the hold's command names,
//! and where that names none, the seat the node took first there,
//! alone at its look. Any other's naming marks the hold, which is
//! told of no asker from then on.

use std::sync::Arc;

use serde_json::{Value, json};

use super::super::asker::asked;
use super::super::reads::{client_with, room};
use super::super::stands::records;
use super::{booked, of_no_asker, told, vouched};
use crate::node::Shared;
use crate::node::ended::seats;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// A room's node in `dir` whose hold 5e551011 the person's start was
/// booked for, this process below that hold's program, its seats
/// kept in no file and none taken yet.
fn unseated(dir: &std::path::Path) -> Shared<Memory> {
    let mut seat = room(dir, Some("\"fence\""));
    booked(&seat, vouched(), "skiff", "5e551011");
    seat.seats = Arc::new(seats::Seats::keeping_in(None, false));
    seat
}

/// The id of a session begun five seconds before `at`, as pi mints
/// one, `mark` telling it from another's.
fn minted(at: jiff::Timestamp, mark: u8) -> String {
    let began = (at - jiff::SignedDuration::from_secs(5)).as_millisecond();
    crate::fork::new_id(u64::try_from(began).expect("after 1970"), [mark; 10])
}

/// Has `room`'s seats look at `at` and find each of `found`, a
/// session and whether it says a host runs it, present in the hold
/// 5e551011, whose command names no session.
fn looked(room: &Shared<Memory>, found: &[(&str, bool)], at: jiff::Timestamp) {
    let command = ["pi".to_owned()];
    let found: Vec<_> = (found.iter())
        .map(|&(session, hosted)| seats::Found {
            session,
            hold: "5e551011",
            hosted,
            left: false,
            spoke: None,
        })
        .collect();
    let hold = seats::Hold {
        id: "5e551011",
        command: &command,
        since: "2026-12-09T00:00:00Z",
    };
    room.seats.look(&found, &[hold], &[], at).expect("a look");
    for one in found {
        assert!(
            room.seats.sits(one.session, "5e551011"),
            "{} sits in the hold",
            one.session
        );
    }
}

/// The time of a look two minutes ago, and of the one a minute
/// after it.
fn two_looks() -> (jiff::Timestamp, jiff::Timestamp) {
    let first = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(2);
    (first, first + jiff::SignedDuration::from_mins(1))
}

/// What `room`'s hold 5e551011, told who asked its start until
/// then, is told of it once a process below its program named
/// `session` again in pi's bare words.
async fn told_once_named(room: &Shared<Memory>, session: &str) -> Value {
    let before = told(room).await;
    assert_eq!(
        before["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "its first program is told who asked: {before}"
    );
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", session]}});
    let (_, named) = asked(client_with(room, &Holdings::default()), naming).await;
    assert_eq!(
        named,
        json!({"Ok": {"Named": {"held": "5e551011"}}}),
        "{session} is named"
    );
    told(room).await
}

// The council on the change that left a seat's own restart unmarked
// (its round 000105, F1, F5, F10 and F16), and the seat that reads
// risk on the same: a seat is taken of what a presence says, and a
// held program says a presence of any id it likes. So a session it
// minted and said in its hold was seated there at the next look,
// beside the one the hold was started for, and a naming of it
// passed as the hold's own: the hold stayed told who asked, with
// another program in it. Where a hold's command names no session,
// only the seat taken first there is its own.
#[tokio::test]
async fn a_session_seated_after_its_holds_first_is_not_that_holds_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    let (first, next) = two_looks();
    let (its, later) = (minted(first, 1), minted(next, 2));
    looked(&seat, &[(&its, false)], first);
    looked(&seat, &[(&its, false), (&later, false)], next);
    assert_eq!(told_once_named(&seat, &later).await, of_no_asker());
}

// The same finding: a look comes each minute, so one may find two
// sessions said in a hold that had no seat yet, and which of them
// the hold was started for is then nobody's to tell. Neither is
// its own.
#[tokio::test]
async fn sessions_first_seated_in_a_hold_at_one_look_are_neither_that_holds_own() {
    for named in [0, 1] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let seat = unseated(dir.path());
        let (first, _) = two_looks();
        let both = [minted(first, 1), minted(first, 2)];
        looked(&seat, &[(&both[0], false), (&both[1], false)], first);
        assert_eq!(
            told_once_named(&seat, &both[named]).await,
            of_no_asker(),
            "the {named} of the two"
        );
    }
}

// The same round (F11): a hold a host runs conversations in is
// started for none of them, and a conversation is no seat its end
// is the end of. So the first session seated there after one, as
// one a process below the host said, is no session the hold was
// started for either.
#[tokio::test]
async fn a_session_seated_after_a_hosts_conversation_is_not_that_holds_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    let (first, next) = two_looks();
    let (hosts, later) = (minted(first, 1), minted(next, 2));
    looked(&seat, &[(&hosts, true)], first);
    looked(&seat, &[(&hosts, true), (&later, false)], next);
    assert_eq!(told_once_named(&seat, &later).await, of_no_asker());
}

// The same round (F3 and F14): a seat is taken at a look, and a
// look comes each minute, so a seat its harness started again in
// its first minute was no seat yet, and its restart marked its
// hold. The command a harness starts a seat's hold by names its
// session, and the holder keeps it: while the hold is unmarked it
// is its starter's word, and after a naming that marked nothing it
// is that very session's again. So the session that command names
// is the hold's own, whatever is seated.
#[tokio::test]
async fn the_session_its_holds_command_names_is_that_holds_own_before_any_look() {
    let started = json!([
        "env",
        "QUEST_WORKFLOW_AUTOLOAD_ID=QEST-20261209-000001",
        "pi",
        "--model",
        "opus-5",
        "--session-id",
        "01a1"
    ]);
    let named_again = json!(["pi", "--session", "01a1", "--model", "opus-5"]);
    for command in [started, named_again] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let seat = unseated(dir.path());
        records(&seat.held.join("5e551011.json"), "command", command.clone());
        let after = told_once_named(&seat, "01a1").await;
        assert_eq!(
            after["Ok"]["StartedOwn"]["asked"]["from"],
            json!("kestrel"),
            "a hold started by {command} is told who asked still: {after}"
        );
        assert!(
            !seat.is_marked("5e551011"),
            "nor is a hold started by {command} marked"
        );
    }
}

// And the other side of the same: where a hold's command names its
// session, no seat taken there is its own in that session's place,
// though it was the first and alone at its look.
#[tokio::test]
async fn a_hold_whose_command_names_its_session_has_no_other_whatever_was_seated_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    let (first, _) = two_looks();
    let another = minted(first, 1);
    looked(&seat, &[(&another, false)], first);
    let command = json!(["pi", "--session-id", "01a1"]);
    records(&seat.held.join("5e551011.json"), "command", command);
    assert_eq!(told_once_named(&seat, &another).await, of_no_asker());
}

/// Has `room`'s seats look at `at` and find each of `found`, a
/// session, the hold it is present in and whether it says a host
/// runs it, among the fixture's two holds, 5e551011 and b0b0d1ce,
/// started by `commands` in that order.
fn looked_across(
    room: &Shared<Memory>,
    found: &[(&str, &str, bool)],
    commands: [&[&str]; 2],
    at: jiff::Timestamp,
) {
    let commands = commands.map(|command| command.iter().map(|&word| word.to_owned()).collect());
    let commands: [Vec<String>; 2] = commands;
    let found: Vec<_> = (found.iter())
        .map(|&(session, hold, hosted)| seats::Found {
            session,
            hold,
            hosted,
            left: false,
            spoke: None,
        })
        .collect();
    let holds =
        [("5e551011", &commands[0]), ("b0b0d1ce", &commands[1])].map(|(id, command)| seats::Hold {
            id,
            command,
            since: "2026-12-09T00:00:00Z",
        });
    room.seats.look(&found, &holds, &[], at).expect("a look");
    for one in found {
        assert!(
            room.seats.sits(one.session, one.hold),
            "{} sits in {}",
            one.session,
            one.hold
        );
    }
}

/// That `after`, what a hold is told of its start once a session
/// was named in it, still says who asked, and that `room`'s hold
/// 5e551011 is unmarked: the naming was of its own session.
fn still_told(room: &Shared<Memory>, after: &Value, which: &str) {
    assert_eq!(
        after["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "{which}: told who asked still: {after}"
    );
    assert!(!room.is_marked("5e551011"), "{which}: nor is it marked");
}

// The council on the change that held a seat's own session to its
// hold's command (its round 000106, F2, F6, F7 and F14): every case
// of a first seat held only that a later one is no hold's own, which
// a rule that answered none for every hold with two seats passed;
// and in each the seat taken first had the lower id, the order the
// seats are kept in, so a rule that never looked at when each was
// taken passed too. The first seat stays its hold's own once another
// sits beside it, and the later one doesn't, whichever id sorts
// first.
#[tokio::test]
async fn a_holds_first_seat_stays_its_own_beside_a_later_one_whichever_id_sorts_first() {
    for (mark, other) in [(1, 2), (2, 1)] {
        let (first, next) = two_looks();
        // Minted in one millisecond, so the marks alone order the ids.
        let (its, later) = (minted(first, mark), minted(first, other));
        assert_eq!(its < later, mark < other, "the marks order the ids");
        for own in [true, false] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let seat = unseated(dir.path());
            looked(&seat, &[(&its, false)], first);
            looked(&seat, &[(&its, false), (&later, false)], next);
            let which = format!("first marked {mark}, named its own: {own}");
            if own {
                let after = told_once_named(&seat, &its).await;
                still_told(&seat, &after, &which);
            } else {
                let after = told_once_named(&seat, &later).await;
                assert_eq!(after, of_no_asker(), "{which}");
            }
        }
    }
}

// The same round (F8 and F21): the one case of a session seated in
// another hold gave this hold no seat and the other hold's command
// no session, so it passed for the reason a session never seated
// here does, and a rule that read any hold's command would have gone
// unseen. Here this hold has a first seat of its own, and the other
// hold's command names the session seated there: named from this
// hold it is still not this hold's own, whether this hold's command
// names none or its own session.
#[tokio::test]
async fn a_session_another_holds_command_names_is_not_this_holds_own() {
    let (first, _) = two_looks();
    let (its, other) = (minted(first, 1), minted(first, 2));
    let theirs = ["pi", "--session-id", &*other];
    let (none, its_own) = (vec!["pi"], vec!["pi", "--session-id", &*its]);
    for command in [none, its_own] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let seat = unseated(dir.path());
        records(&seat.held.join("5e551011.json"), "command", json!(command));
        records(&seat.held.join("b0b0d1ce.json"), "command", json!(theirs));
        let found = [(&*its, "5e551011", false), (&*other, "b0b0d1ce", false)];
        looked_across(&seat, &found, [&command, &theirs], first);
        assert_eq!(
            told_once_named(&seat, &other).await,
            of_no_asker(),
            "this hold's command is {command:?}"
        );
    }
}

// The same round (F5): a command that names its session inside one
// word, as a shell's `-c` holds a whole line, is read as naming
// none, since a word is never read for the words within it. So that
// session is not the hold's own by its command, and the hold falls
// to its first seat, as a sprout's does. PROTOCOL.md says so.
#[tokio::test]
async fn a_command_that_names_its_session_inside_one_word_names_none() {
    let wrapped = json!(["sh", "-c", "exec pi --session-id 01a1"]);
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    records(&seat.held.join("5e551011.json"), "command", wrapped.clone());
    assert_eq!(
        told_once_named(&seat, "01a1").await,
        of_no_asker(),
        "never seated, and named by no word of the command"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    records(&seat.held.join("5e551011.json"), "command", wrapped);
    let (first, _) = two_looks();
    let its = minted(first, 1);
    looked(&seat, &[(&its, false)], first);
    let after = told_once_named(&seat, &its).await;
    still_told(&seat, &after, "its first seat");
}

// The keeper of these tests, on the same change: the open ends
// PROTOCOL.md says of a first seat stood on no case, so a change
// that closed one, or opened it wider, would have gone unseen. Two
// of them, held as they are: where a hold's first seat was moved to
// another hold, the one seated next is first; and a host's
// conversation seated first that says a host runs it no more is
// taken as a seat.
#[tokio::test]
async fn a_first_seat_moved_away_or_hosted_no_more_leaves_the_open_ends_the_page_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    let (first, next) = two_looks();
    let (its, later) = (minted(first, 1), minted(next, 2));
    looked_across(
        &seat,
        &[(&its, "5e551011", false)],
        [&["pi"], &["pi"]],
        first,
    );
    // A seat moves only where the hold it is found in names it.
    let theirs = ["pi", "--session-id", &*its];
    records(&seat.held.join("b0b0d1ce.json"), "command", json!(theirs));
    let moved = [(&*its, "b0b0d1ce", false), (&*later, "5e551011", false)];
    looked_across(&seat, &moved, [&["pi"], &theirs], next);
    let after = told_once_named(&seat, &later).await;
    still_told(&seat, &after, "the seat taken after the first moved away");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    let hosts = minted(first, 1);
    looked(&seat, &[(&hosts, true)], first);
    looked(&seat, &[(&hosts, false)], next);
    let after = told_once_named(&seat, &hosts).await;
    still_told(&seat, &after, "a conversation that says a host no more");
}

// The council on the change that said each open end of a first
// seat (its round 000110, F8 and F21): the last of them, and how
// long the page says it lasts, stood on no case. A presence a
// program in a hold said under an id of its own making is the
// hold's own where no seat stood there, at the hold's first look
// or at any later one; and once it is, a session seated there
// after it marks the hold by naming itself, the one the hold was
// started for as any other.
#[tokio::test]
async fn a_session_seated_alone_where_no_seat_stood_is_its_holds_own_at_any_look() {
    let (first, next) = two_looks();
    let last = next + jiff::SignedDuration::from_mins(1);
    let (made, later) = (minted(next, 1), minted(last, 2));

    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    looked(&seat, &[], first);
    assert_eq!(seat.seats.first_of("5e551011"), None, "no seat yet");
    looked(&seat, &[(&made, false)], next);
    let after = told_once_named(&seat, &made).await;
    still_told(&seat, &after, "seated alone at the hold's second look");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let seat = unseated(dir.path());
    looked(&seat, &[], first);
    looked(&seat, &[(&made, false)], next);
    looked(&seat, &[(&made, false), (&later, false)], last);
    assert_eq!(told_once_named(&seat, &later).await, of_no_asker());
}
