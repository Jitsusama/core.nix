//! A park its harness marked where the node's account reads it,
//! whose holder runs no more: no file would wake that session, so
//! the node says it closed, as it says any that ended here, and its
//! log names the hold once.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::{own_uid, presence};
use super::drawn::stands_as;
use super::let_go_said::DIED;
use super::{moded, records, restarts};
use crate::node::Shared;
use crate::node::standing::Boot;
use crate::store::memory::Memory;

/// A machine's node that reads its park markers in a folder made
/// here, its boot begun before any session said anything; the folder
/// all of it lies in is kept with it.
pub(super) fn machine() -> (tempfile::TempDir, Shared<Memory>) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut shared = restarts::machine(dir.path());
    shared.boot = Boot {
        id: None,
        began: Some(0),
    }
    .into();
    shared.parked = dir.path().join("parked");
    fs::create_dir(&shared.parked).expect("the park markers' folder");
    fs::set_permissions(&shared.parked, fs::Permissions::from_mode(0o700)).expect("its own alone");
    (dir, shared)
}

/// Has session 0n4p parked as its harness parks one that runs as the
/// node's account: its presence a file that says so and names `wake`,
/// and its marker in the node's folder of them naming the same.
fn parked_by(shared: &Shared<Memory>, wake: &Path) {
    let mut napper = presence("0n4p", "4NAPR1");
    napper["state"] = json!("parked");
    napper["wake"] = json!(wake);
    napper["at"] = json!(jiff::Timestamp::now().to_string());
    shared.store.start_here("0n4p", napper, false);
    let marker = json!({"session": "0n4p", "addresses": ["4NAPR1"], "wake": wake});
    fs::write(shared.parked.join("0n4p.json"), marker.to_string()).expect("its marker");
}

/// Has this process hold 0a11b22c, its program parked, in a folder
/// of holds beside the node's own, and session 0n4p parked there
/// ([`parked_by`]): the hold's record.
pub(super) fn parked_in_a_hold(shared: &Shared<Memory>) -> PathBuf {
    let folder = shared.held.with_file_name("work.held");
    fs::create_dir(&folder).expect("a folder of holds beside the node's own");
    let record = json!({
        "id": "0a11b22c", "command": ["pi"], "folder": "/",
        "holder": std::process::id(), "pid": 0, "parked": true,
        "since": "2026-11-18T08:00:00Z",
    });
    let hold = folder.join("0a11b22c.json");
    fs::write(&hold, record.to_string()).expect("its record");
    fs::write(crate::hold::socket(&folder, "0a11b22c"), "").expect("its socket");
    parked_by(shared, &crate::hold::wake(&folder, "0a11b22c"));
    hold
}

/// How many lines this thread's log holds that end, to the last
/// letter, by saying 0n4p's park is read as ended for want of a
/// holder of 0a11b22c.
fn read_as_ended() -> usize {
    let whole = "0n4p's park is read as ended: the hold it parked in, 0a11b22c, has no holder \
                 this node finds running";
    let said = crate::lines::said();
    said.iter().filter(|line| line.ends_with(whole)).count()
}

/// How session 0n4p stands, as its node says it while the folder of
/// holds the record `hold` lies in has `mode`; none where this
/// account is refused nothing, since no mode stops it.
fn stands_while(shared: &Shared<Memory>, hold: &Path, mode: u32) -> Option<serde_json::Value> {
    if own_uid() == 0 {
        return None;
    }
    let folder = hold.parent().expect("the folder of holds");
    moded(folder, mode);
    let stood = stands_as(shared, "0n4p");
    moded(folder, 0o700);
    Some(stood)
}

// A holder killed where it stands takes away neither the marker its
// session's harness left nor the presence that says it parked, and
// nothing is left to read the file that marker names: a line sent to
// the session wakes nothing. A steer and a start read such a park as
// ended, and what the node says of how the session stands goes by
// the same reading, so no peer waits on one nothing would wake.
#[tokio::test]
async fn a_marked_park_whose_holder_died_stands_closed() {
    let (_dir, shared) = machine();
    let hold = parked_in_a_hold(&shared);
    assert_eq!(
        stands_as(&shared, "0n4p"),
        json!("parked"),
        "its holder runs, so it stands parked"
    );

    records(&hold, "holder", json!(DIED));
    assert_eq!(
        stands_as(&shared, "0n4p"),
        json!("closed"),
        "no holder would wake it, so it stands closed"
    );
}

// Whoever keeps the machine reads in the log which hold lost its
// holder under a park, once however often its session is told.
#[tokio::test]
async fn the_log_names_once_the_hold_a_marked_park_lost_its_holder_in() {
    let (_dir, shared) = machine();
    let hold = parked_in_a_hold(&shared);
    stands_as(&shared, "0n4p");
    assert_eq!(
        read_as_ended(),
        0,
        "its holder runs, so nothing is said to have gone"
    );

    records(&hold, "holder", json!(DIED));
    stands_as(&shared, "0n4p");
    stands_as(&shared, "0n4p");
    assert_eq!(read_as_ended(), 1, "a holder that died is said so, once");
}

