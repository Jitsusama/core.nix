//! A record a machine's node refused: held back alone, so every other
//! stop still reaches the machine, and read as the machine in reach.

use pineapple::pause::carry::{AGAIN_MS, Carrier, Gift};
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::realms::LINK_DOWN;
use super::super::{asked_with, machine, scratch};
use super::{LATER, NAME, kept_on, look, naming};

#[test]
fn a_stop_a_full_room_refuses_holds_no_other_stop_back_from_it() {
    let state = scratch("node-refused-alone");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let named = naming(&["full"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let mut asks = Vec::new();

    for at in [0, AGAIN_MS / 2, AGAIN_MS] {
        look(&mut carrier, &named, &state, at, &mut here);
        asks.push(asked_with(&here, "mycelium stops keep -- full ").len());
    }

    assert_eq!(
        asks,
        [2, 2, 4],
        "each stop is asked of the room in the one look, the first one's refusal \
         holding only itself back; neither is asked within its minute, and each \
         again once it is out"
    );
}

#[test]
fn a_refusal_shows_a_room_in_reach_so_a_resume_it_is_owed_waits_out_no_grown_wait() {
    let state = scratch("node-refused-reach");
    let (first, second) = (heard("slack:C1:1.000000"), heard("slack:C2:2.000000"));
    keep(&state, NAME, &first);
    keep(&state, LATER, &second);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    let resumed = |record: &Value| {
        let mut record = record.clone();
        record["resumed"] = json!({"at": 5, "by": "joel"});
        record
    };
    keep(&state, NAME, &resumed(&first));
    here.unreached = Some(LINK_DOWN);
    let mut due = AGAIN_MS;
    let mut failed_at = 0;
    for _ in 0..3 {
        failed_at = due;
        look(&mut carrier, &named, &state, failed_at, &mut here);
        due = carrier
            .again_at("room", Gift::Resume, NAME)
            .expect("it waits to be tried again");
    }
    assert_eq!(
        due - failed_at,
        4 * AGAIN_MS,
        "out of reach three times, the room's resume waits four minutes"
    );

    // Its link up again, the room holds the later stop as sent after
    // this machine's clock now reads, so it refuses that stop's resume.
    here.unreached = None;
    let later = ("room".to_owned(), LATER.to_owned());
    here.kept.get_mut(&later).expect("the room holds it")["sent"] = json!(due);
    keep(&state, LATER, &resumed(&second));
    let soon = failed_at + AGAIN_MS;
    let gives = look(&mut carrier, &named, &state, soon, &mut here);

    let of_room: Vec<(&str, bool)> = gives
        .iter()
        .filter(|one| one.machine == "room")
        .map(|one| (one.name.as_str(), one.failed.is_some()))
        .collect();
    assert_eq!(
        of_room,
        [(LATER, true)],
        "a minute on, the first resume still waiting, the one never failed there is \
         asked, and refused"
    );
    assert_eq!(
        carrier.again_at("room", Gift::Resume, NAME),
        Some(soon),
        "the room's node answered, so the wait is cut back to the minute, which is out"
    );
    let gives = look(&mut carrier, &named, &state, soon + 1_000, &mut here);
    assert_eq!(
        gives,
        vec![gave(NAME, "room", Gift::Resume)],
        "so the resume it was owed is given at the next look, the refused one held \
         back alone"
    );
    assert_eq!(
        kept_on(&here, "room").map(|kept| kept["resumed"].is_null()),
        Some(false),
        "and the room's node keeps the first stop as resumed"
    );
}
