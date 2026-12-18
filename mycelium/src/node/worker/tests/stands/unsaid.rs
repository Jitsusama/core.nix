//! A session whose program hung up and that nothing in its hold said
//! again, told once to its hold's starter and owner by the book and,
//! beside them, to the orchestrator its last presence names, or in
//! the log alone. Told once it has stood 45 seconds in a hold
//! that lives, and at once where another session presents in its
//! hold or its hold parks with no word of a park.

use std::fs;
use std::time::Duration;

use serde_json::json;

use super::kept::{parks, rests, said_as};
use super::{connects, on_own_quest as presence, says, stands};
use crate::node::Shared;
use crate::node::worker::{Holdings, Present};
use crate::store::Store as _;
use crate::store::memory::Memory;

/// What the node of `shared` told of sessions not said again: the group
/// each finding went to, and its words.
pub(super) fn told(shared: &Shared<Memory>) -> Vec<(String, String)> {
    told_saying(shared, &["hung up at", "is not presenting"])
}

/// Each finding the node of `shared` told that says one of `words`.
pub(super) fn told_saying(shared: &Shared<Memory>, words: &[&str]) -> Vec<(String, String)> {
    let store = &shared.store;
    let mut told: Vec<(String, String)> = (store.message_ids(0).iter())
        .filter_map(|id| store.message(id))
        .filter_map(|body| crate::mesh::message(&body))
        .filter(|told| words.iter().any(|word| told.text.contains(word)))
        .map(|told| {
            let to: Vec<&str> = told
                .groups
                .iter()
                .map(crate::group::Group::as_str)
                .collect();
            (to.join(" "), told.text)
        })
        .collect();
    told.sort();
    told
}

/// Has a session on tern answer to `address`, by a presence the
/// store holds of it.
pub(super) fn answers(shared: &Shared<Memory>, address: &str) {
    let session = format!("1ead{}", address.to_ascii_lowercase());
    let said = presence(&session, &address.to_ascii_uppercase());
    shared.store.start_elsewhere(&session, "tern", said);
}

/// Has session 05f6, which says `lead` orchestrates it, if any,
/// present in hold 5e551011 and hang up while that hold lives. A
/// `lead` that is an address and not the session's own is one a
/// session on tern answers to ([`answers`]).
pub(super) fn hangs_up(shared: &Shared<Memory>, holdings: &Holdings, lead: Option<&str>) {
    let session = connects(shared, holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["title"] = json!("Mend the \"gate\"");
    if let Some(lead) = lead {
        said["orchestratedBy"] = json!(lead);
    }
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    let own = |lead: &str| ["3WRKR5", "05F6"].contains(&lead.to_ascii_uppercase().as_str());
    if let Some(lead) = lead.filter(|lead| crate::forage::is_address(lead) && !own(lead)) {
        answers(shared, lead);
    }
}

/// Has the book of `shared` say OAR001 started what is held here as
/// 5e551011, for the owner OWN001.
pub(super) fn booked(shared: &Shared<Memory>) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                      "owner": "OWN001"});
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "5e551011".to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

/// Lets `minutes` pass on the node's clock.
pub(super) async fn later(minutes: u64) {
    tokio::time::advance(Duration::from_secs(minutes * 60)).await;
}

