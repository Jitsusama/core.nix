//! Why a session whose carry failed isn't started again, as whoever
//! ordered the carry is told it: said by the name of the machine.
//!
//! Each case has osprey's node fail the carry of HARBOR's session to
//! tern that WCJQSG ordered, on a road by which nothing is started,
//! and holds whole the why WCJQSG is told of it.

use super::super::carry_failed::{
    QUEST, arrival_answered, carried_on, carry_fails, harness_believes, holds_done, joined,
    judged_as_told, told_orderer, word_seen,
};
use super::super::*;
use super::{kept_as_its_own, named_osprey};

/// Osprey's node holding HARBOR's session, whose carry to tern
/// WCJQSG ordered and its record keeps as osprey's own, with the
/// session as the carry held it and when the carry began.
fn osprey_carrying(dir: &Path) -> (Shared<Memory>, Session, jiff::Timestamp) {
    let (mut osprey, session, began) = carried_on(dir, "WCJQSG");
    named_osprey(&mut osprey);
    kept_as_its_own(&osprey);
    (osprey, session, began)
}

/// The handover HARBOR's done file lies in on osprey.
fn handover(osprey: &Shared<Memory>) -> PathBuf {
    let scratch = osprey.scratch.as_ref().expect("it shares a scratch");
    through::handover(scratch, QUEST, &osprey.machine)
}

/// What `osprey` does once the carry `of` HARBOR's session, by the
/// session and when it began, failed at `step`, which said `why`.
async fn fails(
    osprey: &Shared<Memory>,
    of: (&Session, jiff::Timestamp),
    (step, why): (&str, &str),
) {
    tokio::time::timeout(PATIENCE, carry_fails(osprey, of, "WCJQSG", (step, why)))
        .await
        .expect("wanted the failing ended within its wait");
}

/// As [`fails`] at the share step, the hold 5e551011 naming the
/// session as its join does: once osprey has left its word and
/// waits on that hold, `meanwhile` is done, and then the hold goes.
async fn fails_waiting(
    dir: &Path,
    osprey: &Shared<Memory>,
    of: (&Session, jiff::Timestamp),
    meanwhile: impl Future<Output = ()>,
) {
    let join = joined(dir, "5e551011");
    let failing = carry_fails(osprey, of, "WCJQSG", ("share", "it failed"));
    tokio::pin!(failing);
    word_seen(osprey, &mut failing).await;
    meanwhile.await;
    fs::remove_file(dir.join("held").join("5e551011.json")).expect("its hold goes");
    drop(join);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("wanted the failing ended once no hold names the session");
}

/// Why HARBOR doesn't run again on osprey, as WCJQSG is told it once.
fn why_told(osprey: &Shared<Memory>) -> String {
    let told = told_orderer(osprey);
    let said = "Nothing was started on tern, and HARBOR doesn't run again on osprey: ";
    let Some((_, why)) = told.split_once(said) else {
        panic!("wanted WCJQSG told that HARBOR doesn't run again on osprey: {told}");
    };
    why.to_owned()
}

#[tokio::test]
async fn a_done_file_started_from_before_its_carry_failed_is_started_nowhere_on_the_machine_named()
{
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    fs::write(handover(&osprey).join("s-harbour.started"), "s-harbour\n")
        .expect("its start is marked");
    fails(&osprey, (&session, began), ("share", "it failed")).await;
    assert_eq!(
        why_told(&osprey),
        "its done file has been started from, or is gone, so it may run where that start \
         went, and nothing is started on osprey.",
        "wanted the machine nothing is started on said by its name"
    );
}

#[tokio::test]
async fn a_done_file_started_from_as_its_node_waits_is_started_nowhere_on_the_machine_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    let started = handover(&osprey).join("s-harbour.started");
    fails_waiting(dir.path(), &osprey, (&session, began), async {
        fs::write(started, "s-harbour\n").expect("its start is marked");
    })
    .await;
    assert_eq!(
        why_told(&osprey),
        "its done file has been started from, or is gone, so it may run where that start \
         went, and nothing is started on osprey.",
        "wanted the machine nothing is started on said by its name"
    );
}

#[tokio::test]
async fn a_session_seen_elsewhere_as_its_node_waits_is_started_nowhere_on_the_machine_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    fails_waiting(dir.path(), &osprey, (&session, began), async {
        let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                           "busy": true, "state": "working", "quest": QUEST,
                           "at": jiff::Timestamp::now().to_string()});
        let kept = osprey.store.put_presence("s-harbour", "tern", &there);
        kept.expect("tern's word of it is kept");
        judged_as_told(&osprey).await;
    })
    .await;
    assert_eq!(
        why_told(&osprey),
        "it is seen on tern by now, so nothing is started on osprey.",
        "wanted the machine nothing is started on said by its name"
    );
}

