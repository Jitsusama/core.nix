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

/// The machines `names` are, as a book says them.
fn machines(names: &[&str]) -> BTreeSet<String> {
    names.iter().copied().map(str::to_owned).collect()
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

    assert!(
        book.name_agent_machine("tern").expect("named"),
        "it wasn't one"
    );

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

    book.name_agent_machine("tern").expect("named");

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

    assert!(
        book.unname_agent_machine("tern").expect("taken out"),
        "it was one"
    );

    assert_eq!(list(&dir, LATER), None, "nothing stands by the later");
    assert!(
        !dir.path().join("agent-machines.lock").exists(),
        "nor a lock for it"
    );
}

#[test]
fn a_machine_named_by_either_name_is_one() {
    let (dir, book) = a_book();
    lay(&dir, EARLIER, "tern\n");
    lay(&dir, LATER, "# by hand\nwren # the big one\n\n  tern  \n");

    assert_eq!(
        book.agent_machines(),
        machines(&["tern", "wren"]),
        "the two lists are read as one, each as the earlier is read"
    );
}

#[test]
fn a_list_by_the_later_name_alone_is_read() {
    let (dir, book) = a_book();
    lay(&dir, LATER, "wren\n");

    assert_eq!(
        book.agent_machines(),
        machines(&["wren"]),
        "a machine it names is one, with no list by the earlier name"
    );
}

// A machine taken out of one list and left in the other would still be
// one, so it is taken out of each that stands, every other line of
// each as it stood.
#[test]
fn a_machine_is_taken_out_of_both_names() {
    let (dir, book) = a_book();
    lay(&dir, EARLIER, "tern\nwren\n");
    lay(&dir, LATER, "# kept\ntern # twice\nskiff\n");

    assert!(
        book.unname_agent_machine("tern").expect("taken out"),
        "it was one"
    );

    assert_eq!(
        list(&dir, EARLIER).as_deref(),
        Some("wren\n"),
        "the earlier name lists it no more"
    );
    assert_eq!(
        list(&dir, LATER).as_deref(),
        Some("# kept\nskiff\n"),
        "nor does the later, its other lines as they stood"
    );
    assert_eq!(
        book.agent_machines(),
        machines(&["skiff", "wren"]),
        "so it is one no longer"
    );
}

#[test]
fn a_machine_only_the_later_name_lists_is_taken_out() {
    let (dir, book) = a_book();
    lay(&dir, LATER, "tern\nwren\n");

    let was_one = book.unname_agent_machine("tern").expect("taken out");

    assert!(was_one, "it was one, by the later name");
    assert_eq!(
        list(&dir, LATER).as_deref(),
        Some("wren\n"),
        "and the later name lists it no more"
    );
    assert_eq!(
        list(&dir, EARLIER),
        None,
        "with no list made by the earlier"
    );
}

// A name never outlives the make it was judged on, whichever list
// holds it.
#[test]
fn a_machine_released_is_taken_out_of_both_names() {
    let (dir, book) = a_book();
    let until = jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1);
    let tern = made_at("tern", "there", until);
    book.made(&tern).expect("the make is kept");
    lay(&dir, LATER, "tern\nwren\n");

    book.released(&tern, "its work is done")
        .expect("the release is kept");

    assert_eq!(
        book.agent_machines(),
        machines(&["wren"]),
        "released, it is one no longer, though only the later name listed it"
    );
    lay(&dir, EARLIER, "tern\n");
    lay(&dir, LATER, "tern\n");
    book.released(&tern, "its work is done")
        .expect("the release is kept");
    assert!(
        book.agent_machines().is_empty(),
        "nor where both listed it: {:?} {:?}",
        list(&dir, EARLIER),
        list(&dir, LATER)
    );
}

// What can't be read names none of its own, and the other list still
// names its machines: agents' work goes on to those, and the journal
// says once what the unread one costs.
#[test]
fn a_list_by_the_later_name_that_cant_be_read_names_none_and_is_said_once() {
    let (dir, book) = a_book();
    lay(&dir, EARLIER, "tern\n");
    fs::create_dir(dir.path().join(LATER)).expect("a folder in its place");

    for _ in 0..2 {
        assert_eq!(
            book.agent_machines(),
            machines(&["tern"]),
            "the earlier name's machines are still ones"
        );
    }

    let said = crate::lines::said_holding("agent-machines names no rooms, as it can't be read");
    assert_eq!(said.len(), 1, "said once, not at each read: {said:?}");
}
