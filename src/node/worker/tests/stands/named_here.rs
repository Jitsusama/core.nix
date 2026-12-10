//! What the telling of a seat nothing said again reads of a presence
//! that names this machine itself as the one its session runs on:
//! no machine's word, whoever wrote it, so the names it lists are
//! no session's to answer to, nor is its id; where the book names
//! nobody the log alone is told; and the same file under another
//! machine's name is read as that machine's word, as before.

use super::super::presence;
use super::left_unsaid::lists;
use super::says;
use super::unsaid::{booked, later, told, told_to};
use crate::node::worker::Holdings;

// A presence that names this machine itself as where its session
// runs is no machine's word: no link's far end goes by this
// machine's name, and none of this machine's sessions writes a
// machine into its own, so the listing of sessions gives it no word
// of its body. The telling of a seat read the store's own body of
// it all the same, so a name only such a file lists counted as one
// another session answers to, and a seat that named it as its lead
// was told of there, where nothing hears, the book's cells told
// only beside it (our council's row on the change that empties
// such a listing, 10 December 2026). It is passed over: the lead is
// one no session answers to, and the book is told alone.
#[tokio::test(start_paused = true)]
async fn a_lead_only_a_presence_that_names_this_machine_lists_is_told_by_the_book() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &[], Some("LONE01"));
    let said = presence("1eadlone01", "LONE01");
    (shared.store).start_elsewhere("1eadlone01", &shared.machine, said);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.oar001", "peer.own001"],
        "by the book alone, the name such a file lists answered by nobody"
    );
    assert!(
        said[0].1.contains(
            "It named an orchestrator, LONE01, that no other session this node reads of \
             answers to, so this is told to the starter and owner the book of starts names \
             for its hold."
        ),
        "and the notice says the lead it named is answered by nobody, and whom it is \
         told: {}",
        said[0].1
    );
}

// The id of such a presence is passed over with the names it
// lists: a seat that names that id as its lead named one no
// session answers to.
#[tokio::test(start_paused = true)]
async fn a_lead_named_by_the_id_of_a_presence_that_names_this_machine_is_told_by_the_book() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &[], Some("1eadlone01"));
    let said = presence("1eadlone01", "LONE01");
    (shared.store).start_elsewhere("1eadlone01", &shared.machine, said);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "by the book alone, the id of such a file answered by nobody"
    );
}

// Where the book names nobody for the hold either, nobody is told:
// the log says what the seat named and why that cell is not told.
#[tokio::test(start_paused = true)]
async fn a_lead_only_such_a_presence_lists_with_no_book_is_said_in_the_log_alone() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    lists(&shared, &holdings, &[], Some("LONE01"));
    let said = presence("1eadlone01", "LONE01");
    (shared.store).start_elsewhere("1eadlone01", &shared.machine, said);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "its last presence names an orchestrator no other session this node reads of \
             answers to and the book no starter or owner of its hold"
        ),
        1,
        "and the log says so"
    );
}

// The same file under another machine's name is that machine's
// word, as a link carries it: its names are ones a session answers
// to, so the lead is told beside the book.
#[tokio::test(start_paused = true)]
async fn a_lead_a_presence_that_names_another_machine_lists_is_told_beside_the_book() {
    let room = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::room(room.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &[], Some("LONE01"));
    let said = presence("1eadlone01", "LONE01");
    (shared.store).start_elsewhere("1eadlone01", "tern", said);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lone01", "peer.oar001", "peer.own001"],
        "the lead such a file lists, and the book's two"
    );
}
