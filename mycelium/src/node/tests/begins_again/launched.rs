//! Where its launcher is declared, said to the holder of a session
//! begun within one.
//!
//! A holder outlives what its machine is laid with, and starts its
//! program again many times in one hold. Told only its launcher's
//! words, a path in the store, it ran every later start within the
//! launcher of the day its hold began, whatever the machine declared
//! by then. So a node that begins a hold within the launcher its
//! machine declares says where that is declared beside the words,
//! and the holder reads it there as each start begins. A pi that
//! fences its own commands runs within no launcher, and its holder
//! is told nothing to follow.

use super::*;

/// What the holder was `given` of where its launcher is declared, or
/// none where it was told nothing of it.
fn follows(given: &[String]) -> Option<Value> {
    let at = given.iter().position(|word| word == "--within-follows")?;
    let said = given.get(at + 1)?;
    Some(serde_json::from_str(said).expect("what its launcher follows is JSON"))
}

// A session held through a switch of its machine's system ran the pi
// from before the switch each time it began again, since its holder
// knew its launcher only by the words of the day its hold began. The
// holder of a hold begun within a declared launcher is told the file
// that declares it, the accounts that may write that file, the fence
// it is declared for and how many of the words it runs within are
// that launcher's, the cut of its tree coming after them.
#[tokio::test]
async fn a_hold_begun_within_a_declared_launcher_is_told_where_it_is_declared() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut skiff = booted(dir.path());
    // Its sessions run apart, as the account its launcher runs them as,
    // so each fenced start goes within that launcher.
    skiff.starts_apart = true;
    skiff.launches_as = Some(rustix::process::geteuid().as_raw());
    let theirs = dir.path().join("worker");
    fs::create_dir_all(&theirs).expect("the worker's home");
    skiff.launches_home = Some(theirs);
    let rows = json!({"ran": "fence"});
    left_by_a_boot(&skiff, dir.path(), "t1", ("s-rows", "ROWS01"), &rows);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;

    let kind = crate::declared::Kind::Fence;
    let launcher = crate::declared::launcher(&skiff.declared, kind, &skiff.runs.declarers)
        .expect("skiff declares a launcher for its fenced sessions");
    let within: Vec<String> = serde_json::from_str(given_after(&given[0], "--within"))
        .expect("the words it runs within are JSON");
    assert_eq!(
        within.get(..launcher.len()),
        Some(launcher.as_slice()),
        "its start goes within the launcher skiff declares: {within:?}"
    );
    let told = json!({
        "file": skiff.declared,
        "declarers": skiff.runs.declarers,
        "kind": "fence",
        "words": launcher.len(),
    });
    assert_eq!(
        follows(&given[0]),
        Some(told),
        "and its holder is told where that launcher is declared: {:?}",
        given[0]
    );
}

// A pi that fences its own commands runs within no launcher its
// machine declares: the words it is begun within are the node's own,
// which name its fence, and no file says them anew. Its holder is
// told nothing to follow, and starts it within those words each time.
#[tokio::test]
async fn a_hold_of_a_pi_that_fences_itself_is_told_nothing_to_follow() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let rows = json!({"ran": "fence"});
    left_by_a_boot(&skiff, dir.path(), "t1", ("s-rows", "ROWS01"), &rows);

    skiff.settle_carries();
    let (given, _let_go) = begun(dir.path(), 1).await;

    assert!(
        given_after(&given[0], "--within").contains("\"PI_SANDBOX=fence\""),
        "its start goes within the words that have pi fence itself: {:?}",
        given[0]
    );
    assert_eq!(
        follows(&given[0]),
        None,
        "and its holder is told of no launcher to follow: {:?}",
        given[0]
    );
}
