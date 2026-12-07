//! What a clock stepped back leaves of starts refused again and of a
//! timer found running: each reads as within five minutes for that
//! long from the first look after the step, whatever that look came
//! to, not until the clock passes when it was.

use super::*;

const HOUR: u64 = 60 * MINUTE;

/// Each look that may come first after a clock steps back, with what
/// it did: one that looked, one passed over, and a tend failing whole.
fn firsts() -> [(&'static str, io::Result<Tended>); 3] {
    let skipped = Tended {
        skipped: true,
        ..Tended::default()
    };
    [
        ("looked", Ok(waiting("stop-all-1"))),
        ("was passed over", Ok(skipped)),
        ("failed whole", Err(io::Error::other("no pause folder"))),
    ]
}

/// What `again` is told as `after` milliseconds past `first`, the first
/// look since the clock stepped back an hour from when it was last so,
/// leaving out that a tend which failed whole is over.
fn after_step(again: &Tended, first: &io::Result<Tended>, after: u64) -> Vec<String> {
    let mut tending = Tending::default();
    tending.lines(again, HOUR);
    tending.told(first, MINUTE);
    let mut lines = tending.lines(again, MINUTE + after);
    lines.retain(|line| line != TENDED);
    lines
}

/// Holds `again` to being told as `warned` up to five minutes from the
/// first look after the step and as `plain` a millisecond past them,
/// whatever that look came to.
fn read_from_the_step(again: &Tended, warned: &str, plain: &str) {
    for (what, first) in firsts() {
        assert_eq!(
            (
                after_step(again, &first, LET_GO_MS),
                after_step(again, &first, LET_GO_MS + 1)
            ),
            (vec![rationed(warned, 1)], vec![plain.to_owned()]),
            "it reads as within five minutes only up to five minutes from the first \
             look after the step, one that {what}, and plainly past that, not as a \
             warning until the clock passes when it was last so"
        );
    }
}

#[test]
fn starts_refused_again_ahead_of_a_clock_stepped_back_are_let_go_minutes_from_the_step() {
    let plain = "refused agents' starts again in work, open while a stop stands";
    let warned = format!(
        "<4>{plain}, as minutes before: something keeps letting them go, so agents may \
         start in between"
    );
    read_from_the_step(&asked("stop-all-1", &["work"]), &warned, plain);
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
    read_from_the_step(&again, &warned, &plain);
}
