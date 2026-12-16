//! What is held in a folder is listed once and kept while nothing it
//! was read of moves. A listing opens every record, and a node at
//! rest asked for one seven times a second of a folder nothing had
//! been taken or let go in for half an hour: ten thousand opens a
//! minute of twenty-one records that said what they had said.

use super::listed_anew::{holds, listed_for};
use crate::hold::running;
use crate::stand_in::stood_an_hour;

// However often what is held is asked, a folder that stands as it
// was listed is not listed again, and every ask is answered what the
// listing found.
#[test]
fn holds_long_unmoved_are_listed_once_however_often_they_are_asked_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", std::process::id());
    holds(dir.path(), "cd34", std::process::id());
    stood_an_hour(dir.path());

    let listed = listed_for(dir.path(), 5);
    assert_eq!(listed, 1, "one listing serves five asks");
    assert_eq!(running(dir.path()), 2, "and both holds are counted");
}

// A change is read once, and what it left is kept in its turn.
#[test]
fn holds_are_listed_once_more_for_a_change_and_kept_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", std::process::id());
    stood_an_hour(dir.path());
    assert_eq!(listed_for(dir.path(), 2), 1, "one listing to begin with");

    holds(dir.path(), "cd34", std::process::id());
    stood_an_hour(dir.path());
    let listed = listed_for(dir.path(), 5);
    assert_eq!(listed, 1, "one listing more reads the hold taken since");
    assert_eq!(running(dir.path()), 2, "and both holds are counted");
}
