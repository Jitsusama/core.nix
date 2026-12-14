//! What whoever ordered a carry that failed is told of a start that
//! may have been asked.
//!
//! Where a carry fails at a step by which a start may have been
//! asked on the machine it went to, the node of the machine carried
//! from starts nothing again, and says so behind how the carry
//! ended. Whoever is told may stand on another machine, where «this
//! machine» is their own, so that node is said by its machine's
//! name, the one the carry is handed as where it runs.

use crate::carry::failed_here_said;

/// What is said of a start that may have been asked on tern, by the
/// node of the machine `here`.
fn asked_whole(here: &str) -> String {
    format!(
        " A start may have been asked on tern by that step, so {here}'s node starts nothing \
         again here: `mycelium sessions` shows where each runs."
    )
}

#[test]
fn a_start_that_may_have_been_asked_is_said_with_the_node_by_its_machines_name() {
    let said = failed_here_said(("skiff", "tern"), (&[], &[]), true);
    assert_eq!(
        said,
        asked_whole("skiff"),
        "the node that starts nothing again is said by its machine's name"
    );
}

#[test]
fn a_start_that_may_have_been_asked_names_the_machine_the_carry_is_handed() {
    let said = failed_here_said(("osprey", "tern"), (&[], &[]), true);
    assert_eq!(
        said,
        asked_whole("osprey"),
        "the name is the machine carried from, whichever it is"
    );
}

// The node sets `asked` alone; the order holds where both are set.
#[test]
fn a_start_that_may_have_been_asked_is_said_last_behind_the_sessions_that_run_again() {
    let again = ["BUSY01".to_owned(), "NAPS02".to_owned()];
    let said = failed_here_said(("skiff", "tern"), (&again, &[]), true);
    let before = " Nothing was started on tern, so BUSY01, NAPS02 runs again here, on skiff, \
                  and was asked to go on.";
    assert_eq!(
        said,
        format!("{before}{}", asked_whole("skiff")),
        "what runs again is said first, and the node by its machine's name after it"
    );
}
