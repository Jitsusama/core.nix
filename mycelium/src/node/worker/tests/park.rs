//! A hold marked parked through the worker socket, by the session that
//! runs in it: the node writes the mark, in a folder of holds that is
//! its alone, for the hold the kernel shows its asker below. And who
//! started that hold, as its node's book of starts says, asked by
//! that session and answered of the same hold. And the record its
//! holder keeps of that hold, read by that session and no other's.

mod asking;
mod fed;
mod its_own;
mod names_nothing;
mod steers;
mod surface;
mod timed;
mod unattended;

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::sync::Arc;

use serde_json::{Value, json};

use super::super::super::Shared;
use super::super::Holdings;
use super::asker::{asked, present};
use super::leases::refuses;
use super::reads::{client_with, started, worker_below, worker_machine};
use crate::node::ended::sessions_held;
use crate::node::starts::Kept;
use crate::store::memory::Memory;

/// What a refusal says of a process that isn't the one that connected.
const TAKEN: &str = "can't be told from one that took its number since";

// 9R6RA6's finding f263790d, 5 December: a holder tells its program
// `MYCELIUM_PARKED`, a path in the node's folder of holds, which no
// session's account may write on a room. So a room's seat that quit to
// park couldn't say so, and the signal that ended a quit that hung
// ended its hold. The node writes the mark for it.
#[tokio::test]
async fn a_machines_session_marks_its_hold_parked_through_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let held = dir.path().join("held");
    let mark = crate::hold::parked(&held, "5e551011");
    let others = crate::hold::parked(&held, "b0b0d1ce");
    let parking = json!({"ParkOwn": {}});

    let first = client_with(&machine, &Holdings::default());
    let (_, parked) = asked(first, parking.clone()).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "its own hold is marked");
    let written = fs::read(&mark).expect("the mark its holder reads");
    assert!(written.is_empty(), "empty, as a program writes it");
    let mode = fs::metadata(&mark).expect("the mark").permissions().mode();
    assert_eq!(mode & 0o077, 0, "and the node's alone");
    assert!(!others.exists(), "no other hold is marked");

    // Asked again while the mark stands, it is answered the same, and
    // of its asker's own hold whatever the ask goes on to say.
    let naming = json!({"ParkOwn": {"held": "b0b0d1ce"}});
    let (_, parked) = asked(client_with(&machine, &Holdings::default()), naming).await;
    assert_eq!(
        parked,
        json!({"Ok": "Parked"}),
        "a mark that stands is left"
    );
    assert!(mark.exists() && !others.exists(), "its own, and no other's");

    // A session asks on the connection that holds its presence, which goes
    // on after. Its holder took the mark away as the run ended.
    fs::remove_file(&mark).expect("the mark is taken away");
    let session = present(&machine, &Holdings::default(), "01c3").await;
    let (session, parked) = asked(session, parking.clone()).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "asked after a presence");
    assert!(mark.exists(), "it is marked again");
    let (_, tidies) = asked(session, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");

    // What can't be a mark is said, never taken as written: a holder
    // counts none it can't take away, as a folder there.
    fs::remove_file(&mark).expect("the mark is taken away");
    fs::create_dir(&mark).expect("a folder stands in its place");
    let (_, refused) = asked(client_with(&machine, &Holdings::default()), parking).await;
    assert!(
        refuses(&refused, "5e551011 couldn't be marked parked: "),
        "no mark is written: {refused}"
    );
}

// The hold is the one the kernel shows the asker below, so a process
// below none marks none.
#[tokio::test]
async fn a_process_in_no_hold_marks_none_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_below(dir.path(), None, None);
    let held = dir.path().join("held");
    let (_, refused) = asked(
        client_with(&machine, &Holdings::default()),
        json!({"ParkOwn": {}}),
    )
    .await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );
    for id in ["5e551011", "b0b0d1ce"] {
        assert!(
            !crate::hold::parked(&held, id).exists(),
            "{id} isn't marked"
        );
    }
}

