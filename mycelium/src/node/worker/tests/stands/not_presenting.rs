//! A session whose hold runs a program in which nothing presents,
//! judged inside a minute by a look the node times for it, said in
//! its record with what hangs on it, and told once to its own web
//! in a notice short enough to be read whole.

use std::time::Duration;

use serde_json::{Value, json};

use super::super::presence;
use super::kept::rests;
use super::unsaid::{booked, hangs_up, later};
use super::{connects, records, says, stands};
use crate::group::Group;
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::Store as _;
use crate::store::memory::Memory;

/// What the node of `shared` told of a hold's program in which
/// nothing presents: the group each finding went to, and its words.
pub(super) fn told(shared: &Shared<Memory>) -> Vec<(String, String)> {
    let words = ["not presenting", "hung up at", "named by no session"];
    let mut told = Vec::new();
    for id in &shared.store.message_ids(0) {
        let body = shared.store.message(id);
        let Some(said) = body.and_then(|body| crate::mesh::message(&body)) else {
            continue;
        };
        if words.iter().any(|one| said.text.contains(one)) {
            let to: Vec<&str> = said.groups.iter().map(Group::as_str).collect();
            told.push((to.join(" "), said.text));
        }
    }
    told.sort();
    told
}

/// What the store of `shared` holds said of session 05f6 being
/// stuck, as each machine linked hears it.
pub(super) fn stuck(shared: &Shared<Memory>) -> Value {
    let reading = shared.store.reading();
    (reading.stuck.iter())
        .find(|(session, _)| session.as_str() == "05f6")
        .map_or(Value::Null, |(_, stuck)| Value::clone(stuck))
}

/// What the record the node of `shared` makes of session 05f6 says
/// of it being stuck.
fn recorded(shared: &Shared<Memory>) -> Value {
    use crate::daemon::Holds as _;
    shared.read_sessions();
    let records = shared.records("session").unwrap_or_default();
    (records.get("session:05f6")).map_or(json!("no record of it"), |record| {
        record.value()["stuck"].clone()
    })
}

/// The quest session 05f6 says it is of.
fn quest(shared: &Shared<Memory>) -> String {
    let own = (shared.store.presences().into_iter()).find(|one| one.session == "05f6");
    let quest = own.and_then(|own| own.body["quest"].as_str().map(str::to_owned));
    quest.expect("it says a quest")
}

/// Has a session on tern answer to `address`, of a quest of its
/// own unless `more` says another, saying `more` of itself beside.
fn lives(shared: &Shared<Memory>, address: &str, more: &[(&str, &str)]) {
    let session = format!("fa12{}", address.to_ascii_lowercase());
    let mut said = presence(&session, address);
    said["quest"] = json!(format!("QEST-20261216-{address}"));
    for (key, value) in more {
        said[*key] = json!(value);
    }
    shared.store.start_elsewhere(&session, "tern", said);
}

/// Has the book of `shared` say `by` started what tern holds as
/// `held`.
fn started(shared: &Shared<Memory>, by: &str, held: &str) {
    let at = jiff::Timestamp::now().as_millisecond();
    let line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": by, "owner": by});
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("a start");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = ("tern".to_owned(), held.to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

/// Lets `seconds` pass on the node's clock, each timer that comes
/// due within them run in its turn.
pub(super) async fn passes(seconds: u64) {
    // The clock is paused, so this sleep ends at once by the wall
    // and runs the judge's own timer where it comes due.
    tokio::time::sleep(Duration::from_secs(seconds)).await;
}

// On 16 December 2026 the lead session of a quest was begun again by
// a bare command and stood at a question on a terminal nobody had.
// Its node looked each minute and waited five, so nobody heard for
// five minutes and a look, and by then its end was written. The
// bound is 45 seconds, counted from the close in a hold that runs,
// and the look comes for it: no look is asked here, and the node
// judges all the same, inside a minute of the close.
#[tokio::test(start_paused = true)]
async fn a_session_not_presenting_is_judged_inside_a_minute_with_no_look_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("lead01"));
    passes(44).await;
    let early = told(&shared);
    assert!(early.is_empty(), "a start has 45 s to present: {early:?}");
    assert_eq!(stuck(&shared), Value::Null, "and its record says nothing");

    passes(2).await;
    assert_eq!(
        stuck(&shared)["why"],
        "not-presenting",
        "no look comes for the judgement: its record says nothing at 46 s"
    );
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    for cell in ["peer.lead01", "peer.oar001", "peer.own001"] {
        assert!(to.contains(&cell), "{cell} is told inside a minute: {to:?}");
    }
    assert!(stands(&shared.store, "05f6"), "and it stands as it did");

    passes(600).await;
    assert_eq!(told(&shared).len(), said.len(), "each is told once");
    assert!(stands(&shared.store, "05f6"), "the judgement ends nothing");
}

