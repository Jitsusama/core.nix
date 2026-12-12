//! The tests of a whole carry's second start, its quest's own trees',
//! at the node that carries the carry on, by what became of the
//! starts it asked before: where each began nowhere the trees aren't
//! sent on alone, so nothing of the carry begins where it went and
//! its session runs again where it was.

use super::carry_failed::{
    QUEST, arose_kept, arrival_answered, carried_on, carry_fails, given_and_held,
    harness_knows_unsent, stands_as, tern_stands_ready,
};
use super::*;

/// Skiff carrying HARBOR's carry to tern on for the cell that
/// ordered it, its session's harness one that knows a start that
/// never left, and tern standing ready in its realm.
fn carrying(dir: &Path) -> (Shared<Memory>, Session, jiff::Timestamp) {
    let carrying = carried_on(dir, "JETTY1");
    harness_knows_unsent(&carrying.0);
    tern_stands_ready(&carrying.0);
    carrying
}

/// What tern's node refuses a session's arrival in once it holds all
/// the sessions it may, before it begins it.
fn declined() -> String {
    format!("tern{DECLINED_NOW}tern holds the 1 sessions it holds at most")
}

/// What skiff's node answers the start of HARBOR's quest's own trees
/// on tern, asked as its carry asks it.
async fn trees_answered(skiff: &Shared<Memory>) -> Result<Response, String> {
    let one = crate::carry::Done {
        session: QUEST.to_owned(),
        started_before: None,
    };
    let start = crate::carry::arriving(QUEST, "skiff", "tern", &one, None);
    match answered(skiff, Ok(Request::Start(start))).await {
        Answer::Ok(response) => Ok(response),
        Answer::Err(why) => Err(why),
        Answer::Refused(refused) => Err(refused.why),
    }
}

/// How many of the starts skiff's node placed on tern weigh there
/// now.
fn weighs_on_tern(skiff: &Shared<Memory>) -> u32 {
    let machines = skiff.machines();
    let now = jiff::Timestamp::now();
    let loads = (skiff.lock().starts).loads(&machines, std::iter::empty(), now);
    loads.get("tern").map_or(0, |load| load.placed)
}

/// Tern's end of the link, as [`carried::carried`] opens it.
type Link = (
    tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
    tokio::net::unix::OwnedWriteHalf,
);

/// Tern's end of its link with skiff, which stands while it is held.
async fn terns_link(skiff: &Shared<Memory>) -> Link {
    let carry = json!({"Carry": {"machine": "tern", "reopens": true}});
    carried::carried(skiff, &carry).await
}

/// Has skiff ask the arrival of HARBOR's session of tern's link,
/// which answers that tern's node declined it before it began it,
/// and answers those words as skiff's node hands them back.
async fn session_declined((lines, writing): &mut Link, skiff: &Shared<Memory>) -> String {
    let mut arriving = std::pin::pin!(arrival_answered(skiff));
    let asked = carried::handed(lines, &mut arriving).await;
    let answer = json!({"ask": asked["ask"], "reply": {"Err": declined()}});
    carried::said(writing, &answer).await;
    tokio::time::timeout(PATIENCE, arriving)
        .await
        .expect("what became of it comes back")
        .expect_err("nothing started on tern")
}

