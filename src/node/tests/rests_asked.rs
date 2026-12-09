//! What a node weighs of the asks it holds itself before it says a
//! link would rest: a carry it asked that laid no mark, and a run it
//! placed on a room that the room has yet to answer.

use super::carried::{carried, handed};
use super::rests_more::{ROOMS, linking, row};
use super::*;

// Council 000016 (F1), 9 December 2026: the marks under the node's
// state name only a carry whose ask gave a seat. One asked of a room
// that held a seat already, or of a quest no seat is given on, is
// asked all the same and lays none, and both its rooms read as ones
// whose link would rest while the carry was in flight. The node holds
// each ask it has no answer to, and tells it; that is weighed.
#[tokio::test]
async fn a_carry_asked_that_laid_no_mark_keeps_both_its_rooms_till_it_is_answered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (shared, _claims) = linking(dir.path(), &ROOMS);
    for room in ["tern", "wren"] {
        assert_eq!(
            row(&shared, room)["rests"],
            json!(true),
            "{room} is past the ground, with nothing on it"
        );
    }

    let asking = shared.tell_asking(("QEST-20261209-HARBOR", "tern", "wren"));

    for room in ["tern", "wren"] {
        assert_eq!(
            row(&shared, room)["keeps"],
            json!(["carries"]),
            "{room} is named by a carry asked and not answered, though no mark says so"
        );
    }
    shared.asking_over(asking);
    for room in ["tern", "wren"] {
        assert_eq!(
            row(&shared, room)["rests"],
            json!(true),
            "{room} rests again once the carry is answered"
        );
    }
}

// Council 000016 (F3): a run was counted against its room only once
// the room answered that it runs, up to thirty seconds after the node
// placed it and sent it over the very link judged. It is counted from
// its placing.
#[tokio::test]
async fn a_run_placed_on_a_room_keeps_it_before_the_room_answers() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut shared, _claims) = linking(dir.path(), &ROOMS);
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