// A reader of a session's record had no word for this: `gone` is a
// process that went, and this one's hold runs. The record says
// `not-presenting` from the judgement, with the hold and how long,
// and with what hangs on the session as the node read it then, so
// a launcher weighs it and guesses nothing. The store says the same
// to every machine linked.
#[tokio::test(start_paused = true)]
async fn the_record_of_one_not_presenting_says_its_hold_and_what_hangs_on_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    lives(&shared, "CHILD1", &[("orchestratedBy", "3WRKR5")]);
    lives(&shared, "CHILD2", &[("orchestratedBy", "3wrkr5")]);
    lives(&shared, "BEGUN1", &[("heldAs", "7e570001")]);
    started(&shared, "3WRKR5", "7e570001");
    passes(46).await;
    holdings.let_go_ended(&shared);

    let said = stuck(&shared);
    assert_eq!(said["why"], "not-presenting", "the store says why: {said}");
    assert_eq!(said["by"], "node", "as the node's word: {said}");
    let of = said["of"].as_str().unwrap_or_default();
    assert!(
        of.starts_with("the hold 5e551011 has run a program 4")
            && of.ends_with(" s with nothing presenting"),
        "it names the hold and how long: {said}"
    );
    assert_eq!(said["weight"]["orchestrates"], 2, "who it leads: {said}");
    assert_eq!(said["weight"]["started"], 1, "who it started: {said}");
    assert_eq!(
        said["weight"]["first"],
        json!(["CHILD1", "CHILD2"]),
        "and two of them by address: {said}"
    );
    assert_eq!(recorded(&shared), said, "its record here says the same");
}

// The word is no finding of a look each minute, so it waits on none
// to go: a program that presents in the hold takes it back as it
// presents, and a hold that parks takes it back at the look made as
// what is held changes. A launcher that drew it draws it no more
// within seconds.
#[tokio::test(start_paused = true)]
async fn the_word_is_taken_back_as_its_hold_presents_and_as_it_parks() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    hangs_up(&shared, &holdings, None);
    passes(46).await;
    holdings.let_go_ended(&shared);
    assert_eq!(stuck(&shared)["why"], "not-presenting", "it is said");

    let again = connects(&shared, &holdings, Some(500));
    let answer = again.be(presence("05f6", "3WRKR5"));
    assert!(answer.is_ok(), "it presents again: {answer:?}");
    assert_eq!(
        stuck(&shared),
        Value::Null,
        "and the word goes with no look"
    );

    again.leave();
    passes(46).await;
    holdings.let_go_ended(&shared);
    assert_eq!(
        stuck(&shared)["why"],
        "not-presenting",
        "said of a close anew"
    );
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    assert_eq!(
        stuck(&shared),
        Value::Null,
        "a hold that parks takes it back"
    );
}

// The session that stood so led six others and named no orchestrator
// but itself, as most sessions do: the one cell a notice knew to tell
// was nobody. Its own web is told: each living session that names it
// as orchestrator, each the book of starts says it started, and
// those of its quest. A session of another quest that it neither
// leads nor started hears nothing.
#[tokio::test(start_paused = true)]
async fn a_root_that_names_no_orchestrator_is_told_to_its_own_web() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    hangs_up(&shared, &holdings, None);
    lives(&shared, "CHILD1", &[("orchestratedBy", "3WRKR5")]);
    lives(&shared, "BEGUN1", &[("heldAs", "7e570001")]);
    started(&shared, "3WRKR5", "7e570001");
    lives(&shared, "MATE01", &[("quest", quest(&shared).as_str())]);
    lives(&shared, "APART1", &[("orchestratedBy", "OTHER9")]);
    later(5).await;
    holdings.let_go_ended(&shared);

    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    for cell in ["peer.child1", "peer.begun1", "peer.mate01"] {
        assert!(to.contains(&cell), "{cell}, of its web, is told: {to:?}");
    }
    assert!(!to.contains(&"peer.apart1"), "none outside it: {to:?}");
    assert!(!to.contains(&"peer.3wrkr5"), "nor itself: {to:?}");
    assert_eq!(says("nobody is told that"), 0, "a root is never nobody");
}

// The notice ran to a paragraph, and a cell reading it in a line of
// findings read its start alone. It is under 240 characters, says
// what a reader acts on, and ends on a way to see what the session
// waits at. Its words are of sessions, as every new line's are.
#[tokio::test(start_paused = true)]
async fn the_notice_is_under_240_characters_and_ends_on_a_way() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), None);
    let holdings = Holdings::default();
    booked(&shared);
    hangs_up(&shared, &holdings, Some("lead01"));
    lives(&shared, "CHILD1", &[("orchestratedBy", "3WRKR5")]);
    later(5).await;
    holdings.let_go_ended(&shared);

    let said = told(&shared);
    assert!(!said.is_empty(), "it is told");
    for (to, text) in &said {
        let long = text.chars().count();
        assert!(long < 240, "{to} reads {long} characters: {text}");
        assert!(
            text.ends_with("`mycelium attach 5e551011` there shows what it waits at."),
            "it ends on a way: {text}"
        );
        assert!(text.contains(" with no session."), "of sessions: {text}");
    }
    let (_, lead) = (said.iter())
        .find(|(to, _)| to == "peer.lead01")
        .expect("its lead is told");
    for part in [
        "3WRKR5 on skiff is not presenting",
        "its hold 5e551011 has run a program 300 s",
        "1 live session hangs on it.",
        "LEAD01: named by it, unchecked.",
    ] {
        assert!(lead.contains(part), "it says {part:?}: {lead}");
    }
}

