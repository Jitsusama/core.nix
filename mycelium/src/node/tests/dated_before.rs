//! What a node says of a told session at rest here whose done file
//! is dated before its carry was ordered.
//!
//! By the clock such a done file is an earlier carry's, so a node
//! whose carry failed before any start brings nothing back from it.
//! Written after this machine's clock went back, the carry's own
//! done file is dated so too: its session carried, ended here and is
//! started nowhere. The node can't tell the two apart, so it tells
//! whoever ordered the carry how the file is dated, what it may be
//! where the clock went back and what starts the session, or, where
//! no person's login stands, what starts it from no other machine.

use super::carry_failed::{QUEST, carried_on, carry_fails, said_to, told_orderer};
use super::unbegun::handover_of;
use super::*;

/// Why a carry fails for a session whose done file it never waited
/// on.
const LATE: &str = "HARBOR didn't carry its work in time";

/// Why the carry laid here failed, as a carry says it of a session
/// whose done file it waited out as an earlier carry's.
const DATED: &str = "HARBOR didn't carry its work in time; HARBOR's done file in the handover is \
                     dated before this carry was ordered, so it was waited on as one an earlier \
                     carry left; where this machine's clock went back since, it may be this \
                     carry's";

/// Skiff as `carried_on` hands it for WCJQSG's order, HARBOR's done
/// file saying it was written an hour before that order; with its
/// session and what the node says of the two times.
fn dated_before(dir: &Path) -> (Shared<Memory>, Session, jiff::Timestamp, String) {
    let (skiff, session, began) = carried_on(dir, "WCJQSG");
    an_hour_before(&skiff, "s-harbour", began);
    (skiff, session, began, read_of("HARBOR", began))
}

/// Writes the done file of the session `id` in skiff's handover,
/// saying it was written an hour before `began`.
fn an_hour_before(skiff: &Shared<Memory>, id: &str, began: jiff::Timestamp) {
    let at = began - jiff::SignedDuration::from_hours(1);
    let done = json!({"session": id, "at": at.to_string()});
    let file = handover_of(skiff).join(format!("{id}.done.json"));
    fs::write(file, done.to_string()).expect("its done file says so");
}

/// What skiff's node says first of the session that goes by
/// `address`, at rest over a done file dated `at`, before its carry
/// was ordered at `began`.
fn read_at(address: &str, (at, began): (jiff::Timestamp, jiff::Timestamp)) -> String {
    let said = |at: jiff::Timestamp| at.strftime("%Y-%m-%d %H:%M:%SZ").to_string();
    format!(
        " Nothing was started on tern, and {address} doesn't run again on skiff: its done \
         file is dated {}, before this carry was ordered at {}, so nothing is started from \
         it as this carry's. Where skiff's clock went back between the two, it may be \
         this carry's; where it didn't, it is an earlier carry's and holds nothing the \
         session did since.",
        said(at),
        said(began)
    )
}

/// [`read_at`] of a done file dated an hour before `began`.
fn read_of(address: &str, began: jiff::Timestamp) -> String {
    let at = began - jiff::SignedDuration::from_hours(1);
    read_at(address, (at, began))
}

/// `read`, and after it the call skiff's node says starts the
/// session where a person works.
fn with_the_call(read: &str) -> String {
    format!(
        "{read} Either way `mycelium carry {QUEST} --to tern`, typed on skiff in the \
         person's own login while no session of {QUEST} runs there, starts it on tern \
         from that file."
    )
}

/// Has JETTYS's session stand on skiff and end there, told for the
/// carry ordered at `began` beside HARBOR's, its done file dated an
/// hour before that. The session as the carry held it.
fn jetty_rests_too(skiff: &Shared<Memory>, began: jiff::Timestamp) -> Session {
    present(skiff, "s-jetty", "JETTYS");
    let session = (skiff.lock().state.sessions().into_iter())
        .find(|one| one.id == "s-jetty")
        .expect("its session stands here");
    an_hour_before(skiff, "s-jetty", began);
    let ended = json!({"session": "s-jetty", "addresses": ["JETTYS"], "fence": "none"});
    skiff.store.start_here("s-jetty", ended, false);
    skiff.read_sessions();
    session
}

