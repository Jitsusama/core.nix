//! What the journal is told of what a stop paused here that a look
//! couldn't read: once in the hour whether or not a stop stands, since
//! the look knows no stop for it, and its end.

use super::held::{failing, fails, told_of};
use super::*;

/// What a pause's record that gave none is told as being of.
const UNPAUSED: &str = "pause's record";

/// What is said once each record of a pause reads.
const READ_AGAIN: &str = "no record of what a stop paused here is left unread";

/// A look at which no stop stood and a pause's record went unread.
fn unread() -> Tended {
    Tended {
        unheld: vec![fails(UNPAUSED)],
        ..Tended::default()
    }
}

#[test]
fn a_pause_left_unread_is_told_once_in_the_hour_though_no_stop_stands_and_its_end_is_said() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.lines(&unread(), 0),
        vec![told_of(UNPAUSED, 1)],
        "a look that couldn't read what a stop paused says so, as a warning"
    );
    assert_eq!(
        tending.lines(&unread(), MINUTE),
        Vec::<String>::new(),
        "the look after says nothing of it, though it found no stop standing: \
         what was told of it is kept from look to look all the same"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 2 * MINUTE),
        vec![READ_AGAIN.to_owned()],
        "the look that reads each says so, with no stop standing and no starts asked"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 3 * MINUTE),
        Vec::<String>::new(),
        "and says it once"
    );
}

#[test]
fn a_pause_that_reads_again_is_said_to_though_a_stops_record_cant_be_written() {
    let mut tending = Tending::default();
    tending.lines(&failing(&[UNPAUSED, "record"]), 0);
    assert_eq!(
        tending.lines(&failing(&["record"]), MINUTE),
        vec![READ_AGAIN.to_owned()],
        "what a look reads of each pause rests on nothing it writes, so its end \
         is said at a look that couldn't write a standing stop's record"
    );
}

#[test]
fn a_pause_left_unread_is_told_once_across_its_stops_resume() {
    let mut tending = Tending::default();
    assert_eq!(
        tending.lines(&failing(&[UNPAUSED]), 0),
        vec![told_of(UNPAUSED, 1)],
        "told while another stop stands"
    );
    assert_eq!(
        tending.lines(&unread(), MINUTE),
        Vec::<String>::new(),
        "that stop's resume, which starts the rest afresh, doesn't have it told again"
    );
    // A stop's own record left unread keeps every end back.
    let passed_by = Tended {
        left_unread: true,
        ..Tended::default()
    };
    assert_eq!(
        tending.lines(&passed_by, 2 * MINUTE),
        Vec::<String>::new(),
        "a look that left a stop's own record unread says no end of it"
    );
    assert_eq!(
        tending.lines(&Tended::default(), 3 * MINUTE),
        vec![READ_AGAIN.to_owned()],
        "the look that leaves none unread does"
    );
}
