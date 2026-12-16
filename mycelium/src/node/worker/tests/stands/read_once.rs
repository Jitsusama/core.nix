//! Which sessions are parked here is read once a change. Each kind a
//! watch is sent says how a session stands, so each build asked
//! which were parked and listed every hold a marker named: a node
//! with many sessions builds several kinds a second, and opened
//! each held file hundreds of times a minute while nothing parked
//! or woke. A reading is kept only by a node that watches both
//! folders it is made of.

use std::path::Path;

use super::unheld::{machine, parked_in_a_hold};
use crate::node::Shared;
use crate::node::{cell, network, team};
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

// A judgement is what every change under the folder of holds and
// every minute begins, so the builds after one share one reading of
// the parks, and the next judgement has them read again, once.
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
    std::fs::write(&file, "").expect("a file where a folder would be");

    let both = shared.watches_both(&shared.held, &file.join("parked"));
    let watched = both.each_ref().map(|(watcher, _)| watcher.is_some());
    assert_eq!(watched, [true, false], "a folder under a file is not");

    let each = listed_to_build(&shared, folder);
    assert_eq!(each, 8, "each of eight builds reads the parks itself");
}
