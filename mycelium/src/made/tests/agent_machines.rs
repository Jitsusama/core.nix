//! The list of the machines made for agents to share by either of its
//! names: which of the two a book reads, which it writes, and which
//! it takes a machine out of.

use super::*;

/// The list by the name a book writes, and by the name it is to have.
const EARLIER: &str = "agent-rooms";
const LATER: &str = "agent-machines";

/// A book in a folder of its own, which stands as long as the first
/// of the two returned does.
fn a_book() -> (tempfile::TempDir, Book) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = Book::at(dir.path().join("made.jsonl"));
    (dir, book)
}

/// What the list by `name` beside the book in `dir` says, or none
/// where it isn't there.
fn list(dir: &tempfile::TempDir, name: &str) -> Option<String> {
    fs::read_to_string(dir.path().join(name)).ok()
}

/// Lays `said` as the list by `name` beside the book in `dir`.
fn lay(dir: &tempfile::TempDir, name: &str, said: &str) {
    fs::write(dir.path().join(name), said).expect("the list is laid");
}

// Every build out reads the earlier name alone, so that is the one a
// machine is written to, and nothing is made by the later.
#[test]
fn a_machine_named_is_written_by_the_earlier_name_alone() {
    let (dir, book) = a_book();

    assert!(book.name_room("tern").expect("named"), "it wasn't one");

    assert_eq!(
        list(&dir, EARLIER).as_deref(),
        Some("tern\n"),
        "the earlier name holds it"
    );
    assert_eq!(list(&dir, LATER), None, "and nothing stands by the later");
    assert!(
        !dir.path().join("agent-machines.lock").exists(),
        "nor a lock for it"
    );
}

// A build that reads the earlier name alone must find a machine named
// through this one, whatever a hand put in the later.
#[test]
fn a_machine_only_the_later_name_lists_is_written_by_the_earlier_when_named() {
    let (dir, book) = a_book();
    lay(&dir, LATER, "tern\n");

    book.name_room("tern").expect("named");

    assert_eq!(
        list(&dir, EARLIER).as_deref(),
        Some("tern\n"),
        "the earlier name holds it too"
    );
    assert_eq!(
        list(&dir, LATER).as_deref(),
        Some("tern\n"),
        "and the later stands as it was"
    );
}

#[test]
fn taking_a_machine_out_makes_no_list_by_the_later_name() {
    let (dir, book) = a_book();
    lay(&dir, EARLIER, "tern\n");

    assert!(book.unname_room("tern").expect("taken out"), "it was one");

    assert_eq!(list(&dir, LATER), None, "nothing stands by the later");
    assert!(
        !dir.path().join("agent-machines.lock").exists(),
        "nor a lock for it"
    );
}
