//! Why an armed node starts no machine it keeps as one another
//! stopped, in cases: that such a machine says it left and its stop
//! unproved until twenty minutes gone, that it is asked after those
//! the node stopped itself, what it says where nothing is wanted or
//! the taints file was never read, and where the file of the
//! machines the node stopped can't be read.

use std::fs;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::time::Instant;

use super::acts::{line, may, osprey, skiff_beside_osprey};
use super::empties::looks;
use super::read;
use super::starts::{marked, names};
use crate::balance::{Act, Load};
use crate::declared::Effect;
use crate::node::demand::UNREAD;
use crate::node::stops_starts::acts::ASKED_AGAIN_AFTER;
use crate::node::stops_starts::armed::May;
use crate::node::stops_starts::left::Leaving;
use crate::node::stops_starts::starts::{STOPPED, keep_stopped};
use crate::node::stops_starts::unstarted::Held;
use crate::node::stops_starts::whys::{Entry, Weighing};
use crate::node::stops_starts::{Line, Looking};

/// The machines root armed skiff's node for in these cases.
fn armed() -> May {
    may(&["heron", "kestrel", "osprey"])
}

/// What skiff's node holds of the machines `gone`, each kept as one
/// to start and found among its records no more at `began`.
fn kept_since(gone: &[&str], began: Instant) -> Leaving {
    let mut leaving = Leaving::holding(names(gone));
    leaving.sorts("skiff", &armed(), &[], began);
    leaving
}

/// What the look that made `line` says of the machines it is armed
/// for, where its reading holds the rows `rows` and weighs none.
fn said_of(line: &Line, rows: Vec<Load>) -> Vec<Entry> {
    let mut reading = read(None, 0);
    reading.machines = rows;
    Looking::default().whys(line, &armed(), &Weighing::of(&reading))
}

/// A node that wants one machine started, by two readings together.
fn wanting(more: usize) -> Held {
    Held {
        together: true,
        more,
        ..Held::default()
    }
}

/// `machines` as the look's line says them.
fn written(machines: &[Entry]) -> Value {
    serde_json::to_value(machines).expect("what a look says of them")
}

// A machine the node keeps as one another stopped is gone from its
// records, so the look's reading weighs no row of it and it read as
// any machine unweighed, with no word of its start. It says that it
// left, and while the node found it gone under twenty minutes ago
// nothing proves it stopped, so no start may ask it; from then it is
// one a start asks. A machine kept that the look says anything else
// of, as that its way in says it stopped, is left as it was said,
// and one the node doesn't keep stays unweighed.
#[tokio::test]
async fn a_machine_the_node_keeps_says_it_left_and_its_stop_unproved_until_twenty_minutes_gone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    let (start, began) = (line(true, Act::Start, None), Instant::now());
    let leaving = kept_since(&["osprey", "heron"], began);
    let stopped = Load {
        machine: "osprey".to_owned(),
        stopped: Some("its place is TERMINATED".to_owned()),
        ..Load::default()
    };
    let short = began + ASKED_AGAIN_AFTER.saturating_sub(Duration::from_secs(1));
    let mut machines = said_of(&start, vec![stopped.clone()]);

    (skiff.left_unstarted(
        &start,
        &armed(),
        (&wanting(1), &leaving, short),
        &folder,
        &mut machines,
    ))
    .await;

    assert_eq!(
        written(&machines),
        json!([
            {"machine": "heron", "sessions": 0, "why": "left", "start": "stop-unproved"},
            {"machine": "kestrel", "sessions": 0, "why": "unweighed"},
            {"machine": "osprey", "sessions": 0, "why": "stopped"},
        ]),
        "a second short of twenty minutes gone"
    );
    let on = began + ASKED_AGAIN_AFTER;
    let mut machines = said_of(&start, vec![stopped]);

    (skiff.left_unstarted(
        &start,
        &armed(),
        (&wanting(1), &leaving, on),
        &folder,
        &mut machines,
    ))
    .await;

    assert_eq!(
        written(&machines)[0],
        json!({"machine": "heron", "sessions": 0, "why": "left", "start": "due"}),
        "twenty minutes gone"
    );
}

