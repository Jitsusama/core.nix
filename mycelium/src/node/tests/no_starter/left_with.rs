//! What the machine a carried lane lands on makes of the starter
//! its arrival said.
//!
//! A carry's line keeps the cell that asked a start relayed to the
//! machine the lane leaves, so the arrival says that cell and the
//! landing node's book keeps it as the starter the session left
//! with. These hold that node to what it does by any starter its
//! book names: it lists the lane as started by that cell, and tells
//! the cell of the lane's loss where the cell runs on its own
//! machine, and nobody where it runs on another.

use super::super::told_lost::{booked, ended_here, runs_here, started, told_lost};
use super::super::*;

/// The hold the lane arrived in on skiff.
const HELD: &str = "5e551011";

/// Skiff's book in `dir` keeping [`HELD`] as the arrival of a
/// session tern carried here, over a link a key proved, which left
/// started by `OAR001`.
fn arrived_started_by_the_oar(dir: &Path) {
    let arrival = json!({"by": "Person", "started_by": null, "arrives": true,
                         "relayed_from": "tern", "relay_proven": true,
                         "left_started_by": "OAR001"});
    booked(dir, "skiff", HELD, &arrival);
}

/// Stands the lane's session in `store` as one of skiff's, held as
/// [`HELD`], its program living or not.
fn lane(store: &Memory, dir: &Path, lives: bool) {
    let says = json!({"session": "0e51", "addresses": ["LANE01"], "groups": [],
                          "busy": false, "state": "listening",
                          "at": jiff::Timestamp::now().to_string(),
                          "owner": {"pid": 4242},
                          "wake": dir.join("held").join(format!("{HELD}.wake"))});
    store.start_here("0e51", says, lives);
}

/// Has the lane's program end killed, as its holder keeps it, and
/// skiff's node look for the lost.
fn killed(skiff: &Shared<Memory>, store: &Memory, dir: &Path) {
    fs::remove_file(dir.join("held").join(format!("{HELD}.json"))).expect("its record goes");
    ended_here(dir, HELD, 0, &json!({"signal": 9}));
    lane(store, dir, false);
    skiff.read_sessions();
    skiff.tell_idle();
}

// The book names the cell an arrival said as the starter of the hold
// the lane landed in, so the node lists the lane as that cell's and
// tells it when the lane is lost, as of any lane a cell started
// here.
#[tokio::test]
async fn a_lane_that_arrived_started_by_a_cell_is_listed_as_its_and_its_loss_told_it_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    arrived_started_by_the_oar(dir.path());
    let store = Memory::default();
    runs_here(&store, "OAR001");
    let (holder, program) = holds_for_real(&dir.path().join("held"), HELD);
    let _let_go = LetGo(vec![holder, program]);
    lane(&store, dir.path(), true);
    let skiff = started(dir.path(), &store);

    let sessions = skiff.lock().state.sessions();
    let listed = skiff.as_counted(&sessions);
    let its = listed.iter().find(|one| one.id == "0e51");
    assert_eq!(
        its.and_then(|one| one.started_by.as_deref()),
        Some("OAR001"),
        "the lane is listed as started by the cell its arrival said"
    );
    assert_eq!(
        told_lost(&store).len(),
        0,
        "nothing is told of one that runs"
    );

    killed(&skiff, &store, dir.path());
    let told = told_lost(&store);
    assert_eq!(told.len(), 1, "its starter is told of its loss: {told:?}");
    assert!(
        told[0].contains(&format!("LANE01 on skiff, held {HELD}")),
        "by its address and where it was held: {}",
        told[0]
    );
}

// A loss is told to a cell that runs on the node's own machine, and
// the starter of a carried lane most often runs on another: the lane
// is listed as its all the same, and its loss is told to nobody
// here.
#[tokio::test]
async fn the_loss_of_a_lane_that_arrived_is_told_to_no_starter_that_runs_on_another_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    arrived_started_by_the_oar(dir.path());
    let store = Memory::default();
    let cell = json!({"session": "s-oar", "addresses": ["OAR001"], "groups": [],
                      "busy": false, "state": "listening",
                      "at": jiff::Timestamp::now().to_string()});
    store.start_elsewhere("s-oar", "osprey", cell);
    let (holder, program) = holds_for_real(&dir.path().join("held"), HELD);
    let _let_go = LetGo(vec![holder, program]);
    lane(&store, dir.path(), true);
    let skiff = started(dir.path(), &store);

    let sessions = skiff.lock().state.sessions();
    let listed = skiff.as_counted(&sessions);
    let its = listed.iter().find(|one| one.id == "0e51");
    assert_eq!(
        its.and_then(|one| one.started_by.as_deref()),
        Some("OAR001"),
        "the lane is listed as started by the cell its arrival said"
    );

    killed(&skiff, &store, dir.path());
    let told = told_lost(&store);
    assert!(
        told.is_empty(),
        "no cell on skiff started it, so nobody here is told: {told:?}"
    );
}
