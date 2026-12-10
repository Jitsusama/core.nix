//! Joel's own stop on everything on a machine its press didn't reach:
//! given by the carrier, by an act of the machine's own node alone, as
//! a heard stop is, and run nowhere.

use std::cell::Cell;
use std::fs;
use std::path::Path;

use pineapple::pause::carry::{AGAIN_MS, Carrier, Gift, unreached};
use pineapple::pause::{self, AT_ONCE};
use serde_json::json;

use super::super::ahead::Peeking;
use super::super::carry::{gave, heard, keep};
use super::super::realms::LINK_DOWN;
use super::super::{Machine, asked_with, json, machine, resumed, scratch};
use super::sent::{Ticking, noted_at_first_put};
use super::{NAME, look, naming, runs_on, sent_to};

/// The id Joel's stop on everything goes by in these cases.
const ALL: &str = "stop-all-1";

/// How many times `machine`'s node was asked to keep a copy of the
/// stop on everything.
fn keeps_at(here: &Machine, machine: &str) -> usize {
    asked_with(here, &format!("mycelium stops keep -- {machine} "))
        .iter()
        .filter(|asked| asked.contains(ALL))
        .count()
}

/// Whether the room's node holds the stop on everything as standing,
/// and when its copy says it was sent; nothing where it holds none.
fn at_room(here: &Machine) -> Option<(bool, u64)> {
    let held = here.kept.get(&("room".to_owned(), ALL.to_owned()))?;
    Some((held["resumed"].is_null(), held["sent"].as_u64()?))
}

/// What the stop's press noted as when its latest copy was sent.
fn pressed_at(state: &Path) -> Option<u64> {
    json(&state.join(format!("paused/{ALL}.json")))["sent"].as_u64()
}

