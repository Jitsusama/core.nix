//! A session's own carry under the person's stop of agents' starts.
//!
//! The start that carries a session on is its node's, asked as an agent,
//! and the person's stop refuses every agent's start. A look's carry and a
//! program's are refused while that stop stands. A session's own was judged
//! with no read of it: the session was told to leave, ended, and its start
//! was refused, so it ran nowhere. These tests hold the session's own carry
//! to the stop at each of its judgings, with the machine beside a stand-in
//! that answers when the test says.
//!
//! Under it, as modules of it, the cases of a carry a stop of the
//! node itself left: one a run of the node told and kept no end of.

use super::carries_itself::{
    asks as session_asks, carry_to, skiff_given_a_session_alone, told_its_session,
};
use super::weighed::{WEIGHED, handed, untold, weighs_when_told};
use super::*;

/// Whether `said`, what a session was answered, refuses in the words of the
/// person's stop.
fn stop_refused(said: &Value) -> bool {
    (said["Err"].as_str())
        .is_some_and(|why| why.contains("the person stopped agents starting sessions"))
}

// A session that asks its own carry while the person holds agents' starts
// is refused before its machine beside is asked anything, and is told
// nothing, so it runs on where it is. Once the person resumes them the same
// asking is carried.
#[tokio::test]
async fn a_sessions_own_carry_is_refused_while_the_person_holds_agents_starts() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    machine
        .starts
        .stop()
        .expect("the person stops agents' starts");
    let said = session_asks(&machine, carry_to("tern")).await;
    assert!(stop_refused(&said), "refused for the stop: {said}");
    assert!(asks.try_recv().is_err(), "tern is asked nothing");
    assert!(untold(dir.path()), "its seat is told nothing");
    machine
        .starts
        .resume()
        .expect("the person resumes agents' starts");
    let again = session_asks(&machine, carry_to("tern"));
    tokio::pin!(again);
    let asked = tokio::select! {
        asked = handed(&mut asks) => asked,
        early = &mut again => panic!("resumed, its asking waits on tern: {early}"),
    };
    assert!(asked.is_some(), "resumed, tern is asked");
    says.send(WEIGHED).expect("tern says yes");
    let again = again.await;
    assert!(again["Ok"].is_object(), "and it is carried: {again}");
    assert_eq!(told_its_session(dir.path()).len(), 1, "its seat told once");
}

// The stop is read at each judging: one the person makes while the
// machine beside is being asked is seen once that machine has said yes,
// before the session is told.
#[tokio::test]
async fn a_sessions_own_carry_sees_the_persons_stop_made_while_its_worker_machine_was_asked() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session_alone(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    let (mut asks, says) = weighs_when_told(&machine, "tern").await;
    let first = session_asks(&machine, carry_to("tern"));
    tokio::pin!(first);
    let asked = tokio::select! {
        asked = handed(&mut asks) => asked,
        early = &mut first => panic!("its asking waits on tern: {early}"),
    };
    assert!(asked.is_some(), "tern is asked");
    machine
        .starts
        .stop()
        .expect("the person stops agents' starts");
    says.send(WEIGHED).expect("tern says yes");
    let said = first.await;
    assert!(stop_refused(&said), "refused for the stop: {said}");
    assert!(untold(dir.path()), "its seat is told nothing");
}

pub(super) mod claimed;
mod left_standing;
mod unended;
