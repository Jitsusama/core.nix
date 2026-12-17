//! The tests of an arrival asked after once the turn its holder
//! took here is over. A turn ends only as the turns are looked at,
//! and once nothing waits for one nothing else looks, so the node
//! looks itself before it answers by them.

use super::*;
use crate::node::turns::{Asked, LONGEST_TURN};

/// Has HARBOR's session stand on [`MAKER`], as `machine` reads it,
/// and the holder that would resume it here ask a turn of
/// `machine`'s node: what that asking came to, the turn held for as
/// long as it is kept.
pub(super) fn its_holder_asks_a_turn(machine: &Shared<Memory>) -> Asked {
    let at = jiff::Timestamp::now().to_string();
    let said = json!({"session": "s-harbour", "addresses": ["HARBOR"], "groups": [],
                      "busy": false, "state": "idle", "quest": QUEST, "at": at});
    machine.store.start_elsewhere("s-harbour", MAKER, said);
    machine.read_sessions();
    let mut inner = machine.lock();
    let sessions = inner.state.sessions();
    let listed = sessions.iter().filter(|one| one.id == "s-harbour").count();
    assert_eq!(listed, 1, "the machine lists the session, as one elsewhere");
    let now = tokio::time::Instant::now();
    inner.turns.ask("s-harbour", &sessions, now)
}

// The carry of 16 December 2026 whose arrival began no session and
// that was given back to no machine: the arrival's holder took its
// turn on the machine it went to and ended, nothing waited for a
// turn after it, so nothing looked at the turns again and the turn
// stood. Each ask whether the arrival began none was answered, ten
// and fifteen minutes on, that a start of the session waited its
// turn there.
#[tokio::test]
async fn a_machine_says_an_arrival_began_none_once_the_turn_its_holder_took_is_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let machine = skiff_asked_by_tern(dir.path());
    let _turn = its_holder_asks_a_turn(&machine);
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Err(format!("{CANT_SAY}a start of it waits its turn here")),
        "inside the turn's minute, its session not heard from since"
    );
    passes(LONGEST_TURN).await;
    assert_eq!(
        asked_after(&machine, of_harbour()).await,
        Ok(json!("Noted")),
        "the turn's minute is up, and nothing waited for a turn that would have looked"
    );
}
