//! Where a sprout that names nothing begins: no machine, no folder
//! and no zone. It begins on its asker's machine where that hold
//! stands in a folder of its work, where the ask names that machine,
//! where the hold may sprout nothing looser than strict, where that
//! machine costs nothing, and where no machine beside may be named.

use super::super::super::super::Shared;
use super::beside::{a_machine, skiff_beside_machines, sprouts};
use super::emptied::marked;
use super::*;
use crate::declared::{Effect, Kind};

/// A lane that names nothing but its words.
fn naming_nothing() -> Value {
    json!({"words": ["plan the trip"]})
}

/// Has `tern` and `wren` say themselves now, so the placing weighs
/// each as a machine heard lately, and `skiff` say whether it is a
/// `cloud` machine, one that costs money, and that it would rather
/// take no work, so the placing ranks both before it.
fn full_beside_two_heard(skiff: &Shared<Memory>, cloud: bool) {
    for mut one in skiff.store.machines() {
        if matches!(one.name.as_str(), "tern" | "wren") {
            let said = one.room.as_mut().expect("it says what it has free");
            said.said_at = jiff::Timestamp::now().to_string();
            skiff.store.put_machine(&one).expect("its record is kept");
        }
    }
    marked(skiff, cloud, Effect::PreferNot);
}

/// Has the hold `5e551011` of `skiff`, whose folder is `home`, stand
/// in its sessions' home, and `skiff` be a cloud machine that is
/// full beside two machines heard lately
/// ([`full_beside_two_heard`]).
fn at_home_and_full(skiff: &mut Shared<Memory>, home: &Path) {
    skiff.launches_home = Some(home.to_owned());
    full_beside_two_heard(skiff, true);
}

/// Asks that `tern` and `wren`, the worker machines beside skiff
/// that a sprout may name, were asked nothing.
fn neither_asked(tern: &Mutex<Vec<Start>>, wren: &Mutex<Vec<Start>>) {
    assert!(
        tern.lock().expect("what tern was asked").is_empty(),
        "tern is asked nothing"
    );
    assert!(
        wren.lock().expect("what wren was asked").is_empty(),
        "wren is asked nothing"
    );
}

// A hold that stands in a folder of its work has its tree there, and
// a lane that names nothing begins in it, however full the machine:
// the tree is nowhere else.
#[tokio::test]
async fn a_lane_naming_nothing_from_a_hold_in_a_folder_of_its_work_begins_in_that_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    full_beside_two_heard(&skiff, true);
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane in its asker's folder begins on skiff: {why}"),
    };
    assert_eq!(
        sprouted.machine, "skiff",
        "it begins where its asker's folder is"
    );
    assert!(given.exists(), "its start is made on skiff");
    neither_asked(&tern, &wren);
}

// A machine that costs nothing holds what was lent with it, which
// may be reached from no cloud machine, so its work is held to it
// and its lane that names nothing is weighed by nothing. Nothing
// tells this one a worker's, so its lane is strict, and is refused
// the sessions' home its fence won't let it write.
#[tokio::test]
async fn a_lane_naming_nothing_on_a_machine_that_costs_nothing_is_placed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    skiff.launches_home = Some(dir.path().to_owned());
    full_beside_two_heard(&skiff, false);
    let refused = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => panic!(
            "a lane on a machine that costs nothing is held to it: it began on {}",
            sprouted.machine
        ),
        Err(why) => why,
    };
    assert!(
        refused.contains("skiff would begin this start at home"),
        "it is answered by skiff, which refuses it its sessions' home: {refused}"
    );
    neither_asked(&tern, &wren);
    assert!(!given.exists(), "and nothing is started on skiff");
}

// A machine an asker names is never changed for another: a lane that
// names its own machine begins there, from its sessions' home too.
#[tokio::test]
async fn a_lane_that_names_its_own_machine_begins_there_from_its_sessions_home() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    at_home_and_full(&mut skiff, dir.path());
    let asked = json!({"words": ["plan the trip"], "on": "skiff"});
    let sprouted = match sprouts(&skiff, asked).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane that names skiff begins on skiff: {why}"),
    };
    assert_eq!(sprouted.machine, "skiff", "it begins on the machine named");
    assert!(given.exists(), "its start is made on skiff");
    neither_asked(&tern, &wren);
}

// A strict lane begins on no machine beside, so one from a hold that
// may sprout nothing looser is weighed by nothing. On its asker's
// machine it would begin in the sessions' home, which a strict fence
// won't let it write, and it is refused saying so.
#[tokio::test]
async fn a_strict_holds_lane_naming_nothing_is_refused_its_sessions_home_and_placed_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = skiff_beside_machines(dir.path());
    let tern = skiff.asks.starting_as("tern", "7e7e7e7e");
    let wren = skiff.asks.starting_as("wren", "3e3e3e3e");
    crate::hold::say_fenced(&skiff.held, "5e551011", Kind::Strict).expect("said strict");
    at_home_and_full(&mut skiff, dir.path());
    let refused = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => panic!(
            "a strict hold's lane is refused its sessions' home: it began on {}",
            sprouted.machine
        ),
        Err(why) => why,
    };
    assert!(
        refused.contains("which its strict fence won't let it write"),
        "it is refused the home its fence won't let it write: {refused}"
    );
    neither_asked(&tern, &wren);
    assert!(!given.exists(), "and nothing is started on skiff");
}

// With no machine beside that a sprout may name, the lane has one
// place to begin, and begins there.
#[tokio::test]
async fn a_lane_naming_nothing_begins_on_its_own_machine_where_none_is_beside_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, given, _) = a_machine(dir.path(), "skiff");
    at_home_and_full(&mut skiff, dir.path());
    let sprouted = match sprouts(&skiff, naming_nothing()).await {
        Ok(sprouted) => sprouted,
        Err(why) => panic!("a lane with nowhere else to begin begins on skiff: {why}"),
    };
    assert_eq!(sprouted.machine, "skiff", "it begins on the one machine");
    assert!(given.exists(), "its start is made on skiff");
}
