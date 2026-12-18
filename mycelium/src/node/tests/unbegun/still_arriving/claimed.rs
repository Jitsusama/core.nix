//! The tests of a carry kept as failed at its answer step whose
//! session its node packed: the session rests here in a parked hold
//! claimed for that carry, which starts nothing while the claim
//! stands, and a start of it may have been asked where it went. So
//! the copy here is neither brought back nor ended as the carry
//! fails. The node asks the machine it went to, and that machine's
//! answer alone says which: none began there, and the session rests
//! here again, its claim lifted; it rests parked there in the hold
//! this carry's start was answered with, and the copy here is ended
//! as a carry that went through ends it; anything else, and the
//! copy stays claimed and the carry is asked after again.

use super::super::super::carry_stopped::claimed::{claimed_for_its_carry, mark, packed_by};
use super::*;

/// The hold tern answered the start of HARBOR's arrival with.
const THERE: &str = "0a1b2c3d";

/// What tern's node answers of an arrival whose session rests
/// there, in the parked hold `held`.
fn parked_there(held: &str) -> String {
    format!(
        "tern can't say that arrival began no session: the hold {held} here, parked, is its \
         arrival's or names it"
    )
}

/// Skiff's carry of HARBOR's session to tern that WCJQSG ordered,
/// its session packed by skiff's node, so it rests in a parked hold
/// claimed for the carry, by a claimer that `lives` or one that
/// runs no more; its start answered by tern with [`THERE`], and the
/// carry kept as failed at its answer step, which leaves the claim.
/// With it, when the carry began and the stand-ins of its hold.
async fn packed_and_failed_at_its_answer(
    dir: &Path,
    lives: bool,
) -> (Shared<Memory>, jiff::Timestamp, LetGo) {
    let (skiff, session, began) = carried_on(dir, "WCJQSG");
    harness_knows_unsent(&skiff);
    let run = skiff.run.began - i64::from(!lives);
    packed_by(&skiff, run);
    let stand_ins = claimed_for_its_carry(&skiff, dir, lives);
    let started = json!({"machine": "tern", "held": THERE, "folder": "/work", "attach": []});
    let started = serde_json::from_value(started).expect("what tern answered the start with");
    skiff.keep_started_there("s-harbour", &started);
    fs::write(
        handover_of(&skiff).join("s-harbour.started"),
        "s-harbour\ntern\n0a1b\n",
    )
    .expect("its start is marked");
    let why = "HARBOR never ran on tern";
    carry_fails(&skiff, (&session, began), "WCJQSG", ("answer", why)).await;
    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("answer")),
        "its carry stands failed at its answer step"
    );
    assert!(
        mark(&skiff).exists(),
        "a start of it may have been asked on tern, so the copy here stays claimed"
    );
    (skiff, began, stand_ins)
}

/// Whether nothing was started on skiff and its session asked
/// nothing: what holds of a packed session whatever came of its
/// carry.
fn rests_unstarted(skiff: &Shared<Memory>, dir: &Path) -> bool {
    !dir.join("given").exists() && said_to(skiff, "HARBOR").is_empty()
}

// The session landed: it rests parked on tern in the hold the
// carry's start made, and only the carry's wait to see it fell
// short. Tern's node says so in its no, and names that hold. The
// copy here is then the session's no more, and is ended as it is
// where the carry goes through; nothing is started here.
#[tokio::test]
async fn a_packed_sessions_copy_is_ended_once_where_it_went_says_it_rests_in_its_starts_hold() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began, _stand_ins) = packed_and_failed_at_its_answer(dir.path(), true).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;

    skiff.settle_carries();
    tern_says_no(&skiff, (&mut lines, &mut writing), &parked_there(THERE)).await;

    assert!(
        !mark(&skiff).exists(),
        "tern's node says the session rests in the hold its start was answered with, so \
         the claim on its copy here is ended"
    );
    assert!(
        rests_unstarted(&skiff, dir.path()),
        "and nothing is started here, nor its session asked anything"
    );
    assert_eq!(told_kept(&skiff, began), 1, "nor is anybody told again");
}

