//! A line a client says that would go no further than the machine
//! it is said on. A worker's line is taken elsewhere only from a
//! session that machine holds a presence for, so one said under a
//! name only another machine's session holds, or under a name no
//! session holds, is refused where no session standing here hears
//! it and kept, saying why, where one does; every other line goes
//! as any does.

use super::said_held::holds;
use super::told_lost::started;
use super::*;
use crate::group::Group;
use crate::made::Book;
use crate::wire::{Draft, Reply, Request, Response};

/// The process that asks, which the kernel puts in no hold unless a
/// case keeps one whose program it is.
pub(super) const ASKER: i32 = 7001;

/// What skiff answers a line as WREN01, a name only wren's session
/// holds, that names no session standing on skiff.
const HELD_ELSEWHERE: &str = "skiff carries no line as WREN01 past itself: only a session on \
    another machine answers to that name, and the line names no session here, so it would \
    reach nobody; say it with --program NAME";

/// What skiff answers a line as GHOST1, a name no session holds,
/// that names no session standing on skiff: the longer of the two,
/// so it says less than the other of what follows.
const HELD_NOWHERE: &str = "skiff carries no line as GHOST1 past itself: no session holds that \
    name, which a worker's line needs to be taken elsewhere, and the line names no session \
    here; say it with --program NAME";

/// A presence of `session`, answering to `address` and listing
/// `groups` as its own.
fn answers_to(session: &str, address: &str, groups: &[&str]) -> Value {
    let at = jiff::Timestamp::now().to_string();
    json!({"session": session, "addresses": [address], "groups": groups,
           "busy": true, "state": "working", "at": at})
}

/// Skiff's node over `dir`, which declares a worker: OAR001 stands on
/// skiff, in a quest's group, and WREN01 on wren alone.
pub(super) fn worker(dir: &Path, store: &Memory) -> Shared<Memory> {
    let oar = answers_to("s-oar", "OAR001", &["#quest/rowing"]);
    store.start_here("s-oar", oar, true);
    store.start_elsewhere("s-wren", "wren", answers_to("s-wren", "WREN01", &[]));
    let mut skiff = started(dir, store);
    skiff.declared = dir.join("declared.json");
    let declared = json!({"reach": [], "outlives": [], "costs_money": true, "taints": []});
    fs::write(&skiff.declared, declared.to_string()).expect("what skiff declares is written");
    skiff.client = Some(ASKER);
    skiff
}

/// What `skiff`'s node answers a client that says a line as `from`
/// to each of `to`.
fn sends(skiff: &Shared<Memory>, from: &str, to: &[&str]) -> Reply {
    let groups = to.iter().map(|said| Group::said(said).expect("a group"));
    let draft = Draft {
        from: from.to_owned(),
        groups: groups.collect(),
        intent: None,
        text: "are you there?".to_owned(),
        re: None,
        realm: None,
        proposes: false,
    };
    skiff.answer(Request::Send(draft.into()))
}

/// What `skiff` refuses a line as `from` in, where it refuses it:
/// one that names a single session, which stands on no machine
/// skiff knows.
fn refused(skiff: &Shared<Memory>, from: &str) -> Option<String> {
    sends(skiff, from, &["@TERN01"]).err()
}

/// The word `sent`, a line the node kept, says of going no further,
/// where it says one.
fn no_further(sent: Reply) -> Option<String> {
    let Ok(Response::Sent(sent)) = sent else {
        panic!("the line is kept: {sent:?}");
    };
    let said = sent.rest.get("no_further")?;
    Some(said.as_str().expect("a word").to_owned())
}

// No end of a worker says a line whose sender only another machine's
// session answers to, so one that names no session here would be
// answered as sent and reach nobody. A session's own line is its
// machine's to say, whoever it names.
#[tokio::test]
async fn a_line_as_a_name_only_another_machines_session_holds_is_refused_where_it_names_none_here()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = worker(dir.path(), &store);
    let before = store.messages_put();

    let theirs = refused(&skiff, "WREN01");

    assert_eq!(theirs.as_deref(), Some(HELD_ELSEWHERE));
    assert_eq!(store.messages_put(), before, "nothing of it is kept");
    let own = sends(&skiff, "OAR001", &["@TERN01"]);
    assert_eq!(no_further(own), None, "a session here says it as any line");
}

// Another machine holds a worker's line for a presence of its sender
// and lets it go, so one under a name no session holds reaches
// nobody there either.
#[tokio::test]
async fn a_line_as_a_name_no_session_holds_is_refused_where_it_names_none_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = worker(dir.path(), &store);
    let before = store.messages_put();

    let nobodys = sends(&skiff, "GHOST1", &["@TERN01", "#quest/sailing"]).err();

    assert_eq!(nobodys.as_deref(), Some(HELD_NOWHERE));
    assert_eq!(store.messages_put(), before, "nothing of it is kept");
}

