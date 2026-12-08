//! What the record of every end a node keeps can't know, beside
//! the cases of [`super::every_end`]: a presence the store left out
//! of a reading, and a record that began past the clock.

use super::every_end::{began, ended, looks, session};
use super::told_lost::started;
use super::*;

// Our round on #1687 (F1, F7, F15, F22): the store knows nothing of
// a session in two ways. A reading that came up short blinds the
// record; one that left a presence file out, as a file it may not
// open, gave up on or found cut short, is whole all the same, and
// its session is in no list: its kept end passed for ended still.
#[tokio::test]
async fn no_end_is_told_while_a_presence_is_left_out_of_the_reading() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    session(&store, "0e51", false, 0, &json!({}));
    session(&store, "0e52", false, 0, &json!({}));
    let skiff = started(dir.path(), &store);
    assert_eq!(ended(&skiff), ["0e51", "0e52"], "both ended");

    store.give_up_presences(&["0e52"]);
    skiff.read_sessions();
    assert!(ended(&skiff).is_empty(), "none as it is asked");
    looks(&skiff);
    assert!(ended(&skiff).is_empty(), "nor once the node looked");

    store.give_up_presences(&[]);
    looks(&skiff);
    assert_eq!(
        ended(&skiff),
        ["0e51", "0e52"],
        "each is once every presence reads"
    );
}

// The same round (F5, F10, F19, F24): a record that says it began
// later than the node's clock reads notes no end until then, so the
// log says so as the node starts over it.
#[tokio::test]
async fn a_record_that_began_past_the_clock_is_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), -1);
    let store = Memory::default();
    let _skiff = started(dir.path(), &store);
    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.contains("later than this node's clock reads")),
        "the log says the record began past the clock: {said:?}"
    );
}
