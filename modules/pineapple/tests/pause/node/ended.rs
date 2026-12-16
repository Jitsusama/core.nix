//! A stop's end at a machine whose node keeps its stops, where the end
//! fails: one whose answer is lost though it landed, one the node
//! refuses as sent before the copy it holds, one no link carried,
//! and one cut off as it is put. The last two cases hold the fake node
//! to the fields a node keeps, of a stop and of its resume.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, Landed};
use pineapple::pause::{Plan, Runs};
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::realms::{ANSWER_LOST, LINK_DOWN};
use super::super::{Machine, json, machine, scratch};
use super::all::UNSTARTED;
use super::sent::{noted_at_first_put, peeking, stands_as_sent};
use super::{BY_HAND, HOLDS, NAME, kept_on, look, naming};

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

/// What `note` says the room holds of the stop; none where it names
/// no room.
fn of_room(note: &Value) -> Option<Value> {
    let machines = note["machines"].as_array().into_iter().flatten();
    let room = machines.clone().find(|one| one["machine"] == "room");
    room.map(|room| room["holds"].clone())
}

/// What the note under `state` says the room holds of the stop.
fn noted_of_room(state: &Path) -> Option<Value> {
    of_room(&json(&state.join(format!("carried/{NAME}.json"))))
}

/// A room whose node holds the stop as sent at [`AHEAD`], under a
/// note here whose stamp is behind it, as a note put back from before
/// copies were stamped leaves it, and the record here gone: what is
/// sent it while the clock here reads less, it refuses.
fn held_ahead(state: &Path) -> (Value, Plan, Machine, Carrier) {
    let (record, named) = heard_here(state);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, state, AHEAD, &mut here);
    let note = state.join(format!("carried/{NAME}.json"));
    let mut older = json(&note);
    older["sent"] = json!(0);
    fs::write(&note, older.to_string()).expect("the note with no stamp");
    forget(state);
    (record, named, here, carrier)
}

/// What is told of a `gift` the room's node refused as sent at `sent`,
/// before the copy it holds: of a stop what the node said, and of an
/// end the way out by hand beside it.
fn turned_away(gift: Gift, sent: u64) -> Carried {
    let by_hand = match gift {
        Gift::Stop => None,
        Gift::Resume | Gift::Removal => Some(format!("{HOLDS}stops drop -- room {NAME}{BY_HAND}")),
    };
    Carried {
        failed: Some(format!(
            "mycelium: refused: the record of that id there was sent at {AHEAD}, later \
             than this one's {sent} (exit status: 65)"
        )),
        by_hand,
        ..gave(NAME, "room", gift)
    }
}

/// Puts `copy` to the fake node of a machine no link reaches. The fake
/// stands for a client that refuses a record holding a field no node
/// keeps before any link is asked, so it fails whatever machine is
/// named.
fn put_to_away(copy: &Value) {
    let named = naming(&["room"]);
    let mycelium = named.mycelium.expect("the plan names a mycelium");
    let put = ["stops", "keep", "--", "away"].map(str::to_owned);
    let _ = machine().run(&mycelium, &[&put[..], &[copy.to_string()][..]].concat());
}

/// What `gives` says of the room.
pub(super) fn to_room(gives: Vec<Carried>) -> Vec<Carried> {
    let room = |one: &Carried| one.machine == "room";
    gives.into_iter().filter(room).collect()
}