// A process's number is taken again once it ends, and the one that
// took it may run in another hold: it marks none as the asker's, on a
// connection of its own or on one that holds a presence.
#[tokio::test]
async fn a_process_that_took_an_askers_number_marks_no_hold_parked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let mark = crate::hold::parked(&dir.path().join("held"), "5e551011");
    let client = client_with(&machine, &Holdings::default());
    // The node has read who connected once its task waits on a line,
    // which one yield runs it to on this runtime's one thread.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"ParkOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    let session = present(&machine, &Holdings::default(), "01c3").await;
    started(dir.path(), 502);
    let (_, refused) = asked(session, json!({"ParkOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process holds the presence by then: {refused}"
    );
    assert!(!mark.exists(), "and the hold isn't marked");
}

/// When the starts below were asked, in milliseconds since the epoch.
const AT: i64 = 1_795_000_000_000;

/// Keeps `line` in `room`'s book as a start that went ahead on
/// `machine`, held there as `held`.
fn booked(shared: &Shared<Memory>, line: Value, machine: &str, held: &str) {
    let kept: Kept = serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = shared.starts.admit(kept).expect("it may start");
    let landed = Ok((machine.to_owned(), held.to_owned()));
    shared.starts.keep(admitted, landed, 0);
}

/// What `machine` answers a connection that asks who started its hold.
async fn told(machine: &Shared<Memory>) -> Value {
    let client = client_with(machine, &Holdings::default());
    asked(client, json!({"StartedOwn": {}})).await.1
}

// A harness cell's ask, 7 December: a room's session can't open its
// node's own socket, and what it is told as it starts is its starter's
// to say, so it had nobody to ask who started the hold it runs in. The
// node answers from its book, of the hold the kernel shows.
#[tokio::test]
async fn a_machines_session_is_told_which_cell_its_nodes_book_says_started_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let unknown = json!({"Ok": {"StartedOwn": {"held": "5e551011", "by": "unknown"}}});
    assert_eq!(
        told(&machine).await,
        unknown,
        "the book holds no start of it"
    );

    // A start another machine holds under its id says nothing of it,
    // nor does one this machine holds under another id.
    let by_osprey = json!({"at": AT, "by": {"Agent": "strict"}, "started_by": "OSPREY"});
    booked(&machine, by_osprey.clone(), "tern", "5e551011");
    booked(&machine, by_osprey.clone(), "skiff", "b0b0d1ce");
    assert_eq!(told(&machine).await, unknown, "neither is its own start");

    // A cell's sprout here: the cell the book counted it toward.
    let mut sprout = by_osprey;
    sprout["sprouted_from"] = json!("b0b0d1ce");
    booked(&machine, sprout, "skiff", "5e551011");
    let by_cell = |cell: &str, at: i64| {
        json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": {"cell": cell},
            "at": at,
        }}})
    };
    assert_eq!(
        told(&machine).await,
        by_cell("OSPREY", AT),
        "as the book says"
    );

    // The newest start under its id is the one it runs in, and one
    // relayed here says the machine that relayed it.
    let relayed = json!({
        "at": AT + 5,
        "by": {"Agent": "fence"},
        "started_by": "HERON1",
        "relayed_from": "kestrel",
    });
    booked(&machine, relayed, "skiff", "5e551011");
    let mut by_heron = by_cell("HERON1", AT + 5);
    by_heron["Ok"]["StartedOwn"]["relayed_from"] = json!("kestrel");
    assert_eq!(told(&machine).await, by_heron, "the newest, and its relay");

    // Asked on the connection that holds its presence, which goes on.
    let session = present(&machine, &Holdings::default(), "01c3").await;
    let (session, after) = asked(session, json!({"StartedOwn": {"held": "b0b0d1ce"}})).await;
    assert_eq!(after, by_heron, "its own hold's, whatever the ask says");
    let (_, tidies) = asked(session, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");
}

