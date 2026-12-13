//! What the telling of a seat nothing said again left for its reader
//! to guess: who answers an orchestrator a seat names, whom a notice
//! is told beside its reader and why, and what the log says of a
//! reading of the presences that came up short.

use serde_json::json;

use super::super::presence;
use super::connects;
use super::left_unsaid::{lists, started_alone};
use super::says;
use super::unsaid::{answers, booked, hangs_up, later, presents, told};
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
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
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 1, "the lead alone");
    assert_eq!(
        says("beside the book's cells"),
        0,
        "the log names no cell of the book"
    );
    assert_eq!(
        says(
            "this node could not read every presence, so the orchestrator named is \
             unchecked and, the book naming no other cell to tell, is alone to be told that \
             05f6, which hung up in the hold 5e551011"
        ),
        1,
        "the log says the lead alone is to be told"
    );
}

// One presence that stays unread keeps every reading short, and
// nothing in the log said that a telling went to both for that
// (council 000057). The log says it at each such telling.
#[tokio::test(start_paused = true)]
async fn a_telling_to_both_on_a_short_reading_is_said_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 3, "the lead and the book's two");
    assert_eq!(
        says(
            "this node could not read every presence, so the orchestrator named is \
             unchecked and, beside the book's cells, is to be told that 05f6, which hung up \
             in the hold 5e551011"
        ),
        1,
        "the log says both are told, the orchestrator unchecked"
    );
}

// On a short reading with a book the notice gave the short reading
// as why both are told, which it no longer is, the book's cells
// being told always, and never said what a short reading does
// mean: that no session is known to answer to the orchestrator
// named (council 000064, F2). It says that, and why the book's
// cells are told, as a whole reading's does.
#[tokio::test(start_paused = true)]
async fn a_short_reading_tells_the_books_cells_the_orchestrator_went_unchecked() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 3, "the lead and the book's two: {said:?}");
    for (to, text) in &said {
        assert!(
            text.contains(
                "so is the orchestrator it named, LEAD01. This node could not read every \
                 presence, so it did not check that a session answers to that orchestrator. \
                 This is told to that orchestrator all the same and, since the book of \
                 starts is this node's own record, to the starter and owner that book names \
                 for its hold."
            ),
            "{to} reads what went unchecked, and why each is told: {text}"
        );
    }
}

// A seat that took its hold's starter's address, as a program below
// a hold may while that starter is away, had the notice tell a
// reader there whose cell was started since that it reads of its
// own earlier connection: the real starter, started again since,
// is such a reader by those words, and would pass over the hang-up
// as its own (council 000064, F16). The notice tells the
// two apart by what the seat can't shape: the hold it ran in.
#[tokio::test(start_paused = true)]
async fn a_starter_whose_address_a_session_took_can_tell_by_its_hold_it_reads_of_another() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "OAR001");
    let session = connects(&shared, &holdings, Some(500));
    let answer = session.be(presence("05f6", "OAR001"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001"], "the starter the book names");
    assert!(
        said[0].1.contains(
            "A reader at such an address whose own hold is 5e551011 on skiff reads here of \
             a connection made from its own hold, its own earlier one or that of another \
             session its hold ran, which may be another cell's; any other reader there \
             reads of a session that answered to its address, and one that can't tell its \
             own hold reads only"
        ),
        "it reads which reader it is by its own hold: {}",
        said[0].1
    );
}

// The log line of a short reading is said of one alone. No test
// failed with its guard gone, so a whole reading could say it of
// every telling (council 000059).
#[tokio::test(start_paused = true)]
async fn a_telling_on_a_whole_reading_says_nothing_of_a_short_one_in_the_log() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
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
        3,
        "the lead, which a session answers to, and the book's two"
    );
    assert_eq!(
        says("could not read every presence"),
        0,
        "the log says nothing of a short reading"
    );
}

// A short reading whose lead a session the node did read answers
// to lost its one test with the notice's old words (council
// 000061). The lead alone is told, and as one that is answered: the
// node read the session that answers to it (council 000070, F22).
#[tokio::test(start_paused = true)]
async fn a_lead_a_read_session_answers_to_on_a_short_reading_is_told_alone_as_answered() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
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
        !said[0].1.contains("did not check") && !said[0].1.contains("could not read"),
        "it says of no check left undone: {}",
        said[0].1
    );
}

// A notice says of its reader's address that the seat's own
// connection answered to it only where it did: one told to cells
// the seat never answered to says nothing of it, nor does the log.
#[tokio::test(start_paused = true)]
async fn a_notice_to_cells_the_session_never_answered_to_says_nothing_of_its_connection() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &[], None);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the starter and the owner: {said:?}");
    for (to, text) in &said {
        assert!(
            !text.contains("connection answered to"),
            "{to} reads nothing of the seat's connection: {text}"
        );
    }
    assert_eq!(
        says("its own connection answered to"),
        0,
        "and the log says nothing of it"
    );
}