// A start made again that finds no record of its session sits at a
// prompt, and the node keeps the earlier presence standing, as it
// does through any start-again, so no cell learns of it unless the
// node says so. A start made again says itself within moments, so
// one that has stood 45 seconds with its hold living is told to
// the orchestrator its last presence names, once, at a look the
// node makes, and nothing is let go, woken or
// started by it. A lead told alone would let a session choose by a
// name who hears, so the starter and owner the book names are told
// beside it.
#[tokio::test(start_paused = true)]
async fn a_session_nothing_says_again_in_its_living_hold_is_told_to_its_lead_and_book_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("lead01"));
    holdings.let_go_ended(&shared);
    tokio::time::advance(Duration::from_secs(44)).await;
    holdings.let_go_ended(&shared);
    let early = told(&shared);
    assert!(
        early.is_empty(),
        "a start made again has a second yet: {early:?}"
    );

    tokio::time::advance(Duration::from_secs(1)).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.oar001", "peer.own001"],
        "its lead is told, and its hold's starter and owner"
    );
    let (to, text) = &said[0];
    assert_eq!(to, "peer.lead01", "by the address its presence named");
    for part in [
        "3WRKR5 on skiff is not presenting",
        "its hold 5e551011 has run a program 45 s with no session.",
        "LEAD01: named by it, unchecked.",
        "`mycelium attach 5e551011`",
    ] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
    assert!(stands(&shared.store, "05f6"), "and it stands as it did");
    assert_eq!(says("told LEAD01 that 05f6"), 1, "and the log says so");

    later(60).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 3, "each is told once");
}

// A presence that names no orchestrator, or names what reads as no
// address, is told to the cells the book of starts names for its
// hold: the one that started it and the owner its start named.
#[tokio::test(start_paused = true)]
async fn one_that_names_no_lead_is_told_to_its_holds_starter_and_owner() {
    for lead in [None, Some("not an address")] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        let holdings = Holdings::default();
        booked(&shared);
        hangs_up(&shared, &holdings, lead);
        later(5).await;
        holdings.let_go_ended(&shared);
        let said = told(&shared);
        let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
        assert_eq!(to, ["peer.oar001", "peer.own001"], "led by {lead:?}");
    }
}

// One nobody leads by the node's own knowing, as a session carried
// here whose presence names no orchestrator and whose arrival the
// book of the machine it left keeps, is said in the log alone, once.
#[tokio::test(start_paused = true)]
async fn one_nobody_leads_is_said_in_the_log_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    later(5).await;
    holdings.let_go_ended(&shared);
    later(1).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "no cell is told: {said:?}");
    assert_eq!(says("nobody is told that 05f6"), 1, "the log says so once");
}

// A session's own address is no lead of it: one whose presence names
// its own address as its orchestrator, as a hub may, and whose hold
// the book names no starter or owner of, is told to nobody, and the
// log says so.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_itself_with_no_book_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("3wrkr5"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "it is not told of itself: {said:?}");
    assert_eq!(says("nobody is told that 05f6"), 1, "the log says so");
}

// The program a hold starts again says itself within the wait: it
// takes the presence over, and nothing is told of it however long it
// then runs. Should it hang up again, the wait is counted from that
// close.
#[tokio::test(start_paused = true)]
async fn a_session_said_again_within_the_wait_is_told_to_nobody() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    tokio::time::advance(Duration::from_secs(44)).await;
    let again = connects(&shared, &holdings, Some(500));
    let answer = again.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it is said again: {answer:?}");
    later(30).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(
        said.is_empty(),
        "one said again is told of to nobody: {said:?}"
    );

    let mut leading = presence("05f6", "3WRKR5");
    leading["orchestratedBy"] = json!("LEAD01");
    let answer = again.be(leading);
    assert!(answer.is_ok(), "it says its lead again: {answer:?}");
    again.leave();
    tokio::time::advance(Duration::from_secs(44)).await;
    holdings.let_go_ended(&shared);
    assert!(
        told(&shared).is_empty(),
        "its second close has a second yet"
    );
    tokio::time::advance(Duration::from_secs(1)).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 1, "and is told 45 s on");
}

// A start that finds no record of its session comes up as another:
// the node lets go the one that stood, since its hold's program is
// that other now. Its lead is told at once, by what the presence
// said before it went, and the log says whom it told. The same
// session presenting again is the start made again, and though it
// names a lead and its hold's pace has run out, no word is said.
#[tokio::test(start_paused = true)]
async fn a_session_whose_hold_comes_up_as_another_session_is_told_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let other = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    let said = told(&shared);
    assert_eq!(said.len(), 1, "its lead is told with no wait: {said:?}");
    let (to, text) = &said[0];
    assert_eq!(to, "peer.lead01", "by the address its presence named");
    assert_eq!(says("told LEAD01 that 05f6"), 1, "and the log says so");
    assert!(
        text.contains("another session, 06a7, has presented in its hold"),
        "it names the session that came up: {text}"
    );
    assert!(!stands(&shared.store, "05f6"), "and it is let go");

    other.leave();
    later(6).await;
    let _same = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    let said = told(&shared);
    assert_eq!(said.len(), 1, "of which nothing is told: {said:?}");
    assert_eq!(says("that 06a7"), 0, "nor said in the log");
}