// The desk's ruling, 7 December: only a node on a machine of the
// person's own judges that the person asked, and a room's node
// never says it of an ask made on itself. A relaying node doesn't yet
// say who asked it in words this node may believe, so a start the book
// keeps as the person's is answered as unknown, relayed or not, and so
// is an agent's that no cell's session claimed.
#[tokio::test]
async fn a_machines_node_says_of_no_start_that_the_person_asked_it() {
    let persons = json!({"at": AT, "by": "Person", "started_by": null});
    let mut relayed = persons.clone();
    relayed["relayed_from"] = json!("kestrel");
    let mut claimed = relayed.clone();
    claimed["started_by"] = json!("OSPREY");
    let unclaimed = json!({"at": AT, "by": {"Agent": "strict"}, "started_by": null});
    for (line, from) in [
        (persons, None),
        (relayed, Some("kestrel")),
        (claimed, Some("kestrel")),
        (unclaimed, None),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), None);
        booked(&machine, line.clone(), "skiff", "5e551011");
        let mut unknown = json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": "unknown",
            "at": AT,
        }}});
        if let Some(from) = from {
            unknown["Ok"]["StartedOwn"]["relayed_from"] = json!(from);
        }
        assert_eq!(told(&machine).await, unknown, "of {line}");
    }
}

// A harness cell's ask, 8 December: the node that counted a start at
// its own socket says who asked it as it relays the start, and a room
// keeps that of its maker's relay alone. A seat is told it as the
// book keeps it, with the machine that said so, beside a `by` that
// says of the person's start what it always did. A line that names no
// machine relaying it tells none, since nobody is left to have said
// so.
#[tokio::test]
async fn a_machines_session_is_told_who_its_makers_node_said_asked_its_start() {
    let asked = json!({"by": "person", "at": AT - 40, "words": "c0".repeat(32)});
    let relayed = json!({
        "at": AT,
        "by": "Person",
        "started_by": null,
        "relayed_from": "kestrel",
        "asked": asked,
    });
    let mut told_asked = asked.clone();
    told_asked["from"] = json!("kestrel");
    let dir = tempfile::tempdir().expect("a temporary folder");
    let relaying = worker_machine(dir.path(), None);
    booked(&relaying, relayed.clone(), "skiff", "5e551011");
    assert_eq!(
        told(&relaying).await,
        json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": "unknown",
            "at": AT,
            "relayed_from": "kestrel",
            "asked": told_asked,
        }}}),
        "who asked, as its maker's node said, and which machine said so"
    );

    let mut unrelayed = relayed;
    unrelayed["relayed_from"] = Value::Null;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let naming_none = worker_machine(dir.path(), None);
    booked(&naming_none, unrelayed, "skiff", "5e551011");
    assert_eq!(
        told(&naming_none).await,
        json!({"Ok": {"StartedOwn": {"held": "5e551011", "by": "unknown", "at": AT}}}),
        "a line naming no machine that relayed it tells of no asker"
    );
}

// The council on the change that told a seat who asked its start (its
// second round, F3): a hold outlives its first program, and a process
// below it may name what the hold starts next, any session's. The
// book writes no line for that program, so the session that came up
// there was told who asked the hold's first start as if it were its
// own. A hold whose program named its next is told of no asker from
// then on, and the rest of what the book keeps of it as before;
// another hold's naming takes nothing from it.
#[tokio::test]
async fn a_session_in_a_hold_that_named_its_next_program_is_told_of_no_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    booked(&session, vouched(), "skiff", "5e551011");
    session.named_own("b0b0d1ce");
    let first = told(&session).await;
    assert_eq!(
        first["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "its first program is told who asked: {first}"
    );
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "01a2-ab"]}});
    let (_, named) = asked(client_with(&session, &Holdings::default()), naming).await;
    assert_eq!(
        named,
        json!({"Ok": {"Named": {"held": "5e551011"}}}),
        "its program names what the hold starts next"
    );
    assert_eq!(
        told(&session).await,
        of_no_asker(),
        "from then on the hold is told of no asker, and the rest as before"
    );
}

