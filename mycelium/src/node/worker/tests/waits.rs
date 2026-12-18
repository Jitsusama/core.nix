//! A wait a worker's process is refused through the worker socket, as the
//! node's log says it: by the hold the kernel names, or by none where the
//! node can't tell the process from another, and never by a word of the
//! ask.

use std::time::{Duration, Instant};

use serde_json::json;

use super::super::super::tests::alone_with;
use super::reads::started;
use super::sensed::{covered, held_alone_as, lane, worker_machine};
use super::{Client, said_starting};
use crate::node::tests::{P4646, P4747};
use crate::store::memory::Memory;

// A wait a hold is refused is said on the node's log as a read is: by
// the hold the kernel names, and why in the node's own words, which
// hold nothing of the ask. One that names no time to wait, and one
// more than a session may hold open, each said once a minute however
// often it is asked.
#[tokio::test]
async fn a_hold_refused_a_wait_is_said_once_by_its_hold_and_why() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), None, true);
    held_alone_as(dir.path(), "3a17ed00", P4646);
    let (stop, node) = alone_with(&store, &socket, given);
    tokio::task::spawn_blocking(move || {
        let _present = lane(&worker);
        covered(&socket, 1);
        let read = Client::connect(&worker).ask(&json!({"Sensed": {"cell": "7WRKR1"}}));
        let seq = read["Ok"]["Sensed"][0]["seq"].as_u64().expect("a count");
        let wait = |after: u64, within: u32| {
            json!({"SensedWithin": {"cell": "7WRKR1", "after": after, "within": within}})
        };
        let patient = || Client::connect(&worker).patient(Duration::from_secs(20));
        let unbounded = json!({"SensedWithin": {"cell": "N0SUCH3", "after": 918_273_646_u64}});
        for _ in 0..2 {
            let answer = patient().ask(&unbounded);
            let why = answer["Err"].as_str().unwrap_or_default();
            assert!(why.contains("how long"), "{answer}");
        }
        let _waiting: Vec<Client> = (0..4)
            .map(|_| {
                let mut one = patient();
                one.say(&wait(seq, 60));
                one
            })
            .collect();
        // A fifth is refused once the four stand; asked before then it
        // waits no time, whatever count it asks after. It is asked
        // twice more once it is.
        let began = Instant::now();
        let mut refused = 0;
        while refused < 3 {
            let fifth = patient().ask(&wait(918_273_647, 0));
            let why = fifth["Err"].as_str().unwrap_or_default();
            refused += usize::from(why.contains("wait already"));
            assert!(
                began.elapsed() < Duration::from_secs(20),
                "a fifth wait was never refused: {fifth}"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    })
    .await
    .expect("the worker's side ran");
    assert_eq!(
        said_starting("3a17ed00, held here, was refused a wait"),
        [
            "3a17ed00, held here, was refused a wait for what a cell senses: a wait says how \
             long it waits, in `within`",
            "3a17ed00, held here, was refused a wait for what a cell senses: 4 asks of this \
             session wait already for what it senses to move: one that ends, answered or \
             hung up, makes room for another, and the same ask with no `--wait`, `mycelium \
             --realm work sensed --cell 7WRKR1`, reads at once",
        ],
        "each said once, in the order asked, in the node's words alone"
    );
    let said = crate::lines::said();
    assert!(
        !(said.iter()).any(|line| line.contains("N0SUCH3") || line.contains("91827364")),
        "no line holds what the ask said: {said:?}"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}

// A wait refused a process the node can't tell from one that took its
// number is said as the worker account's, with why no hold is named:
// it runs in a hold, and the same hold is named for one it can tell,
// but a line that named it here could name it for another's process.
#[tokio::test]
async fn a_wait_refused_a_process_that_cant_be_told_is_said_by_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("mycelium").join("work.sock");
    let store = Memory::default();
    let worker = dir.path().join("worker").join("socket");
    let given = worker_machine(dir.path(), None, true);
    held_alone_as(dir.path(), "7d0c0a11", P4747);
    let (stop, node) = alone_with(&store, &socket, given);
    let folder = dir.path().to_owned();
    tokio::task::spawn_blocking(move || {
        let patient = || Client::connect(&worker).patient(Duration::from_secs(20));
        let unbounded = json!({"SensedWithin": {"cell": "N0SUCH4"}});
        // One connects, and is taken before a later asker is answered,
        // since the node takes its askers in turn; then its number is
        // another's, started later.
        let mut early = patient();
        let told = patient().ask(&unbounded);
        started(&folder, 600);
        let untold = early.ask(&unbounded);
        for answer in [told, untold] {
            let why = answer["Err"].as_str().unwrap_or_default();
            assert!(why.contains("how long"), "{answer}");
        }
    })
    .await
    .expect("the worker's side ran");
    assert_eq!(
        said_starting("7d0c0a11, held here, was refused a wait"),
        [
            "7d0c0a11, held here, was refused a wait for what a cell senses: a wait says how \
          long it waits, in `within`"
        ],
        "one it can tell is said by its hold"
    );
    assert_eq!(
        said_starting("a process of the worker's account was refused a wait"),
        [
            "a process of the worker's account was refused a wait for what a cell senses: a \
             wait says how long it waits, in `within`; the process that asked can't be told \
             from one that took its number since"
        ],
        "one it can't is said by none, and why"
    );
    let said = crate::lines::said();
    assert!(
        !said.iter().any(|line| line.contains("N0SUCH4")),
        "no line holds what the ask said: {said:?}"
    );
    drop(stop);
    node.await.expect("the node ended").expect("it ended well");
}
