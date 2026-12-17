//! The fourth term of a run main has moved past: asked only where a
//! run is named and the terms before it passed, of the merge git
//! makes; a failure owed, and one that couldn't run told and left the
//! writer's. A pass is told by the first case of `tests.rs`.

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;

use super::tests::{BOTH, Cut, far, main_on, text};
use super::{Checked, Merge, RAN_WITH, here, linted_here, over};
use crate::state::short;
use crate::tests::git_in;

/// What `cut`'s head hears against `main`, `ran` named as the main
/// its run was made with and a fourth term that is run ending as
/// `ends`; and each merge it was asked of, as main, head and tree.
fn heard(
    cut: &Cut,
    main: &str,
    ran: Option<&str>,
    ends: &dyn Fn() -> Checked,
) -> (Result<Option<String>, String>, Vec<[String; 3]>) {
    let asked = RefCell::new(Vec::new());
    let named = |word: &str| ran.filter(|_| word == RAN_WITH).map(OsString::from);
    let runs = |merge: &Merge| {
        let of = [merge.main, merge.commit, merge.tree].map(str::to_owned);
        asked.borrow_mut().push(of);
        ends()
    };
    let said = over(
        &cut.repo,
        (&cut.head, main),
        &[BOTH.to_owned()],
        &named,
        &runs,
    );
    (said, asked.into_inner())
}

#[test]
fn a_merge_whose_tree_clippy_refuses_is_owed_and_says_the_lints_own_lines() {
    let (cut, ran, main) = far("fourth-failed");
    let failed = || Checked::Failed {
        seconds: 31,
        said: "error: large future with a size of 16408 bytes; --> src/a.rs:3:5".to_owned(),
    };
    let (said, asked) = heard(&cut, &main, Some(&ran), &failed);
    let tree = git_in(&cut.repo, &["merge-tree", "--write-tree", &main, &cut.head]);
    fs::remove_dir_all(&cut.repo).unwrap();
    assert_eq!(
        asked,
        [[main.clone(), cut.head.clone(), tree.clone()]],
        "the fourth term wasn't asked once, of the main read, the head and the tree git \
         merges them as"
    );
    let owed = said.expect_err("a merge whose tree clippy refuses owed nothing");
    assert!(
        owed.starts_with(&format!(
            "mycelium's run past: MERGED_RUN_MAIN names {} as the main",
            short(&ran)
        )) && owed.contains("; (2) passed: ")
            && owed.ends_with(&format!(
                "; (3) passed: none of the 0 names and 0 quoted strings the head takes out \
                 under mycelium/ is in one of the 1 line main added there since; (4) FAILED: \
                 `lints-as-mycelium-passes-clippy --locked`, clippy over every target as \
                 main's check asks it, ended 101, as a line clippy refuses, a target that \
                 doesn't compile or a manifest cargo can't read does, after 31 s \
                 in mycelium/ on the tree {}, in the tree's own shell: error: large future \
                 with a size of 16408 bytes; --> src/a.rs:3:5; a merge clippy refuses is a \
                 red at main, so no yes is said of it, and the head is remade on main and \
                 gated again",
                short(&tree)
            )),
        "what a merge clippy refuses owes didn't say each term, the tree, the lint's own \
         lines and what mends it: {owed}"
    );
}

#[test]
fn the_lint_is_run_here_for_a_named_run_that_stands_and_for_no_other() {
    let asked = [(true, true), (true, false), (false, true), (false, false)];
    assert_eq!(
        asked.map(|(named, stands)| linted_here(named, stands)),
        [true, false, false, false],
        "the fourth term is run for a head that names no run or whose run doesn't stand, \
         or isn't for a named run that does"
    );
}

#[test]
fn a_head_a_gate_before_it_refused_has_no_check_run() {
    let (cut, ran, main) = far("fourth-refused");
    let named = |word: &str| (word == RAN_WITH).then(|| OsString::from(&ran));
    let at = (cut.head.as_str(), main.as_str());
    let said = here(&cut.repo, at, &[BOTH.to_owned()], &named, false);
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        said.as_ref()
            .is_ok_and(|said| said.as_deref().is_some_and(|said| {
                said.contains(
                    "; (4) could not be run here, since a gate before it refused the head in \
                 this ask, and it is run once none does, so ",
                )
            })),
        "a head a gate before the fourth term refused had its check run, or wasn't told \
         why it wasn't: {said:?}"
    );
}

#[test]
fn a_check_that_could_not_run_is_told_with_its_why_and_owes_nothing() {
    let (cut, ran, main) = far("fourth-unrun");
    let unrun = || Checked::Unrun("it wasn't done within 900 seconds and was stopped".to_owned());
    let (said, asked) = heard(&cut, &main, Some(&ran), &unrun);
    fs::remove_dir_all(&cut.repo).unwrap();
    let told = said
        .expect("a check that couldn't run was owed")
        .unwrap_or_default();
    assert!(
        asked.len() == 1
            && told.contains(
                "; (4) could not be run here, since it wasn't done within 900 seconds and \
                 was stopped, so `lints-as-mycelium-passes-clippy --locked` in mycelium/ on \
                 that tree, in the crate's shell, stays its writer's to run and to say with \
                 its end; so a green run of the library whole made on that merge's tree \
                 stands where (4) ends 0, and the head may land on it: "
            ),
        "a check that couldn't run wasn't told with its why, the check left its writer's \
         and the run standing where it ends 0: {asked:?} {told}"
    );
}

#[test]
fn no_check_is_asked_where_no_run_is_named_or_none_stands_by_the_terms_before() {
    let (cut, ran, main) = far("fourth-unasked");
    // A line of main's since the run, two from the head's own.
    let near = main_on(
        &cut,
        &main,
        &[(
            BOTH,
            &text(&[
                (30, "fn kept() {}"),
                (2, "// two"),
                (10, "// ten"),
                (28, "// near"),
            ]),
        )],
    );
    let never = || -> Checked { panic!("the fourth term was asked") };
    let [unnamed, failed, unmoved] = [(&main, None), (&near, Some(&ran)), (&main, Some(&main))]
        .map(|(main, ran)| {
            let (said, _) = heard(&cut, main, ran.map(String::as_str), &never);
            said.expect("no check ran, and one was owed")
                .unwrap_or_default()
        });
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        unnamed.contains("; (3) passed: ")
            && unnamed.contains(
                "; (4) not run here: `lints-as-mycelium-passes-clippy --locked` in mycelium/ \
                 on that tree, in the crate's shell, is its writer's to run and to say with \
                 its end; "
            ),
        "a head that names no run wasn't told its fourth term isn't run here: {unnamed}"
    );
    assert!(
        failed.contains("; (2) FAILED: ")
            && failed.contains("; (4) not run here: ")
            && failed.contains("; so no run made before stands"),
        "a run that doesn't stand by its second term wasn't told so with the fourth \
         unrun: {failed}"
    );
    assert!(
        unmoved.ends_with("so a run made on that merge's tree stands"),
        "a run made with the main read wasn't told it stands as it is: {unmoved}"
    );
}