// A term of the mover's turn-on (10 December 2026): a whole carry
// asks two starts of the machine it goes to, its session's and its
// quest's own trees'. A room that filled while the session left
// refuses the session's arrival before it begins it, and still
// begins the trees', which take no session's room. This node placed
// the trees there wherever its own count still read a place, so a
// start of the carry began, and the session stayed closed here and
// started nowhere. Where each start the carry asked before began
// nowhere, the trees' start is asked of no machine and counted so:
// the carry is kept as one with no start sent, and its session runs
// again where it was.
#[tokio::test]
async fn a_carry_whose_session_began_nowhere_sends_no_trees_on_alone() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carrying(dir.path());
    let mut link = terns_link(&skiff).await;
    let refused = session_declined(&mut link, &skiff).await;
    let weighed = weighs_on_tern(&skiff);
    let trees = tokio::select! {
        biased;
        handed = carried::heard(&mut link.0) => {
            panic!("tern's link is handed the trees' start: {handed}")
        }
        trees = trees_answered(&skiff) => trees.expect_err("the trees aren't started"),
    };
    assert!(
        trees.contains("began nowhere"),
        "the trees' start is refused as one sent on alone: {trees}"
    );
    assert_eq!(
        weighs_on_tern(&skiff),
        weighed,
        "trees asked of no link weigh on tern no longer"
    );
    let why = format!(
        "HARBOR didn't start on tern: {refused}; {QUEST} didn't start on tern: {trees}; what \
         didn't start stays in the handover, for the person's carry to start"
    );
    let failing = carry_fails(&skiff, (&session, began), "JETTY1", ("start", &why));
    let (given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        given[given.len() - 3..],
        ["pi", "--session", "s-harbour"],
        "its holder is given pi's bare resume of the session: {given:?}"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start-unsent")),
        "its carry stands failed by the step of a start that began nothing"
    );
    assert_eq!(
        arose_kept(&skiff),
        json!("there"),
        "tern refused its session, and trees left alone after that say nothing wider"
    );
}

// The trees' start so left alone says nothing of its own of where
// the carry failed: it began nowhere for what refused the starts
// before it. It was counted as a start this node refused, so the
// carry of a session placement here had no machine for, its trees
// placed since and left alone, was kept as arisen here, and a look
// to ease this machine held every carry for it (our council,
// 000297, 11 December 2026). It is counted as the starts before it
// were: the carry is kept as placed on no machine.
#[tokio::test]
async fn trees_left_alone_after_a_start_placed_nowhere_leave_the_carry_unplaced() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "JETTY1");
    harness_knows_unsent(&skiff);
    let nowhere = arrival_answered(&skiff)
        .await
        .expect_err("skiff knows no tern to start it on");
    assert!(
        nowhere.starts_with("nowhere: "),
        "the session's start by skiff's own placement: {nowhere}"
    );
    tern_stands_ready(&skiff);
    let trees = tokio::time::timeout(PATIENCE, trees_answered(&skiff))
        .await
        .expect("the trees' start is answered with no link to wait on")
        .expect_err("the trees aren't started");
    assert!(
        trees.contains("began nowhere"),
        "placed on tern since, the trees' start is refused as one sent on alone: {trees}"
    );
    let why =
        format!("HARBOR didn't start on tern: {nowhere}; {QUEST} didn't start on tern: {trees}");
    let failing = carry_fails(&skiff, (&session, began), "JETTY1", ("start", &why));
    let (_given, _let_go) = given_and_held(dir.path(), Box::pin(failing)).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("unplaced"),
        "placement had no tern for its session, and its trees said nothing more"
    );
}

// What that leaves as it was: the trees of a carry that asked no
// start before them, as one that told no session asks, and
// those of a carry of which a start began, though another began
// nowhere, are asked of the machine the carry goes to.
#[tokio::test]
async fn a_carrys_trees_are_asked_where_no_start_or_one_that_began_came_before() {
    for one_began in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _session, _began) = carrying(dir.path());
        let mut link = terns_link(&skiff).await;
        if one_began {
            session_declined(&mut link, &skiff).await;
            // A second session of the carry started on tern.
            let starts = skiff.carry_starts.clone().expect("it carries a carry on");
            starts.asking();
            starts.sent();
            starts.answered(true);
        }
        let mut trees = std::pin::pin!(trees_answered(&skiff));
        let asked = carried::handed(&mut link.0, &mut trees).await;
        assert!(
            asked["asked"].get("Start").is_some(),
            "the trees' start went to tern's link, a start begun before it or none asked \
             ({one_began}): {asked}"
        );
    }
}
