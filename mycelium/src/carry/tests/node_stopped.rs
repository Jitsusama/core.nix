//! What a carry says where the node it carries through stopped.
//!
//! A carry waits twice on the machine it carries to: for it to say
//! it holds each done file, and for each start there to run. Where
//! the node of the machine carried from stops in either wait, the
//! carry fails saying so, and whoever reads that line may stand on
//! another machine, where "this machine" is their own. So the node
//! is said by its machine's name, the one the carry is handed as
//! where it runs, in each sentence that is read alone. Each line
//! says that machine and the one carried to by name wherever it
//! speaks of either, and is held whole.

use super::*;

/// How a person takes up again a session that ended, as the lines
/// say it.
const BACK: &str = "`PI_CARRIED_OPEN_HERE=ID pi --session ID`";

#[test]
fn a_node_that_stops_as_done_files_are_waited_for_is_said_by_its_machines_name() {
    let mut realm = realm();
    realm.done_owed = vec![vec!["s-naps02".to_owned()]];
    realm.node = Node::StopsHolding;
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        done,
        Err(Failed { step: Step::Share }),
        "it fails at the share, with nothing started on tern: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!(
            "skiff's node stopped before tern said it holds the done file of NAPS02 as it \
             stands, so no session was started on tern; each waits in skiff's handover. \
             Carry again once skiff's node is back, or take up again where it ended a \
             session that has ended on skiff, with {BACK}, by its id: s-busy01, s-naps02"
        ),
        "its last line names the node that stopped by its machine's name, in each sentence"
    );
}

#[test]
fn a_node_that_stops_as_the_starts_are_waited_for_is_said_by_its_machines_name() {
    let mut realm = Realm {
        silent: ["s-naps02"].map(str::to_owned).into(),
        node: Node::Stops,
        ..realm()
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "it fails past the starts, which it never saw run: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        "NAPS02 started on tern, but skiff's node stopped before it could see them run, so \
         look with `mycelium sessions` once it is back",
        "its last line names the node that stopped by its machine's name"
    );
}

// A machine asked each start first is said, after the stop, what
// it never came to hold: the stop's own words are the same before.
#[test]
fn a_node_that_stops_is_said_by_its_machines_name_ahead_of_what_was_never_held() {
    let mut realm = realm();
    realm.far = Far::StartedFirst;
    realm.done_owed = vec![vec!["s-busy01".to_owned(), "s-naps02".to_owned()]];
    realm.silent = ["s-naps02"].map(str::to_owned).into();
    realm.node = Node::Stops;
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        done,
        Err(Failed { step: Step::Answer }),
        "it fails past the starts, which it never saw run: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        format!(
            "NAPS02 started on tern, but skiff's node stopped before it could see them run, \
             so look with `mycelium sessions` once it is back; tern hasn't said it holds \
             the done file of NAPS02 as it stands on skiff, so its arrival on tern may have \
             nothing whole to begin from; should it never run, take up again where it ended \
             a session that has ended on skiff, with {BACK}, by its id: s-naps02"
        ),
        "its last line names the node that stopped by its machine's name, then what tern \
         never said it holds"
    );
}

// The name is the one the carry is handed as where it runs: carried
// from osprey, the same stop is osprey's node's.
#[test]
fn a_node_that_stops_is_said_by_the_machine_the_carry_is_handed_as_where_it_runs() {
    let mut realm = Realm {
        sessions: vec![session("BUSY01", "osprey", QUEST, "busy", &json!({}))],
        carries: ["s-busy01".to_owned()].into(),
        silent: ["s-busy01".to_owned()].into(),
        node: Node::Stops,
        ..realm()
    };
    let mut lines = Vec::new();
    let mut say = |line: &Value| lines.push(line.clone());
    let done = carry(
        &mut realm,
        QUEST,
        "osprey",
        "tern",
        Asked::Person(false),
        &mut say,
    );
    assert_eq!(
        done.map(|carried| carried.step),
        Err(Failed { step: Step::Answer }),
        "it fails past the start, which it never saw run: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        "BUSY01 started on tern, but osprey's node stopped before it could see them run, so \
         look with `mycelium sessions` once it is back",
        "its last line names the machine the carry was handed as where it runs"
    );
}
