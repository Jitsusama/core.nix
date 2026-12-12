//! The tests of a carry's start asked under a name an earlier ask
//! went out by and was never answered: the first ask may have begun
//! where it went, so no later ask under that name proves that
//! nothing began, whether this node refuses it or places it
//! nowhere, where the carry that asks it began before the name was
//! left so.

use super::carry_failed::{
    QUEST, arrival_answered, carried_on, carry_fails, harness_knows_unsent, stands_as,
    tern_stands_ready,
};
use super::stop_let_go::{eased, fails_at_a_start_the_stop_refused, held_kept};
use super::*;

/// The name skiff's carry of HARBOR's session to tern asks its
/// start under.
fn its_name() -> String {
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    crate::carry::arriving(QUEST, "skiff", "tern", &one, None)
        .once
        .expect("a carry names its start")
}

/// Stands tern in skiff's realm as a machine ready to take a start
/// that declares the fences skiff does, so an agent's session in a
/// fence may land there.
fn tern_stands_fenced(skiff: &Shared<Memory>) {
    let tern = facts::Machine {
        state: Readiness::Ready,
        declared: Some(crate::declared::read(&skiff.declared).expect("skiff declares")),
        ..facts::measure("tern", &facts::Sources::nowhere())
    };
    skiff
        .store
        .put_machine(&tern)
        .expect("what it said is kept");
}

/// Has skiff ask the start of HARBOR's session of tern, which
/// stands ready, over a link that takes the ask and ends having
/// answered nothing.
async fn first_ask_goes_unanswered(skiff: &Shared<Memory>) {
    let carry = json!({"Carry": {"machine": "tern", "reopens": true}});
    let (mut lines, writing) = carried::carried(skiff, &carry).await;
    let mut arriving = std::pin::pin!(arrival_answered(skiff));
    let asked = carried::handed(&mut lines, &mut arriving).await;
    assert!(
        asked["asked"].get("Start").is_some(),
        "the start went to tern's link: {asked}"
    );
    drop(writing);
    drop(lines);
    let lost = tokio::time::timeout(PATIENCE, arriving)
        .await
        .expect("what became of it comes back")
        .expect_err("nothing started on tern");
    assert!(
        !crate::wire::nothing_started(&lost),
        "the first went unanswered: {lost}"
    );
}

/// Skiff past the hour its memory holds a name for, answering as
/// `beside`: the count of a carry told beside the first, before the
/// session left, which now asks its own start of the same done file.
fn asks_beside_an_hour_on(skiff: &mut Shared<Memory>, beside: Arc<CarryStarts>) {
    skiff.onces = Arc::default();
    skiff.carry_starts = Some(beside);
}

/// A line of the node's own that says a start under the carry's
/// name went unanswered, said `ago` before now.
fn unanswered_line(ago: jiff::SignedDuration) -> Value {
    let said = jiff::Timestamp::now()
        .checked_sub(ago)
        .expect("a time before now");
    json!({"unanswered": its_name(), "said": said.to_string()})
}

// Our council on the stop's mend (000266, 10 December 2026): a start
// asked again under a name left unanswered was counted as no
// nowhere, but the refusal itself let the name go, so the ask after
// it read as a first one and the stop's refusal of it as a start
// begun nowhere: its session would be brought back here while the
// first ask may have begun it on tern. A name stays one to ask
// again under however often this node refuses the ask again.
#[tokio::test]
async fn a_start_refused_here_as_it_is_asked_again_stays_one_to_ask_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, _began) = eased(dir.path());
    tern_stands_fenced(&skiff);
    first_ask_goes_unanswered(&skiff).await;
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    for ask in ["second", "third"] {
        // A count begun now, so the line the first ask left says
        // nothing to it: inside the hour the memory holds the name,
        // the memory alone makes this an ask again.
        skiff.carry_starts = Some(Arc::default());
        let refused = tokio::time::timeout(PATIENCE, arrival_answered(&skiff))
            .await
            .expect("the stop answers at once")
            .expect_err("the person's stop refuses an agent's start");
        assert!(
            refused.ends_with(starts::STOPPED_FOR_AN_AGENT),
            "in the stop's words: {refused}"
        );
        let newest = skiff.starts.newest(1);
        assert!(
            newest.first().is_some_and(|one| one.again),
            "the {ask} ask is booked as one asked again: {newest:?}"
        );
        let starts = skiff.carry_starts.clone().expect("it carries a carry on");
        assert!(
            !starts.none_left(),
            "so the {ask} ask proves nothing began nowhere"
        );
    }
}

