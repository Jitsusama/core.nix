//! What the telling of a session nothing said again said untruly or to the
//! session itself: the log's reason where a session this node can't read is
//! told to nobody, a session that names its own id as its orchestrator, an
//! unread session the book names as its own hold's starter, one the book
//! names alone, one that names an address past those its connection keeps,
//! one whose presence lists names that other sessions answer to, one that
//! names a lead no session answers to, and one read while the reading of
//! the presences is short. Last, each half of whose names are a session's
//! own that nothing else held.

use serde_json::json;

use super::connects;
use super::grounds;
use super::on_own_quest as presence;
use super::says;
use super::unsaid::{answers, booked, hangs_up, later, told, told_to};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::node::worker::holding::Holding;
use crate::store::memory::Memory;

// A seat still unread at ten minutes is told by the book, and where
// the book names nobody for its hold the log said its last presence
// named no orchestrator but itself, which the node could not know of
// a presence it never read (council 000052). The log says that the
// node can't read it.
#[tokio::test(start_paused = true)]
async fn an_unread_session_the_book_names_nobody_for_is_said_so_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_presences(&["05f6"]);
    later(10).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    let of = "05f6, which hung up in the hold 5e551011, was not said again there";
    assert_eq!(
        says(&format!(
            "nobody is told that {of}: this node can't read its last presence and the \
             book names no starter or owner of its hold"
        )),
        1,
        "and the log says why, as it is"
    );
    assert_eq!(
        says("its last presence names no orchestrator but itself"),
        0,
        "not what it could not have read"
    );
}

// A session's id reads as an address where it is short and plain,
// and is a name its session is reached by. One that named its own
// id as its orchestrator was told of itself (council 000052). It
// falls to the book, as one that names an address of its own does.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_its_own_id_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["orchestratedBy"] = json!("05F6");
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "its hold's starter and owner, and not itself"
    );
}

/// Has the book of `shared` say `starter` started what is held here
/// as 5e551011, for no owner.
pub(super) fn started_alone(shared: &Shared<Memory>, starter: &str) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": starter});
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "5e551011".to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

// A connection keeps 64 of the addresses its presence lists, and
// a seat's own names were taken from it in place of the presence
// read, not beside it: one that listed more and named its 65th as
// its orchestrator was told there, where nothing hears, and its
// hold's starter and owner were not (council 000053). No further
// address is its own now, and none is its lead that no other
// session answers to. Of 130 the 65th is let go whether the first
// 64 are kept, as they were until 11 December 2026, or the first
// and of the rest those listed last, as now.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_its_65th_address_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    let listed: Vec<String> = (1..=130).map(|nth| format!("ADDR{nth:02}")).collect();
    said["addresses"] = json!(listed);
    said["orchestratedBy"] = json!("ADDR65");
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "its hold's starter and owner, and no address of its own"
    );
}

// A presence the store reads that lists no address reads as no
// session's, and what it named is not known: the log says the node
// can't read it, as of one the store reads none of, and its lead is
// not told (council 000055).
#[tokio::test(start_paused = true)]
async fn a_session_whose_presence_lists_no_address_is_said_as_unread_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["addresses"] = json!([]);
    said["orchestratedBy"] = json!("LEAD01");
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "this node can't read its last presence and the book names no starter or \
             owner of its hold"
        ),
        1,
        "and the log says it is unread"
    );
}

/// Has session 05f6 present as 3WRKR5, naming `lead` as its
/// orchestrator, if any, and hang up in hold 5e551011, and then has
/// its presence written again, past the node, as one listing each
/// of `more` beside: a worker the node would not let present so,
/// where another session is one of them.
pub(super) fn lists(
    shared: &Shared<Memory>,
    holdings: &Holdings,
    more: &[&str],
    lead: Option<&str>,
) {
    let session = connects(shared, holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    if let Some(lead) = lead {
        said["orchestratedBy"] = json!(lead);
    }
    let answer = session.be(said.clone());
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    let listed: Vec<&str> = ["3WRKR5"].into_iter().chain(more.iter().copied()).collect();
    said["addresses"] = json!(listed);
    shared.store.start_here("05f6", said, true);
}

// A presence is its writer's word. One that listed its lead among
// its addresses made that lead one of the seat's own names, and
// nobody was told what it left unsaid (council 000055). A name
// another session here answers to is not the seat's own.
#[tokio::test(start_paused = true)]
async fn a_session_that_lists_its_lead_as_an_address_of_its_own_is_told_of_to_that_lead() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    shared
        .store
        .start_here("0b17", presence("0b17", "LEAD01"), true);
    lists(&shared, &holdings, &["LEAD01"], Some("LEAD01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01"],
        "the lead it named, which another session answers to"
    );
}

