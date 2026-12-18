//! A program's carry asked on a machine that made neither machine:
//! asked of the machine the session runs on only where that
//! machine's own record, said now, names this node its emptier.

use super::*;

/// Has tern say its record anew, naming `emptier` as the node that
/// empties it, and waits until skiff's `store` holds that word.
async fn tern_names(tern: &mut PlayedTern, store: &Memory, emptier: Option<&str>) {
    let mut record = facts::measure("tern", &facts::Sources::nowhere());
    record.state = Readiness::Ready;
    record.emptied_by = emptier.map(str::to_owned);
    says(&mut tern.writing, &[link::Frame::Machine(Box::new(record))]).await;
    let held = || {
        let machines = store.machines();
        let tern = machines.iter().find(|one| one.name == "tern");
        tern.is_some_and(|one| one.emptied_by.as_deref() == emptier)
    };
    eventually("skiff holds what tern says of its emptier", held).await;
}

// The ruling of mycelium's node code's owner: a paid node empties
// a machine it didn't make, so its program's
// carry is asked of a machine that names it. Until then a program's
// carry was asked only between two machines the asking machine
// made, so the node a machine named as its emptier could move none
// of that machine's sessions.
#[tokio::test]
async fn a_program_asks_a_carry_of_a_machine_that_names_its_node_as_emptier() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shares, store) = harbour_shared_with_a_machine(dir.path(), "wren");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut tern = PlayedTern::sharing(&store, &socket, Some(shares)).await;
    asks_as_a_unit(&socket);
    // Skiff made no machine for agents.
    machines_for_agents(&socket, "");
    let persons = "this asks from mover.service, an agent's, so it can't carry a hypha: only \
                   the person's own login does";
    for (id, emptier) in [(2, None), (3, Some("heron"))] {
        tern_names(&mut tern, &store, emptier).await;
        tern.client.ask(carry(id, "wren", WHY)).await;
        let answered = tern.client.next().await;
        assert_eq!(
            message(&answered),
            persons,
            "tern names {emptier:?} its emptier, so skiff asks it nothing: {answered}"
        );
    }
    tern_names(&mut tern, &store, Some("skiff")).await;
    for (id, to) in [(4, "skiff"), (5, "tern")] {
        tern.client.ask(carry(id, to, WHY)).await;
        let answered = tern.client.next().await;
        assert_eq!(
            message(&answered),
            persons,
            "nor is a carry to {to} asked, which moves it to no other worker: {answered}"
        );
    }
    tern.client.ask(carry(6, "wren", WHY)).await;
    let frame = tern.asked().await;
    let link::Frame::Carry { ask, .. } = &frame else {
        panic!("skiff asks tern, which names it, to carry it: {frame:?}");
    };
    let said = serde_json::to_value(&frame).expect("a frame is written");
    assert_eq!(
        said["Carry"],
        json!({"ask": ask, "quest": QUEST, "to": "wren",
               "asked": {"unit": UNIT, "why": WHY}}),
        "one frame, naming the unit and its reason, though skiff gave wren nothing of the \
         hypha: tern judges that by its maker's word"
    );
}