// A holder parks a program that quit unasked too often, and the node
// lets go a session whose hold parked though its last word was not
// that it parked. Its lead is told at once, and the log says whom it
// told. One whose last word was that it parked is kept parked, there
// to be woken, and nothing is told of it, though the book names who
// would be told; nor of one whose hold has ended, which the record
// of lanes lost tells where it was no end asked.
#[tokio::test(start_paused = true)]
async fn a_session_whose_hold_parks_with_no_word_of_a_park_is_told_at_once() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    hangs_up(&shared, &holdings, Some("LEAD01"));
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 1, "its lead is told with no wait: {said:?}");
    assert!(
        said[0].1.contains("its hold has parked"),
        "it says the hold parked: {}",
        said[0].1
    );
    assert!(!stands(&shared.store, "05f6"), "and it is let go");
    assert_eq!(says("told LEAD01 that 05f6"), 1, "and the log says so");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    booked(&shared);
    let parking = connects(&shared, &holdings, Some(500));
    said_as(&parking, "parked").expect("it is present, parked");
    parking.leave();
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    later(10).await;
    holdings.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "one that parked is kept");
    assert!(told(&shared).is_empty(), "and nothing is told of it");

    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    fs::remove_file(shared.held.join("5e551011.json")).expect("its hold's record goes");
    holdings.let_go_ended(&shared);
    assert!(!stands(&shared.store, "05f6"), "one whose hold ended goes");
    assert!(told(&shared).is_empty(), "and nothing is told of it here");
}

// A session that said it parked is kept while its hold is parked, and
// a parked hold starts nothing, so nothing is waited on. Woken hours
// on, the program its hold starts has the same 45 seconds to say
// itself, counted from the look that first finds the hold woken: a
// wait counted from the close would tell every woken session's lead
// at once. One whose waking never says it is told then.
#[tokio::test(start_paused = true)]
async fn a_parked_session_woken_is_given_the_wait_anew_from_its_waking() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let parking = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["state"] = json!("parked");
    said["orchestratedBy"] = json!("LEAD01");
    let answer = parking.be(said);
    assert!(answer.is_ok(), "it is present, parked: {answer:?}");
    parking.leave();
    answers(&shared, "LEAD01");
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    later(240).await;
    holdings.let_go_ended(&shared);

    rests(&hold, false);
    holdings.let_go_ended(&shared);
    tokio::time::advance(Duration::from_secs(44)).await;
    holdings.let_go_ended(&shared);
    let early = told(&shared);
    assert!(early.is_empty(), "woken, it has a second yet: {early:?}");
    tokio::time::advance(Duration::from_secs(1)).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let [(_, text)] = said.as_slice() else {
        panic!("one whose waking never says it: {said:?}");
    };
    assert!(
        text.contains("has run a program 45 s"),
        "it counts from the waking: {text}"
    );
}

// A node started again takes up a presence kept for a parked hold by
// its mark, and never saw its connection close. Woken there, the
// session is let go as another presents in its hold and told of to
// nobody: the node can't say when it hung up, and tells of no close
// it never saw. Where nothing presents it is judged, by this node's
// own count (`node_before`).
#[tokio::test(start_paused = true)]
async fn a_node_started_again_tells_of_no_close_it_never_saw() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    booked(&shared);
    parks(&shared, &holdings, &hold);
    holdings.let_go_ended(&shared);
    shared.store.start_node_again();
    let after = Holdings::default();
    after.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "it is taken up, parked");

    rests(&hold, false);
    after.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "woken, it stands");
    presents(&shared, &after, ("06a7", "2WRKR6", "LEAD02"));
    assert!(!stands(&shared.store, "05f6"), "it is let go");
    let said = told(&shared);
    assert!(said.is_empty(), "and nothing is told of it: {said:?}");
}

