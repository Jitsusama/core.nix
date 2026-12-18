//! A make under the name of the machine that keeps copies whose time
//! was up as the node started: the cases `made_as_copies.rs` has no
//! room for, on its helpers. The start lets it go in the book alone,
//! and says so once the book does, giving as why what it read: that
//! the make's time was up as it found it in its book.
//!
//! The row of our own review of the change that said the minute's
//! look's line once booked (10 December 2026): the page says the log
//! says such a make is let go in the book only once the book does,
//! and the start said only that its time was up, ahead of the
//! book's write, so on a good start nothing said it was let go.

use super::made_as_copies::{LENDER, book_in, told_wren_keeps_copies};
use super::*;

/// A book in `dir` that holds wren, made an hour past its time.
fn book_of_wren_past_its_time(dir: &Path) -> Book {
    let book = book_in(dir);
    let earlier = jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1);
    book.made(&made_by(LENDER, "wren", earlier))
        .expect("the make is kept");
    book
}

/// Starts over `book` as a node told wren keeps copies does.
fn started_over(book: &Book) {
    let store = told_wren_keeps_copies();
    let (to_dial, _dialled) = mpsc::unbounded_channel();
    redial_standing(book, &[LENDER.to_owned()], &store, &to_dial);
}

#[test]
fn a_make_under_that_name_whose_time_was_up_as_the_node_started_is_said_let_go_once_booked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_wren_past_its_time(dir.path());

    started_over(&book);

    let said = crate::lines::said();
    let let_go: Vec<&String> = said
        .iter()
        .filter(|line| line.contains("was let go in the book alone"))
        .collect();
    assert_eq!(let_go.len(), 1, "said let go in the book, once: {said:?}");
    assert!(
        let_go[0].starts_with("wren, made under the name of the machine that keeps copies")
            && let_go[0].ends_with(": its time was up as this node found it in its book"),
        "of that make, and why: {said:?}"
    );
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "which the book says"
    );
}

// The start gave as why that the make's time was up while its node
// was down, which it never read: a make whose time ran out with the
// node up, started over before the minute's look let it go, was
// said so too.
#[test]
fn a_start_says_of_such_a_make_what_it_read_and_not_that_its_node_was_down() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_wren_past_its_time(dir.path());

    started_over(&book);

    let said = crate::lines::said();
    let of_wren: Vec<&String> = said
        .iter()
        .filter(|line| line.starts_with("wren"))
        .collect();
    assert_eq!(of_wren.len(), 2, "the find and the letting go: {said:?}");
    for line in of_wren {
        assert!(
            line.ends_with(": its time was up as this node found it in its book"),
            "each gives what the start read: {line}"
        );
    }
    assert!(
        !said.iter().any(|line| line.contains("its node was down")),
        "and none says the node was down: {said:?}"
    );
}

// The control of the line a start says once the book does: a book
// that can't be written is said so, and nothing says the make was
// let go in it.
#[test]
fn a_make_under_that_name_whose_time_was_up_is_not_said_let_go_in_a_book_none_can_write() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_wren_past_its_time(dir.path());
    let kept = dir.path().join("made.jsonl");
    fs::set_permissions(&kept, fs::Permissions::from_mode(0o400)).expect("made read-only");
    if fs::OpenOptions::new().append(true).open(&kept).is_ok() {
        println!("skipped: this user writes a file whatever its mode");
        return;
    }

    started_over(&book);

    let said = crate::lines::said();
    assert!(
        said.iter()
            .any(|line| line.starts_with("wren was let go, but the book doesn't say so")),
        "that the book couldn't be written is said: {said:?}"
    );
    assert!(
        !said
            .iter()
            .any(|line| line.contains("was let go in the book alone")),
        "and not that the make was let go in it: {said:?}"
    );
    assert_eq!(
        book.standing().expect("the book reads").made.len(),
        1,
        "so it stands in the book still"
    );
}

// A make that was an agents' machine and whose time was up as the node
// found it is taken out of the machines and let go in the book by the one
// start, which says each: the book's own word of a released name leaving
// the machines is another line, said where the start's is not.
#[test]
fn a_make_under_that_name_that_was_a_machine_and_past_its_time_is_neither_as_the_node_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_wren_past_its_time(dir.path());
    book.name_agent_machine("wren").expect("it is named a room");

    started_over(&book);

    assert!(
        book.agent_machines().is_empty(),
        "it is a room no longer: {:?}",
        book.agent_machines()
    );
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "and the book says it was let go"
    );
    let said = crate::lines::said();
    let says = |words: &str| said.iter().filter(|line| line.contains(words)).count();
    assert_eq!(
        says("wren is a room no longer, since it was made under"),
        1,
        "the start says it took the name out of the rooms: {said:?}"
    );
    assert_eq!(
        says("was let go in the book alone"),
        1,
        "and that the make was let go in the book: {said:?}"
    );
}

// Every release the book holds of such a make, which the cases
// above read only by what stands in the book after.
#[test]
fn the_book_keeps_one_release_of_such_a_make_whose_why_is_what_the_start_read() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_wren_past_its_time(dir.path());

    started_over(&book);

    assert_eq!(
        past_time::released_in(dir.path()),
        [json!({
            "machine": "wren",
            "place": "wren-place",
            "why": "its time was up as this node found it in its book",
        })],
        "every release the book holds, whole"
    );
}