#[tokio::test]
async fn a_word_taken_away_as_its_node_waits_is_started_nowhere_on_the_machine_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    let word = handover(&osprey).join("s-harbour.carry-failed.json");
    fails_waiting(dir.path(), &osprey, (&session, began), async {
        fs::remove_file(word).expect("its word goes");
    })
    .await;
    assert_eq!(
        why_told(&osprey),
        "the word that its carry failed is gone from its handover, which a carry takes once \
         it holds its done file, so it may be started where that carry goes, and nothing is \
         started on osprey.",
        "wanted the machine nothing is started on said by its name"
    );
}

#[tokio::test]
async fn a_done_file_another_carry_holds_is_started_nowhere_on_the_machine_named() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    let _other = holds_done(&osprey, "s-harbour").expect("another carry holds it");
    fails(&osprey, (&session, began), ("share", "it failed")).await;
    assert_eq!(
        why_told(&osprey),
        "another carry holds its done file, so it may start it where it goes, and nothing \
         is started on osprey.",
        "wanted the machine nothing is started on said by its name"
    );
}

#[tokio::test]
async fn a_done_file_a_carry_takes_hold_of_as_its_node_waits_is_started_nowhere_on_the_machine() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    let unheld = handover(&osprey).join(".s-harbour.carry-held");
    fs::create_dir(&unheld).expect("a folder at the hold's name");
    let mut other = None;
    fails_waiting(dir.path(), &osprey, (&session, began), async {
        fs::remove_dir(unheld).expect("the folder goes");
        other = holds_done(&osprey, "s-harbour");
    })
    .await;
    assert_eq!(
        why_told(&osprey),
        "another carry holds its done file by now, so it may start it where it goes, and \
         nothing is started on osprey.",
        "wanted the machine nothing is started on said by its name"
    );
    // That carry held it until what was told was read.
    drop(other);
}

#[tokio::test(start_paused = true)]
async fn a_hold_that_still_names_a_session_is_said_on_its_machine_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    let _join = joined(dir.path(), "5e551011");
    fails(&osprey, (&session, began), ("push", "it failed")).await;
    assert_eq!(
        why_told(&osprey),
        format!(
            "the hold 5e551011 on osprey still names it {} s on, so nothing is started; \
             `mycelium holds 5e551011 end` ends that hold.",
            BACK_WITHIN.as_secs()
        ),
        "wanted the machine the hold is on said by its name"
    );
}

#[tokio::test]
async fn sessions_not_judged_again_are_said_on_their_machine_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    // Every judgement is held, as by a disk too busy to open the
    // presences, and the clock stepped past each wait for one.
    let (reading, _judging) = std::sync::mpsc::channel();
    let reads = osprey.store.hold_presences(reading);
    tokio::time::pause();
    let failing = tokio::spawn({
        let osprey = osprey.clone();
        async move {
            carry_fails(&osprey, (&session, began), "WCJQSG", ("push", "it failed")).await;
        }
    });
    let mut steps = 0;
    while !failing.is_finished() && steps < 8 * 32 {
        if steps % 32 == 0 {
            tokio::time::advance(JUDGED_WITHIN + Duration::from_millis(1)).await;
        }
        tokio::task::yield_now().await;
        steps += 1;
    }
    tokio::time::resume();
    let ran = tokio::time::timeout(PATIENCE, failing)
        .await
        .unwrap_or_else(|_| panic!("wanted the failing to end, {steps} steps in"));
    ran.expect("wanted the failing to run whole");
    drop(reads);
    assert_eq!(
        why_told(&osprey),
        format!(
            "the sessions on osprey weren't judged again within {} s, so whether it still \
             runs can't be told and nothing is started.",
            JUDGED_WITHIN.as_secs()
        ),
        "wanted the machine whose sessions weren't judged said by its name"
    );
}

#[tokio::test]
async fn a_harness_that_never_said_it_opens_on_an_unsent_start_is_said_of_its_machine_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    harness_believes(&osprey, &["push", "share"]);
    let unsent = arrival_answered(&osprey)
        .await
        .expect_err("wanted osprey to know no tern to start it on");
    let why = format!("HARBOR didn't start on tern: {unsent}");
    fails(&osprey, (&session, began), ("start", &why)).await;
    assert_eq!(
        why_told(&osprey),
        "the harness it last ran under never said it opens a log on the word of a start \
         that never left osprey, so starting it would only be refused; the word stays in \
         its handover for a harness that knows it.",
        "wanted the machine the start never left said by its name"
    );
}

#[tokio::test]
async fn carries_that_cant_be_read_are_said_kept_on_their_machine_by_name() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (osprey, session, began) = osprey_carrying(dir.path());
    fs::remove_file(&osprey.carries).expect("its record goes");
    fs::create_dir(&osprey.carries).expect("a folder stands where it was");
    fails(&osprey, (&session, began), ("share", "it failed")).await;
    assert_eq!(
        why_told(&osprey),
        "the carries kept on osprey couldn't be read (Is a directory (os error 21)), so \
         whether one of it is on its way can't be told.",
        "wanted the machine the carries are kept on said by its name"
    );
}