/// What WCJQSG is told whole of a carry that failed as `why` says,
/// `more` after it.
fn whole(why: &str, more: &str) -> String {
    format!(
        "The carry of HARBOR ({QUEST}) to tern that you ordered failed at its push step, \
         and skiff's node carries it no further: {why}.{more}"
    )
}

/// What skiff tells WCJQSG once the carry fails at its push, saying
/// `why`.
async fn told(
    skiff: &Shared<Memory>,
    (session, began): (&Session, jiff::Timestamp),
    why: &str,
) -> String {
    let failing = carry_fails(skiff, (session, began), "WCJQSG", ("push", why));
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends, nothing to wait for");
    told_orderer(skiff)
}

/// What skiff tells WCJQSG once the carry of `both`, ordered at
/// `began`, fails at its push, saying [`DATED`].
async fn told_of_both(skiff: &Shared<Memory>, both: &[Session], began: jiff::Timestamp) -> String {
    let failed = ("push".to_owned(), DATED.to_owned());
    let orderer = ("WCJQSG", None);
    let ended = Err(Some(&failed));
    let failing = skiff.carried_on_ended(skiff, both, (QUEST, "tern"), orderer, began, ended);
    tokio::time::timeout(PATIENCE, failing)
        .await
        .expect("it ends, nothing to wait for");
    told_orderer(skiff)
}

/// Fails the carry of `sessions`, ordered at `began`, at its push,
/// saying `why`, while no judgement of skiff's sessions ends, and
/// waits the failing out.
async fn fails_unjudged(
    skiff: &Shared<Memory>,
    (sessions, began): (Vec<Session>, jiff::Timestamp),
    why: &'static str,
) {
    // A disk too busy to open the presences holds every judgement.
    let (reading, _judging) = std::sync::mpsc::channel();
    let reads = skiff.store.hold_presences(reading);
    tokio::time::pause();
    let node = skiff.clone();
    let failing = tokio::spawn(async move {
        let failed = ("push".to_owned(), why.to_owned());
        let (orderer, ended) = (("WCJQSG", None), Err(Some(&failed)));
        node.carried_on_ended(&node, &sessions, (QUEST, "tern"), orderer, began, ended)
            .await;
    });
    // Time passes a judgement's wait at a step until the failing
    // ends, eight steps at the most.
    let mut passed = 0;
    while passed < 8 && !failing.is_finished() {
        tokio::time::advance(JUDGED_WITHIN + Duration::from_millis(1)).await;
        for _ in 0..32 {
            tokio::task::yield_now().await;
        }
        passed += 1;
    }
    tokio::time::resume();
    let ended = tokio::time::timeout(PATIENCE, failing).await;
    ended
        .expect("it ends once the judgements it asked weren't made")
        .expect("it runs whole");
    drop(reads);
}

// A clock set back an hour between a carry's order and its session's
// done file leaves this: the session ended here, its done file dated
// before the order. Told only that the session was late, whoever
// ordered the carry would read nothing of where it rests.
#[tokio::test]
async fn a_done_file_dated_before_its_carry_is_told_with_the_call_that_starts_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began, read) = dated_before(dir.path());
    let told = told(&skiff, (&session, began), DATED).await;
    assert_eq!(told, whole(DATED, &with_the_call(&read)));
    assert!(
        !dir.path().join("given").exists(),
        "no holder is given anything to start"
    );
    assert!(
        said_to(&skiff, "HARBOR").is_empty(),
        "and the session is asked nothing"
    );
    let logged = crate::lines::said_holding(
        "HARBOR, whose carry to tern failed at its push step, rests closed here, and this \
         node starts nothing for it: its done file is dated",
    );
    assert_eq!(logged.len(), 1, "the log says so once: {logged:?}");
}