/// Has `session`, which says `lead` orchestrates it, present on a
/// new connection from hold 5e551011, and answers that connection.
/// A session on tern answers to `lead` ([`answers`]).
pub(super) fn presents<'a>(
    shared: &'a Shared<Memory>,
    holdings: &'a Holdings,
    (session, address, lead): (&str, &str, &str),
) -> Present<'a, Memory> {
    let present = connects(shared, holdings, Some(500));
    let mut said = presence(session, address);
    said["orchestratedBy"] = json!(lead);
    let answer = present.be(said);
    assert!(answer.is_ok(), "{session} is present: {answer:?}");
    answers(shared, lead);
    present
}

// What became of a session is told once a close. One told at five
// minutes is told of no more when another session then presents in
// its hold, nor when its hold parks: each notice says it is said
// once.
#[tokio::test(start_paused = true)]
async fn a_session_told_at_five_minutes_is_told_of_no_more() {
    for parks in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), None);
        let holdings = Holdings::default();
        let hold = shared.held.join("5e551011.json");
        hangs_up(&shared, &holdings, Some("LEAD01"));
        later(5).await;
        holdings.let_go_ended(&shared);
        let said = told_to(&shared);
        assert_eq!(said, ["peer.lead01"], "told once judged, parks {parks}");
        // Past the pace of its hold, so once alone holds the next.
        later(6).await;
        if parks {
            rests(&hold, true);
            holdings.let_go_ended(&shared);
        } else {
            presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
        }
        let stood = stands(&shared.store, "05f6");
        assert!(!stood, "it is let go, parks {parks}");
        let said = told(&shared);
        assert_eq!(
            said.len(),
            1,
            "and told of no more, parks {parks}: {said:?}"
        );
    }
}

// A program below a hold chooses which sessions it presents there
// and whom each names as its lead, so with no pace it could have the
// node speak a finding to any cell at each turn. Of one hold one
// finding is told in five minutes. What the pace holds back the log
// says, and the last of it is told as the pace ends, which the tests
// beside this hold.
#[tokio::test(start_paused = true)]
async fn of_one_hold_one_finding_is_told_in_five_minutes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let second = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    assert_eq!(
        told_to(&shared),
        ["peer.lead01"],
        "the first's lead is told"
    );
    second.leave();
    let _third = presents(&shared, &holdings, ("07b8", "3WRKR7", "LEAD03"));
    let said = told(&shared);
    assert_eq!(
        said.len(),
        1,
        "a second in the same minutes is not: {said:?}"
    );
    assert_eq!(
        says("nobody is told so soon that 06a7"),
        1,
        "and the log says what the pace held back"
    );
}

/// Who was told of sessions not said again, in the order of [`told`].
pub(super) fn told_to(shared: &Shared<Memory>) -> Vec<String> {
    told(shared).into_iter().map(|(to, _)| to).collect()
}

// A session told as not presenting and then kept for its own park is
// not waited on anew once woken, nor told a second time: each notice
// says it is said once, and it is told once a close. That holds
// through a park.
#[tokio::test(start_paused = true)]
async fn a_session_told_and_then_kept_for_its_park_is_told_of_no_more_once_woken() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let parking = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["state"] = json!("parked");
    said["orchestratedBy"] = json!("LEAD01");
    let answer = parking.be(said);
    assert!(answer.is_ok(), "it is present, parked: {answer:?}");
    parking.leave();
    answers(&shared, "LEAD01");
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared), ["peer.lead01"], "told, its hold living");

    rests(&hold, true);
    holdings.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "it is kept for its park");
    later(240).await;
    rests(&hold, false);
    holdings.let_go_ended(&shared);
    later(5).await;
    holdings.let_go_ended(&shared);
    assert!(stands(&shared.store, "05f6"), "woken, it stands");
    assert_eq!(told_to(&shared).len(), 1, "and is told of no more");
}

