//! The resume of Joel's stop on everything left to a machine no link
//! reaches: tried again after twice as long each time, an hour at
//! most, while nothing else is left, and each minute beside anything
//! that is.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause::{self, Plan};
use serde_json::Value;

use super::super::realms::LINK_DOWN;
use super::super::{FORKS, Machine, asked_with, json, machine, resumed, scratch};
use super::naming;

/// The stop of these cases.
const ID: &str = "stop-all-1";

/// A minute, in milliseconds.
const MINUTE: u64 = 60_000;

/// What the room's step says while no link reaches it.
const NOWHERE: &str = "couldn't reach it to resume there: mycelium: unreached: no link \
                       reaches room now (exit status: 69)";

/// A stop on everything each machine `named` names was asked, resumed
/// here since with the room's link down: where it is kept and the
/// machine.
fn owed_to_a_room(name: &str, named: &Plan) -> (PathBuf, Machine) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(named, &state, ID, "here", 1, &mut here).expect("stops");
    resumed(&state, 5);
    here.unreached = Some(LINK_DOWN);
    (state, here)
}

/// When the stop's undo under `state` is tried again, and how long
/// that try's wait is noted as, each in milliseconds.
fn again(state: &Path) -> (Option<u64>, Option<u64>) {
    let record = json(&state.join(format!("paused/{ID}.json")));
    (record["retry_at"].as_u64(), record["retry_wait"].as_u64())
}

/// A look at `at`, and how many times it asked the room's node to
/// keep anything.
fn looked(named: &Plan, state: &Path, at: u64, here: &mut Machine) -> usize {
    let _held = FORKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    here.asked.clear();
    pause::tend(named, state, "here", at, here).expect("tends");
    asked_with(here, "mycelium stops keep -- room ").len()
}

/// What `took` says the room couldn't do.
fn of_room(took: &[pause::Took]) -> Vec<String> {
    let room = took.iter().find(|one| one.machine == "room");
    room.map_or_else(Vec::new, |room| room.failed.clone())
}

