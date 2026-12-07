//! Asking git whether a commit holds a folder, which says whether the
//! folder came or went with a change, and what git failing to say is
//! taken as.

use std::fs;

use super::keeping::kept_with_reads;
use super::{GATING, text};

/// The commit a clean tree is, as the stand-in git names it.
const COMMIT: &str = "fedcba9876543210fedc";

#[test]
fn a_folder_git_cant_be_asked_of_is_taken_as_moved_and_gits_word_is_kept() {
    // tests/ went with tests/y.nix, its last file, and the VM test looked
    // it up. Git failing to say whether the base holds it was read as
    // the base lacking it: with the tree lacking it too, the folder had
    // neither come nor gone, and the VM test kept its base's derivation.
    let stand_in = kept_with_reads("probe-fails", "D\ttests/y.nix\n");
    fs::write(stand_in.path("based"), "tests\n").expect("written");
    fs::write(stand_in.path("probe-fails"), "").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "a folder git couldn't be asked of spared the VM test that looked it up: {said}"
    );
    assert!(
        said.contains("fatal: not a tree object"),
        "git's word for why it couldn't say was dropped: {said}"
    );
}

#[test]
fn a_folder_the_tree_still_holds_is_taken_as_moved_where_git_cant_say() {
    // The case above has the tree lack the folder, so a failure read as
    // the base holding it passed it too. Here the tree holds it still:
    // only a failure taken as the folder having moved evaluates.
    let stand_in = kept_with_reads("probe-fails-held", "D\ttests/y.nix\n");
    fs::create_dir_all(stand_in.path("repo/tests")).expect("made");
    fs::write(stand_in.path("based"), "tests\n").expect("written");
    fs::write(stand_in.path("probe-fails"), "").expect("written");

    let ran = stand_in.run(&GATING);

    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(
        text(&ran.stdout),
        "KIND     CHECK\nadded    new\nchanged  a\nchanged  vm-x\nremoved  gone\n",
        "a folder git couldn't be asked of, which the tree holds, spared the VM test"
    );
}

#[test]
fn a_clean_trees_commit_is_asked_of_and_its_failure_is_taken_as_moved_too() {
    // A tree that is its commit has both sides asked of git, and no case
    // probed a folder there: reading the disk in the commit's place, or
    // dropping a failure of that side alone, passed every case.
    let named = |test: &str, failing: Option<&str>| {
        let stand_in = kept_with_reads(test, "A\tlisted/came/new.nix\n");
        if test != "probe-clean-lacking" {
            fs::create_dir_all(stand_in.path("repo/listed/came")).expect("made");
            fs::write(stand_in.path("based"), "listed/came\n").expect("written");
        }
        fs::write(stand_in.path("clean"), "").expect("written");
        if let Some(commit) = failing {
            fs::write(stand_in.path("probe-fails"), format!("{commit}\n")).expect("written");
        }
        let ran = stand_in.run(&GATING);
        assert!(ran.status.success(), "{}", text(&ran.stderr));
        (text(&ran.stdout), text(&ran.stderr))
    };

    let (spared, _) = named("probe-clean", None);
    assert!(
        !spared.contains("vm-x"),
        "a folder both commits hold was taken as having come or gone: {spared}"
    );
    let (evaluated, said) = named("probe-clean-fails", Some(COMMIT));
    assert!(
        evaluated.contains("changed  vm-x"),
        "a failure to ask of the tree's own commit spared the VM test: {evaluated}\n{said}"
    );
    assert!(
        said.contains("git couldn't say whether fedcba987654 holds listed/came,"),
        "the line names another commit than the one git couldn't be asked of: {said}"
    );
    // With the base holding the folder, a failure read as the commit
    // lacking it evaluated too. Here neither holds it.
    let (evaluated, said) = named("probe-clean-lacking", Some(COMMIT));
    assert!(
        evaluated.contains("changed  vm-x"),
        "a failure read as the tree's own commit lacking the folder spared: {evaluated}\n{said}"
    );
}

