//! An unread note of the stop on everything beside the press's later
//! road: what its line says of the machine that never ends it, and
//! where a machine is noted for the stop after all, which ends it.

use std::fs;

use pineapple::pause::carry::{AGAIN_MOST_MS, AGAIN_MS};

use super::super::scratch;
use super::every::ALL;
use super::later::pressed_alone;
use super::{naming, runs_on};

#[test]
fn a_machine_the_presss_road_asks_leaves_an_unread_note_and_its_line_as_they_are() {
    let state = scratch("node-later-torn");
    let (mut here, _) = pressed_alone(&state, 1);
    let named = naming(&["macbook"]);
    let mut looking = pineapple::pause::carry::Looking::default();
    // Its node leaves it to the press's road, whose run fails.
    here.refusing = Some("run --need machine=macbook");
    super::pressing::journalled(&mut looking, &named, &state, 1_000, &mut here);
    fs::create_dir_all(state.join("carried")).expect("the notes' folder");
    let note = state.join(format!("carried/{ALL}.json"));
    fs::write(&note, "{").expect("a torn note");
    here.refusing = None;

    let minute = 1_000 + AGAIN_MS;
    let told = super::pressing::journalled(&mut looking, &named, &state, minute, &mut here);
    let hour_on = minute + AGAIN_MOST_MS;
    let later = super::pressing::journalled(&mut looking, &named, &state, hour_on, &mut here);

    assert_eq!(
        (
            [of_torn(&told), of_torn(&later)],
            told.contains(&format!("gave macbook the stop {ALL}")),
            fs::read_to_string(&note).ok().as_deref(),
            runs_on(&here, "macbook"),
        ),
        ([1, 1], true, Some("{"), 2),
        "the press's road asks the machine a run and is told as giving it the stop, \
         yet writes no note: the machine is its press's to hold from then, so the \
         unread note stays as it reads and its line, which says that such a machine \
         isn't one that ends it, comes back an hour on: {told:#?} {later:#?}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// How many of `lines` are that of a torn note of the stop on
/// everything, said to its end, where the machine that never ends
/// it is named.
fn of_torn(lines: &[String]) -> usize {
    let torn = |line: &&String| {
        line.contains("it reads as no note (no JSON)")
            && line.ends_with("as none its press holds is, or the note is taken away")
    };
    lines.iter().filter(torn).count()
}

/// How many lines of a torn note each look of `after` tells, and
/// whether the note is there once it has, where the press's road is
/// refused its run on the macbook throughout and the note of the
/// stop on everything is torn once the looks of `before` are done.
fn torn_with_the_road_refused(name: &str, before: &[u64], after: &[u64]) -> Vec<(usize, bool)> {
    let state = scratch(name);
    let (mut here, _) = pressed_alone(&state, 1);
    let named = naming(&["macbook"]);
    let mut looking = pineapple::pause::carry::Looking::default();
    here.refusing = Some("run --need machine=macbook");
    for at in before {
        super::pressing::journalled(&mut looking, &named, &state, *at, &mut here);
    }
    fs::create_dir_all(state.join("carried")).expect("the notes' folder");
    let note = state.join(format!("carried/{ALL}.json"));
    fs::write(&note, "{").expect("a torn note");
    let looked = |at: &u64| {
        let told = super::pressing::journalled(&mut looking, &named, &state, *at, &mut here);
        (of_torn(&told), note.exists())
    };
    let told = after.iter().map(looked).collect();
    let _ = fs::remove_dir_all(&state);
    told
}

#[test]
fn the_unread_note_goes_as_the_node_of_a_machine_the_presss_road_asks_in_vain_is_asked() {
    let (first, hour) = (1_000, AGAIN_MOST_MS);
    let minute = first + AGAIN_MS;
    let at_once = torn_with_the_road_refused("node-later-torn-first", &[], &[first, minute]);
    let an_hour_on = torn_with_the_road_refused(
        "node-later-torn-hour",
        &[first],
        &[minute, first + hour, minute + hour],
    );
    assert_eq!(
        (at_once, an_hour_on),
        (
            vec![(1, false), (0, false)],
            vec![(1, true), (0, false), (0, false)]
        ),
        "the unread note is gone after the look in which the node of a machine \
         its press doesn't hold is asked, the first look and the one an hour after \
         it was left to the road, whose run still fails: its line, told while it \
         read as none, ends with it. The machine is noted for the stop to be asked, \
         which writes the note anew, as the room's case below shows, and the note \
         is forgotten as the node answers that the act isn't for the machine"
    );
}

#[test]
fn a_stop_on_everythings_unread_note_is_written_anew_for_a_machine_whose_node_takes_it() {
    let state = scratch("node-later-torn-room");
    let (mut here, _) = pressed_alone(&state, 1);
    let named = naming(&["room"]);
    let mut looking = pineapple::pause::carry::Looking::default();
    fs::create_dir_all(state.join("carried")).expect("the notes' folder");
    let note = state.join(format!("carried/{ALL}.json"));
    fs::write(&note, "{").expect("a torn note");

    let told = super::pressing::journalled(&mut looking, &named, &state, 1_000, &mut here);
    let noted = fs::read_to_string(&note).unwrap_or_default();
    let hour_on = 1_000 + AGAIN_MOST_MS;
    let later = super::pressing::journalled(&mut looking, &named, &state, hour_on, &mut here);

    assert_eq!(
        (
            [of_torn(&told), of_torn(&later)],
            told.contains(&format!("gave room the stop {ALL}")),
            noted.contains(r#""machine": "room""#),
        ),
        ([1, 0], true, true),
        "a room listed since the press, whose node takes the stop on everything, \
         is one this daemon gives a copy: it is noted for the stop, which writes the \
         note anew, so the line is told the once, ahead of the give, and not an \
         hour on: {told:#?} {noted}"
    );
    let _ = fs::remove_dir_all(&state);
}
