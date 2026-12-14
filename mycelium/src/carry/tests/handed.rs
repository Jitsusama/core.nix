//! What a carry says as it hands sessions on to its node.
//!
//! A carry whose node carries its sessions on ends before they
//! arrive, and its last line says where the carry goes on and how
//! to see it land. Whoever reads that line may stand on another
//! machine, where «this machine» is their own, so the node is said
//! by its machine's name: the one the carry is handed as where it
//! runs, never a word of whoever asked it. Beside a machine's name
//! «not here» would read as that machine, so the line says the
//! carry doesn't go on in this command.

use super::*;

/// How the line ends where a cell ordered the carry, or a session
/// asked its own.
const FINDING: &str = "where it fails, that node tells whoever ordered it the step and why, as \
                       a finding";

/// What a carry to tern says as it hands `told` on to the node of
/// the machine `here`, `failing` being what that node does of one
/// that fails.
fn handed_whole(told: &str, here: &str, failing: &str) -> String {
    format!(
        "{told} told; the carry goes on in {here}'s node, not in this command: once each has \
         carried and ended, that node carries the rest and starts it on tern. It has landed \
         when `mycelium sessions` shows it on tern; {failing}, and its log says each step, on \
         lines starting with the session's address and `carried by`"
    )
}

#[test]
fn an_ordered_carry_handed_on_whole_says_its_node_by_its_machines_name() {
    let mut realm = Realm {
        by: Some("WCJQSG".to_owned()),
        carrying_on: ["BUSY01", "NAPS02"].map(str::to_owned).into(),
        ..realm()
    };
    let (done, lines) = ordered(&mut realm);
    assert_eq!(
        done.map(|carried| carried.step),
        Ok("handed"),
        "the node carries each on: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        handed_whole("BUSY01, NAPS02", "skiff", FINDING),
        "its last line says whose node the carry goes on in, by its machine's name"
    );
}

// A session's own carry can't end its session while it runs below
// it, so it hands itself on in the words an ordered carry does.
#[test]
fn a_sessions_own_carry_handed_on_says_its_node_by_its_machines_name() {
    let mut realm = realm();
    let (done, lines) = itself(&mut realm, "s-busy01");
    assert_eq!(
        done.map(|carried| carried.step),
        Ok("handed"),
        "the node carries it on: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        handed_whole("BUSY01", "skiff", FINDING),
        "its last line says whose node the carry goes on in, by its machine's name"
    );
}

// Nobody ordered the person's carry, so its line says what the node
// does where nothing starts on tern: it runs each again on the
// machine they left, said by its name too.
#[test]
fn a_persons_carry_handed_on_says_on_which_machine_its_node_runs_each_again() {
    let mut realm = Realm {
        sessions: vec![session("BUSY01", "skiff", QUEST, "busy", &json!({}))],
        carries: ["s-busy01".to_owned()].into(),
        carrying_on: ["BUSY01".to_owned()].into(),
        ..realm()
    };
    let (done, lines) = carried(&mut realm, "tern");
    assert_eq!(
        done.map(|carried| carried.step),
        Ok("handed"),
        "the node carries it on: {lines:?}"
    );
    let again = "where nothing starts there, that node runs each again on skiff and asks it to \
                 go on";
    assert_eq!(
        last_said(&lines),
        handed_whole("BUSY01", "skiff", again),
        "its last line says on which machine its node runs each again"
    );
}

// Where the node carries on only some, the command carries the rest
// itself, and the line between the two says whose node took the
// first.
#[test]
fn a_carry_handed_on_in_part_says_whose_node_carries_the_rest_on() {
    let mut realm = Realm {
        by: Some("WCJQSG".to_owned()),
        carrying_on: ["BUSY01".to_owned()].into(),
        ..realm()
    };
    let (_done, lines) = ordered(&mut realm);
    let said: Vec<&str> = (lines.iter())
        .filter_map(|line| line["said"].as_str())
        .collect();
    assert!(
        said.contains(&"BUSY01: skiff's node carries the rest on"),
        "a line says whose node carries BUSY01 on, by its machine's name: {said:?}"
    );
}

// The name is the one the carry is handed as where it runs: carried
// from osprey, the same order says osprey's node.
#[test]
fn a_carry_handed_on_names_the_machine_it_is_handed_as_where_it_runs() {
    let mut realm = Realm {
        by: Some("WCJQSG".to_owned()),
        sessions: vec![session("BUSY01", "osprey", QUEST, "busy", &json!({}))],
        carries: ["s-busy01".to_owned()].into(),
        carrying_on: ["BUSY01".to_owned()].into(),
        ..realm()
    };
    let mut lines = Vec::new();
    let done = carry(
        &mut realm,
        QUEST,
        "osprey",
        "tern",
        Asked::Ordered("it needs the camera"),
        &mut |line: &Value| lines.push(line.clone()),
    );
    assert_eq!(
        done.map(|carried| carried.step),
        Ok("handed"),
        "the node carries it on: {lines:?}"
    );
    assert_eq!(
        last_said(&lines),
        handed_whole("BUSY01", "osprey", FINDING),
        "its last line names the machine the carry was handed as where it runs"
    );
}
