//! What the telling of a seat nothing said again reads of a presence
//! that names this machine itself as the one its session runs on:
//! no machine's word, whoever wrote it, so the names it lists are
//! no session's to answer to.

use super::super::presence;
use super::left_unsaid::lists;
use super::unsaid::{booked, later, told};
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
            "this is told to the starter and owner the book of starts names for its hold."
        ),
        "and the notice says whom it is told: {}",
        said[0].1
    );
}
