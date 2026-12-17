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

// A node that can't say its system is a node from before this, and
// what can't be told can't be judged, so the node's own carry goes
// to none that doesn't say it, and within one system it goes as it
// did.
#[tokio::test]
async fn a_node_eases_a_strict_session_to_no_machine_that_doesnt_say_its_system() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let unsaid = dir.path().join("unsaid").join("work.sock");
    let shared = easing_beside(&unsaid, None).await;
    let _stops = Stops(shared.stopped.clone());
    assert_eq!(
        shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await,
        Err(
            "HARBOR isn't carried to tern: tern doesn't say its system, so only the person \
             carries a strict session there"
                .to_owned()
        ),
        "a machine that holds the fence and can't say its system takes none"
    );
    assert!(
        !shared.carries.exists(),
        "and nothing refused is kept as carried"
    );
    let alike = dir.path().join("alike").join("work.sock");
    let shared = easing_beside(&alike, Some("linux")).await;
    let _stops = Stops(shared.stopped.clone());
    assert_eq!(
        shared
            .carry_to_ease(&chose("s-harbour", "tern"), None)
            .await,
        Ok(()),
        "the same carry to a machine of its own system is made"
    );
}
