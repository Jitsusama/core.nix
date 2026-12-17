//! The chain's tests of one that starts again over a push no run recorded:
//! the remote holds a commit of the old chain past the one this machine
//! knows it took, and the new chain has no past to show it is the same
//! machine's.

use std::time::Duration;

use super::*;
use crate::backup::describe;
use crate::testing::{ChainScene, assert_left_to_another_machine};

/// Have the last push have landed and its run not have lived to say so.
fn forget_the_last_push(scene: &ChainScene) {
    let before = scene.git(&["rev-parse", &format!("{CARRIER}^")]);
    scene.git(&["update-ref", PUSHED, before.trim()]);
}

/// The carriers kept as ones this chain took the place of.
fn replaced(scene: &ChainScene) -> String {
    scene.git(&["for-each-ref", "--format=%(refname)", REPLACED])
}

#[test]
fn test_a_quiet_start_again_goes_up_over_a_push_no_run_recorded() {
    let (scene, mark, remote, last) = ChainScene::long_at_two_bundles_with_someone_at_the_machine();
    forget_the_last_push(&scene);
    std::fs::remove_file(mark).unwrap();
    scene.watched_away(Duration::from_hours(1));

    let again = scene.back_up(&remote).unwrap();

    assert_eq!(again.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert!(again.pushed, "{}", describe(&again));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
    assert_eq!(scene.opened().head().unwrap(), last.commit);
    // The remote holds the new chain, so the old one is let go.
    assert_eq!(replaced(&scene), "");

    let next = scene.back_up(&remote).unwrap();

    assert_eq!(next.publish_error, None, "{}", describe(&next));
}

#[test]
fn test_a_start_again_sealed_out_of_reach_goes_up_later_over_a_push_no_run_recorded() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    forget_the_last_push(&scene);
    let old = scene.git(&["rev-parse", CARRIER]);
    scene.change("Three");
    let nowhere = scene.remote_out_of_reach(|limits| limits.checkpoint_after = 1);

    let sealed = scene.back_up(&nowhere).unwrap();

    assert_eq!(sealed.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert!(!sealed.pushed, "{}", describe(&sealed));
    // Kept by name, so no fold of the packs drops it before the push.
    assert_eq!(
        replaced(&scene).trim(),
        format!("{REPLACED}/{}", old.trim())
    );

    let later = scene.back_up(&scene.remote).unwrap();

    assert!(later.pushed, "{}", describe(&later));
    assert_eq!(scene.published(), ["bundles/000001.bundle.age"]);
    assert_eq!(scene.opened().head().unwrap(), sealed.commit);
    assert_eq!(replaced(&scene), "");
}

#[test]
fn test_a_start_again_over_a_recorded_push_keeps_no_old_carrier() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    let nowhere = scene.remote_out_of_reach(|limits| limits.checkpoint_after = 1);

    let sealed = scene.back_up(&nowhere).unwrap();

    assert_eq!(sealed.sealed.as_deref(), Some("bundles/000001.bundle.age"));
    assert!(!sealed.pushed, "{}", describe(&sealed));
    assert_eq!(replaced(&scene), "");
}

#[test]
fn test_a_start_again_over_a_push_no_run_recorded_never_overwrites_another_machines_chain() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    scene.change("Two");
    scene.back_up(&scene.remote).unwrap();
    forget_the_last_push(&scene);
    scene.change("Three");
    scene
        .back_up_into(&scene.root().join("twin.git"), &scene.remote)
        .unwrap();
    let theirs = scene.chain_tips()[0].clone();
    scene.change("Four");

    let outcome = scene
        .back_up(&scene.remote_with(|limits| limits.checkpoint_after = 1))
        .unwrap();

    assert_left_to_another_machine(&outcome);
    assert_eq!(scene.chain_tips()[0], theirs);
}

#[test]
fn test_a_chain_that_only_grows_ahead_of_its_last_push_keeps_no_old_carrier() {
    let scene = ChainScene::new();
    scene.bare_remote();
    scene.back_up(&scene.remote).unwrap();
    let nowhere = scene.remote_out_of_reach(|_| {});
    scene.change("Two");
    scene.back_up(&nowhere).unwrap();
    scene.change("Three");

    let grown = scene.back_up(&nowhere).unwrap();

    assert!(!grown.pushed, "{}", describe(&grown));
    assert_eq!(grown.sealed.as_deref(), Some("bundles/000003.bundle.age"));
    assert_eq!(replaced(&scene), "");
}
