//! The tests of a carry's start asked under a name an earlier ask
//! went out by and was never answered: the first ask may have begun
//! where it went, so no later ask under that name proves that
//! nothing began, whether this node refuses it, places it nowhere
//! or has started again since, for the week a failed carry is
//! looked for.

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

/// Skiff as a run of its node started since: it remembers no name
/// an ask went out by, and counts a later carry's starts afresh.
fn started_again(skiff: &mut Shared<Memory>) {
    skiff.onces = Arc::default();
    skiff.carry_starts = Some(Arc::default());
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
        // As a later carry of the same done file counts its starts.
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

// The same finding: a node started again remembers no name, so a
// later carry's start under the name the first went out by read as
// a first ask, and the stop's refusal of it brought the session
// back beside the one tern may run. The record of carries keeps
// that the name went unanswered, and a start asked under it counts
// as gone to a link.
#[tokio::test]
async fn a_start_the_stop_refuses_under_a_name_left_unanswered_before_the_node_started_again() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eased(dir.path());
    tern_stands_fenced(&skiff);
    first_ask_goes_unanswered(&skiff).await;
    started_again(&mut skiff);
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
// today»: a start sent and never answered before this node last
// started was in neither its memory nor its book, so a later
// carry this node's placement answered nowhere read as never sent
// and brought its session back.
#[tokio::test]
async fn a_start_placed_nowhere_under_a_name_left_unanswered_before_brings_none_back() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    harness_knows_unsent(&skiff);
    tern_stands_ready(&skiff);
    first_ask_goes_unanswered(&skiff).await;
    started_again(&mut skiff);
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
    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("start", &why));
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

// What an earlier run kept is read as it stands: a line of the
// node's own that says the name went unanswered, said within the
// week a failed carry is looked for, counts a start under that name
// as gone to a link.
#[tokio::test]
async fn a_name_the_record_keeps_as_left_unanswered_this_week_proves_nothing_began_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    let line = unanswered_line(jiff::SignedDuration::from_hours(6 * 24));
    ordered::keep(&skiff.carries, &line).expect("the line is kept");
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        (stands_as(&skiff), held_kept(&skiff, began)),
        ((json!("failed"), json!("start")), 0),
        "its carry stands failed at its start and its session is owed none here"
    );
}

// And no longer: a line said over a week ago, by which time its
// carry is looked for no more, counts for nothing, so the stop's
// refusal of a start under that name began nowhere, as any first
// ask's does.
#[tokio::test]
async fn a_name_left_unanswered_over_a_week_ago_counts_for_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    let line = unanswered_line(jiff::SignedDuration::from_hours(8 * 24));
    ordered::keep(&skiff.carries, &line).expect("the line is kept");
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        (stands_as(&skiff), held_kept(&skiff, began)),
        ((json!("failed"), json!("start-unsent")), 1),
        "its carry stands failed with no start sent and its session is owed one here"
    );
}
