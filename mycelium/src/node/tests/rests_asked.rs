//! What a node weighs of the asks it holds itself before it says a
//! link would rest: a carry it asked that laid no mark, and a run it
//! placed on an agents' machine that the machine has yet to answer.

use super::carried::{carried, handed};
use super::rests_more::{MACHINES, linking, row};
use super::*;

// Council 000016 (F1), 9 December 2026: the marks under the node's
// state name only a carry whose ask gave a seat. One asked of a room
// that held a seat already, or of a quest no seat is given on, is
// asked all the same and lays none, and both its rooms read as ones
// whose link would rest while the carry was in flight. The node holds
// each ask it has no answer to, and tells it; that is weighed.
#[tokio::test]
async fn a_carry_asked_that_laid_no_mark_keeps_both_its_machines_till_it_is_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _claims) = linking(dir.path(), &MACHINES);
    for machine in ["tern", "wren"] {
        assert_eq!(
            row(&shared, machine)["rests"],
            json!(true),
            "{machine} is past the ground, with nothing on it"
        );
    }

    let asking = shared.tell_asking(("QEST-20261209-HARBOR", "tern", "wren"));

    for machine in ["tern", "wren"] {
        assert_eq!(
            row(&shared, machine)["keeps"],
            json!(["carries"]),
            "{machine} is named by a carry asked and not answered, though no mark says so"
        );
    }
    shared.asking_over(asking);
    for machine in ["tern", "wren"] {
        assert_eq!(
            row(&shared, machine)["rests"],
            json!(true),
            "{machine} rests again once the carry is answered"
        );
    }
}

// A room asked for the person's carry of its seat to the room beside
// it answers at once that its own node carries it on (a lead's ruling
// of 9 December 2026), and that node asks the room beside for the
// seat's arrival seconds or minutes later. That room lets the arrival
// only by what this machine tells of the carry then, and the ask's
// line went as the answer came: so the carry would never arrive, and
// both rooms read as ones whose link would rest while it was in
// flight.
#[tokio::test]
async fn a_carry_a_machine_answers_as_handed_to_its_node_is_told_on_and_keeps_its_machines() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _claims) = linking(dir.path(), &MACHINES);
    let carry = ("QEST-20261209-HARBOR", "tern", "wren");
    let asking = shared.tell_asking(carry);
    let handed = json!({
        "step": "handed", "state": "done", "machine": "wren", "sessions": [],
        "handed": ["HARBOR"], "ms": 12, "steps": [],
    });

    shared.keep_asked_carry(&[], &handed, carry).await;
    shared.asking_over(asking);

    let told = shared.store.told_carries();
    let told: Vec<Value> = told.get(&shared.machine).cloned().unwrap_or_default();
    let [line] = told.as_slice() else {
        panic!("the carry is told on, once: {told:?}");
    };
    assert_eq!(
        (
            &line["by"],
            &line["quest"],
            &line["from"],
            &line["to"],
            &line["left"]
        ),
        (
            &json!("person"),
            &json!("QEST-20261209-HARBOR"),
            &json!("tern"),
            &json!("wren"),
            &json!(false)
        ),
        "as the person's and not left, as its ask was told: {line}"
    );
    for machine in ["tern", "wren"] {
        assert_eq!(
            row(&shared, machine)["keeps"],
            json!(["carries"]),
            "{machine} is named by a carry its node carries on yet"
        );
    }
}

// Council 000016 (F3): a run was counted against its room only once
// the room answered that it runs, up to thirty seconds after the node
// placed it and sent it over the very link judged. It is counted from
// its placing.
#[tokio::test]
async fn a_run_placed_on_a_machine_keeps_it_before_the_worker_machine_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, _claims) = linking(dir.path(), &MACHINES);
    // Where the stand-in for the end of wren's link is kept.
    shared.node = dir.path().join("node");
    shared.runs = Arc::new(runs_of(&dir.path().join("node.sock")));
    shared.vouched = Some(Arc::new(Vouched {
        by: By::Person,
        charged: None,
        unfenced: None,
        sprouted_from: None,
    }));
    let wren = json!({"Carry": {
        "machine": "wren", "reopens": true, "hyphae": true, "senses": true, "runs": true,
    }});
    let (mut lines, _writing) = carried(&shared, &wren).await;
    let mut asking = std::pin::pin!(shared.run(run_of("wren", "true")));

    let asked = handed(&mut lines, &mut asking).await;

    assert_eq!(
        asked["asked"]["Run"]["command"][2],
        json!("true"),
        "the run crosses wren's link: {asked}"
    );
    assert_eq!(
        row(&shared, "wren")["keeps"],
        json!(["handed"]),
        "a run on its way keeps its room before the room says it runs"
    );
}
