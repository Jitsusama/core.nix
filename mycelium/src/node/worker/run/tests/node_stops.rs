//! A run a session asked through the worker socket, in hand as the
//! node of its own machine stops: its asker is written one last
//! line that names that node and says what to do, in the words that
//! are true of what it asked: a run, a laying or how a run laid
//! before stands. The stop says so to each run in hand as it
//! begins, and waits for their lines only afterwards.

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

/// What an ask of a run laid before is told as skiff's node stops.
fn of_one_laid() -> Value {
    json!({"Failed": "skiff's node is stopping, so it says no more of this run. It was laid, so \
           the stop ends nothing of it: ask again once the node answers"})
}

// The stop of the node an ask of a laid run came through ends
// nothing of that run, so the ask is told to ask again, not to run
// it again.
#[tokio::test]
async fn an_ask_of_a_laid_run_is_told_its_own_node_stops_and_that_the_run_goes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let of = json!({"name": "kestrel:abcdefghijklmnop", "within": 600});
    let (told, _says) = told_at_the_stop(&skiff, json!({"on": "kestrel", "ran": of})).await;
    assert_eq!(
        told,
        of_one_laid(),
        "an ask of a laid run is told the stop ends nothing of the run, and to ask again"
    );
}

// An ask that ends a laid run is one of them, and its run may be
// ended by then or not: it is never told that the run goes on,
// only that the stop ends nothing of it, and to ask again.
#[tokio::test]
async fn an_ask_to_end_a_laid_run_is_not_told_that_the_run_goes_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let of = json!({"name": "kestrel:abcdefghijklmnop", "within": 600, "end": true});
    let (told, _says) = told_at_the_stop(&skiff, json!({"on": "kestrel", "ran": of})).await;
    assert_eq!(
        told,
        of_one_laid(),
        "an ask to end a laid run is told nothing of whether it goes on, and to ask again"
    );
}

// A laying not yet answered its one line may have been laid or not,
// which the node that stops can't tell, and that line is what says
// its name: its asker is told the one way on that lays no second,
// and what the other costs.
#[tokio::test]
async fn a_laying_in_hand_is_told_its_own_node_stops_and_both_ways_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let laid = json!({"command": ["sleep", "60"]});
    let (told, _says) = told_at_the_stop(&skiff, json!({"on": "kestrel", "laid": laid})).await;
    assert_eq!(
        told,
        json!({"Failed": "skiff's node is stopping, so it stops this run unless it was laid, \
               and says no name of one laid. Once the node answers, lay it again under the \
               same `--word`, which lays no second; with none it may run twice"}),
        "a laying's asker is told the run is stopped unless it was laid, and the way on \
         that lays no second"
    );
}

/// A run of nothing, for what hears a node's stop as one in hand.
fn in_hand() -> Run {
    let work = Work {
        needs: Vec::new(),
        prefers: Vec::new(),
        tolerates: Vec::new(),
        may_wait: false,
        lasts: None,
        fence: None,
    };
    crate::run::asked(work, None, Vec::new())
}

// The stop's own work, its links' end and its ledgers' write, comes
// between its word to the runs in hand and its wait for them, so
// the word is said as it is asked for, before any wait is taken up.
#[tokio::test(start_paused = true)]
async fn a_nodes_stop_is_said_to_its_runs_before_its_wait_for_them_is_taken_up() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let mut hears = skiff.hears_stop(&in_hand());
    let told = skiff.stopped.tell_runs();
    tokio::time::timeout(PATIENCE, hears.stop())
        .await
        .expect("the task telling of a run hears the stop with its wait not yet taken up");
    drop(hears);
    told.await;
}

// The stop's wait is for the task telling of each run in hand, and
// ends as the last of them does, at no bound: the clock, stood
// still but where a wait moves it, is where that telling's end left
// it.
#[tokio::test(start_paused = true)]
async fn a_nodes_stop_waits_for_a_run_until_its_telling_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let hears = skiff.hears_stop(&in_hand());
    let mut waiting = std::pin::pin!(skiff.stopped.tell_runs().into_future());
    assert!(
        tokio::time::timeout(Duration::from_secs(1), &mut waiting)
            .await
            .is_err(),
        "the stop waits while a task still tells of a run"
    );
    let ended = tokio::time::Instant::now();
    drop(hears);
    waiting.await;
    assert_eq!(
        tokio::time::Instant::now(),
        ended,
        "the wait ends as the last telling does, with no more of its bound waited out"
    );
    let said = crate::lines::said_holding("told the askers of its 1 runs in hand that it stops");
    assert_eq!(said.len(), 1, "the node says it told them: {said:?}");
}

// A task that never ends its telling, as one whose asker reads
// nothing can't, holds the stop five seconds and no longer, and the
// node says which it gave up on.
#[tokio::test(start_paused = true)]
async fn a_nodes_stop_waits_five_seconds_for_a_run_whose_telling_never_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _given, _book) = skiff_made_by_a_persons(dir.path());
    let _hears = skiff.hears_stop(&in_hand());
    let began = tokio::time::Instant::now();
    skiff.stopped.tell_runs().await;
    let waited = began.elapsed();
    assert!(
        (Duration::from_secs(5)..Duration::from_secs(6)).contains(&waited),
        "the stop waits five seconds for it and no longer: {waited:?}"
    );
    let said = crate::lines::said_holding(
        "1 of the askers of its 1 runs in hand read nothing for 5 s, so they are told nothing",
    );
    assert_eq!(said.len(), 1, "the node says which it gave up on: {said:?}");
}
