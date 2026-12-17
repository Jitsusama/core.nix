//! The cases of main's list of what the tests that reach a path
//! speak for: which paths both moved it lets a merged run weigh,
//! whose copy is read, and what a head let by is told.

use std::fs;
use std::path::Path;

use super::super::merged::tests::{Listed, Two, crossed_at, kept, laid, past};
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

/// What a run that weighed `two`'s head with its main says, its file
/// laid in a folder named for `case`, the repository taken away.
fn weighed(two: &Two, case: &str) -> Result<String, Unweighed> {
    let folder = laid(case, &two.head, &two.line(&two.main));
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
        let told = weighed(&two, case).expect("a path main gives to its tests kept a run back");
        assert!(
            told.starts_with(TOLD)
                && told.contains(
                    "; that main's copies ran, of the gate and of the rules, and that the run \
                     ran each test that reaches a path so given, is its writer's word, and"
                ),
            "{case}: a head let by over a test file both moved isn't told how many the \
             tests hold, or whose word it is that they ran: {told}"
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
        let said = weighed(&crossed_at(case, &[file], mains, heads), case);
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
    let told = weighed(&two, "tests-each").expect("a path of each list kept a run back");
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
        let said = weighed(&two, "tests-outside");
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
    let since = past(&two, "tests-past", (&two.main, &later));
    fs::remove_dir_all(&two.repo).unwrap();
    let of = format!(
        "origin's main has since moved 1 path(s) of harness/ that the head moved too, such \
         as harness/{HELPER}, which no rules read beside the head's: lay the run again"
    );
    assert!(
        matches!(&since, Err(Unweighed::Not(why)) if why.ends_with(&of)),
        "a test file main moved again since the run was let by on that run: {since:?}"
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