/// Has `session` parked as its harness parks one, its marker naming
/// the wake of the hold `id` in `folder`, and that hold left there
/// by a holder that died: its record and its socket.
fn parked_with_no_holder(shared: &Shared<Memory>, folder: &Path, session: &str, id: &str) {
    let record = json!({
        "id": id, "command": ["pi"], "folder": "/", "holder": DIED, "pid": 0,
        "parked": true, "since": "2026-11-18T08:00:00Z",
    });
    fs::write(folder.join(format!("{id}.json")), record.to_string()).expect("its record");
    fs::write(crate::hold::socket(folder, id), "").expect("its socket");
    let wake = crate::hold::wake(folder, id);
    let marker = json!({"session": session, "addresses": ["4NAPR1"], "wake": wake});
    let file = shared.parked.join(format!("{session}.json"));
    fs::write(file, marker.to_string()).expect("its marker");
}

// A node that starts among parks whose holders are long gone finds
// them all at its first reading, and said a line for each: forty-four
// on one machine, each time its node started. The parks one reading
// finds ended are one line, counted, the first four by session named.
#[tokio::test]
async fn the_parks_one_reading_finds_ended_are_said_in_one_line() {
    let (_dir, shared) = machine();
    let folder = shared.held.with_file_name("work.held");
    fs::create_dir(&folder).expect("a folder of holds beside the node's own");
    for nth in 0..6 {
        let (session, id) = (format!("{nth}n4p"), format!("{nth}a11b22c"));
        parked_with_no_holder(&shared, &folder, &session, &id);
    }

    let parked = shared.parks_here();
    assert!(parked.is_empty(), "none of them is parked: {parked:?}");
    let said = crate::lines::said();
    let ended = said.iter().filter(|line| line.contains("read as ended"));
    let ended: Vec<&String> = ended.collect();
    let whole = "6 parks are read as ended, each parked in a hold with no holder this node \
                 finds running: 0n4p's in 0a11b22c, 1n4p's in 1a11b22c, 2n4p's in 2a11b22c, \
                 3n4p's in 3a11b22c and 2 more";
    assert_eq!(ended.len(), 1, "one line says them all: {ended:?}");
    let line = ended[0];
    assert!(line.ends_with(whole), "counted, four named: {line}");
}

// A marker may name a file no holder beside the node's own reads, as
// a host's: whether anything wakes that park is not read here, so it
// stands parked by its marker.
#[tokio::test]
async fn a_marked_park_no_hold_here_wakes_stands_parked() {
    let (dir, shared) = machine();
    parked_by(&shared, &dir.path().join("hosts").join("0n4p.wake"));
    assert_eq!(
        stands_as(&shared, "0n4p"),
        json!("parked"),
        "a park no hold beside the node's wakes stands parked, as its marker says"
    );
}

// A folder of holds that can't be listed says nothing of its
// holders: read as none running, every park in it would be said
// closed at one failed listing. Such a park stands as its marker
// says.
#[tokio::test]
async fn a_marked_park_whose_holds_cant_be_listed_stands_parked() {
    let (_dir, shared) = machine();
    let unlisted = shared.held.with_file_name("gone.held");
    parked_by(&shared, &crate::hold::wake(&unlisted, "0a11b22c"));
    assert_eq!(
        stands_as(&shared, "0n4p"),
        json!("parked"),
        "a park whose holds can't be listed stands parked, as its marker says"
    );
    assert_eq!(read_as_ended(), 0, "and no line says it lost its holder");
}

// A folder of holds refused a listing says no more of its holders
// than one that isn't there: a park in it stands as its marker
// says, though the record nothing could read names a holder that
// died.
#[tokio::test]
async fn a_marked_park_whose_holds_are_refused_a_listing_stands_parked() {
    let (_dir, shared) = machine();
    let hold = parked_in_a_hold(&shared);
    records(&hold, "holder", json!(DIED));
    let Some(stood) = stands_while(&shared, &hold, 0o300) else {
        return;
    };
    assert_eq!(
        stood,
        json!("parked"),
        "a park whose holds are refused a listing is said parked"
    );
    assert_eq!(read_as_ended(), 0, "and no line says it lost its holder");
}

// A folder of holds that lists and can't be searched gives its
// names and none of its records: read as no holder running, every
// park in it would be said closed, one whose holder runs among
// them. Such a park stands as its marker says.
#[tokio::test]
async fn a_marked_park_whose_holds_cant_be_searched_stands_parked() {
    let (_dir, shared) = machine();
    let hold = parked_in_a_hold(&shared);
    let Some(stood) = stands_while(&shared, &hold, 0o400) else {
        return;
    };
    assert_eq!(
        stood,
        json!("parked"),
        "a park whose holder runs is said parked where no record could be read"
    );
    assert_eq!(read_as_ended(), 0, "and no line says it lost its holder");
}
