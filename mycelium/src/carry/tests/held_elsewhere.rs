//! What a carry says where another holds the done file of a session
//! it told.
//!
//! A done file is held by one carry at a time, or by the node of the
//! machine carried from as it brings that session back. A carry that
//! finds one it counts on held so fails at its push, and whoever
//! reads why may stand on another machine, where "this machine" is
//! their own. So that node is said by its machine's name, the one
//! the carry is handed as where it runs. The line still says "here"
//! of that machine, which is held whole so that a change of it moves
//! these cases too.

use super::*;

/// Why a carry from the machine `here` goes no further where
/// another holds BUSY01's done file.
fn held_whole(here: &str) -> String {
    format!(
        "BUSY01's done file is held by another carry, which starts it where it goes or fails \
         saying so, or by {here}'s node as it brings that session back here, so this carry \
         goes no further"
    )
}

// Carried from skiff, the node that may hold the done file as it
// brings that session back is skiff's.
#[test]
fn a_done_file_another_holds_is_said_with_the_node_by_its_machines_name() {
    let mut realm = Realm {
        held_elsewhere: vec!["s-busy01".to_owned()],
        ..realm()
    };
    let (done, lines) = carried(&mut realm, "tern");
    let failed = Err(Failed { step: Step::Push });
    assert_eq!(done, failed, "it fails at its push: {lines:?}");
    assert_eq!(
        last_said(&lines),
        held_whole("skiff"),
        "its last line says whose node may hold it, by its machine's name"
    );
}

// The name is the one the carry is handed as where it runs, and no
// other word it is handed: carried from osprey, the node is osprey's.
#[test]
fn a_done_file_another_holds_names_the_machine_the_carry_is_handed() {
    let mut realm = Realm {
        sessions: vec![session("BUSY01", "osprey", QUEST, "busy", &json!({}))],
        carries: ["s-busy01".to_owned()].into(),
        held_elsewhere: vec!["s-busy01".to_owned()],
        ..realm()
    };
    let mut lines = Vec::new();
    let mut say = |line: &Value| lines.push(line.clone());
    let done = carry(&mut realm, QUEST, "osprey", "tern", Asked::Person, &mut say);
    let failed = Err(Failed { step: Step::Push });
    assert_eq!(done, failed, "it fails at its push: {lines:?}");
    assert_eq!(
        last_said(&lines),
        held_whole("osprey"),
        "its last line names the machine the carry was handed as where it runs"
    );
}
