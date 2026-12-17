//! What `needs` says of the VM tests a change owes by their subtests:
//! those that own a file of it, and those an area of must-run.txt names
//! for a module's source, each said with why it is named. #13722 said
//! the two as one, so a change to the agents daemon's source was told
//! its two tests each own one of its files, which neither does, and was
//! not told which area or files named them.

use std::fmt::Write as _;

use crate::rules::{self, Area, ByArea, Needs};

/// The two commands that run `test` by its subtests, each on a line
/// opened by `indent`. run-subtests with no words lists the subtests and
/// runs none, so each test is given as the command that lists them and
/// the one that runs some: on 15 November a session ran each test as
/// named and passed having run nothing.
fn commands(test: &str, indent: &str) -> String {
    format!("{indent}run-subtests --there {test}\n{indent}run-subtests --there {test} <words>\n")
}

/// All `needs` says of the tests owed by their subtests: the `owners`
/// of a file of the change, then those an area among `areas` names for
/// what `found` touched, each test said once. One an area names that
/// also owns a file is said as its owner, and one told to run whole is
/// said there alone, so no test is given two ways to run. `moved` says
/// whether what moved from `base` was read, which the areas' tests are
/// said to have done only where it was.
pub(super) fn said(
    owners: &[String],
    (found, areas): (&Needs, &[Area]),
    (base, moved): (&str, bool),
    list: &serde_json::Value,
) -> String {
    let named = found.by_area(areas, owners);
    let mut said = by_owner(owners, base, list);
    said.push_str(&by_area(&named, moved.then_some(base), list));
    said
}

/// Name the VM tests that own a file the change touches, each of which is
/// the one written to catch it, so it runs before the merge rather than
/// on main.
fn by_owner(owning: &[String], base: &str, list: &serde_json::Value) -> String {
    if owning.is_empty() {
        return String::new();
    }
    let mut said = format!(
        "run the subtests that reach what it touched in each VM test that owns one of its \
         files and moved from {base}: list them with the first command, then run those with \
         the second, naming words from them, since with no words it runs nothing:\n"
    );
    // Writing to a String can't fail, so each result is dropped.
    for test in owning {
        let _ = writeln!(said, "  {}", rules::named(test, list));
        said.push_str(&commands(test, "    "));
    }
    said
}

