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
