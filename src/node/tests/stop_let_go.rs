//! The tests of a carry a node carried on whose start the person's
//! stop of agents' starts refused on the node's own machine: the
//! start began nowhere, so the session is owed a start where it was,
//! which the stop holds back while it stands and a look asks once it
//! is let go.

use super::carry_failed::{
    QUEST, arose_kept, arrival_answered, carried_on, carry_fails, given_and_held,
    harness_knows_unsent, said_to, stands_as, tern_stands_ready, told_kept,
};
use super::*;

/// Skiff as its node carries on a carry it made itself, to ease its
/// machine, of HARBOR's session to tern: asking as an agent in the
/// fence, its starts counted toward the session, with tern ready and
/// the session's harness one that knows a start that never left.
pub(super) fn eased(dir: &Path) -> (Shared<Memory>, Session, jiff::Timestamp) {
    let (mut skiff, session, began) = carried_on(dir, "node@skiff");
    runs_commands(&mut skiff, dir);
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: Some("s-harbour".to_owned()),
        unfenced: None,
        sprouted_from: None,
    }));
    harness_knows_unsent(&skiff);
    tern_stands_ready(&skiff);
    (skiff, session, began)
}

/// The lines of skiff's record of carries that say the failed carry
/// of HARBOR's session ordered at `began` is owed a start here.
pub(super) fn held_kept(skiff: &Shared<Memory>, began: jiff::Timestamp) -> usize {
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    (kept.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .filter(|line| line["held"] == json!(format!("s-harbour:{began}")))
        .count()
}

/// Has skiff's carry of HARBOR's session fail at the start the
/// person's stop, made once the carry was kept, refuses here, and
/// answers the stop's refusal.
pub(super) async fn fails_at_a_start_the_stop_refused(
    skiff: &Shared<Memory>,
    (session, began): (&Session, jiff::Timestamp),
) -> String {
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let refused = tokio::time::timeout(PATIENCE, arrival_answered(skiff))
        .await
        .expect("the stop answers at once")
        .expect_err("the person's stop refuses an agent's start");
    assert!(
        refused.ends_with(starts::STOPPED_FOR_AN_AGENT),
        "in the stop's words: {refused}"
    );
    let why = format!("HARBOR didn't start on tern: {refused}");
    let failing = carry_fails(skiff, (session, began), "node@skiff", ("start", &why));
    tokio::time::timeout(PATIENCE, Box::pin(failing))
        .await
        .expect("what the node does of its failing ends in time");
    refused
}

/// Waits until skiff's record says `times` that it told of the
/// failed carry of HARBOR's session ordered at `began`.
async fn told_times(skiff: &Shared<Memory>, began: jiff::Timestamp, times: usize) {
    while told_kept(skiff, began) < times {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// A term of the mover's turn-on (10 December 2026): a node asks
// whether the person's stop stands before it tells a session to
// leave, but the session takes minutes to go, and a stop made
// meanwhile refused the carry's start here, before it was placed
// anywhere. That refusal was counted among no starts that began
// nowhere, so the carry stood failed at its start, by which a start
// may have been asked where it went, and nothing ever brought the
// session back. Nothing left this machine: the carry now stands as
// one whose start was never sent, the stop holds the session closed
// while it stands, and the record keeps that it is owed a start.
#[tokio::test]
async fn a_carrys_start_the_persons_stop_refused_here_began_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start-unsent")),
        "its carry stands failed by the step of a start that began nothing"
    );
    assert!(
        !dir.path().join("given").exists(),
        "the stop stands, so no holder is given anything"
    );
    assert_eq!(
        (told_kept(&skiff, began), held_kept(&skiff, began)),
        (1, 1),
        "it is told of once and kept as owed a start here"
    );
}

// Our council on the hold of a machine a carry failed at (000295,
// 11 December 2026): that step was kept as any start that began
// nowhere is, so a node easing its machine held tern for half an
// hour and said its carry failed there, of a stop the person made
// here and a room that was asked nothing. The record now keeps,
// beside the step, that the failure arose here.
#[tokio::test]
async fn a_start_the_persons_stop_refused_is_kept_as_a_failure_arisen_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("here"),
        "the stop is the person's, on this machine, and tern was asked nothing"
    );
}

