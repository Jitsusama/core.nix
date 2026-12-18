//! A session woken through a turn whose hold then ended. Its holder
//! asked the node a turn to resume it and was given one, so the
//! node holds the session as coming back. A turn is looked at only
//! as a holder asks one or waits on one, and where no other holder
//! does, the turn of a hold that has ended is looked at by nobody:
//! the session read as parked, and as no end, for as long as that
//! lasted. The hold's end is what the node hears of it, so the turn
//! that hold asked goes with it, and the session is answered as the
//! record of every end tells it.

use super::*;

/// The hold whose holder resumes the session.
const HOLD: &str = "5e55a0e5";

/// The session that hold's command resumes.
const SESSION: &str = "0e5b";

/// Skiff's node over `dir`, [`SESSION`] ended on it and told so,
/// then held as [`HOLD`], whose holder asked its turn to resume it
/// and was given one, the node having judged its sessions since, as
/// it does once that holder's record says its program runs: the
/// node, and what lets the hold's stand-ins go.
async fn woken(dir: &Path) -> (Shared<Memory>, LetGo) {
    began(dir, 2);
    let store = Memory::default();
    session(&store, SESSION, false, 0, &json!({}));
    let skiff = started(dir, &store);
    assert_eq!(
        stands(&skiff, &[SESSION])[SESSION]["is"],
        "ended",
        "it ended here before its holder resumed it"
    );
    let (holder, program) = holds_running(&skiff.held, HOLD, &["pi", "--session", SESSION]);
    // The holder that hears its turn given waits on it no more, so
    // nothing of the asking is kept here.
    drop(skiff.ask_turn(SESSION));
    hears_what_is_held(&skiff).await;
    assert!(skiff.lock().turns.holds(SESSION), "its holder has its turn");
    (skiff, LetGo(vec![holder, program]))
}

/// Has skiff judge its sessions as it does when what is held here
/// changes, and waits for that judgement.
async fn hears_what_is_held(skiff: &Shared<Memory>) {
    let judging = skiff.judge_sessions_apart();
    let judging = judging.expect("no judgement runs, so this one begins");
    judging.await.expect("the judgement ends");
}

/// Ends [`HOLD`] under `dir` now, as its holder does: its record
/// goes, how it ended is kept, and its processes are let go.
fn hold_ends(dir: &Path, let_go: LetGo) {
    let record = dir.join("held").join(format!("{HOLD}.json"));
    fs::remove_file(record).expect("its record goes");
    ended_here(dir, HOLD, 0, &json!({"code": 0}));
    drop(let_go);
}

// A session on a worker machine, woken from its park by a question,
// ended forty seconds on, its hold with it, and no holder there
// resumed a session after. Eleven minutes later its node still
// answered that it was parked.
#[tokio::test]
async fn a_session_woken_through_a_turn_is_answered_as_ended_once_its_hold_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, let_go) = woken(dir.path()).await;
    assert_eq!(
        stands(&skiff, &[SESSION])[SESSION],
        json!({"is": "parked"}),
        "its hold lives, so it is coming back"
    );
    hold_ends(dir.path(), let_go);
    hears_what_is_held(&skiff).await;
    assert_eq!(
        stands(&skiff, &[SESSION])[SESSION]["is"],
        "ended",
        "its hold ended, and no other holder asked a turn"
    );
    looks(&skiff);
    assert_eq!(
        stands(&skiff, &[SESSION])[SESSION]["is"],
        "ended",
        "and once the node looked"
    );
}

// The record of every end tells an end only while no turn holds its
// session, and what purges trees, and what reopens a session where
// it ended, read that record.
#[tokio::test]
async fn the_record_of_every_end_tells_a_session_woken_through_a_turn_once_its_hold_ends() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, let_go) = woken(dir.path()).await;
    assert!(
        ended(&skiff).is_empty(),
        "it is no end while its holder has its turn"
    );
    hold_ends(dir.path(), let_go);
    hears_what_is_held(&skiff).await;
    assert_eq!(
        ended(&skiff),
        [SESSION],
        "its hold ended, and no other holder asked a turn"
    );
}
