//! Joel's stop on everything while its press or its resume is under
//! way, which holds the pause folder's lock: a look leaves it alone
//! until the lock is let go, so its copy never lands on a room ahead
//! of the press's own, and gives any other stop meanwhile. And a press
//! cut off before it noted whom it reached, which leaves each machine
//! to the carrier.

use std::fs;
use std::path::Path;

use pineapple::pause;
use pineapple::pause::carry::{Carrier, Gift};
use serde_json::json;

use super::super::carry::{gave, heard, keep};
use super::super::locked::held;
use super::super::{machine, resumed, scratch};
use super::every::{ALL, at_room, keeps_at};
use super::{NAME, look, naming};

/// A stop on everything under `state` as its press leaves it between
/// its first note and its last, with its copies stamped at `sent`: the
/// record kept, and the pause's record naming the room as asked and
/// no machine as holding the stop.
fn pressed_so_far(state: &Path, sent: u64) {
    keep(state, ALL, &pause::record(ALL, "here", 1));
    fs::create_dir_all(state.join("paused")).expect("the pause folder");
    let noted = json!({
        "machines": [{"machine": "room", "realm": null, "asked": true}],
        "sent": sent,
    });
    fs::write(state.join(format!("paused/{ALL}.json")), noted.to_string())
        .expect("the pause's record");
}

#[test]
fn a_stop_on_everything_is_left_to_its_press_until_the_pause_folder_is_let_go() {
    let state = scratch("node-pressing-held");
    pressed_so_far(&state, 5_000);
    keep(&state, NAME, &heard("slack:C1:1.000000"));
    let named = naming(&["room"]);
    let mut here = machine();
    let mut carrier = Carrier::default();
    let pressing = held(&state);

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        (gives, keeps_at(&here, "room")),
        (
            vec![
                gave(NAME, "room", Gift::Stop),
                gave(NAME, "mac", Gift::Stop)
            ],
            0
        ),
        "while the pause folder is held each machine is given the heard stop, and \
         the room is asked nothing of the stop on everything, whose press may yet \
         ask it"
    );
    drop(pressing);

    let gives = look(&mut carrier, &named, &state, 2_000, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![gave(ALL, "room", Gift::Stop)], Some((true, 5_001))),
        "once it is let go, a press cut off before it noted whom it reached leaves \
         the room, which it names only as asked, to the carrier, whose copy is sent \
         after the press's own"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everything_whose_press_noted_whom_it_reached_is_given_through_any_holder() {
    let state = scratch("node-pressing-tended");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();
    let _tending = held(&state);

    let gives = look(&mut carrier, &named, &state, 1_000, &mut here);

    assert_eq!(
        gives,
        vec![gave(ALL, "room", Gift::Stop)],
        "a press that noted whom it reached has ended, so a room listed since is \
         given the stop though the pause folder is held, as the daemon's own look \
         holds it every few seconds"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_on_everythings_resume_is_left_to_the_undo_until_the_pause_folder_is_let_go() {
    let state = scratch("node-pressing-undone");
    let mut here = machine();
    pause::stop(&naming(&[]), &state, ALL, "here", 1, &mut here).expect("stops");
    let named = naming(&["room"]);
    let mut carrier = Carrier::default();
    look(&mut carrier, &named, &state, 1_000, &mut here);
    resumed(&state, 2_000);
    let undoing = held(&state);

    let gives = look(&mut carrier, &named, &state, 3_000, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![], Some((true, 1_000))),
        "while the pause folder is held, as a resume typed holds it to ask each \
         machine, the room is given no resume by the carrier"
    );
    drop(undoing);

    let gives = look(&mut carrier, &named, &state, 4_000, &mut here);

    assert_eq!(
        (gives, at_room(&here)),
        (vec![gave(ALL, "room", Gift::Resume)], Some((false, 4_000))),
        "and is given it at the first look after"
    );
    let _ = fs::remove_dir_all(&state);
}
