//! Which sessions are parked here is read once a change. Each kind a
//! watch is sent says how a session stands, so each build asked
//! which were parked and listed every hold a marker named: a node
//! with many sessions builds several kinds a second, and opened
//! each held file hundreds of times a minute while nothing parked
//! or woke. A reading is kept only by a node that watches both
//! folders it is made of, and the node's own marks, made and taken
//! away, have it read again as a marker's move does. A judgement
//! has it read again only where a folder of holds it was read of
//! stands no more as it was listed.

use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use serde_json::json;

use super::kept::{rests, said_as};
use super::unheld::{machine, parked_in_a_hold};
use super::{connects, records};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::node::{cell, network, team};
use crate::stand_in::{Process, stood_an_hour};
use crate::store::memory::Memory;

/// The kinds built here, each of which says how a session stands.
const KINDS: [&str; 4] = ["session", team::KIND, cell::KIND, network::KIND];

/// Builds each of [`KINDS`] twice, as their watches have a node do
/// while its sessions say words for a viewer.
fn built(shared: &Shared<Memory>) {
    for kind in KINDS {
        for _ in 0..2 {
            let records = crate::daemon::Holds::records(shared, kind);
            assert!(records.is_some(), "`{kind}` is a kind the node builds");
        }
    }
}

/// Has `shared` watch its folders of what is held and what is
/// parked, as a node does as it starts. What it gives holds the
/// watches.
fn watching(shared: &Shared<Memory>) -> impl Sized {
    let watching = shared.watches_both(&shared.held, &shared.parked);
    let both = watching.iter().all(|(watcher, _)| watcher.is_some());
    assert!(both, "both folders of a machine made here are watched");
    watching
}

/// How many times the holds in `folder` were listed while `shared`
/// built each kind twice.
fn listed_to_build(shared: &Shared<Memory>, folder: &Path) -> usize {
    let before = crate::hold::counted::listings(folder);
    built(shared);
    crate::hold::counted::listings(folder) - before
}

/// Has the folder of holds the record `hold` lies in stand as one
/// long unmoved: the record says its count of joins, as a holder of
/// today writes one, and the folder and all in it say they were
/// last written an hour ago.
fn long_held(hold: &Path) {
    records(hold, "joined", json!(0));
    stood_an_hour(hold.parent().expect("the folder of holds"));
}

// A node at rest judges its sessions more than once a second, and
// each judgement had the parks read again: every marker opened and
// the holds they name listed, to find what the reading before found.
// A judgement that finds each folder of holds the parks were read of
// standing as it was listed, and the markers as they were looked at,
// leaves them as read.
#[tokio::test]
async fn a_judgement_that_finds_the_holds_as_listed_leaves_the_parks_as_read() {
    let (_dir, shared) = machine();
    let _watching = watching(&shared);
    let hold = parked_in_a_hold(&shared);
    let folder = hold.parent().expect("the folder of holds");
    long_held(&hold);
    stood_an_hour(&shared.parked);
    shared.read_sessions();
    let first = listed_to_build(&shared, folder);
    assert_eq!(first, 1, "eight builds share one reading of the parks");
    let read = shared.parks_here();
    assert!(read.contains("0n4p"), "its holder runs, so it is parked");

    shared.read_sessions();

    let after = shared.parks_here();
    assert!(Arc::ptr_eq(&read, &after), "the parks are left as read");
    let listed = listed_to_build(&shared, folder);
    assert_eq!(listed, 0, "and no build lists the holds again");
}

// A holder killed where it stands writes nothing: its folder stands
// as it was listed but for the process, and the judgement after has
// the parks read again, so its park is read as ended.
#[tokio::test]
async fn a_judgement_after_a_park_s_holder_ended_has_the_parks_read_again() {
    let (_dir, shared) = machine();
    let _watching = watching(&shared);
    let hold = parked_in_a_hold(&shared);
    let holder = Process::start(Command::new("sleep").arg("3600"));
    records(&hold, "holder", json!(holder.pid()));
    long_held(&hold);
    shared.read_sessions();
    let before = shared.parks_here();
    assert!(before.contains("0n4p"), "its holder runs, so it is parked");

    holder.end();
    shared.read_sessions();

    let after = shared.parks_here();
    assert!(!after.contains("0n4p"), "its holder gone, so is its park");
}

// A harness lays a session's marker and then has it say its park,
// and lifts the marker before it says it runs again. The presence
// begins a judgement, and the watch of the markers says its word in
// its own time, which may be after: here no watch's word is heard
// at all. The judgement has the parks read again where a marker
// came or went, so nothing built after it says a session stands as
// the markers before said.
#[tokio::test]
async fn a_judgement_after_a_marker_came_or_went_has_the_parks_read_again() {
    let (_dir, shared) = machine();
    let _watching = watching(&shared);
    let hold = parked_in_a_hold(&shared);
    long_held(&hold);
    stood_an_hour(&shared.parked);
    shared.read_sessions();
    let before = shared.parks_here();
    let parked = |read: &Arc<HashSet<String>>| {
        let mut ids: Vec<String> = read.iter().cloned().collect();
        ids.sort();
        ids.join(" ")
    };
    assert_eq!(parked(&before), "0n4p", "one session is parked");

    let wake = crate::hold::wake(hold.parent().expect("the folder of holds"), "0a11b22c");
    let marker = json!({"session": "0n5q", "addresses": ["5NAPR2"], "wake": wake});
    let laid = shared.parked.join("0n5q.json");
    fs::write(&laid, marker.to_string()).expect("a second marker");
    shared.read_sessions();

    let after = shared.parks_here();
    assert_eq!(
        parked(&after),
        "0n4p 0n5q",
        "a marker laid before the judgement, no watch heard, is read by it"
    );

    fs::remove_file(shared.parked.join("0n4p.json")).expect("the first marker is lifted");
    shared.read_sessions();

    let after = shared.parks_here();
    assert_eq!(
        parked(&after),
        "0n5q",
        "and so is a marker lifted before the next"
    );
}

