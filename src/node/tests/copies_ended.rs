//! A make under the name of the machine that keeps copies whose time
//! was up as the node started: the cases `made_as_copies.rs` has no
//! room for, on its helpers. The start lets it go in the book alone,
//! and says so once the book does.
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
            && let_go[0].ends_with(": its time was up while its node was down"),
        "of that make, and why: {said:?}"
    );
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "which the book says"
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

// A make that was a room and whose time was up as the node found it
// is taken out of the rooms and let go in the book by the one start.
#[test]
fn a_make_under_that_name_that_was_a_room_and_past_its_time_is_neither_as_the_node_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let book = book_of_wren_past_its_time(dir.path());
    book.name_room("wren").expect("it is named a room");

    started_over(&book);

    assert!(
        book.agent_rooms().is_empty(),
        "it is a room no longer: {:?}",
        book.agent_rooms()
    );
    assert!(
        book.standing().expect("the book reads").made.is_empty(),
        "and the book says it was let go"
    );
}
