//! How the journal is told the names of what a look paused or found
//! running: each made plain, and past the most a line names the rest
//! only counted.

use super::*;

/// Two more timers than a line names, and the line's telling of them.
fn many() -> (Vec<String>, String) {
    let timers: Vec<String> = (10..52).map(|n| format!("cadence-{n}.timer")).collect();
    let told = format!("{} and 2 more", timers[..40].join(", "));
    (timers, told)
}

#[test]
fn work_a_look_paused_is_named_plainly_and_past_the_most_counted() {
    let mut tending = Tending::default();
    let (_, told) = many();
    let mut froze = vec!["odd\u{1b}-9.scope".to_owned()];
    froze.extend((11..52).map(|n| format!("cadence-{n}.timer")));
    let look = Tended {
        froze,
        ..waiting("stop-all-1")
    };
    assert_eq!(
        tending.lines(&look, 0),
        vec![format!(
            "paused agents' work started since: {}",
            told.replace("cadence-10.timer", "odd -9.scope")
        )],
        "a name's escape is told as a blank, and the two past forty are counted"
    );
}

#[test]
fn timers_found_running_past_the_most_are_counted_plainly_and_in_the_warning() {
    let mut tending = Tending::default();
    let (timers, told) = many();
    let look = Tended {
        found_running: timers,
        ..waiting("stop-all-1")
    };
    assert_eq!(
        tending.lines(&look, 0),
        vec![format!(
            "stopped agents' timers the stop had noted, found running: {told}"
        )],
        "the plain line names forty and counts the rest"
    );
    assert_eq!(
        tending.lines(&look, 2_000),
        vec![rationed(
            &format!(
                "<4>stopped agents' timers the stop had noted, found running, as within \
                 the five minutes before: {told}; something is starting what the stop \
                 stops, so a timer may fire between looks"
            ),
            1
        )],
        "and so does the warning where they are found running again"
    );
}