// A judgement is what every change under the folder of holds and
// every minute begins, so the builds after one share one reading of
// the parks, and the next judgement has them read again, once, where
// the holds may have moved: here the hold says no count of its
// joins, so nothing says its folder stands as it was listed.
#[tokio::test]
async fn the_kinds_built_after_a_judgement_list_a_park_s_holds_once() {
    let (_dir, shared) = machine();
    let _watching = watching(&shared);
    let hold = parked_in_a_hold(&shared);
    let folder = hold.parent().expect("the folder of holds");

    shared.read_sessions();
    let first = listed_to_build(&shared, folder);
    assert_eq!(first, 1, "eight builds share one reading of the parks");

    shared.read_sessions();
    let after = listed_to_build(&shared, folder);
    assert_eq!(after, 1, "a judgement has the parks read again, once");
}

// A marker is laid and lifted by a session's harness, in a folder
// the node watches. At that watch's word the parks are read again,
// and the watches of the sessions wake to be told how each stands.
#[tokio::test]
async fn a_marker_s_move_has_the_parks_read_again_and_wakes_the_sessions_watches() {
    let (_dir, shared) = machine();
    let _watching = watching(&shared);
    let hold = parked_in_a_hold(&shared);
    let folder = hold.parent().expect("the folder of holds");
    shared.read_sessions();
    built(&shared);
    let told = *shared.said.sessions.borrow();

    shared.parks_moved();

    let woke = *shared.said.sessions.borrow() - told;
    assert_eq!(woke, 1, "the sessions' watches are woken once");
    let after = listed_to_build(&shared, folder);
    assert_eq!(after, 1, "the parks are read again, once");
}

// Where nothing watches the folders the reading is made of, nothing
// would say a park moved, so nothing is kept and each build reads.
#[tokio::test]
async fn nothing_is_kept_where_no_folder_is_watched() {
    let (_dir, shared) = machine();
    let hold = parked_in_a_hold(&shared);
    let folder = hold.parent().expect("the folder of holds");
    shared.read_sessions();

    let each = listed_to_build(&shared, folder);
    assert_eq!(each, 8, "each of eight builds reads the parks itself");
}

// The node says which folder it can't watch as it starts, and keeps
// no reading though it watches the other: a folder under a file is
// one it can't make, so can't watch.
#[tokio::test]
async fn a_folder_the_node_cant_watch_has_each_build_read_the_parks() {
    let (dir, shared) = machine();
    let hold = parked_in_a_hold(&shared);
    let folder = hold.parent().expect("the folder of holds");
    shared.read_sessions();
    let file = dir.path().join("a-file");
    fs::write(&file, "").expect("a file where a folder would be");

    let both = shared.watches_both(&shared.held, &file.join("parked"));
    let watched = both.each_ref().map(|(watcher, _)| watcher.is_some());
    assert_eq!(watched, [true, false], "a folder under a file is not");

    let each = listed_to_build(&shared, folder);
    assert_eq!(each, 8, "each of eight builds reads the parks itself");
}

// The node itself marks the presence it keeps for a parked hold, as
// that session's connection closes. Its own mark has the parks read
// again, with no judgement between and no watch's word waited on:
// the parks are read here once the session has said its park, so
// nothing but the mark stands between that reading and the next.
#[tokio::test]
async fn the_node_s_own_mark_of_a_presence_it_keeps_has_the_parks_read_again() {
    let (_dir, shared) = machine();
    let _watching = watching(&shared);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    rests(&hold, false);
    let parking = connects(&shared, &holdings, Some(500));
    said_as(&parking, "parked").expect("it is present, parked");
    let before = shared.parks_here();
    assert!(
        !before.contains("05f6"),
        "no hold of it is parked: {before:?}"
    );

    rests(&hold, true);
    parking.leave();

    let after = shared.parks_here();
    assert!(after.contains("05f6"), "kept, it is parked: {after:?}");
}

// A node that starts takes away a mark the node before it left for
// a presence that is gone. The session it named is parked no more,
// so the parks are read again once the marks are looked through.
#[tokio::test]
async fn the_marks_a_node_looks_through_as_it_starts_have_the_parks_read_again() {
    let (_dir, shared) = machine();
    let _watching = watching(&shared);
    let hold = shared.held.join("5e551011.json");
    rests(&hold, true);
    let mark = hold.with_extension("kept");
    fs::write(&mark, "0a0a").expect("a mark is written");
    let before = shared.parks_here();
    assert!(before.contains("0a0a"), "parked by its mark: {before:?}");

    Holdings::default().let_go_ended(&shared);

    assert!(!mark.exists(), "a mark that names no presence goes");
    let after = shared.parks_here();
    assert!(
        !after.contains("0a0a"),
        "so it is parked no more: {after:?}"
    );
}