/// A start as a worker's book keeps one its maker's node relayed, saying
/// the person asked it.
fn vouched() -> Value {
    let asked = json!({"by": "person", "at": AT - 40, "words": "c0".repeat(32)});
    json!({
        "at": AT,
        "by": "Person",
        "started_by": null,
        "relayed_from": "kestrel",
        "asked": asked,
    })
}

/// What a session in the hold [`vouched`] is booked for is told of its
/// start where it is told of no asker.
fn of_no_asker() -> Value {
    json!({"Ok": {"StartedOwn": {
        "held": "5e551011",
        "by": "unknown",
        "at": AT,
        "relayed_from": "kestrel",
    }}})
}

/// Seats `session` in `machine`'s hold 5e551011, `hosted` or not, as a
/// look does that finds it there while the hold's command names it;
/// its seats are kept in no file from here on, where the fixture's
/// names one that can't be written.
fn sits(machine: &mut Shared<Memory>, session: &str, hosted: bool) {
    machine.in_holds = Arc::new(sessions_held::SessionsHeld::keeping_in(None, false));
    let command = ["pi", "--session", session].map(str::to_owned);
    let found = sessions_held::Found {
        session,
        hold: "5e551011",
        hosted,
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
        .look(&[found], &[hold], &[], jiff::Timestamp::now())
        .expect("a look");
    assert!(
        machine.in_holds.sits(session, "5e551011"),
        "{session} sits in the hold"
    );
}

// The owner's ruling of 9 December 2026: only a naming of the hold's
// own session again, said in pi's bare words and nothing more,
// leaves a hold told who asked its first start. Every other the
// node writes still takes that from it: another seat's session,
// which the room's one account may open; the hold's own session
// with a flag said twice; a conversation a host runs there, which
// is no session the hold was started for; and a session the hold's
// presence says but the node never seated there, since a held
// program says any id it likes. And one it refuses as no command of
// pi's takes it too, though its third word is the hold's own
// session.
#[tokio::test]
async fn a_naming_of_more_than_its_holds_own_session_leaves_it_told_of_no_asker() {
    let twice = json!(["pi", "--session", "01a1", "--model", "a", "--model", "b"]);
    let own = json!(["pi", "--session", "01a1"]);
    let no_pi = json!(["sh", "-c", "01a1"]);
    let named = json!({"Ok": {"Named": {"held": "5e551011"}}});
    for (session_of, command, answered, which) in [
        (
            Some(("01a1", false)),
            json!(["pi", "--session", "01b2"]),
            &named,
            "another seat's",
        ),
        (Some(("01a1", false)), twice, &named, "a flag twice"),
        (
            Some(("01a1", true)),
            own.clone(),
            &named,
            "a host's conversation",
        ),
        (None, own, &named, "one never seated here"),
        (
            Some(("01a1", false)),
            no_pi,
            &Value::Null,
            "no command of pi's",
        ),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let mut machine = worker_machine(dir.path(), Some("\"fence\""));
        booked(&machine, vouched(), "skiff", "5e551011");
        if let Some((session, hosted)) = session_of {
            sits(&mut machine, session, hosted);
        }
        let before = told(&machine).await;
        assert_eq!(
            before["Ok"]["StartedOwn"]["asked"]["from"],
            json!("kestrel"),
            "{which}: told who asked until it is named: {before}"
        );
        let naming = json!({"AgainOwn": {"command": command}});
        let (_, answer) = asked(client_with(&machine, &Holdings::default()), naming).await;
        let no_pis = answer["Err"]
            .as_str()
            .is_some_and(|why| why.starts_with("a command named for a hold is pi"));
        assert!(
            &answer == answered || (answered.is_null() && no_pis),
            "{which}: named, or refused as no command of pi's: {answer}"
        );
        assert_eq!(told(&machine).await, of_no_asker(), "{which}");
    }
}

// The owner's ruling of 9 December 2026, on the desk's read: a room
// seat's own restart is a naming, so the first one took from its
// hold who asked its start, for good, and every seat started again
// by the harness lost what it reads to know it may post. A naming
// that is pi's bare word, `--session`, the hold's own session, and
// each flag of its model at most once, begins no other program: its
// hold is told who asked as before, and stays unmarked. Here that
// session is the seat taken first in a hold whose command names
// none; `park/its_own.rs` holds which session a hold's own is.
#[tokio::test]
async fn a_session_that_names_itself_again_is_still_told_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut session = worker_machine(dir.path(), Some("\"fence\""));
    booked(&session, vouched(), "skiff", "5e551011");
    sits(&mut session, "01a1", false);
    let before = told(&session).await;
    assert_eq!(
        before["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "its first program is told who asked: {before}"
    );
    let bare = json!(["pi", "--session", "01a1"]);
    let with_its_model = json!([
        "pi",
        "--session",
        "01a1",
        "--model",
        "opus-5",
        "--models",
        "opus-*,sonnet-5",
        "--provider",
        "anthropic",
        "--thinking",
        "high",
    ]);
    for command in [bare, with_its_model] {
        let naming = json!({"AgainOwn": {"command": command, "at_once": true}});
        let (_, named) = asked(client_with(&session, &Holdings::default()), naming.clone()).await;
        assert_eq!(
            named,
            json!({"Ok": {"Named": {"held": "5e551011"}}}),
            "its own session is named again: {naming}"
        );
        assert_eq!(
            told(&session).await,
            before,
            "and its hold is told who asked, as before: {naming}"
        );
    }
    assert!(
        !session.is_marked("5e551011"),
        "nor is the hold marked as one that named another program"
    );
}

// The council on the change that left a seat's own restart unmarked
// (its round 000105, F4 and F8): that each flag of a model said
// twice marks a hold stood on one case, one flag said twice side by
// side. Each of the four marks, said side by side or with another
// flag between.
#[tokio::test]
async fn each_flag_of_a_model_said_twice_leaves_its_hold_told_of_no_asker() {
    let flags = [
        ("--model", "opus-5"),
        ("--models", "opus-*,sonnet-5"),
        ("--provider", "anthropic"),
        ("--thinking", "high"),
    ];
    for (at, (flag, word)) in flags.into_iter().enumerate() {
        let (other, its) = flags[(at + 1) % flags.len()];
        let beside = json!(["pi", "--session", "01a1", flag, word, flag, word]);
        let apart = json!([
            "pi",
            "--session",
            "01a1",
            flag,
            word,
            other,
            its,
            flag,
            word
        ]);
        for command in [beside, apart] {
            let dir = tempfile::tempdir().expect("a temporary folder");
            let mut session = worker_machine(dir.path(), Some("\"fence\""));
            booked(&session, vouched(), "skiff", "5e551011");
            sits(&mut session, "01a1", false);
            let before = told(&session).await;
            assert_eq!(
                before["Ok"]["StartedOwn"]["asked"]["from"],
                json!("kestrel"),
                "its first program is told who asked: {before}"
            );
            let naming = json!({"AgainOwn": {"command": command}});
            let (_, named) =
                asked(client_with(&session, &Holdings::default()), naming.clone()).await;
            assert_eq!(
                named,
                json!({"Ok": {"Named": {"held": "5e551011"}}}),
                "it is named: {naming}"
            );
            assert_eq!(told(&session).await, of_no_asker(), "{naming}");
        }
    }
}

// The same round (F2, F6 and F17): that a hold's own session is one
// seated in that very hold stood on no case, so a naming of another
// hold's seat could have come to pass as a hold's own, unseen. A
// session the node seated in another hold, named from this one,
// marks as any other's does.
#[tokio::test]
async fn a_naming_of_a_session_held_in_another_hold_leaves_it_told_of_no_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut machine = worker_machine(dir.path(), Some("\"fence\""));
    booked(&machine, vouched(), "skiff", "5e551011");
    machine.in_holds = Arc::new(sessions_held::SessionsHeld::keeping_in(None, false));
    let command = ["pi", "--session", "01b2"].map(str::to_owned);
    let found = sessions_held::Found {
        session: "01b2",
        hold: "b0b0d1ce",
        hosted: false,
        left: false,
        spoke: None,
    };
    let hold = sessions_held::Hold {
        id: "b0b0d1ce",
        command: &command,
        since: "2026-12-09T00:00:00Z",
    };
    machine
        .in_holds
        .look(&[found], &[hold], &[], jiff::Timestamp::now())
        .expect("a look");
    assert!(
        machine.in_holds.sits("01b2", "b0b0d1ce"),
        "01b2 sits in the other hold"
    );
    let before = told(&machine).await;
    assert_eq!(
        before["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "its first program is told who asked: {before}"
    );
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "01b2"]}});
    let (_, named) = asked(client_with(&machine, &Holdings::default()), naming).await;
    assert_eq!(
        named,
        json!({"Ok": {"Named": {"held": "5e551011"}}}),
        "the other hold's seat is named from this one"
    );
    assert_eq!(told(&machine).await, of_no_asker());
}

