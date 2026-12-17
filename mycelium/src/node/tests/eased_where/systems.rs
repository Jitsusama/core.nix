//! Which machine a node's own carry takes a strict session to, by
//! the system each machine says.
//!
//! The node judges the carry its look chose again as it makes it.
//! Each case eases skiff, whose one session is strictly fenced, to
//! tern, another of the person's own machines, which holds its
//! fences.

use super::super::*;

/// Skiff easing itself, as [`easing_skiff`] makes it, with tern
/// beside it saying it runs `system`, holding its fences, and heard
/// over a link this run, so it is another of the person's own.
async fn easing_beside(socket: &Path, system: Option<&str>) -> Shared<Memory> {
    let shared = easing_skiff(socket, &["remote"]).await;
    let tern = facts::Machine {
        system: system.map(str::to_owned),
        fences_held: true,
        ..fenced("tern", &["remote"])
    };
    shared
        .store
        .put_machine(&tern)
        .expect("what it said is kept");
    let now = jiff::Timestamp::now().as_millisecond();
    shared.store.mark_linked("tern", now).expect("standing");
    shared
}

// A node's carry to ease its machine was refused a Mac for a strict
// session, as a session's own ask was, so a look that chose one
// carried nothing.
#[tokio::test]
async fn a_node_eases_a_strict_session_to_a_machine_of_another_system() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_beside(&socket, Some("macos")).await;
    let _stops = Stops(shared.stopped.clone());
    assert_eq!(
        shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await,
        Ok(()),
        "wanted the node's own carry of a strict session made to a Mac that says its system"
    );
}