// The same of the book: a presence that listed its hold's starter
// and owner had the log say the book named none but the seat
// itself, and neither was told (council 000055). One answers here,
// the other on another machine.
#[tokio::test(start_paused = true)]
async fn a_session_that_lists_its_holds_starter_and_owner_is_told_of_to_them() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    shared
        .store
        .start_here("0c28", presence("0c28", "OAR001"), false);
    shared
        .store
        .start_elsewhere("0d39", "tern", presence("0d39", "OWN001"));
    lists(&shared, &holdings, &["OAR001", "OWN001"], None);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "its hold's starter and owner, which other sessions answer to"
    );
}

// A name no other session answers to was the seat's own on its
// presence's word alone, so a seat that listed its hold's starter,
// where no presence of that starter was read, silenced the telling
// and the log counted it (councils 000055 to 000057). What a
// presence lists makes no cell of the book the seat's own: the
// cell is told, at worst the seat of itself by a late address.
#[tokio::test(start_paused = true)]
async fn a_cell_of_the_book_its_presence_alone_lists_is_still_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "2WRKR6");
    lists(&shared, &holdings, &["2WRKR6", "2WRKR7"], None);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.2wrkr6"],
        "the starter the book names, which its presence alone calls its own"
    );
}

// What a presence named is known only of one that reads as a
// session's. One that named an orchestrator reading as no address
// was said to name none but itself (council 000055).
#[tokio::test(start_paused = true)]
async fn a_session_that_names_what_reads_as_no_address_is_said_so_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    lists(&shared, &holdings, &[], Some("not an address"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "its last presence names an orchestrator that reads as no address and the \
             book no starter or owner of its hold"
        ),
        1,
        "and the log says what it named"
    );
}

// A seat's id and the first address its connection took are its own
// whoever else lists them: a presence elsewhere that lists both
// takes neither from it, and one that names either as its
// orchestrator is told by the book, never of itself (council
// 000056).
#[tokio::test(start_paused = true)]
async fn a_session_whose_id_and_first_address_another_lists_is_still_told_by_the_book() {
    for own in ["3wrkr5", "05f6"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        let holdings = Holdings::default();
        booked(&shared);
        hangs_up(&shared, &holdings, Some(own));
        let mut twin = presence("0e4a", "TWIN01");
        twin["addresses"] = json!(["TWIN01", "3WRKR5", "05F6"]);
        shared.store.start_elsewhere("0e4a", "tern", twin);
        later(5).await;
        holdings.let_go_ended(&shared);
        assert_eq!(
            told_to(&shared),
            ["peer.oar001", "peer.own001"],
            "never of itself, named as {own}"
        );
    }
}

// A presence that named as its orchestrator a well-formed address
// no session answers to was told there, where nothing hears, and
// the book was never asked (the risk reader's row on #1929). The
// lead it names is told only where another session answers to it,
// and such a one is told by the book.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_a_lead_no_session_answers_to_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    lists(&shared, &holdings, &[], Some("LONE01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "by the book");
    assert!(
        grounds().contains(
            "this is told to the starter and owner the book of starts names for its hold."
        ),
        "and the log says whom it is told: {}",
        grounds()
    );
}

// And where the book names nobody for its hold, the log says what
// it named and why that cell is not told.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_a_lead_no_session_answers_to_is_said_so_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    lists(&shared, &holdings, &[], Some("LONE01"));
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

// A lead left out as the seat's own on its presence's word alone
// was logged as a seat that names no orchestrator but itself, so a
// list made to silence the telling read as a seat with no lead
// (council 000056). The log says it named one nobody else answers
// to.
#[tokio::test(start_paused = true)]
async fn a_lead_its_presence_alone_lists_is_said_as_one_no_other_session_answers_to() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    lists(&shared, &holdings, &["LEAD01"], Some("LEAD01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "nobody is told: {said:?}");
    assert_eq!(
        says(
            "its last presence names an orchestrator no other session this node reads of \
             answers to"
        ),
        1,
        "the log says what it named"
    );
    assert_eq!(
        says("its last presence names no orchestrator but itself"),
        0,
        "not that it named none"
    );
}

// A reading that came up short says who answers to a name only of
// the sessions it read. A name absent from one was taken as nobody
// else's, so a listed lead whose presence went unread was the seat's own again
// and the telling was spent on the book alone, or on nobody
// (council 000056). Short, no name past its id and first address
// is the seat's own, and its lead and the book's cells are both
// told, the notice saying why.
#[tokio::test(start_paused = true)]
async fn a_session_that_lists_its_lead_is_told_of_to_lead_and_book_where_the_reading_is_short() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    shared
        .store
        .start_here("0b17", presence("0b17", "LEAD01"), true);
    lists(&shared, &holdings, &["LEAD01"], Some("LEAD01"));
    shared.store.refuse_presences(&["0b17"]);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.oar001", "peer.own001"],
        "the lead it named and the book's cells"
    );
    assert!(
        grounds().contains(
            "and so is the orchestrator it named, LEAD01. This node could not read every \
             presence, so it did not check that a session answers to that orchestrator. \
             This is told to that orchestrator all the same and, since the book of starts \
             is this node's own record, to the starter and owner that book names for its \
             hold."
        ),
        "and the log says what went unchecked: {}",
        grounds()
    );
}

