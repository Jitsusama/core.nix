//! The tests of how a carry kept as failed at its answer step reads
//! while the machine it went to says the hold its arrival started
//! in still runs there. Nothing has said that such a carry failed:
//! no refusal of that machine's, no end of the arrival, so it reads
//! as carrying, by that machine's newest answer alone.
//!
//! And of one whose own wait heard that machine say its arrival
//! began no session: its failed line says the failure arose where
//! it went, and the node asks after it as it keeps that, by no look.

use super::*;

mod claimed;

/// What tern's node answers an ask after an arrival whose hold
/// still runs there.
pub(super) const HOLD_RUNS_THERE: &str = "tern can't say that arrival began no session: the hold \
                                          0a1b here, running, is its arrival's or names it";

/// What it answers once that hold has gone and a session of the
/// arrival's was present there.
const WAS_PRESENT_THERE: &str = "tern can't say that arrival began no session: a session of \
                                 it was present here, so its arrival began one";

/// Answers the ask after HARBOR's arrival that skiff's look hands
/// tern's link with the no `why`, and waits until skiff has taken
/// the answer.
pub(super) async fn tern_says_no(
    skiff: &Shared<Memory>,
    (lines, writing): (&mut Lines<BufReader<OwnedReadHalf>>, &mut OwnedWriteHalf),
    why: &str,
) {
    let asked = heard(lines).await;
    assert!(
        asked["asked"].get("Unbegun").is_some(),
        "tern is asked after the arrival: {asked}"
    );
    let no = json!({"ask": asked["ask"], "reply": {"Err": why}});
    said(writing, &no).await;
    asks_in(skiff).await;
}

// A carry whose wait to see its session run was cut short, as by its
// node's stop, is kept as failed at its answer step though the
// arrival it started is still under way where it went. It read as
// failed from then on, beside an arrival that could land. The node
// asks that machine after it at each look, and what that machine
// says of its own holds is what the carry reads by: carrying while
// the arrival's hold runs, and failed again once an answer no
// longer says so. Whichever it reads, only that machine's yes that
// none began starts the session here again.
#[tokio::test]
async fn a_carry_kept_as_failed_reads_carrying_while_its_arrivals_hold_runs_where_it_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    skiff.settle_carries();
    tern_says_no(&skiff, (&mut lines, &mut writing), HOLD_RUNS_THERE).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("carrying"), Value::Null),
        "tern's node says the arrival's hold still runs, so nothing has said the carry failed"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and no holder is given anything to start here"
    );
    assert_eq!(told_kept(&skiff, began), 1, "nor is anybody told again");
    passes(Duration::from_secs(61)).await;
    skiff.settle_carries();
    tern_says_no(&skiff, (&mut lines, &mut writing), WAS_PRESENT_THERE).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "an answer that no longer says the hold runs takes the earlier one back"
    );
    assert!(
        !dir.path().join("given").exists(),
        "and still nothing is started here: tern never said that none began"
    );
}

// A machine whose node has a start of the session in hand says so,
// in words the node asking has never met. It reads them as it reads
// every no: nothing is started here, nobody is told again, and the
// carry is asked after once more a minute on and no sooner.
#[tokio::test]
async fn a_no_that_a_start_is_in_hand_starts_none_here_and_is_asked_after_again_a_minute_on() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began) = failed_at_its_answer(dir.path(), "tern").await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;
    let in_hand = "tern can't say that arrival began no session: a start of it is in hand here";
    skiff.settle_carries();
    tern_says_no(&skiff, (&mut lines, &mut writing), in_hand).await;
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start here"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "its carry stands failed at the step it did"
    );
    assert_eq!(told_kept(&skiff, began), 1, "nor is anybody told again");
    passes(Duration::from_secs(55)).await;
    assert!(
        a_look_hands_nothing(&skiff, &mut lines).await,
        "short of a minute on it is asked after by no look"
    );
    passes(Duration::from_secs(6)).await;
    skiff.settle_carries();
    tern_says_no(&skiff, (&mut lines, &mut writing), in_hand).await;
    assert!(
        !dir.path().join("given").exists(),
        "and asked after again, it is answered the same and nothing is started"
    );
}

/// Skiff's carry of HARBOR's session to tern that WCJQSG ordered
/// fails at its answer step, its start marked beside its done file
/// as begun on tern, as the task that carried it on ends it: told
/// as the node itself, and failed as one whose starts were counted,
/// its own failed line saying where the failure `arose`. With it,
/// the node as it tells and when the carry began.
async fn fails_at_its_answer_arisen(
    dir: &Path,
    arose: Option<crate::carry::Arose>,
) -> (Shared<Memory>, jiff::Timestamp, LinkLines) {
    let (mut skiff, session, began) = carried_on(dir, "WCJQSG");
    harness_knows_unsent(&skiff);
    fs::write(
        handover_of(&skiff).join("s-harbour.started"),
        "s-harbour\ntern\n0a1b\n",
    )
    .expect("its start is marked");
    let link = carried(&skiff, &terns_end()).await;
    let telling = skiff.clone();
    let starts = Arc::new(CarryStarts::default());
    starts.failed_arose(arose);
    skiff.carry_starts = Some(starts);
    let failed = ("answer".to_owned(), "HARBOR never ran on tern".to_owned());
    let ended = Err(Some(&failed));
    let sessions = std::slice::from_ref(&session);
    skiff
        .carried_on_ended(&telling, sessions, (QUEST, "tern"), "WCJQSG", began, ended)
        .await;
    assert_eq!(
        stands_as(&telling),
        (json!("failed"), json!("answer")),
        "its carry stands failed at its answer step"
    );
    (telling, began, link)
}

/// The lines of tern's link with skiff, to read and to write.
type LinkLines = (Lines<BufReader<OwnedReadHalf>>, OwnedWriteHalf);

// A carry whose own wait was told by the machine it went to that
// its arrival began no session fails at its answer step, its failed
// line saying the failure arose there. Its session runs on neither
// machine, and the node's looks come a minute apart. So the node
// asks that machine after the carry as it keeps the failure, by no
// look, and on that machine's yes runs the session here again.
#[tokio::test]
async fn a_carry_whose_failure_arose_where_it_went_is_asked_after_as_it_is_kept_by_no_look() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let there = Some(crate::carry::Arose::There);
    let (skiff, began, (mut lines, mut writing)) =
        fails_at_its_answer_arisen(dir.path(), there).await;
    assert_eq!(
        arose_kept(&skiff),
        json!("there"),
        "its failure is kept as arisen where it went"
    );
    assert!(
        asks_out(&skiff),
        "and tern is asked after its arrival with no look at the carries"
    );
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Unbegun": {"session": "s-harbour"}}),
        "by its session"
    );
    let yes = json!({"ask": asked["ask"], "reply": {"Ok": "Noted"}});
    said(&mut writing, &yes).await;
    comes_back_unbegun(&skiff, dir.path(), began).await;
}