// A reading that stays short would hold the telling back for good,
// with no line in the log. It is waited on for five minutes more
// than the 45 seconds, which were ten minutes in all when this case
// was named: one still unread then is told by the book, which is
// the node's own word, in a notice that names it by no address.
#[tokio::test(start_paused = true)]
async fn a_reading_still_short_at_ten_minutes_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_presences(&["05f6"]);
    for minutes in [1, 4] {
        later(minutes).await;
        holdings.let_go_ended(&shared);
        let said = told(&shared);
        assert!(said.is_empty(), "unread, it is waited on: {said:?}");
    }
    later(1).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "still unread five minutes past its judgement, by the book"
    );
    let said = told(&shared);
    let (_, text) = said.first().expect("the starter is told");
    let part = "A session on skiff is not presenting: its hold 5e551011 has run a program 360 s";
    assert!(text.contains(part), "it says {part:?}: {text}");
    let why = "This is told to the starter and owner the book of starts names for its hold.";
    assert!(super::grounds().contains(why), "and the log says why");

    shared.store.refuse_presences(&[]);
    later(10).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told_to(&shared).len(), 2, "and read again, of no more");
}

// A presence may list more addresses than one. The node holds as a
// session's own its id and the first address its connection took,
// and passes over a further one it names as its orchestrator only
// where the reading is whole and no other session answers to it.
// None does here, so it falls to the book, as one that names its
// first does, and is not told of itself there.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_another_of_its_addresses_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["addresses"] = json!(["3WRKR5", "ALT002"]);
    said["orchestratedBy"] = json!("alt002");
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        told_to(&shared),
        ["peer.oar001", "peer.own001"],
        "by the book, and not at its presence's second address"
    );
}

// A reading of the presences that came up short says nothing of whom
// a session last named. Taken for a session that names no lead, it
// would send the one telling to the book's cells, or to nobody, in
// words that name no lead. The telling waits for a look
// that reads the session's presence.
#[tokio::test(start_paused = true)]
async fn a_reading_that_came_up_short_spends_no_telling() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    later(5).await;
    shared.store.refuse_presences(&["05f6"]);
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert!(said.is_empty(), "unread, nobody is told yet: {said:?}");

    shared.store.refuse_presences(&[]);
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(
        to,
        ["peer.lead01", "peer.oar001", "peer.own001"],
        "read, its lead is told beside the book's cells"
    );
}

// A session that names its own address as its orchestrator names no
// lead. It falls to the book, as one that names none does, and not
// to nobody where the book names who started its hold.
#[tokio::test(start_paused = true)]
async fn a_session_that_names_itself_its_lead_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("3wrkr5"));
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "by the book");
    assert!(
        super::grounds().contains(
            "The address and title are the session's own words; this is told to the starter \
             and owner the book of starts names for its hold."
        ),
        "and the log says why it is told: {}",
        super::grounds()
    );
}

// A session let go as another session presents has no later look to
// wait for, so where the reading of the presences comes up short
// then, it is told all the same, by the book, which is the node's
// own word, and not by the lead it can't read.
#[tokio::test(start_paused = true)]
async fn a_session_let_go_as_its_reading_comes_up_short_is_told_by_the_book() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("LEAD01"));
    shared.store.refuse_presences(&["05f6"]);
    presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "by the book");
    assert!(
        said[0].1.contains("another session, 06a7, has presented"),
        "as one whose hold came up as another: {}",
        said[0].1
    );
    assert!(
        !said[0].1.contains("LEAD01") && !said[0].1.contains("titled"),
        "with none of what its presence said: {}",
        said[0].1
    );
}

