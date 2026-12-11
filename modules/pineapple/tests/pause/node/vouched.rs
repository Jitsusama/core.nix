//! What the daemon can answer for when it notes a machine as lacking
//! a stop: only a stop it saw begin, by a look that read which stops
//! were kept, with no note of it there already. And what it takes on
//! no other's word: a note that says so in writing, which a daemon
//! started since reads as a machine that may hold the stop. And the
//! end of a stop a lone machine lacked, and which machines noted by
//! hand a resume Joel types names.

use std::fs;

use pineapple::pause::carry::{AGAIN_MS, Carrier, Gift};
use pineapple::pause::typed::after;
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::realms::LINK_DOWN;
use super::super::{json, machine, scratch};
use super::ended::to_room;
use super::lacking::{asks, let_go, named_at_a_resume, never_reached, noted, of, owed_the_resume};
use super::refused::resumed;
use super::{LATER, NAME, kept_on, look, naming, runs_on};

#[test]
fn a_give_that_lands_while_its_note_takes_no_write_is_resumed_by_a_daemon_started_since() {
    let state = scratch("node-vouched-unwritten");
    let (record, mut here, mut carrier) = never_reached(&state);
    let named = naming(&["room"]);
    // The note takes no write, a folder standing where it is written,
    // as its link comes up and the room takes the stop.
    let blocked = state.join(format!("carried/{NAME}.new"));
    fs::create_dir(&blocked).expect("a folder in the note's way");
    here.unreached = None;
    look(&mut carrier, &named, &state, AGAIN_MS, &mut here);
    let held = (noted(&state, NAME), kept_on(&here, "room").is_some());
    fs::remove_dir(&blocked).expect("the note takes a write again");
    keep(&state, NAME, &resumed(&record));

    let gives = look(
        &mut Carrier::default(),
        &named,
        &state,
        AGAIN_MS + 1_000,
        &mut here,
    );

    assert_eq!(
        (
            held,
            to_room(gives),
            kept_on(&here, "room").map(|kept| kept["resumed"].is_null())
        ),
        (
            (Some(json!("lacking")), true),
            vec![gave(NAME, "room", Gift::Resume)],
            Some(false)
        ),
        "the room holds the stop while the note on disk still says it lacks it; a \
         daemon started since takes no note's word for that, so it gives the room \
         the resume, and its node keeps the stop as resumed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_note_put_back_that_says_a_waiting_room_lacks_a_stop_is_noted_anew_as_one_that_may_hold_it() {
    let state = scratch("node-vouched-put-back");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["room"]);
    let mut here = machine();
    here.unreached = Some(LINK_DOWN);
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    // The note is put back as one that says the room lacks the stop,
    // which this daemon, that didn't see the stop begin, can't say.
    let path = state.join(format!("carried/{NAME}.json"));
    let mut note = json(&path);
    let machines = note["machines"].as_array_mut();
    let mut machines = machines.into_iter().flatten();
    let room = machines.find(|one| one["machine"] == "room");
    room.expect("a note naming the room")["holds"] = json!("lacking");
    fs::write(&path, note.to_string()).expect("the note put back");
    let asked = asks(&here);

    look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (asks(&here) - asked, noted(&state, NAME)),
        (0, Some(Value::Null)),
        "within the minute the room waits it is asked nothing, and the note is \
         still written anew, naming it as one that may hold the stop: a resume \
         typed meanwhile then names it as owed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_first_look_that_cant_list_the_stops_sees_none_begin_at_the_next() {
    let state = scratch("node-vouched-unlisted");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    // A file stands where the stops' folder is, so the look can't say
    // which stops are kept.
    let (stops, aside) = (state.join("stops"), state.join("stops.aside"));
    fs::rename(&stops, &aside).expect("the stops' folder moved aside");
    fs::write(&stops, "").expect("a file in its place");
    let unseen = look(&mut carrier, &named, &state, 0, &mut here);
    fs::remove_file(&stops).expect("the file gone");
    fs::rename(&aside, &stops).expect("the stops' folder back");
    here.unreached = Some(LINK_DOWN);

    look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        unseen,
        vec![],
        "a look that can't list the stops gives none"
    );
    owed_the_resume(&state, &record, here, carrier);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_first_found_beside_a_note_of_it_is_not_one_the_daemon_saw_begin() {
    let state = scratch("node-vouched-noted-already");
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    // A note of the stop is there before its record is found: what it
    // names was put by another's hand, and it may name too few.
    fs::create_dir_all(state.join("carried")).expect("a folder for notes");
    let note = state.join(format!("carried/{NAME}.json"));
    fs::write(&note, json!({"machines": [], "sent": 1}).to_string()).expect("a note");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    here.unreached = Some(LINK_DOWN);

    look(&mut carrier, &named, &state, 1_000, &mut here);

    owed_the_resume(&state, &record, here, carrier);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_first_found_where_no_note_can_be_looked_for_is_not_one_the_daemon_saw_begin() {
    let state = scratch("node-vouched-notes-unsearched");
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 0, &mut here);
    // A file stands where the notes' folder is, so the machine can't
    // say no note of the stop is kept.
    let notes = state.join("carried");
    fs::write(&notes, "").expect("a file in the notes' place");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    here.unreached = Some(LINK_DOWN);
    look(&mut carrier, &named, &state, 1_000, &mut here);
    fs::remove_file(&notes).expect("the file gone");

    look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    owed_the_resume(&state, &record, here, carrier);
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_waiting_untried_alone_is_let_go_of_a_stop_ended_before_it_was_asked() {
    let state = scratch("node-vouched-alone-ended");
    let named = naming(&[]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    here.unreached = Some("machine=mac");
    look(&mut carrier, &named, &state, 0, &mut here);
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    look(&mut carrier, &named, &state, 1_000, &mut here);
    let note = state.join(format!("carried/{LATER}.json"));
    let lacking = of(&json(&note), "mac");
    fs::remove_file(state.join(format!("stops/{LATER}.json"))).expect("forgotten here");
    let ran = runs_on(&here, "mac");

    look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (
            lacking,
            runs_on(&here, "mac") - ran,
            note.exists(),
            carrier.take_aside()
        ),
        (
            Some(json!("lacking")),
            0,
            false,
            vec![let_go("mac", "the end of", LATER)]
        ),
        "the Mac, waiting untried, lacks the stop heard since; kept here no longer \
         before it was asked, that stop owes it no end, and with no other machine \
         to take anything away from the look still forgets the note, and tells \
         the journal the Mac was let go"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_typed_resume_names_a_machine_whose_give_hasnt_answered_and_one_holding_some_copy() {
    let state = scratch("node-vouched-typed");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &resumed(&record));
    let one = |machine: &str, holds: Value| json!({"machine": machine, "holds": holds});
    let note = json!({
        "machines": [
            one("asked", json!("asking")),
            one("copy", json!({})),
            one("never", json!("lacking")),
            one("took", resumed(&record)),
        ],
        "sent": 1,
    });
    fs::create_dir_all(state.join("carried")).expect("a folder for notes");
    fs::write(state.join(format!("carried/{NAME}.json")), note.to_string()).expect("a note");

    assert_eq!(
        named_at_a_resume(&state),
        ["asked", "copy"],
        "a machine whose give hasn't answered and one known to hold some copy may \
         each hold the stop standing, so a resume typed names both; not the one \
         noted as lacking it, nor the one that took the resume"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_typed_resume_names_what_went_unread_of_a_stop_a_machine_may_hold() {
    let record = heard("slack:C1:1.000000");
    let (stands, resumed) = (record.to_string(), resumed(&record).to_string());
    let one = |holds: Value| json!({"machines": [{"machine": "room", "holds": holds}], "sent": 1});
    let (holds, lacks) = (
        one(Value::Null).to_string(),
        one(json!("lacking")).to_string(),
    );
    let note = format!("carried/{NAME}.json");
    let kept = format!("stops/{NAME}.json");
    let rows = [
        (
            "torn-resumed",
            Some(resumed.as_str()),
            Some("{"),
            Some(&note),
        ),
        (
            "torn-standing",
            Some(stands.as_str()),
            Some("{"),
            Some(&note),
        ),
        ("torn-gone", None, Some("{"), Some(&note)),
        ("no-note", Some(resumed.as_str()), Some("{}"), Some(&note)),
        (
            "read-resumed",
            Some(resumed.as_str()),
            Some(holds.as_str()),
            None,
        ),
        ("read-gone", None, Some(holds.as_str()), None),
        ("record-torn", Some("{"), Some(holds.as_str()), Some(&kept)),
        (
            "record-no-fields",
            Some("[]"),
            Some(holds.as_str()),
            Some(&kept),
        ),
        ("record-torn-lacking", Some("{"), Some(lacks.as_str()), None),
        (
            "unlisted",
            Some(resumed.as_str()),
            None,
            Some(&"carried".to_owned()),
        ),
    ];
    for (case, record, noted, unread) in rows {
        let state = scratch(&format!("node-vouched-typed-{case}"));
        let (stops, folder) = (state.join("stops"), state.join("carried"));
        if let Some(record) = record {
            fs::create_dir_all(&stops).expect("a folder for stops");
            fs::write(stops.join(format!("{NAME}.json")), record).expect("a record");
        }
        match noted {
            Some(noted) => {
                fs::create_dir_all(&folder).expect("a folder for notes");
                fs::write(folder.join(format!("{NAME}.json")), noted).expect("a note");
            }
            // A file in the folder's place lists nothing.
            None => fs::write(&folder, "").expect("a file in the notes' place"),
        }

        assert_eq!(
            after(&state).1.carried_unread,
            unread.map(|path| state.join(path).display().to_string()),
            "{case}: a note that is torn, or is no note, names no machine though one \
             may hold the stop, whatever its record, as notes that can't be listed \
             name none, and a record that is torn, or holds no fields, leaves a machine \
             noted as holding \
             it neither resumed nor ended: a resume typed names each by its path; \
             not a note that reads beside a record resumed or gone, nor a torn \
             record no machine is noted as holding"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_typed_resume_names_the_first_by_name_of_the_notes_that_went_unread() {
    let state = scratch("node-vouched-typed-six-torn");
    let folder = state.join("carried");
    fs::create_dir_all(&folder).expect("a folder for notes");
    for name in ["d", "b", "f", "a-sooner", "e", "c"] {
        fs::write(folder.join(format!("{name}.json")), "{").expect("a torn note");
    }

    assert_eq!(
        after(&state).1.carried_unread,
        Some(folder.join("a-sooner.json").display().to_string()),
        "one path is named, the first by name of six, kept neither first nor \
         last, however the folder lists them"
    );
    let _ = fs::remove_dir_all(&state);
}
