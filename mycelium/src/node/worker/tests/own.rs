//! A lane's own record, read through the worker socket by a worker's
//! session: whole for its own, known by its hold's wake, and another
//! lane's cut to who and where it is, shaped as the cell reader reads it.

use std::time::{Duration, Instant};

use serde_json::json;

use super::super::super::Shared;
use super::{Client, alone_with, presence, worker_within};
use crate::node::tests::P4242;
use crate::store::memory::Memory;

mod first;
pub(super) mod frozen;
pub(super) mod launched;

// Round 000055 (F1, F7): a lane's own presence never says heldAs, which
// only a link stamps on another machine's, and the worker sets its wake
// to its hold's. Read as a real one is, its own record is whole, and
// another lane's cut is shaped as a cell is read: its folder under its
// presence and when it began, its id left out.
#[tokio::test]
async fn a_lane_s_own_record_is_whole_by_its_hold_s_wake() {
    const ANOTHER: &str = "019ae6f0-a000-7000-8000-000000000001";
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let mut own = presence("01a1", "4UHC5Q");
    let wake = crate::hold::wake(&dir.path().join("held"), "5e551011");
    own["wake"] = json!(wake.to_str().expect("a wake"));
    store.start_here("01a1", own, true);
    let mut another = presence(ANOTHER, "OTHER1");
    another["cwd"] = json!("/basin/trees/other");
    another["prompt"] = json!("what it was told");
    // Its own hold's wake, so a reader keeping any lane's whole that
    // says a wake at all is caught.
    let theirs = crate::hold::wake(&dir.path().join("held"), "b0b0d1ce");
    another["wake"] = json!(theirs.to_str().expect("a wake"));
    store.start_here(ANOTHER, another, true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(P4242)));
    tokio::task::spawn_blocking(move || {
        let began = Instant::now();
        let sessions = loop {
            let mut reader = Client::connect(&worker);
            let read = reader.ask(&json!({"Cells": {}}));
            let sessions = read["Ok"]["Cells"]["sessions"].as_array().cloned();
            if let Some(sessions) = sessions.filter(|sessions| sessions.len() == 2) {
                break sessions;
            }
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "its sessions were never read: {read}"
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        let own = sessions.iter().find(|one| one["id"] == "01a1");
        assert!(
            own.is_some_and(|own| own.pointer("/presence/quest").is_some()),
            "its own record is whole: {sessions:?}"
        );
        let another = sessions
            .iter()
            .find(|one| one["address"] == "OTHER1")
            .expect("another lane's");
        let started = jiff::Timestamp::from_millisecond(0x019a_e6f0_a000).expect("a time");
        assert_eq!(another["since"], json!(started.to_string()), "{another}");
        assert_eq!(
            another.pointer("/presence"),
            Some(&json!({"cwd": "/basin/trees/other"})),
            "its folder is read where a cell's is: {another}"
        );
        assert_eq!(another.get("id"), None, "and its id is left out");
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}

/// Lays the reading lane's own presence in `machine` as the worker keeps
/// it: with the wake of its hold 5e551011, by which alone its record
/// is known as its own.
pub(super) fn woken(machine: &Shared<Memory>) {
    let mut own = presence("01a1", "4UHC5Q");
    own["wake"] = json!(crate::hold::wake(&machine.held, "5e551011"));
    machine.store.start_here("01a1", own, true);
    machine.read_sessions();
}

// A reviewers' row of 10 December 2026: a record of this machine
// whose presence said `heldAs` was read whole by the lane in the
// hold it named. Only a link writes that word, and on another
// machine's presence; the worker socket takes it out of what a lane
// says. So a presence here that says it was written past the socket,
// and another lane's that named the reader's hold was the reader's
// to read whole.
#[tokio::test]
async fn another_lane_s_record_that_names_the_reader_s_hold_is_cut_as_any_other_lane_s() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let mut own = presence("01a1", "4UHC5Q");
    let wake = crate::hold::wake(&dir.path().join("held"), "5e551011");
    own["wake"] = json!(wake.to_str().expect("a wake"));
    store.start_here("01a1", own, true);
    let mut another = presence("01b2", "OTHER1");
    another["prompt"] = json!("what it was told");
    another[crate::mesh::HELD_AS] = json!("5e551011");
    store.start_here("01b2", another, true);
    let worker = dir.path().join("worker").join("socket");
    let (stop, node) = alone_with(&store, &socket, worker_within(dir.path(), Some(P4242)));
    tokio::task::spawn_blocking(move || {
        let began = Instant::now();
        let sessions = loop {
            let mut reader = Client::connect(&worker);
            let read = reader.ask(&json!({"Cells": {}}));
            let sessions = read["Ok"]["Cells"]["sessions"].as_array().cloned();
            if let Some(sessions) = sessions.filter(|sessions| sessions.len() == 2) {
                break sessions;
            }
            assert!(
                began.elapsed() < Duration::from_secs(10),
                "its sessions were never read: {read}"
            );
            std::thread::sleep(Duration::from_millis(20));
        };
        let another = sessions
            .iter()
            .find(|one| one["address"] == "OTHER1")
            .expect("another lane's");
        assert_eq!(
            another.pointer("/presence/prompt"),
            None,
            "what another lane was told is not the reader's, whatever hold its presence \
             names: {another}"
        );
        assert_eq!(another.get("id"), None, "nor its id: {another}");
        let own = sessions.iter().find(|one| one["id"] == "01a1");
        assert!(
            own.is_some_and(|own| own.pointer("/presence/quest").is_some()),
            "and the reader's own record is whole by its wake: {sessions:?}"
        );
    })
    .await
    .expect("the worker's run");
    let _ = stop.send(());
    node.await.expect("the node's task").expect("the node ends");
}
