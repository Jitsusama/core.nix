//! A run in hand as its node is asked to stop. A node's process ends
//! with its stop, and every socket it holds closes with it, so what
//! a run's asker has been written by the time the node has stopped
//! is all it ever reads. A run whose asker read only the end of its
//! connection could not tell a node that stopped from a run that
//! broke, and was told nothing of what to do. Each case asks in the
//! words of the wire and reads its own socket, since what it holds
//! is what is there to read once the node is gone.

use std::io::{BufRead as _, BufReader, ErrorKind, Write as _};
use std::os::unix::net::UnixStream;

use super::run_fed::kept;
use super::*;
use crate::run::fed;

/// What a run's asker is told as the node of `machine` stops.
fn stopping(machine: &str) -> Ran {
    Ran::Failed(format!(
        "{machine}'s node is stopping, so it says no more of this run and stops it. What \
         came so far is all that was told: run it again once the node answers"
    ))
}

/// Asks the node at `socket` for `run` and reads on until the run has
/// said something on its output, so it is in hand: the connection,
/// held open, with nothing more read from it.
async fn in_hand(socket: PathBuf, run: Run) -> BufReader<UnixStream> {
    let asking = tokio::task::spawn_blocking(move || {
        let mut asker = UnixStream::connect(&socket).expect("the asker connects");
        let mut ask = serde_json::to_vec(&Request::Run(run)).expect("a run is JSON");
        ask.push(b'\n');
        asker.write_all(&ask).expect("the run is asked");
        let mut said = BufReader::new(asker);
        let mut line = String::new();
        said.read_line(&mut line).expect("the node answers");
        let answered: Reply = serde_json::from_str(&line).expect("a reply");
        assert!(
            matches!(answered, Ok(Response::Running { .. })),
            "the node says where the run runs: {answered:?}"
        );
        line.clear();
        said.read_line(&mut line).expect("the run says something");
        let first: Ran = serde_json::from_str(&line).expect("a line of a run");
        assert!(
            matches!(first, Ran::Out(_)),
            "the run is in hand, saying its output: {first:?}"
        );
        said
    });
    tokio::time::timeout(PATIENCE, asking)
        .await
        .expect("the run begins in time")
        .expect("its asker asks")
}

/// Stops the node `stop` holds and waits for it to have stopped, as
/// its process would have ended.
async fn stopped(
    stop: tokio::sync::oneshot::Sender<()>,
    node: tokio::task::JoinHandle<io::Result<()>>,
) {
    drop(stop);
    tokio::time::timeout(PATIENCE, node)
        .await
        .expect("the node stops in time")
        .expect("the node runs to its end")
        .expect("it stops cleanly");
}

/// The next line `said` holds already, waiting for none: what the
/// node wrote its asker before it stopped, or nothing.
fn written(said: &mut BufReader<UnixStream>) -> Option<Ran> {
    said.get_ref()
        .set_nonblocking(true)
        .expect("the asker's socket waits for nothing");
    let mut line = String::new();
    match said.read_line(&mut line) {
        Ok(0) => None,
        Ok(_) => Some(serde_json::from_str(&line).expect("a line of a run")),
        Err(error) if error.kind() == ErrorKind::WouldBlock => None,
        Err(error) => panic!("the asker's socket reads: {error}"),
    }
}

// A node asked to stop lets go of its clients, and the task telling
// of a run is one: it is told the node stops while the node still
// holds the run's socket, and the stop waits for its line.
#[tokio::test]
async fn a_run_in_hand_as_its_node_stops_is_told_so_before_the_node_has_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let run = run_of("skiff", "echo began; exec sleep 60");
    let mut said = in_hand(socket.clone(), run).await;
    stopped(stop, node).await;
    assert_eq!(
        written(&mut said),
        Some(stopping("skiff")),
        "a run's asker is written how its run ended, naming the node that stops and what \
         to do, by the time that node has stopped"
    );
}

// A run that talks without end as its node stops, to an asker that
// reads all the while, as the one that was cut with no word did: the
// stop's line is the last its asker reads, and the stop waited for
// that line and at no bound.
#[tokio::test]
async fn a_run_still_talking_as_its_node_stops_is_told_so_last() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let run = run_of("skiff", "while :; do echo on; done");
    let said = in_hand(socket.clone(), run).await;
    let reading = tokio::task::spawn_blocking(move || {
        let mut last = None;
        for line in said.lines() {
            let line = line.expect("the asker's socket reads");
            last = Some(serde_json::from_str::<Ran>(&line).expect("a line of a run"));
        }
        last
    });
    stopped(stop, node).await;
    let last = tokio::time::timeout(PATIENCE, reading)
        .await
        .expect("the connection ends in time")
        .expect("its asker reads to the end");
    assert_eq!(
        last,
        Some(stopping("skiff")),
        "the last line a talking run's asker reads is that its node stops"
    );
    let told = crate::lines::said_holding("told the askers of its 1 runs in hand that it stops");
    assert_eq!(told.len(), 1, "the stop waited for that line: {told:?}");
    let unread = crate::lines::said_holding("read nothing for");
    assert!(unread.is_empty(), "and at no bound: {unread:?}");
}

// A run that writes more than its asker's socket holds, to an asker
// that reads none of it, stands at a line it can't write: a node
// asked to stop then waits on no such asker past a bound of its
// own, and stops.
#[tokio::test]
async fn an_asker_that_reads_nothing_more_holds_no_node_from_stopping() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let run = run_of("skiff", "head -c 8000000 /dev/zero; exec sleep 60");
    let said = in_hand(socket.clone(), run).await;
    stopped(stop, node).await;
    drop(said);
}

// A fed run is told of by a road of its own, which hears its asker's
// input as well: its asker is told the same.
#[tokio::test]
async fn a_fed_run_in_hand_as_its_node_stops_is_told_so_before_the_node_has_stopped() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let plain = run_of("skiff", "echo began; exec sleep 60");
    // Four bytes are said to follow and none is sent, so the node
    // still waits on its asker's input as it stops.
    let run = fed::asked(plain.work, plain.folder, plain.command, 4);
    let mut said = in_hand(socket.clone(), run).await;
    stopped(stop, node).await;
    assert_eq!(
        written(&mut said),
        Some(stopping("skiff")),
        "a fed run's asker is written how its run ended, as any run's is, by the time the \
         node has stopped"
    );
}

// The record of runs keeps how each run ended, and a run the task
// telling of it let go reads there as its asker's doing: one the
// node's stop ended is kept as that, with its asker still there.
#[tokio::test]
async fn a_run_its_nodes_stop_ended_is_kept_as_stopped_by_its_node() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (stop, node) = alone(&Memory::default(), "skiff", &socket);
    asks_as_person(&socket);
    let run = run_of("skiff", "echo began; exec sleep 60");
    let _asker = in_hand(socket.clone(), run).await;
    stopped(stop, node).await;
    let (_, lines) = kept(&socket, 2).await;
    assert_eq!(
        lines[1]["ended"],
        json!({"Stopped": "its node stopped"}),
        "the run is kept as stopped by its node's stop, not by its asker: {}",
        lines[1]
    );
}
