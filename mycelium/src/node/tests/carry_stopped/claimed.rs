//! A hold its node claimed to pack a session at rest, where the
//! carry it was claimed for didn't go: failed with nothing started
//! where it went, or left with no end kept by a node that stopped.
//!
//! No clock lifts a claim, and under one the hold's holder starts
//! nothing, so each road a carry ends by without its session landing
//! must give the hold back: the failed word said beside the done
//! file first, where one was written, so whatever starts the session
//! here reads that its carry failed; no pi started by the node, and
//! the session asked nothing, since it rests as it did. And while
//! its carry goes through, the claimed hold is the carry's to end:
//! no look lets it go as one a carried session left parked.

use super::super::carry_failed::{QUEST, carried_on, carry_fails, said_to, told_of, word_left};
use super::left_standing::{failures, handover, told_by_a_run_before, told_by_the_run};
use super::*;

/// The hold HARBOR's session rests parked in on skiff.
const HOLD: &str = "5e551011";

/// The word the run that packs it was laid under.
const WORD: &str = "packs-5e551011-1797600000000";

/// The mark of a claim on [`HOLD`] in skiff's folder of holds.
pub(in crate::node::tests) fn mark(skiff: &Shared<Memory>) -> PathBuf {
    skiff.held.join(format!("{HOLD}.claimed"))
}

/// Has HARBOR's session rest parked in [`HOLD`] on skiff, the hold
/// claimed for its carry as skiff's record keeps it, by this process
/// where the claimer `lives` and by one that runs no more where it
/// doesn't: a process of this number that began at another time.
/// The hold's holder is a stand-in that runs until what this gives
/// back is dropped, so an end of the hold ends a process of its own.
#[must_use]
pub(in crate::node::tests) fn claimed_for_its_carry(
    skiff: &Shared<Memory>,
    dir: &Path,
    lives: bool,
) -> LetGo {
    let (holder, program) = holds_for_real(&skiff.held, HOLD);
    let record = json!({
        "id": HOLD, "command": ["pi", "--session", "s-harbour"], "folder": dir,
        "holder": holder, "pid": 0, "parked": true,
        "since": "2026-11-28T06:00:00Z", "honours": ["claimed"], "claimed": WORD,
    });
    fs::write(skiff.held.join(format!("{HOLD}.json")), record.to_string())
        .expect("the hold's record is written");
    let kept = fs::read_to_string(&skiff.carries).expect("its record reads");
    let line: Value = serde_json::from_str(kept.lines().next().expect("the carry's line"))
        .expect("a line of its record");
    let at = line["at"].as_str().expect("when it was ordered");
    let pid = std::process::id();
    let began = receptor::started_at(pid).expect("this process began");
    let claim = json!({
        "carry": format!("s-harbour:{at}"), "run": WORD, "pid": pid,
        "pid_started": if lives { began } else { began + 1 },
    });
    fs::write(mark(skiff), claim.to_string()).expect("the claim is laid");
    LetGo(vec![holder, program])
}

/// What a carry's line says where its node packs its session.
fn packs() -> Value {
    json!({"held": HOLD, "packs": {"run": WORD, "life_s": 60}})
}

/// Has skiff's record say that its node packs the session of
/// HARBOR's carry, told by the run of the node that began at `run`.
pub(in crate::node::tests) fn packed_by(skiff: &Shared<Memory>, run: i64) {
    told_by_the_run(skiff, run, &packs());
}

// A carry that fails before any start was asked brings its session
// back: a pi started here on the failed word, and the session asked
// to go on. One the node packed never ran for its carry: it rests
// parked in its hold, which the node claimed. So the word is said,
// the claim lifted, and nothing started or asked; whoever ordered
// the carry hears that it rests where it did.
#[tokio::test]
async fn a_packed_session_whose_carry_fails_before_any_start_rests_parked_its_claim_lifted() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let _stand_ins = claimed_for_its_carry(&skiff, dir.path(), true);
    let why = "pi-carry failed: the snapshot was refused";

    let failing = carry_fails(&skiff, (&session, began), "WCJQSG", ("push", why));
    tokio::time::timeout(Duration::from_secs(60), failing)
        .await
        .expect("it ends with no wait on a session that closes nothing");

    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "the word is left beside its done file, for whatever starts it here"
    );
    assert!(
        !mark(&skiff).exists(),
        "the claim is lifted once the word stands, so the hold is its holder's again"
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    let said = said_to(&skiff, "WCJQSG");
    let [told] = said.as_slice() else {
        panic!("its orderer is told once: {said:?}");
    };
    let rests = "it rests parked on skiff as it did before the carry";
    assert!(told.text.contains(rests), "{rests}: {}", told.text);
    assert!(
        said_to(&skiff, "HARBOR").is_empty(),
        "and it is asked nothing"
    );
}

