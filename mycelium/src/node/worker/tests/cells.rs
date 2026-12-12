//! A read of this machine's cells refused for who asks it, as the
//! node's log tells of it: that it was refused and why, in the node's
//! own fixed words.

use serde_json::json;

use super::super::super::tests::alone_with;
use super::leases::refuses;
use super::{Client, said_starting, worker_within};
use crate::node::tests::{P4242, P4343};
use crate::store::memory::Memory;

// The read of this machine's cells refused a process it could hold to
// no one hold, or not to the process that connected, ahead of both
// lines the read says in the log, so the very thing its hold on the
// asker closes left no trace there: our council's row on the change
// that laid that hold (10 December 2026). It is said now, with why.
// No hold tells this line from another test's, and one memory paces
// it for every test here, so it is counted only because no other
// test's process in two holds asks for the cells.
#[tokio::test]
async fn a_process_in_two_holds_refused_the_cells_is_said_in_the_log_with_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_within(dir.path(), Some(P4242));
    let (stop, node) = alone_with(&store, &socket, given);
    // The program of 5e551011 runs below that of b0b0d1ce, so this
    // process runs in both.
    let program = dir.path().join("proc").join(P4242.to_string());
    std::fs::create_dir_all(&program).expect("its folder is made");
    std::fs::write(
        program.join("status"),
        format!("Name:\tpi\nPPid:\t{P4343}\n"),
    )
    .expect("it is written");
    tokio::task::spawn_blocking(move || {
        let answer = Client::connect(&worker).ask(&json!({"Cells": {}}));
        assert!(
            refuses(&answer, "runs in more than one hold here"),
            "it was answered {answer}"
        );
    })
    .await
    .expect("the worker's side ran");
    assert_eq!(
        said_starting("a read of this machine's cells was refused"),
        [
            "a read of this machine's cells was refused: this process runs in more than one \
             hold here"
        ],
        "said once, with why, and no hold named"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