/// Holds that `record`, kept again under `state` once its end failed
/// at a room that took it at five seconds, is given that room no more
/// at a look a minute after the end: its node holds it as it was sent.
fn given_nothing_more(
    state: &Path,
    record: &Value,
    named: &Plan,
    (carrier, here): (&mut Carrier, &mut Machine),
) {
    keep(state, NAME, record);

    let gives = look(carrier, named, state, 6_000 + AGAIN_MS, here);

    assert_eq!(
        (to_room(gives), stands_as_sent(here)),
        (Vec::new(), Some((true, 5_000))),
        "the same record kept here again is the one the room holds, so it is \
         given nothing more"
    );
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
            landed: Landed::MayThis,
            ..gave(NAME, "room", Gift::Removal)
        }],
        "the end is told as failed, its answer never having come, and as one that \
         may have landed from this ask, which it did"
    );
    assert_eq!(
        (
            of_room(&noted_at_first_put(&here, asked)),
            noted_of_room(&state),
            kept_on(&here.machine, "room").map(|kept| kept["resumed"]["at"].clone()),
            stands_as_sent(&here.machine),
        ),
        (
            Some(json!("asking")),
            Some(json!({})),
            Some(json!(5_000)),
            Some((false, AHEAD + 1))
        ),
        "the room is noted as asked while its end is put, and as holding a copy no \
         record equals, the stop or its end, once that failed where it may have \
         landed; its node holds the end, resumed as the clock read and sent after \
         the copy it held"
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
    let (_, named, mut here, mut carrier) = held_ahead(&state);
    let note = state.join(format!("carried/{NAME}.json"));
    let refused = |sent: u64| turned_away(Gift::Removal, sent);

    let gives = look(&mut carrier, &named, &state, 5_000, &mut here);

    assert_eq!(
        (
            to_room(gives),
            stands_as_sent(&here),
            noted_of_room(&state),
            carrier.again_in(("room", None), Gift::Removal, NAME)
        ),
        (
            vec![refused(5_000)],
            Some((true, AHEAD)),
            Some(json!({})),
            Some(AGAIN_MS)
        ),
        "the node holds a copy sent later, so it refuses the end, which is told; \
         the room is noted as holding a copy no record equals, the note not knowing \
         the one its node holds, and its end is due in a minute"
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
fn an_end_a_node_refused_has_the_same_record_kept_again_given_anew() {
    let state = scratch("node-ended-refused-kept-again");
    let (record, named, mut here, mut carrier) = held_ahead(&state);
    look(&mut carrier, &named, &state, 5_000, &mut here);
    keep(&state, NAME, &record);

    let gives = look(&mut carrier, &named, &state, 5_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (to_room(gives), stands_as_sent(&here)),
        (
            vec![turned_away(Gift::Stop, 5_000 + AGAIN_MS)],
            Some((true, AHEAD))
        ),
        "a refused end leaves what the room's node holds unknown here, so the \
         same record kept here again is given anew, where one no link carried \
         is given nothing; the node, still holding a copy sent later, refuses it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_end_no_link_carried_leaves_the_room_noted_as_holding_what_it_held() {
    let state = scratch("node-ended-unreached");
    let (record, named) = heard_here(&state);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 5_000, &mut here);
    forget(&state);
    here.unreached = Some(LINK_DOWN);

    let gives = look(&mut carrier, &named, &state, 6_000, &mut here);

    let down = "mycelium: unreached: no link reaches room now (exit status: 69)";
    assert_eq!(
        (to_room(gives), noted_of_room(&state), stands_as_sent(&here)),
        (
            vec![Carried {
                failed: Some(down.to_owned()),
                ..gave(NAME, "room", Gift::Removal)
            }],
            Some(record.clone()),
            Some((true, 5_000))
        ),
        "an end no link carried can't have landed, so the room is noted as \
         holding the stop, as its node does"
    );
    here.unreached = None;
    given_nothing_more(&state, &record, &named, (&mut carrier, &mut here));
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_end_the_client_here_couldnt_start_leaves_the_room_noted_as_holding_what_it_held() {
    let state = scratch("node-ended-unstarted");
    let (record, named) = heard_here(&state);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 5_000, &mut here);
    forget(&state);
    here.refusing = Some("mycelium stops ");
    here.refusal = Some(UNSTARTED);

    let gives = look(&mut carrier, &named, &state, 6_000, &mut here);

    assert_eq!(
        (to_room(gives), noted_of_room(&state), stands_as_sent(&here)),
        (
            vec![Carried {
                failed: Some(UNSTARTED.to_owned()),
                ..gave(NAME, "room", Gift::Removal)
            }],
            Some(record.clone()),
            Some((true, 5_000))
        ),
        "an end the client here couldn't start was sent nowhere, so the room is \
         noted as holding the stop, as its node does, and not as holding it or not, \
         as after an end its node refused"
    );
    here.refusing = None;
    given_nothing_more(&state, &record, &named, (&mut carrier, &mut here));
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn an_end_cut_off_as_it_is_put_has_the_same_record_kept_again_given_anew() {
    let state = scratch("node-ended-cut-off");
    let (record, named) = heard_here(&state);
    let mut here = peeking(&state);
    Carrier::default().carry(&named, &state, "here", AHEAD, &mut here);
    forget(&state);
    let asked = here.machine.asked.len();
    // The clock here stepped back, and the daemon is cut off once the
    // room's node has kept the end: the note stands as it was written
    // before the put, and a daemon started since knows nothing more.
    Carrier::default().carry(&named, &state, "here", 5_000, &mut here);
    let cut_off = noted_at_first_put(&here, asked);
    fs::write(&here.record, cut_off.to_string()).expect("the note as the put found it");
    keep(&state, NAME, &record);
    let mut here = here.machine;

    let gives = look(&mut Carrier::default(), &named, &state, 6_000, &mut here);

    assert_eq!(
        (of_room(&cut_off), to_room(gives), stands_as_sent(&here)),
        (
            Some(json!("asking")),
            vec![gave(NAME, "room", Gift::Stop)],
            Some((true, AHEAD + 2))
        ),
        "the room, noted as asked when its end was cut off, is given the same \
         record kept here again, sent after the end its node holds"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
#[should_panic(expected = "a node keeps no field Some(\"ended\") of a stop")]
fn a_copy_holding_a_field_no_node_keeps_fails_the_case_that_put_it() {
    put_to_away(&json!({"id": NAME, "ended": true}));
}

#[test]
#[should_panic(expected = "a node keeps no field Some(\"ended\") of a stop")]
fn a_copy_whose_resume_holds_a_field_no_node_keeps_fails_the_case_that_put_it() {
    put_to_away(&json!({"id": NAME, "resumed": {"at": 1, "by": "x", "ended": true}}));
}
