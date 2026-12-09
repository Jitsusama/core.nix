//! A hold marked parked through the worker socket, by the session that
//! runs in it: the node writes the mark, in a folder of holds that is
//! its alone, for the hold the kernel shows its asker below. And who
//! started that hold, as its node's book of starts says, asked by
//! that session and answered of the same hold. And the record its
//! holder keeps of that hold, read by that session and no other's.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use serde_json::{Value, json};

use super::super::super::Shared;
use super::super::Holdings;
use super::asker::{asked, present};
use super::leases::refuses;
use super::reads::{client_with, room, room_below, started};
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
async fn a_rooms_seat_marks_its_hold_parked_through_the_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let held = dir.path().join("held");
    let mark = crate::hold::parked(&held, "5e551011");
    let others = crate::hold::parked(&held, "b0b0d1ce");
    let parking = json!({"ParkOwn": {}});

    let first = client_with(&room, &Holdings::default());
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
    let (_, parked) = asked(client_with(&room, &Holdings::default()), naming).await;
    assert_eq!(
        parked,
        json!({"Ok": "Parked"}),
        "a mark that stands is left"
    );
    assert!(mark.exists() && !others.exists(), "its own, and no other's");

    // A seat asks on the connection that holds its presence, which
    // goes on after. Its holder took the mark away as the run ended.
    fs::remove_file(&mark).expect("the mark is taken away");
    let seat = present(&room, &Holdings::default(), "01c3").await;
    let (seat, parked) = asked(seat, parking.clone()).await;
    assert_eq!(parked, json!({"Ok": "Parked"}), "asked after a presence");
    assert!(mark.exists(), "it is marked again");
    let (_, tidies) = asked(seat, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");

    // What can't be a mark is said, never taken as written: a holder
    // counts none it can't take away, as a folder there.
    fs::remove_file(&mark).expect("the mark is taken away");
    fs::create_dir(&mark).expect("a folder stands in its place");
    let (_, refused) = asked(client_with(&room, &Holdings::default()), parking).await;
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
    let room = room_below(dir.path(), None, None);
    let held = dir.path().join("held");
    let (_, refused) = asked(
        client_with(&room, &Holdings::default()),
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
    let room = room(dir.path(), None);
    let mark = crate::hold::parked(&dir.path().join("held"), "5e551011");
    let client = client_with(&room, &Holdings::default());
    // The node has read who connected once its task waits on a line,
    // which one yield runs it to on this runtime's one thread.
    tokio::task::yield_now().await;
    started(dir.path(), 501);
    let (_, refused) = asked(client, json!({"ParkOwn": {}})).await;
    assert!(
        refuses(&refused, TAKEN),
        "another process by then: {refused}"
    );
    let seat = present(&room, &Holdings::default(), "01c3").await;
    started(dir.path(), 502);
    let (_, refused) = asked(seat, json!({"ParkOwn": {}})).await;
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
fn booked(room: &Shared<Memory>, line: Value, machine: &str, held: &str) {
    let kept: Kept = serde_json::from_value(line).expect("a start as the book keeps it");
    let admitted = room.starts.admit(kept).expect("it may start");
    let landed = Ok((machine.to_owned(), held.to_owned()));
    room.starts.keep(admitted, landed, 0);
}

/// What `room` answers a connection that asks who started its hold.
async fn told(room: &Shared<Memory>) -> Value {
    let client = client_with(room, &Holdings::default());
    asked(client, json!({"StartedOwn": {}})).await.1
}

// A harness cell's ask, 7 December: a room's session can't open its
// node's own socket, and what it is told as it starts is its starter's
// to say, so it had nobody to ask who started the hold it runs in. The
// node answers from its book, of the hold the kernel shows.
#[tokio::test]
async fn a_rooms_seat_is_told_which_cell_its_nodes_book_says_started_its_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let unknown = json!({"Ok": {"StartedOwn": {"held": "5e551011", "by": "unknown"}}});
    assert_eq!(told(&room).await, unknown, "the book holds no start of it");

    // A start another machine holds under its id says nothing of it,
    // nor does one this machine holds under another id.
    let by_osprey = json!({"at": AT, "by": {"Agent": "strict"}, "started_by": "OSPREY"});
    booked(&room, by_osprey.clone(), "tern", "5e551011");
    booked(&room, by_osprey.clone(), "skiff", "b0b0d1ce");
    assert_eq!(told(&room).await, unknown, "neither is its own start");

    // A cell's sprout here: the cell the book counted it toward.
    let mut sprout = by_osprey;
    sprout["sprouted_from"] = json!("b0b0d1ce");
    booked(&room, sprout, "skiff", "5e551011");
    let by_cell = |cell: &str, at: i64| {
        json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": {"cell": cell},
            "at": at,
        }}})
    };
    assert_eq!(told(&room).await, by_cell("OSPREY", AT), "as the book says");

    // The newest start under its id is the one it runs in, and one
    // relayed here says the machine that relayed it.
    let relayed = json!({
        "at": AT + 5,
        "by": {"Agent": "fence"},
        "started_by": "HERON1",
        "relayed_from": "kestrel",
    });
    booked(&room, relayed, "skiff", "5e551011");
    let mut by_heron = by_cell("HERON1", AT + 5);
    by_heron["Ok"]["StartedOwn"]["relayed_from"] = json!("kestrel");
    assert_eq!(told(&room).await, by_heron, "the newest, and its relay");

    // Asked on the connection that holds its presence, which goes on.
    let seat = present(&room, &Holdings::default(), "01c3").await;
    let (seat, after) = asked(seat, json!({"StartedOwn": {"held": "b0b0d1ce"}})).await;
    assert_eq!(after, by_heron, "its own hold's, whatever the ask says");
    let (_, tidies) = asked(seat, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");
}

