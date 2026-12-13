//! When each copy says it was sent: later than the last put for its
//! stop by a give before its own, whatever the clock reads, and noted
//! before the give's first is put.

use std::cell::Cell;
use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carried, Carrier, Gift, unreached};
use pineapple::pause::{self, AT_ONCE, Runs};
use serde_json::{Value, json};

use super::super::ahead::Peeking;
use super::super::carry::{gave, heard, keep};
use super::super::realms::LINK_DOWN;
use super::super::{Machine, json, machine, scratch};
use super::refused::resumed;
use super::{LATER, NAME, kept_on, look, naming, sent_to};

/// Whether the copy the room's node keeps stands, and when it says it
/// was sent.
pub(super) fn stands_as_sent(here: &Machine) -> Option<(bool, u64)> {
    let kept = kept_on(here, "room")?;
    Some((kept["resumed"].is_null(), kept["sent"].as_u64()?))
}

/// The fake machine, keeping the note of the stop under `state` as
/// each thing is asked of it.
pub(super) fn peeking(state: &Path) -> Peeking {
    Peeking {
        machine: machine(),
        record: state.join(format!("carried/{NAME}.json")),
        held: Vec::new(),
        blocked_at: None,
        cleared_at: None,
    }
}

/// The note as it stood when a node was first asked anything, among
/// what `here` was asked from its `from`th ask on.
pub(super) fn noted_at_first_put(here: &Peeking, from: usize) -> Value {
    let asks = here.machine.asked.iter().skip(from);
    let mut puts = asks.zip(here.held.iter().skip(from));
    puts.find(|(ask, _)| ask.starts_with("mycelium stops "))
        .map(|(_, note)| note.clone())
        .unwrap_or_default()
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
    let mut here = peeking(&state);

    Carrier::default().carry(&named, &state, "here", 9_000, &mut here);

    let peeked = noted_at_first_put(&here, 0);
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
                (&json!("room"), &json!("asking")),
                (&json!("mac"), &json!("asking"))
            ],
            &json!(9_000)
        ),
        "as the first node is asked, each machine is noted as asked, which may hold \
         the stop, with when its copy says it was sent: a restart then finds each \
         owed whatever follows, and sends nothing sooner"
    );
    assert_eq!(
        (unreached(&state, NAME), json(&note)["sent"].clone()),
        (Vec::new(), json!(9_000)),
        "and once each has answered, the note names none as lacking it"
    );
    // A daemon cut off as the give ran leaves the note as it stood then.
    fs::write(&note, peeked.to_string()).expect("the note as the give ran");
    assert_eq!(
        unreached(&state, NAME),
        Vec::<String>::new(),
        "a machine whose give hasn't answered is told as lacking nothing, since \
         nothing has failed there"
    );
    let again = look(
        &mut Carrier::default(),
        &named,
        &state,
        9_001,
        &mut here.machine,
    );
    assert_eq!(
        again,
        vec![
            gave(NAME, "room", Gift::Stop),
            gave(NAME, "mac", Gift::Stop)
        ],
        "and the daemon started after it gives each the stop again"
    );
}

/// Notes the room, in the note at `note`, as asked and unanswered,
/// as a daemon cut off while a give to it ran leaves it.
fn cut_off_at_room(note: &Path) {
    let mut noted = json(note);
    let machines = noted["machines"].as_array_mut();
    let mut machines = machines.into_iter().flatten();
    let room = machines.find(|one| one["machine"] == "room");
    room.expect("a note naming the room")["holds"] = json!("asking");
    fs::write(note, noted.to_string()).expect("the note as the give ran");
}

/// Each stop of `gives` that a machine couldn't take, beside the
/// machine.
fn failed(gives: &[Carried]) -> Vec<(&str, &str)> {
    let failed = gives.iter().filter(|one| one.failed.is_some());
    failed
        .map(|one| (one.name.as_str(), one.machine.as_str()))
        .collect()
}

