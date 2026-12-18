//! The fourth term of a run main has moved past: asked only where
//! the ask says this machine lints a merged tree and the terms
//! before it passed, a run named or not, of the merge git makes; a
//! failure owed, and one that couldn't run told and left the
//! writer's. A pass is told by the first case of `tests.rs`.

use std::cell::RefCell;
use std::ffi::OsString;
use std::fs;

use super::tests::{BOTH, Cut, far, lays, main_on, text};
use super::{Checked, LINTS_HERE, Merge, RAN_WITH, here, linted_here, over};
use crate::state::short;
use crate::tests::git_in;

/// What `cut`'s head hears against `main`, `ran` named as the main
/// its run was made with, the ask saying this machine `lints` a
/// merged tree or not, and a fourth term that is run ending as
/// `ends`; and each merge it was asked of, as main, head and tree.
fn heard(
    cut: &Cut,
    main: &str,
    (ran, lints): (Option<&str>, bool),
    ends: &dyn Fn() -> Checked,
) -> (Result<Option<String>, String>, Vec<[String; 3]>) {
    let asked = RefCell::new(Vec::new());
    let named = |word: &str| match word {
        RAN_WITH => ran.map(OsString::from),
        LINTS_HERE => lints.then(|| OsString::from("1")),
        _ => None,
    };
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
    let (said, asked) = heard(&cut, &main, (Some(&ran), true), &failed);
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
fn the_lint_is_run_where_the_ask_says_this_machine_lints_and_a_run_stands_and_nowhere_else() {
    let asked = [(true, true), (true, false), (false, true), (false, false)];
    assert_eq!(
        asked.map(|(lints, stands)| linted_here(lints, stands)),
        [true, false, false, false],
        "the fourth term is run for an ask that doesn't say this machine lints or a head \
         whose run doesn't stand, or isn't for an ask that says so of a run that does"
    );
}

#[test]
fn a_head_that_names_no_run_is_linted_where_the_ask_says_this_machine_lints() {
    let (cut, _, main) = far("fourth-unnamed");
    let passed = || Checked::Passed(7);
    let (said, asked) = heard(&cut, &main, (None, true), &passed);
    let tree = git_in(&cut.repo, &["merge-tree", "--write-tree", &main, &cut.head]);
    fs::remove_dir_all(&cut.repo).unwrap();
    let told = said
        .expect("a fourth term that passes was owed")
        .unwrap_or_default();
    assert_eq!(
        asked,
        [[main, cut.head.clone(), tree]],
        "a head that names no run wasn't linted once, on the tree git merges it with the \
         main read as, by an ask that says this machine lints a merged tree"
    );
    assert!(
        told.starts_with(&format!(
            "mycelium's run past: MERGED_RUN_MAIN names no main a merge's tree was run \
             with, so this is read since {}, the base of {}",
            short(&cut.base),
            short(&cut.head)
        )) && told.contains(
            "; (4) passed: `lints-as-mycelium-passes-clippy --locked`, clippy over every \
             target as main's check asks it, ended 0 in 7 s in mycelium/ on that tree, in \
             the tree's own shell; so a green run of the library whole made on that \
             merge's tree stands, and the head may land on it: "
        ),
        "a head that names no run wasn't told the lint passed on the merge's tree and that \
         it may land: {told}"
    );
}

#[test]
fn an_ask_that_does_not_say_this_machine_lints_has_no_check_run_and_is_told_what_says_it() {
    let (cut, ran, main) = far("fourth-unsaid");
    let never = || -> Checked { panic!("the fourth term was asked") };
    let [named, unnamed] = [Some(ran.as_str()), None].map(|ran| {
        let (said, _) = heard(&cut, &main, (ran, false), &never);
        said.expect("no check ran, and one was owed")
            .unwrap_or_default()
    });
    fs::remove_dir_all(&cut.repo).unwrap();
    for (told, of) in [(named, "names a run"), (unnamed, "names none")] {
        assert!(
            told.contains("; (3) passed: ")
                && told.contains(&format!(
                    "; (4) not run here: this ask didn't say this machine lints a merged \
                     tree, which a ready the run road lays says and an ask on a machine \
                     lent for builds says with {LINTS_HERE} set, so \
                     `lints-as-mycelium-passes-clippy --locked` in mycelium/ on that tree, \
                     in the crate's shell, is its writer's to run and to say with its end; \
                     so a green run of the library whole made on that merge's tree stands \
                     where (4) ends 0, and the head may land on it: "
                )),
            "a head that {of}, in an ask that doesn't say this machine lints a merged tree, \
             wasn't told its fourth term isn't run here, why, what says it and that the \
             run stands where it ends 0: {told}"
        );
    }
}

#[test]
fn a_head_a_gate_before_it_refused_has_no_check_run() {
    let (cut, ran, main) = far("fourth-refused");
    let named = |word: &str| lays(word, Some(&ran));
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
    let (said, asked) = heard(&cut, &main, (Some(&ran), true), &unrun);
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
fn no_check_is_asked_where_none_stands_by_the_terms_before_or_main_moved_past_no_run() {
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
    let [failed, unmoved] = [(&near, &ran), (&main, &main)].map(|(main, ran)| {
        let (said, _) = heard(&cut, main, (Some(ran.as_str()), true), &never);
        said.expect("no check ran, and one was owed")
            .unwrap_or_default()
    });
    fs::remove_dir_all(&cut.repo).unwrap();
    assert!(
        failed.contains("; (2) FAILED: ")
            && failed.contains(
                "; (4) not run here: `lints-as-mycelium-passes-clippy --locked` in mycelium/ \
                 on that tree, in the crate's shell, is its writer's to run and to say with \
                 its end; so no run made before stands"
            ),
        "a run that doesn't stand by its second term wasn't told so with the fourth \
         unrun: {failed}"
    );
    assert!(
        unmoved.ends_with("so a run made on that merge's tree stands"),
        "a run made with the main read wasn't told it stands as it is: {unmoved}"
    );
}