// Two sessions told for one carry are late over done files dated
// before it: HARBOR's runs here still and JETTYS's rests. A look
// that ended at the first it says nothing of would leave JETTYS's
// told to nobody.
#[tokio::test]
async fn one_at_rest_is_told_of_behind_one_that_runs_here_still() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, harbor, began, _) = dated_before(dir.path());
    let both = [harbor, jetty_rests_too(&skiff, began)];
    present(&skiff, "s-harbour", "HARBOR");
    let told = told_of_both(&skiff, &both, began).await;
    let rests = with_the_call(&read_of("JETTYS", began));
    assert!(
        told.ends_with(&rests),
        "JETTYS's, at rest, is told of: {told}"
    );
    assert!(
        !told.contains("HARBOR doesn't run again"),
        "and HARBOR's, which runs here, isn't: {told}"
    );
}

// HARBOR's done file was started from, so nothing is looked at for
// it. A look that ended there would leave JETTYS's, told beside it
// and at rest, told to nobody.
#[tokio::test]
async fn one_at_rest_is_told_of_behind_one_whose_done_file_was_started_from() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, harbor, began, _) = dated_before(dir.path());
    let both = [harbor, jetty_rests_too(&skiff, began)];
    fs::write(handover_of(&skiff).join("s-harbour.started"), "s-harbour\n")
        .expect("its start is marked");
    let told = told_of_both(&skiff, &both, began).await;
    let rests = with_the_call(&read_of("JETTYS", began));
    assert!(
        told.ends_with(&rests),
        "JETTYS's, at rest, is told of: {told}"
    );
    assert!(
        !told.contains("HARBOR doesn't run again"),
        "and HARBOR's, started from, isn't: {told}"
    );
}

// Both rest over done files dated before the carry. A look that
// ended at the first it tells of would leave the second told to
// nobody.
#[tokio::test]
async fn each_of_two_at_rest_is_told_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, harbor, began, read) = dated_before(dir.path());
    let both = [harbor, jetty_rests_too(&skiff, began)];
    let told = told_of_both(&skiff, &both, began).await;
    let first = with_the_call(&read);
    assert!(told.contains(&first), "HARBOR's is told of: {told}");
    let second = with_the_call(&read_of("JETTYS", began));
    assert!(told.ends_with(&second), "and JETTYS's after it: {told}");
}

// Where no person works, nobody can type that call, and while no
// other session of the quest runs or is parked there none from
// another machine starts the session: it says so and where the
// work is, and sends nobody to type what can't be typed.
#[tokio::test]
async fn on_a_worker_machine_it_is_told_that_no_call_starts_it_yet() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (mut skiff, session, began, read) = dated_before(dir.path());
    skiff.processes = Arc::new((*skiff.processes).clone().unattended());
    let told = told(&skiff, (&session, began), DATED).await;
    let none = format!(
        "{read} On skiff, a worker machine, no login of the person's stands, and while no \
         other session of {QUEST} runs or is parked on skiff no call from another machine \
         starts it yet: its done file stays in {QUEST}'s handover on skiff, unstarted, \
         until a carry there starts from it."
    );
    assert_eq!(told, whole(DATED, &none));
}

/// How many judgings of its sessions skiff's node has begun.
fn judgings(skiff: &Shared<Memory>) -> u64 {
    (skiff.judgements.begun).load(std::sync::atomic::Ordering::SeqCst)
}

// Most sessions late for a carry run on their machine still, over a
// done file an earlier failed carry left: nothing rests closed, so
// nothing more is said than why the carry failed. Waited on to end,
// as one that left is, each such session would hold the telling for
// that wait, which ends on a second judging.
#[tokio::test]
async fn one_whose_session_runs_here_still_is_told_nothing_more_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began, _) = dated_before(dir.path());
    present(&skiff, "s-harbour", "HARBOR");
    let before = judgings(&skiff);
    let told = told(&skiff, (&session, began), DATED).await;
    assert_eq!(told, whole(DATED, ""), "it runs here, so it rests nowhere");
    let judged = judgings(&skiff) - before;
    assert!(judged <= 1, "it is looked at once, not waited on: {judged}");
}