#[test]
fn a_resume_left_to_a_room_out_of_reach_waits_twice_as_long_each_try_and_an_hour_at_most() {
    let named = naming(&["room"]);
    let (state, mut here) = owed_to_a_room("node-far-waits", &named);

    let took = pause::settle(&named, &state, "here", 6, &mut here).expect("settles");

    assert_eq!(
        (of_room(&took), again(&state)),
        (vec![NOWHERE.to_owned()], (Some(6 + MINUTE), Some(MINUTE))),
        "a room no link reaches is told as out of reach, and its resume is tried \
         again a minute on, that wait noted"
    );
    let mut tries = Vec::new();
    let mut at = 6 + MINUTE;
    for _ in 0..8 {
        let asked = looked(&named, &state, at, &mut here);
        let due = again(&state).0.expect("a try to come");
        tries.push((asked, (due - at) / MINUTE));
        at = due;
    }
    assert_eq!(
        tries,
        [
            (1, 2),
            (1, 4),
            (1, 8),
            (1, 16),
            (1, 32),
            (1, 60),
            (1, 60),
            (1, 60)
        ],
        "each try asks the room once and, nothing else being left, the next waits \
         twice as long, an hour at most: a room gone for good costs an ask an hour"
    );
    assert_eq!(
        looked(&named, &state, at - 1, &mut here),
        0,
        "and no look before a wait is out asks it anything"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_typed_before_a_wait_is_out_tries_at_once_and_a_room_back_in_reach_takes_it() {
    let named = naming(&["room"]);
    let (state, mut here) = owed_to_a_room("node-far-typed", &named);
    pause::settle(&named, &state, "here", 6, &mut here).expect("settles");
    looked(&named, &state, 6 + MINUTE, &mut here);
    let grown = again(&state);
    here.asked.clear();

    let typed = 6 + 2 * MINUTE;
    let took = pause::settle(&named, &state, "here", typed, &mut here).expect("settles");

    assert_eq!(
        (
            grown,
            of_room(&took),
            asked_with(&here, "mycelium stops keep -- room ").len(),
            again(&state)
        ),
        (
            (Some(6 + 3 * MINUTE), Some(2 * MINUTE)),
            vec![NOWHERE.to_owned()],
            1,
            (Some(typed + 2 * MINUTE), Some(2 * MINUTE))
        ),
        "a resume typed while two minutes wait asks the room at once, and leaves \
         the wait as long as it was, counted from the try"
    );
    here.unreached = None;

    let asked = looked(&named, &state, typed + 2 * MINUTE, &mut here);

    let record = json(&state.join(format!("paused/{ID}.json")));
    let room = ("room".to_owned(), ID.to_owned());
    assert_eq!(
        (
            asked,
            here.kept.get(&room).map(|kept| kept["resumed"].is_null()),
            record["undone"].is_null(),
            &record["retry_at"],
            &record["retry_wait"],
        ),
        (1, Some(false), false, &Value::Null, &Value::Null),
        "back in reach at the next try, the room's node keeps the stop as resumed, \
         and the undo is whole, with no try and no wait noted"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_typed_just_before_a_wait_is_out_grows_nothing_though_its_asks_end_after() {
    let named = naming(&["room"]);
    let (state, mut here) = owed_to_a_room("node-far-straddle", &named);
    pause::settle(&named, &state, "here", 6, &mut here).expect("settles");
    looked(&named, &state, 6 + MINUTE, &mut here);
    let due = again(&state).0.expect("a try to come");
    // The clock moves a second at each run, so the try's asks end past
    // the moment the wait runs out.
    let typed = due - 1;
    here.clock = Some(typed);
    here.tick = 1_000;

    pause::settle(&named, &state, "here", typed, &mut here).expect("settles");

    let (next, wait) = again(&state);
    let ended = here.clock.expect("the clock the asks moved");
    assert_eq!(
        (due, ended > due, next, wait),
        (
            6 + 3 * MINUTE,
            true,
            Some(ended + 2 * MINUTE),
            Some(2 * MINUTE)
        ),
        "a try begun a moment before two minutes' wait ran out leaves the wait at \
         two minutes, though its asks ended after: the next try is that long after \
         they ended"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_found_standing_again_strikes_the_wait_so_its_next_resume_is_undone_at_once() {
    let named = naming(&["room"]);
    let (state, mut here) = owed_to_a_room("node-far-stands", &named);
    pause::settle(&named, &state, "here", 6, &mut here).expect("settles");
    looked(&named, &state, 6 + MINUTE, &mut here);
    let grown = again(&state);
    // As a power loss that took the resume back leaves the stop.
    let file = state.join(format!("stops/{ID}.json"));
    let mut stop = json(&file);
    stop["resumed"] = Value::Null;
    fs::write(&file, stop.to_string()).expect("the stop stands again");

    let stood = looked(&named, &state, 6 + MINUTE + 1, &mut here);
    let struck = again(&state);
    resumed(&state, 6 + MINUTE + 2);
    let asked = looked(&named, &state, 6 + MINUTE + 3, &mut here);

    assert_eq!(
        (grown, stood, struck, asked, again(&state)),
        (
            (Some(6 + 3 * MINUTE), Some(2 * MINUTE)),
            0,
            (None, None),
            1,
            (Some(6 + 2 * MINUTE + 3), Some(MINUTE))
        ),
        "a stop standing again asks the room no resume and strikes the try and the \
         wait its undo noted, so once resumed again the first look asks the room, \
         two minutes ahead of the try that was noted, and its wait starts at the \
         minute"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_out_of_reach_is_tried_each_minute_beside_a_machine_that_may_hold_the_stop() {
    let named = naming(&["room", "slow"]);
    let (state, mut here) = owed_to_a_room("node-far-beside", &named);
    pause::settle(&named, &state, "here", 6, &mut here).expect("settles");
    let first = again(&state);

    let asked = looked(&named, &state, 6 + MINUTE, &mut here);

    assert_eq!(
        (first, asked, again(&state)),
        ((Some(6 + MINUTE), None), 1, (Some(6 + 2 * MINUTE), None)),
        "a machine that didn't answer may hold the stop, so its resume is tried \
         each minute, and the room's beside it: no wait is noted or grows"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_room_out_of_reach_is_tried_each_minute_while_a_step_here_is_left() {
    let named = naming(&["room"]);
    let (state, mut here) = owed_to_a_room("node-far-here", &named);
    here.refusing = Some("start -- cadence");
    pause::settle(&named, &state, "here", 6, &mut here).expect("settles");
    let refused = again(&state);
    looked(&named, &state, 6 + MINUTE, &mut here);
    let refused_again = again(&state);
    here.refusing = None;

    looked(&named, &state, 6 + 2 * MINUTE, &mut here);
    let alone = again(&state);
    looked(&named, &state, 6 + 3 * MINUTE, &mut here);

    assert_eq!(
        (refused, refused_again, alone, again(&state)),
        (
            (Some(6 + MINUTE), None),
            (Some(6 + 2 * MINUTE), None),
            (Some(6 + 3 * MINUTE), Some(MINUTE)),
            (Some(6 + 5 * MINUTE), Some(2 * MINUTE))
        ),
        "while agents' timers here can't be started the undo is tried each minute, \
         the room with it; once only the room is left, its wait starts at the \
         minute and grows from there"
    );
    here.refusing = Some("stops keep -- room");
    looked(&named, &state, 6 + 5 * MINUTE, &mut here);
    let beside = again(&state);
    here.refusing = None;

    looked(&named, &state, 6 + 6 * MINUTE, &mut here);

    assert_eq!(
        (beside, again(&state)),
        (
            (Some(6 + 6 * MINUTE), None),
            (Some(6 + 7 * MINUTE), Some(MINUTE))
        ),
        "a room whose resume fails some other way is tried a minute on, and its \
         wait starts at the minute over once no link reaches it again"
    );
    let _ = fs::remove_dir_all(&state);
}
