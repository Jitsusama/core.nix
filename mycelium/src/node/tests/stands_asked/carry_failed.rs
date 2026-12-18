//! A session whose newest carry from this machine its node kept as
//! failed. The answer to how it stands says that carry beside the
//! word: the machine it was going to, the step it failed at and when
//! it was ordered, where the session runs here, is parked here or
//! isn't known. Whoever asked the carry reads there that it failed,
//! and no word it purges by changes.

use super::super::comes_back::keeping as keeping_carries;
use super::*;

/// When something `minutes` ago was, as a carry's line says a time.
fn ago(minutes: i64) -> String {
    let at = jiff::Timestamp::now() - jiff::SignedDuration::from_mins(minutes);
    at.to_string()
}

/// Keeps in skiff's record a carry of `session` from `from` to `to`,
/// ordered `minutes` ago, and answers when its line says that was.
fn ordered_from(
    skiff: &Shared<Memory>,
    (session, from, to): (&str, &str, &str),
    minutes: i64,
) -> String {
    let at = ago(minutes);
    let carry = json!({"at": at, "by": "person", "session": session,
                       "address": session.to_ascii_uppercase(), "quest": QUEST,
                       "from": from, "to": to});
    ordered::keep(&skiff.carries, &carry).expect("the carry is kept");
    at
}

/// Keeps beside the carry of `session` ordered at `at` that it
/// failed at `step`, as the node that carried it on keeps it.
fn kept_failed(skiff: &Shared<Memory>, (session, at): (&str, &str), step: &str) {
    let why = "the link to tern dropped before it answered";
    let id = format!("{session}:{at}");
    let failure = kept::failure(&id, (step, why), None, jiff::Timestamp::now());
    ordered::keep(&skiff.carries, &failure).expect("its failure is kept");
}

// The carry said is the session's own newest from this machine. One
// kept as failed for another session, one a newer carry of the same
// session was ordered after, and one whose line says it left another
// machine say nothing beside how this session stands.
#[tokio::test]
async fn a_failed_carry_is_said_of_no_session_but_its_own_nor_once_a_newer_carry_is_kept() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    for id in ["0e74", "0e75", "0e76", "0e77"] {
        session(&store, id, true, 0, &json!({"quest": QUEST}));
    }
    let skiff = keeping_carries(dir.path(), &store);
    let other = ordered_from(&skiff, ("0e74", "skiff", "tern"), 20);
    kept_failed(&skiff, ("0e74", &other), "start");
    let older = ordered_from(&skiff, ("0e75", "skiff", "tern"), 20);
    kept_failed(&skiff, ("0e75", &older), "push");
    ordered_from(&skiff, ("0e75", "skiff", "tern"), 2);
    let elsewhere = ordered_from(&skiff, ("0e76", "kestrel", "tern"), 20);
    kept_failed(&skiff, ("0e76", &elsewhere), "share");
    looks(&skiff);
    let stands = stands(&skiff, &["0e75", "0e76", "0e77"]);
    for (id, why) in [
        (
            "0e75",
            "a carry of it ordered since is its newest, and didn't fail",
        ),
        ("0e76", "its carry left another machine"),
        ("0e77", "the carry that failed is another session's"),
    ] {
        assert_eq!(stands[id], json!({"is": "runs"}), "{why}: {stands}");
    }
}

// A carry is said beside a session that runs here, is parked here or
// isn't known, and beside no other: one whose start elsewhere was
// marked is that machine's to speak of, and one that ended here for
// good is answered as the end what purges trees reads.
#[tokio::test]
async fn a_session_carried_on_or_ended_here_for_good_says_no_failed_carry() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    began(dir.path(), 2);
    let store = Memory::default();
    let quest = json!({"quest": QUEST});
    session(&store, "0e78", false, 5, &quest);
    session(&store, "0e79", false, 0, &quest);
    let mut skiff = keeping_carries(dir.path(), &store);
    let scratch = dir.path().join("scratch");
    skiff.scratch = Some(scratch.clone());
    let handover = through::handover(&scratch, QUEST, &skiff.machine);
    fs::create_dir_all(&handover).expect("the handover");
    // One left, was started where it went, and its carry failed at
    // the answer after.
    let on = ordered_from(&skiff, ("0e78", "skiff", "kestrel"), 10);
    let done = json!({"session": "0e78"});
    fs::write(handover.join("0e78.done.json"), done.to_string()).expect("its done file");
    fs::write(handover.join("0e78.started"), "0e78\nkestrel\nabc\n").expect("a mark");
    kept_failed(&skiff, ("0e78", &on), "answer");
    // One whose carry failed three hours ago said something here
    // since, and ended.
    let long_ago = ordered_from(&skiff, ("0e79", "skiff", "kestrel"), 180);
    kept_failed(&skiff, ("0e79", &long_ago), "push");
    looks(&skiff);
    let stands = stands(&skiff, &["0e78", "0e79"]);
    assert_eq!(
        stands["0e78"],
        json!({"is": "carried", "to": "kestrel"}),
        "one started elsewhere is carried there, and nothing more is said: {stands}"
    );
    assert_eq!(
        stands["0e79"]["is"], "ended",
        "one that said something here past its carry's hour ended here: {stands}"
    );
    assert!(
        stands["0e79"].get("carry").is_none(),
        "and an end says no carry beside it: {stands}"
    );
}