// One seen on another machine runs there, however its done file here
// is dated: the call would start a second of it.
#[tokio::test]
async fn one_seen_on_another_machine_is_told_nothing_more_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began, _) = dated_before(dir.path());
    let there = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                       "busy": true, "state": "working", "quest": QUEST,
                       "at": jiff::Timestamp::now().to_string()});
    skiff
        .store
        .put_presence("s-harbour", "tern", &there)
        .expect("tern's word of it is kept");
    let told = told(&skiff, (&session, began), DATED).await;
    assert_eq!(
        told,
        whole(DATED, ""),
        "it runs on tern, so it rests nowhere"
    );
}

// A done file with a start marked beside it was started from, and
// its session may run where that start went: a carry waits on no
// such file, and the node says nothing more of it either, nor asks
// a judging over it.
#[tokio::test]
async fn one_whose_done_file_was_started_from_is_told_nothing_more_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began, _) = dated_before(dir.path());
    fs::write(handover_of(&skiff).join("s-harbour.started"), "s-harbour\n")
        .expect("its start is marked");
    let before = judgings(&skiff);
    let told = told(&skiff, (&session, began), LATE).await;
    assert_eq!(told, whole(LATE, ""), "nothing is left to start it from");
    assert_eq!(judgings(&skiff), before, "so nothing is judged for it");
}

// A carry made while the sessions are judged for the look starts
// from the done file. Read before that judging alone, the file would
// be told of as unstarted, with a call that starts nothing more.
#[tokio::test]
async fn one_whose_done_file_is_started_from_as_it_is_judged_is_told_nothing_more_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let started = |handover: &Path, _: jiff::Timestamp| {
        fs::write(handover.join("s-harbour.started"), "s-harbour\n").expect("its start is marked");
    };
    let (told, logged, _) = told_as_judged(dir.path(), started).await;
    assert_eq!(told, whole(DATED, ""), "nothing is left to start it from");
    assert!(logged.is_empty(), "the log says it of none: {logged:?}");
}

// A session late for the carry may write its done file afresh and
// end while it is judged. Dated by what was read before that
// judging, a file this carry's own would be told of as an earlier
// carry's.
#[tokio::test]
async fn one_whose_done_file_is_written_afresh_as_it_is_judged_is_told_nothing_more_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let afresh = |handover: &Path, _: jiff::Timestamp| {
        let done = json!({"session": "s-harbour", "at": jiff::Timestamp::now().to_string()});
        fs::write(handover.join("s-harbour.done.json"), done.to_string())
            .expect("it is written afresh");
    };
    let (told, logged, _) = told_as_judged(dir.path(), afresh).await;
    assert_eq!(
        told,
        whole(DATED, ""),
        "its done file is dated since the carry was ordered"
    );
    assert!(logged.is_empty(), "the log says it of none: {logged:?}");
}

// A session that left for the carry, its done file dated since the
// order, is the bring-back's to see to, and one dated at the order's
// own instant is the earliest such. Looked at over any unstarted
// done file, whatever its date, or over one dated no later than the
// order, it would be judged once more and, where no judgement ends,
// said in the log as one that may rest over a done file dated
// before the carry.
#[tokio::test]
async fn one_whose_done_file_is_dated_since_the_carry_has_no_look_made_for_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began) = carried_on(dir.path(), "WCJQSG");
    let done = json!({"session": "s-harbour", "at": began.to_string()});
    let file = handover_of(&skiff).join("s-harbour.done.json");
    fs::write(file, done.to_string()).expect("its done file says the order's own instant");
    fails_unjudged(&skiff, (vec![session], began), LATE).await;
    let logged = crate::lines::said_holding("may rest closed here over a done file dated");
    assert!(logged.is_empty(), "no look is made for it: {logged:?}");
}