// The desk's ruling, 7 December: only a node on a machine of the
// person's own judges that the person asked, and a room's node
// never says it of an ask made on itself. A relaying node doesn't yet
// say who asked it in words this node may believe, so a start the book
// keeps as the person's is answered as unknown, relayed or not, and so
// is an agent's that no cell's session claimed.
#[tokio::test]
async fn a_rooms_node_says_of_no_start_that_the_person_asked_it() {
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
        let room = room(dir.path(), None);
        booked(&room, line.clone(), "skiff", "5e551011");
        let mut unknown = json!({"Ok": {"StartedOwn": {
            "held": "5e551011",
            "by": "unknown",
            "at": AT,
        }}});
        if let Some(from) = from {
            unknown["Ok"]["StartedOwn"]["relayed_from"] = json!(from);
        }
        assert_eq!(told(&room).await, unknown, "of {line}");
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
async fn a_rooms_seat_is_told_who_its_makers_node_said_asked_its_start() {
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
    let relaying = room(dir.path(), None);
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
    let naming_none = room(dir.path(), None);
    booked(&naming_none, unrelayed, "skiff", "5e551011");
    assert_eq!(
        told(&naming_none).await,
        json!({"Ok": {"StartedOwn": {"held": "5e551011", "by": "unknown", "at": AT}}}),
        "a line naming no machine that relayed it tells of no asker"
    );
}

// The hold is the one the kernel shows the asker below, while it is
// still the process that connected: one below none is told of none,
// and one that took the asker's number is told nothing of its hold.
#[tokio::test]
async fn a_process_in_no_hold_or_another_by_then_is_told_of_no_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = room_below(dir.path(), None, None);
    let refused = told(&nowhere).await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let client = client_with(&room, &Holdings::default());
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
async fn a_rooms_seat_reads_the_record_of_its_own_hold_and_no_others() {
    for said in [None, Some("\"fence\""), Some("\"strict\"")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let room = room(dir.path(), said);
        let kept = crate::hold::held(&dir.path().join("held"));
        assert!(kept.len() > 1, "another hold stands beside its own");
        let own = kept.iter().find(|one| one.id == "5e551011");
        let own = serde_json::to_value(own.expect("its own hold's record")).expect("as JSON");
        let record = json!({"Ok": {"HeldOwn": own}});

        let client = client_with(&room, &Holdings::default());
        let (_, read) = asked(client, json!({"HeldOwn": {}})).await;
        assert_eq!(read, record, "its own hold's, as its holder keeps it");

        // Its own, whatever the ask goes on to say.
        let naming = json!({"HeldOwn": {"held": "b0b0d1ce"}});
        let (_, read) = asked(client_with(&room, &Holdings::default()), naming).await;
        assert_eq!(read, record, "never another's, in the fence {said:?}");
    }

    // Asked on the connection that holds its presence, which goes on.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let seat = present(&room, &Holdings::default(), "01c3").await;
    let (seat, read) = asked(seat, json!({"HeldOwn": {}})).await;
    assert_eq!(read["Ok"]["HeldOwn"]["id"], "5e551011", "its own: {read}");
    let (_, tidies) = asked(seat, json!({"Tidies": {}})).await;
    assert!(tidies["Ok"]["Tidies"].is_object(), "and goes on: {tidies}");
}

// As who started it: one below no hold reads none, and one that took
// the asker's number reads nothing of its hold.
#[tokio::test]
async fn a_process_in_no_hold_or_another_by_then_reads_no_record() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let nowhere = room_below(dir.path(), None, None);
    let client = client_with(&nowhere, &Holdings::default());
    let (_, refused) = asked(client, json!({"HeldOwn": {}})).await;
    assert!(
        refuses(&refused, "this process runs in no hold here"),
        "below no hold: {refused}"
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let room = room(dir.path(), None);
    let client = client_with(&room, &Holdings::default());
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
