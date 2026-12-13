//! What stands in a record's place for the try a look waits for, and
//! for whether an undo that only writes was one no resume asked.

use serde_json::json;

use super::super::{Plan, RETRY_MS, Unmarked};
use super::{Nowhere, resumed, write};

#[test]
fn a_try_struck_unwritten_is_waited_out_by_no_try_after_the_strike() {
    let state = resumed("due-struck");
    // A file where the pause's folder would be takes no record.
    write(&state.join("paused"), "");
    let (plan, mut runs) = (Plan::default(), Nowhere(0));
    let far = json!({"id": "stop-all-1", "undone": null, "resume_read": true,
        "retry_at": 60 * RETRY_MS, "retry_wait": 30 * RETRY_MS});
    let mut minded = Unmarked::default();
    minded.rested(&state, &mut far.clone(), 6);
    let struck = (Unmarked::default().due(&far, 7), minded.due(&far, 7));
    let mut tried = |minded: &mut Unmarked, at: u64| {
        let one = minded.undo(&plan, &state, &mut far.clone(), "here", at, &mut runs);
        one.is_some()
    };
    let first = tried(&mut minded, 7);
    let after = [minded.due(&far, 8), minded.due(&far, 7 + RETRY_MS)];
    let later = [tried(&mut minded, 8), tried(&mut minded, 7 + RETRY_MS)];
    assert_eq!(
        (struck, first, after, later),
        ((false, true), true, [true; 2], [false, true]),
        "a daemon that minds nothing waits for the try the record names; one that \
         minds a strike of it tries at the next look, and where that try's record \
         can't be written either, the try struck is waited out by none after it: \
         only that undo's own minute is"
    );
    // An undo minded over the record alone waits the try it names.
    let near = json!({"id": "stop-all-1", "undone": null, "retry_at": 5});
    let mut own = Unmarked::default();
    let _ = own.undo(&plan, &state, &mut near.clone(), "here", 7, &mut runs);
    assert_eq!(
        (own.due(&near, 4), own.due(&near, 5)),
        (false, true),
        "an undo minded where nothing was struck waits the try its record names, \
         as under a clock stepped back behind it"
    );
    let _ = std::fs::remove_dir_all(&state);
}

#[test]
fn a_resume_a_held_look_read_of_an_undo_whole_and_unasked_is_its_writings() {
    let read = json!({"id": "stop-all-1", "undone": null});
    // Whether the whole undo of a stop whose record is gone, its
    // mark unwritten, and the try a minute on that only writes, are
    // each one no resume asked: with the record back, resumed, at a
    // look another stop `held`, and gone again, or never back.
    let unasked = |name: &str, held: bool| {
        let state = resumed(name);
        let stop = state.join("stops/stop-all-1.json");
        let kept = std::fs::read_to_string(&stop).expect("the stop, resumed");
        std::fs::remove_file(&stop).expect("the stop's record goes");
        write(&state.join("paused"), "");
        let (plan, mut runs) = (Plan::default(), Nowhere(0));
        let mut minded = Unmarked::default();
        let mut tried = |minded: &mut Unmarked, at: u64| {
            let one = minded.undo(&plan, &state, &mut read.clone(), "here", at, &mut runs);
            one.map(|tried| tried.recordless)
        };
        let whole = tried(&mut minded, 6);
        if held {
            write(&stop, &kept);
            minded.resume_noted(&state, &read);
            std::fs::remove_file(&stop).expect("the stop's record goes again");
        }
        let writing = tried(&mut minded, 6 + RETRY_MS);
        let _ = std::fs::remove_dir_all(&state);
        (whole, writing)
    };
    assert_eq!(
        (
            unasked("writing-unnoted", false),
            unasked("writing-noted", true)
        ),
        ((Some(true), Some(true)), (Some(true), Some(false))),
        "an undo no resume asked, whole and unmarked, is said so again by the try \
         that only writes while no record of its stop reads; where a held look \
         read the stop resumed between, the note it put in what is minded makes \
         that try the resume's, though the record is gone again"
    );
}