// A judgement that never ends says nothing of whether the session
// runs: read as at rest, whoever ordered the carry would be handed a
// call that starts a second of one that may run. Nobody is told it
// may rest closed, so the log alone says so.
#[tokio::test]
async fn one_no_judgement_tells_of_is_told_nothing_more_of() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, session, began, _) = dated_before(dir.path());
    fails_unjudged(&skiff, (vec![session], began), DATED).await;
    assert_eq!(
        told_orderer(&skiff),
        whole(DATED, ""),
        "whether it runs is unknown, so it isn't told of as at rest"
    );
    let logged = crate::lines::said_holding(
        "HARBOR, whose carry to tern failed at its push step, may rest closed here over a \
         done file dated before that carry, and nobody is told so: the sessions on skiff \
         weren't judged again within 60 s",
    );
    assert_eq!(logged.len(), 1, "the log says so once: {logged:?}");
}

// Two sessions told for one carry rest over done files dated before
// it, and no judgement ends. A look that ended at the first it
// couldn't judge would leave the log saying nothing of the second.
#[tokio::test]
async fn each_of_two_no_judgement_tells_of_is_said_in_the_log() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, harbor, began, _) = dated_before(dir.path());
    let both = vec![harbor, jetty_rests_too(&skiff, began)];
    fails_unjudged(&skiff, (both, began), DATED).await;
    for address in ["HARBOR", "JETTYS"] {
        let logged = crate::lines::said_holding(&format!(
            "{address}, whose carry to tern failed at its push step, may rest closed here \
             over a done file dated before that carry, and nobody is told so"
        ));
        assert_eq!(logged.len(), 1, "said once of {address}: {logged:?}");
    }
}

/// What skiff tells WCJQSG once the carry [`dated_before`] lays fails
/// at its push, `meanwhile` done in its handover, with when that
/// carry was ordered, once a judging of skiff's sessions has begun
/// and before that judging ends; where none is asked, once the
/// failing has ended. With it, the log's lines that say a session
/// rests closed, and when the carry was ordered.
async fn told_as_judged(
    dir: &Path,
    meanwhile: impl FnOnce(&Path, jiff::Timestamp),
) -> (String, Vec<String>, jiff::Timestamp) {
    let (skiff, session, began, _) = dated_before(dir);
    // A judging waits on the presences until `meanwhile` is done.
    let (reading, judging) = std::sync::mpsc::channel();
    let reads = skiff.store.hold_presences(reading);
    let node = skiff.clone();
    let failing = tokio::spawn(async move {
        carry_fails(&node, (&session, began), "WCJQSG", ("push", DATED)).await;
    });
    let judged = async {
        while judging.try_recv().is_err() && !failing.is_finished() {
            tokio::task::yield_now().await;
        }
    };
    tokio::time::timeout(PATIENCE, judged)
        .await
        .expect("a judging begins, or none is asked");
    meanwhile(&handover_of(&skiff), began);
    drop(reads);
    let ended = tokio::time::timeout(PATIENCE, failing).await;
    ended
        .expect("it ends once its sessions are judged")
        .expect("it runs whole");
    let logged = crate::lines::said_holding("rests closed here, and this node starts nothing");
    (told_orderer(&skiff), logged, began)
}

// A session late for the carry may write its done file again while
// it is judged, dated before the order still where the clock stays
// back. Told by the date read before that judging, whoever ordered
// the carry would read a date the file no longer says.
#[tokio::test]
async fn one_whose_done_file_is_dated_anew_as_it_is_judged_is_told_of_by_that_date() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let half = jiff::SignedDuration::from_mins(30);
    let anew = |handover: &Path, began: jiff::Timestamp| {
        let done = json!({"session": "s-harbour", "at": (began - half).to_string()});
        fs::write(handover.join("s-harbour.done.json"), done.to_string())
            .expect("it is written again");
    };
    let (told, logged, began) = told_as_judged(dir.path(), anew).await;
    let read = read_at("HARBOR", (began - half, began));
    assert_eq!(
        told,
        whole(DATED, &with_the_call(&read)),
        "the date told is the one the file says now"
    );
    assert_eq!(logged.len(), 1, "the log says so once: {logged:?}");
}
