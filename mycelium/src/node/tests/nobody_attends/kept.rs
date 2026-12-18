//! The tests of what keeps the word that nobody attends a session
//! once a start has said it, each of a place where one word of the
//! code could go with no case of the file above failing: the six
//! hand faults of 12 December 2026 that the cases of the library
//! passed over, each named by its number where its case stands.

use super::super::carried_beside::{
    as_its_links_end, skiff_session_saying_a_host, tells_its_session,
};
use super::super::starter_said::{sessions_in_its_hold, starter_kept_first};
use super::super::weighed::skiff_given_a_session;
use super::*;

// Fault 11. A hold that resumes a session a boot ended is given a
// line before that session stands there, of the old line's words
// and the hold's own. Where the old line said nothing of who
// attends the session and the node's book keeps the start of the
// hold that resumes it as one nobody attends, the new line says so:
// the book's word of a hold is the node's own, whatever an older
// line left out.
#[tokio::test]
async fn a_line_laid_as_a_hold_resumes_says_the_word_the_book_keeps_of_that_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let kept = json!({"ran": "none"});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &kept);
    let resumes = json!({"command": ["pi", "--session", "s-one"]});
    comes_back::holds(dir.path(), HELD, &resumes);
    booked_here(&skiff, &asked_just_now(true));
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "no start is asked beside the hold that resumes it"
    );
    let line = line(dir.path(), HELD).expect("the hold that resumes it has a line");
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "its line says nobody attends the session, as the book says of that hold, though \
         the old line said nothing: {line}"
    );
}

// Fault 13. The line laid as a hold resumes a session says the word
// by the old line alone where the book says nothing of that hold,
// as of one a hand began. Once the session stands there its line is
// made again at each look, from the book and from the line before:
// the line before still says the word, so the line does.
#[tokio::test]
async fn a_hold_whose_line_said_the_word_keeps_it_once_its_session_stands_there() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let skiff = booted(dir.path());
    let kept = json!({"ran": "none", "unattended": true});
    left_by_a_boot(&skiff, dir.path(), "o1", ("s-one", "LANE01"), &kept);
    let resumes = json!({"command": ["pi", "--session", "s-one"]});
    comes_back::holds(dir.path(), "n1", &resumes);
    assert!(
        looks_and_begins_none(&skiff, dir.path()).await,
        "no start is asked beside the hold that resumes it"
    );
    let none = json!({});
    comes_back::stands_in(&skiff.store, dir.path(), ("s-one", "LANE01"), "n1", &none);
    skiff.read_sessions();
    skiff.tell_idle();
    let line = line(dir.path(), "n1").expect("the hold it stands in has a line");
    assert_eq!(
        (&line["session"], &line["address"], line.get("unattended")),
        (&json!("s-one"), &json!("LANE01"), Some(&json!(true))),
        "the line made again with the session standing there keeps the word the line \
         before said, the book naming no start of that hold: {line}"
    );
}

// Fault 19. Where no person works, the arrival of a carry home told
// on a link's word is taken as the person's only where it is word
// for word the start that carry asks. That it says nobody attends
// its session only makes the start stricter, so one that says it is
// taken as the person's all the same.
#[tokio::test]
async fn an_arrival_home_that_says_nobody_attends_it_is_still_taken_as_the_persons() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let socket = dir.path().join("skiff").join("work.sock");
    let store = Memory::default();
    let _held = a_machine_made_by_tern(&store, &socket).await;
    let told = steered(&socket, "HARBOR", carried_to("tern"), true).await;
    assert!(told.is_ok(), "the carry home is told: {told:?}");
    let home = saying_nobody_attends(&arrival_of("s-harbour", "tern"));
    let (_, booked) = asked_and_booked(&socket, home, "unattended").await;
    assert_eq!(
        booked["by"],
        json!("Person"),
        "the arrival home that says nobody attends it is booked as the person's: {booked}"
    );
}

