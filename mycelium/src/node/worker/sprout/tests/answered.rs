//! What a lane begun below its asker's hold is answered: the address
//! a session of it is present as, once one is, as a lane beside is
//! answered; no address, and no refusal, where none is present by
//! the time its answer must leave, a hundred seconds after its ask on
//! a node; and at once, as before, where nothing of its hold lies here
//! or its program has ended.
//!
//! Each case runs on a paused clock, so a machine building beside the
//! tests reds none of them: a start's own time is none of the clock's.
//!
//! A worker's sprout on a room, tried on 11 December 2026, printed
//! its hold and its machine and nothing that names the cell it began:
//! the node answered as the lane was booked, before any session of it
//! was present, so the cell that asked had to look for whom it began.

use super::beside::{a_machine, sprouts};
use super::*;
use crate::stand_in::HOLDS;

/// How long a case waits on the node before failing, of the paused
/// clock: each wait ends the moment what it waits for happens, so
/// this only bounds a hang.
const PATIENCE: Duration = Duration::from_secs(30);

/// Puts in place of the stand-in holder in `dir` one that keeps what
/// a holder that lives does before it says it holds: what it was
/// given, in the file the stand-in writes, and its hold's record and
/// socket in the node's folder of holds, its program the process
/// `P5151`; with `ended`, how that program ended, beside them.
fn holds_as_one_that_lives(dir: &Path, ended: bool) {
    let held = dir.join("held");
    // The id is the holder's to say, so a shell's `%s` stands for it.
    let record = json!({
        "id": "%s", "command": ["pi"], "folder": dir, "holder": std::process::id(),
        "pid": P5151, "parked": false, "since": "2026-11-28T06:00:00Z",
    });
    let ended = if ended {
        format!(": > {}/$id.ended\n", held.display())
    } else {
        String::new()
    };
    crate::stand_in::program(
        &dir.join("holder"),
        &format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > {given}\nid=\n\
             while [ $# -gt 1 ]; do [ \"$1\" = --id ] && id=$2; shift; done\n\
             printf '{record}' \"$id\" > {held}/$id.json\n: > {held}/$id.sock\n{ended}{HOLDS}",
            given = dir.join("given").display(),
            held = held.display(),
        ),
    );
}

/// Says the session `id` is present on `machine` as `address`, run by the
/// process `P5151`, as a held pi's presence names its process.
fn present_in_its_hold(machine: &Shared<Memory>, id: &str, address: &str) {
    let mut lane = presence(id, address);
    lane["owner"] = json!({"pid": P5151});
    machine.store.start_here(id, lane, true);
}

/// The lane `room` is asked to sprout below its asker's hold.
fn asked() -> Value {
    json!({"words": ["plan the trip"]})
}

// The trial above. A lane below its hold is answered once a session of
// it is present, with the address that session is present as, so the
// cell that asked knows whom it began from the answer alone.
#[tokio::test(start_paused = true)]
async fn a_lane_below_is_answered_the_address_its_session_is_present_as() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (skiff, _, _) = a_machine(dir.path(), "skiff");
    holds_as_one_that_lives(dir.path(), false);
    let sprouting = sprouts(&skiff, asked());
    tokio::pin!(sprouting);
    // Nothing is present to wait on, so its absence is given a bound,
    // well inside the wait.
    let early = tokio::time::timeout(Duration::from_millis(500), &mut sprouting).await;
    assert!(
        early.is_err(),
        "it answered before a session of its lane was present: {early:?}"
    );
    present_in_its_hold(&skiff, "01c3", "LANE01");
    skiff.read_sessions();
    let started = tokio::time::timeout(PATIENCE, sprouting)
        .await
        .expect("it answers once present")
        .expect("it sprouts here");
    assert_eq!(
        started.address.as_deref(),
        Some("LANE01"),
        "the address its session is present as: {started:?}"
    );
    assert_eq!(started.machine, "skiff", "on its asker's machine");
}

// A lane slow to say itself may live, and what reads the answer
// today must read it still: where no session is present by the time
// the answer must leave, the lane is answered as it began, no address
// said and nothing refused, and the log says so. A node's answer
// leaves a hundred seconds after the ask at the latest, under what
// the one asking gives the whole ask; under test it is five seconds,
// as the program says where it names it, since cases elsewhere keep a
// lane's hold standing on the real clock and say no session of it.
#[tokio::test(start_paused = true)]
async fn a_lane_below_with_no_session_present_in_time_is_answered_as_it_began() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _, _) = a_machine(dir.path(), "skiff");
    holds_as_one_that_lives(dir.path(), false);
    let began = tokio::time::Instant::now();
    let started = match sprouts(&machine, asked()).await {
        Ok(started) => started,
        Err(why) => panic!("a lane not yet present is never refused: {why}"),
    };
    let waited = began.elapsed();
    assert!(
        (Duration::from_secs(5)..Duration::from_secs(10)).contains(&waited),
        "it is answered five seconds after its ask under test: {waited:?}"
    );
    assert_eq!(started.address, None, "it says no address: {started:?}");
    let said = crate::lines::said();
    let line = format!(
        "4UHC5Q sprouted {} here, and no session of it was present within 5 seconds of its \
         ask, so it is answered no address: it may yet be",
        started.held
    );
    assert!(said.contains(&line), "and the log says so: {said:?}");
}

// Pinned so the wait moves none of it: a lane nothing of whose hold
// lies here, or whose program has ended, is answered at once and says
// no address, since no session of it will be present. How soon
// is read off the paused clock, which a start takes none of, so load
// beside the tests can't red it.
#[tokio::test(start_paused = true)]
async fn a_lane_below_whose_hold_is_gone_or_ended_is_answered_at_once() {
    for ended in [false, true] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let (skiff, _, _) = a_machine(dir.path(), "skiff");
        if ended {
            holds_as_one_that_lives(dir.path(), true);
        }
        let began = tokio::time::Instant::now();
        let started = tokio::time::timeout(PATIENCE, sprouts(&skiff, asked()))
            .await
            .expect("it answers")
            .expect("it sprouts here");
        let waited = began.elapsed();
        assert!(
            waited < Duration::from_secs(1),
            "it answers at once, ended {ended}: {waited:?}"
        );
        assert_eq!(
            started.address, None,
            "it says no address, ended {ended}: {started:?}"
        );
        assert_eq!(started.machine, "skiff", "on its asker's machine");
    }
}

// Pinned too: where two sessions say they run in the lane's hold,
// which is the lane's own can't be told from what each says, so
// neither is answered, as a person's sprout is answered none there.
#[tokio::test(start_paused = true)]
async fn a_lane_below_whose_hold_two_sessions_say_is_answered_no_address() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let (machine, _, _) = a_machine(dir.path(), "skiff");
    holds_as_one_that_lives(dir.path(), false);
    let sprouting = sprouts(&machine, asked());
    tokio::pin!(sprouting);
    let early = tokio::time::timeout(Duration::from_millis(500), &mut sprouting).await;
    let answered = if let Ok(answered) = early {
        answered
    } else {
        // Both say the held program's process before it looks again.
        present_in_its_hold(&machine, "01c3", "LANE01");
        present_in_its_hold(&machine, "01d4", "OTHER1");
        machine.read_sessions();
        tokio::time::timeout(PATIENCE, sprouting)
            .await
            .expect("it answers once any is present")
    };
    let started = answered.expect("it sprouts here");
    assert_eq!(
        started.address, None,
        "two say they are its session, so neither is named: {started:?}"
    );
}
