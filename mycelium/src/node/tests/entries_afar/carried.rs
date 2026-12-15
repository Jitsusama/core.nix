//! A session this node carried to the machine that asks, asking as
//! a session for the entries of a session it started here. The book
//! of starts keeps that it asked at this node's own sockets, and the
//! ask comes over a link: the two are read as one session's only by
//! this node's own record of carries, the newest carry of that
//! session, from this machine to the one that asks, kept as failed
//! at no step, while no session of that id runs here. Every other
//! such ask is refused as another's, with no reader hearing of it.

use super::as_session::{ANOTHER, asked_as, asked_by, began, refused};
use super::*;
use crate::carry::{kept, ordered};

/// The session each case carries, which asked the start here.
const CARRIED: &str = "s-osprey-01";

/// The session each case asks the entries of, begun here.
const BEGUN: &str = "s-tern-02";

/// The quest each session a case names is on.
const QUEST: &str = "QEST-20261115-HARBOR";

/// Skiff as tern made it, keeping its carries in `dir` and reading
/// one entry, where [`BEGUN`] began in a hold whose start `asker`
/// asked, over `relayed`'s link where one is given and else at this
/// node's own sockets.
fn started_by(dir: &Path, relayed: Option<&str>, asker: &str) -> Shared<Memory> {
    let mut node = made_by_tern(dir);
    asks_as(dir, false);
    node.carries = dir.join("carries.jsonl");
    reads(&mut node, dir, "true", &entry("e1"));
    began(&node, BEGUN, relayed, Some(asker));
    node
}

/// Skiff as [`started_by`] makes it, `asker` having asked the start
/// at this node's own sockets.
fn started_here_by(dir: &Path, asker: &str) -> Shared<Memory> {
    started_by(dir, None, asker)
}

/// Keeps in `node`'s record of carries that `session` was carried
/// from `from` to `to`, `minutes` ago, and answers that carry's id.
fn carried(node: &Shared<Memory>, session: &str, (from, to): (&str, &str), minutes: i64) -> String {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    let line = json!({"at": at.to_string(), "by": "person", "session": session,
                      "address": "OSPREY", "quest": QUEST,
                      "from": from, "to": to});
    ordered::keep(&node.carries, &line).expect("the carry is kept");
    format!("{session}:{at}")
}

/// What `node` says first to [`CARRIED`] asking over tern's link
/// for the entries of [`BEGUN`].
async fn asked_from_tern(node: &Shared<Memory>) -> Value {
    let mut said = asked_as(node, CARRIED, json!({"session": BEGUN})).await;
    next(&mut said).await
}

/// The line [`CARRIED`] is refused the entries of [`BEGUN`] by as
/// another's.
fn anothers() -> Value {
    refused(CARRIED, BEGUN, "skiff", ANOTHER)
}

// A cell that started a session here is carried to the machine that
// made this one, and asks from there for what that session wrote.
// The book keeps that it asked at this node's own sockets; this
// node's own carry says it went to tern, so it is read the entries,
// the record showing it on tern and another session running here.
#[tokio::test]
async fn a_session_carried_to_its_maker_is_read_what_it_started_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    carried(&node, CARRIED, ("skiff", MAKER), 5);
    let there = on_quest(CARRIED, "OSPREY", MAKER, "busy", QUEST);
    let beside = on_quest("s-kite-07", "KITE07", "skiff", "busy", QUEST);
    node.lock().state.set_sessions(vec![there, beside]);

    assert_eq!(
        asked_from_tern(&node).await,
        entering(),
        "wanted the session this node carried to tern read what it started here"
    );
}

// A machine's name is one in any case, as a carry's line and a
// link's end may each write it; and the session the record shows
// here as ended, as a carry leaves it, runs here no more.
#[tokio::test]
async fn a_session_carried_to_its_maker_is_read_whatever_case_names_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    carried(&node, CARRIED, ("skiff", "TERN"), 5);
    let left = on_quest(CARRIED, "OSPREY", "skiff", "ended", QUEST);
    node.lock().state.set_sessions(vec![left]);

    assert_eq!(
        asked_from_tern(&node).await,
        entering(),
        "wanted TERN in the carry's line read as tern, the machine that asks"
    );
}

// The carry makes the two one session and no more: the ask is still
// its maker's to be answered, so one over a link no key proved is
// refused in the one fixed line, as any pair the book keeps is.
#[tokio::test]
async fn a_carried_session_is_read_over_its_makers_proven_link_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    carried(&node, CARRIED, ("skiff", MAKER), 5);

    let mut said = asked_by(
        &node,
        (MAKER, false, true),
        CARRIED,
        json!({"session": BEGUN}),
    )
    .await;

    assert_eq!(
        next(&mut said).await,
        json!({"Err": ONLY_ITS_MAKER}),
        "wanted an ask no key proved refused in the one fixed line"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}

