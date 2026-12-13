//! What the carrier does of a stop whose record is taken away while
//! the stops' folder won't list and can still be searched: a look,
//! which reads the stops by their folder's listing, can't find the
//! record gone (unread.rs), and the carrier, which asks after each
//! record by its own path, can, so the copies it gave are ended all
//! the same, as the look's line of such a folder says of where the
//! daemon can tell the record is gone. Where a file stands in the
//! folder's place it can't, and ends none (tests/pause/carry.rs).
//! That line is said of a stop on everything alone, so the case is
//! of one, given to a room's node.
//! And what a look does there of a pause that then reads as that
//! stop's own: nothing, until the folder lists.

use std::fs;

use pineapple::pause::carry::{Carrier, Gift};
use pineapple::pause::{self, Tending};

use super::super::carry::gave;
use super::super::node::{look, naming};
use super::super::{Machine, asked_with, machine, scratch};
use super::unread::{Shut, minded, stopped};

/// What a look says first of a stop whose record's folder didn't list.
const UNLISTED: &str = "<4>couldn't list the folder the record of the stop stop-all-1 is \
    kept in, ";

#[test]
fn a_record_gone_from_a_folder_that_wont_list_has_its_copies_taken_away() {
    let state = scratch("unlisted-carried");
    let (named, all) = (naming(&["room"]), "stop-all-1");
    let mut here = machine();
    pause::stop(&named, &state, all, "here", 1, &mut here).expect("stops");
    // What the press paused is lost, so the carrier gives the room
    // the stop itself, and notes that it did.
    fs::remove_file(state.join(format!("paused/{all}.json"))).expect("what it paused is lost");
    let mut carrier = Carrier::default();
    let given = look(&mut carrier, &named, &state, 1_000, &mut here);
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let kept = look(&mut carrier, &named, &state, 1_500, &mut here);
    fs::remove_file(state.join(format!("stops/{all}.json"))).expect("it lets its record go");
    let gone = look(&mut carrier, &named, &state, 2_000, &mut here);
    drop(shut);
    assert_eq!(
        (given, kept, gone),
        (
            vec![gave(all, "room", Gift::Stop)],
            vec![],
            vec![gave(all, "room", Gift::Removal)]
        ),
        "a look that can't list the stops leaves the copy of a record still \
         there, and takes away the copy of one gone since: the machine says of \
         the record's own path that nothing is there, though no look that reads \
         the stops by their folder's listing finds it gone"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_pause_that_reads_as_a_stops_own_in_a_folder_unlisted_is_undone_once_the_folder_lists() {
    let (state, mut here) = stopped("unlisted-own-torn");
    let mut tending = Tending::default();
    let mut look = |at: u64, here: &mut Machine| minded(&mut tending, &state, at, here);
    let whole = fs::read(state.join("paused/stop-all-1.json")).expect("what the stop paused");
    fs::write(state.join("paused/stop-all-1.json"), "{").expect("what the stop paused, torn");
    let untried = look(2, &mut here);
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let unlisted = look(3, &mut here);
    // The record taken away meanwhile, and then the pause reads.
    fs::remove_file(state.join("stops/stop-all-1.json")).expect("the record taken away");
    fs::write(state.join("paused/stop-all-1.json"), whole)
        .expect("what the stop paused, whole again");
    here.asked.clear();
    let read = look(4, &mut here);
    let held = here.asked.clone();
    drop(shut);
    let listed = look(5, &mut here);
    assert!(
        untried.len() == 1
            && unlisted.len() == 1
            && unlisted[0].starts_with(UNLISTED)
            && unlisted[0].contains(
                ", which a look undoes once it reads and the folder lists unless another stop "
            )
            && unlisted[0].contains(
                " by hand; what the stop holds on a machine the daemon's note of what it \
                 gave doesn't name holds on until its record there is resumed, or dropped \
                 where the machine's own node keeps its stops, and any starts the stop \
                 itself refused there are let go; nothing read here names such a \
                 machine; "
            ),
        "a stop whose own pause went unread, minded with nothing read as kept, is \
         told in a folder that won't list that a record taken away undoes what a \
         record left unread proves to keep only once that reads and the folder \
         lists, and until when what it holds on a machine the daemon's note \
         doesn't name holds on: {untried:#?} \
         {unlisted:#?}"
    );
    assert!(
        held.is_empty()
            && read.len() == 2
            && read[1].starts_with(UNLISTED)
            && read[1]
                .contains("; whether it stands is not known, so what it paused is left as it is: ")
            && asked_with(&here, " thaw ").len() == 1
            && here.timers.len() == 2
            && listed.len() == 2
            && listed[0] == "no stop's own record is left unread"
            && listed[1].starts_with("<4>resuming every session on here; mac (for stop-all-1) ")
            && asked_with(&here, "machine=mac").is_empty()
            && listed[1].contains("nothing here can ask a resume there"),
        "the record taken away and the pause then reading as this stop's own, the \
         look in the folder still unlisted undoes nothing and tells the stop as \
         one with something kept, left as it is; the look that lists the folder \
         finds the record gone and undoes it, as the line said, and asks nothing \
         of the machine no note of the daemon's names, which holds on: {read:#?} \
         {held:?} {listed:#?} {:?} {:?}",
        here.asked,
        here.timers
    );
    let _ = fs::remove_dir_all(&state);
}