// A session standing here hears such a line all the same, so it is
// kept for it, says why it went no further, and is no end's to say.
// What is said to the whole machine stays on it already, heard by
// every session there, so it says nothing more of itself.
#[tokio::test]
async fn such_a_line_a_session_here_hears_is_kept_saying_why_and_stays_on_its_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = worker(dir.path(), &store);

    for (from, why) in [("WREN01", "held-elsewhere"), ("GHOST1", "held-nowhere")] {
        for to in ["@OAR001", "#quest/rowing", "#quest"] {
            let sent = sends(&skiff, from, &[to, "@TERN01"]);
            let Ok(Response::Sent(kept)) = &sent else {
                panic!("a line as {from} to {to} is kept: {sent:?}");
            };
            let body = store.message(&kept.id).expect("the line is in the store");
            assert!(
                mesh::stays_here(&body, |_| None),
                "a line as {from} to {to} stays on skiff: {body}"
            );
            assert_eq!(no_further(sent).as_deref(), Some(why), "as {from} to {to}");
        }
        let whole = sends(&skiff, from, &["#machine"]);
        assert_eq!(no_further(whole), None, "as {from} to the whole machine");
    }
}

// A lasting machine's ends pass each line on and are taken at their
// word, so a name held elsewhere costs a line nothing there.
#[tokio::test]
async fn a_line_is_judged_only_where_its_machine_declares_a_worker() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = worker(dir.path(), &store);
    assert_eq!(refused(&skiff, "WREN01").as_deref(), Some(HELD_ELSEWHERE));
    assert_eq!(refused(&skiff, "GHOST1").as_deref(), Some(HELD_NOWHERE));

    fs::remove_file(&skiff.declared).expect("skiff declares nothing");

    for from in ["WREN01", "GHOST1"] {
        let sent = sends(&skiff, from, &["@TERN01"]);
        assert_eq!(no_further(sent), None, "a line as {from} goes as any does");
    }
}

// A session's presence may read as gone for a moment, and its line
// waits at the far end for the next: only a process in no hold says
// under a name nobody holds with no session behind it.
#[tokio::test]
async fn a_name_no_session_holds_is_judged_only_of_an_asker_in_no_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = worker(dir.path(), &store);
    holds(dir.path(), "h-1", ASKER.unsigned_abs(), &["pi"]);

    let held = sends(&skiff, "GHOST1", &["@TERN01"]);
    assert_eq!(no_further(held), None, "an asker in a hold says it");
    let theirs = refused(&skiff, "WREN01");
    assert_eq!(theirs.as_deref(), Some(HELD_ELSEWHERE), "of any asker");

    skiff.client = None;
    let unnamed = sends(&skiff, "GHOST1", &["@TERN01"]);
    assert_eq!(no_further(unnamed), None, "the kernel named no asker");
}

// This node's end of a link to a machine it made passes each line
// on, so a line may reach a session there.
#[tokio::test]
async fn a_worker_judges_no_line_once_it_made_a_machine_still_standing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let mut skiff = worker(dir.path(), &store);
    skiff.book = Book::at(dir.path().join("made.jsonl")).of_realm("work");
    assert_eq!(refused(&skiff, "WREN01").as_deref(), Some(HELD_ELSEWHERE));
    assert_eq!(refused(&skiff, "GHOST1").as_deref(), Some(HELD_NOWHERE));

    let made = made_by("/nowhere/lend", "tern", a_day_out());
    skiff.book.made(&made).expect("the make is booked");

    for from in ["WREN01", "GHOST1"] {
        let sent = sends(&skiff, from, &["@TERN01"]);
        assert_eq!(no_further(sent), None, "a line as {from} goes as any does");
    }
}

// A reading that left a presence out says nothing of who holds a
// name, so a line said then is refused for none.
#[tokio::test]
async fn a_line_is_judged_only_by_a_reading_that_holds_every_presence() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let skiff = worker(dir.path(), &store);
    assert_eq!(refused(&skiff, "WREN01").as_deref(), Some(HELD_ELSEWHERE));
    assert_eq!(refused(&skiff, "GHOST1").as_deref(), Some(HELD_NOWHERE));

    store.refuse_presences(&["s-oar"]);

    for from in ["WREN01", "GHOST1"] {
        let sent = sends(&skiff, from, &["@TERN01"]);
        assert_eq!(no_further(sent), None, "a line as {from} goes as any does");
    }
}
