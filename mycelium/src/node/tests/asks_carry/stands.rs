//! A program's carry said with how long its order stands, and its
//! taking back of that order, as the node of the machine that made
//! both machines asks each of the machine the session runs on: in
//! the one frame a program's carry is asked in.

use super::*;

/// What skiff answers its client next, where it answers in time.
async fn answer_of(tern: &mut PlayedTern) -> Value {
    tokio::time::timeout(PATIENCE, tern.client.next())
        .await
        .expect("skiff answers its client in time, having asked no machine")
}

// A program that empties a machine asked a refused carry again each
// minute, since a refusal spent the order. It says for how many
// seconds the order stands, and its node hands that on in the frame
// as it was said, for the node there to tell its session by.
#[tokio::test]
async fn a_programs_carry_says_how_long_its_order_stands_in_the_frame_it_is_asked_in() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    let mut asking = carry(2, "wren", WHY);
    asking["stands"] = json!(1200);
    tern.client.ask(asking).await;
    let frame = tern.asked().await;
    let link::Frame::Carry { ask, .. } = &frame else {
        panic!("skiff asks tern to carry it: {frame:?}");
    };
    let said = serde_json::to_value(&frame).expect("a frame is written");
    assert_eq!(
        said["Carry"],
        json!({"ask": ask, "quest": QUEST, "to": "wren",
               "asked": {"unit": UNIT, "why": WHY, "stands": 1200}}),
        "one frame, naming how long its order stands beside who asks and why"
    );
    let until = "2026-12-17T07:42:00.000Z";
    let stands = Response::Carried(json!({
        "step": "handed", "state": "done", "machine": "wren",
        "sessions": [], "handed": ["HARBOR"], "standsUntil": until,
    }));
    let answered = tern.answers(*ask, Ok(stands)).await;
    assert_eq!(
        answered["carried"]["standsUntil"],
        json!(until),
        "and the program is answered until when it stands there: {answered}"
    );
}

// A session holds an order an hour at the most. One asked for longer,
// or for no second, is refused by the node the program asks, which
// names itself and ends on the ask that works, and no machine is
// asked.
#[tokio::test]
async fn an_order_asked_to_stand_no_second_or_more_than_an_hour_is_asked_of_no_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    for (id, stands, why) in [
        (
            2,
            0,
            "skiff lets an order stand a second at least, and 0 is fewer: ask with `--stands \
             1` or more",
        ),
        (
            3,
            3601,
            "skiff lets an order stand an hour at most, and 3601 seconds is more: ask with \
             `--stands 3600` or fewer",
        ),
    ] {
        let mut asking = carry(id, "wren", WHY);
        asking["stands"] = json!(stands);
        tern.client.ask(asking).await;
        let answered = answer_of(&mut tern).await;
        assert_eq!(message(&answered), why, "{stands} seconds: {answered}");
    }
}

// An order that stands goes whenever its session is free, so a
// program that leaves the machine as it is after all must be able to
// take it back. It asks its node in a word of its own, which a node
// from before this answers as none it knows; and the node asks the
// machine in a carry's frame, said as withdrawn and with no reason,
// which a node there from before this refuses with no session told.
// It holds no turn of the pair: a quest whose carry is in hand is
// taken back all the same.
#[tokio::test]
async fn a_program_takes_its_order_back_in_a_frame_that_says_no_reason() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    tern.client.ask(carry(2, "wren", WHY)).await;
    let link::Frame::Carry { ask: carried, .. } = tern.asked().await else {
        panic!("skiff asks tern to carry it");
    };
    let taking = json!({"id": 3, "ask": "carry-withdrawn", "quest": QUEST, "to": "wren"});
    tern.client.ask(taking).await;
    let frame = tern.asked().await;
    let link::Frame::Carry { ask, .. } = &frame else {
        panic!("skiff asks tern to take it back: {frame:?}");
    };
    let said = serde_json::to_value(&frame).expect("a frame is written");
    assert_eq!(
        said["Carry"],
        json!({"ask": ask, "quest": QUEST, "to": "wren",
               "asked": {"unit": UNIT, "why": "", "withdrawn": true}}),
        "one frame, withdrawn and with no reason, while the carry itself is unanswered"
    );
    assert_ne!(*ask, carried, "an ask of its own, beside the carry's");
    let taken = Response::Carried(json!({
        "step": "withdrawn", "state": "done", "machine": "wren", "sessions": ["HARBOR"],
    }));
    let answered = tern.answers(*ask, Ok(taken)).await;
    assert_eq!(
        (
            &answered["id"],
            &answered["carried"]["step"],
            &answered["carried"]["sessions"]
        ),
        (&json!(3), &json!("withdrawn"), &json!(["HARBOR"])),
        "and the program is answered which sessions were told: {answered}"
    );
}

// A node from before a taking back drops the word and reads a carry
// that says no reason, which it refuses in its own words about a
// carry. The program is answered what is so instead: nothing was
// taken back there, and what becomes of an order that node took.
#[tokio::test]
async fn a_taking_back_that_an_older_node_refuses_as_a_carry_says_nothing_was_taken_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (_socket, mut tern) = skiff_asked_by_a_unit(dir.path(), "tern\nwren\n").await;
    let taking = json!({"id": 2, "ask": "carry-withdrawn", "quest": QUEST, "to": "wren"});
    tern.client.ask(taking).await;
    let link::Frame::Carry { ask, .. } = tern.asked().await else {
        panic!("skiff asks tern to take it back");
    };
    let older = "a carry a program asks names the unit that asks, in 128 bytes at most, and \
                 says why, both with the machine that asks in a line of 1024 bytes at most \
                 that holds no control or format character, so nothing was asked";
    let answered = tern.answers(ask, Err(older.to_owned())).await;
    assert_eq!(
        message(&answered),
        "tern's node is from before a carry's taking back, so nothing was taken back there: \
         an order it took is spent as its session answers it",
        "said of the machine asked, in place of its words about a carry: {answered}"
    );
}

// Only a program's order stands, so only a program takes one back.
// The person's login asks a carry with no reason and is carried for;
// said as a taking back it must carry nothing.
#[tokio::test]
async fn a_taking_back_asked_from_no_agents_unit_carries_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let mut tern = PlayedTern::linked_to(&Memory::default(), &socket).await;
    let taking = json!({"id": 2, "ask": "carry-withdrawn", "quest": QUEST, "to": "wren"});
    tern.client.ask(taking).await;
    let answered = answer_of(&mut tern).await;
    assert_eq!(
        message(&answered),
        "skiff takes back only a carry that a program in an agents' unit asked, and this \
         asker runs in none: nothing was carried and nothing taken back",
        "the person's own login is refused, and tern is asked no carry: {answered}"
    );
}
