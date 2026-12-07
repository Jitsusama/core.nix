//! Asking git whether a commit holds a folder, which says whether the
//! folder came or went with a change, and what git failing to say is
//! taken as.

use std::fs;

use super::keeping::kept_with_reads;
use super::{GATING, text};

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
        said.contains("fatal: not a valid object name"),
        "git's word for why it couldn't say was dropped: {said}"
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
