//! What a watch makes of the heavy runs the machine it names has in
//! hand, as the pack's emptiest says them: a machine that holds
//! sessions is said to empty whatever it says of them, since runs
//! are lent to whichever machine has cores free and what empties it
//! waits for it to say none; and a machine with no session, which
//! would be stopped where it stands, isn't said to stop while it
//! says one. Where it says none, a core read as taken at one look
//! alone is carried, and at two looks running is work in hand.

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

// The hub lends a waiting run to whichever machine has cores free,
// so few machines say none in hand for twenty minutes together: a
// count that began again at each run would seldom name a machine
// to empty. The node that empties it cordons it at the count's end
// and moves no session until it says none.
#[test]
fn a_machine_that_holds_sessions_would_be_emptied_whatever_runs_it_says_in_hand() {
    for in_hand in [Some(1), Some(7), None] {
        assert_eq!(
            said(&vec![held(in_hand); 21])[20],
            Some(would(Act::Empty, Some("skiff"), 0)),
            "a machine that holds sessions and says {in_hand:?} in hand through the \
             whole count isn't said to empty"
        );
    }
}

#[test]
fn a_run_taken_in_hand_within_the_count_of_a_machine_with_sessions_breaks_nothing() {
    let mut lines = vec![held(Some(0)); 21];
    lines[10] = held(Some(2));
    assert_eq!(
        said(&lines)[20],
        Some(would(Act::Empty, Some("skiff"), 0)),
        "the count of a machine that holds sessions began again at a line in which \
         it had runs in hand"
    );
}

#[test]
fn a_look_short_of_readings_that_says_a_run_on_a_machine_with_sessions_is_passed_over() {
    let short = Pack {
        held: Some(VerdictHeld {
            verdict: None,
            machine: None,
            readings: 1,
            taken: None,
        }),
        ..fewer("skiff", 2)
    };
    let mut lines = vec![held(Some(0)); 21];
    lines[10] = saying(&short, Some(1));
    assert_eq!(
        said(&lines)[20],
        Some(would(Act::Empty, Some("skiff"), 0)),
        "the count wasn't carried past a look short of readings in which the machine, \
         which holds sessions, had a run in hand"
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

// The first count a node made of a run machine met a look that
// read one core taken on it, none before or after and no run in
// hand: a core is taken where one was busy over the five seconds
// its machine last measured, and every machine keeps its checkouts
// each ten minutes at a quarter minute of a core. A count that
// began again at each such sample would end on few idle machines,
// whatever the realm did.
#[test]
fn one_look_that_reads_a_core_taken_on_a_machine_that_says_no_run_is_carried() {
    let mut lines = vec![fewer("skiff", 0); 22];
    for busy in [5, 12, 20] {
        lines[busy] = working("skiff", 1.0);
    }
    let said = said(&lines);
    assert!(
        said[..21].iter().all(Option::is_none),
        "an act is said before the count's end, or at a look that read a core taken"
    );
    assert_eq!(
        said[21],
        Some(would(Act::Stop, Some("skiff"), 0)),
        "three looks apart that each read a core taken, with no run in hand, began the \
         count again"
    );
}

// Its own node's word is believed at once: a run it says in hand is
// work whatever its cores read, and a line that says no count of its
// runs leaves only its cores to judge it by.
#[test]
fn a_run_said_in_hand_or_a_core_taken_with_no_count_said_begins_the_count_again() {
    let in_hand = saying(&fewer("skiff", 0), Some(1));
    let uncounted = saying(&working("skiff", 1.0), None);
    for (which, line) in [("a run in hand", in_hand), ("no count", uncounted)] {
        let mut lines = vec![fewer("skiff", 0); 10];
        lines.push(line);
        lines.extend(vec![fewer("skiff", 0); 21]);
        let said = said(&lines);
        assert_eq!(
            (&said[20], &said[31]),
            (&None, &Some(would(Act::Stop, Some("skiff"), 11))),
            "a look that said {which} was carried, or the count didn't begin again"
        );
    }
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