// A short reading where the book names the seat itself told the
// lead alone: the seat's address was taken out of the book's cells
// as its own (council 000062). The book is the node's own record
// and a seat's name is its session's word, so that cell is told
// beside the lead, and the log says both are.
#[tokio::test(start_paused = true)]
async fn a_short_reading_where_the_book_names_the_session_tells_the_lead_and_that_cell() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "3WRKR5");
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let mut to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    to.sort_unstable();
    assert_eq!(to, ["peer.3wrkr5", "peer.lead01"], "the cell and the lead");
    assert_eq!(
        says(
            "the orchestrator named is unchecked and, beside the book's cells, is to be told \
             that 05f6"
        ),
        1,
        "the log says both are told, the orchestrator unchecked"
    );
}

// A seat the book names alone that named a lead nobody answers to
// was told to nobody (council 000057). The cell the book names is
// told, its notice naming the lead passed over and saying that the
// seat's own connection answered to the address it is read at.
#[tokio::test(start_paused = true)]
async fn a_session_the_book_names_alone_that_names_a_lead_nobody_answers_to_is_told_there() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "3WRKR5");
    lists(&shared, &holdings, &[], Some("LONE01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.3wrkr5"], "the cell the book names");
    assert!(
        said[0].1.contains(
            "It named an orchestrator, LONE01, that no other session this node reads of \
             answers to, so this is told to the starter and owner the book of starts names \
             for its hold."
        ),
        "the notice names the lead passed over: {}",
        said[0].1
    );
    assert!(
        said[0]
            .1
            .contains("By the session's own word its connection answered to 3WRKR5."),
        "and says whose address it is read at: {}",
        said[0].1
    );
}

// The notice says so of each address the seat's connection answered
// to, a later one of its presence as its first: a starter the seat
// listed second read nothing of it.
#[tokio::test(start_paused = true)]
async fn a_notice_names_a_cell_told_that_the_session_listed_after_its_first_address() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let mut listed = presence("05f6", "3WRKR5");
    listed["addresses"] = json!(["3WRKR5", "OAR001"]);
    let answer = session.be(listed);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the starter and the owner: {said:?}");
    assert!(
        said[0]
            .1
            .contains("By the session's own word its connection answered to OAR001."),
        "the notice says whose address the starter's is: {}",
        said[0].1
    );
}

// And of the first address its connection took, which a later
// presence of the seat no longer lists: a seat that connected as
// its hold's starter and then took another address had that
// starter told of nothing.
#[tokio::test(start_paused = true)]
async fn a_notice_names_a_cell_told_that_was_the_first_address_the_session_took() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "OAR001");
    let session = connects(&shared, &holdings, Some(500));
    let answer = session.be(presence("05f6", "OAR001"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let answer = session.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present again: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001"], "the starter the book names");
    assert!(
        said[0]
            .1
            .contains("By the session's own word its connection answered to OAR001."),
        "the notice says whose address the starter's was: {}",
        said[0].1
    );
}

// What a seat's connection answered to is read off its connection,
// never off the presence the store holds, which is said past the
// node: a starter the stored presence lists and the connection
// never answered to reads nothing of that connection (council
// 000063).
#[tokio::test(start_paused = true)]
async fn a_notice_says_nothing_of_a_name_the_stored_presence_alone_lists() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &["OAR001"], None);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the starter and the owner: {said:?}");
    for (to, text) in &said {
        assert!(
            !text.contains("connection answered to"),
            "{to} reads nothing of the seat's connection: {text}"
        );
    }
    assert_eq!(
        says("its own connection answered to"),
        0,
        "and the log says nothing of it"
    );
}

// The log's reason whole where a seat names itself as its
// orchestrator and the book names nobody for its hold: the test
// that read it whole went with the rule it held (council 000063).
#[tokio::test(start_paused = true)]
async fn a_session_that_names_itself_where_the_book_names_nobody_is_said_so_whole() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    lists(&shared, &holdings, &[], Some("3WRKR5"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "nobody is told that 05f6, which hung up in the hold 5e551011, was not said \
             again there: its last presence names no orchestrator but itself and the book \
             no starter or owner of its hold"
        ),
        1,
        "and the log says why, whole"
    );
}

