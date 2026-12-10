//! When each copy says it was sent: later than the last put for its
//! stop, whatever the clock reads, and noted before the copy is put.

use std::cell::Cell;
use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, unreached};
use pineapple::pause::{self, Runs};
use serde_json::{Value, json};

use super::super::carry::{gave, heard, keep};
use super::super::realms::LINK_DOWN;
use super::super::{Machine, json, machine, scratch};
use super::refused::resumed;
use super::{LATER, NAME, kept_on, look, naming};

/// Whether the copy the room's node keeps stands, and when it says it
/// was sent.
fn stands_as_sent(here: &Machine) -> Option<(bool, u64)> {
    let kept = kept_on(here, "room")?;
    Some((kept["resumed"].is_null(), kept["sent"].as_u64()?))
}

#[test]
fn a_clock_stepped_back_leaves_each_copy_sent_later_than_the_last_through_a_restart() {
    let state = scratch("node-sent-floor");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let ahead = 5 * AGAIN_MS;
    look(&mut Carrier::default(), &named, &state, ahead, &mut here);
    let mut widened = record.clone();
    widened["reaches"] = json!(["everything"]);
    let mut kept = Vec::new();

    // The clock here stepped back, and each look is a daemon's first,
    // so only the note says when the last copy was sent.
    for (at, record) in [
        (5_000, widened.clone()),
        (6_000, resumed(&widened)),
        (7_000, widened.clone()),
    ] {
        keep(&state, NAME, &record);
        look(&mut Carrier::default(), &named, &state, at, &mut here);
        kept.push(stands_as_sent(&here));
    }

    assert_eq!(
        kept,
        [
            Some((true, ahead + 1)),
            Some((false, ahead + 2)),
            Some((true, ahead + 3))
        ],
        "the stop widened, its resume and the stop pressed again over it are each kept \
         by the room's node, sent one after the last, though the clock reads minutes \
         before the copy it held"
    );
    assert_eq!(
        kept_on(&here, "room").map(|kept| kept["reaches"].clone()),
        Some(json!(["everything"])),
        "and the copy it holds is the stop as it now stands"
    );
}

#[test]
fn each_machine_a_stop_is_put_to_is_noted_as_owed_it_before_the_put() {
    let state = scratch("node-sent-owed");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["room"]);
    let note = state.join(format!("carried/{NAME}.json"));
    let mut here = Machine {
        peek: Some(note.clone()),
        ..machine()
    };

    look(&mut Carrier::default(), &named, &state, 9_000, &mut here);

    let peeked: Value =
        serde_json::from_str(here.peeked.as_deref().unwrap_or_default()).unwrap_or_default();
    let owed: Vec<(&Value, &Value)> = peeked["machines"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| (&one["machine"], &one["holds"]))
        .collect();
    assert_eq!(
        (owed, &peeked["sent"]),
        (
            vec![
                (&json!("room"), &Value::Null),
                (&json!("mac"), &Value::Null)
            ],
            &json!(9_000)
        ),
        "as the Mac's run is asked, the room's node having answered, each is noted as \
         one that may hold the stop, with when its copy says it was sent: a restart \
         then finds each owed whatever follows, and sends nothing sooner"
    );
    assert_eq!(
        (unreached(&state, NAME), json(&note)["sent"].clone()),
        (Vec::new(), json!(9_000)),
        "and once each has answered, the note names none as lacking it"
    );
}

/// The fake machine under a clock that reads a millisecond later each
/// time it is read, as a real one does between a note and a put.
struct Ticking(Machine, Cell<u64>);

impl Runs for Ticking {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        self.0.run(program, args)
    }

    fn run_all(&mut self, runs: &[(&Path, &[String])]) -> Vec<Result<String, String>> {
        self.0.run_all(runs)
    }

    fn now_ms(&self) -> Option<u64> {
        self.1.set(self.1.get() + 1);
        Some(self.1.get())
    }
}

