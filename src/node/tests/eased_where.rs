//! Where a node's look to ease its own machine may carry a session,
//! as the node hands the look its machines: a node held to a file of
//! the only machines it carries onto (`--eases-onto-file`) hands the
//! look no machine but its own while the file names none, so the look
//! chooses no carry, however much room another machine says it has.

use std::collections::BTreeSet;

use super::*;

/// What a session off the person's screen for half an hour, with
/// nothing the person wrote in it and each background run it keeps
/// marked, says of itself besides.
fn idle() -> Value {
    let left = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(30);
    json!({
        "screen": {"focused": false, "since": left.to_string()},
        "driven": false, "leases": {"background": true},
    })
}

// The mover's first carry from a person's machine is to be shown with
// the node held to a file that names no machine until a hand writes
// one room into it (11 December 2026). No case handed a look the set
// such a file gives: this pins that it carries nowhere by it, beside
// the same node carrying once the set names the room.
#[tokio::test]
async fn a_look_held_to_a_file_that_names_no_machine_chooses_no_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut looked = Vec::new();
    for (case, only) in [
        ("none", BTreeSet::new()),
        ("tern", BTreeSet::from(["tern".to_owned()])),
    ] {
        let socket = dir.path().join(case).join("work.sock");
        let shared = easing_skiff_with(&socket, &["remote"], &idle(), &harbour_quests()).await;
        // As the node hands them: each machine the file names is one
        // it eases onto, and the only ones.
        let lines = looks_over_onto(&shared, &socket, (&only, Some(&only))).await;
        let to = lines
            .iter()
            .find(|line| line["choice"] == "carry")
            .and_then(|line| line["to"].as_str())
            .map(str::to_owned);
        let why = lines.last().and_then(|line| line["why"].as_str());
        looked.push((to, why.map(str::to_owned), lines));
    }
    let (to, why, lines) = &looked[0];
    assert_eq!(
        *to, None,
        "a file that names no machine: tern has room, and nothing is carried: {lines:?}"
    );
    assert!(
        why.as_deref().is_some_and(|why| why.starts_with(
            "no machine with room is a peer or a worker named here taking carries it may \
             carry to"
        )),
        "and its last line says no machine may take one: {lines:?}"
    );
    assert!(
        lines.iter().all(|line| line["choice"] == "nothing"),
        "nor is any session put to sleep for it, over on its processor alone: {lines:?}"
    );
    let (to, _, lines) = &looked[1];
    assert_eq!(
        to.as_deref(),
        Some("tern"),
        "the same node, its file naming tern, carries there: {lines:?}"
    );
}
