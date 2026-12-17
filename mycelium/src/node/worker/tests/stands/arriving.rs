//! A carried session's arrival presents while the machine it left is
//! still heard to say it. That machine let the session go as it
//! ordered the arrival, and its word of that crosses the links after
//! the start it relayed, so a program that presents inside those
//! seconds found its own names held against it by the presence of
//! the machine it came from: the node refused them, the session gave
//! its names up, and its peers could reach it by none of them until
//! it offered them again a minute on.
//!
//! What lets such a presence go is read from the node's own keeping
//! alone, and each case past the first holds one part of that
//! reading: the hold's command, the book's line of its start, and
//! which machine and which session the presence heard is of.

use serde_json::json;

use super::kept::rests;
use super::{P4343, connects, presence, records, runs_below};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// The quest the session of these cases is carried in.
const QUEST: &str = "QEST-20261106-KP0L6A";

/// The command of the arrival of `session` on the machine of
/// `shared`, carried from `from`, as a carry asks it.
fn arrival(shared: &Shared<Memory>, session: &str, from: &str) -> Vec<String> {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let command = crate::carry::arriving(QUEST, from, &shared.machine, &one, None).command;
    let read = crate::carry::arrives(&command).map(|one| (one.from, one.session));
    assert_eq!(
        read,
        Some((from, session)),
        "the command reads as an arrival"
    );
    command
}

/// Has the hold 5e551011 of `shared`, which this process runs in,
/// keep `command`, and the book of starts a line of an agent's start
/// that landed in it here: relayed from the machine `relayed` names,
/// where it names one, over a link a key proved, with whether that
/// machine's node said it kept the carry the start is the arrival of.
fn holds(shared: &Shared<Memory>, command: &[String], relayed: Option<(&str, bool)>) {
    let hold = shared.held.join("5e551011.json");
    rests(&hold, false);
    records(&hold, "command", json!(command));
    let at = jiff::Timestamp::now().as_millisecond();
    let mut line = json!({"at": at, "by": {"Agent": "fence"}, "owner": "OWN001"});
    if let Some((from, kept)) = relayed {
        line["relayed_from"] = json!(from);
        line["relay_proven"] = json!(true);
        line["arrival_kept"] = json!(kept);
    }
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start's line");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = (shared.machine.clone(), "5e551011".to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

/// Whether a connection from this process is taken as it presents
/// session 05f6 by the address 3WRKR5, or why not, and which
/// machine the store then keeps that session as another's on, if
/// any.
fn presents(shared: &Shared<Memory>) -> (Result<(), String>, Option<String>) {
    let holdings = Holdings::default();
    let arriving = connects(shared, &holdings, Some(500));
    let answer = arriving.be(presence("05f6", "3WRKR5"));
    let kept = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    (answer.map(drop), kept.and_then(|one| one.elsewhere))
}

/// What the node says as it refuses the address 3WRKR5.
fn refused() -> Result<(), String> {
    Err("3WRKR5 is a session living or parked here or elsewhere, so a worker can't be it".into())
}

/// Has the store of `shared` hear `machine` say `session`, by the
/// address 3WRKR5.
fn heard(shared: &Shared<Memory>, session: &str, machine: &str) {
    let said = presence(session, "3WRKR5");
    shared.store.start_elsewhere(session, machine, said);
}

// The last word the machine left sends of the session may still be
// crossing as the arrival presents. Heard after, it is refused as
// the word of a machine the session isn't on, and takes back
// neither the session nor its names: the arrival says them again.
#[tokio::test]
async fn a_word_the_machine_left_says_after_takes_nothing_back_from_the_arrival() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f6", "brig"),
        Some(("brig", true)),
    );
    heard(&shared, "05f6", "brig");
    let holdings = Holdings::default();
    let arriving = connects(&shared, &holdings, Some(500));
    let first = arriving.be(presence("05f6", "3WRKR5"));
    assert!(first.is_ok(), "it is present by its name: {first:?}");

    let late = (shared.store).put_presence("05f6", "brig", &presence("05f6", "3WRKR5"));

    assert!(late.is_err(), "the late word is refused: {late:?}");
    let kept = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    let elsewhere = kept.and_then(|one| one.elsewhere);
    assert_eq!(elsewhere, None, "the session is this machine's still");
    let again = arriving.be(presence("05f6", "3WRKR5"));
    assert!(again.is_ok(), "and it says its names again: {again:?}");
}