// A carry to one machine speaks for an ask from that machine alone:
// carried to wren, the session's id said over tern's link is another
// machine's word, refused as before.
#[tokio::test]
async fn a_session_carried_to_another_machine_than_asks_is_read_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    carried(&node, CARRIED, ("skiff", BESIDE), 5);

    assert_eq!(
        asked_from_tern(&node).await,
        anothers(),
        "wanted a carry to wren to speak for no ask over tern's link"
    );
}

// A carry kept as failed began no session where it went, so the id
// said from there is no session this node carried.
#[tokio::test]
async fn a_session_whose_carry_failed_is_read_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    let id = carried(&node, CARRIED, ("skiff", MAKER), 5);
    let failed = kept::failure(
        &id,
        ("answer", "tern answered nothing"),
        None,
        jiff::Timestamp::now(),
    );
    ordered::keep(&node.carries, &failed).expect("its failure is kept");

    assert_eq!(
        asked_from_tern(&node).await,
        anothers(),
        "wanted a carry kept as failed to make no far session this one"
    );
}

// While a session of that id runs here, in a turn or between two,
// it asks at this node's own sockets, so the same id said over a
// link is another's, whatever the record of carries keeps.
#[tokio::test]
async fn a_session_that_runs_here_still_is_read_none_over_a_link() {
    for state in ["busy", "idle"] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let node = started_here_by(dir.path(), CARRIED);
        carried(&node, CARRIED, ("skiff", MAKER), 5);
        let here = on_quest(CARRIED, "OSPREY", "skiff", state, QUEST);
        node.lock().state.set_sessions(vec![here]);

        assert_eq!(
            asked_from_tern(&node).await,
            anothers(),
            "{state}: wanted the id refused over a link while its session runs here"
        );
    }
}

// A record of carries that can't be read keeps no carry, so the
// ask is refused as it is where the node carried nothing.
#[tokio::test]
async fn a_record_of_carries_that_cannot_be_read_reads_a_session_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let mut node = started_here_by(dir.path(), CARRIED);
    node.carries = dir.path().to_owned();

    assert_eq!(
        asked_from_tern(&node).await,
        anothers(),
        "wanted a record that is a folder, read as none, to carry no session"
    );
}

// What a session started over its maker's link the book keeps as
// that pair, and a carry takes nothing from it: carried to tern
// since, the session is read those entries as before.
#[tokio::test]
async fn a_carried_session_is_read_still_what_it_started_over_the_link() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_by(dir.path(), Some(MAKER), CARRIED);
    carried(&node, CARRIED, ("skiff", MAKER), 5);

    assert_eq!(
        asked_from_tern(&node).await,
        entering(),
        "wanted the pair the book keeps answered, whatever was carried since"
    );
}

// Only the newest carry of a session says where it went: one that
// went to tern and was carried since from here to wren is on wren.
#[tokio::test]
async fn a_session_carried_elsewhere_since_is_read_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    carried(&node, CARRIED, ("skiff", MAKER), 10);
    carried(&node, CARRIED, ("skiff", BESIDE), 5);

    assert_eq!(
        asked_from_tern(&node).await,
        anothers(),
        "wanted the newest carry alone to say where the session went"
    );
}

// A carry this node asked of another machine left from there, so it
// proves nothing left here: one from wren to tern is no carry of the
// session that asked at this node's sockets.
#[tokio::test]
async fn a_session_carried_from_another_machine_is_read_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    carried(&node, CARRIED, (BESIDE, MAKER), 5);

    assert_eq!(
        asked_from_tern(&node).await,
        anothers(),
        "wanted a carry that left wren to prove nothing left skiff"
    );
}

// A carry speaks for its own session: another session carried to
// tern makes no far session the one that asked here.
#[tokio::test]
async fn another_sessions_carry_reads_a_session_none() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), CARRIED);
    carried(&node, "s-kite-07", ("skiff", MAKER), 5);

    assert_eq!(
        asked_from_tern(&node).await,
        anothers(),
        "wanted another session's carry to speak for no other"
    );
}

// A carried session is read what it started and no more: where the
// book says another session asked the start here, the one carried to
// tern is refused as another's still.
#[tokio::test]
async fn a_carried_session_is_read_none_of_what_another_started_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let node = started_here_by(dir.path(), "s-kite-07");
    carried(&node, CARRIED, ("skiff", MAKER), 5);

    assert_eq!(
        asked_from_tern(&node).await,
        anothers(),
        "wanted a carry to give its session no start another asked"
    );
    assert!(
        !dir.path().join("asked").exists(),
        "wanted no reader to hear of it"
    );
}
