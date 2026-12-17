//! How a hold a node began ended, as the node tells its book of
//! starts: by the start that began the hold, once the holder the
//! node started has ended, read of the outcome that holder kept
//! where it kept one that reads.

use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

use super::super::comes_back::goes;
use super::*;
use crate::hold::outcome;

/// Two holds skiff's book began on skiff itself.
const HERE: &str = "3d9c41e7";
const TORN: &str = "b70a2c55";

/// A hold skiff's book began on skiff that ends after its node
/// first judged its sessions.
const LATER: &str = "91f0e6a4";

/// A hold skiff's book began on skiff whose holder still runs as
/// its node starts again.
const STILL: &str = "c2d85b19";

/// The outcome a holder keeps of the hold `held`, whose program
/// left with `code` four seconds after the hold began.
fn left_with(held: &str, code: i32) -> outcome::Outcome {
    let kept = json!({
        "id": held, "command": ["pi"], "code": code,
        "since": "2026-01-01T00:00:00Z", "at": "2026-01-01T00:00:04Z",
    });
    serde_json::from_value(kept).expect("an outcome")
}

/// Has skiff's node tell its book that the hold `held` it began
/// ended `secs` seconds after its holder held it, the holder itself
/// ending as the wait status `raw` says, as the start that begins a
/// hold is handed to do. The one place these tests ask it.
fn tells_end(skiff: &Shared<Memory>, held: &str, raw: i32, secs: u64) {
    let (status, after) = (ExitStatus::from_raw(raw), Duration::from_secs(secs));
    (skiff.tells_end())(held, Some(status), after);
}

/// How the book's file `book` says the hold `held` ended: on a line
/// of its own, or on the line of the start that began it, whichever
/// the book wrote.
fn ended_in(book: &Path, held: &str) -> Option<Value> {
    let said = fs::read_to_string(book).unwrap_or_default();
    let mut lines = (said.lines()).filter_map(|line| serde_json::from_str::<Value>(line).ok());
    lines.find_map(|line| {
        let ended = line.get("ended")?;
        let names = ended.get("held").or_else(|| line.get("held"))?;
        (names == held).then(|| ended.clone())
    })
}

// A start is answered the moment its holder holds. A program that
// leaves with the code 78 just after ends a hold no session ever
// names, and no session's end says that it is gone. The node that
// begins the hold is its holder's parent, the one process handed how
// it ends, so its book says the end by that start.
#[tokio::test]
async fn a_hold_whose_program_left_as_it_began_is_said_ended_in_the_nodes_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let holder = dir.path().join("leaving-holder");
    crate::stand_in::program(&holder, "#!/bin/sh\necho held\nexit 78\n");
    let starter = Starter {
        program: holder,
        scope: start::Scope::None,
        kit: None,
        worker_socket: None,
    };
    let given = given_beside(&socket, Some(starter), None);
    let (_stop, _node) = alone_with(&Memory::default(), &socket, given);
    asks_as_person(&socket);

    let held = held_by(&ask(socket.clone(), once_here(None)).await);

    let book = socket.with_file_name("starts.jsonl");
    // Nothing tells a test when the book's file takes a line, so it
    // looks again every few milliseconds until the file says the end.
    let said = async {
        loop {
            if let Some(ended) = ended_in(&book, &held) {
                break ended;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    let ended = tokio::time::timeout(PATIENCE, said).await;
    let ended = ended.unwrap_or_else(|_| {
        panic!(
            "the book's file says how the hold {held} ended: {:?}",
            crate::lines::said()
        )
    });
    assert_eq!(
        (ended.get("exit"), ended.get("signal")),
        (Some(&json!(78)), None),
        "the code its holder left with, as the node that started it was handed: {ended}"
    );
}

// A holder keeps how its program ended and then ends as no failure
// itself, so the holder's own end says nothing of the program: the
// book is told what the holder kept, read where this node's holds
// keep it, and how the holder ended only where that doesn't read.
#[tokio::test]
async fn the_book_is_told_a_programs_end_as_its_holder_kept_it_where_that_reads() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _store) = skiff_woven(dir.path(), &[]);
    let book = dir.path().join("starts.jsonl");
    skiff.held = dir.path().join("held");
    fs::create_dir_all(&skiff.held).expect("the folder of its holds");
    began(&skiff, the_persons(), ("skiff", HERE));
    began(&skiff, the_persons(), ("skiff", TORN));
    let kept = json!({
        "id": HERE, "command": ["pi"], "code": 78,
        "since": "2026-01-01T00:00:00Z", "at": "2026-01-01T00:00:04Z",
    });
    let kept = serde_json::from_value(kept).expect("an outcome");
    outcome::write(&skiff.held, &kept).expect("how its program ended is kept");
    fs::write(outcome::path(&skiff.held, TORN), "{").expect("an outcome cut short");

    tells_end(&skiff, HERE, 0, 4);
    tells_end(&skiff, TORN, 9, 1);

    assert_eq!(
        ended_in(&book, HERE),
        Some(json!({"machine": "skiff", "held": HERE, "after_ms": 4000, "exit": 78})),
        "the code its program left with, which its holder kept, by this machine and \
         the hold"
    );
    assert_eq!(
        ended_in(&book, TORN),
        Some(json!({"machine": "skiff", "held": TORN, "after_ms": 1000, "signal": 9})),
        "the signal that ended the holder, where what it kept doesn't read"
    );
}

