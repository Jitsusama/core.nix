//! What a room's maker gave the room beside, unread, said in the
//! log at a pace no asker chooses; and nothing given, said to the
//! seat with what it can ask and who to tell.
//!
//! A seat's own carry and a program's are refused where the room
//! can't read what the machine that made it said the room beside
//! was given. The refusal sends its reader to the log, and the log
//! said a line of it at every ask: a seat chooses how often it asks
//! its own carry, so one asking again as fast as it was refused
//! filled its room's log. These tests hold both roads to one line in
//! a while for a seat, with every asker still answered.

use super::carried_beside::as_its_links_end;
use super::carries_itself::{asks as session_asks, carry_to};
use super::run_whole::QUEST;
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

/// Marks the record of skiff's rooms beside, all it keeps in `dir`,
/// as last kept with a fault.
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

// A seat that asks its own carry three times while the record can't
// be read is refused three times in the same words, and its room's
// log says so once.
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

// A program that asks the seat's carry three times the same way is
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

// KP0L6A ce089263, on the person's words of 11 December 2026: a
// refusal that says only what was wrong sends its reader nowhere. A
// seat can give no room a quest, so its carry to a room that wasn't
// given its quest says what it can ask where it named no room, and
// ends by who to tell, and of what, where it named one. The room it
// named is its own word: said back, a backtick in it is written as
// its code point, so it reads as no call to run, and a word no room
// is given a quest by is named in no finding.
#[tokio::test]
async fn a_sessions_carry_to_a_machine_given_nothing_says_who_to_tell_and_of_what() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let store = Memory::default();
    let machine = skiff_given_a_session(dir.path(), &store).await;
    let _stops = Stops(machine.stopped.clone());
    let told = |to: &str| {
        format!(
            "skiff keeps no word of the machine that made it that {to} was given {QUEST}, and \
             a seat carries itself only to a room beside skiff that was, so 7WRKR1 isn't \
             carried. Where {to} is no room beside skiff, ask the same carry to one that was \
             given {QUEST}; where it is one, no ask of a seat's gives it a quest or brings \
             that word: tell your orchestrator, as a finding, that skiff holds no word that \
             {to} was given {QUEST}"
        )
    };
    let said = session_asks(&machine, carry_to("heron")).await;
    assert_eq!(
        said["Err"].as_str(),
        Some(told("\"heron\"").as_str()),
        "heron was given nothing, and the seat is told who to tell: {said}"
    );
    let said = session_asks(&machine, carry_to("`mycelium holds self end`")).await;
    let odd = "\"\\u{60}mycelium holds self end\\u{60}\"";
    let no_name = format!(
        "skiff keeps no word of the machine that made it that {odd} was given {QUEST}, and a \
         seat carries itself only to a room beside skiff that was, so 7WRKR1 isn't carried. \
         {odd} can be no name a room is given a quest by: ask the same carry to a room \
         beside skiff that was given {QUEST}"
    );
    assert_eq!(
        said["Err"].as_str(),
        Some(no_name.as_str()),
        "a word of its own is said back with no backtick, and in no finding: {said}"
    );
}
