//! What `merge-net needs` says at once of a head no gate has passed at,
//! ahead of the evaluation that says which VM tests moved from main:
//! the wider list, each VM test whose area or files the change touches,
//! moved or not.
//!
//! Until 11 December a writer learned which VM tests its change owed a
//! pass of only once its gate was green, since `needs` answers at once
//! only from a gate's record, and started them then. The names the
//! evaluation leaves are nearly all among these, so a writer who asks
//! what the change `touched` while its gate runs may start any of them
//! at once, and the ask evaluates nothing. Whether to is its own call
//! for its own room: one that did not move was run for nothing.

use std::fmt::Write as _;

use crate::SYSTEM;
use crate::rules::{Area, Needs};

/// The tests of timing, by how their names begin: each runs with
/// nothing beside it on its machine (`must-run.txt`'s pace area).
const PACE: &str = "vm-desktop-keeps-pace";

/// Whether `needs` says the wider list: where no gate's record `kept`
/// says what moved, and `ready` didn't ask, whose `needs` answers it
/// alone.
pub fn owed(kept: bool, by_ready: bool) -> bool {
    !kept && !by_ready
}

/// What is owed that the wider list can't hold: `lock` where a lock was
/// let through, whose inputs only a gate's record or an evaluation
/// reads.
fn beyond(lock: bool) -> &'static str {
    if lock {
        "any that only a check that moved or the lock's inputs name, and any the change adds"
    } else {
        "any that only a check that moved names, and any the change adds"
    }
}

