//! Which passes stand at a head behind main though main moved what
//! their tests are built from: that of a test named by its subtests,
//! as the pace test's does, and of none named whole beside it.

use super::super::*;
use super::{PARTED, dated, named, stand_in};

// On 8 December a change to the shell's own pages had 31 desktop
// tests named by their subtests, and each move of main's sent all of
// them to run again, as tests a revert comes too late for.
#[test]
fn a_test_named_by_its_subtests_stands_on_its_pass_as_the_pace_test_does() {
    let (repo, main, head) = dated("stood-subtests");
    let top = repo.display().to_string();
    // A nix that gives each of two tests one derivation at the head
    // and another anywhere else.
    let apart = format!(
        "case \"$3\" in *rev={head}#*) echo '[\"/nix/store/a.drv\",\"/nix/store/c.drv\"]';; \
         *) echo '[\"/nix/store/b.drv\",\"/nix/store/d.drv\"]';; esac"
    );
    let weighed = |whole: &[&str], subtests: &[&str], kept: &str, now: u64| {
        let (nix, named) = (stand_in(&apart), named(whole, subtests));
        let root = repo.join(".git").join(kept);
        at_the_merge_by(&nix, (&repo, &top), (&head, &main), &named, (&root, now))
    };
    let half = PARTED + 30 * 60;
    let both = weighed(&[], &["vm-a", "vm-b"], "both", half);
    let beside = weighed(&["vm-desktop-keeps-pace"], &["vm-a"], "beside", half);
    let whole = weighed(&["vm-b"], &["vm-a"], "whole", half);
    let long = weighed(&[], &["vm-a", "vm-b"], "long", PARTED + 93 * 60);
    std::fs::remove_dir_all(&repo).unwrap();
    for (stood, how) in [
        (both, "two tests named by their subtests"),
        (beside, "one named by its subtests beside the pace test"),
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
        whole.as_ref().is_err_and(
            |said| !said.again && said.why.contains("a revert comes too late for vm-b, ")
        ),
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
