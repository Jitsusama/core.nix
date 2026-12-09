//! What the telling of a seat nothing said again left for its reader
//! to guess: who answers an orchestrator a seat names, whom a notice
//! is told beside its reader and why, and what the log says of a
//! reading of the presences that came up short.

use serde_json::json;

use super::super::presence;
use super::left_unsaid::{lists, started_alone};
use super::says;
use super::unsaid::{booked, later, told};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

// An orchestrator a seat names is answered by a session. A presence
// that reads as no session's and lists that name made it read as
// answered, so it was told where nothing hears and the book was not
// asked (council 000057). Such a presence answers no lead.
#[tokio::test(start_paused = true)]
async fn a_presence_that_reads_as_no_sessions_answers_no_lead() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let mut other = presence("0b17", "LONE01");
    other["at"] = json!(7);
    shared.store.start_here("0b17", other, true);
    lists(&shared, &holdings, &[], Some("LONE01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "by the book");
}

// A starter or owner told in place of a lead nobody answers to read
// a notice that said nothing of that lead (council 000057). It
// names the orchestrator and says why the book's cells are told.
#[tokio::test(start_paused = true)]
async fn one_told_in_place_of_a_lead_nobody_answers_to_is_told_which_and_why() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &[], Some("LONE01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the starter and the owner: {said:?}");
    assert!(
        said[0].1.contains(
            "It named an orchestrator, LONE01, that no other session this node reads of \
             answers to, so this is told to the starter and owner the book of starts names \
             for its hold."
        ),
        "the notice names the lead passed over: {}",
        said[0].1
    );
}

/// Has session 0b17 answer to LEAD01 by a presence the store then
/// refuses to read, so the reading comes up short, and has the seat
/// name LEAD01 and list it as its own.
fn short(shared: &Shared<Memory>, holdings: &Holdings) {
    shared
        .store
        .start_here("0b17", presence("0b17", "LEAD01"), true);
    lists(shared, holdings, &["LEAD01"], Some("LEAD01"));
    shared.store.refuse_presences(&["0b17"]);
}

// Where the reading is short and the book names nobody for its
// hold, the lead alone is told, and the notice said the starter and
// owner were told too (council 000057). It says the lead alone is
// told, and that the node did not check a session answers to it.
#[tokio::test(start_paused = true)]
async fn a_lead_told_alone_on_a_short_reading_is_told_that_it_is_alone() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.lead01"], "the lead it named, alone");
    assert!(
        said[0].1.contains(
            "so it did not check that a session answers to that orchestrator, whom alone \
             this is told: the book of starts names no other cell to tell for its hold."
        ),
        "and the notice says so: {}",
        said[0].1
    );
}

// The log said the book's cells were told too where the book named
// nobody and the lead alone was (council 000059). It says the lead
// is alone, and of either that it is to be told: the pace and the
// store have their say after.
#[tokio::test(start_paused = true)]
async fn a_telling_to_the_lead_alone_on_a_short_reading_is_said_so_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 1, "the lead alone");
    assert_eq!(says("are both"), 0, "the log names no cell of the book");
    assert_eq!(
        says(
            "this node could not read every presence, so the orchestrator named, the book \
             naming no other cell to tell, is alone to be told that 05f6, which hung up in \
             the hold 5e551011"
        ),
        1,
        "the log says the lead alone is to be told"
    );
}

// That line said the book named nobody else where it named the
// seat itself, and no test reached the case (council 000060). It
// says the book names no other cell to tell, true of both.
#[tokio::test(start_paused = true)]
async fn a_lead_told_alone_where_the_book_names_the_seat_itself_is_said_so_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "3WRKR5");
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 1, "the lead alone");
    assert_eq!(
        says("the book naming no other cell to tell, is alone to be told that 05f6"),
        1,
        "the log says the book names no other cell to tell"
    );
}

// One presence that stays unread keeps every reading short, and
// nothing in the log said that a telling went to both for that
// (council 000057). The log says it at each such telling.
#[tokio::test(start_paused = true)]
async fn a_telling_to_both_on_a_short_reading_is_said_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 3, "the lead and the book's two");
    assert_eq!(
        says(
            "this node could not read every presence, so the orchestrator named and the \
             book's cells are both to be told that 05f6, which hung up in the hold 5e551011"
        ),
        1,
        "the log says why both are told"
    );
}

// The log's reason where the book names the seat alone and the
// seat named a lead nobody answers to was reached by no test
// (council 000057).
#[tokio::test(start_paused = true)]
async fn a_seat_the_book_names_alone_that_names_a_lead_nobody_answers_to_is_said_so() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "3WRKR5");
    lists(&shared, &holdings, &[], Some("LONE01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "its last presence names an orchestrator no other session this node reads of \
             answers to and the book none but the seat itself as starter or owner of its hold"
        ),
        1,
        "the log says what it named and that the book names the seat alone"
    );
}

// The log line of a short reading is said of one alone. No test
// failed with its guard gone, so a whole reading could say it of
// every telling (council 000059).
#[tokio::test(start_paused = true)]
async fn a_telling_on_a_whole_reading_says_nothing_of_a_short_one_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    shared
        .store
        .start_here("0b17", presence("0b17", "LEAD01"), true);
    lists(&shared, &holdings, &[], Some("LEAD01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told(&shared).len(),
        1,
        "the lead, which a session answers to"
    );
    assert_eq!(
        says("could not read every presence"),
        0,
        "the log says nothing of a short reading"
    );
}

// A short reading whose lead a session the node did read answers
// to lost its one test with the notice's old words (council
// 000061). The lead alone is told, as one the node did not check.
#[tokio::test(start_paused = true)]
async fn a_lead_a_read_session_answers_to_on_a_short_reading_is_told_as_unchecked() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    shared
        .store
        .start_here("0c28", presence("0c28", "LEAD01"), true);
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.lead01"], "the lead it named, alone");
    assert!(
        said[0]
            .1
            .contains("so it did not check that a session answers to that orchestrator"),
        "it says what it left undone: {}",
        said[0].1
    );
}

// The log's line of a lead told alone was mended to say the book
// names no other cell to tell; the notice that lead reads still
// said the book names nobody else, where it names the seat itself
// (council 000061). The notice says what the log says.
#[tokio::test(start_paused = true)]
async fn a_lead_told_alone_where_the_book_names_the_seat_itself_reads_so_in_its_notice() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "3WRKR5");
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.lead01"], "the lead it named, alone");
    assert!(
        said[0].1.contains(
            "whom alone this is told: the book of starts names no other cell to tell for \
             its hold."
        ),
        "the notice says the book names no other cell to tell: {}",
        said[0].1
    );
}

// A notice says of its reader's address that the seat's own
// connection answered to it only where it did: one told to cells
// the seat never answered to says nothing of it, nor does the log.
#[tokio::test(start_paused = true)]
async fn a_notice_to_cells_the_seat_never_answered_to_says_nothing_of_its_connection() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &[], None);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the starter and the owner: {said:?}");
    for (to, text) in &said {
        assert!(
            !text.contains("own connection answered to"),
            "{to} reads nothing of the seat's connection: {text}"
        );
    }
    assert_eq!(
        says("its own connection answered to"),
        0,
        "and the log says nothing of it"
    );
}