/// A stop given to the room and the Mac under `state`, the room left
/// as a give cut off leaves it, and `follows` then done to the stop.
/// A daemon started since looks while no link reaches the room, a
/// stop heard since failing there first, so the room waits untried
/// for what follows: answers that daemon's carrier and the machine,
/// in reach again.
fn cut_off_then_waiting(state: &Path, follows: impl FnOnce(&Value)) -> (Carrier, Machine) {
    let record = heard("slack:C1:1.000000");
    keep(state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    look(&mut Carrier::default(), &named, state, 9_000, &mut here);
    cut_off_at_room(&state.join(format!("carried/{NAME}.json")));
    follows(&record);
    keep(state, LATER, &heard("slack:C2:2.000000"));
    here.unreached = Some(LINK_DOWN);
    let mut carrier = Carrier::default();
    let gives = look(&mut carrier, &named, state, 9_001, &mut here);
    assert_eq!(
        failed(&gives),
        [(LATER, "room")],
        "the stop heard since is the one thing tried at the room, and fails there"
    );
    here.unreached = None;
    (carrier, here)
}

#[test]
fn a_machine_whose_give_was_cut_off_and_waits_untried_is_given_the_stops_resume_after() {
    let state = scratch("node-sent-cut-resumed");
    let (mut carrier, mut here) =
        cut_off_then_waiting(&state, |record| keep(&state, NAME, &resumed(record)));
    let at = 9_001 + AGAIN_MS;

    let later = look(&mut carrier, &naming(&["room"]), &state, at, &mut here);

    assert_eq!(
        (later, stands_as_sent(&here)),
        (
            vec![
                gave(LATER, "room", Gift::Stop),
                gave(NAME, "room", Gift::Resume)
            ],
            Some((false, at))
        ),
        "a minute on, the room is given the resume of the stop whose give was cut \
         off, which it waited for untried, and its node keeps the copy as resumed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_give_was_cut_off_and_waits_untried_is_given_the_stops_end_after() {
    let state = scratch("node-sent-cut-ended");
    let ended = state.join(format!("stops/{NAME}.json"));
    let (mut carrier, mut here) = cut_off_then_waiting(&state, |_| {
        fs::remove_file(&ended).expect("the stop ends");
    });
    let at = 9_001 + AGAIN_MS;

    let later = look(&mut carrier, &naming(&["room"]), &state, at, &mut here);

    assert_eq!(
        (later, state.join(format!("carried/{NAME}.json")).exists()),
        (
            vec![
                gave(LATER, "room", Gift::Stop),
                gave(NAME, "room", Gift::Removal)
            ],
            false
        ),
        "a minute on, the room is given the end of the stop whose give was cut off, \
         which it waited for untried, and the note is forgotten"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_give_was_cut_off_is_told_as_lacking_the_stop_once_it_waits_untried() {
    let state = scratch("node-sent-cut-waits");
    keep(&state, LATER, &heard("slack:C2:2.000000"));
    let named = naming(&["room"]);
    let note = state.join(format!("carried/{LATER}.json"));
    let mut here = machine();
    look(&mut Carrier::default(), &named, &state, 9_000, &mut here);
    cut_off_at_room(&note);
    // A stop heard since is given first, and no link carries it.
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    here.unreached = Some(LINK_DOWN);
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &named, &state, 9_001, &mut here);

    assert_eq!(
        (
            failed(&gives),
            unreached(&state, LATER),
            unreached(&state, NAME)
        ),
        (
            vec![(NAME, "room")],
            vec!["room".to_owned()],
            vec!["room".to_owned()]
        ),
        "the room, which the daemon started after the give tries for the other stop \
         alone, is named as lacking both: nothing says it took the one whose give \
         was cut off"
    );

    here.unreached = None;
    let later = look(&mut carrier, &named, &state, 9_001 + AGAIN_MS, &mut here);

    assert_eq!(
        (later, unreached(&state, NAME), unreached(&state, LATER)),
        (
            vec![
                gave(NAME, "room", Gift::Stop),
                gave(LATER, "room", Gift::Stop)
            ],
            Vec::new(),
            Vec::new()
        ),
        "and a minute on, in reach again, it is given both and named by neither"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_whose_give_was_cut_off_is_given_the_stops_resume_and_its_end() {
    let state = scratch("node-sent-cut-follows");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let note = state.join(format!("carried/{NAME}.json"));
    let mut here = machine();
    look(&mut Carrier::default(), &named, &state, 9_000, &mut here);
    cut_off_at_room(&note);
    keep(&state, NAME, &resumed(&record));

    let resumes = look(&mut Carrier::default(), &named, &state, 9_001, &mut here);

    assert_eq!(
        (resumes, stands_as_sent(&here)),
        (
            vec![
                gave(NAME, "room", Gift::Resume),
                gave(NAME, "mac", Gift::Resume)
            ],
            Some((false, 9_001))
        ),
        "a resume goes to each machine the note names and to no other, so the room, \
         noted only as asked, is given it by the daemon started after the give"
    );

    cut_off_at_room(&note);
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("the stop ends");
    let ends = look(&mut Carrier::default(), &named, &state, 9_002, &mut here);

    assert_eq!(
        (ends, note.exists()),
        (
            vec![
                gave(NAME, "room", Gift::Removal),
                gave(NAME, "mac", Gift::Removal)
            ],
            false
        ),
        "and the stop's end goes to it as to one that holds the stop, the note \
         forgotten once each has taken it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_copy_that_follows_another_is_noted_as_sent_before_it_is_put() {
    let state = scratch("node-sent-second");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = peeking(&state);
    let ahead = 5 * AGAIN_MS;
    Carrier::default().carry(&named, &state, "here", ahead, &mut here);
    keep(&state, NAME, &resumed(&record));
    let asked = here.machine.asked.len();

    // The clock here stepped back, and the note names each machine
    // already.
    Carrier::default().carry(&named, &state, "here", 5_000, &mut here);

    assert_eq!(
        (
            &noted_at_first_put(&here, asked)["sent"],
            stands_as_sent(&here.machine)
        ),
        (&json!(ahead + 1), Some((false, ahead + 1))),
        "as the first node is asked the resume, the note says when it is sent, after \
         the stop's, though no machine is new to it: a restart as the resume is given \
         sends nothing sooner"
    );
}

#[test]
fn a_copy_is_sent_after_the_last_though_the_note_cant_be_written() {
    let state = scratch("node-sent-unwritten");
    let record = heard("slack:C1:1.000000");
    keep(&state, NAME, &record);
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let ahead = 5 * AGAIN_MS;
    look(&mut carrier, &named, &state, ahead, &mut here);
    // The clock here stepped back, and the note takes no write from
    // here on.
    let note = state.join(format!("carried/{NAME}.json"));
    fs::create_dir_all(note.with_extension("new")).expect("a folder in the note's way");
    let mut widened = record.clone();
    widened["reaches"] = json!(["everything"]);
    keep(&state, NAME, &widened);
    look(&mut carrier, &named, &state, 5_000, &mut here);
    keep(&state, NAME, &resumed(&widened));

    look(&mut carrier, &named, &state, 6_000, &mut here);

    assert_eq!(
        (stands_as_sent(&here), &json(&note)["sent"]),
        (Some((false, ahead + 2)), &json!(ahead)),
        "the note says when the first copy was sent and no more, and the stop widened \
         and then its resume were each sent one after the last all the same, the \
         carrier keeping in mind what it couldn't write"
    );
}

/// The fake machine under a clock that reads a millisecond later each
/// time it is read, as a real one does between a note and a put.
pub(super) struct Ticking<Fake>(pub(super) Fake, pub(super) Cell<u64>);

impl<Fake: Runs> Runs for Ticking<Fake> {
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
    let mut here = Ticking(peeking(&state), Cell::new(9_000));

    Carrier::default().carry(&named, &state, "here", 9_000, &mut here);

    let peeked = noted_at_first_put(&here.0, 0);
    let put = kept_on(&here.0.machine, "room").map(|kept| kept["sent"].clone());
    assert_eq!(
        (
            put.as_ref(),
            put.as_ref().and_then(Value::as_u64) > Some(9_000)
        ),
        (Some(&peeked["sent"]), true),
        "the room's copy says it was sent as the clock read, and when the note says \
         as its node is asked, though the clock read later by then: a restart as the \
         give runs reads no stamp sooner than a copy that may land"
    );
    assert_eq!(
        json(&note)["sent"],
        peeked["sent"],
        "and the note kept once each has answered says the same"
    );
}

#[test]
fn a_lot_that_follows_the_first_is_sent_no_sooner_than_it_though_the_clock_reads_behind() {
    let state = scratch("node-sent-lots");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let mut here = machine();
    let mut carrier = Carrier::default();
    let ahead = 5 * AGAIN_MS;
    look(&mut carrier, &naming(&["room"]), &state, ahead, &mut here);
    // The clock here stepped back, and one machine more than a lot
    // holds is listed since.
    let listed: Vec<String> = (0..=AT_ONCE).map(|one| format!("later{one}")).collect();
    let named = naming(&listed.iter().map(String::as_str).collect::<Vec<_>>());

    look(&mut carrier, &named, &state, 5_000, &mut here);

    let last = format!("later{AT_ONCE}");
    assert_eq!(
        (
            sent_to(&here, "later0"),
            sent_to(&here, &last),
            &json(&state.join(format!("carried/{NAME}.json")))["sent"]
        ),
        (Some(ahead + 1), Some(ahead + 1), &json!(ahead + 1)),
        "the lot after the first is put as sent no sooner than the first, which is \
         after the copy put before the clock stepped back, and the note says when \
         the last was"
    );
}

#[test]
fn a_note_kept_before_it_said_when_copies_were_sent_still_names_who_holds_the_stop() {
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
    let mut here = peeking(&state);
    let mut carrier = Carrier::default();
    let ahead = 5 * AGAIN_MS;
    carrier.carry(&named, &state, "here", ahead, &mut here);
    fs::remove_file(state.join(format!("stops/{NAME}.json"))).expect("forgotten here");
    // The clock here stepped back, and no link carries the end to the
    // room, so it is owed there and the stop's note is kept.
    here.machine.unreached = Some(LINK_DOWN);
    let asked = here.machine.asked.len();
    carrier.carry(&named, &state, "here", 5_000, &mut here);
    let peeked = noted_at_first_put(&here, asked);
    let mut here = here.machine;
    let noted = json(&state.join(format!("carried/{NAME}.json")));
    assert_eq!(
        (
            stands_as_sent(&here),
            &noted["machines"][0]["machine"],
            &peeked["sent"]
        ),
        (Some((true, ahead)), &json!("room"), &json!(ahead + 1)),
        "the room's node holds the copy it was given still, and is noted as owed its \
         end, whose stamp, after that copy's, was noted as the first node was asked it"
    );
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
        (
            again.as_slice(),
            carrier.again_in(("room", None), Gift::Stop, NAME)
        ),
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
fn every_copy_of_one_try_of_a_resume_says_it_was_sent_at_once_and_the_pause_notes_when() {
    let state = scratch("node-sent-one-try");
    let named = naming(&["slow", "room"]);
    // A clock that moves on as each machine is asked.
    let mut here = Machine {
        clock: Some(1_000),
        tick: 10,
        ..machine()
    };
    pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    super::super::resumed(&state, 5);
    let asked = here.asked.len();

    pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    let resumed_at = |machine: &str| {
        let put = format!("mycelium stops keep -- {machine} ");
        let mut asks = here.asked[asked..].iter().rev();
        let copy = asks.find_map(|ask| ask.strip_prefix(&put))?;
        serde_json::from_str::<Value>(copy).ok()?["sent"].as_u64()
    };
    let first = resumed_at("slow");
    assert_eq!(
        (
            first.is_some(),
            resumed_at("room"),
            json(&state.join("paused/stop-all-1.json"))["sent"].as_u64()
        ),
        (true, first, first),
        "the room, asked after a machine that didn't answer in time, is put the resume \
         as sent when that one's was, and the pause notes that: the stamp noted is no \
         sooner than any the try put, whatever the clock reads between two machines"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_is_resumed_on_a_room_though_the_clock_stepped_back_since() {
    let state = scratch("node-sent-all");
    let named = naming(&["room", "mac"]);
    let paused = state.join("paused/stop-all-1.json");
    let mut here = Peeking {
        record: paused.clone(),
        ..peeking(&state)
    };
    let held = |here: &Machine| {
        let kept = here
            .kept
            .get(&("room".to_owned(), "stop-all-1".to_owned()))?;
        Some((kept["resumed"].is_null(), kept["sent"].as_u64()?))
    };
    // The clock moves on at each thing asked, as a real one does
    // between the pause's note and a machine's put.
    here.machine.clock = Some(10 * AGAIN_MS);
    here.machine.tick = 10;

    pause::stop(&named, &state, "stop-all-1", "here", 1, &mut here).expect("stops");

    let noted = noted_at_first_put(&here, 0)["sent"].as_u64();
    assert_eq!(
        (
            held(&here.machine),
            noted.is_some_and(|noted| noted >= 10 * AGAIN_MS)
        ),
        (noted.map(|noted| (true, noted)), true),
        "the room's node keeps the stop as sent when the pause had noted as the \
         first node was asked, the clock having read that and moved on since"
    );
    let mut here = here.machine;
    let ahead = noted.unwrap_or_default();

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