#[test]
fn a_room_that_lists_a_session_after_a_stop_on_everything_is_given_it_by_its_node() {
    let state = scratch("node-every-after");
    let mut here = machine();
    let ahead = 5 * AGAIN_MS;
    pause::stop(&naming(&[]), &state, ALL, "here", ahead, &mut here).expect("stops");
    assert_eq!(
        (at_room(&here), pressed_at(&state)),
        (None, Some(ahead)),
        "the press knew of no room, and noted when its copies were sent"
    );
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();

    // The clock here has stepped back since the press.
    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![gave(ALL, "room", Gift::Stop)], Some((true, ahead + 1))),
        "the room is given the stop, which its node keeps as standing, sent after \
         the press's own copies whatever the clock reads"
    );
    assert_eq!(
        (
            keeps_at(&here, "mac"),
            runs_on(&here, "mac"),
            runs_on(&here, "room")
        ),
        (1, 1, 0),
        "the Mac, which the press asked, is asked nothing more, and nothing is run \
         on the room: {:?}",
        here.asked
    );
    let noted = json(&state.join(format!("carried/{ALL}.json")));
    assert_eq!(
        (
            &noted["machines"][0]["machine"],
            noted["machines"][0]["holds"]["id"].as_str()
        ),
        (&json!("room"), Some(ALL)),
        "the room is noted as holding it, so its resume is owed: {noted}"
    );

    let again = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (again, keeps_at(&here, "room")),
        (vec![], 1),
        "and it is given once"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_given_a_stop_on_everything_by_the_carrier_is_given_its_resume_and_its_end() {
    let state = scratch("node-every-resume");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    resumed(&state, 2_000);

    let gives = look(&mut carrier, &named, &state, 500, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![gave(ALL, "room", Gift::Resume)], Some((false, 1_001))),
        "the room's node keeps the stop as resumed, sent after the copy it held \
         though the clock here stepped back"
    );
    fs::remove_file(state.join(format!("stops/{ALL}.json"))).expect("kept here no longer");

    let ended = look(&mut carrier, &named, &state, 600, &mut here);

    assert_eq!(
        (
            ended,
            at_room(&here),
            state.join(format!("carried/{ALL}.json")).exists(),
            asked_with(&here, "mycelium stops drop").len(),
            runs_on(&here, "room"),
        ),
        (
            vec![gave(ALL, "room", Gift::Removal)],
            Some((false, 1_002)),
            false,
            0,
            0
        ),
        "once its record is gone the stop is ended there by a keep, sent later \
         still, and the room is forgotten; nothing is dropped or run"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_a_stop_on_everythings_act_isnt_for_is_asked_once_and_never_run() {
    let state = scratch("node-every-unkept");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["bare", "odd"]);
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives,
            keeps_at(&here, "bare"),
            keeps_at(&here, "odd"),
            runs_on(&here, "bare"),
            runs_on(&here, "odd"),
            state.join(format!("carried/{ALL}.json")).exists(),
            unreached(&state, ALL),
        ),
        (vec![], 1, 1, 0, 0, false, Vec::<String>::new()),
        "a machine whose node keeps no stops, and one that takes no word of this \
         machine's, are each asked once and run nothing: the press's run is the \
         press's own, so neither is noted, told of or named as lacking the stop"
    );

    let again = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (again, keeps_at(&here, "bare"), keeps_at(&here, "odd")),
        (vec![], 1, 1),
        "and neither is asked again while this daemon runs"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_the_press_asked_is_left_to_the_press_though_the_carrier_lists_it() {
    let state = scratch("node-every-pressed");
    let named = naming(&["room"]);
    let mut here = machine();
    pause::stop(&named, &state, ALL, "here", 1, &mut here).expect("stops");
    let listed = asked_with(&here, "mycelium sessions").len();
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives,
            keeps_at(&here, "room"),
            at_room(&here),
            state.join(format!("carried/{ALL}.json")).exists(),
        ),
        (vec![], 1, Some((true, 1)), false),
        "the room holds the press's copy and is asked no other, and nothing is noted"
    );
    assert!(
        asked_with(&here, "mycelium sessions").len() > listed,
        "though the carrier asked who runs sessions, with only a stop on everything \
         standing: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_no_link_reached_at_the_press_is_given_the_stop_once_one_does() {
    let state = scratch("node-every-unreached");
    let named = naming(&["room"]);
    let mut here = machine();
    here.unreached = Some(LINK_DOWN);
    pause::stop(&named, &state, ALL, "here", 1, &mut here).expect("stops");
    let mut carrier = Carrier::default();

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (
            gives
                .iter()
                .map(|one| one.failed.is_some())
                .collect::<Vec<_>>(),
            unreached(&state, ALL),
            keeps_at(&here, "room"),
        ),
        (vec![true], vec!["room".to_owned()], 2),
        "the carrier asks the room the press couldn't reach, and with no link still \
         it is told of and named as lacking the stop"
    );

    let soon = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (soon, keeps_at(&here, "room")),
        (vec![], 2),
        "it isn't asked again within the minute"
    );
    here.unreached = None;

    let gives = look(&mut carrier, &named, &state, 1_000 + AGAIN_MS, &mut here);

    assert_eq!(
        (gives, at_room(&here), unreached(&state, ALL)),
        (
            vec![gave(ALL, "room", Gift::Stop)],
            Some((true, 1_000 + AGAIN_MS)),
            vec![]
        ),
        "a minute on, with a link, the room's node keeps the stop and it lacks none"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_known_to_take_a_run_is_asked_nothing_of_a_stop_on_everything() {
    let state = scratch("node-every-taker");
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["bare"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    assert_eq!(
        runs_on(&here, "bare"),
        1,
        "a heard stop is run on the machine whose node keeps no stops, which is \
         then known to take a run"
    );
    pause::stop(&naming(&[]), &state, ALL, "here", 2_000, &mut here).expect("stops");

    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        (gives, keeps_at(&here, "bare"), runs_on(&here, "bare")),
        (vec![], 0, 1),
        "its node isn't asked for the stop on everything, and nothing more is run"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_noted_machine_whose_node_takes_no_act_at_a_stop_on_everythings_end_is_forgotten() {
    let state = scratch("node-every-end-unkept");
    let note = state.join(format!("carried/{ALL}.json"));
    fs::create_dir_all(state.join("carried")).expect("a folder for the note");
    let held = json!({"machines": [
        {"machine": "bare", "realm": null, "asked": false, "holds": {"id": ALL}},
    ], "sent": 5});
    fs::write(&note, held.to_string()).expect("a note of a stop kept here no longer");
    let (mut here, unnamed) = (machine(), naming(&[]));

    let told = look(&mut Carrier::default(), &unnamed, &state, 9_000, &mut here);

    assert_eq!(
        (
            told,
            keeps_at(&here, "bare"),
            runs_on(&here, "bare"),
            note.exists()
        ),
        (vec![], 1, 0, false),
        "its node is asked the end once and nothing is run there: it holds nothing \
         of the stop, so it is forgotten with nothing told"
    );
    let _ = fs::remove_dir_all(&state);
}

/// A plan naming a lot of machines whose nodes take no word of this
/// machine's, and after them the room.
fn a_lot_and_the_room() -> pineapple::pause::Plan {
    let listed: Vec<String> = (0..AT_ONCE).map(|one| format!("later{one}")).collect();
    let mut named: Vec<&str> = listed.iter().map(String::as_str).collect();
    named.push("room");
    naming(&named)
}

#[test]
fn a_stop_on_everythings_later_lot_is_sent_as_the_clock_reads_when_it_is_put() {
    let state = scratch("node-every-lots");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    here.clock = Some(1_000);
    here.tick = 10;

    look(
        &mut Carrier::default(),
        &a_lot_and_the_room(),
        &state,
        0,
        &mut here,
    );

    let first = sent_to(&here, "later0");
    let between = u64::try_from(AT_ONCE).expect("a lot's count fits");
    assert_eq!(
        (
            sent_to(&here, &format!("later{}", AT_ONCE - 1)),
            at_room(&here).map(|(_, sent)| sent),
            json(&state.join(format!("carried/{ALL}.json")))["sent"].as_u64(),
        ),
        (
            first,
            first.map(|first| first + 10 * between),
            first.map(|first| first + 10 * between)
        ),
        "the first lot's copies say the same, the room's, in the lot after, says as \
         the clock read once every ask of the first had answered, and the note says \
         when the last was"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everythings_later_lot_is_sent_no_sooner_than_its_first() {
    let state = scratch("node-every-lots-behind");
    let mut here = machine();
    let ahead = 5 * AGAIN_MS;
    pause::stop(&naming(&[]), &state, ALL, "here", ahead, &mut here).expect("stops");
    // The clock here stepped back since the press, and moves on.
    here.clock = Some(1_000);
    here.tick = 10;

    look(
        &mut Carrier::default(),
        &a_lot_and_the_room(),
        &state,
        0,
        &mut here,
    );

    assert_eq!(
        (sent_to(&here, "later0"), at_room(&here)),
        (Some(ahead + 1), Some((true, ahead + 1))),
        "the first lot is sent after the press's copies, and the lot after it no \
         sooner than that, though the clock reads behind both"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everythings_copy_is_sent_when_the_note_kept_before_its_put_says() {
    let state = scratch("node-every-ticking");
    let mut here = Ticking(
        Peeking {
            machine: machine(),
            record: state.join(format!("carried/{ALL}.json")),
            held: Vec::new(),
            blocked_at: None,
            cleared_at: None,
        },
        Cell::new(9_000),
    );
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here.0).expect("stops");
    let asked = here.0.machine.asked.len();

    Carrier::default().carry(&naming(&["room"]), &state, "here", 9_000, &mut here);

    let peeked = noted_at_first_put(&here.0, asked);
    let put = at_room(&here.0.machine).map(|(_, sent)| sent);
    assert_eq!(
        (put, put > Some(9_000)),
        (peeked["sent"].as_u64(), true),
        "the room's copy says it was sent as the clock read, and when the note says \
         as its node is asked, though the clock read later by then"
    );
    let _ = fs::remove_dir_all(&state);
}

/// Has the carrier give the room a stop on everything whose press
/// reached no node of it, at `given_at`, then the press's resume tried
/// at `typed_at`, and holds the room to the carrier's resume after
/// both; `lands` says whether the press's own is to be kept there.
fn by_both_roads(state: &Path, given_at: u64, typed_at: u64, lands: bool) {
    let named = naming(&["room"]);
    let mut here = machine();
    here.unreached = Some(LINK_DOWN);
    pause::stop(&named, state, ALL, "here", 1, &mut here).expect("stops");
    here.unreached = None;
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, state, given_at, &mut here);
    let copied = at_room(&here).map(|(_, sent)| sent).unwrap_or_default();
    resumed(state, typed_at);

    pause::settle(&named, state, "here", typed_at, &mut here).expect("settles");

    assert_eq!(
        at_room(&here).map(|(stands, _)| !stands),
        Some(lands),
        "the press's resume, tried at the room it never reached, lands only where \
         it is sent after the carrier's copy"
    );

    let gives = look(&mut carrier, &named, state, 3, &mut here);

    let after = copied.max(pressed_at(state).unwrap_or_default()) + 1;
    assert_eq!(
        (gives, at_room(&here)),
        (vec![gave(ALL, "room", Gift::Resume)], Some((false, after))),
        "the carrier's resume is sent after its own copy and after the press's \
         latest, whatever the clock reads, so the room holds the stop as resumed"
    );
    let _ = fs::remove_dir_all(state);
}

#[test]
fn a_carriers_resume_follows_its_own_copy_where_the_presss_was_sent_before_it() {
    by_both_roads(&scratch("node-every-roads-carrier"), 600_000, 6, false);
}

#[test]
fn a_carriers_resume_follows_the_presss_where_that_was_sent_after_its_copy() {
    by_both_roads(&scratch("node-every-roads-press"), 2, 900_000, true);
}
