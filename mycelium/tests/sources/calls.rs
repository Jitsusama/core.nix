//! Each call a source names in backticks, read by its shape, has its
//! row in `tests/calls.md`, run by a case or owed by its keeper.

use std::path::Path;

use super::{declared, outside_its_tests, rows, shape, sources_that_run, src, uncommented};

/// How many of the calls in tests/calls.md no case runs: a number that
/// only falls, lowered by the head that runs one.
const UNRUN: usize = 5;

/// `code` with each string's continuation joined as Rust reads it: a
/// `\` that ends a line, the break and the next line's leading blanks
/// struck.
fn continued(code: &str) -> String {
    let mut joined = String::new();
    for line in code.lines() {
        if joined.ends_with('\\') {
            joined.pop();
            joined.push_str(line.trim_start());
        } else {
            if !joined.is_empty() {
                joined.push('\n');
            }
            joined.push_str(line);
        }
    }
    joined
}

/// The calls `code` names, by their shapes: each «`mycelium …`» set
/// between a pair of backticks on a line, its strings joined first.
fn calls_named(code: &str) -> Vec<String> {
    continued(code)
        .lines()
        .flat_map(|line| line.split('`').skip(1).step_by(2))
        .filter_map(|span| span.strip_prefix("mycelium "))
        .map(shape)
        .collect()
}

// The helpers the case below stands on, held to what they read.
#[test]
fn a_call_is_read_across_a_strings_lines_by_its_shape() {
    let code = "\"say `mycelium --realm {realm} sensed \\\n        --cell {}`, \
                then `mycelium holds <id> end` or `mycelium act NAME --on \
                MACHINE`; not `cells`\"";
    assert_eq!(
        calls_named(code),
        ["--realm _ sensed --cell _", "holds _ end", "act _ --on _"],
        "each call by its words, every filled word struck and every flag kept"
    );
}

// KP0L6A, on the person's «that sort of idiocy should not be
// possible» (11 December 2026): four refusals named a call that did
// not do what their words said, each caught late by a reader. So no
// reader holds it: each call a source names has a row here, with the
// case that runs it from where it is said, or its keeper owing one.
#[test]
fn each_call_a_source_names_is_run_by_a_case_or_owed_by_its_keeper() {
    let mut named = std::collections::BTreeSet::new();
    for path in sources_that_run(&src()) {
        let text = std::fs::read_to_string(&path).expect("a source");
        named.extend(calls_named(&uncommented(&outside_its_tests(&text))));
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/calls.md");
    let table = std::fs::read_to_string(path).expect("the table of calls");
    let rows = rows(&table);
    let listed: std::collections::BTreeSet<&str> = rows.iter().map(|row| row.0).collect();
    let unlisted: Vec<&String> = named
        .iter()
        .filter(|call| !listed.contains(call.as_str()))
        .collect();
    assert!(
        unlisted.is_empty(),
        "each call a source names has a row in tests/calls.md: {unlisted:?}"
    );
    let gone: Vec<&&str> = listed.iter().filter(|row| !named.contains(**row)).collect();
    assert!(
        gone.is_empty(),
        "each row is of a call named still: {gone:?}"
    );
    assert_eq!(rows.len(), listed.len(), "and each call has one row");
    let unsaid: Vec<&str> = rows
        .iter()
        .filter(|(_, by)| !by.starts_with('`') && !by.starts_with("unrun "))
        .map(|row| row.0)
        .collect();
    assert!(
        unsaid.is_empty(),
        "each row names a case in backticks, or `unrun` and a keeper: {unsaid:?}"
    );
    let undeclared: Vec<&str> = rows
        .iter()
        .filter_map(|(_, by)| by.strip_prefix('`')?.strip_suffix('`'))
        .filter(|case| !declared(case))
        .collect();
    assert!(
        undeclared.is_empty(),
        "each case a row names is a test: {undeclared:?}"
    );
    let unrun = rows
        .iter()
        .filter(|(_, by)| by.starts_with("unrun "))
        .count();
    assert_eq!(
        unrun, UNRUN,
        "the calls no case runs number as pinned: it never rises, and \
         where a head runs one, it lowers the pin with it"
    );
}
