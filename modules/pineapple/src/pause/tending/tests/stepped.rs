//! What a clock stepped back leaves of starts refused again and of a
//! timer found running: each reads as within five minutes for that
//! long from the step, not until the clock passes when it was.

use super::*;

const HOUR: u64 = 60 * MINUTE;

/// What `again` is told as `after` milliseconds past the first look
/// since the clock stepped back an hour from when it was last so.
fn after_step(again: &Tended, after: u64) -> Vec<String> {
    let mut tending = Tending::default();
    tending.lines(again, HOUR);
    assert!(
        tending.lines(&waiting("stop-all-1"), MINUTE).is_empty(),
        "the first look after the clock steps back an hour says nothing"
    );
    tending.lines(again, MINUTE + after)
}

#[test]
fn starts_refused_again_ahead_of_a_clock_stepped_back_are_let_go_minutes_from_the_step() {
    let again = asked("stop-all-1", &["work"]);
    let plain = "refused agents' starts again in work, open while a stop stands";
    let warned = format!(
        "<4>{plain}, as minutes before: something keeps letting them go, so agents may \
         start in between"
    );
    assert_eq!(
        (
            after_step(&again, LET_GO_MS),
            after_step(&again, LET_GO_MS + 1)
        ),
        (vec![rationed(&warned, 1)], vec![plain.to_owned()]),
        "starts refused again read as let go within five minutes only up to five \
         minutes from the step, and plainly past that, not as a warning until the clock \
         passes when they were last refused"
    );
}

#[test]
fn a_timer_found_running_ahead_of_a_clock_stepped_back_reads_so_minutes_from_the_step() {
    let again = Tended {
        found_running: vec!["cadence.timer".to_owned()],
        ..waiting("stop-all-1")
    };
    let plain = format!("{FOUND_RUNNING}: cadence.timer");
    let warned = format!(
        "<4>{FOUND_RUNNING}, as within the five minutes before: cadence.timer; something \
         is starting what the stop stops, so a timer may fire between looks"
    );
    assert_eq!(
        (
            after_step(&again, LET_GO_MS),
            after_step(&again, LET_GO_MS + 1)
        ),
        (vec![rationed(&warned, 1)], vec![plain]),
        "a timer found running reads as one found so within five minutes only up to \
         five minutes from the step, and plainly past that, not as a warning until the \
         clock passes when it last ran"
    );
}
