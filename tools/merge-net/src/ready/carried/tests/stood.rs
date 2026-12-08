//! Which passes stand at a head behind main though main moved what
//! their tests are built from: that of a test named by its subtests,
//! as the pace test's does, and of none a revert comes too late for.

use super::super::late::late;
use super::super::*;
use super::{PARTED, dated, named, stand_in};
use crate::ready::merged::tests::apart;

// On 8 December a change to the shell's own pages had 31 desktop
// tests named by their subtests, and each move of main's sent all of
// them to run again, as tests a revert comes too late for.
#[test]
fn a_test_named_by_its_subtests_stands_on_its_pass_as_the_pace_test_does() {
    let (repo, main, head) = dated("stood-subtests");
    let top = repo.display().to_string();
    // A nix that gives two tests one derivation each at the head, and
    // anywhere else another for both, or for the second alone.
    let apart_by = |elsewhere: &str| {
        format!(
            "case \"$3\" in *rev={head}#*) echo '[\"/nix/store/a.drv\",\"/nix/store/c.drv\"]';; \
             *) echo '[\"/nix/store/{elsewhere}.drv\",\"/nix/store/d.drv\"]';; esac"
        )
    };
    let (both_moved, second_moved) = (apart_by("b"), apart_by("a"));
    let weighed = |script: &str, whole: &[&str], subtests: &[&str], kept: &str, now: u64| {
        let (nix, named) = (stand_in(script), named(whole, subtests));
        let root = repo.join(".git").join(kept);
        at_the_merge_by(&nix, (&repo, &top), (&head, &main), &named, (&root, now))
    };
    let half = PARTED + 30 * 60;
    let both = weighed(&both_moved, &[], &["vm-a", "vm-b"], "both", half);
    let pace = ["vm-desktop-keeps-pace"];
    let beside = weighed(&both_moved, &pace, &["vm-a"], "beside", half);
    // Main's moves reach the test named by its subtests, and not the
    // one named whole.
    let unreached = weighed(&second_moved, &["vm-a"], &["vm-b"], "unreached", half);
    let whole = weighed(&both_moved, &["vm-b"], &["vm-a"], "whole", half);
    let long = weighed(
        &both_moved,
        &[],
        &["vm-a", "vm-b"],
        "long",
        PARTED + 93 * 60,
    );
    std::fs::remove_dir_all(&repo).unwrap();
    for (stood, how) in [
        (both, "two tests named by their subtests"),
        (beside, "one named by its subtests beside the pace test"),
        (
            unreached,
            "one named by its subtests beside a whole one main left alone",
        ),
    ] {
        assert!(
            matches!(&stood, Ok(Some(said)) if said.contains("is 30 minutes behind origin's main")
                && said.ends_with("so each one's pass there stands, and the net runs them \
                                   after the merge")),
            "the passes of {how}, at a head half an hour behind main, didn't stand: \
             {stood:?}"
        );
    }
    assert!(
        whole.as_ref().is_err_and(|said| !said.again
            && said
                .why
                .contains("a revert comes too late for vm-b, so each passes only")),
        "a test named whole stood on its pass behind main beside one named by its \
         subtests, or the wrong one was said: {whole:?}"
    );
    assert!(
        long.as_ref().is_err_and(|said| !said.again
            && said.why.contains("is 93 minutes behind")
            && said
                .why
                .ends_with("so each passes only at a head that holds main")),
        "a test named by its subtests stood past the ninety minutes a pass stands for: \
         {long:?}"
    );
}

// The list as it is built in: a lock that moved runs every VM test.
#[test]
fn a_test_of_an_area_main_moved_holds_its_head_to_main_though_named_by_subtests() {
    let (repo, main, head) = apart("stood-area", ("flake.lock", "{}\n"), ("h", "the head's\n"));
    let top = repo.display().to_string();
    let moved = format!(
        "case \"$3\" in *rev={head}#*) echo '[\"/nix/store/a.drv\"]';; \
         *) echo '[\"/nix/store/b.drv\"]';; esac"
    );
    let nix = stand_in(&moved);
    let root = repo.join(".git").join("kept");
    let (at, named) = ((repo.as_path(), top.as_str()), named(&[], &["vm-a"]));
    let turned = at_the_merge_by(&nix, at, (&head, &main), &named, (&root, 0));
    std::fs::remove_dir_all(&repo).unwrap();
    assert!(
        turned.as_ref().is_err_and(|said| !said.again
            && said.why.ends_with(
                "built from: vm-a; a revert comes too late for vm-a, a test of the area \
                 \"flake.lock\", which main moved (flake.lock), so each passes only at a \
                 head that holds main"
            )),
        "a test of an area main moved stood on a pass made without main's move: {turned:?}"
    );
}

#[test]
fn a_revert_comes_too_late_for_a_test_named_whole_or_of_an_area_main_moved() {
    let areas = crate::rules::parse(
        "lock: shell/Lock.qml locks/* => vm-lock-*\n\
         initrd: check:initrd-* => vm-boot-*\n\
         pace: shell/* => vm-desktop-keeps-pace\n\
         window: lock:mycelium => vm-window\n\
         every: every/* => vm-*\n",
    )
    .unwrap();
    let files = |files: &[&str]| {
        files
            .iter()
            .map(|&file| file.to_owned())
            .collect::<Vec<_>>()
    };
    let by_subtests =
        |moved: &[&str], mains: &[&str]| late(&areas, &named(&[], moved), moved, &files(mains));
    let lock = ["vm-lock-asks"];
    assert_eq!(
        by_subtests(&lock, &["shell/Fuzzy.js", "locks"]),
        None,
        "a test named by its subtests was held to main by a move to no area of its own"
    );
    assert_eq!(
        by_subtests(&["vm-other", "vm-lock-asks"], &["a", "shell/Lock.qml"]),
        Some(
            "a revert comes too late for vm-lock-asks, a test of the area \"lock\", which \
             main moved (shell/Lock.qml)"
                .to_owned()
        ),
        "a test of an area main moved wasn't held to main, or by the wrong words"
    );
    assert_eq!(
        by_subtests(&["vm-boot-asks"], &[]),
        Some(
            "a revert comes too late for vm-boot-asks, a test of the area \"initrd\", \
             which main may have moved, as whether check:initrd-* moved isn't read here"
                .to_owned()
        ),
        "a test of an area a check names stood, though which checks main moved isn't read"
    );
    assert_eq!(
        by_subtests(&["vm-window"], &["lock:mycelium"]),
        None,
        "an input's lock, which is no file, was read as one main moved"
    );
    let pace = ["vm-desktop-keeps-pace"];
    assert_eq!(
        late(
            &areas,
            &named(&pace, &[]),
            &pace,
            &files(&["every/one", "shell/a"])
        ),
        None,
        "the pace test, which a revert mends, was held to main"
    );
    assert_eq!(
        by_subtests(&["vm-other"], &["every/one"]),
        Some(
            "a revert comes too late for vm-other, a test of the area \"every\", which \
             main moved (every/one)"
                .to_owned()
        ),
        "a test of an area that runs every test wasn't held to main by its move"
    );
    // Named both ways is owed whole, and one main's moves don't reach
    // holds no head however it was named.
    assert_eq!(
        late(&areas, &named(&["vm-a"], &["vm-a"]), &["vm-a"], &[]),
        Some("a revert comes too late for vm-a".to_owned()),
        "a test named whole and by its subtests stood as one named by its subtests"
    );
    assert_eq!(
        late(&areas, &named(&["vm-a"], &["vm-b"]), &["vm-b"], &[]),
        None,
        "a test named whole that main's moves don't reach held its head to main"
    );
}
