//! What the carrier does of a stop whose record is taken away while
//! the stops' folder won't list: a look, which reads the stops by
//! their folder's listing, can't find the record gone (unread.rs),
//! and the carrier, which asks after each record by its own path,
//! can, so the copies it gave are ended all the same, as the look's
//! line of such a folder says.

use std::fs;

use pineapple::pause::carry::{Carrier, Gift};

use super::super::carry::{carry, gave, heard, keep};
use super::super::{machine, scratch};
use super::unread::Shut;

#[test]
fn a_record_gone_from_a_folder_that_wont_list_has_its_copies_taken_away() {
    let state = scratch("unlisted-carried");
    let name = "slack-C1-1.000000";
    keep(&state, name, &heard(&format!("slack:{name}")));
    let mut here = machine();
    let mut carrier = Carrier::default();
    carry(&mut carrier, &state, 0, &mut here);
    let Some(shut) = Shut::of(&state, "stops") else {
        let _ = fs::remove_dir_all(&state);
        return;
    };
    let kept = carry(&mut carrier, &state, 10, &mut here);
    fs::remove_file(state.join(format!("stops/{name}.json"))).expect("it lets its record go");
    let gone = carry(&mut carrier, &state, 20, &mut here);
    drop(shut);
    assert_eq!(
        (kept, gone),
        (vec![], vec![gave(name, "mac", Gift::Removal)]),
        "a look that can't list the stops leaves the copy of a record still \
         there, and takes away the copy of one gone since: the machine says of \
         the record's own path that nothing is there, though no look that reads \
         the stops by their folder's listing finds it gone"
    );
    let _ = fs::remove_dir_all(&state);
}