// Fault 27. A carry's line says nobody attends its session by the
// word `true` and no other: a line that says `false`, as a later
// build or a hand might write, brings its session back as one
// somebody attends, as a line with no such word does.
#[tokio::test]
async fn a_carrys_line_that_says_false_of_the_word_brings_its_session_back_attended() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, _began) = carried_on(dir.path(), "K3STR1");
    let at = jiff::Timestamp::now().to_string();
    let newest = json!({"at": at, "by": "K3STR1", "session": "s-harbour",
                        "address": "HARBOR", "quest": QUEST, "from": "skiff",
                        "to": "tern", "why": "skiff is short of memory",
                        "fence": "none", "unattended": false});
    ordered::keep(&skiff.carries, &newest).expect("the carry is kept");
    let back = serde_json::to_value(skiff.back_start("s-harbour")).expect("a start is JSON");
    assert_eq!(
        back.get("unattended"),
        None,
        "the start that brings back a session whose carry's line says `false` says \
         nothing of who attends it: {back}"
    );
}

/// How many lines the log of this thread holds, from its line
/// `since` on, that say the node kept a start as one nobody attends
/// because the hold it was asked from is.
fn said_marked_since(since: usize) -> usize {
    let said = crate::lines::said();
    (said.iter().skip(since))
        .filter(|one| one.contains("a start asked from the hold"))
        .count()
}

// Fault 30. The log says each start the node itself marked as one
// nobody attends, and by which hold: the one record of a word no
// asker said. A start that says the word already is left as it is,
// so the log says nothing of it, though it is asked from a hold the
// book keeps so; one that says nothing is marked, and the log says
// so once.
#[tokio::test]
async fn the_log_says_a_start_was_marked_by_its_askers_hold_only_where_the_node_marked_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _relayed) = asked_from_a_hold(dir.path()).await;
    booked_here(&skiff, &asked_just_now(true));
    let plain = Start {
        work: work(vec![Need::Machine("tern".to_owned())]),
        command: vec!["pi".to_owned()],
        ..start_of_skiff()
    };
    for (asked, marked) in [(plain.clone(), 1), (saying_nobody_attends(&plain), 0)] {
        let says = asked.unattended.said();
        let since = crate::lines::said().len();
        let by = (
            By::Agent(crate::declared::Kind::None),
            Some("s-asker".to_owned()),
        );
        let began = Box::pin(skiff.counted(by, asked, 0, Whither::Placed, None)).await;
        assert!(
            began.is_ok(),
            "tern's node answers it as started: {began:?}"
        );
        assert_eq!(
            said_marked_since(since),
            marked,
            "how often the log says the node marked a start asked from a hold nobody \
             attends, the start itself saying the word: {says}"
        );
    }
}

// Fault 31. A session that says a pi host holds it names no hold of
// its own, so the hold it runs in is read off this node's own
// record of sessions, where the node launches its machine's sessions. Where
// the book keeps that hold's start as one nobody attends, a fork of such a
// session is told so, and the line of a carry its session orders of itself
// keeps the word: a session is no more attended for saying a host holds it.
#[tokio::test]
async fn a_session_saying_a_host_holds_it_leaves_as_one_nobody_attends_where_its_session_is_kept_so()
 {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (mut machine, _session) = skiff_session_saying_a_host(dir.path(), &store).await;
    sessions_in_its_hold(&mut machine, &[("01b2", true)]);
    booked_here(&machine, &asked_just_now(true));
    let session = listed(&machine, "01b2");
    assert!(
        machine.runs_unattended(&session),
        "a fork of it is told nobody attends it, by the hold its node's record seats it \
         in: {:?}",
        session.presence
    );
    let said = json!({"act": ordered::ACT, "to": "tern", "why": "to spread load"});
    let by = ("7WRKR1", ForWhom::AHold(None, crate::declared::Kind::Fence));
    let judged =
        machine.carry_judged_from_here(&session, "7WRKR1", &said, by, json!({"itself": true}));
    let judged = judged.await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let line = judged.expect("its seat's carry of itself is judged").2;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "its carry's line keeps that nobody attends it, by the hold its node's record \
         seats it in: {line}"
    );
}