// The machine a session left ordered its arrival here, and this
// node started the hold the arrival runs in on that machine's own
// relay, which a link's key proved, its node saying it kept the
// carry. The presence that machine is still heard to say is of the
// very session that arrives, so it is let go: the arrival is present
// by its address at its first word, and the store keeps the session
// as this machine's.
#[tokio::test]
async fn an_arrival_takes_its_names_while_the_machine_it_left_is_still_heard_to_say_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f6", "brig"),
        Some(("brig", true)),
    );
    heard(&shared, "05f6", "brig");

    let (answer, elsewhere) = presents(&shared);

    assert!(answer.is_ok(), "it is present by its name: {answer:?}");
    assert_eq!(elsewhere, None, "and the session is this machine's");
}

// Whoever asks a start chooses its command, so a start shaped as an
// arrival, relayed from a machine over a link a key proved, may be
// an agent's own asking there of a session that machine still runs.
// Only that machine's node saying it kept the carry gives the
// session up, and here it said no such thing.
#[tokio::test]
async fn an_arrival_whose_relayer_kept_no_carry_of_it_is_refused_the_names_that_machine_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f6", "brig"),
        Some(("brig", false)),
    );
    heard(&shared, "05f6", "brig");

    let (answer, elsewhere) = presents(&shared);

    assert_eq!(answer, refused(), "it is refused as it was");
    assert_eq!(elsewhere.as_deref(), Some("brig"), "and brig's word stands");
}

// The command is the asker's words, so the machine it names is let
// go of nothing unless the book says that machine relayed the start.
#[tokio::test]
async fn an_arrival_another_machine_relayed_is_refused_the_names_the_one_it_names_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f6", "brig"),
        Some(("tern", true)),
    );
    heard(&shared, "05f6", "brig");

    let (answer, elsewhere) = presents(&shared);

    assert_eq!(answer, refused(), "it is refused as it was");
    assert_eq!(elsewhere.as_deref(), Some("brig"), "and brig's word stands");
}

// A machine that relayed an arrival gave up the session it carried
// from itself, and no session it carried for another machine.
#[tokio::test]
async fn an_arrival_from_one_machine_is_refused_the_names_its_relayer_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f6", "brig"),
        Some(("tern", true)),
    );
    heard(&shared, "05f6", "tern");

    let (answer, elsewhere) = presents(&shared);

    assert_eq!(answer, refused(), "it is refused as it was");
    assert_eq!(elsewhere.as_deref(), Some("tern"), "and tern's word stands");
}

// A start a machine relayed that is no arrival carried nothing from
// it, so a session presenting in its hold takes nothing of that
// machine's.
#[tokio::test]
async fn a_start_that_is_no_arrival_is_refused_the_names_its_relayer_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    let command = ["pi".to_owned(), "--session".to_owned(), "05f6".to_owned()];
    holds(&shared, &command, Some(("brig", true)));
    heard(&shared, "05f6", "brig");

    let (answer, elsewhere) = presents(&shared);

    assert_eq!(answer, refused(), "it is refused as it was");
    assert_eq!(elsewhere.as_deref(), Some("brig"), "and brig's word stands");
}

// The hold is the arrival of one session, and a program in it that
// presents another takes nothing: the machine gave up the session
// its arrival names.
#[tokio::test]
async fn an_arrival_of_one_session_is_refused_the_names_of_another_that_machine_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f7", "brig"),
        Some(("brig", true)),
    );
    heard(&shared, "05f6", "brig");

    let (answer, elsewhere) = presents(&shared);

    assert_eq!(answer, refused(), "it is refused as it was");
    assert_eq!(elsewhere.as_deref(), Some("brig"), "and brig's word stands");
}

// The arrival is its hold's: a program below another hold, or below
// none, that presents the session the arrival names takes nothing.
#[tokio::test]
async fn a_program_outside_the_arrivals_hold_is_refused_the_names_that_machine_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f6", "brig"),
        Some(("brig", true)),
    );
    heard(&shared, "05f6", "brig");
    runs_below(dir.path(), P4343);

    let (answer, elsewhere) = presents(&shared);

    assert_eq!(answer, refused(), "it is refused as it was");
    assert_eq!(elsewhere.as_deref(), Some("brig"), "and brig's word stands");
}

// Only the arriving session's own presence is let go: a name another
// session answers to on the machine it left is that session's still,
// that machine heard to say both.
#[tokio::test]
async fn an_arrival_is_refused_a_name_another_session_answers_to_where_it_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::restarts::machine(dir.path());
    holds(
        &shared,
        &arrival(&shared, "05f6", "brig"),
        Some(("brig", true)),
    );
    heard(&shared, "05f6", "brig");
    heard(&shared, "06a1", "brig");

    let (answer, _) = presents(&shared);

    assert_eq!(answer, refused(), "it is refused as it was");
    let stands = (shared.store.presences().iter()).any(|one| one.session == "06a1");
    assert!(stands, "and the other session's presence stands");
}
