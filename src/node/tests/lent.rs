//! The tests of a carry to a machine a provider's link lent, a room
//! included, that says its launcher makes a carry's arrival a
//! session (`starts_carried`): the refusal every other lent machine
//! is given is lifted for it alone, by the ask a carry makes of its
//! starts and by the node's own carries, and what it says is read as
//! it crosses the wire.

use super::*;

/// What a carry to a lent machine that doesn't say so is refused with.
const NOT_YET: &str = "where a carried session doesn't start yet";

/// `machine` as it says, in the word that crosses the wire, that a
/// carried session starts there.
fn starting_carried(mut machine: facts::Machine) -> facts::Machine {
    let said = machine.declared.take().unwrap_or_default();
    let mut said = serde_json::to_value(said).expect("what it declares is written");
    said["starts_carried"] = json!(true);
    machine.declared = Some(serde_json::from_value(said).expect("and read again"));
    machine
}

/// Asks the node at `socket` whether it takes `session`'s arrival on
/// `to`, carried from skiff.
async fn takes(socket: &Path, to: &str, session: &str) -> Result<Response, String> {
    let one = crate::carry::Done {
        session: session.to_owned(),
        started_before: None,
    };
    let arrival = crate::carry::arriving("QEST-20261107-HARBOR", "skiff", to, &one, None);
    let asked = Request::Takes(Taking {
        starts: vec![arrival],
        ordered: false,
        proven: false,
    });
    ask(socket.to_owned(), asked).await
}

#[tokio::test]
async fn a_carrys_arrival_is_weighed_on_a_lent_machine_that_says_it_starts_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let (_stop, _node, _client) = orchestrated_in(&store, &socket, &orchestrations(), &[]).await;
    // Each is a room a provider's link lent; only tern says a carried
    // session starts there.
    let tern = starting_carried(reaching_basin("tern", false, true));
    for machine in [tern, reaching_basin("heron", false, true)] {
        store.put_machine(&machine).expect("what it said is kept");
    }
    store.mark_worker("tern", true);
    store.mark_worker("heron", true);
    asks_as_person(&socket);
    // A session's arrival, and the quest's own trees', whose session
    // is the quest.
    for session in ["s-a", "QEST-20261107-HARBOR"] {
        let says_so = takes(&socket, "tern", session).await;
        assert!(
            !matches!(&says_so, Err(why) if why.contains(NOT_YET)),
            "{session} to a lent machine that says it starts one is weighed as any \
             arrival: {says_so:?}"
        );
        let silent = takes(&socket, "heron", session).await;
        assert!(
            matches!(&silent, Err(why) if why.contains(NOT_YET) && why.contains("heron")),
            "{session} to one that says nothing is carried nowhere still: {silent:?}"
        );
    }
}

#[tokio::test]
async fn a_node_carries_a_session_to_a_lent_machine_that_says_it_starts_one() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let shared = easing_skiff(&socket, &["remote"]).await;
    shared.store.mark_worker("tern", true);
    let refused = shared
        .carry_to_ease(&chose("s-harbour", "tern"), None)
        .await;
    assert!(
        refused.as_ref().is_err_and(|why| why.contains(NOT_YET)),
        "while tern says nothing of it, nothing is carried there: {refused:?}"
    );
    let tern = starting_carried(fenced("tern", &["remote"]));
    shared
        .store
        .put_machine(&tern)
        .expect("what it said is kept");
    shared.store.mark_worker("tern", true);
    let carried = shared
        .carry_to_ease(&chose("s-harbour", "tern"), None)
        .await;
    assert!(
        !carried.as_ref().is_err_and(|why| why.contains(NOT_YET)),
        "once tern says a carried session starts there, its carry goes on to what \
         any carry is judged by: {carried:?}"
    );
}

#[test]
fn what_a_machine_says_of_starting_a_carried_session_crosses_as_one_word() {
    let silent = serde_json::to_value(crate::declared::Declared::default()).expect("written");
    assert!(
        silent.get("starts_carried").is_none(),
        "one that starts none says nothing of it: {silent}"
    );
    let tern = starting_carried(fenced("tern", &["remote"]));
    let said = serde_json::to_value(tern.declared).expect("written");
    assert_eq!(
        said.get("starts_carried"),
        Some(&json!(true)),
        "one that starts them says so by that word, read and written alike: {said}"
    );
    // Only that word starts one: a shape a later build may write is
    // read with all else the machine says, as saying nothing.
    for odd in [json!(false), json!(null), json!("yes"), json!(1), json!({})] {
        let mut said = said.clone();
        said["starts_carried"] = odd.clone();
        let read: crate::declared::Declared =
            serde_json::from_value(said).expect("what else it declares is read");
        let written = serde_json::to_value(read).expect("written");
        assert!(
            written.get("starts_carried").is_none() && written.get("fence").is_some(),
            "a machine that says {odd} of it starts none, and loses nothing else it \
             says: {written}"
        );
    }
}
