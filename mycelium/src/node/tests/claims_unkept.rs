//! What a node answers the three asks of who orchestrates what: a
//! session saying what it orchestrates, a read of that, and a free of
//! a hypha. A node keeps no such record. Each ask is answered in the
//! shape a harness from before this reads, to whoever asks, and
//! nothing is proved, read or written for it.

use super::*;

/// Where a node from before this kept who orchestrates what, beside
/// `socket`.
fn record(socket: &Path) -> PathBuf {
    socket.with_file_name("orchestrations.json")
}

/// Lays beside `socket` the record a node from before this left, in
/// which the steward's session heads its hypha and orchestrates
/// HARBOR's, and answers what it holds.
fn left_by_a_node_before(socket: &Path) -> String {
    let left = json!({"sessions": {"s-steward": {
        "address": "WCJQSG", "heads": "QEST-20261007-WCJQSG",
        "quests": ["QEST-20261115-HARBOR"], "at": "2026-11-23T22:00:00Z",
    }}})
    .to_string();
    fs::write(record(socket), &left).expect("the record is laid");
    left
}

// Two sessions each say they orchestrate HARBOR's hypha. A node that
// kept the first one's word refused the second.
#[tokio::test]
async fn each_session_that_says_it_orchestrates_a_hypha_is_answered_and_none_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    let harbour = ["QEST-20261115-HARBOR"];
    assert_eq!(
        claims(&socket, P7002, Some("QEST-20261108-OSPHT4"), &harbour).await,
        Ok(Response::Orchestrated),
        "a second session naming a hypha the first named is answered as the first was"
    );
    assert!(
        !record(&socket).exists(),
        "and the node wrote no record of either"
    );
}

// An ask that names hyphae and no head, and one from the person's
// own login, which is no session's: each was refused before any
// record was read.
#[tokio::test]
async fn an_orchestration_said_with_no_head_or_by_no_session_is_answered_too() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    let harbour = ["QEST-20261115-HARBOR"];
    assert_eq!(
        claims(&socket, P7001, None, &harbour).await,
        Ok(Response::Orchestrated),
        "hyphae said with no head are answered, since nothing is judged of them"
    );
    asks_as_the_person(&socket);
    let said = Request::Orchestrates(crate::wire::OrchestratesAsked {
        heads: Some("QEST-20261007-WCJQSG".to_owned()),
        quests: vec!["QEST-20261115-HARBOR".to_owned()],
    });
    assert_eq!(
        ask(socket.clone(), said).await,
        Ok(Response::Orchestrated),
        "an ask no session's process makes is answered, since nobody is proved for it"
    );
    assert!(!record(&socket).exists(), "and the node wrote no record");
}

// A record a node from before this left names the steward's session.
// A node that read it answered the steward what it held.
#[tokio::test]
async fn what_a_session_orchestrates_reads_as_none_whatever_a_record_left_here_says() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    let left = left_by_a_node_before(&socket);
    asks_below(&socket, P7001);
    assert_eq!(
        ask(socket.clone(), Request::Orchestrating).await,
        Ok(Response::Orchestrating {
            heads: None,
            quests: Vec::new(),
        }),
        "the session that record names is answered that it orchestrates none"
    );
    assert_eq!(
        fs::read_to_string(record(&socket)).ok(),
        Some(left),
        "and the record lies as it was left"
    );
}

// A free was the person's own login's alone, and refused of a hypha
// no session held. An agent's is answered now, and so is the
// person's of a hypha the record left here doesn't name.
#[tokio::test]
async fn a_free_is_answered_to_whoever_asks_and_changes_no_record_left_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let (_stop, _node, _client) = orchestrated(&socket, &orchestrations(), &[]).await;
    let left = left_by_a_node_before(&socket);
    asks_below(&socket, P7002);
    assert_eq!(
        frees(&socket, "QEST-20261115-HARBOR").await,
        Ok(Response::Orchestrated),
        "an agent's free is answered, since nothing is held for it to take"
    );
    asks_as_the_person(&socket);
    assert_eq!(
        frees(&socket, "QEST-20261115-5HJZ8Z").await,
        Ok(Response::Orchestrated),
        "and so is the person's of a hypha no record names"
    );
    assert_eq!(
        fs::read_to_string(record(&socket)).ok(),
        Some(left),
        "and the record lies as it was left, HARBOR's hypha still in it"
    );
}