// A holder's word of a park can reach the node before the hang-up
// does. Were the close kept only where the hold still reads as
// living, a session that said no park would go untold in that order,
// and one that said its park would be waited on by nothing once
// woken. A hold found parked as the connection closes is a close
// seen all the same.
#[tokio::test(start_paused = true)]
async fn a_park_seen_before_the_hang_up_is_a_close_all_the_same() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    let session = presents(&shared, &holdings, ("05f6", "3WRKR5", "LEAD01"));
    rests(&hold, true);
    session.leave();
    let said = told(&shared);
    assert_eq!(said.len(), 1, "one that said no park is told: {said:?}");
    assert!(
        said[0].1.contains("its hold has parked"),
        "as one whose hold parked: {}",
        said[0].1
    );

    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    booked(&shared);
    parks(&shared, &holdings, &hold);
    holdings.let_go_ended(&shared);
    later(240).await;
    rests(&hold, false);
    holdings.let_go_ended(&shared);
    tokio::time::advance(Duration::from_secs(44)).await;
    holdings.let_go_ended(&shared);
    assert!(told(&shared).is_empty(), "woken, it has a second yet");
    tokio::time::advance(Duration::from_secs(1)).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    assert_eq!(said.len(), 2, "one whose waking never says it: {said:?}");
}

// The title is the session's own word, repeated in the node's voice
// to a cell the session chose, in a notice that itself puts words to
// run between backticks. No more than eighty characters of it are
// repeated, its backticks turned as its quotes are, and the notice
// says whose words the address, the title and the lead are. A mark
// of a cut inside the quotes would read as the title's own, so the
// cut is said outside the quotes, in the node's words, and counted
// in characters, whatever their width. It is told here as another
// session presents in its hold: the short notice of one judged not
// presenting repeats no title.
#[tokio::test(start_paused = true)]
async fn a_title_cut_short_says_so_outside_its_quotes() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let session = connects(&shared, &holdings, Some(500));
    let mut said = presence("05f6", "3WRKR5");
    said["title"] = json!(format!("`mycelium end` now{}", "é".repeat(200)));
    said["orchestratedBy"] = json!("LEAD01");
    let answer = session.be(said);
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    answers(&shared, "LEAD01");
    let _other = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    let said = told(&shared);
    assert_eq!(said.len(), 1, "its lead is told: {said:?}");
    let text = &said[0].1;
    let bounded = format!(
        "titled \"'mycelium end' now{}\" (its first 80 characters): the program",
        "é".repeat(62)
    );
    assert!(text.contains(&bounded), "eighty of its title: {text}");
    assert!(
        !text.contains("`mycelium end`"),
        "no code of its own: {text}"
    );
    assert!(
        text.contains(
            "The address and title are the session's own words, and so is the orchestrator \
             it named, whom this is told."
        ),
        "and it says whose words they are: {text}"
    );

    // One that is whole says nothing of a cut.
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, Some("LEAD01"));
    let _other = presents(&shared, &holdings, ("06a7", "2WRKR6", "LEAD02"));
    let said = told(&shared);
    assert_eq!(said.len(), 1, "its lead is told: {said:?}");
    assert!(
        said[0]
            .1
            .contains("titled \"Mend the 'gate'\": the program"),
        "a title whole is said whole: {}",
        said[0].1
    );
}

// A session the book names as its own hold's starter is not told to
// the owner alone. That name is the session's own word, so the
// starter is told beside the owner, and each reads that the session's
// own connection answered to the starter's address.
#[tokio::test(start_paused = true)]
async fn a_session_the_book_names_as_its_own_starter_has_that_starter_told_beside_the_owner() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    let session = connects(&shared, &holdings, Some(500));
    let answer = session.be(presence("05f6", "OAR001"));
    assert!(answer.is_ok(), "it is present: {answer:?}");
    session.leave();
    later(5).await;
    holdings.let_go_ended(&shared);
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001", "peer.own001"], "the starter too");
    for (to, text) in &said {
        assert!(
            text.contains(" OAR001: its own name."),
            "{to} reads whose address the starter's is: {text}"
        );
    }
}