#[test]
fn a_copy_says_it_was_sent_when_the_note_kept_before_its_put_says() {
    let state = scratch("node-sent-ticking");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["room"]);
    let note = state.join(format!("carried/{NAME}.json"));
    let fake = Machine {
        peek: Some(note.clone()),
        ..machine()
    };
    let mut here = Ticking(fake, Cell::new(9_000));

    Carrier::default().carry(&named, &state, "here", 9_000, &mut here);

    let peeked: Value =
        serde_json::from_str(here.0.peeked.as_deref().unwrap_or_default()).unwrap_or_default();
    let put = kept_on(&here.0, "room").map(|kept| kept["sent"].clone());
    assert_eq!(
        (
            put.as_ref(),
            put.as_ref().and_then(Value::as_u64) > Some(9_000)
        ),
        (Some(&peeked["sent"]), true),
        "the room's copy says it was sent as the clock read, and when the note kept \
         before it was put says, though the clock read later by the put: a restart \
         as the give runs reads no stamp sooner than a copy that may land"
    );
    assert_eq!(
        json(&note)["sent"],
        peeked["sent"],
        "and the note kept once each has answered says the same"
    );
}

#[test]
fn a_note_kept_before_copies_said_when_they_were_sent_still_names_who_holds_the_stop() {
    let state = scratch("node-sent-older-note");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &resumed(&record));
    let note = state.join(format!("carried/{NAME}.json"));
    fs::create_dir_all(state.join("carried")).expect("a folder for the note");
    let older = json!({"machines": [
        {"machine": "room", "realm": null, "asked": false, "holds": record},
    ]});
    fs::write(&note, older.to_string()).expect("a note as it was kept before");
    let mut here = machine();

    let gives = look(
        &mut Carrier::default(),
        &naming(&[]),
        &state,
        9_000,
        &mut here,
    );

    assert_eq!(
        (gives, stands_as_sent(&here), &json(&note)["sent"]),
        (
            vec![gave(NAME, "room", Gift::Resume)],
            Some((false, 9_000)),
            &json!(9_000)
        ),
        "the room the note names is given the resume, sent as the clock reads where \
         no copy before it is noted, and the note says so from then on"
    );
}

#[test]
fn a_stop_heard_again_while_a_machine_is_owed_its_end_is_sent_later_than_its_last_copy() {
    let state = scratch("node-sent-ended");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let ahead = 5 * AGAIN_MS;
    look(&mut carrier, &named, &state, ahead, &mut here);
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("forgotten here");
    // The clock here stepped back, and no link carries the end to the
    // room, so it is owed there and the stop's note is kept.
    here.unreached = Some(LINK_DOWN);
    let note = state.join(format!("carried/{NAME}.json"));
    here.peek = Some(note.clone());
    look(&mut carrier, &named, &state, 5_000, &mut here);
    let peeked: Value =
        serde_json::from_str(&here.peeked.take().unwrap_or_default()).unwrap_or_default();
    let noted = json(&note);
    assert_eq!(
        (
            stands_as_sent(&here),
            &noted["machines"][0]["machine"],
            &peeked["sent"]
        ),
        (Some((true, ahead)), &json!("room"), &json!(ahead + 1)),
        "the room's node holds the copy it was given still, and is noted as owed its \
         end, whose stamp, after that copy's, was noted before any machine was asked \
         it, as the Mac's run reads"
    );
    here.peek = None;
    let mut widened = record.clone();
    widened["reaches"] = json!(["everything"]);
    keep(&state, NAME, &widened);
    here.unreached = None;

    look(&mut carrier, &named, &state, 5_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (
            stands_as_sent(&here),
            kept_on(&here, "room").map(|kept| kept["reaches"].clone())
        ),
        (Some((true, ahead + 2)), Some(json!(["everything"]))),
        "heard again and wider, the stop is put to the room as sent after the end it \
         was owed, not as the clock reads, so its node keeps it as it now stands"
    );
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("forgotten again");

    look(&mut carrier, &named, &state, 6_000 + AGAIN_MS, &mut here);

    assert_eq!(
        stands_as_sent(&here),
        Some((false, ahead + 3)),
        "and its end is kept there as resumed, sent after the copy the node holds \
         whatever the clock reads"
    );
}