// The same finding: the node's memory holds a name for an hour, so
// a start a carry told beside the first asks under that name past
// the hour read as a first ask, and the stop's refusal of it brought
// the session back beside the one tern may run. The record of
// carries keeps that the name went unanswered, and a start asked
// under it by a carry that began before then counts as gone to a
// link.
#[tokio::test]
async fn a_start_the_stop_refuses_under_a_name_a_carry_beside_it_left_unanswered() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eased(dir.path());
    tern_stands_fenced(&skiff);
    let beside = Arc::default();
    first_ask_goes_unanswered(&skiff).await;
    asks_beside_an_hour_on(&mut skiff, beside);
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start, which may have begun on tern"
    );
    assert_eq!(
        held_kept(&skiff, began),
        0,
        "so its session is owed no start here"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder is given anything"
    );
}

// What main said of it until 10 December 2026, «Nothing holds that
// today»: a start sent and never answered an hour before was in
// neither the node's memory nor its book, so a carry told beside
// that one, which this node's placement answered nowhere, read as
// never sent and brought its session back.
#[tokio::test]
async fn a_start_placed_nowhere_under_a_name_a_carry_beside_it_left_unanswered_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "QUAY");
    harness_knows_unsent(&skiff);
    tern_stands_ready(&skiff);
    let beside = Arc::default();
    first_ask_goes_unanswered(&skiff).await;
    asks_beside_an_hour_on(&mut skiff, beside);
    let tern = facts::Machine {
        state: Readiness::Unreachable,
        ..facts::measure("tern", &facts::Sources::nowhere())
    };
    skiff
        .store
        .put_machine(&tern)
        .expect("what it said is kept");
    let why = tokio::time::timeout(PATIENCE, arrival_answered(&skiff))
        .await
        .expect("it is answered with no link to wait on")
        .expect_err("no machine takes it");
    assert!(why.starts_with("nowhere"), "by its own placement: {why}");
    let why = format!("HARBOR didn't start on tern: {why}");
    let failing = carry_fails(&skiff, (&session, began), "QUAY", ("start", &why));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start")),
        "its carry stands failed at its start step"
    );
}

// What the record keeps is read as it stands: a line of the node's
// own that says the name went unanswered, said since this carry
// began, counts a start under that name as gone to a link.
#[tokio::test]
async fn a_name_the_record_keeps_as_left_unanswered_since_the_carry_began_proves_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    let line = unanswered_line(jiff::SignedDuration::ZERO);
    ordered::keep(&skiff.carries, &line).expect("the line is kept");
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        (stands_as(&skiff), held_kept(&skiff, began)),
        ((json!("failed"), json!("start")), 0),
        "its carry stands failed at its start and its session is owed none here"
    );
}

// Our council on the kept name (000267, 10 December 2026): a carry
// this node carries on takes only a done file written since that
// carry began, so a line said before a carry began speaks of an
// older leaving, since which the session ran here again. Counted
// for a week, it left such a session closed where the stop refused
// its start, though bringing it back only puts back what stood a
// minute before. A line said before this carry began counts for
// nothing.
#[tokio::test]
async fn a_name_left_unanswered_before_this_carry_began_counts_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let line = unanswered_line(jiff::SignedDuration::from_mins(1));
    let (skiff, session, began) = eased(dir.path());
    ordered::keep(&skiff.carries, &line).expect("the line is kept");
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        (stands_as(&skiff), held_kept(&skiff, began)),
        ((json!("failed"), json!("start-unsent")), 1),
        "its carry stands failed with no start sent and its session is owed one here"
    );
}

// The same by the road itself: the line this node keeps as a start
// goes unanswered says nothing to a carry that begins after it, so
// the stop's refusal of that carry's start began nowhere, as any
// first ask's does, and its session is owed its start here.
#[tokio::test]
async fn a_carry_begun_after_a_name_went_unanswered_is_owed_its_start_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eased(dir.path());
    tern_stands_fenced(&skiff);
    first_ask_goes_unanswered(&skiff).await;
    // A carry that begins now, the memory's hour gone by.
    skiff.onces = Arc::default();
    skiff.carry_starts = Some(Arc::default());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        (stands_as(&skiff), held_kept(&skiff, began)),
        ((json!("failed"), json!("start-unsent")), 1),
        "its carry stands failed with no start sent and its session is owed one here"
    );
}
