//! What a watch makes of the heavy runs the machine it names has in
//! hand, as the pack's emptiest says them: a machine that holds
//! sessions is said to empty only once it has had none for the whole
//! count, since a session with a run out is carried nowhere and the
//! machine would be refilled; and a machine with no session isn't
//! said to stop while it says one.

use serde_json::json;

use super::{Act, Pack, fewer, said, working, would};
use crate::balance::VerdictHeld;

/// `line` as a follower keeps it and reads it back, its emptiest
/// saying `in_hand` heavy runs in hand or no count of them.
fn saying(line: &Pack, in_hand: Option<u32>) -> Pack {
    let mut kept = serde_json::to_value(line).expect("a pack");
    let emptiest = kept["emptiest"].as_object_mut().expect("an emptiest");
    match in_hand {
        Some(runs) => emptiest.insert("in_hand".to_owned(), json!(runs)),
        None => emptiest.remove("in_hand"),
    };
    serde_json::from_value(kept).expect("a line kept")
}

/// A line that holds one fewer of skiff, which holds two sessions
/// and says `in_hand` runs in hand.
fn held(in_hand: Option<u32>) -> Pack {
    saying(&fewer("skiff", 2), in_hand)
}

// A merge gate ran on a machine that held four sessions while the
// watch counted: emptied, it would have been refused its stop by
// the run and filled again.
#[test]
fn a_machine_that_holds_sessions_and_a_run_in_hand_isnt_said_to_empty() {
    let said = said(&vec![held(Some(1)); 23]);
    assert!(
        said.iter().all(Option::is_none),
        "a machine with a run in hand through the whole count is said to empty: {said:?}"
    );
}

#[test]
fn a_run_taken_in_hand_within_the_count_begins_it_again() {
    let mut lines = vec![held(Some(0)); 32];
    lines[10] = held(Some(2));
    let said = said(&lines);
    assert!(
        said[..31].iter().all(Option::is_none),
        "an emptying is said within twenty minutes of a line in which it had runs in hand"
    );
    assert_eq!(
        said[31],
        Some(would(Act::Empty, Some("skiff"), 11)),
        "twenty minutes after the line that first said none in hand again, it isn't \
         said to empty from that line"
    );
}

// A room not heard lately, or a harness that says no such count,
// says nothing of its runs: that is no word that it has none.
#[test]
fn a_machine_that_holds_sessions_and_says_no_count_of_its_runs_isnt_said_to_empty() {
    let said = said(&vec![held(None); 23]);
    assert!(
        said.iter().all(Option::is_none),
        "a machine that says no count of its runs is said to empty: {said:?}"
    );
}

#[test]
fn a_look_short_of_readings_that_says_a_run_in_hand_isnt_passed_over() {
    let short = Pack {
        held: Some(VerdictHeld {
            verdict: None,
            machine: None,
            readings: 1,
            taken: None,
        }),
        ..fewer("skiff", 2)
    };
    let mut lines = vec![held(Some(0)); 32];
    lines[10] = saying(&short, Some(1));
    let said = said(&lines);
    assert!(
        said[..31].iter().all(Option::is_none),
        "the count was carried past a look in which the machine had a run in hand"
    );
    assert_eq!(
        said[31],
        Some(would(Act::Empty, Some("skiff"), 11)),
        "twenty minutes after the line that held it again, it isn't said from that line"
    );
}

#[test]
fn a_machine_that_holds_sessions_and_says_none_in_hand_would_be_emptied() {
    assert_eq!(
        said(&vec![held(Some(0)); 21])[20],
        Some(would(Act::Empty, Some("skiff"), 0)),
        "a machine that said none in hand for the whole count isn't said to empty"
    );
}

// A line kept by a build from before the count says none of it, and
// a machine with no session is judged by its cores taken as it was.
#[test]
fn a_machine_with_no_session_that_says_no_count_of_its_runs_would_stop_by_its_cores() {
    let idle = saying(&fewer("skiff", 0), None);
    assert_eq!(
        said(&vec![idle; 21])[20],
        Some(would(Act::Stop, Some("skiff"), 0)),
        "a machine with no session and no core taken isn't said to stop"
    );
    let at_work = saying(&working("skiff", 1.0), None);
    assert!(
        said(&vec![at_work; 23]).iter().all(Option::is_none),
        "a machine with no session and a core taken is said to stop"
    );
}

// A run that sleeps may show as no core busy for a minute.
#[test]
fn a_machine_with_no_session_that_says_a_run_in_hand_isnt_said_to_stop() {
    let said = said(&vec![saying(&fewer("skiff", 0), Some(1)); 23]);
    assert!(
        said.iter().all(Option::is_none),
        "a machine that says a run in hand is said to stop: {said:?}"
    );
}
