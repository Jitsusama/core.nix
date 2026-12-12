//! What a node keeps of a claim while a pi host here wakes the
//! session that made it: the claim, for as long as its pi may yet
//! name itself, and no longer.

use super::*;

/// Has a pi host here wake `session`, known to `store`, `ago` before
/// now: its presence is written as the host writes it, owned by
/// nobody, hosted, listening and naming the boot it woke in, so it
/// lives by no owner until its own pi names itself.
fn wakes(store: &Memory, session: &str, ago: jiff::SignedDuration) {
    let presence = store
        .presences()
        .into_iter()
        .find(|presence| presence.session == session)
        .expect("its presence is here");
    let mut body = (*presence.body).clone();
    body.as_object_mut().expect("a presence").remove("owner");
    body["state"] = json!("listening");
    body["at"] = json!((jiff::Timestamp::now() - ago).to_string());
    body["boot"] = json!(store::folders::boot_id());
    body["hosted"] = json!({"host": "lent", "conversation": session});
    store.start_here(session, body, false);
}

/// A folder of session logs beside `socket` that reads and holds
/// none, so a claim that lapses is forgotten rather than kept until
/// the logs can be read.
fn logs_hold_none(socket: &Path) {
    let logs = socket.with_file_name("sessions").join("--home-joel--");
    fs::create_dir_all(&logs).expect("made");
}

/// What the node at `socket` answers OSPHT4's session as it says it
/// heads its own quest and orchestrates HARBOR's, which the steward
/// claimed.
async fn another_claims(socket: &Path) -> Reply {
    let harbour = ["QEST-20261115-HARBOR"];
    claims(socket, P7002, Some("QEST-20261108-OSPHT4"), &harbour).await
}

// Our round on #1569 (2026-12-07, F4): a session a pi host here has
// just woken lives by no owner until its pi names itself, so for that
// half minute it stood by nothing, and whoever claimed or read a
// claim then had its claim forgotten: the carries it ordered once it
// ran were refused until it claimed again.
#[tokio::test]
async fn a_claim_is_kept_while_a_host_wakes_the_session_that_made_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    logs_hold_none(&socket);
    wakes(&store, "s-steward", jiff::SignedDuration::ZERO);
    let refused = another_claims(&socket)
        .await
        .expect_err("the steward's claim stands while it wakes");
    assert!(
        refused.contains("already orchestrates QEST-20261115-HARBOR by this node's record"),
        "refused as it is of one that runs: {refused}"
    );
    let kept = chain::Orchestrations::read(&socket.with_file_name("orchestrations.json"))
        .expect("the record reads");
    assert_eq!(
        kept.sessions.keys().collect::<Vec<_>>(),
        ["s-steward"],
        "and the record keeps what the steward claimed"
    );
}

// What that standing rests on: a wake older than a pi takes to name
// itself is nobody's, as one whose host was ended first, so what its
// session claimed lapses as an ended session's does.
#[tokio::test]
async fn a_wake_no_host_finished_keeps_no_claim() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    steward_claims(&socket).await;
    logs_hold_none(&socket);
    wakes(&store, "s-steward", jiff::SignedDuration::from_mins(3));
    assert_eq!(
        another_claims(&socket).await,
        Ok(Response::Orchestrated),
        "three minutes on no pi will name itself, so another may take it up"
    );
    let kept = chain::Orchestrations::read(&socket.with_file_name("orchestrations.json"))
        .expect("the record reads");
    assert_eq!(
        kept.sessions.keys().collect::<Vec<_>>(),
        ["s-weigh"],
        "and the record holds the steward's claim no more"
    );
}
