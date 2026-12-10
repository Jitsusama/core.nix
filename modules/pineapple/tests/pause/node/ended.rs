//! A stop's end at a machine whose node keeps its stops, where the end
//! fails: one whose answer is lost though it landed, one the node
//! refuses as sent before the copy it holds, and what a keep put
//! before an end meets once the end has landed.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, copy};
use pineapple::pause::{Plan, Runs};
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::realms::ANSWER_LOST;
use super::super::{json, machine, scratch};
use super::sent::{noted_at_first_put, peeking, stands_as_sent};
use super::{NAME, kept_on, look, naming};

/// How far ahead the clock here read as the stop was first given, in
/// milliseconds.
const AHEAD: u64 = 5 * AGAIN_MS;

/// A stop heard and kept under `state`, and a plan naming the room.
fn heard_here(state: &Path) -> (Value, Plan) {
    let record = heard("slack:C1:1.000000");
    keep(state, NAME, &record);
    (record, naming(&["room"]))
}

/// Takes the stop's record under `state` away, as forgetting it does.
fn forget(state: &Path) {
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("forgotten here");
}

/// What `note` says the room holds of the stop; null where it names
/// no room.
fn of_room(note: &Value) -> Value {
    let machines = note["machines"].as_array().into_iter().flatten();
    let room = machines.clone().find(|one| one["machine"] == "room");
    room.map_or(Value::Null, |room| room["holds"].clone())
}

/// What the note under `state` says the room holds of the stop.
fn noted_of_room(state: &Path) -> Value {
    of_room(&json(&state.join(format!("carried/{NAME}.json"))))
}

/// What `gives` says of the room.
fn to_room(gives: Vec<Carried>) -> Vec<Carried> {
    let room = |one: &Carried| one.machine == "room";
    gives.into_iter().filter(room).collect()
}

#[test]
fn an_end_that_may_have_landed_has_the_same_record_kept_again_given_anew() {
    let state = scratch("node-ended-lost");
    let (record, named) = heard_here(&state);
    let mut here = peeking(&state);
    let mut carrier = Carrier::default();
    carrier.carry(&named, &state, "here", AHEAD, &mut here);
    forget(&state);
    // The clock here stepped back, and the room keeps the end while
    // its answer is lost on the way back.
    here.machine.unreached = Some(ANSWER_LOST);
    let asked = here.machine.asked.len();

    let (gives, _) = carrier.carry(&named, &state, "here", 5_000, &mut here);

    let lost = "mycelium: unknown: room didn't answer within 30 s (exit status: 75)";
    assert_eq!(
        to_room(gives),
        vec![Carried {
            failed: Some(lost.to_owned()),
            ..gave(NAME, "room", Gift::Removal)
        }],
        "the end is told as failed, its answer never having come"
    );
    assert_eq!(
        (
            of_room(&noted_at_first_put(&here, asked)),
            noted_of_room(&state),
            kept_on(&here.machine, "room").map(|kept| kept["resumed"]["at"].clone()),
            stands_as_sent(&here.machine),
        ),
        (
            json!("asking"),
            Value::Null,
            Some(json!(5_000)),
            Some((false, AHEAD + 1))
        ),
        "the room is noted as asked while its end is put, and as holding the stop \
         or not once that failed where it may have landed; its node holds the end, \
         resumed as the clock read and sent after the copy it held"
    );
    keep(&state, NAME, &record);
    let mut here = here.machine;
    here.unreached = None;

    let gives = look(&mut carrier, &named, &state, 5_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (to_room(gives), stands_as_sent(&here)),
        (
            vec![gave(NAME, "room", Gift::Stop)],
            Some((true, AHEAD + 2))
        ),
        "the same record kept here again is given to the room anew, sent after \
         its end, so its node holds the stop as standing again"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_end_a_node_refuses_as_sent_before_the_copy_it_holds_is_asked_again_until_it_lands() {
    let state = scratch("node-ended-refused");
    let (record, named) = heard_here(&state);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, AHEAD, &mut here);
    // The note is put back as it was before the give, as a power loss
    // may leave it, the clock here stepped back, and the record gone.
    let note = state.join(format!("carried/{NAME}.json"));
    let mut older = json(&note);
    older["sent"] = json!(0);
    fs::write(&note, older.to_string()).expect("the note as it was before");
    forget(&state);
    let refused = |sent: u64| Carried {
        failed: Some(format!(
            "mycelium: refused: the record of that id there was sent at {AHEAD}, later \
             than this one's {sent} (exit status: 65)"
        )),
        ..gave(NAME, "room", Gift::Removal)
    };

    let gives = look(&mut carrier, &named, &state, 5_000, &mut here);

    assert_eq!(
        (
            to_room(gives),
            stands_as_sent(&here),
            noted_of_room(&state),
            carrier.again_in("room", Gift::Removal, NAME)
        ),
        (
            vec![refused(5_000)],
            Some((true, AHEAD)),
            record.clone(),
            Some(AGAIN_MS)
        ),
        "the node holds a copy sent later, so it refuses the end, which is told; \
         the room is noted as holding what it held, and its end is due in a minute"
    );
    let again = look(&mut carrier, &named, &state, 5_000 + AGAIN_MS, &mut here);
    assert_eq!(
        (again, stands_as_sent(&here)),
        (vec![refused(5_000 + AGAIN_MS)], Some((true, AHEAD))),
        "a minute on, the clock still short of what the node holds, the end is \
         asked again and refused again"
    );

    let landed = look(&mut carrier, &named, &state, AHEAD + AGAIN_MS, &mut here);

    assert_eq!(
        (landed, stands_as_sent(&here), note.exists()),
        (
            vec![gave(NAME, "room", Gift::Removal)],
            Some((false, AHEAD + AGAIN_MS)),
            false
        ),
        "asked once the clock is past what the node held, the end is kept there as \
         resumed, and what the room held is forgotten"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_keep_put_before_a_stops_end_that_lands_after_it_is_refused_by_the_node() {
    let state = scratch("node-ended-late-keep");
    let (record, named) = heard_here(&state);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, AHEAD, &mut here);
    forget(&state);
    // The clock here stepped back before the look that ends the stop.
    look(&mut carrier, &named, &state, 5_000, &mut here);
    let mycelium = named.mycelium.clone().expect("the plan names a mycelium");
    let late = ["stops", "keep", "--", "room"]
        .map(str::to_owned)
        .into_iter()
        .chain([copy(NAME, &record, AHEAD).to_string()])
        .collect::<Vec<_>>();

    let answer = here.run(&mycelium, &late);

    assert_eq!(
        (answer, stands_as_sent(&here)),
        (
            Err(format!(
                "mycelium: refused: the record of that id there was sent at {}, later \
                 than this one's {AHEAD} (exit status: 65)",
                AHEAD + 1
            )),
            Some((false, AHEAD + 1))
        ),
        "the stop's copy, put before its end and landing after it, is refused by the \
         end the node holds, which says it was sent later whatever the clock read"
    );
    let _ = fs::remove_dir_all(&state);
}