// A carry asks its starts one after another, and one this node's
// placement answered nowhere says nothing for the next: where the
// person's stop refused a later one, the carry arose here, as the
// stop alone would have it, and every carry is held, the room the
// first was placed nowhere for among them.
#[tokio::test]
async fn a_carry_with_a_start_placed_nowhere_and_one_the_stop_refused_is_kept_as_arisen_here() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = carried_on(dir.path(), "node@skiff");
    runs_commands(&mut skiff, dir.path());
    declares_agent_fence(&skiff.declared, |_| {});
    skiff.vouched = Some(Arc::new(Vouched {
        by: By::Agent(crate::declared::Kind::Fence),
        charged: Some("s-harbour".to_owned()),
        unfenced: None,
        sprouted_from: None,
    }));
    harness_knows_unsent(&skiff);
    let nowhere = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    assert!(
        nowhere.starts_with("nowhere: "),
        "the first by its own placement: {nowhere}"
    );
    tern_stands_ready(&skiff);
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("here"),
        "the stop refused one of its starts, whatever placement said of another"
    );
}

// Our council on that mend (000264, 10 December 2026): the refusal
// was counted as begun nowhere for every start, but one asked again
// under a name whose first ask a machine answered nothing to may
// have begun where that first ask went, whatever the stop answers
// the second. Counted so, its session would be brought back here
// while it may run there. A first ask the stop refuses began
// nowhere; one asked again leaves that unsaid, as it did before.
#[tokio::test]
async fn a_start_asked_again_that_the_stop_refused_proves_nothing_began_nowhere() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, _began) = eased(dir.path());
    skiff
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let one = crate::carry::Done {
        session: "s-harbour".to_owned(),
        started_before: None,
    };
    let start = crate::carry::arriving(QUEST, "skiff", "tern", &one, None);
    let by = By::Agent(crate::declared::Kind::Fence);
    let starts = skiff.carry_starts.clone().expect("it carries a carry on");
    for (again, unbegun) in [(false, true), (true, false)] {
        let at = jiff::Timestamp::now().as_millisecond();
        let kept = starts::Kept {
            again,
            ..starts::Kept::asked(at, by, &start)
        };
        starts.asking();
        let refused = skiff
            .admitted(kept, 0)
            .await
            .expect_err("the stop refuses it");
        starts.answered(false);
        assert!(
            refused.ends_with(starts::STOPPED_FOR_AN_AGENT),
            "in the stop's words: {refused}"
        );
        assert_eq!(
            starts.none_left(),
            unbegun,
            "asked again {again}: whether every start of the carry began nowhere"
        );
    }
}

// The same term: once the person lets the stop go, the next look
// brings the session back as the carry's failing would have, by
// this run of the node or by one started since, and asks it to go
// on; while the stop stands a look does nothing of it and tells
// nobody again.
#[tokio::test]
async fn a_session_the_stop_held_closed_is_brought_back_once_the_stop_is_let_go() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began) = eased(dir.path());
    fails_at_a_start_the_stop_refused(&skiff, (&session, began)).await;
    assert_eq!(
        held_kept(&skiff, began),
        1,
        "its record keeps that its session is owed a start here"
    );
    // A node started since knows no failure as its own to tell of.
    skiff.kept_failed = Arc::default();
    skiff.settle_carries();
    skiff.settle_carries();
    assert!(
        !dir.path().join("given").exists() && told_kept(&skiff, began) == 1,
        "a look while the stop stands starts nothing and tells nothing more"
    );
    skiff.starts.resume().expect("the person lets the stop go");
    skiff.settle_carries();
    skiff.settle_carries();
    let telling = Box::pin(told_times(&skiff, began, 2));
    let (given, _let_go) = given_and_held(dir.path(), telling).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of it: {given:?}"
    );
    let said = said_to(&skiff, "HARBOR");
    let [asked] = said.as_slice() else {
        panic!("its session is asked once, however many looks follow: {said:?}");
    };
    assert_eq!(asked.intent, Some(Intent::Question), "so its turn starts");
    assert!(
        asked
            .text
            .contains("You run again here, on skiff, from your log"),
        "{}",
        asked.text
    );
    assert_eq!(
        (told_kept(&skiff, began), held_kept(&skiff, began)),
        (2, 1),
        "the record keeps that it was done, and holds it no more"
    );
}
