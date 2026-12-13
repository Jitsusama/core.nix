//! What a notice of a seat nothing said again says where the
//! orchestrator it named is the only cell the book names for its
//! hold: who is told where no session answers to that orchestrator,
//! and what the book's word of a cell rests on, whoever asked for
//! the start or a carry of its session.

use serde_json::json;

use super::left_unsaid::{lists, started_alone};
use super::unsaid::{hangs_up, later, told};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

// Our council on the notice that says the book names the
// orchestrator too (000085, F8, F10 and F16): the protocol says
// that on a whole reading where no session answers to it the
// finding says that instead, and that the book's cells are told,
// and no test read such a notice. The book's one cell is told,
// once, as the book's.
#[tokio::test(start_paused = true)]
async fn a_lead_nobody_answers_to_that_is_the_books_only_cell_is_told_as_the_books() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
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

/// Has the book of `shared` keep `line`, asked now, of what is held
/// here as 5e551011.
fn kept(shared: &Shared<Memory>, mut line: serde_json::Value) {
    line["at"] = json!(jiff::Timestamp::now().as_millisecond());
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "5e551011".to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

// Our council on the notice that says what the book's word of a
// cell rests on (000085, F2, F6, F14 and F22): it said an address
// of the session that asked for the start, or one it named. An owner
// is the word of whoever asked, the person with `--owner` as much
// as a session, and the starter of a session a carry moved is what
// that carry kept, so of either line the notice said what was not
// so. It says each ground.
#[tokio::test(start_paused = true)]
async fn a_notice_says_the_books_word_is_an_askers_or_a_carrys_of_each_line_that_names_it() {
    let lines = [
        (
            "an owner the person named",
            json!({"by": "Person", "owner": "LEAD01"}),
        ),
        (
            "a starter a carry kept",
            json!({"by": {"Agent": "fence"}, "started_by": "OAR001",
                   "left_started_by": "LEAD01"}),
        ),
    ];
    for (shape, line) in lines {
        let room = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(room.path(), None);
        let holdings = Holdings::default();
        kept(&shared, line);
        hangs_up(&shared, &holdings, Some("LEAD01"));
        later(5).await;
        holdings.let_go_ended(&shared);
        let said = told(&shared);
        assert_eq!(said.len(), 1, "{shape}: the one cell, once: {said:?}");
        assert!(
            said[0].1.contains(
                "names LEAD01 for its hold too, as its starter or owner, on the word of \
                 whoever asked for its start, a session or the person, or on what a carry \
                 of its session kept."
            ),
            "{shape}: what the book rests on is said: {}",
            said[0].1
        );
    }
}