#[test]
fn a_base_git_cant_be_asked_of_leaves_the_other_side_unasked() {
    // Every commit's probe fails here, and each failure is said, so a
    // second line for the folder is the other side having been asked.
    let stand_in = kept_with_reads("probe-base-alone", "A\tlisted/came/new.nix\n");
    fs::write(stand_in.path("clean"), "").expect("written");
    fs::write(stand_in.path("probe-fails"), "").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(
        (
            said.matches(" holds listed/came, so it is taken as")
                .count(),
            said.contains("whether 0123456789ab holds listed/came,"),
        ),
        (1, true),
        "the other side was asked of though the base had settled it: {said}"
    );
}

#[test]
fn a_tree_git_cant_be_asked_of_is_taken_as_moved_and_said() {
    // Base and tree both hold tests/, so only a failure taken as the
    // folder having moved evaluates the VM test that looked it up.
    let stand_in = kept_with_reads("probe-tree-fails", "D\ttests/y.nix\n");
    fs::create_dir_all(stand_in.path("repo/tests")).expect("made");
    fs::write(stand_in.path("based"), "tests\n").expect("written");
    fs::write(stand_in.path("probe-fails"), "tree\n").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        text(&ran.stdout).contains("changed  vm-x"),
        "a tree git couldn't be asked of spared the VM test that looked a folder up: {said}"
    );
    assert!(
        said.contains("git couldn't say whether the working tree holds tests,"),
        "the line doesn't say it was the working tree git couldn't be asked of: {said}"
    );
}

#[test]
fn a_list_of_changes_that_doesnt_read_is_said_with_what_it_costs() {
    // A list git gave that isn't a list of changes, as a rename is none
    // it was asked for, evaluated every VM test with no word of why.
    let stand_in = kept_with_reads("probe-list-unread", "R100\ttests/y.nix\ttests/z.nix\n");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert!(
        text(&ran.stdout).contains("changed  vm-x"),
        "a list of changes that doesn't read spared a VM test: {said}"
    );
    assert_eq!(
        said.matches(
            "changed-checks: what git said changed from 0123456789ab to the working tree \
             doesn't read, so every VM test is evaluated: R100 is no change it was asked for"
        )
        .count(),
        1,
        "a list of changes that doesn't read wasn't said once, with why: {said}"
    );
}

#[test]
fn a_probe_git_fails_is_said_once_with_what_it_is_taken_as() {
    // Git's own line names no folder and nothing of what its failure
    // cost, came once for each asker, and a git that never started or
    // was killed leaves none: a gate that evaluated every VM test for
    // it had nothing to be traced by.
    let stand_in = kept_with_reads("probe-said", "D\ttests/y.nix\n");
    fs::write(stand_in.path("based"), "tests\n").expect("written");
    fs::write(stand_in.path("probe-fails"), "").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(
        said.matches("holds tests, so it is taken as having come or gone")
            .count(),
        1,
        "a probe git failed wasn't said once with what it was taken as: {said}"
    );
    assert!(
        said.contains("changed-checks: git couldn't say whether 0123456789ab holds tests,"),
        "the line doesn't say which commit git couldn't be asked of: {said}"
    );
}

#[test]
fn gits_reason_is_said_in_the_one_line_and_nowhere_else() {
    // The line gave the ask and how it ended, and git's own reason
    // came apart from it, once for each asker.
    let stand_in = kept_with_reads("probe-reason", "D\ttests/y.nix\n");
    fs::write(stand_in.path("based"), "tests\n").expect("written");
    fs::write(stand_in.path("probe-fails"), "").expect("written");

    let ran = stand_in.run(&GATING);

    let said = text(&ran.stderr);
    assert!(ran.status.success(), "{said}");
    assert_eq!(
        said.matches("fatal: not a tree object").count(),
        1,
        "git's reason came more than once, or not at all: {said}"
    );
    assert!(
        said.contains("is evaluated: git ended with exit status: 128, saying: fatal: not a tree"),
        "git's reason is no part of the line that says what its failure cost: {said}"
    );
}
