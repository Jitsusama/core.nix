//! What a node says of which machine made its own: the one it reads
//! for itself from the record laid as the machine was made, and
//! nothing where it reads none so.

use super::makers::{Keeps, MAKER, a_machine};
use super::*;

/// Which machine `link` says made its own, as the word crosses.
fn says_made_by(link: &Shared<Memory>) -> Option<Value> {
    let said = serde_json::to_value(link.measure()).expect("it is JSON");
    said.get("made_by").cloned()
}

// KP0L6A, 7 December 2026 (f47a9cdd): a room told a room beside it
// from a machine a person works at by two words only, its node's that
// no person works there, which no room's node says, and its maker's
// record of quests, which names no room its maker gave none. A node
// says which machine made it, so two rooms one machine made can tell
// each other. It says it whoever works there, as it reads it for
// itself.
#[tokio::test]
async fn a_node_says_which_machine_made_it_as_it_reads_that_for_itself() {
    for attended in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (link, _fenced) = a_machine(dir.path(), Keeps::AsAWorker, attended);
        assert_eq!(
            says_made_by(&link),
            Some(json!(MAKER)),
            "the record laid as it was made, a person working there or not: {attended}"
        );
    }
}

// It says only what it would grant its maker's relay on (the reading
// of 7 December's council on a maker kept at a first word): a record
// kept on the first word of an end that said it made the machine, one
// it can't read, one it doesn't keep, a node that shares nothing and
// a machine that declares no worker say none, so a machine that said
// that first word is not thereby told to every room as their maker.
#[tokio::test]
async fn a_node_says_no_maker_where_it_reads_none_for_itself() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut link, _fenced) = a_machine(dir.path(), Keeps::AsAWorker, false);
    let state = dir.path().join("state");
    assert_eq!(says_made_by(&link), Some(json!(MAKER)), "as it stands");
    let said_first = state.join("said-made-by");
    fs::write(&said_first, MAKER).expect("the mark of a first word");
    assert_eq!(says_made_by(&link), None, "kept on an end's first word");
    fs::remove_file(&said_first).expect("the mark is taken away");
    assert_eq!(says_made_by(&link), Some(json!(MAKER)), "the mark gone");
    let made_by = state.join("made-by");
    fs::remove_file(&made_by).expect("the record goes");
    assert_eq!(says_made_by(&link), None, "no record kept");
    fs::create_dir(&made_by).expect("a folder in its place");
    assert_eq!(says_made_by(&link), None, "a record it can't read");
    fs::remove_dir(&made_by).expect("the folder goes");
    fs::write(&made_by, MAKER).expect("its maker is kept again");
    assert_eq!(says_made_by(&link), Some(json!(MAKER)), "kept again");
    link.shares = None;
    assert_eq!(says_made_by(&link), None, "a node that shares nothing");
    let own = tempfile::tempdir().expect("a temporary folder");
    let (link, _fenced) = a_machine(own.path(), Keeps::AsNoWorker, true);
    assert_eq!(
        says_made_by(&link),
        None,
        "a machine that declares itself no worker, as the person's own"
    );
}
