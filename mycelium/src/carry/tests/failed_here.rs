//! What whoever ordered a carry that failed is told of a start that
//! may have been asked.
//!
//! Where a carry fails at a step by which a start may have been
//! asked on the machine it went to, the node of the machine carried
//! from starts nothing again, and says so behind how the carry
//! ended. Whoever is told may stand on another machine, where "this
//! machine" is their own, so that node is said by its machine's
//! name, the one the carry is handed as where it runs.
//!
//! Each sentence says that machine by its name and never "here",
//! which whoever is told would read as where they stand.
//!
//! Ahead of that it says which sessions run again where they were:
//! one runs again and was asked to go on, more run again and were,
//! joined as the crate joins a list in a sentence.

use crate::carry::failed_here_said;

/// What is said of `again`, the sessions that run again on skiff
/// after a carry to tern that asked no start there.
fn ran_again(again: &[&str]) -> String {
    let again: Vec<String> = again.iter().map(|&one| one.to_owned()).collect();
    failed_here_said(("skiff", "tern"), (&again, &[]), false)
}

/// What is said of a start that may have been asked on tern, by the
/// node of the machine `here`.
fn asked_whole(here: &str) -> String {
    format!(
        " A start may have been asked on tern by that step, so {here}'s node starts nothing \
         again: `mycelium sessions` shows where each runs."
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
    let before = " Nothing was started on tern, so BUSY01 and NAPS02 run again on skiff \
                  and were asked to go on.";
    assert_eq!(
        said,
        format!("{before}{}", asked_whole("skiff")),
        "what runs again is said first, and the node by its machine's name after it"
    );
}

#[test]
fn two_sessions_that_run_again_are_said_in_the_plural() {
    assert_eq!(
        ran_again(&["BUSY01", "NAPS02"]),
        " Nothing was started on tern, so BUSY01 and NAPS02 run again on skiff and were \
         asked to go on.",
        "two sessions run again and were asked to go on"
    );
}

#[test]
fn three_sessions_that_run_again_are_each_joined_by_and() {
    assert_eq!(
        ran_again(&["BUSY01", "NAPS02", "QUIET3"]),
        " Nothing was started on tern, so BUSY01 and NAPS02 and QUIET3 run again on skiff \
         and were asked to go on.",
        "three are joined as the crate joins a list in a sentence"
    );
}

#[test]
fn one_session_that_runs_again_is_said_in_the_singular() {
    assert_eq!(
        ran_again(&["BUSY01"]),
        " Nothing was started on tern, so BUSY01 runs again on skiff and was asked to go on.",
        "one session runs again and was asked to go on"
    );
}

#[test]
fn a_session_that_runs_again_is_said_on_the_machine_the_carry_is_handed() {
    let again = ["BUSY01".to_owned()];
    let said = failed_here_said(("osprey", "tern"), (&again, &[]), false);
    assert_eq!(
        said,
        " Nothing was started on tern, so BUSY01 runs again on osprey and was asked to go on.",
        "where it runs again is the machine carried from, by its name"
    );
}

#[test]
fn a_session_that_doesnt_run_again_is_said_on_the_machine_the_carry_is_handed() {
    let not = [("NAPS02".to_owned(), "a hold still names it".to_owned())];
    let said = failed_here_said(("osprey", "tern"), (&[], &not), false);
    assert_eq!(
        said,
        " Nothing was started on tern, and NAPS02 doesn't run again on osprey: a hold still \
         names it.",
        "where it doesn't run again is the machine carried from, by its name"
    );
}
