//! A run asked in the tree of a quest whose ledger is there and can't
//! be read, or isn't there.

use super::*;

/// What refuses a run `asker` asks in `tree`, a work tree of
/// `quests`, where the ledger of `unread` is there and can't be
/// read.
fn unknown(asker: &str, tree: &Path, quests: &str, unread: &str) -> String {
    let tree = tree.display();
    format!(
        "{asker} asked to run in {tree}, a work tree of {quests}, of which the ledger \
         of {unread} is there and can't be read, so whether {unread} is shared with \
         {asker} isn't known. What mends it is that ledger read again, which is for \
         whoever keeps the machine asked to bring about. No run {asker} asks is let \
         into {tree} until then: {}",
        crate::acts::TELLS
    )
}

/// Lays a folder where `machine` keeps the ledger of `quest`, in
/// place of the ledger there: its read fails, and not as absent.
pub(super) fn lay_unread(machine: &Machine, quest: &str) {
    let ledgers = machine.places.state.join("shared");
    let ledger = ledgers.join(format!("{quest}.json"));
    fs::remove_file(&ledger).expect("the ledger there taken away");
    fs::create_dir(&ledger).expect("a folder at its name");
}

/// The line the log is told of a run `asker` asked in `tree` and
/// refused for the ledger of `quest`, whole, with what fails its
/// read.
fn told(machine: &Machine, asker: &str, tree: &Path, quest: &str) -> String {
    let read = machine.places.ledgers().read(quest);
    let error = read.map(|_| ()).expect_err("no read");
    let tree = tree.display();
    format!(
        "a run {asker} asked in {tree} is refused, the ledger of {quest} being there and \
         unread: {error}"
    )
}

/// Each line the log said since `before` of a ledger there and
/// unread.
fn told_since(before: usize) -> Vec<String> {
    let said = crate::lines::said();
    let unread = |one: &&String| one.contains("being there and unread");
    said[before..].iter().filter(unread).cloned().collect()
}

// A ledger that is there and can't be read was said as a quest that
// isn't shared with the asker, which nothing had read.
#[test]
fn a_run_in_the_tree_of_a_quest_whose_ledger_cant_be_read_is_refused_as_unknown() {
    let machine = Machine::new();
    lay_unread(&machine, SHARED);
    let tree = machine.tree("harbor");
    let before = crate::lines::said().len();
    let refused = machine.ground(&tree, "tern");
    assert_eq!(refused, Err(unknown("tern", &tree, SHARED, SHARED)));
    let line = told(&machine, "tern", &tree, SHARED);
    assert_eq!(told_since(before), [line], "the log is told why, once");
}

// Where every ledger that reads shares its quest with the asker, the
// one that can't be read is all that refuses the run, and is said.
#[test]
fn an_unread_ledger_is_said_where_it_is_all_that_refuses_the_run() {
    let machine = Machine::new();
    machine.cut("both", &["s-near", "s-else"]);
    lay_unread(&machine, OTHER);
    let tree = machine.tree("both");
    let quests = format!("{SHARED}, {OTHER}");
    let before = crate::lines::said().len();
    let refused = machine.ground(&tree, "tern");
    assert_eq!(refused, Err(unknown("tern", &tree, &quests, OTHER)));
    let line = told(&machine, "tern", &tree, OTHER);
    assert_eq!(told_since(before), [line], "the log names that ledger");
}

// A ledger that reads and doesn't share its quest with the asker is
// why its run is refused, whatever other ledger fails its read: the
// asker is told that, and sent to nobody for a mend that would not
// let it in.
#[test]
fn a_quest_that_isnt_shared_refuses_the_run_whatever_ledger_cant_be_read() {
    let machine = Machine::new();
    machine.cut("both", &["s-near", "s-else"]);
    lay_unread(&machine, OTHER);
    let tree = machine.tree("both");
    let before = crate::lines::said().len();
    let refused = machine.ground(&tree, "osprey");
    let wanted = format!(
        "osprey asked to run in {}, a work tree of {SHARED}, {OTHER}, of which {SHARED} \
         isn't shared with osprey",
        tree.display()
    );
    assert_eq!(refused, Err(wanted));
    let told = told_since(before);
    assert!(told.is_empty(), "no ledger is said to the log: {told:?}");
}

// So is one shared with the asker only as a quest above another.
#[test]
fn a_quest_shared_only_as_above_refuses_the_run_whatever_ledger_cant_be_read() {
    let machine = Machine::new();
    machine.cut("beside", &["s-near", "s-above"]);
    machine.works("s-above", ABOVE);
    machine.shares(ABOVE, &["tern"], true);
    lay_unread(&machine, SHARED);
    let tree = machine.tree("beside");
    let refused = machine.ground(&tree, "tern");
    let wanted = format!(
        "tern asked to run in {}, a work tree of {ABOVE}, {SHARED}, shared with tern only \
         as above another: {ABOVE}",
        tree.display()
    );
    assert_eq!(refused, Err(wanted));
}

// Of two ledgers that can't be read, the first in the order of
// their ids is the one said.
#[test]
fn the_first_unread_ledger_in_the_order_of_their_ids_is_the_one_said() {
    let machine = Machine::new();
    machine.cut("both", &["s-near", "s-else"]);
    lay_unread(&machine, SHARED);
    lay_unread(&machine, OTHER);
    let tree = machine.tree("both");
    let quests = format!("{SHARED}, {OTHER}");
    let refused = machine.ground(&tree, "tern");
    assert_eq!(refused, Err(unknown("tern", &tree, &quests, SHARED)));
}

// Where no ledger of the tree's quests reads, nothing read says who
// shares them: a machine with no share is refused as unknown too.
#[test]
fn a_machine_with_no_share_is_refused_as_unknown_where_no_ledger_of_the_tree_reads() {
    let machine = Machine::new();
    lay_unread(&machine, SHARED);
    let tree = machine.tree("harbor");
    let refused = machine.ground(&tree, "osprey");
    assert_eq!(refused, Err(unknown("osprey", &tree, SHARED, SHARED)));
}

// A quest with no ledger is one this machine doesn't share, and is
// refused in the words it was.
#[test]
fn a_run_in_the_tree_of_a_quest_with_no_ledger_is_refused_as_not_shared() {
    let machine = Machine::new();
    let ledgers = machine.places.state.join("shared");
    fs::remove_file(ledgers.join(format!("{SHARED}.json"))).expect("taken away");
    assert_eq!(
        machine.ground(&machine.tree("harbor"), "tern"),
        Err(format!(
            "tern asked to run in {}, a work tree of {SHARED}, none of which is shared \
             with tern",
            machine.tree("harbor").display()
        ))
    );
}

// An id that is no quest's has no ledger: a session whose record
// names one is refused in the words it was, and of no ledger.
#[test]
fn a_run_in_the_tree_of_an_id_that_is_no_quests_is_refused_as_not_shared() {
    let machine = Machine::new();
    machine.works("s-near", "notes");
    let tree = machine.tree("harbor");
    let wanted = format!(
        "tern asked to run in {}, a work tree of notes, none of which is shared with tern",
        tree.display()
    );
    assert_eq!(machine.ground(&tree, "tern"), Err(wanted));
}