// A node started again holds the same of it: the hold tern answered
// the start with is beside the carry's line, and the claim names
// the carry on the hold itself, though the process that laid it
// runs no more.
#[tokio::test]
async fn a_node_started_again_ends_the_copy_a_stopped_run_packed_once_it_rests_where_it_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _began, _stand_ins) = packed_and_failed_at_its_answer(dir.path(), false).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;

    skiff.settle_carries();
    assert!(
        mark(&skiff).exists(),
        "the look lifts no claim of a carry whose failure is kept"
    );
    tern_says_no(&skiff, (&mut lines, &mut writing), &parked_there(THERE)).await;

    assert!(
        !mark(&skiff).exists(),
        "and tern's answer ends the copy the stopped run left claimed"
    );
    assert!(
        rests_unstarted(&skiff, dir.path()),
        "with nothing started here"
    );
}

// Any other no leaves the copy claimed, since none says where the
// session is: a hold parked there that isn't the one this carry's
// start made, or the arrival's hold running there yet. The carry is
// asked after again, as any answered no, and reads by tern's newest
// answer as it would unclaimed.
#[tokio::test]
async fn a_packed_sessions_copy_stays_claimed_and_asked_after_under_any_other_no() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _began, _stand_ins) = packed_and_failed_at_its_answer(dir.path(), true).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;

    skiff.settle_carries();
    let another = parked_there("5e55aa01");
    tern_says_no(&skiff, (&mut lines, &mut writing), &another).await;
    assert!(
        mark(&skiff).exists(),
        "a hold parked on tern that this carry's start didn't make ends no copy here"
    );

    passes(Duration::from_secs(61)).await;
    skiff.settle_carries();
    let runs = format!(
        "tern can't say that arrival began no session: the hold {THERE} here, running, is \
         its arrival's or names it"
    );
    tern_says_no(&skiff, (&mut lines, &mut writing), &runs).await;
    assert!(
        mark(&skiff).exists(),
        "nor does the start's own hold while it runs there"
    );
    assert_eq!(
        stands_as(&skiff),
        (json!("carrying"), Value::Null),
        "which reads as a carry under way"
    );
    assert!(
        rests_unstarted(&skiff, dir.path()),
        "and nothing is started here meanwhile"
    );

    passes(Duration::from_secs(121)).await;
    skiff.settle_carries();
    tern_says_no(&skiff, (&mut lines, &mut writing), &parked_there(THERE)).await;
    assert!(
        !mark(&skiff).exists(),
        "asked after again, the answer that it rests in that hold ends the copy"
    );
}

// Tern's yes that none began brings an unpacked session back by a
// pi started on the failed word. A packed one never left its hold:
// the word is said, the claim lifted, and it rests parked as it
// did, started by nothing and asked nothing; whoever ordered the
// carry is told so.
#[tokio::test]
async fn a_packed_session_rests_here_again_its_claim_lifted_once_where_it_went_says_none_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, began, _stand_ins) = packed_and_failed_at_its_answer(dir.path(), true).await;
    let (mut lines, mut writing) = carried(&skiff, &terns_end()).await;

    skiff.settle_carries();
    let asked = heard(&mut lines).await;
    assert_eq!(
        asked["asked"],
        json!({"Unbegun": {"session": "s-harbour", "held": THERE}}),
        "tern is asked after the hold it answered the start with"
    );
    let yes = json!({"ask": asked["ask"], "reply": {"Ok": "Noted"}});
    said(&mut writing, &yes).await;
    tokio::time::timeout(PATIENCE * 2, told_again(&skiff, began))
        .await
        .expect("whoever ordered the carry is told what came of tern's yes");

    assert_eq!(
        stands_as(&skiff),
        (json!("failed"), json!("start-unsent")),
        "its carry stands failed by the step that says nothing began where it went"
    );
    let word = word_left(&skiff, "s-harbour").expect("its word is left in its handover");
    assert_eq!(
        word["step"],
        json!("start-unsent"),
        "the word beside its done file says so, for whatever starts it here"
    );
    assert!(
        !mark(&skiff).exists(),
        "and the claim is lifted once that word stands"
    );
    assert!(
        rests_unstarted(&skiff, dir.path()),
        "no pi is started for a session that rests in its hold, and it is asked nothing"
    );
    let told = said_to(&skiff, "WCJQSG");
    let last = told.last().expect("its orderer is told");
    let rests = "it rests parked on skiff as it did before the carry";
    assert!(last.text.contains(rests), "{rests}: {}", last.text);
}
