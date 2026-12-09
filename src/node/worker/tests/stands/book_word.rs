//! What a notice of a seat nothing said again says where the
//! orchestrator it named is the only cell the book names for its
//! hold: who is told where no session answers to that orchestrator,
//! and what the book's word of a cell rests on, whoever asked for
//! the start or a carry of its session.

use super::left_unsaid::{lists, started_alone};
use super::unsaid::{later, told};
use crate::node::worker::Holdings;

// Our council on the notice that says the book names the
// orchestrator too (000085, F8, F10 and F16): the protocol says
// that on a whole reading where no session answers to it the
// finding says that instead, and that the book's cells are told,
// and no test read such a notice. The book's one cell is told,
// once, as the book's.
#[tokio::test(start_paused = true)]
async fn a_lead_nobody_answers_to_that_is_the_books_only_cell_is_told_as_the_books() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "LONE01");
    lists(&shared, &holdings, &[], Some("LONE01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.lone01"], "the book's one cell, once");
    let text = &said[0].1;
    assert!(
        text.contains(
            "It named an orchestrator, LONE01, that no other session this node reads of \
             answers to, so this is told to the starter and owner the book of starts names \
             for its hold."
        ),
        "it says nobody answers to it, and that the book's cells are told: {text}"
    );
    assert!(
        !text.contains("for its hold too"),
        "and not that the book names it beside a session's word: {text}"
    );
}
