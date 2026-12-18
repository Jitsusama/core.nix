//! A session that went first on a newly laid harness and didn't come
//! back, begun again: on the harness laid before, which the node
//! names to its launcher, and not on the one that started nothing.

use super::*;

/// Has skiff's node, over `dir`, a machine whose sessions run apart
/// and whose store is the `store` there, start its sessions under a
/// harness laid as `laid` where one laid as `before` stood, and keep
/// that the hold `a1`, of `s-gone`, went first on it and didn't come
/// back: as it keeps it beside its holds, laid as JSON.
fn went_first_and_is_lost(skiff: &mut Shared<Memory>, dir: &Path, (before, laid): (&Path, &Path)) {
    skiff.starts_apart = true;
    skiff.builds.store = dir.join("store");
    let profiles = dir.join("profiles");
    fs::create_dir_all(&profiles).expect("the folder of profiles");
    std::os::unix::fs::symlink(laid, profiles.join(crate::take::harness::NAME))
        .expect("the harness is laid");
    skiff.builds.harness.profiles = profiles;
    let kept = json!({
        "laid": laid,
        "before": before,
        "first": {
            "hold": "a1", "session": "s-gone", "at": "2026-12-18T06:00:00Z",
            "process": 4242, "started": 500, "program": 4242,
            "verdict": {"lost": {"why": "the hold ended, code 1"}},
        },
    });
    fs::create_dir_all(&skiff.held).expect("the folder of holds");
    fs::write(skiff.held.join("laid-harness.first"), kept.to_string())
        .expect("what it keeps of the lay");
}

/// What the holder of `s-gone` is given as skiff's node, over `dir`,
/// regrows it after a boot, the node keeping that its hold went
/// first on a harness laid where the one at `before` stood and
/// didn't come back, and its sessions running apart where `apart`.
async fn given_at_its_regrow(dir: &Path, before: &Path, apart: bool) -> Vec<String> {
    let mut skiff = asked_by(dir, By::Person);
    let laid = dir.join("store").join("laid");
    fs::create_dir_all(before).expect("the harness laid before");
    fs::create_dir_all(&laid).expect("the harness laid");
    went_first_and_is_lost(&mut skiff, dir, (before, &laid));
    skiff.starts_apart = apart;
    let its = ("s-gone", "GONE01");
    left_by_a_boot(&skiff, dir, "a1", its, &json!({"ran": "none"}));
    let (answered, given, _let_go) = regrown(&skiff, dir, "s-gone", its).await;
    assert!(
        answered["Ok"]["Regrew"].is_object(),
        "it is regrown: {answered}"
    );
    given
}

// A harness that starts nothing ends the first hold sent to it, and a
// regrow by pi's bare resume would start that session on the same
// harness, to end the same way. The harness laid before it ran that
// session until the lay, so the node names it and the launcher loads
// it; every other word is the regrow's own.
#[tokio::test]
async fn a_session_lost_to_a_laid_harness_is_begun_again_on_the_one_laid_before() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = dir.path().join("store").join("before");

    let given = given_at_its_regrow(dir.path(), &before, true).await;

    let before = before.display().to_string();
    assert_eq!(
        given[given.len().saturating_sub(5)..],
        [
            "pi",
            "--session",
            "s-gone",
            "--harness-tree",
            before.as_str()
        ],
        "pi's bare resume, on the harness laid before: {given:?}"
    );
}

// Only where sessions run as another account than the node's is the
// folder of holds the node's alone. Anywhere else a fenced command
// may write there, so a lay kept in it could be an agent's word: one
// that names a session as lost and a folder of its own would have
// that session begun on a harness the agent chose.
#[tokio::test]
async fn a_node_whose_sessions_run_as_its_own_account_reads_no_lay_beside_its_holds() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = dir.path().join("store").join("before");

    let given = given_at_its_regrow(dir.path(), &before, false).await;

    assert_eq!(
        given[given.len().saturating_sub(3)..],
        ["pi", "--session", "s-gone"],
        "pi's bare resume, and no harness named: {given:?}"
    );
}

// The link names entries of the node's store and no others, so what
// the node kept of it names none either: a path anywhere else is one
// it never wrote, and no session is begun on it.
#[tokio::test]
async fn a_harness_kept_as_laid_before_outside_the_nodes_store_is_named_to_no_start() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let before = dir.path().join("elsewhere").join("before");

    let given = given_at_its_regrow(dir.path(), &before, true).await;

    assert_eq!(
        given[given.len().saturating_sub(3)..],
        ["pi", "--session", "s-gone"],
        "pi's bare resume, and no harness named: {given:?}"
    );
}