/// Name the VM tests an area of must-run.txt names for the change's
/// files by their subtests, under the area and the files that named
/// them: none owns a file of the change, so which subtests walk it is
/// the writer's to pick, and only the files say what to pick by. They
/// are said to have moved from `moved`, the base, only where that was
/// read. A line names crates other programs read too, so a change may
/// be walked by no subtest, and `ready` holds it all the same: the
/// last sentence says what its writer does then.
fn by_area(named: &[ByArea<'_>], moved: Option<&str>, list: &serde_json::Value) -> String {
    if named.is_empty() {
        return String::new();
    }
    let moved = moved.map_or_else(String::new, |base| format!(", and each moved from {base}"));
    let mut said = format!(
        "An area of must-run.txt names these VM tests, by their subtests, for files this \
         change touched{moved}. None of them owns a file of the change, so pick the subtests \
         by what the change does: list them with the first command, then run the ones that \
         walk what it touched with the second, naming words from that list, since with no \
         words it runs nothing. Where no subtest of a test walks the change, run one of \
         them all the same: ready holds the head until each test has passed by a subtest or \
         whole:\n"
    );
    // Writing to a String can't fail, so each result is dropped.
    for by in named {
        let _ = writeln!(said, "  {}, for {}:", by.area, by.files.join(" "));
        for test in &by.tests {
            let _ = writeln!(said, "    {}", rules::named(test, list));
            said.push_str(&commands(test, "      "));
        }
    }
    said
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn an_owning_test_is_named_with_the_commands_that_run_its_subtests() {
        // On 15 November a session ran each owning test as named, with no
        // words, and each only listed its subtests and passed.
        let said = by_owner(&words("vm-desktop-a"), "origin/main", &Value::Null);
        assert!(
            said.contains("run-subtests --there vm-desktop-a <words>"),
            "the owning test isn't given as a command that runs subtests: {said}"
        );
        assert!(
            said.contains("with no words"),
            "it doesn't warn that no words runs nothing: {said}"
        );
    }

    #[test]
    fn a_test_an_area_names_is_said_under_the_area_and_files_that_named_it() {
        // #13722: a change to the agents daemon's source was told its two
        // tests each own one of its files, and not what named them.
        let files = words("rows/src/place.rs rows/src/shown.rs");
        let named = [ByArea {
            area: "rows",
            files: &files,
            tests: vec!["vm-looks", "vm-rows"],
        }];
        // Main quarantines one of them, which is said beside its name.
        let list = json!([{"test": "vm-rows", "reason": "fails on main", "owner_pr": 7}]);
        let said = by_area(&named, Some("origin/main"), &list);
        assert!(
            said.starts_with(
                "An area of must-run.txt names these VM tests, by their subtests, for files \
                 this change touched, and each moved from origin/main. None of them owns a \
                 file of the change, so pick the subtests by what the change does:"
            ),
            "it doesn't open on what named the tests and how to pick: {said}"
        );
        assert!(
            said.ends_with(
                "since with no words it runs nothing. Where no subtest of a test walks the \
                 change, run one of them all the same: ready holds the head until each test \
                 has passed by a subtest or whole:\n  \
                 rows, for rows/src/place.rs rows/src/shown.rs:\n    \
                 vm-looks\n      \
                 run-subtests --there vm-looks\n      \
                 run-subtests --there vm-looks <words>\n    \
                 vm-rows  (quarantined on main: fails on main; #7 owns it; it runs, but its \
                 failure blocks nothing)\n      \
                 run-subtests --there vm-rows\n      \
                 run-subtests --there vm-rows <words>\n"
            ),
            "the tests aren't under their area and its files, each with its commands, with \
             what to do where none walks the change and what main quarantines: {said}"
        );
        assert!(
            !said.contains("owns one of its files"),
            "a test that owns no file of the change is said to own one: {said}"
        );
        assert_eq!(
            by_area(&[], Some("origin/main"), &Value::Null),
            "",
            "a change no such area names a test for was told of one"
        );
    }

    #[test]
    fn tests_not_known_to_have_moved_are_not_said_to_have() {
        let files = words("rows/src/place.rs");
        let named = [ByArea {
            area: "rows",
            files: &files,
            tests: vec!["vm-rows"],
        }];
        let said = by_area(&named, None, &Value::Null);
        assert!(
            said.starts_with(
                "An area of must-run.txt names these VM tests, by their subtests, for files \
                 this change touched. None of them owns"
            ) && !said.contains("moved from"),
            "tests changed-checks couldn't speak for are said to have moved: {said}"
        );
    }

    /// What `said` makes of a change to `files`, of which `owners` own
    /// one, where every test named moved from main.
    fn told(files: &str, owners: &str) -> String {
        let areas = rules::parse(
            "rows: rows/src/* => vm-rows vm-looks subtests\n\
             looks: looks/* => vm-looks\n",
        )
        .expect("the areas read");
        let known = words("vm-looks vm-owner vm-rows");
        let found = rules::needs(&areas, &words(files), Some(&known));
        let from = ("origin/main", true);
        said(&words(owners), (&found, &areas), from, &Value::Null)
    }

    #[test]
    fn each_test_owed_by_its_subtests_is_said_once_as_the_most_that_is_known_of_it() {
        // The round on #13843: with the tests said another way left
        // uncounted, every case still passed, and a test was told twice.
        let said = told("rows/src/place.rs", "vm-looks vm-owner");
        let (owned, named) = said
            .split_once("An area of must-run.txt names")
            .expect("the tests an area names are said after those that own a file");
        assert!(
            owned.contains("  vm-looks\n") && owned.contains("  vm-owner\n"),
            "a test that owns a file of the change isn't said as its owner: {said}"
        );
        assert!(
            named.contains("    vm-rows\n") && !named.contains("vm-looks"),
            "a test that owns a file of the change is said under the area as well: {said}"
        );
        // One another area runs whole is left to where the whole are said.
        let said = told("looks/a rows/src/place.rs", "");
        assert!(
            said.contains("    vm-rows\n") && !said.contains("vm-looks"),
            "a test told to run whole is told by its subtests as well: {said}"
        );
        assert!(
            !said.contains("owns one of its files"),
            "a change no test owns a file of is told of owners: {said}"
        );
        assert_eq!(
            told("looks/a", ""),
            "",
            "a change owing nothing by subtests was told of some"
        );
    }
}