// The council on this change, twice: the seats mark a hold once it
// and its agent fence are found for a naming, before the command is
// judged as pi's or anything is written, and no ask unmarks it. So
// a naming refused as no command of pi's leaves the hold told of no
// asker, though nothing was written: which naming began another
// program is not the node's to tell, and a later change that moved
// the mark would otherwise change this answer unseen.
#[tokio::test]
async fn a_naming_refused_as_no_command_of_pis_leaves_its_hold_told_of_no_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    booked(&session, vouched(), "skiff", "5e551011");
    let naming = json!({"AgainOwn": {"command": ["bash"]}});
    let (_, refused) = asked(client_with(&session, &Holdings::default()), naming).await;
    assert!(
        refused["Err"]
            .as_str()
            .is_some_and(|why| why.starts_with("a command named for a hold is pi")),
        "refused once its hold was found, as no command of pi's: {refused}"
    );
    assert!(
        !session.held.join("5e551011.again").exists(),
        "and nothing is written"
    );
    assert_eq!(told(&session).await, of_no_asker());
}

// The same finding's other half: a naming written and then taken
// back leaves nothing a holder reads, and its hold told of no asker
// all the same.
#[tokio::test]
async fn a_naming_taken_back_leaves_its_hold_told_of_no_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    booked(&session, vouched(), "skiff", "5e551011");
    let naming = json!({"AgainOwn": {"command": ["pi", "--session", "01a2-ab"]}});
    let (_, named) = asked(client_with(&session, &Holdings::default()), naming).await;
    assert_eq!(named, json!({"Ok": {"Named": {"held": "5e551011"}}}));
    assert!(
        session.held.join("5e551011.again").exists(),
        "its naming is written"
    );
    let taking_back = json!({"UnnameOwn": {}});
    let (_, unnamed) = asked(client_with(&session, &Holdings::default()), taking_back).await;
    assert_eq!(unnamed, json!({"Ok": {"Unnamed": {"held": "5e551011"}}}));
    assert!(
        !session.held.join("5e551011.again").exists(),
        "and taken back"
    );
    assert_eq!(told(&session).await, of_no_asker());
}

