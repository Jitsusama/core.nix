//! What `needs` says of the VM tests a change owes by their subtests:
//! those that own a file of it, and those an area of must-run.txt names
//! for a module's source, each said with why it is named. #13722 said
//! the two as one, so a change to the agents daemon's source was told
//! its two tests each own one of its files, which neither does, and was
//! not told which area or files named them.

use std::fmt::Write as _;

use crate::rules::{self, ByArea};

/// The two commands that run `test` by its subtests, each on a line
/// opened by `indent`. run-subtests with no words lists the subtests and
/// runs none, so each test is given as the command that lists them and
/// the one that runs some: on 15 November a session ran each test as
/// named and passed having run nothing.
fn commands(test: &str, indent: &str) -> String {
    format!("{indent}run-subtests --there {test}\n{indent}run-subtests --there {test} <words>\n")
}

/// Name the VM tests that own a file the change touches, each of which is
/// the one written to catch it, so it runs before the merge rather than
/// on main.
pub(super) fn owners(owning: &[String], base: &str, list: &serde_json::Value) -> String {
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
/// the writer's to pick, and only the files say what to pick by.
pub(super) fn areas(named: &[ByArea<'_>], base: &str, list: &serde_json::Value) -> String {
    if named.is_empty() {
        return String::new();
    }
    let mut said = format!(
        "An area of must-run.txt names these VM tests, by their subtests, for files this \
         change touched, and each moved from {base}. None of them owns a file of the change, \
         so pick the subtests by what the change does: list them with the first command, \
         then run the ones that walk what it touched with the second, naming words from \
         that list, since with no words it runs nothing:\n"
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

    #[test]
    fn an_owning_test_is_named_with_the_commands_that_run_its_subtests() {
        // On 15 November a session ran each owning test as named, with no
        // words, and each only listed its subtests and passed.
        let said = owners(
            &["vm-desktop-a".to_owned()],
            "origin/main",
            &serde_json::Value::Null,
        );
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
        let files = [
            "rows/src/place.rs".to_owned(),
            "rows/src/shown.rs".to_owned(),
        ];
        let named = [ByArea {
            area: "rows",
            files: &files,
            tests: vec!["vm-looks", "vm-rows"],
        }];
        let said = areas(&named, "origin/main", &serde_json::Value::Null);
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
                "since with no words it runs nothing:\n  \
                 rows, for rows/src/place.rs rows/src/shown.rs:\n    \
                 vm-looks\n      \
                 run-subtests --there vm-looks\n      \
                 run-subtests --there vm-looks <words>\n    \
                 vm-rows\n      \
                 run-subtests --there vm-rows\n      \
                 run-subtests --there vm-rows <words>\n"
            ),
            "the tests aren't under their area and its files, each with its commands: {said}"
        );
        assert!(
            !said.contains("owns one of its files"),
            "a test that owns no file of the change is said to own one: {said}"
        );
        assert_eq!(
            areas(&[], "origin/main", &serde_json::Value::Null),
            "",
            "a change no such area names a test for was told of one"
        );
    }
}