// A session answers to its id as to its addresses. A presence
// that listed another session's id as an address of its own, and
// named it as its orchestrator, made that id the seat's own, since
// only the addresses another's presence lists were counted
// (council 000056). The id of a session the store reads is that
// session's.
#[tokio::test(start_paused = true)]
async fn a_session_that_lists_its_leads_sessions_id_is_told_of_to_that_lead() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    shared
        .store
        .start_here("0b17", presence("0b17", "LEAD01"), true);
    lists(&shared, &holdings, &["0B17"], Some("0b17"));
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.0b17"],
        "the lead it named by its session's id"
    );
}

// What a presence lists is heeded only of one that reads as a
// session's. One that read as none and listed its hold's starter
// made that starter the seat's own, and nobody was told (council
// 000056). The starter is told, in a notice that says the node
// can't read the presence.
#[tokio::test(start_paused = true)]
async fn what_a_presence_that_reads_as_no_sessions_lists_is_not_the_sessions_own() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "2WRKR6");
    hangs_up(&shared, &holdings, None);
    let mut said = presence("05f6", "3WRKR5");
    said["addresses"] = json!(["3WRKR5", "2WRKR6"]);
    said["at"] = json!(7);
    shared.store.start_here("05f6", said, true);
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.2wrkr6"], "the starter the book names");
    let (_, text) = said.first().expect("the starter is told");
    assert!(
        text.starts_with("A session on skiff is not presenting: "),
        "in a notice that names it by no address, its presence unread: {text}"
    );
}

/// Has another connection to the node hold `session`, which answers
/// to `address` there, with no presence of it in the store.
fn connected(holdings: &Holdings, session: &str, address: &str) {
    let pid = i32::try_from(std::process::id()).expect("a process's number");
    let id = holdings.open((pid, Some(501)));
    let holding = Holding {
        session: session.to_owned(),
        names: vec![address.to_owned(), session.to_owned()],
        first: Some(address.to_owned()),
        quest: None,
        groups: Vec::new(),
    };
    holdings.restore(id, Some(holding));
}

// Another session answers to a name by a connection to this node
// as by a presence the store reads. Nothing held the first: every
// test of the rule knew the other session by a stored presence
// (council 000056).
#[tokio::test(start_paused = true)]
async fn a_lead_another_connection_alone_answers_to_is_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    connected(&holdings, "0b17", "LEAD01");
    lists(&shared, &holdings, &["LEAD01"], Some("LEAD01"));
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01"],
        "the lead it listed, which a connection here answers to"
    );
}

/// Has session 05f6 present as 3WRKR5 and ALT002 and hang up in
/// hold 5e551011, and then has its presence written again, past the
/// node, as one that lists 3WRKR5 alone.
fn answered_more(shared: &Shared<Memory>, holdings: &Holdings) {
    let session = connects(shared, holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["addresses"] = json!(["3WRKR5", "ALT002"]);
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    shared
        .store
        .start_here("05f6", presence("05f6", "3WRKR5"), true);
}

// The first address is the one its connection took, not the first
// its presence lists now: a presence written again with its lead
// first makes that lead no name of the session's.
#[tokio::test(start_paused = true)]
async fn a_session_whose_presence_lists_its_lead_first_is_told_of_to_that_lead() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let mut said = presence("05f6", "LEAD01");
    said["addresses"] = json!(["LEAD01", "3WRKR5"]);
    said["orchestratedBy"] = json!("LEAD01");
    shared.store.start_here("05f6", said, true);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01"],
        "the lead, which a session on another machine answers to"
    );
}

// A name its connection answered to past the first is the
// session's word as what its presence lists is: the node lets a
// session present by any name nobody holds, so one that presented
// as its hold's starter too took that starter as its own, and
// nobody was told (council 000060). The starter is told: at worst
// the seat of itself, by a late address.
#[tokio::test(start_paused = true)]
async fn a_cell_of_the_book_its_connection_answered_to_later_is_still_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "ALT002");
    answered_more(&shared, &holdings);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.alt002"],
        "the starter the book names, which the seat's connection answered to as well"
    );
}