// The council on this change, in its second round: a naming refused
// for its command's shape is turned away before its hold is found,
// so it marks nothing. Nothing was written and no program can have
// begun, so its hold's seat is still told who asked.
#[tokio::test]
async fn a_naming_refused_before_its_hold_is_found_takes_no_asker_from_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let session = worker_machine(dir.path(), Some("\"fence\""));
    booked(&session, vouched(), "skiff", "5e551011");
    let before = told(&session).await;
    assert_eq!(
        before["Ok"]["StartedOwn"]["asked"]["from"],
        json!("kestrel"),
        "told who asked: {before}"
    );
    let most = "a command named may be 64 words and 8192 bytes at most";
    for (command, why) in [
        (json!([]), "a command names a program"),
        (Value::from(vec!["pi"; 65]), most),
        (
            json!(["pi", "a\u{0}b"]),
            "a command's words hold no NUL, which no program is started with",
        ),
    ] {
        let naming = json!({"AgainOwn": {"command": command}});
        let (_, refused) = asked(client_with(&session, &Holdings::default()), naming).await;
        assert_eq!(refused, json!({"Err": why}));
        assert_eq!(told(&session).await, before, "after one refused so: {why}");
    }
}

// The council on this change: a node that couldn't read its seats
// knows of no mark and marks each hold only as it looks, so a hold
// that named its next before such a node began was told its first
// start's asker until a look came. It tells no seat of an asker,
// from before its first look.
#[tokio::test]
async fn a_node_whose_sessions_cant_be_read_tells_no_session_who_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut unread = worker_machine(dir.path(), None);
    let folder = dir.path().join("seats-unread.jsonl");
    fs::create_dir(&folder).expect("a folder where the seats are kept");
    unread.in_holds = Arc::new(sessions_held::kept_in(&folder));
    booked(&unread, vouched(), "skiff", "5e551011");
    assert_eq!(
        told(&unread).await,
        of_no_asker(),
        "with no look yet and no hold marked"
    );
}