/// The line `machine`, skiff's node under `dir`, keeps of the person's
/// carry of its session 01b2 to tern, told to that session by the end of
/// the link of the machine that made it, its book keeping the start of the
/// hold [`HELD`] as one nobody attends where `unattended`.
async fn sessions_carry_told_kept(dir: &Path, machine: &Shared<Memory>, unattended: bool) -> Value {
    let asked = as_its_links_end(dir, machine);
    booked_here(&asked, &asked_just_now(unattended));
    let told = tells_its_session(&asked, "tern").await;
    machine
        .stopped
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        matches!(&told, Answer::Ok(Response::Steered { .. })),
        "its seat is told the person's carry: {told:?}"
    );
    starter_kept_first(dir).1
}

/// The line skiff's node keeps of the person's carry of its session 01b2 to
/// tern ([`sessions_carry_told_kept`]): a session that says a host holds
/// it, in a hold whose start the book keeps as one nobody attends where
/// `unattended`.
async fn persons_carry_kept(unattended: bool) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let (mut machine, _session) = skiff_session_saying_a_host(dir.path(), &store).await;
    sessions_in_its_hold(&mut machine, &[("01b2", true)]);
    sessions_carry_told_kept(dir.path(), &machine, unattended).await
}

// The word is the hold's start's, as the book keeps it: the line of
// the person's carry of a session whose hold somebody attends says
// nothing of who attends it, as a session's own carry's line says nothing
// there.
#[tokio::test]
async fn a_session_the_person_carries_from_a_hold_somebody_attends_keeps_no_such_word() {
    let line = Box::pin(persons_carry_kept(false)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry of a seat whose hold somebody attends says \
         nothing of who attends it: {line}"
    );
}

// Our finding of 12 December 2026: the line of the person's carry
// kept its session's starter and no word of who attends it, so a
// session nobody attends that the person moved arrived, and came
// back where its carry failed, as one somebody attends, and asked
// from then on at a window nobody is at. A move changes the machine
// a session runs on and nothing of who answers it, whoever asks the
// move.
#[tokio::test]
async fn a_session_the_person_carries_keeps_that_nobody_attends_it() {
    let line = Box::pin(persons_carry_kept(true)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a seat whose hold nobody attends keeps that \
         nobody attends it: {line}"
    );
}

/// The line skiff's node keeps of the person's carry of its session 01b2 to
/// tern ([`sessions_carry_told_kept`]), but of a session that says no host
/// holds it: one in a hold of its own, which its node reads off the
/// session's own process and off no record of sessions, the book keeping
/// that hold's start as one nobody attends where `unattended`.
async fn persons_carry_of_its_own_hold_kept(unattended: bool) -> Value {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let session = listed(&machine, "01b2");
    assert_eq!(
        session.held.as_deref(),
        Some(HELD),
        "its seat is read in a hold of its own: {:?}",
        session.presence
    );
    assert!(
        !machine.in_holds.sits("01b2", HELD),
        "its node's record of seats seats it nowhere, so that record answers for no hold \
         of it"
    );
    sessions_carry_told_kept(dir.path(), &machine, unattended).await
}

// The lead's row of 12 December 2026: the person's carry was held
// for a seat that says a host holds it alone, whose hold is read
// off its node's record of seats. A session in a hold of its own,
// as each is on a machine where a person works, is read by the
// other arm, and no case held that arm of the person's carry: its
// line keeps the word where the book keeps that hold's start as
// one nobody attends.
#[tokio::test]
async fn a_session_in_its_own_hold_that_the_person_carries_keeps_that_nobody_attends_it() {
    let line = Box::pin(persons_carry_of_its_own_hold_kept(true)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session in a hold of its own that nobody \
         attends keeps that nobody attends it: {line}"
    );
}

// And the word is that hold's start's, as the book keeps it: where
// somebody attends the hold, the line says nothing of who attends
// the session.
#[tokio::test]
async fn a_session_in_its_own_hold_that_the_person_carries_keeps_no_word_somebody_attends() {
    let line = Box::pin(persons_carry_of_its_own_hold_kept(false)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry of a session in a hold of its own that somebody \
         attends says nothing of who attends it: {line}"
    );
}