/// What `needs` says before it asks changed-checks which VM tests moved
/// from `base`, and all it says where only what the change `touched` is
/// asked: the VM tests the touched areas name (`wide`'s, patterns where
/// the checks' names aren't `known`), the areas to send one through,
/// and those owed by their subtests, with how one is started while the
/// gate runs: those that own a file of the change (`owning`) and those
/// an area among `areas` names for a module's source, each such area
/// said with the files that named its tests, since none of them owns a
/// file of the change and a writer told the names alone can't tell why
/// it owes them. One the list names whole is left out of those, as the
/// whole answer leaves it: round 53 on #13909 found it listed both
/// ways here, with nothing under it to say why. A plain ask of a change
/// that touches none says nothing ahead.
pub fn said(
    (wide, owning, known): (&Needs, &[String], bool),
    areas: &[Area],
    base: &str,
    lock: bool,
    touched: bool,
) -> String {
    let beyond = beyond(lock);
    let mut owed = wide.by_subtests(owning);
    owed.retain(|test| !wide.runs_whole(test));
    if wide.tests.is_empty() && wide.there.is_empty() && owed.is_empty() {
        if !touched {
            return String::new();
        }
        return format!(
            "the change touches no VM test's area or files. It may still owe {beyond}: \
             merge-net needs says those from the gate's record, once the gate has passed at \
             this head.\n"
        );
    }
    let mut said = if touched {
        format!(
            "the change touches the areas or files of these VM tests, moved from {base} or \
             not. Those it owes a pass of before it merges are among them, but for {beyond}. \
             Which they are, merge-net needs says from the gate's record once the gate has \
             passed at this head, asked at a tree with no edits, and before that by an \
             evaluation of some minutes:\n"
        )
    } else {
        format!(
            "before changed-checks says which moved from {base}, an evaluation of some \
             minutes: the change touches the areas or files of these VM tests, moved or not. \
             Those named at the end are among them, but for {beyond}:\n"
        )
    };
    // Writing to a String can't fail, so each result is dropped.
    if !wide.tests.is_empty() {
        let _ = writeln!(said, "  whole: {}", wide.tests.join(" "));
        if !known {
            let _ = writeln!(
                said,
                "  (the names are patterns: no list of the checks was found to match them \
                 against)"
            );
        }
    }
    if !owed.is_empty() {
        let _ = writeln!(
            said,
            "  by the subtests that reach what it touched: {}",
            owed.join(" ")
        );
    }
    for by in wide.by_area(areas, owning) {
        let (tests, files) = (by.tests.join(" "), by.files.join(" "));
        let _ = writeln!(said, "    {} names {tests}, for {files}", by.area);
    }
    for area in &wide.there {
        let _ = writeln!(
            said,
            "  one VM test sent through the changed {area}, end to end, as the whole answer \
             says how"
        );
    }
    if !wide.tests.is_empty() {
        let _ = writeln!(
            said,
            "one started now runs while the gate does rather than after it, at a tree with no \
             edits, with nix-offload there --here . checks.{SYSTEM}.NAME; its pass is kept \
             unless main's quarantine list names the test whole, and one that turns out not \
             to have moved was run for nothing."
        );
    }
    if wide.tests.iter().any(|test| test.starts_with(PACE)) {
        let _ = writeln!(
            said,
            "{PACE} and {PACE}-in-places are tests of timing, each run with nothing beside \
             it on its machine: on a machine that runs the gate, neither starts until the \
             gate has ended."
        );
    }
    if !touched {
        said.push_str(
            "A gate that passes at this head leaves a record that this ask, made again at a \
             tree with no edits, reads in place of evaluating; merge-net needs --touched says \
             this list alone and evaluates nothing.\n",
        );
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(tests: &[&str]) -> Vec<String> {
        tests.iter().map(|&test| test.to_owned()).collect()
    }

    fn wide(tests: &[&str]) -> Needs {
        Needs {
            tests: names(tests),
            ..Needs::default()
        }
    }

    #[test]
    fn the_list_is_owed_only_where_no_record_answers_and_ready_did_not_ask() {
        assert!(
            owed(false, false),
            "a head no gate passed at, asked by a writer, was told no list"
        );
        assert!(
            !owed(true, false),
            "a head whose gate's record answers was told the wider list over it"
        );
        assert!(
            !owed(false, true),
            "ready's own ask, which reads the answer alone, was told the wider list"
        );
    }

    #[test]
    fn a_plain_ask_touching_no_vm_test_says_nothing_ahead() {
        assert_eq!(
            said((&wide(&[]), &[], true), &[], "origin/main", false, false),
            "",
            "a change that touches no VM test's area or files was told a list"
        );
    }

    #[test]
    fn an_ask_of_what_it_touched_that_touches_none_says_so_and_what_may_be_owed_still() {
        let said = said((&wide(&[]), &[], true), &[], "origin/main", true, true);
        assert!(
            said.starts_with("the change touches no VM test's area or files."),
            "an ask that names nothing said nothing, or said a list: {said}"
        );
        assert!(
            said.contains("the lock's inputs"),
            "a lock let through isn't said to name what only the record holds: {said}"
        );
    }

    #[test]
    fn the_wider_list_names_each_test_and_how_one_is_started() {
        let said = said(
            (&wide(&["vm-a", "vm-b"]), &names(&["vm-c"]), true),
            &[],
            "origin/main",
            false,
            false,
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
            "the command that starts one while the gate runs isn't said: {said}"
        );
        assert!(
            said.contains("moved or not") && said.contains("run for nothing"),
            "it doesn't say the list is wider than what moved: {said}"
        );
        assert!(
            said.contains("any the change adds") && !said.contains("the lock's inputs"),
            "what the list can't hold is said wrongly of a change that moves no lock: {said}"
        );
        assert!(
            said.contains("unless main's quarantine list names the test whole"),
            "a pass is promised kept for a test main quarantines: {said}"
        );
        assert!(
            !said.contains("patterns") && !said.contains(PACE),
            "known names are called patterns, or a test of timing is spoken of: {said}"
        );
    }

    #[test]
    fn a_plain_ask_says_how_to_ask_without_evaluating_and_an_ask_of_the_touched_does_not() {
        let asked = |touched| {
            said(
                (&wide(&["vm-a"]), &[], true),
                &[],
                "origin/main",
                false,
                touched,
            )
        };
        let plain = asked(false);
        assert!(
            plain.starts_with("before changed-checks says which moved from origin/main")
                && plain.contains("merge-net needs --touched says this list alone"),
            "a plain ask doesn't say the ask that evaluates nothing: {plain}"
        );
        assert!(
            plain.contains("made again at a tree with no edits"),
            "it promises a record read at a tree with edits, which reads none: {plain}"
        );
        let touched = asked(true);
        assert!(
            touched.starts_with("the change touches the areas or files of these VM tests")
                && !touched.contains("--touched"),
            "an ask of what it touched is sent to ask the same again: {touched}"
        );
    }

    #[test]
    fn a_test_of_timing_is_said_to_wait_for_the_gate_on_its_machine() {
        let said = said(
            (&wide(&["vm-desktop-keeps-pace", "vm-x"]), &[], true),
            &[],
            "origin/main",
            false,
            true,
        );
        assert!(
            said.contains("neither starts until the gate has ended"),
            "a test of timing is given the command and no word of running alone: {said}"
        );
    }

    #[test]
    fn names_no_list_was_found_for_are_said_to_be_patterns() {
        let said = said(
            (&wide(&["vm-desktop-*"]), &[], false),
            &[],
            "origin/main",
            false,
            false,
        );
        assert!(
            said.contains("the names are patterns"),
            "patterns are listed as though they were tests' names: {said}"
        );
    }

    #[test]
    fn a_change_owning_files_alone_is_told_no_command_for_a_whole_test() {
        let said = said(
            (&wide(&[]), &names(&["vm-c"]), true),
            &[],
            "origin/main",
            false,
            false,
        );
        assert!(
            said.contains("vm-c") && !said.contains("nix-offload"),
            "a test run by its subtests is given the command that runs one whole: {said}"
        );
    }

    #[test]
    fn a_test_an_area_names_by_its_subtests_is_listed_with_the_area_and_files_that_named_it() {
        // The round on #13843: the whole answer said what named such a
        // test, and this list, read first, gave its name alone.
        let areas = crate::rules::parse(
            "rows: rows/src/* => vm-rows vm-looks subtests\n\
             boot: boot/* => vm-boot\n",
        )
        .expect("the areas read");
        let files = names(&["boot/a", "rows/src/place.rs"]);
        let wide = crate::rules::needs(&areas, &files, None);
        let owning = names(&["vm-looks", "vm-owner"]);
        let said = said((&wide, &owning, false), &areas, "origin/main", false, true);
        assert!(
            said.contains(
                "  by the subtests that reach what it touched: vm-looks vm-owner vm-rows\n    \
                 rows names vm-rows, for rows/src/place.rs\n"
            ),
            "a test an area names isn't listed under the area and files that named it, or \
             one that owns a file of the change is: {said}"
        );
        assert!(
            !said.contains("boot names"),
            "an area whose tests run whole is said as one that names subtests: {said}"
        );
        // One an area runs whole is listed whole alone, an owner of a
        // file among them, and by a pattern where no names are known.
        let areas = crate::rules::parse(
            "rows: rows/src/* => vm-rows vm-looks subtests\n\
             looks: looks/* => vm-look*\n",
        )
        .expect("the areas read");
        let files = names(&["looks/a", "rows/src/place.rs"]);
        let wide = crate::rules::needs(&areas, &files, None);
        let said = super::said((&wide, &owning, false), &areas, "origin/main", false, true);
        assert!(
            said.contains(
                "  whole: vm-look*\n  (the names are patterns: no list of the checks was \
                 found to match them against)\n  by the subtests that reach what it touched: \
                 vm-owner vm-rows\n    rows names vm-rows, for rows/src/place.rs\n"
            ),
            "a test listed whole is listed by its subtests as well: {said}"
        );
    }

    #[test]
    fn an_area_to_send_a_test_through_is_said_with_the_list() {
        let through = Needs {
            there: names(&["nix-offload"]),
            ..Needs::default()
        };
        let said = said((&through, &[], true), &[], "origin/main", false, true);
        assert!(
            said.contains("one VM test sent through the changed nix-offload, end to end"),
            "the step a change to a tool every test goes through owes is left out: {said}"
        );
    }
}
