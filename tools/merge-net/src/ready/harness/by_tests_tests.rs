//! The cases of main's list of what the tests that reach a path
//! speak for: which paths both moved it lets a merged run weigh,
//! whose copy is read, which line of the run's file is asked for
//! them, and what a head let by is told.

use std::fs;
use std::path::Path;

use super::super::merged::tests::{Listed, Two, crossed_at, kept, laid};
use super::super::merged::{Unweighed, lets};

/// The list of what main gives to the rules alone, by its name among
/// the harness's scripts, and this one's.
const BY_RULES: &str = "both-moved-by-rules.txt";
const BY_TESTS: &str = "both-moved-by-tests.txt";

/// A helper several tests import, under the harness's folder.
const HELPER: &str = "tests/support/node.ts";

/// Every file with a name of TypeScript's under the tests' folder.
const NAMED: &str = "tests/**/*.ts\n";

/// How a head let by is told of the paths both moved, where each is
/// the tests' to speak for.
const TOLD: &str = "origin's main has moved harness/ since the head left it, 1 path(s) of it \
                    the head moved too, each given by main's \
                    harness/scripts/both-moved-by-tests.txt to the tests that reach it, and no \
                    other, and main's rules passed over the folder git makes of the two, ";

/// The lines a run that weighed `two`'s head with `main` leaves
/// where `tests` test files ended 0 over what git made, and the
/// three of a run that ran none.
fn left(two: &Two, main: &str, tests: Option<usize>) -> String {
    let ended = tests.map_or_else(String::new, |count| format!("tests {count} rc=0\n"));
    two.line(main)
        .replace("\nrc=0\n", &format!("\n{ended}rc=0\n"))
}

/// What a run that weighed `two`'s head with its main says, `tests`
/// test files having ended 0 there, its file laid in a folder named
/// for `case`, the repository taken away.
fn weighed(two: &Two, case: &str, tests: Option<usize>) -> Result<String, Unweighed> {
    let folder = laid(case, &two.head, &left(two, &two.main, tests));
    let said = lets(&two.repo, &two.head, &two.main, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&two.repo).unwrap();
    said
}

#[test]
fn a_test_file_both_moved_is_weighed_where_mains_own_list_gives_it_to_the_tests() {
    let spaced = "# what the tests that reach a path speak for\n\n  tests/**/*.ts  \n";
    for (case, list) in [
        ("tests-named", spaced),
        ("tests-single", "tests/support/node.ts\n"),
    ] {
        let two = crossed_at(case, &[HELPER], &[(BY_TESTS, list)], &[]);
        let told =
            weighed(&two, case, Some(3)).expect("a path main gives to its tests kept a run back");
        assert!(
            told.starts_with(TOLD)
                && told.contains(
                    "; that main's copies ran, of the gate and of the rules, and that 3 test \
                     file(s) reaching a path so given ended 0 there, is its writer's word, and"
                ),
            "{case}: a head let by over a test file both moved isn't told how many the \
             tests hold, how many tests ended 0, or whose word it is that they ran: {told}"
        );
    }
}

#[test]
fn a_path_mains_list_gives_to_no_test_is_weighed_by_no_run() {
    // The head's word for what the tests hold gives nothing, a star
    // stops at a slash, a list of comments names no path, a file of
    // the source is no test's, and the rules' own folder stays theirs.
    let rule = "tests/package/code/rule.test.ts";
    let cases: [(&str, &str, Listed<'_>, Listed<'_>); 6] = [
        ("tests-none", HELPER, &[], &[]),
        ("tests-heads", HELPER, &[], &[(BY_TESTS, NAMED)]),
        ("tests-shallow", HELPER, &[(BY_TESTS, "tests/*.ts\n")], &[]),
        ("tests-unnamed", HELPER, &[(BY_TESTS, "# none yet\n")], &[]),
        ("tests-source", "lib/node.ts", &[(BY_TESTS, NAMED)], &[]),
        ("tests-rule", rule, &[(BY_TESTS, NAMED)], &[]),
    ];
    for (case, file, mains, heads) in cases {
        let said = weighed(&crossed_at(case, &[file], mains, heads), case, None);
        let of = format!(
            "both moved 1 path(s) of harness/ since the head left main, such as harness/{file}"
        );
        assert!(
            matches!(&said, Err(Unweighed::Never(why)) if *why == of),
            "{case}: a path main's list gives to no test was let by: {said:?}"
        );
    }
}

#[test]
fn a_path_both_lists_name_is_the_rules_and_each_list_is_counted_apart() {
    let rules = "origin's main has moved harness/ since the head left it, 1 path(s) of it the \
                 head moved too, each given to the rules alone by main's \
                 harness/scripts/both-moved-by-rules.txt, ";
    let both: Listed<'_> = &[(BY_RULES, "tests/support/*.ts\n"), (BY_TESTS, NAMED)];
    let told = weighed(
        &crossed_at("tests-both", &[HELPER], both, &[]),
        "tests-both",
        None,
    )
    .expect("a path both lists name kept a run back");
    assert!(
        told.starts_with(&format!(
            "{rules}and no other, and main's rules passed over "
        )) && told.contains("of the gate and of the rules, is its writer's word"),
        "a path both lists name wasn't counted as the rules' own: {told}"
    );
    // One path of each kind, both moved.
    let each: Listed<'_> = &[(BY_RULES, "data/*.txt\n"), (BY_TESTS, NAMED)];
    let two = crossed_at("tests-each", &["data/list.txt", HELPER], each, &[]);
    let told = weighed(&two, "tests-each", Some(1)).expect("a path of each list kept a run back");
    assert!(
        told.starts_with(&format!(
            "{rules}1 more, each given by main's harness/scripts/both-moved-by-tests.txt to \
             the tests that reach it, and no other, and main's rules passed over "
        )),
        "a head let by over a path of each list isn't told each count: {told}"
    );
}