#[test]
fn a_keep_sent_before_the_copy_a_node_holds_is_refused_alone_and_asked_again_each_minute() {
    let state = scratch("node-clock");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let ahead = 5 * AGAIN_MS;
    look(&mut carrier, &named, &state, ahead, &mut here);
    let mut widened = record.clone();
    widened["reaches"] = json!(["everything"]);
    keep(&state, NAME, &widened);
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let refused = |sent: u64| {
        let failed = format!(
            "mycelium: refused: the record of that id there was sent at {ahead}, later \
             than this one's {sent} (exit status: 65)"
        );
        Carried {
            failed: Some(failed),
            ..gave(NAME, "room", Gift::Stop)
        }
    };

    // The clock here stepped back between the looks, and the note of
    // what was sent is gone, as a state folder put back would leave it:
    // only then does the clock alone say when a copy was sent.
    fs::remove_file(state.join(format!("carried/{NAME}.json"))).expect("the note is lost");
    let gives = look(&mut carrier, &named, &state, 5_000, &mut here);

    assert_eq!(
        gives[0],
        refused(5_000),
        "the node holds a copy sent later, so it refuses this one, and that is told"
    );
    assert_eq!(
        kept_on(&here, "room").map(|kept| kept["reaches"].clone()),
        Some(record["reaches"].clone()),
        "and the copy it holds is left as it was"
    );
    let later = ("room".to_owned(), LATER.to_owned());
    assert_eq!(
        here.kept.get(&later).map(|kept| kept["sent"].clone()),
        Some(json!(5_000)),
        "the refusal is that record's alone: a stop heard since, given after it in the \
         same look, is kept by the room all the same"
    );
    let again = look(&mut carrier, &named, &state, 5_000 + AGAIN_MS, &mut here);
    assert_eq!(
        (again.as_slice(), carrier.again_in("room", Gift::Stop, NAME)),
        (&[refused(5_000 + AGAIN_MS)][..], Some(AGAIN_MS)),
        "a minute on, the clock still short of what the node holds, it is asked again, \
         refused again and due in a minute more"
    );
    look(&mut carrier, &named, &state, ahead + AGAIN_MS, &mut here);
    assert_eq!(
        kept_on(&here, "room").map(|kept| (kept["reaches"].clone(), kept["sent"].clone())),
        Some((json!(["everything"]), json!(ahead + AGAIN_MS))),
        "asked once the clock is past what the node held, the stop is kept as it now \
         stands"
    );
}

#[test]
fn a_stop_on_everything_is_resumed_on_a_room_though_the_clock_stepped_back_since() {
    let state = scratch("node-sent-all");
    let named = naming(&["room", "mac"]);
    let mut here = machine();
    let paused = state.join("paused/stop-all-1.json");
    let held = |here: &Machine| {
        let kept = here
            .kept
            .get(&("room".to_owned(), "stop-all-1".to_owned()))?;
        Some((kept["resumed"].is_null(), kept["sent"].as_u64()?))
    };
    let ahead = 10 * AGAIN_MS;
    here.clock = Some(ahead);
    here.peek = Some(paused.clone());

    pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let noted = here
        .peeked
        .take()
        .and_then(|note| serde_json::from_str::<Value>(&note).ok());
    assert_eq!(
        (held(&here), noted.map(|note| note["sent"].clone())),
        (Some((true, ahead)), Some(json!(ahead))),
        "the room's node keeps the stop as sent when the clock read, which the pause \
         noted before any machine was asked, as the Mac's run reads"
    );

    // The clock stepped back before the resume, whose first try no
    // link carries to the room.
    super::super::resumed(&state, 5);
    here.clock = Some(9);
    here.unreached = Some(LINK_DOWN);
    pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    assert_eq!(
        (held(&here), &json(&paused)["sent"]),
        (Some((true, ahead)), &json!(ahead + 1)),
        "the resume no link carried was sent one past the stop, though the clock read \
         minutes before it, and the pause notes that too"
    );

    here.unreached = None;
    pause::settle(&named, &state, "here", 2 * AGAIN_MS, &mut here).expect("settles");

    assert_eq!(
        (held(&here), &json(&paused)["undone"]),
        (Some((false, ahead + 2)), &json!(2 * AGAIN_MS)),
        "tried again, the resume is sent later than its last try, the room's node \
         keeps the copy as resumed over the stop it held, and the stop is undone whole"
    );
    let _ = fs::remove_dir_all(&state);
}