// That a seat's connection answered to an address is the session's
// word, and the notice said on it alone that it was "not about
// another cell": a starter whose address a seat took read that the
// notice was about itself (council 000063). The notice says whose
// word it is and reads true for either reader, of two cells as of
// one.
#[tokio::test(start_paused = true)]
async fn a_notice_says_on_whose_word_a_session_answered_to_the_cells_it_is_told() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let mut listed = presence("05f6", "3WRKR5");
    listed["addresses"] = json!(["3WRKR5", "OAR001", "OWN001"]);
    let answer = session.be(listed);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the starter and the owner: {said:?}");
    for (to, text) in &said {
        assert!(
            text.contains(
                "By the session's own word its connection answered to OAR001, OWN001. A \
                 reader at such an address whose own hold is 5e551011 on skiff reads here \
                 of a connection made from its own hold, its own earlier one or that of \
                 another session its hold ran, which may be another cell's; any other \
                 reader there reads of a session that answered to its address, and one \
                 that can't tell its own hold reads only that a session, which may be its \
                 own earlier one, answered to its address. A reader there reads its own \
                 hold in `MYCELIUM_HELD`. One left none there and named a worker socket \
                 in `MYCELIUM_WORKER_SOCKET`, as a room's session is, since a fence \
                 passes it no hold, reads it as the id of the record `mycelium holds` \
                 prints first; where that command says `the hold this runs in wasn't \
                 read of its node`, which it says on its error output and still ends \
                 well, any record it prints may be another hold's, and that reader can't \
                 tell its own. One left neither was told of no hold and can't tell \
                 its own either."
            ),
            "{to} reads whose word it is, and what it reads of: {text}"
        );
    }
}

// A lead told alone, which another session answers to, read that
// the notice was not about another cell where the seat had listed
// the lead's address, and the log said more than it knew of who
// may read it (council 000063). The lead reads of a session that answered to
// its address, and the log says whose word that is.
#[tokio::test(start_paused = true)]
async fn a_lead_a_seat_listed_reads_of_a_session_that_answered_to_its_address() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    let session = connects(&shared, &holdings, Some(500));
    let mut listed = presence("05f6", "3WRKR5");
    listed["addresses"] = json!(["3WRKR5", "LEAD01"]);
    listed["orchestratedBy"] = json!("LEAD01");
    let answer = session.be(listed);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    answers(&shared, "LEAD01");
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.lead01"], "the lead alone");
    assert!(
        said[0]
            .1
            .contains("any other reader there reads of a session that answered to its address,"),
        "the lead reads what it is to it: {}",
        said[0].1
    );
    assert_eq!(
        says(
            "of the cells to be told that 05f6, which hung up in the hold 5e551011, was not \
             said again there, its own connection answered to LEAD01, by the session's word"
        ),
        1,
        "and the log says whose word it is"
    );
}

// An orchestrator that started its worker is both the lead that
// worker names and its hold's starter by the book, the commonest
// shape in a room, and no test told of such a seat (council 000064,
// F3): the starter is told once, not twice, the owner beside it,
// and each reads the starter named as the orchestrator.
#[tokio::test(start_paused = true)]
async fn a_lead_that_is_the_books_own_starter_is_told_once_and_the_owner_beside_it() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("OAR001"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.oar001", "peer.own001"],
        "the starter once, and the owner"
    );
    for (to, text) in &said {
        assert!(
            text.contains(
                "so is the orchestrator it named, OAR001. This is told to that orchestrator \
                 and, since the book of starts is this node's own record, to the starter"
            ),
            "{to} reads who is told and why: {text}"
        );
    }
}

// On a whole reading the orchestrator a seat named was told alone
// where another session answers to it, so a seat that named any
// living session as its orchestrator kept its hold's starter and
// owner from hearing that it hung up (council 000063). The
// orchestrator is the session's word and the book is the node's own
// record: the book's cells are told always, the orchestrator beside
// them, and the notice says who is told and why.
#[tokio::test(start_paused = true)]
async fn a_lead_a_session_answers_to_is_told_beside_the_books_starter_and_owner() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.oar001", "peer.own001"],
        "the lead, and the starter and owner beside it"
    );
    for (to, text) in &said {
        assert!(
            text.contains(
                "so is the orchestrator it named, LEAD01. This is told to that orchestrator \
                 and, since the book of starts is this node's own record, to the starter \
                 and owner that book names for its hold."
            ),
            "{to} reads who is told and why: {text}"
        );
    }
}

