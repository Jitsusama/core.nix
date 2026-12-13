//! A presence let go as a look finds the hold it stood for neither
//! living nor kept parked: a holder that died among them, and what
//! the log says of each, the hold by its id and how it went.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use serde_json::json;

use super::super::own_uid;
use super::kept::{parks, rests, said_as};
use super::{connects, records, restarts, stands};
use crate::node::Shared;
use crate::node::worker::Holdings;
use crate::store::memory::Memory;

/// The number of no process, as a holder that died leaves it in the
/// record nothing took away.
pub(super) const DIED: u32 = 2_000_000_000;

/// A machine's node, what it holds for its workers, and the record of
/// the hold 5e551011 there; the folder they lie in is kept with them.
fn machine() -> (tempfile::TempDir, Shared<Memory>, Holdings, PathBuf) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let shared = restarts::machine(dir.path());
    let hold = shared.held.join("5e551011.json");
    (dir, shared, Holdings::default(), hold)
}

/// How many lines this thread's log holds that end, to the last
/// letter, by saying session 05f6 was let go for `how`.
fn let_go_for(how: &str) -> usize {
    let whole = format!(
        "a worker's presence of 05f6, which stood since its connection closed, is let go: {how}"
    );
    let said = crate::lines::said();
    said.iter().filter(|line| line.ends_with(&whole)).count()
}

/// Has session 05f6 park in the hold recorded at `hold`, and the node
/// look once, so it keeps that presence for the park.
fn kept_parked(shared: &Shared<Memory>, holdings: &Holdings, hold: &Path) {
    parks(shared, holdings, hold);
    holdings.let_go_ended(shared);
    assert!(stands(&shared.store, "05f6"), "a parked session is let go");
}

// A holder killed where it stands writes nothing: its record and its
// socket lie where they were, and no process is the holder. Nothing
// wakes the session it kept parked, so the node lets that presence
// go at its next look, and the mark of what it kept with it; every
// peer then reads the session as ended, not as one a line would wake.
#[tokio::test]
async fn a_park_whose_holder_died_is_let_go_at_the_nodes_next_look() {
    let (_dir, shared, holdings, hold) = machine();
    let mark = hold.with_extension("kept");
    kept_parked(&shared, &holdings, &hold);
    assert!(mark.exists(), "the node marked none as kept");
    records(&hold, "holder", json!(DIED));
    holdings.let_go_ended(&shared);
    assert!(
        !stands(&shared.store, "05f6"),
        "its holder died, and its presence stands"
    );
    assert!(!mark.exists(), "and the mark of what was kept stands");
    assert!(hold.exists(), "the look took the record a holder left");
}

// The log said one line for every such end, «the hold it ran in has
// ended or parked», naming no hold and not which: whoever keeps the
// machine read that a presence went, and not that a holder had died
// under a park. The line names the hold and says how it went, as the
// look read it.
#[tokio::test]
async fn the_log_names_the_hold_a_presence_let_go_stood_for_and_how_that_hold_went() {
    // Its holder died, and what it kept lies there.
    let (_dir, shared, holdings, hold) = machine();
    kept_parked(&shared, &holdings, &hold);
    records(&hold, "holder", json!(DIED));
    holdings.let_go_ended(&shared);
    assert_eq!(
        let_go_for("the hold it ran in, 5e551011, has no holder this node finds running"),
        1,
        "a holder that died is said so, once"
    );

    // It ended as a holder ends one: nothing of it lies there.
    let (_dir, shared, holdings, hold) = machine();
    kept_parked(&shared, &holdings, &hold);
    fs::remove_file(&hold).expect("its record goes");
    fs::remove_file(crate::hold::socket(&shared.held, "5e551011")).expect("its socket goes");
    holdings.let_go_ended(&shared);
    assert_eq!(
        let_go_for("the hold it ran in, 5e551011, has ended"),
        1,
        "a hold that ended is said so, once"
    );

    // An end was asked of it parked, which its holder is yet to take.
    let (_dir, shared, holdings, hold) = machine();
    kept_parked(&shared, &holdings, &hold);
    fs::write(hold.with_extension("ending"), "").expect("the mark of an end asked of a park");
    holdings.let_go_ended(&shared);
    assert_eq!(
        let_go_for("an end was asked of the hold it ran in, 5e551011"),
        1,
        "an end asked is said so, once"
    );

    // It parked under a session whose last word was not that it
    // parked, which stood since it hung up in the hold that lived.
    let (_dir, shared, holdings, hold) = machine();
    rests(&hold, false);
    let idle = connects(&shared, &holdings, Some(500));
    said_as(&idle, "idle").expect("it is present, idle");
    idle.leave();
    assert!(stands(&shared.store, "05f6"), "it stands in a living hold");
    rests(&hold, true);
    holdings.let_go_ended(&shared);
    assert_eq!(
        let_go_for("the hold it ran in, 5e551011, has parked"),
        1,
        "a hold that parked is said so, once"
    );
}

// A folder of holds that lists and can't be searched tells nothing of
// what a hold left there: not that it ended, nor that its holder is
// gone. Said as either, the line would have whoever keeps the machine
// look for a holder that may well run; so it says what couldn't be
// looked for, with the cause.
#[tokio::test]
async fn a_hold_whose_leavings_cant_be_looked_for_is_said_so_with_the_cause() {
    if own_uid() == 0 {
        // An account that is refused nothing searches any folder.
        return;
    }
    let (_dir, shared, holdings, hold) = machine();
    kept_parked(&shared, &holdings, &hold);
    let open = |mode| {
        fs::set_permissions(&shared.held, fs::Permissions::from_mode(mode))
            .expect("the folder of holds is set");
    };
    open(0o400);
    holdings.let_go_ended(&shared);
    open(0o700);
    assert_eq!(
        let_go_for(
            "what the hold it ran in, 5e551011, left can't be looked for: Permission denied \
             (os error 13)"
        ),
        1,
        "a hold nothing could be read of is said so, once"
    );
}
