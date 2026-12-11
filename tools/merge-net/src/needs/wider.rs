//! What `merge-net needs` says at once of a head no gate has passed at,
//! ahead of the evaluation that says which VM tests moved from main:
//! the wider list, each VM test whose area or files the change touches,
//! moved or not.
//!
//! Until 11 December a writer learned which VM tests its change owed a
//! pass of only once its gate was green, since `needs` answers at once
//! only from a gate's record, and started them then: a landing that day
//! waited 17 minutes on two tests named so. The names the evaluation
//! leaves are nearly all among these, so a writer who asks beside its
//! gate may start any of them at once. Whether to is its own call for
//! its own room: one that did not move was run for nothing.

use std::fmt::Write as _;

use crate::SYSTEM;

/// What `needs` says before it asks changed-checks which VM tests moved
/// from `base`: the VM tests the touched areas name (`whole`, patterns
/// where the checks' names aren't `known`) and those that own a file of
/// the change (`owning`), with how one is started beside the gate, and
/// nothing where the change touches neither.
pub fn said(whole: &[String], owning: &[String], base: &str, known: bool) -> String {
    if whole.is_empty() && owning.is_empty() {
        return String::new();
    }
    let mut said = format!(
        "before changed-checks says which moved from {base}, an evaluation of some minutes: \
         the change touches the areas or files of these VM tests, moved or not. Those named \
         at the end are among them, but for one a check that moved, or a lock's input, names \
         alone:\n"
    );
    // Writing to a String can't fail, so each result is dropped.
    if !whole.is_empty() {
        let _ = writeln!(said, "  whole: {}", whole.join(" "));
        if !known {
            let _ = writeln!(
                said,
                "  (the names are patterns: no list of the checks was found to match them \
                 against)"
            );
        }
    }
    if !owning.is_empty() {
        let _ = writeln!(
            said,
            "  by the subtests that reach what it touched: {}",
            owning.join(" ")
        );
    }
    if !whole.is_empty() {
        let _ = writeln!(
            said,
            "one started now runs beside the gate rather than after it, at a clean tree, with \
             nix-offload there --here . checks.{SYSTEM}.NAME, which keeps its pass; one that \
             turns out not to have moved was run for nothing."
        );
    }
    said.push_str(
        "Stopped now and asked again once the gate has passed at this head, this ask reads the \
         gate's record and evaluates nothing.\n",
    );
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(tests: &[&str]) -> Vec<String> {
        tests.iter().map(|&test| test.to_owned()).collect()
    }

    #[test]
    fn a_change_touching_no_vm_test_says_nothing_ahead() {
        assert_eq!(
            said(&[], &[], "origin/main", true),
            "",
            "a change that touches no VM test's area or files was told a list"
        );
    }

    #[test]
    fn the_wider_list_names_each_test_and_how_one_is_started() {
        let said = said(
            &names(&["vm-a", "vm-b"]),
            &names(&["vm-c"]),
            "origin/main",
            true,
        );
        assert!(
            said.contains("  whole: vm-a vm-b\n"),
            "the tests the areas name aren't listed whole: {said}"
        );
        assert!(
            said.contains("  by the subtests that reach what it touched: vm-c\n"),
            "the test owning a file isn't listed by its subtests: {said}"
        );
        assert!(
            said.contains(&format!("nix-offload there --here . checks.{SYSTEM}.NAME")),
            "the command that starts one beside the gate isn't said: {said}"
        );
        assert!(
            said.contains("moved or not") && said.contains("run for nothing"),
            "it doesn't say the list is wider than what moved: {said}"
        );
        assert!(
            !said.contains("patterns"),
            "names that are known are called patterns: {said}"
        );
    }

    #[test]
    fn names_no_list_was_found_for_are_said_to_be_patterns() {
        let said = said(&names(&["vm-desktop-*"]), &[], "origin/main", false);
        assert!(
            said.contains("the names are patterns"),
            "patterns are listed as though they were tests' names: {said}"
        );
    }

    #[test]
    fn a_change_owning_files_alone_is_told_no_command_for_a_whole_test() {
        let said = said(&[], &names(&["vm-c"]), "origin/main", true);
        assert!(
            said.contains("vm-c") && !said.contains("nix-offload"),
            "a test run by its subtests is given the command that runs one whole: {said}"
        );
        assert!(
            said.contains("evaluates nothing"),
            "it doesn't say asking again after the gate costs no evaluation: {said}"
        );
    }
}