#[test]
fn a_tests_list_naming_a_path_beside_the_harness_is_read_by_nothing() {
    for pattern in ["/harness/tests/a.ts", "tests/../../beside.ts", ":(glob)**"] {
        let list = format!("{NAMED}{pattern}\n");
        let two = crossed_at(
            "tests-outside",
            &[HELPER],
            &[(BY_TESTS, list.as_str())],
            &[],
        );
        let said = weighed(&two, "tests-outside", None);
        let of = format!(
            "origin's main's harness/scripts/both-moved-by-tests.txt holds the pattern \
             {pattern}, which is no path under harness/, so the list is read by nothing"
        );
        assert!(
            matches!(&said, Err(Unweighed::Never(why)) if *why == of),
            "a tests list holding the pattern {pattern} wasn't refused whole: {said:?}"
        );
    }
}

#[test]
fn a_runs_file_counts_the_tests_that_ended_zero_only_where_a_path_both_moved_is_theirs() {
    // A run that ran no test says nothing of the path the tests hold.
    let two = crossed_at("tests-unsaid", &[HELPER], &[(BY_TESTS, NAMED)], &[]);
    let file = format!("merged-{}.log", two.head.get(..8).unwrap());
    let unsaid = weighed(&two, "tests-unsaid", None);
    let of = format!(
        "its {file} says of no test that it ended 0, and both moved 1 path(s) main's \
         harness/scripts/both-moved-by-tests.txt gives to the tests that reach them, such \
         as harness/{HELPER}: lay the run again on a main whose run leaves the line \
         `tests N rc=0`"
    );
    assert!(
        matches!(&unsaid, Err(Unweighed::Not(why)) if why.ends_with(&of)),
        "a run whose file counts no test let a head by over a path the tests hold: \
         {unsaid:?}"
    );
    // A run counts tests where both moved only a path the rules hold.
    let rules: Listed<'_> = &[(BY_RULES, "data/*.txt\n"), (BY_TESTS, NAMED)];
    let two = crossed_at("tests-unasked", &["data/list.txt"], rules, &[]);
    let file = format!("merged-{}.log", two.head.get(..8).unwrap());
    let unasked = weighed(&two, "tests-unasked", Some(2));
    let of = format!(
        "its {file} says 2 test file(s) ended 0, and both moved no path main's \
         harness/scripts/both-moved-by-tests.txt gives to the tests that reach it, so no \
         run of main's leaves that line: lay the run again"
    );
    assert!(
        matches!(&unasked, Err(Unweighed::Not(why)) if why.ends_with(&of)),
        "a run whose file counts tests none of which a path both moved asks for let a \
         head by: {unasked:?}"
    );
}

/// Writes `text` to the helper in `repo` and commits it: the commit.
fn rewrote(repo: &Path, text: &str) -> String {
    fs::write(repo.join("harness").join(HELPER), text).unwrap();
    kept(repo)
}

#[test]
fn a_file_the_tests_speak_for_that_git_cant_join_or_main_moved_since_lets_no_head_by() {
    // Main moves the helper again after the run weighed it.
    let two = crossed_at("tests-past", &[HELPER], &[(BY_TESTS, NAMED)], &[]);
    let later = rewrote(&two.repo, "one\ntwo\nthree\nmain's again\nfive\nmain's\n");
    let folder = laid("tests-past", &two.head, &left(&two, &two.main, Some(2)));
    let since = lets(&two.repo, &two.head, &later, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&two.repo).unwrap();
    let of = format!(
        "origin's main has since moved 1 path(s) of harness/ that the head moved too, such \
         as harness/{HELPER}, which no rules read beside the head's: lay the run again"
    );
    assert!(
        matches!(&since, Err(Unweighed::Not(why)) if why.ends_with(&of)),
        "a test file main moved again since the run was let by on that run: {since:?}"
    );
    // Main moves again both the helper and a list the rules alone hold:
    // the list lets the run stand, and the helper still doesn't.
    let lists: Listed<'_> = &[(BY_RULES, "data/*.txt\n"), (BY_TESTS, NAMED)];
    let two = crossed_at("tests-past-both", &["data/list.txt", HELPER], lists, &[]);
    let again = "one\ntwo\nthree\nmain's again\nfive\nmain's\n";
    fs::write(two.repo.join("harness/data/list.txt"), again).unwrap();
    let later = rewrote(&two.repo, again);
    let folder = laid(
        "tests-past-both",
        &two.head,
        &left(&two, &two.main, Some(2)),
    );
    let since = lets(&two.repo, &two.head, &later, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&two.repo).unwrap();
    assert!(
        matches!(&since, Err(Unweighed::Not(why)) if why.ends_with(&of)),
        "a test file main moved again since the run was let by beside a path the rules \
         alone hold, or that path was counted against the run: {since:?}"
    );
    // Main writes the line the head wrote, another way.
    let two = crossed_at("tests-torn", &[HELPER], &[(BY_TESTS, NAMED)], &[]);
    let torn = rewrote(&two.repo, "main's\ntwo\nthree\nfour\nfive\nmain's\n");
    let folder = laid("tests-torn", &two.head, "");
    let said = lets(&two.repo, &two.head, &torn, Some(&folder));
    fs::remove_dir_all(&folder).unwrap();
    fs::remove_dir_all(&two.repo).unwrap();
    assert!(
        matches!(&said, Err(Unweighed::Never(why))
            if why == "git makes no one tree of origin's main and the head"),
        "a test file git can't join was given to its tests: {said:?}"
    );
}