// A cell asked for that never presents at all has no close to count
// from, and its asker waited on a session that no record names. A
// hold this node started in a fence, since it began, is counted from
// the look that first sees its program run, and its start's asker
// by the book is told once at the same 45 seconds. One a session
// presents in is told of by its close alone.
#[tokio::test(start_paused = true)]
async fn a_hold_started_in_a_fence_that_nothing_presents_in_is_told_to_its_asker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = super::super::reads::worker_machine(dir.path(), Some("\"fence\""));
    let holdings = Holdings::default();
    let hold = shared.held.join("5e551011.json");
    records(&hold, "since", json!(jiff::Timestamp::now().to_string()));
    booked(&shared);
    holdings.let_go_ended(&shared);
    passes(44).await;
    let early = told(&shared);
    assert!(early.is_empty(), "a start has 45 s to present: {early:?}");

    passes(2).await;
    let said = told(&shared);
    let to: Vec<&str> = said.iter().map(|(to, _)| to.as_str()).collect();
    assert_eq!(to, ["peer.oar001"], "its asker by the book is told");
    let text = &said[0].1;
    for part in [
        "The cell you asked for on skiff, held there as 5e551011, is named by no session 45 s",
        "its hold still runs.",
        "`mycelium attach 5e551011` there shows what it waits at.",
    ] {
        assert!(text.contains(part), "it says {part:?}: {text}");
    }
    assert!(text.chars().count() < 240, "in a line read whole: {text}");

    passes(600).await;
    holdings.let_go_ended(&shared);
    assert_eq!(told(&shared).len(), 1, "and it is told once");
}

/// Has the book of `shared` say what is held here as 5e551011 is a
/// carried session's arrival, which OAR001 asked the carry of: a
/// line saying each word of `shape`, the words a line of any age
/// says an arrival by.
fn arrived(shared: &Shared<Memory>, shape: &Value) {
    let at = jiff::Timestamp::now().as_millisecond();
    let mut line = json!({"at": at, "by": {"Agent": "fence"}, "started_by": "OAR001",
                          "owner": "OWN001"});
    for (key, value) in shape.as_object().expect("an arrival's words") {
        line[key.as_str()] = value.clone();
    }
    let asked: crate::node::starts::Kept = serde_json::from_value(line).expect("an arrival");
    let admitted = shared.starts.admit(asked).expect("it may start");
    let landed = ("skiff".to_owned(), "5e551011".to_owned());
    shared.starts.keep(admitted, Ok(landed), 0);
}

// A carried session's arrival lays its work down before its program
// presents, and a quest's work is laid for longer than 45 seconds.
// Nobody asked for a cell by it: the cell that asked the carry moved
// one, and the cell that started the session where it left asked
// nothing here at all. Neither is told that the cell it asked for
// is named by no session, and the log says whose it is to say. So
// it is of a line of any age: one that says it arrives, with the
// starter its session left with or without, and an older line that
// says only the session it carried or only that starter.
#[tokio::test(start_paused = true)]
async fn an_arrival_that_nothing_presents_in_yet_is_told_to_nobody_as_a_cell_asked_for() {
    for shape in [
        json!({"arrives": true}),
        json!({"arrives": true, "left_started_by": "HERON1"}),
        json!({"carried": "05f6"}),
        json!({"left_started_by": "HERON1"}),
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let shared = super::super::reads::worker_machine(dir.path(), Some("\"fence\""));
        let holdings = Holdings::default();
        let hold = shared.held.join("5e551011.json");
        records(&hold, "since", json!(jiff::Timestamp::now().to_string()));
        arrived(&shared, &shape);
        let logged = says("it is a carried session's arrival, which its carry reads back");
        holdings.let_go_ended(&shared);

        passes(46).await;
        let said = told(&shared);
        assert!(
            said.is_empty(),
            "nobody asked for a cell by {shape}: {said:?}"
        );
        let logged = says("it is a carried session's arrival, which its carry reads back") - logged;
        assert_eq!(logged, 1, "and the log says whose {shape} is to say, once");

        passes(600).await;
        holdings.let_go_ended(&shared);
        assert!(
            told(&shared).is_empty(),
            "nor is anybody told later: {shape}"
        );
    }
}