// A session carried off an agents' machine leaves its hold parked,
// and a look lets that hold go once the machine it went to holds
// the session. A packed session's hold reads the same from the
// moment it lands, and it is the carry's to end: what its session
// was owed here is sent after it and its marker retired first, and
// an end from under that would lose both. So the look passes it
// over while the claim stands, and takes it as any other once the
// claim is lifted.
#[tokio::test]
async fn a_claimed_hold_is_let_go_by_no_look_while_its_session_is_held_where_it_went() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, _session, _began) = carried_on(dir.path(), "node@skiff");
    skiff.processes = Arc::new((*skiff.processes).clone().unattended());
    // Told by this run, so no look takes it for a carry a stopped
    // node left with no end.
    told_by_the_run(&skiff, skiff.run.began, &packs());
    let _stand_ins = claimed_for_its_carry(&skiff, dir.path(), true);
    let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "quest": QUEST, mesh::HELD_AS: "e0d4",
                       "at": jiff::Timestamp::now().to_string()});
    skiff.store.start_elsewhere("s-harbour", "tern", there);
    skiff.read_sessions();
    let record = skiff.held.join(format!("{HOLD}.json"));

    skiff.settle_carries();

    assert!(
        !skiff.letting_go().contains(HOLD) && record.exists(),
        "a look lets no claimed hold go, though its session is held where it went"
    );
    fs::remove_file(mark(&skiff)).expect("the claim is lifted");
    skiff.settle_carries();
    let until = tokio::time::Instant::now() + Duration::from_secs(30);
    while record.exists() && tokio::time::Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        !record.exists(),
        "and once the claim is lifted the look lets it go as any hold left parked"
    );
}

// A node that stops between laying a claim and packing leaves a mark
// no process answers for and a session that was told nothing. The
// node started again finds no done file written since the carry: it
// lifts the claim and keeps the carry as failed at its tell step,
// which is told as any carry a stopped run left.
#[tokio::test]
async fn a_claim_a_stopped_node_left_on_a_session_never_packed_is_lifted_and_its_carry_failed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, _began) = carried_on(dir.path(), "node@skiff");
    fs::remove_file(handover(&skiff).join("s-harbour.done.json")).expect("it never left");
    told_by_a_run_before(&skiff, &packs());
    let _stand_ins = claimed_for_its_carry(&skiff, dir.path(), false);

    skiff.settle_carries();

    assert!(
        !mark(&skiff).exists(),
        "a claim whose claimer runs no more, on a session never packed, is lifted"
    );
    let kept = failures(&skiff);
    let [failure] = kept.as_slice() else {
        panic!("one failure is kept of its carry: {kept:?}");
    };
    assert_eq!(
        failure["step"],
        json!("tell"),
        "kept as failed before its session was told or packed: {failure}"
    );
    let why = failure["why"].as_str().unwrap_or_default();
    assert!(
        why.contains("stopped before it packed"),
        "and why says the node stopped before it packed the session: {why}"
    );
}

// Where the stopped node's pack had written the done file, the node
// started again keeps the carry as failed before any share, as it
// does of a session that packed itself, and what it does of that
// failure is what the node that laid the claim would have done: the
// word said, the claim lifted, nothing started.
#[tokio::test]
async fn a_claim_a_stopped_node_left_on_a_packed_session_is_lifted_once_the_word_is_said() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _session, began) = carried_on(dir.path(), "node@skiff");
    told_by_a_run_before(&skiff, &packs());
    let _stand_ins = claimed_for_its_carry(&skiff, dir.path(), false);

    skiff.settle_carries();
    skiff.settle_carries();
    tokio::time::timeout(Duration::from_secs(60), told_of(&skiff, began))
        .await
        .expect("the look tells of the carry it kept as failed");

    let kept = failures(&skiff);
    let [failure] = kept.as_slice() else {
        panic!("one failure is kept of its carry: {kept:?}");
    };
    assert_eq!(
        failure["step"],
        json!("push"),
        "kept as failed before any share: {failure}"
    );
    assert!(
        word_left(&skiff, "s-harbour").is_some(),
        "the word is left beside its done file"
    );
    assert!(
        !mark(&skiff).exists(),
        "and the claim is lifted once it stands"
    );
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
}
