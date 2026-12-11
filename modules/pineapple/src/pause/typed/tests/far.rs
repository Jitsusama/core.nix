//! How a typed resume says what is left waits: as a machine out of
//! reach does where a machine is among it, each minute where none is.

use super::super::line;
use super::{took, typed};

#[test]
fn a_resume_whose_undo_left_a_machine_out_of_reach_says_how_its_resume_waits() {
    let ids = ["stop-all-1".to_owned()];
    let far = [
        took("here", &[]),
        took("room", &["couldn't reach it to resume there: no link"]),
    ];
    assert_eq!(
        line(&typed(&ids, &far, &[])),
        "resumed stop-all-1; resuming every session on here and room; room couldn't reach \
         it to resume there: no link, tried again each minute, or, once only machines out \
         of reach are left, after twice as long each time, an hour at most; other agents \
         carry on within a minute\n",
        "a resume typed undoes at once, and what its undo left to a machine no link \
         reaches is said with how such a machine waits"
    );
}

#[test]
fn what_a_look_left_with_no_machine_among_it_is_said_tried_each_minute() {
    let ids = ["stop-all-1".to_owned()];
    let left = ["work-1.scope frozen".to_owned()];
    assert_eq!(
        line(&typed(&ids, &[], &left)),
        "resumed stop-all-1; still work-1.scope frozen, tried again each minute; other \
         agents carry on within a minute\n",
        "what is left here is tried each minute, so how a machine out of reach waits \
         is said only where a machine is left"
    );
}