// A finding a pace held back is told as it was written, to the
// book's cell beside the lead, so it says of a cell the seat's
// connection answered to what one told at once says (council
// 000063).
#[tokio::test(start_paused = true)]
async fn a_finding_held_back_still_says_what_its_sessions_connection_answered_to() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "OAR001");
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "OAR001", "LEAD02"));
    later(1).await;
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    later(4).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.lead02", "peer.oar001", "peer.oar001"],
        "one at once and one held back, each to its lead and the starter"
    );
    // Each by its own session, whatever order their words sort in.
    let of = |session: &str| -> &str {
        let its = format!("its session is {session}");
        let found = (said.iter()).find(|(to, text)| to == "peer.oar001" && text.contains(&its));
        found.map_or("", |(_, text)| text.as_str())
    };
    let first = of("05f6");
    assert!(
        !first.is_empty() && !first.contains("connection answered to"),
        "the first seat never answered to its starter: {first}"
    );
    let held = of("06a7");
    for part in [
        "connection answered to OAR001",
        "\nThis node held this back from 20",
    ] {
        assert!(held.contains(part), "it says {part:?}: {held}");
    }
}

// Council 000070 (F4, F7, F9 and F20): on a short reading where the
// orchestrator a seat named is the only cell the book names for its
// hold, one cell is told, and the log and the notice said two
// were, the orchestrator and the book's. The book names no other
// cell to tell, which both now say.
#[tokio::test(start_paused = true)]
async fn a_lead_that_is_the_books_only_cell_is_told_alone_on_a_short_reading() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "LEAD01");
    short(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.lead01"], "the one cell, once");
    assert!(
        said[0].1.contains(
            "whom alone this is told: the book of starts, this node's own record, names \
             LEAD01 alone for its hold, as its starter or owner,"
        ),
        "the notice says it is told alone, and by the book too: {}",
        said[0].1
    );
    assert_eq!(
        (
            says("the book naming no other cell to tell, is alone to be told"),
            says("beside the book's cells")
        ),
        (1, 0),
        "and so does the log"
    );
}

// Council 000070 (F22): one presence that stays unread keeps every
// reading short, and each notice and log line then said the
// orchestrator named went unchecked, though a session the node did
// read answers to it. Such an orchestrator is answered, whatever
// else went unread.
#[tokio::test(start_paused = true)]
async fn a_lead_a_session_read_answers_to_is_checked_though_the_reading_is_short() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_presences(&["01b2"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 3, "the lead and the book's two: {said:?}");
    for (to, text) in &said {
        assert!(
            text.contains("orchestrator it named, LEAD01. This is told to that orchestrator and,")
                && !text.contains("could not read every presence"),
            "{to} reads of no check left undone: {text}"
        );
    }
    assert_eq!(says("unchecked"), 0, "and the log says none was");
}

// Council 000080 (F1, F9 and F15): where the orchestrator a seat
// named is the only cell the book names for its hold, the notice
// gave the session's word as its one ground, so the reader that is
// its hold's starter by the node's own record could not tell that
// from an orchestrator the book never heard of. One cell is told,
// once, and the notice says the book names it too.
#[tokio::test(start_paused = true)]
async fn a_lead_that_is_the_books_only_cell_is_told_the_book_names_it_too() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(room.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "LEAD01");
    hangs_up(&shared, &holdings, Some("LEAD01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.lead01"], "the one cell, once");
    assert!(
        said[0].1.contains(
            "and so is the orchestrator it named, LEAD01, whom this is told; the book of \
             starts, this node's own record, names LEAD01 for its hold too,"
        ),
        "the notice says both its grounds: {}",
        said[0].1
    );
}

// Council 000082 (F12 and F14): where the book names the
// orchestrator alone, the notice said the book names "that
// address", and the one address it had named by then was the
// seat's own, so it read as the node's record vouching for a name
// the session took. The notice names the orchestrator, on a whole
// reading as on a short one, and says what the book's word rests
// on: the word of whoever asked for the start, a session or the
// person, or what a carry of its session kept (000085).
#[tokio::test(start_paused = true)]
async fn a_notice_names_the_orchestrator_the_book_names_and_what_the_book_rests_on() {
    for cut in [false, true] {
        let room = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(room.path(), None);
        let holdings = Holdings::default();
        started_alone(&shared, "LEAD01");
        if cut {
            short(&shared, &holdings);
        } else {
            hangs_up(&shared, &holdings, Some("LEAD01"));
        }
        later(5).await;
        holdings.let_go_ended(&shared);
        let said = told(&shared);
        assert_eq!(said.len(), 1, "the one cell, once: {said:?}");
        let text = &said[0].1;
        assert!(
            !text.contains("that address") && text.contains("record, names LEAD01 "),
            "the book's cell is named, cut short or not ({cut}): {text}"
        );
        assert!(
            text.contains(
                "as its starter or owner, on the word of whoever asked for its start, a \
                 session or the person, or on what a carry of its session kept."
            ),
            "and what the book rests on is said ({cut}): {text}"
        );
    }
}
