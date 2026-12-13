//! A machine noted as lacking a stop for certain: its first give
//! never reached its node, or it waited untried since another stop
//! failed there, and the daemon saw the stop begin. It is owed the
//! stop while that stands and nothing after it, where a machine that
//! may hold the stop is owed its resume and its end: one whose note
//! was lost, one a daemon started since can't vouch for, one whose
//! next give is being put, and one a run was to stop. And what a
//! refused resume tells: the way out by hand. And which machines a
//! resume Joel types names as still owed it, which the daemon gives.

use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, unreached};
use pineapple::pause::typed::after;
use pineapple::pause::{Plan, Reached};
use serde_json::{Value, json};

use super::super::carry::{gave, gave_in, heard, keep};
use super::super::realms::{ANSWER_LOST, LINK_DOWN};
use super::super::{FORKS, Machine, asked_with, json, machine, scratch};
use super::all::UNSTARTED;
use super::ended::to_room;
use super::refused::resumed;
use super::sent::{noted_at_first_put, peeking};
use super::{BY_HAND, HOLDS, LATER, NAME, kept_on, look, naming, runs_on};

/// What the note under `state` of the stop kept under `name` says the
/// room holds; none where no note is kept or it names no room.
pub(super) fn noted(state: &Path, name: &str) -> Option<Value> {
    let path = state.join(format!("carried/{name}.json"));
    if !path.exists() {
        return None;
    }
    of_room(&json(&path))
}

/// What `note` says the room holds; none where it names no room.
fn of_room(note: &Value) -> Option<Value> {
    of(note, "room")
}

/// What `note` says `machine` holds; none where it doesn't name it.
pub(super) fn of(note: &Value, machine: &str) -> Option<Value> {
    let mut machines = note["machines"].as_array().into_iter().flatten();
    let named = machines.find(|one| one["machine"] == machine);
    named.map(|named| named["holds"].clone())
}

/// The journal's line of `machine` let go unasked at `what` of the
/// stop kept under `name`.
pub(super) fn let_go(machine: &str, what: &str, name: &str) -> String {
    format!(
        "let {machine} go without {what} {name}: nothing of the stop was ever put \
         there, by what this daemon saw since the stop began"
    )
}

/// The look at which the carrier next gives the room the resume of
/// the stop: the room waits to be tried again.
fn resume_due(carrier: &Carrier) -> u64 {
    let due = carrier.again_at(("room", None), Gift::Resume, NAME);
    due.expect("the room waits to be tried again")
}

/// How many times the room's node was asked to keep anything.
pub(super) fn asks(here: &Machine) -> usize {
    asked_with(here, "mycelium stops keep -- room ").len()
}

/// A stop heard under `state`, since the daemon's first look, that
/// no link carried to the room at its first give: the record, the
/// machine with its link down still, and the carrier.
pub(super) fn never_reached(state: &Path) -> (Value, Machine, Carrier) {
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &naming(&["room"]), state, 0, &mut here);
    let record = heard("slack:C1:1.000000");
    keep(state, NAME, &record);
    here.unreached = Some(LINK_DOWN);
    let gives = look(&mut carrier, &naming(&["room"]), state, 0, &mut here);
    assert_eq!(
        to_room(gives).len(),
        1,
        "the stop is tried at the room and fails"
    );
    (record, here, carrier)
}