// A hold a session names is told of by that session's own end, so
// its start says no end, whatever its holder kept. A node started
// over a book that says no session of a hold, where a session
// parked in that hold names it at the node's first judgement,
// keeps the session on the start and says no end of the hold.
#[tokio::test]
async fn a_hold_a_session_names_at_a_nodes_first_judgement_says_no_end() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = dir.path().join("starts.jsonl");
    let held = dir.path().join("held");
    let store = Memory::default();
    let processes = || Processes::Folder("/nowhere/proc".into());
    let before = holding_skiff(dir.path(), store.clone(), None, processes());
    began(&before, the_persons(), ("skiff", HERE));
    drop(before);
    holds(dir.path(), HERE, &json!({}));
    let parked = json!({"state": "parked"});
    stands_in(&store, dir.path(), ("s-parked", "PARK01"), HERE, &parked);
    outcome::write(&held, &left_with(HERE, 78)).expect("how its program ended is kept");
    let mut again = holding_skiff(dir.path(), store.clone(), None, processes());
    again.held = held;

    again.read_sessions();

    let named = fs::read_to_string(&book).unwrap_or_default();
    assert!(
        named.contains("s-parked"),
        "the book's file keeps the session that named the hold: {named}"
    );
    assert_eq!(
        ended_in(&book, HERE),
        None,
        "the hold a session named at the first judgement says no end"
    );
}

// A node tells its book of a hold as the hold's holder ends, and a
// holder outlives its node. So a hold that ended while no node ran
// was told by nobody: a node started again reads, at its first
// judgement and at none after, what the holder of each hold its
// book says no end and no session of kept.
#[tokio::test]
async fn a_node_started_again_says_at_its_first_judgement_the_holds_that_ended_untold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = dir.path().join("starts.jsonl");
    let held = dir.path().join("held");
    fs::create_dir_all(&held).expect("the folder of its holds");
    let processes = || Processes::Folder("/nowhere/proc".into());
    let before = holding_skiff(dir.path(), Memory::default(), None, processes());
    for hold in [HERE, TORN, LATER] {
        began(&before, the_persons(), ("skiff", hold));
    }
    drop(before);
    outcome::write(&held, &left_with(HERE, 78)).expect("how its program ended is kept");
    fs::write(outcome::path(&held, TORN), "{").expect("an outcome cut short");
    let mut again = holding_skiff(dir.path(), Memory::default(), None, processes());
    again.held = held;

    again.read_sessions();

    assert_eq!(
        ended_in(&book, HERE),
        Some(json!({"machine": "skiff", "held": HERE, "after_ms": 4000, "exit": 78})),
        "the hold that ended while no node ran says how, by what its holder kept"
    );
    assert_eq!(
        ended_in(&book, TORN),
        None,
        "a hold whose outcome doesn't read says no end"
    );

    outcome::write(&again.held, &left_with(LATER, 1)).expect("how its program ended is kept");
    again.read_sessions();

    assert_eq!(
        ended_in(&book, LATER),
        None,
        "the node looked once: a hold that ends from then on is told by its holder"
    );
}

// Only the node that began a hold is handed its holder's end, and
// a holder outlives its node. So a hold that still ran as a node
// started again, and ended later, was told by nobody: the node
// started again says its end at its first judgement after that
// holder is gone, by what the holder kept.
#[tokio::test]
async fn a_node_started_again_says_the_end_of_a_hold_that_still_ran_once_its_holder_is_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = dir.path().join("starts.jsonl");
    let held = dir.path().join("held");
    let processes = || Processes::Folder("/nowhere/proc".into());
    let before = holding_skiff(dir.path(), Memory::default(), None, processes());
    began(&before, the_persons(), ("skiff", STILL));
    drop(before);
    holds(dir.path(), STILL, &json!({}));
    let mut again = holding_skiff(dir.path(), Memory::default(), None, processes());
    again.held.clone_from(&held);

    again.read_sessions();

    assert_eq!(
        ended_in(&book, STILL),
        None,
        "a hold whose holder still runs says no end"
    );

    // As a holder does: how its program ended is kept, then its
    // record goes.
    outcome::write(&held, &left_with(STILL, 1)).expect("how its program ended is kept");
    goes(dir.path(), STILL);
    again.read_sessions();

    assert_eq!(
        ended_in(&book, STILL),
        Some(json!({"machine": "skiff", "held": STILL, "after_ms": 4000, "exit": 1})),
        "the hold that ended after the node's first judgement says how, by what its \
         holder kept, once its holder is gone"
    );
}
