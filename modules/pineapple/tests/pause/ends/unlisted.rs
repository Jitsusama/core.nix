//! What the carrier does of a stop whose record is taken away while
//! the stops' folder won't list: a look, which reads the stops by
//! their folder's listing, can't find the record gone (unread.rs),
//! and the carrier, which asks after each record by its own path,
//! can, so the copies it gave are ended all the same, as the look's
//! line of such a folder says. That line is said of a stop on
//! everything alone, so the case is of one, given to a room's node.

use std::fs;

use pineapple::pause;
use pineapple::pause::carry::{Carrier, Gift};

use super::super::carry::gave;
use super::super::node::{look, naming};
use super::super::{machine, scratch};
use super::unread::Shut;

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
