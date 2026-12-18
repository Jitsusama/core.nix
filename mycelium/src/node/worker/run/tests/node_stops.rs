//! A run a session asked through the worker socket, in hand as the
//! node of its own machine stops: its asker is written one last
//! line that names that node and says what to do, in the words that
//! are true of what it asked: a run, a laying or the end of a run
//! laid before.

use super::super::super::sprout::tests::maker::skiff_made_by_a_persons;
use super::*;

/// Asks `skiff` the run `asked`, which kestrel's stand-in answers as
/// running there and says nothing more of, then has skiff's node
/// stop: the line its asker is written next, and the run as kestrel
/// was asked it.
async fn told_at_the_stop(skiff: &Shared<Memory>, asked: Value) -> (Value, mpsc::Sender<Ran>) {
    let kestrel = skiff.asks.running_as("kestrel", Vec::new());
    let mut asking = asks(skiff, asked);
    assert_eq!(
        asking.next().await,
        Some(json!({"Ok": {"Running": {"machine": "kestrel"}}})),
        "the run is in hand, as the node's own socket answers one"
    );
    // As the node's loop ends, however it ends.
    drop(crate::node::Stops(skiff.stopped.clone()));
    let told = asking.next().await.expect("its asker is written a line");
    assert_eq!(
        asking.next().await,
        None,
        "the connection ends with that line: {told}"
    );
    let runs = kestrel.lock().expect("what kestrel was asked");
    let [(_, says)] = runs.as_slice() else {
        panic!("kestrel is asked one run: {}", runs.len());
    };
    (told, says.clone())
}

// A session's run on the machine that made its own, in hand as its
// own machine's node stops: its asker is told that node stops, that
// the run is stopped with it, and to run it again; and the run is
// let go where it ran.
#[tokio::test]
async fn a_run_on_the_machine_that_made_this_one_is_told_its_own_node_stops() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let run = json!({"on": "kestrel", "command": ["head", "-c", "25000000", "/dev/urandom"]});
    let (told, says) = told_at_the_stop(&skiff, run).await;
    assert_eq!(
        told,
        json!({"Failed": "skiff's node is stopping, so it says no more of this run and stops \
               it. What came so far is all that was told: run it again once the node answers"}),
        "a run's asker is told its own machine's node stops, and to run it again"
    );
    tokio::time::timeout(PATIENCE, says.closed())
        .await
        .expect("the run is let go where it ran, as one whose asker hung up is");
}

// A run the machine asked has yet to answer is not yet said to
// run, and its asker waits on the node for that word alone: as the
// node stops it is refused in the same words, so nothing is left
// waiting on a node that is gone.
#[tokio::test]
async fn a_run_not_yet_answered_is_refused_as_its_own_node_stops() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let mut held = skiff.asks.holding_unanswered_as("kestrel");
    let mut asking = asks(&skiff, json!({"on": "kestrel", "command": ["true"]}));
    let _unanswered = tokio::time::timeout(PATIENCE, held.recv())
        .await
        .expect("kestrel is asked the run in time")
        .expect("the run is asked of kestrel");
    // As the node's loop ends, however it ends.
    drop(crate::node::Stops(skiff.stopped.clone()));
    let refused = json!({"Err": "skiff's node is stopping, so it says no more of this run and \
                         stops it. What came so far is all that was told: run it again once \
                         the node answers"});
    assert_eq!(
        asking.next().await,
        Some(refused),
        "a run not yet said to run is refused as its node stops, in a run's words"
    );
}

// A run laid before goes on whatever becomes of the node an ask of
// its end came through, so that ask is told to ask again, not to
// run it again.
#[tokio::test]
async fn an_ask_of_a_laid_run_is_told_its_own_node_stops_and_that_the_run_goes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let of = json!({"name": "kestrel:abcdefghijklmnop", "within": 600});
    let (told, _says) = told_at_the_stop(&skiff, json!({"on": "kestrel", "ran": of})).await;
    assert_eq!(
        told,
        json!({"Failed": "skiff's node is stopping, so it says no more of this run, which goes \
               on as it was laid: ask of its end again once the node answers"}),
        "an ask of a laid run is told the run goes on, and to ask of its end again"
    );
}

// A laying not yet answered its one line may have been laid or not,
// which the node that stops can't tell: its asker is told both ways
// on.
#[tokio::test]
async fn a_laying_in_hand_is_told_its_own_node_stops_and_both_ways_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let laid = json!({"command": ["sleep", "60"]});
    let (told, _says) = told_at_the_stop(&skiff, json!({"on": "kestrel", "laid": laid})).await;
    assert_eq!(
        told,
        json!({"Failed": "skiff's node is stopping, so it says no more of this run, and stops \
               it unless it was laid. What came so far is all it told: once the node answers, \
               run it again, or where it was laid ask of its end again"}),
        "a laying's asker is told the run is stopped unless it was laid, and what to do \
         either way"
    );
}
