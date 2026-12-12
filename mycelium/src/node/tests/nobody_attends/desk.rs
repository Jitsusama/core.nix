//! The tests of the word that nobody attends a session as the
//! person carries it from a machine where a person works, asked by
//! the person's own login at that machine's node: there each
//! session runs in a hold of its own, its node launches none and
//! keeps no record of seats, and the session writes its own
//! presence.

use super::super::starter_said::above_harbours_pi;
use super::*;

/// The other hold a desk holds, parked, its session gone, which the
/// book names no start of.
const OTHER: &str = "5e552022";

/// A desk's node under `dir`, skiff easing itself where a person
/// works, and what lets its holds' stand-ins go: its one session
/// runs in the hold [`HELD`], whose program is that session's own
/// pi, as of a session started held, beside [`OTHER`]. Its presence
/// says `says` too, given the folder its holds are kept in, and by
/// that its node sees it in the hold `seen`.
async fn a_desk(
    dir: &Path,
    says: fn(&Path) -> Value,
    seen: Option<&str>,
) -> (Shared<Memory>, LetGo) {
    let socket = dir.join("work.sock");
    let held = held_of(&socket);
    let (holder, sleeps) = holds_for_real(&held, HELD);
    let (other, others) = holds_for_real(&held, OTHER);
    let let_go = LetGo(vec![holder, sleeps, other, others]);
    records(&held, HELD, Some(P7003.cast_unsigned()));
    records(&held, OTHER, None);
    let desk = easing_skiff_with(&socket, &["remote"], &says(&held), &harbour_quests()).await;
    let session = listed(&desk, "s-harbour");
    assert_eq!(
        session.held.as_deref(),
        seen,
        "the hold its presence leads its node to: {:?}",
        session.presence
    );
    (desk, let_go)
}

/// The line `desk`, under `dir`, keeps of the person's carry of its
/// one session to tern, asked by the person's own login.
async fn persons_carry_kept(dir: &Path, desk: &Shared<Memory>) -> Value {
    let socket = dir.join("work.sock");
    asks_as_the_person(&socket);
    let mut asked = desk.clone();
    asked.client = Some(std::process::id().cast_signed());
    let steer = Request::Steer {
        address: "harbor".to_owned(),
        steer: json!({"act": "carry", "to": "tern", "from": "person"}),
        proven: false,
    };
    let told = answered(&asked, Ok(steer)).await;
    assert!(
        matches!(&told, Answer::Ok(Response::Steered { .. })),
        "its session is told the person's carry: {told:?}"
    );
    let line = carry_kept(&socket);
    assert_eq!(
        line["by"],
        json!("person"),
        "the one line its node kept is the person's carry's: {line}"
    );
    line
}

/// What a session that names its own hold says besides: nothing.
fn nothing_more(_held: &Path) -> Value {
    json!({})
}

// The lead's row of 12 December 2026: the person's carry was held
// through a room's node told by its maker's link's end, and nowhere
// as the person's own login asks it of a node where a person works.
// There the line of the person's carry keeps the word where the
// book keeps the start of the session's hold as one nobody attends.
#[tokio::test]
async fn a_desks_session_the_person_carries_keeps_that_nobody_attends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry, asked at a desk of a session whose hold nobody \
         attends, keeps that nobody attends it: {line}"
    );
}

// And where somebody attends that hold the line says nothing of who
// attends the session.
#[tokio::test]
async fn a_desks_session_the_person_carries_keeps_no_word_where_somebody_attends_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), nothing_more, Some(HELD)).await;
    booked_here(&desk, &asked_just_now(false));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        None,
        "the line of the person's carry, asked at a desk of a session whose hold somebody \
         attends, says nothing of who attends it: {line}"
    );
}

/// What a session says besides that names the wake file of
/// [`HELD`], the hold it runs in.
fn its_holds_wake(held: &Path) -> Value {
    json!({"wake": hold::wake(held, HELD)})
}

// A pi that a held session started runs below that session's pi,
// in its hold, and no look at its process proves that hold its
// own: a hold is the session's it was started for. The person's
// carry of the lower one reads its hold as its presence names it,
// by the wake file it was started with, so where nobody attends
// that hold its line keeps the word.
#[tokio::test]
async fn a_desks_session_below_anothers_pi_that_the_person_carries_keeps_the_word() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (desk, _let_go) = a_desk(dir.path(), its_holds_wake, Some(HELD)).await;
    // The hold's program is another session's pi, and this one's
    // runs below it.
    let socket = dir.path().join("work.sock");
    records(&held_of(&socket), HELD, Some(P7004.cast_unsigned()));
    above_harbours_pi(&desk, &socket);
    let session = listed(&desk, "s-harbour");
    assert_eq!(
        session.held.as_deref(),
        Some(HELD),
        "its presence leads its node to that hold still: {:?}",
        session.presence
    );
    booked_here(&desk, &asked_just_now(true));
    let line = Box::pin(persons_carry_kept(dir.path(), &desk)).await;
    assert_eq!(
        line.get("unattended"),
        Some(&json!(true)),
        "the line of the person's carry of a session whose pi runs below another's, in a \
         hold nobody attends, keeps that nobody attends it: {line}"
    );
}