#[test]
fn a_room_no_link_reached_for_a_stop_is_owed_no_resume_of_it() {
    let state = scratch("node-lacking-resume");
    let (record, mut here, mut carrier) = never_reached(&state);
    assert_eq!(
        (noted(&state, NAME), unreached(&state, NAME)),
        (Some(json!("lacking")), vec!["room".to_owned()]),
        "a stop no link carried can't have landed where nothing was put before, so \
         the room is noted as lacking it, and Joel's row names it"
    );
    keep(&state, NAME, &resumed(&record));
    here.unreached = None;
    let asked = asks(&here);

    let gives = look(&mut carrier, &naming(&["room"]), &state, 1_000, &mut here);

    assert_eq!(
        (
            to_room(gives),
            asks(&here) - asked,
            kept_on(&here, "room"),
            noted(&state, NAME),
            carrier.take_aside()
        ),
        (
            Vec::new(),
            0,
            None,
            None,
            vec![let_go("room", "the resume of", NAME)]
        ),
        "resumed here, the stop owes the room nothing: its node is asked no keep, \
         which would write there the record of a stop it never held, and the note \
         names it no longer, within the minute its failed give left it waiting; \
         the journal is told the room was let go, the one word that it was"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_no_link_reached_for_a_stop_is_owed_no_end_of_it() {
    let state = scratch("node-lacking-end");
    let (_, mut here, mut carrier) = never_reached(&state);
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("forgotten here");
    here.unreached = None;
    let asked = asks(&here);

    look(
        &mut carrier,
        &naming(&["room"]),
        &state,
        AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (
            asks(&here) - asked,
            kept_on(&here, "room"),
            state.join(format!("carried/{NAME}.json")).exists()
        ),
        (0, None, false),
        "kept here no longer, the stop owes the room no end: its node is asked \
         nothing, and with the Mac's copy taken away the note is forgotten"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_lacking_a_stop_is_given_it_once_a_link_reaches_it() {
    let state = scratch("node-lacking-given");
    let (record, mut here, mut carrier) = never_reached(&state);
    here.unreached = None;

    let gives = look(
        &mut carrier,
        &naming(&["room"]),
        &state,
        AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (to_room(gives), noted(&state, NAME), unreached(&state, NAME)),
        (
            vec![gave(NAME, "room", Gift::Stop)],
            Some(record),
            Vec::new()
        ),
        "a minute on, its link up, the room takes the stop it lacked, is noted as \
         holding it and is named by Joel's row no longer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_lacking_a_stop_is_given_it_by_a_look_that_lists_it_no_longer() {
    let state = scratch("node-lacking-unlisted");
    let (record, mut here, mut carrier) = never_reached(&state);
    here.unreached = None;

    let gives = look(&mut carrier, &naming(&[]), &state, AGAIN_MS, &mut here);

    assert_eq!(
        (to_room(gives), noted(&state, NAME)),
        (vec![gave(NAME, "room", Gift::Stop)], Some(record)),
        "while the stop stands the note keeps the room as owed it, so a look that \
         lists the room no longer, as one whose listing failed, still gives it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_that_took_a_stop_and_no_link_reaches_for_its_next_copy_is_still_owed_its_resume() {
    let state = scratch("node-lacking-held-before");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    // The stop comes to reach more, so it is put again, and no link
    // carries that copy.
    let mut wider = record.clone();
    wider["reaches"] = json!(["pr:owner/name#12", "pr:owner/name#13"]);
    keep(&state, NAME, &wider);
    here.unreached = Some(LINK_DOWN);

    look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        noted(&state, NAME),
        Some(json!({})),
        "the room holds the copy it took before, so a later one no link carried \
         leaves it noted as holding some copy, never as lacking the stop"
    );
    keep(&state, NAME, &resumed(&wider));
    here.unreached = None;

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            to_room(gives),
            kept_on(&here, "room").map(|kept| kept["resumed"].is_null())
        ),
        (vec![gave(NAME, "room", Gift::Resume)], Some(false)),
        "so the resume is given it, and its node keeps the stop as resumed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_whose_give_may_have_landed_is_not_noted_as_lacking_by_a_later_one_no_link_carried() {
    let state = scratch("node-lacking-landed-since");
    let (record, mut here, mut carrier) = never_reached(&state);
    let named = naming(&["room"]);
    // Its link up, the room keeps the copy and its answer is lost.
    here.unreached = Some(ANSWER_LOST);
    look(&mut carrier, &named, &state, AGAIN_MS, &mut here);
    let held = noted(&state, NAME);
    here.unreached = Some(LINK_DOWN);
    let due = carrier
        .again_at(("room", None), Gift::Stop, NAME)
        .expect("it waits to be tried again");

    look(&mut carrier, &named, &state, due, &mut here);

    assert_eq!(
        (held, noted(&state, NAME)),
        (Some(Value::Null), Some(Value::Null)),
        "a give whose answer was lost may have landed, so the room is noted as \
         holding the stop or not, and a give no link carried after it leaves that \
         as it was: only where nothing was put before is a machine known to lack it"
    );
    keep(&state, NAME, &resumed(&record));
    here.unreached = None;
    let due = carrier
        .again_at(("room", None), Gift::Resume, NAME)
        .expect("it waits to be tried again");

    let gives = look(&mut carrier, &named, &state, due, &mut here);

    assert_eq!(
        (
            to_room(gives),
            kept_on(&here, "room").map(|kept| kept["resumed"].is_null())
        ),
        (vec![gave(NAME, "room", Gift::Resume)], Some(false)),
        "so its resume is given, and ends the copy its node kept untold"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_waiting_untried_after_another_stop_lacks_the_one_it_was_never_asked() {
    let state = scratch("node-lacking-waiting");
    let (_, mut here, mut carrier) = never_reached(&state);
    let named = naming(&["room"]);
    let later = heard("slack:C2:2.000000");
    keep(&state, LATER, &later);
    here.unreached = None;
    let asked = asks(&here);

    look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            asks(&here) - asked,
            noted(&state, LATER),
            unreached(&state, LATER)
        ),
        (0, Some(json!("lacking")), vec!["room".to_owned()]),
        "within the minute the first stop's failure holds the room, a stop heard \
         since isn't asked of it: the room is noted as lacking that one for \
         certain, and Joel's row names it"
    );
    keep(&state, LATER, &resumed(&later));

    look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (asks(&here) - asked, noted(&state, LATER)),
        (0, None),
        "resumed here before the room was ever asked it, the later stop owes the \
         room nothing, and its note names the room no longer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_waiting_untried_may_hold_a_stop_kept_before_the_daemons_first_look() {
    let state = scratch("node-lacking-waiting-unseen");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let mut here = machine();
    here.unreached = Some(LINK_DOWN);
    let mut carrier = Carrier::default();

    look(&mut carrier, &naming(&["room"]), &state, 0, &mut here);

    assert_eq!(
        (asks(&here), noted(&state, NAME), noted(&state, LATER)),
        (1, Some(Value::Null), Some(Value::Null)),
        "a daemon that saw neither stop begin asks the room one, which no link \
         carries, and notes it as one that may hold the other too, though it waits \
         untried: a note of it may have been lost with a copy landed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_that_waits_is_noted_as_lacking_a_stop_before_any_other_is_put_it() {
    let state = scratch("node-lacking-noted-first");
    // A stop the room is out of reach for, which holds it a minute,
    // and that a full machine refuses, which holds only that stop back
    // from it.
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let named = naming(&["room", "full"]);
    let mut here = peeking(&state);
    here.machine.unreached = Some(LINK_DOWN);
    let mut carrier = Carrier::default();
    carrier.carry(&named, &state, "here", 0, &mut here);
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let asked = here.machine.asked.len();

    carrier.carry(&named, &state, "here", 1_000, &mut here);

    let first = noted_at_first_put(&here, asked);
    assert_eq!(
        of_room(&first),
        Some(json!("lacking")),
        "as the stop heard since is first put to another machine, its note already \
         names the room, which waits untried, as lacking it: a daemon cut off there \
         leaves Joel's row naming the room: {first}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// Holds that the room, noted under `state` as one that may hold the
/// stop `record`, is given its resume once that is kept here and a
/// link reaches it.
pub(super) fn owed_the_resume(
    state: &Path,
    record: &Value,
    mut here: Machine,
    mut carrier: Carrier,
) {
    assert_eq!(
        (noted(state, NAME), unreached(state, NAME)),
        (Some(Value::Null), vec!["room".to_owned()]),
        "the room is noted as one that may hold the stop or not, never as lacking \
         it, and Joel's row names it"
    );
    keep(state, NAME, &resumed(record));
    here.unreached = None;
    let due = resume_due(&carrier);

    let gives = look(&mut carrier, &naming(&["room"]), state, due, &mut here);

    assert_eq!(
        (
            to_room(gives),
            kept_on(&here, "room").map(|kept| kept["resumed"].is_null())
        ),
        (vec![gave(NAME, "room", Gift::Resume)], Some(false)),
        "so the resume is given it once a link reaches it, and its node keeps the \
         stop as resumed"
    );
}

#[test]
fn a_stop_kept_before_the_daemons_first_look_leaves_a_room_no_link_reached_owed_its_resume() {
    let state = scratch("node-lacking-unseen");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let mut here = machine();
    here.unreached = Some(LINK_DOWN);
    let mut carrier = Carrier::default();

    // A daemon that didn't see the stop begin can't tell a room never
    // given it from one whose note was lost with a copy landed.
    look(&mut carrier, &naming(&["room"]), &state, 0, &mut here);

    owed_the_resume(&state, &record, here, carrier);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_given_a_stop_whose_note_is_then_lost_is_still_owed_its_resume() {
    let state = scratch("node-lacking-note-lost");
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);
    assert_eq!(
        to_room(gives),
        vec![gave(NAME, "room", Gift::Stop)],
        "the room takes the stop"
    );
    fs::remove_file(state.join(format!("carried/{NAME}.json"))).expect("the note lost");
    here.unreached = Some(LINK_DOWN);

    // The daemon saw the stop begin, and put it to the room since.
    look(&mut carrier, &named, &state, 2_000, &mut here);

    owed_the_resume(&state, &record, here, carrier);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_lacking_a_stop_that_no_link_reaches_again_lacks_it_still() {
    let state = scratch("node-lacking-again");
    let (_, mut here, mut carrier) = never_reached(&state);

    let gives = look(
        &mut carrier,
        &naming(&["room"]),
        &state,
        AGAIN_MS,
        &mut here,
    );

    assert_eq!(
        (to_room(gives).len(), noted(&state, NAME)),
        (1, Some(json!("lacking"))),
        "a minute on the stop is tried at the room again, and no link carrying it \
         leaves the room noted as lacking it, as it was before the try"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_couldnt_start_here_leaves_a_room_lacking_it_and_one_a_node_refused_doesnt() {
    let state = scratch("node-lacking-unstarted");
    let named = naming(&["room", "full"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    here.refusing = Some("keep -- room ");
    here.refusal = Some(UNSTARTED);

    look(&mut carrier, &named, &state, 1_000, &mut here);

    let note = json(&state.join(format!("carried/{NAME}.json")));
    assert_eq!(
        (of(&note, "room"), of(&note, "full")),
        (Some(json!("lacking")), Some(Value::Null)),
        "an ask that couldn't start here sent nothing, so the room lacks the stop \
         for certain; a node that refused the stop answered, and may hold \
         something of it, so its machine is noted as one that may: {note}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_waiting_untried_alone_is_let_go_of_a_stop_resumed_before_it_was_asked() {
    let state = scratch("node-lacking-alone-let-go");
    let named = naming(&[]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    here.unreached = Some("machine=mac");
    look(&mut carrier, &named, &state, 0, &mut here);
    let later = heard("slack:C2:2.000000");
    keep(&state, LATER, &later);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    let note = state.join(format!("carried/{LATER}.json"));
    let lacking = (of(&json(&note), "mac"), unreached(&state, LATER));
    keep(&state, LATER, &resumed(&later));
    let ran = runs_on(&here, "mac");

    look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (
            lacking,
            runs_on(&here, "mac") - ran,
            note.exists(),
            unreached(&state, LATER)
        ),
        (
            (Some(json!("lacking")), vec!["mac".to_owned()]),
            0,
            false,
            Vec::new()
        ),
        "the Mac, waiting untried since the first stop's run failed there, is noted \
         as lacking the stop heard since; resumed before it was asked, that stop \
         owes it nothing, and with no other machine to give anything the look \
         still forgets the note, so Joel's row names the Mac no longer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_lacking_a_stop_is_noted_as_one_that_may_hold_it_while_its_next_give_is_put() {
    let state = scratch("node-lacking-asked-again");
    let named = naming(&["room"]);
    let mut here = peeking(&state);
    let mut carrier = Carrier::default();
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    carrier.carry(&named, &state, "here", 0, &mut here);
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    here.machine.unreached = Some(LINK_DOWN);
    carrier.carry(&named, &state, "here", 0, &mut here);
    let lacking = noted(&state, NAME);
    here.machine.unreached = None;
    let asked = here.machine.asked.len();

    carrier.carry(&named, &state, "here", AGAIN_MS, &mut here);

    let first = noted_at_first_put(&here, asked);
    assert_eq!(
        (lacking, of_room(&first), noted(&state, NAME)),
        (Some(json!("lacking")), Some(Value::Null), Some(record)),
        "as its next give is put, the room noted as lacking the stop is noted as \
         one that may hold it or not: Joel's row names it through the give, and a \
         resume typed then names it as owed the resume: {first}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_that_says_a_room_lacks_a_stop_is_the_word_of_its_daemon_alone() {
    let state = scratch("node-lacking-restarted");
    let (record, mut here, _) = never_reached(&state);
    // The daemon started since didn't see the stop begin, so the note
    // it finds may be one put back, or one that took no write as a
    // give landed; it finds no link to the room.
    let mut carrier = Carrier::default();

    look(
        &mut carrier,
        &naming(&["room"]),
        &state,
        AGAIN_MS,
        &mut here,
    );

    owed_the_resume(&state, &record, here, carrier);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_run_of_a_stop_never_ran_is_owed_its_resume_all_the_same() {
    let state = scratch("node-lacking-run");
    let named = naming(&[]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    here.unreached = Some("machine=mac");

    look(&mut carrier, &named, &state, 1_000, &mut here);

    let note = json(&state.join(format!("carried/{NAME}.json")));
    assert_eq!(
        of(&note, "mac"),
        Some(Value::Null),
        "a run that never ran may be one whose link dropped as it began, its word \
         that it did lost and the stop written, so its machine is noted as one \
         that may hold the stop, never as lacking it: {note}"
    );
    keep(&state, NAME, &resumed(&record));
    here.unreached = None;
    let due = carrier.again_at(("mac", None), Gift::Resume, NAME);
    let due = due.expect("the Mac waits to be tried again");
    let ran = runs_on(&here, "mac");

    let gives = look(&mut carrier, &named, &state, due, &mut here);

    assert_eq!(
        (gives, runs_on(&here, "mac") - ran),
        (vec![gave(NAME, "mac", Gift::Resume)], 1),
        "so its resume is given it by a run once it is in reach"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_a_rooms_node_refuses_tells_the_drop_that_ends_the_stop_there_by_hand() {
    let state = scratch("node-lacking-refused-resume");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    // The clock here read five minutes ahead as the stop was given,
    // and the note's stamp is lost, so the resume is sent before the
    // copy the room's node holds.
    look(&mut carrier, &named, &state, 5 * AGAIN_MS, &mut here);
    let note = state.join(format!("carried/{NAME}.json"));
    let mut older = json(&note);
    older["sent"] = json!(0);
    fs::write(&note, older.to_string()).expect("the note with no stamp");
    keep(&state, NAME, &resumed(&record));

    let gives = look(&mut Carrier::default(), &named, &state, 5_000, &mut here);

    let said = format!(
        "mycelium: refused: the record of that id there was sent at {}, later than this \
         one's 5000 (exit status: 65)",
        5 * AGAIN_MS
    );
    assert_eq!(
        to_room(gives),
        vec![Carried {
            failed: Some(said),
            by_hand: Some(format!("{HOLDS}stops drop -- room {NAME}{BY_HAND}")),
            ..gave(NAME, "room", Gift::Resume)
        }],
        "a resume the room's node refuses is told with the words a person ends the \
         stop there by, naming the machine and the stop and where they are typed, \
         kept apart from what the node said"
    );
    let _ = fs::remove_dir_all(&state);
}

/// Each machine a resume typed under `state` now would read as
/// still to be given it, each said here as a resume's line says
/// one (`Reached::said`): with its realm where it is noted in one.
pub(super) fn named_at_a_resume(state: &Path) -> Vec<String> {
    let carried = after(state).1.carried;
    carried.iter().map(Reached::said).collect()
}

#[test]
fn a_typed_resume_reads_back_the_realm_the_carrier_gave_a_machine_a_stop_in() {
    let state = scratch("node-lacking-typed-realm");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = Plan {
        realms: vec!["personal".to_owned()],
        ..naming(&[])
    };
    let mut here = machine();
    let mut carrier = Carrier::default();
    let gives = look(&mut carrier, &named, &state, 0, &mut here);
    keep(&state, NAME, &resumed(&record));

    assert_eq!(
        (gives, named_at_a_resume(&state)),
        (
            vec![gave_in(NAME, "builder", "personal", Gift::Stop)],
            vec!["builder (in personal)".to_owned()]
        ),
        "the carrier's own note names the machine with the realm it gave the stop \
         in, and a resume typed reads that realm back with the machine"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_typed_resume_names_each_machine_that_holds_or_may_hold_the_stop_until_given_the_resume() {
    let state = scratch("node-lacking-typed");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room", "slow"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    assert_eq!(
        named_at_a_resume(&state),
        Vec::<String>::new(),
        "while the stop stands no machine is owed a resume of it"
    );
    keep(&state, NAME, &resumed(&record));

    assert_eq!(
        named_at_a_resume(&state),
        ["mac", "room", "slow"],
        "the room and the machine a run stopped hold the stop, and the slow machine, \
         whose answer was lost, may: each is resumed only by the daemon, at a look of its own, \
         so a resume typed names all three"
    );
    look(&mut carrier, &named, &state, AGAIN_MS, &mut here);

    assert_eq!(
        named_at_a_resume(&state),
        ["slow"],
        "the room and the run's machine took the resume at that look, and the slow \
         machine's answer was lost again, so it alone may hold the stop still"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_typed_resume_names_no_room_noted_as_lacking_the_stop() {
    let state = scratch("node-lacking-typed-none");
    let (record, _here, _carrier) = never_reached(&state);
    keep(&state, NAME, &resumed(&record));

    assert_eq!(
        (noted(&state, NAME), named_at_a_resume(&state)),
        (Some(json!("lacking")), vec!["mac".to_owned()]),
        "a room no link carried the stop to holds nothing a resume would end, so a \
         resume typed names only the machine a run stopped as holding a copy"
    );
    let _ = fs::remove_dir_all(&state);
}
