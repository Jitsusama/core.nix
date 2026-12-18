//! Which session a hold's own is, where its program names the
//! command the hold starts next: the one the hold's command names,
//! and where that names none, the session the node took first there, alone
//! at its look. Any other's naming marks the hold, which is told of no
//! asker from then on.

use std::sync::Arc;

use serde_json::{Value, json};

use super::super::asker::asked;
use super::super::presence;
use super::super::reads::{client_with, worker_machine};
use super::super::stands::records;
use super::{booked, of_no_asker, told, vouched};
use crate::node::Shared;
use crate::node::ended::sessions_held;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

mod lands_parked;

/// A room's node in `dir` whose hold 5e551011 the person's start was
/// booked for, this process below that hold's program, its seats
/// kept in no file and none taken yet.
fn unheld(dir: &std::path::Path) -> Shared<Memory> {
    let mut session = worker_machine(dir, Some("\"fence\""));
    booked(&session, vouched(), "skiff", "5e551011");
    session.in_holds = Arc::new(sessions_held::SessionsHeld::keeping_in(None, false));
    session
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
fn looked(machine: &Shared<Memory>, found: &[(&str, bool)], at: jiff::Timestamp) {
    let command = ["pi".to_owned()];
    let found: Vec<_> = (found.iter())
        .map(|&(session, hosted)| sessions_held::Found {
            session,
            hold: "5e551011",
            hosted,
            left: false,
            spoke: None,
        })
        .collect();
    let hold = sessions_held::Hold {
        id: "5e551011",
        command: &command,
        since: "2026-12-09T00:00:00Z",
    };
    machine
        .in_holds
        .look(&found, &[hold], &[], at)
        .expect("a look");
    for one in found {
        assert!(
            machine.in_holds.sits(one.session, "5e551011"),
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

/// What `machine`'s hold 5e551011, told who asked its start until
/// then, is told of it once a process below its program named
/// `session` again in pi's bare words.
async fn told_once_named(machine: &Shared<Memory>, session: &str) -> Value {
    let before = told(machine).await;
    assert_eq!(
        before["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "its first program is told who asked: {before}"
    );
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", session]}});
    let (_, named) = asked(client_with(machine, &Holdings::default()), naming).await;
    assert_eq!(
        named,
        json!({"Ok": {"Named": {"held": "5e551011"}}}),
        "{session} is named"
    );
    told(machine).await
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
async fn a_session_held_after_its_holds_first_is_not_that_holds_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = started_by(dir.path(), None);
    let (first, next) = two_looks();
    let (its, later) = (minted(first, 1), minted(next, 2));
    looked(&session, &[(&its, false)], first);
    looked(&session, &[(&its, false), (&later, false)], next);
    assert_eq!(told_once_named(&session, &later).await, of_no_asker());
}

// The lead's ruling of 11 December 2026: that nobody attends a hold
// is no word of who asked its start, and a naming gives the hold
// nobody to put anything to. So a hold marked as above is told of
// no asker and is still told that nobody attends it.
#[tokio::test]
async fn a_hold_told_of_no_asker_is_still_told_nobody_attends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut session = worker_machine(dir.path(), Some("\"fence\""));
    let mut line = vouched();
    line["unattended"] = json!(true);
    booked(&session, line, "skiff", "5e551011");
    session.in_holds = Arc::new(sessions_held::SessionsHeld::keeping_in(None, false));
    let (first, next) = two_looks();
    let (its, later) = (minted(first, 1), minted(next, 2));
    looked(&session, &[(&its, false)], first);
    looked(&session, &[(&its, false), (&later, false)], next);
    let mut marked = of_no_asker();
    marked["Ok"]["StartedOwn"]["unattended"] = json!(true);
    assert_eq!(
        told_once_named(&session, &later).await,
        marked,
        "a marked hold is told of no asker, and that nobody attends it still"
    );
}

// The same finding: a look comes each minute, so one may find two
// sessions said in a hold that had no session yet, and which of them the
// hold was started for is then nobody's to tell. Neither is its own.
#[tokio::test]
async fn sessions_first_held_in_a_hold_at_one_look_are_neither_that_holds_own() {
    for named in [0, 1] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let session = unheld(dir.path());
        let (first, _) = two_looks();
        let both = [minted(first, 1), minted(first, 2)];
        looked(&session, &[(&both[0], false), (&both[1], false)], first);
        assert_eq!(
            told_once_named(&session, &both[named]).await,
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
async fn a_session_held_after_a_hosts_conversation_is_not_that_holds_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    let (first, next) = two_looks();
    let (hosts, later) = (minted(first, 1), minted(next, 2));
    looked(&session, &[(&hosts, true)], first);
    looked(&session, &[(&hosts, true), (&later, false)], next);
    assert_eq!(told_once_named(&session, &later).await, of_no_asker());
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
        let session = unheld(dir.path());
        records(
            &session.held.join("5e551011.json"),
            "command",
            command.clone(),
        );
        let after = told_once_named(&session, "01a1").await;
        assert_eq!(
            after["Ok"]["StartedOwn"]["asked"]["from"],
            json!("kestrel"),
            "a hold started by {command} is told who asked still: {after}"
        );
        assert!(
            !session.is_marked("5e551011"),
            "nor is a hold started by {command} marked"
        );
    }
}

// And the other side of the same: where a hold's command names its
// session, no session taken there is its own in that session's place,
// though it was the first and alone at its look.
#[tokio::test]
async fn a_hold_whose_command_names_its_session_has_no_other_whatever_was_held_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    let (first, _) = two_looks();
    let another = minted(first, 1);
    looked(&session, &[(&another, false)], first);
    let command = json!(["pi", "--session-id", "01a1"]);
    records(&session.held.join("5e551011.json"), "command", command);
    assert_eq!(told_once_named(&session, &another).await, of_no_asker());
}

/// Has `machine`'s seats look at `at` and find each of `found`, a
/// session, the hold it is present in and whether it says a host
/// runs it, among the fixture's two holds, 5e551011 and b0b0d1ce,
/// started by `commands` in that order.
fn looked_across(
    machine: &Shared<Memory>,
    found: &[(&str, &str, bool)],
    commands: [&[&str]; 2],
    at: jiff::Timestamp,
) {
    let commands = commands.map(|command| command.iter().map(|&word| word.to_owned()).collect());
    let commands: [Vec<String>; 2] = commands;
    let found: Vec<_> = (found.iter())
        .map(|&(session, hold, hosted)| sessions_held::Found {
            session,
            hold,
            hosted,
            left: false,
            spoke: None,
        })
        .collect();
    let holds = [("5e551011", &commands[0]), ("b0b0d1ce", &commands[1])].map(|(id, command)| {
        sessions_held::Hold {
            id,
            command,
            since: "2026-12-09T00:00:00Z",
        }
    });
    machine
        .in_holds
        .look(&found, &holds, &[], at)
        .expect("a look");
    for one in found {
        assert!(
            machine.in_holds.sits(one.session, one.hold),
            "{} sits in {}",
            one.session,
            one.hold
        );
    }
}

/// That `after`, what a hold is told of its start once a session
/// was named in it, still says who asked, and that `machine`'s hold
/// 5e551011 is unmarked: the naming was of its own session.
fn still_told(machine: &Shared<Memory>, after: &Value, which: &str) {
    assert_eq!(
        after["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "{which}: told who asked still: {after}"
    );
    assert!(!machine.is_marked("5e551011"), "{which}: nor is it marked");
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
async fn a_holds_first_session_stays_its_own_beside_a_later_one_whichever_id_sorts_first() {
    for (mark, other) in [(1, 2), (2, 1)] {
        let (first, next) = two_looks();
        // Minted in one millisecond, so the marks alone order the ids.
        let (its, later) = (minted(first, mark), minted(first, other));
        assert_eq!(its < later, mark < other, "the marks order the ids");
        for own in [true, false] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let session = unheld(dir.path());
            looked(&session, &[(&its, false)], first);
            looked(&session, &[(&its, false), (&later, false)], next);
            let which = format!("first marked {mark}, named its own: {own}");
            if own {
                let after = told_once_named(&session, &its).await;
                still_told(&session, &after, &which);
            } else {
                let after = told_once_named(&session, &later).await;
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
        let session = unheld(dir.path());
        records(
            &session.held.join("5e551011.json"),
            "command",
            json!(command),
        );
        records(
            &session.held.join("b0b0d1ce.json"),
            "command",
            json!(theirs),
        );
        let found = [(&*its, "5e551011", false), (&*other, "b0b0d1ce", false)];
        looked_across(&session, &found, [&command, &theirs], first);
        assert_eq!(
            told_once_named(&session, &other).await,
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
    let session = unheld(dir.path());
    records(
        &session.held.join("5e551011.json"),
        "command",
        wrapped.clone(),
    );
    assert_eq!(
        told_once_named(&session, "01a1").await,
        of_no_asker(),
        "never seated, and named by no word of the command"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    records(&session.held.join("5e551011.json"), "command", wrapped);
    let (first, _) = two_looks();
    let its = minted(first, 1);
    looked(&session, &[(&its, false)], first);
    let after = told_once_named(&session, &its).await;
    still_told(&session, &after, "its first seat");
}

// The keeper of these tests, on the same change: the open ends
// PROTOCOL.md says of a first session stood on no case, so a change that
// closed one, or opened it wider, would have gone unseen. Two of them, held
// as they are: where a hold's first session was moved to another hold, the
// one seated next is first; and a host's conversation seated first that
// says a host runs it no more is taken as a session.
#[tokio::test]
async fn a_first_session_moved_away_or_hosted_no_more_leaves_the_open_ends_the_page_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    let (first, next) = two_looks();
    let (its, later) = (minted(first, 1), minted(next, 2));
    looked_across(
        &session,
        &[(&its, "5e551011", false)],
        [&["pi"], &["pi"]],
        first,
    );
    // A session moves only where the hold it is found in names it.
    let theirs = ["pi", "--session-id", &*its];
    records(
        &session.held.join("b0b0d1ce.json"),
        "command",
        json!(theirs),
    );
    let moved = [(&*its, "b0b0d1ce", false), (&*later, "5e551011", false)];
    looked_across(&session, &moved, [&["pi"], &theirs], next);
    let after = told_once_named(&session, &later).await;
    still_told(
        &session,
        &after,
        "the seat taken after the first moved away",
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    let hosts = minted(first, 1);
    looked(&session, &[(&hosts, true)], first);
    looked(&session, &[(&hosts, false)], next);
    let after = told_once_named(&session, &hosts).await;
    still_told(&session, &after, "a conversation that says a host no more");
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
async fn a_session_held_alone_where_no_session_stood_is_its_holds_own_at_any_look() {
    let (first, next) = two_looks();
    let last = next + jiff::SignedDuration::from_mins(1);
    let (made, later) = (minted(next, 1), minted(last, 2));

    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    looked(&session, &[], first);
    assert_eq!(session.in_holds.first_of("5e551011"), None, "no seat yet");
    looked(&session, &[(&made, false)], next);
    let after = told_once_named(&session, &made).await;
    still_told(&session, &after, "seated alone at the hold's second look");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    looked(&session, &[], first);
    looked(&session, &[(&made, false)], next);
    looked(&session, &[(&made, false), (&later, false)], last);
    assert_eq!(told_once_named(&session, &later).await, of_no_asker());
}

/// Whether `machine`'s hold 5e551011 is told of no asker and marked,
/// once a process below its program named `session`: the naming
/// was of no session of its own.
async fn marks_its_hold(machine: &Shared<Memory>, session: &str) -> bool {
    let after = told_once_named(machine, session).await;
    after == of_no_asker() && machine.is_marked("5e551011")
}

// The keeper of these tests and the council on the change that said
// a first seat's open ends in one sense (its round 000112, F1 and
// F4): the case of a seat taken alone at a later look named the
// later session alone, and held the mark by what the hold was told
// alone. The seat taken alone at the hold's second look stays its
// own once another sits beside it, and the later one marks the hold.
#[tokio::test]
async fn a_session_taken_alone_at_a_later_look_stays_its_holds_own_beside_one_after_it() {
    let (first, next) = two_looks();
    let last = next + jiff::SignedDuration::from_mins(1);
    let (made, later) = (minted(next, 1), minted(last, 2));
    for own in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let session = unheld(dir.path());
        looked(&session, &[], first);
        looked(&session, &[(&made, false)], next);
        looked(&session, &[(&made, false), (&later, false)], last);
        if own {
            let after = told_once_named(&session, &made).await;
            still_told(&session, &after, "the seat taken alone at the second look");
        } else {
            assert!(marks_its_hold(&session, &later).await, "the one after it");
        }
    }
}

// The same round (F4): «whichever it is» stood on no case of two
// seated at one look with a third after them. The two leave the
// hold no session of its own, and a third seated a look later is
// none either: the pair stands before it.
#[tokio::test]
async fn a_session_held_after_two_taken_at_one_look_is_not_that_holds_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = unheld(dir.path());
    let (first, next) = two_looks();
    let (pair, third) = ([minted(first, 1), minted(first, 2)], minted(next, 3));
    looked(&session, &[(&pair[0], false), (&pair[1], false)], first);
    let all = [(&*pair[0], false), (&*pair[1], false), (&*third, false)];
    looked(&session, &all, next);
    assert_eq!(session.in_holds.first_of("5e551011"), None, "no first seat");
    assert!(marks_its_hold(&session, &third).await);
}

// The council on the change that held a first seat to the look that
// took it (its round 000108, F3, F8 and F23): seats are told apart
// by the moment of the look that took each, so two looks of one
// moment, each seating one, leave the hold no session of its own,
// the first as the second. An open end PROTOCOL.md says, held as it
// is: it costs the session the hold was started for its asker.
#[tokio::test]
async fn sessions_held_at_two_looks_of_one_moment_are_neither_that_holds_own() {
    for named in [0, 1] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let session = unheld(dir.path());
        let (first, _) = two_looks();
        let both = [minted(first, 1), minted(first, 2)];
        looked(&session, &[(&both[0], false)], first);
        looked(&session, &[(&both[0], false), (&both[1], false)], first);
        assert!(marks_its_hold(&session, &both[named]).await, "the {named}");
    }
}

// The same rounds (000108 F3, 000112 F6) and the keeper of these
// tests: «a clock set back makes a later seat the first» stood on
// no case. Held as the open end it is: a seat taken at a look whose
// clock reads a minute before the look that took the hold's first
// is the hold's own from then on, and the one seated before it
// marks the hold by naming itself.
#[tokio::test]
async fn a_session_taken_at_a_look_whose_clock_was_set_back_is_its_holds_first() {
    let (back, first) = two_looks();
    let (its, later) = (minted(first, 1), minted(back, 2));
    for own in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let session = unheld(dir.path());
        looked(&session, &[(&its, false)], first);
        looked(&session, &[(&its, false), (&later, false)], back);
        if own {
            assert!(marks_its_hold(&session, &its).await, "the one seated first");
        } else {
            let after = told_once_named(&session, &later).await;
            still_told(&session, &after, "the one seated at the look set back");
        }
    }
}

// The same round (000112 F3) and the keeper of these tests: the end
// that costs a session its asker stood on a command that named it
// inside one word alone. A session present in a hold whose command
// names none, and never seated there, since the node first saw it
// long after it began, marks its hold by naming itself; so does one
// named before any look.
#[tokio::test]
async fn a_session_present_and_never_held_marks_a_hold_whose_command_names_none() {
    let (first, _) = two_looks();
    let old = minted(first - jiff::SignedDuration::from_hours(1), 1);

    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = unheld(dir.path());
    let command = ["pi".to_owned()];
    let found = sessions_held::Found {
        session: &old,
        hold: "5e551011",
        hosted: false,
        left: false,
        spoke: None,
    };
    let hold = sessions_held::Hold {
        id: "5e551011",
        command: &command,
        since: "2026-12-09T00:00:00Z",
    };
    machine
        .in_holds
        .look(&[found], &[hold], &[], first)
        .expect("a look");
    assert!(
        !machine.in_holds.sits(&old, "5e551011"),
        "present, and no seat"
    );
    assert!(
        marks_its_hold(&machine, &old).await,
        "present and never seated"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = unheld(dir.path());
    assert!(marks_its_hold(&machine, &old).await, "before any look");
}

// A sprout's pi makes its own id, so its hold's command names none,
// and it names itself again as its first run starts: inside the
// minute before the node's next look. Held as its hold's own only
// at a look, it marked the hold it was started for, which was told
// of no asker from then on, so a harness named a sprout's first pi
// nothing, and one started again came back on a new record. The
// node keeps its presence on this socket, in the hold its process
// runs in, before it can name anything: it is that hold's from then.
#[tokio::test]
async fn a_session_present_as_it_begins_is_its_holds_own_before_any_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = unheld(dir.path());
    let its = minted(jiff::Timestamp::now(), 1);
    let said = json!({"Presence": {"presence": presence(&its, "7WRKR1")}});
    let (_present, kept) = asked(client_with(&machine, &Holdings::default()), said).await;
    assert_eq!(kept, json!({"Ok": "Present"}), "its presence is kept");
    let after = told_once_named(&machine, &its).await;
    still_told(&machine, &after, "present as it begins, with no look yet");
    assert_eq!(
        machine.in_holds.first_of("5e551011").as_deref(),
        Some(&*its),
        "and it is the hold's first"
    );
}

// A pi can't tell a node that takes a session at its presence from
// one before it, which marks the hold for good on a naming inside
// the first minute, so its harness named a sprout's first pi
// nothing on either. The record a hold's process reads of its own
// hold says the session the node holds as that hold's own, beside
// what its holder keeps, and says no such word while it holds none.
#[tokio::test]
async fn a_holds_own_record_says_the_session_its_node_holds_as_its_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = unheld(dir.path());
    let record = json!({"HeldOwn": {}});
    let client = client_with(&machine, &Holdings::default());
    let (_, before) = asked(client, record.clone()).await;
    let said = before.pointer("/Ok/HeldOwn").and_then(Value::as_object);
    assert!(
        said.is_some_and(|said| said.contains_key("id") && !said.contains_key("own_session")),
        "its record, and no session held yet: {before}"
    );
    let its = minted(jiff::Timestamp::now(), 1);
    let present = json!({"Presence": {"presence": presence(&its, "7WRKR1")}});
    let (_present, kept) = asked(client_with(&machine, &Holdings::default()), present).await;
    assert_eq!(kept, json!({"Ok": "Present"}), "its presence is kept");
    let (_, after) = asked(client_with(&machine, &Holdings::default()), record).await;
    assert_eq!(
        after.pointer("/Ok/HeldOwn/own_session"),
        Some(&json!(its)),
        "the session held as its own: {after}"
    );
}

// What a presence takes is held to what a look takes of one seen
// as it begins. A session the node first sees long after its id
// says it began is no hold's by its presence, and one present
// after the hold's first is not that hold's own: each marks the
// hold by naming itself, as it did before a presence took any.
#[tokio::test]
async fn a_presence_takes_no_session_begun_long_before_nor_one_after_its_holds_first() {
    let now = jiff::Timestamp::now();
    let kept = |machine: &Shared<Memory>, session: &str, address: &str| {
        let said = json!({"Presence": {"presence": presence(session, address)}});
        asked(client_with(machine, &Holdings::default()), said)
    };

    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = unheld(dir.path());
    let old = minted(now - jiff::SignedDuration::from_hours(1), 1);
    let (_present, said) = kept(&machine, &old, "7WRKR1").await;
    assert_eq!(said, json!({"Ok": "Present"}), "its presence is kept");
    assert!(marks_its_hold(&machine, &old).await, "begun long before");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = unheld(dir.path());
    let (its, later) = (minted(now, 1), minted(now, 2));
    let (_first, said) = kept(&machine, &its, "7WRKR1").await;
    assert_eq!(said, json!({"Ok": "Present"}), "the first is kept");
    let (_second, said) = kept(&machine, &later, "7WRKR2").await;
    assert_eq!(said, json!({"Ok": "Present"}), "and the one after it");
    assert!(marks_its_hold(&machine, &later).await, "after the first");
}

// The same round (000112 F5 and F11): «at any look» rested on seats
// kept in no file, so nothing held that a first seat is the hold's
// own still for the node started after the one that took it. Here
// the seats are kept in a file, and a node that reads them holds
// the first seat as its hold's own, and one seated after it as not.
#[tokio::test]
async fn a_holds_first_session_is_its_own_for_the_node_started_after_the_one_that_took_it() {
    let (first, next) = two_looks();
    let (its, later) = (minted(first, 1), minted(next, 2));
    for own in [true, false] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut session = unheld(dir.path());
        let file = dir.path().join("sessions-held");
        session.in_holds = Arc::new(sessions_held::SessionsHeld::keeping_in(
            Some(file.clone()),
            false,
        ));
        looked(&session, &[(&its, false)], first);
        session.in_holds =
            Arc::new(sessions_held::SessionsHeld::kept_in(file).expect("the seats are read"));
        assert!(session.in_holds.sits(&its, "5e551011"), "the seat is kept");
        looked(&session, &[(&its, false), (&later, false)], next);
        if own {
            let after = told_once_named(&session, &its).await;
            still_told(&session, &after, "the first seat, read by the node after");
        } else {
            assert!(marks_its_hold(&session, &later).await, "the one after it");
        }
    }
}

// The same round (000108 F3): a command that names two sessions
// stood on no case. Each it names is the hold's own, whatever is
// seated: the command is its starter's word, and no word of it is
// taken over another.
#[tokio::test]
async fn each_session_a_holds_command_names_is_that_holds_own() {
    let command = json!(["pi", "--session-id", "01a1", "--session", "01a2"]);
    for named in ["01a1", "01a2"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let session = unheld(dir.path());
        records(
            &session.held.join("5e551011.json"),
            "command",
            command.clone(),
        );
        let after = told_once_named(&session, named).await;
        still_told(&session, &after, named);
    }
}

/// The path pi writes the record of the session `id` at, under a
/// folder it names for where that session began.
fn record_of(id: &str) -> String {
    format!("/home/kite/.pi/agent/sessions/--s-t--/2026-12-09T00-00-00-000Z_{id}.jsonl")
}

/// The node [`unheld`] lays under `dir`, its hold 5e551011
/// keeping `command` where one is given, as the hold of a start by
/// that command does.
fn started_by(dir: &std::path::Path, command: Option<Value>) -> Shared<Memory> {
    let skiff = unheld(dir);
    if let Some(command) = command {
        records(&skiff.held.join("5e551011.json"), "command", command);
    }
    skiff
}

// A session whose record lies under another folder than its hold
// begins in is named again by that record's whole path, and a path
// was named for no hold at all. It is weighed as the id its file's
// name ends in: the hold's own session named so marks nothing,
// whether the hold's command names it by its id, by that path, or
// names none and the node took it first there. A hold begun by the
// path owns the bare id too, so a session started again once by its
// path and then by its id keeps its asker.
#[tokio::test]
async fn a_holds_own_session_named_by_its_records_path_marks_nothing() {
    let by_id = json!(["pi", "--session-id", "01a1"]);
    let by_path = json!(["pi", "--session", record_of("01a1")]);
    for (command, named) in [
        (by_id.clone(), record_of("01a1")),
        (by_id, "/s/01a1.jsonl".to_owned()),
        (by_path.clone(), record_of("01a1")),
        (by_path, "01a1".to_owned()),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let skiff = started_by(dir.path(), Some(command.clone()));
        let after = told_once_named(&skiff, &named).await;
        let which = format!("started by {command}, named {named}");
        still_told(&skiff, &after, &which);
    }
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = started_by(dir.path(), None);
    let (first, _) = two_looks();
    let its = minted(first, 1);
    looked(&skiff, &[(&its, false)], first);
    let after = told_once_named(&skiff, &record_of(&its)).await;
    still_told(&skiff, &after, "the session the node took first there");
}

// And a path is no way round the mark: one whose name ends in
// another session's id, or in the letters of the hold's own with no
// `_` before them, or opens with them, is the record of no session
// of the hold's, so its naming marks the hold as any other's does.
#[tokio::test]
async fn a_records_path_of_no_session_of_the_holds_marks_it() {
    for named in [&*record_of("01a2"), "/s/x01a1.jsonl", "/s/01a1_x.jsonl"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let command = json!(["pi", "--session-id", "01a1"]);
        let skiff = started_by(dir.path(), Some(command));
        assert!(marks_its_hold(&skiff, named).await, "{named}");
    }
}
