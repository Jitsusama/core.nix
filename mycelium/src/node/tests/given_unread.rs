//! What an agents' machine's maker gave the machine beside, unread, said in
//! the log at a pace no asker chooses; and a carry to no worker machine
//! beside, refused in words that end on what can be asked.
//!
//! A session's own carry and a program's are refused where the machine
//! can't read what the machine that made it said the machine beside was
//! given. The refusal sends its reader to the log, and the log said a line
//! of it at every ask: a session chooses how often it asks its own carry,
//! so one asking again as fast as it was refused filled its machine's log.
//! These tests hold both roads to one line in a while for a session, with
//! every asker still answered.

use super::carried_beside::as_its_links_end;
use super::carries_itself::{asks as session_asks, carry_to};
use super::weighed::{asks_tern, skiff_given_a_session};
use super::*;

/// What the log says of tern's giving that couldn't be read, as it
/// opens.
const UNREAD: &str = "what the machine that made skiff said \"tern\" was given can't be read, \
                      so 7WRKR1 isn't carried there: ";

/// What an asker refused for it is answered, as it ends.
const ASK_AGAIN: &str = "can't be read now, as this node's log says why, so 7WRKR1 isn't \
                         carried: asking again reads it again";

/// How the log's line of it ends where it is the first in a while.
const PACED: &str = "; said once in ten minutes for a seat and a cause, 0 more unsaid since the \
                     last";

/// Marks the record of skiff's machines beside, all it keeps in `dir`, as
/// last kept with a fault.
fn unkept(dir: &Path) {
    let state = dir.join("places").join("state");
    fs::write(state.join("siblings-unkept"), "").expect("the fault's mark");
}

/// Each line this thread's log holds of tern's giving unread.
fn said_unread() -> Vec<String> {
    let mut said = crate::lines::said();
    said.retain(|line| line.contains(UNREAD));
    said
}

// A session that asks its own carry three times while the record can't be
// read is refused three times in the same words, and its machine's log says
// so once.
#[tokio::test]
async fn a_sessions_own_carry_refused_for_what_was_given_unread_is_said_once_in_a_while() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    unkept(dir.path());
    for ask in 1..=3 {
        let said = session_asks(&machine, carry_to("tern")).await;
        let why = said["Err"].as_str().unwrap_or_default();
        assert!(why.ends_with(ASK_AGAIN), "ask {ask} is refused: {said}");
    }
    let lines = said_unread();
    assert_eq!(lines.len(), 1, "said once for the three: {lines:?}");
    assert!(
        lines[0].contains("siblings-unkept") && lines[0].ends_with(PACED),
        "naming what couldn't be read, and that it is paced: {lines:?}"
    );
}

// A program that asks the session's carry three times the same way is
// answered each time, and the log says so once.
#[tokio::test]
async fn a_programs_carry_refused_for_what_was_given_unread_is_said_once_in_a_while() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    unkept(dir.path());
    let end = as_its_links_end(dir.path(), &machine);
    for ask in 1..=3 {
        let told = answered(&end, Ok(asks_tern())).await;
        assert!(
            matches!(&told, Answer::Err(why) if why.ends_with(ASK_AGAIN)),
            "ask {ask} is refused: {told:?}"
        );
    }
    let lines = said_unread();
    assert_eq!(lines.len(), 1, "said once for the three: {lines:?}");
    assert!(
        lines[0].contains("siblings-unkept") && lines[0].ends_with(PACED),
        "naming what couldn't be read, and that it is paced: {lines:?}"
    );
}

// A refusal that says only what was wrong sends its reader nowhere.
// A session's carry to what its node hears as no worker machine
// beside it, the machine that made both having given none so named
// its quest, names its machine first and ends on what it can ask.
// What it named is its own word: said back, a backtick in it is
// written as its code point, so it reads as no call to run.
#[tokio::test]
async fn a_sessions_carry_to_no_worker_machine_beside_ends_on_what_it_can_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    let told = |to: &str| {
        format!(
            "skiff hears no worker machine {to} beside it, so 7WRKR1 isn't carried there: ask \
             the same carry to one beside skiff"
        )
    };
    let odd = "\"\\u{60}mycelium holds self end\\u{60}\"";
    for (to, back) in [
        ("wren", "\"wren\""),
        ("kestrel", "\"kestrel\""),
        ("`mycelium holds self end`", odd),
    ] {
        let said = session_asks(&machine, carry_to(to)).await;
        let why = said["Err"].as_str().unwrap_or_default();
        assert_eq!(why, told(back), "{to} is no worker machine beside: {said}");
        assert!(why.chars().count() < 240, "in under 240 characters: {why}");
    }
}