// The plain case had no test: a seat whose connection and presence
// both say its hold's starter beside its own address, with nothing
// written past the node (council 000061). The starter is told.
#[tokio::test(start_paused = true)]
async fn a_cell_of_the_book_its_connection_and_presence_both_say_is_still_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "ALT002");
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["addresses"] = json!(["3WRKR5", "ALT002"]);
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.alt002"],
        "the starter the book names, which the seat says it is too"
    );
}

// A seat that names a further name of its own connection as its
// orchestrator names one no other session answers to, and the
// book's cells read that in their notice. No test read it (council
// 000061).
#[tokio::test(start_paused = true)]
async fn a_later_name_of_its_own_that_a_session_names_as_its_lead_is_said_as_unanswered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["addresses"] = json!(["3WRKR5", "ALT002"]);
    said["orchestratedBy"] = json!("ALT002");
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "the starter and the owner: {said:?}");
    assert!(
        grounds().contains(
            "It named an orchestrator, ALT002, that no other session this node reads of \
             answers to, so this is told to the starter and owner the book of starts names \
             for its hold."
        ),
        "the log names the lead passed over: {}",
        grounds()
    );
}

// A seat's first address was read off the presence its connection
// said last, not the first it took: one that said itself again
// with its hold's starter listed first took that starter as its
// own, and nobody was told (council 000061). The first address a
// connection took stays its first through each presence after.
#[tokio::test(start_paused = true)]
async fn a_session_that_says_itself_again_with_its_starter_first_has_that_starter_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "ALT002");
    let session = connects(&shared, &holdings, Some(500));
    let answer = session.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let mut said = presence("05f6", "ALT002");
    said["addresses"] = json!(["ALT002", "3WRKR5"]);
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present again: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.alt002"],
        "the starter the book names, which the seat listed first as it said itself again"
    );
}

// The same of its lead: a seat that said itself again with its
// lead listed first made that lead its own, and the lead, which
// another session answers to, was passed over (council 000061).
#[tokio::test(start_paused = true)]
async fn a_lead_a_session_lists_first_as_it_says_itself_again_is_still_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let session = connects(&shared, &holdings, Some(500));
    let answer = session.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    let mut said = presence("05f6", "LEAD01");
    said["addresses"] = json!(["LEAD01", "3WRKR5"]);
    said["orchestratedBy"] = json!("LEAD01");
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present again: {answer:?}");
    session.leave();
    answers(&shared, "LEAD01");
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.lead01"],
        "the lead, which a session on another machine answers to"
    );
}

// Where the book names the seat itself as its hold's starter,
// nobody was told, and the log said the book named none but the
// seat (council 000053). A seat's name is its session's word and
// the book is the node's own record, so a name could silence a
// starter (councils 000060 to 000062). The cell the book names is
// told whatever the seat calls itself; the notice and the log say
// that the seat's own connection answered to it.
#[tokio::test(start_paused = true)]
async fn a_session_the_book_names_as_its_own_starter_is_told_of_at_that_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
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
    assert_eq!(to, ["peer.oar001"], "the cell the book names");
    assert!(
        grounds().contains("By the session's own word its connection answered to OAR001."),
        "the log says whose address it is read at: {}",
        grounds()
    );
    assert_eq!(
        says(
            "of the cells to be told that 05f6, which hung up in the hold 5e551011, was not \
             said again there, its own connection answered to OAR001, by the session's \
             word"
        ),
        1,
        "and the log says whose word that is"
    );
}

// The first address a connection took is its session's word too:
// a session that connected under its hold's starter's address, first of
// two, was that starter to this node, and nobody was told. The starter is
// told.
#[tokio::test(start_paused = true)]
async fn a_session_that_connects_under_its_starters_address_first_has_that_starter_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    started_alone(&shared, "ALT002");
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "ALT002");
    said["addresses"] = json!(["ALT002", "3WRKR5"]);
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.alt002"],
        "the starter the book names, though the seat connected under its address"
    );
}

// What a session answers to is kept with its connection, which stands
// through a reading that comes up short. An unread session the book names
// as its own hold's starter was told to the owner alone, by the first
// address its connection took. That address is its session's word, so the
// starter is told beside the owner.
#[tokio::test(start_paused = true)]
async fn an_unread_session_the_book_names_as_its_own_starter_has_both_its_cells_told() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let answer = session.be(presence("05f6", "OAR001"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    shared.store.refuse_presences(&["05f6"]);
    later(10).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "the starter too, whatever the seat called itself"
    );
}