// A start asks the machines the node stopped itself, or a record
// proves stopped, before any that left its records: so with one
// machine wanted, one that left names the node's own as asked
// first, and it is due only once as many are wanted as stand ahead
// of it and itself.
#[tokio::test]
async fn a_machine_that_left_is_asked_after_those_the_node_stopped_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    keep_stopped(&folder, "kestrel").expect("kestrel is kept as stopped");
    let (start, began) = (line(true, Act::Start, None), Instant::now());
    let leaving = kept_since(&["heron"], began);
    let on = began + ASKED_AGAIN_AFTER;
    let mut machines = said_of(&start, Vec::new());

    (skiff.left_unstarted(
        &start,
        &armed(),
        (&wanting(1), &leaving, on),
        &folder,
        &mut machines,
    ))
    .await;

    assert_eq!(
        written(&machines)[0],
        json!({"machine": "heron", "sessions": 0, "why": "left", "start": "another",
               "of": "kestrel"}),
        "one wanted"
    );
    let mut machines = said_of(&start, Vec::new());

    (skiff.left_unstarted(
        &start,
        &armed(),
        (&wanting(2), &leaving, on),
        &folder,
        &mut machines,
    ))
    .await;

    assert_eq!(
        written(&machines)[0],
        json!({"machine": "heron", "sessions": 0, "why": "left", "start": "due"}),
        "two wanted"
    );
}

// Twenty minutes gone make a machine one a start may ask, and no
// more: where the look's watch would start none and no two readings
// said one more together, it says no machine is needed.
#[tokio::test]
async fn with_no_one_more_wanted_a_machine_that_left_says_no_need() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    let (stops, began) = (line(true, Act::Stop, Some("osprey")), Instant::now());
    let leaving = kept_since(&["heron"], began);
    let on = began + ASKED_AGAIN_AFTER;
    let mut machines = said_of(&stops, Vec::new());

    (skiff.left_unstarted(
        &stops,
        &armed(),
        (&Held::default(), &leaving, on),
        &folder,
        &mut machines,
    ))
    .await;

    assert_eq!(
        written(&machines)[0],
        json!({"machine": "heron", "sessions": 0, "why": "left", "start": "no-need"})
    );
}

// While a record says the node's taints file was never read, a start
// asks none of the machines that left, since one a hand set aside
// can't be told from the others: so one twenty minutes gone, with a
// machine wanted, says its stop unproved still.
#[tokio::test]
async fn a_machine_that_left_is_none_a_start_asks_while_the_taints_file_was_never_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let unread = marked(osprey(Some(0), 0, 600), UNREAD, Effect::Never);
    let skiff = skiff_beside_osprey(dir.path(), &unread, "exit 0");
    let folder = looks(dir.path());
    let (start, began) = (line(true, Act::Start, None), Instant::now());
    let leaving = kept_since(&["heron"], began);
    let on = began + ASKED_AGAIN_AFTER;
    let mut machines = said_of(&start, Vec::new());

    (skiff.left_unstarted(
        &start,
        &armed(),
        (&wanting(1), &leaving, on),
        &folder,
        &mut machines,
    ))
    .await;

    assert_eq!(
        written(&machines)[0],
        json!({"machine": "heron", "sessions": 0, "why": "left", "start": "stop-unproved"})
    );
}

// The list a start asks by begins with the machines the node's file
// says it stopped. Where that file can't be read the list isn't
// known, so a machine that left says that it left and nothing of
// its start, as one that reads stopped says nothing of its own.
#[tokio::test]
async fn a_machine_that_left_says_no_start_where_the_file_of_the_stopped_cant_be_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = skiff_beside_osprey(dir.path(), &osprey(Some(0), 0, 600), "exit 0");
    let folder = looks(dir.path());
    fs::create_dir(folder.join(STOPPED)).expect("a folder where the file would be");
    let (start, began) = (line(true, Act::Start, None), Instant::now());
    let leaving = kept_since(&["heron"], began);
    let on = began + ASKED_AGAIN_AFTER;
    let mut machines = said_of(&start, Vec::new());

    (skiff.left_unstarted(
        &start,
        &armed(),
        (&wanting(1), &leaving, on),
        &folder,
        &mut machines,
    ))
    .await;

    assert_eq!(
        written(&machines)[0],
        json!({"machine": "heron", "sessions": 0, "why": "left"})
    );
}