// The hold is the one the kernel shows the asker below, while it is
// still the process that connected: one below none is told of none,
// and one that took the asker's number is told nothing of its hold.
#[tokio::test]
async fn a_process_in_no_hold_or_another_by_then_is_told_of_no_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = worker_below(dir.path(), None, None);
    let refused = told(&nowhere).await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let client = client_with(&machine, &Holdings::default());
    // The node has read who connected once its task waits on a line,
    // which one yield runs it to on this runtime's one thread.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"StartedOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
}

// KP0L6A 5b10b930, 8 December: a room's seat may not read the folder
// of holds, its node's alone, so `mycelium holds` listed it nothing,
// the hold it runs in included, though its node tells it which hold
// each session of the room runs in. The node answers the one record,
// of the hold the kernel shows.
#[tokio::test]
async fn a_machines_session_reads_the_record_of_its_own_hold_and_no_others() {
    for said in [None, Some("\"fence\""), Some("\"strict\"")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let machine = worker_machine(dir.path(), said);
        let kept = crate::hold::held(&dir.path().join("held"));
        assert!(kept.len() > 1, "another hold stands beside its own");
        let own = kept.iter().find(|one| one.id == "5e551011");
        let own = serde_json::to_value(own.expect("its own hold's record")).expect("as JSON");
        let record = json!({"Ok": {"HeldOwn": own}});

        let client = client_with(&machine, &Holdings::default());
        let (_, read) = asked(client, json!({"HeldOwn": {}})).await;
        assert_eq!(read, record, "its own hold's, as its holder keeps it");

        // Its own, whatever the ask goes on to say.
        let naming = json!({"HeldOwn": {"held": "b0b0d1ce"}});
        let (_, read) = asked(client_with(&machine, &Holdings::default()), naming).await;
        assert_eq!(read, record, "never another's, in the fence {said:?}");
    }

    // Asked on the connection that holds its presence, which goes on.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let session = present(&machine, &Holdings::default(), "01c3").await;
    let (session, read) = asked(session, json!({"HeldOwn": {}})).await;
    assert_eq!(read["Ok"]["HeldOwn"]["id"], "5e551011", "its own: {read}");
    let (_, tidies) = asked(session, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");
}

// As who started it: one below no hold reads none, and one that took
// the asker's number reads nothing of its hold.
#[tokio::test]
async fn a_process_in_no_hold_or_another_by_then_reads_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = worker_below(dir.path(), None, None);
    let client = client_with(&nowhere, &Holdings::default());
    let (_, refused) = asked(client, json!({"HeldOwn": {}})).await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = worker_machine(dir.path(), None);
    let client = client_with(&machine, &Holdings::default());
    // The node has read who connected once its task waits on a line,
    // which one yield runs it to on this runtime's one thread.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"HeldOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
}
