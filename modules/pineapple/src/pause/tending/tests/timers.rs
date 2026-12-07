//! What the journal is told of a timer the stop had stopped that a look
//! finds running and stops again, once as a switch brings and rationed
//! where something keeps starting it.

use super::*;

const AGAIN: &str = "stopped agents' timers found running again";
const STAYED: &str = "agents' timers the stop stopped are no longer found running again";
const LOOK: u64 = 2_000;

/// A tend while `stop` stood that found each of `timers`, which the
/// stop had stopped, running and stopped it again.
fn restarted(stop: &str, timers: &[&str]) -> Tended {
    Tended {
        stopped: timers.iter().map(|timer| (*timer).to_owned()).collect(),
        ..waiting(stop)
    }
}

/// The plain line for `timers` stopped again.
fn once(timers: &str) -> String {
    format!("{AGAIN}: {timers}")
}

/// The warning for `timers` stopped again within minutes.
fn kept(timers: &str) -> String {
    format!(
        "<4>{AGAIN}, as within the five minutes before: {timers}; something keeps starting \
         what the stop stopped, so a timer may fire between looks"
    )
}

#[test]
fn a_timer_something_keeps_starting_is_told_once_then_hourly_and_its_end_once() {
    let mut tending = Tending::default();
    let again = restarted("stop-all-1", &["cadence.timer"]);
    assert_eq!(
        tending.lines(&again, 0),
        vec![once("cadence.timer")],
        "a timer the stop stopped, running again as a switch starts it, is told plainly"
    );
    assert_eq!(
        tending.lines(&again, LOOK),
        vec![rationed(&kept("cadence.timer"), 1)],
        "stopped again at the next look it is a warning: something keeps starting it"
    );
    let quiet: Vec<String> = (2..1800)
        .flat_map(|look| tending.lines(&again, look * LOOK))
        .collect();
    assert_eq!(
        quiet,
        Vec::<String>::new(),
        "and it isn't told at each look of the hour, as it was thirty times a minute"
    );
    let hour = 60 * MINUTE + LOOK;
    assert_eq!(
        tending.lines(&again, hour),
        vec![rationed(&kept("cadence.timer"), 1)],
        "it is told again once the hour is out"
    );
    let still = waiting("stop-all-1");
    let within: Vec<String> = (1..=150)
        .flat_map(|look| tending.lines(&still, hour + look * LOOK))
        .collect();
    assert_eq!(
        within,
        Vec::<String>::new(),
        "five minutes of looks that find it stopped say nothing yet"
    );
    assert_eq!(
        (
            tending.lines(&still, hour + 5 * MINUTE + 1),
            tending.lines(&still, hour + 5 * MINUTE + LOOK)
        ),
        (vec![STAYED.to_owned()], Vec::new()),
        "past them its end is said, once"
    );
    let back = hour + 6 * MINUTE;
    assert_eq!(
        (
            tending.lines(&again, back),
            tending.lines(&again, back + LOOK)
        ),
        (
            vec![once("cadence.timer")],
            vec![rationed(&kept("cadence.timer"), 2)]
        ),
        "running again after that it is told plainly, and as a warning if it keeps on, \
         the hour's line still counting"
    );
}

#[test]
fn a_timer_stopped_again_past_five_minutes_reads_as_a_switch_does() {
    let mut tending = Tending::default();
    let again = restarted("stop-all-1", &["cadence.timer"]);
    tending.lines(&again, 0);
    assert_eq!(
        tending.lines(&again, 5 * MINUTE + 1),
        vec![once("cadence.timer")],
        "more than five minutes on, a timer running again is told plainly"
    );
    assert_eq!(
        tending.lines(&again, 10 * MINUTE + 1),
        vec![rationed(&kept("cadence.timer"), 1)],
        "and at five minutes to the millisecond it is one something keeps starting"
    );
}

#[test]
fn a_timer_found_running_after_minutes_unlooked_isnt_said_to_have_stayed_stopped() {
    let mut tending = Tending::default();
    let again = restarted("stop-all-1", &["cadence.timer"]);
    tending.lines(&again, 0);
    tending.lines(&again, LOOK);
    assert_eq!(
        tending.lines(&again, 6 * MINUTE),
        vec![once("cadence.timer")],
        "the first look in minutes, finding it running, says so and not that it is no \
         longer found running"
    );
}

#[test]
fn a_timer_first_stopped_again_is_told_apart_from_one_that_keeps_starting() {
    let mut tending = Tending::default();
    tending.lines(&restarted("stop-all-1", &["cadence.timer"]), 0);
    let both = restarted("stop-all-1", &["cadence.timer", "pain-hear.timer"]);
    assert_eq!(
        tending.lines(&both, LOOK),
        vec![once("pain-hear.timer"), rationed(&kept("cadence.timer"), 1)],
        "the warning names only the timer stopped again before, the other told plainly"
    );
    assert_eq!(
        tending.lines(&both, 2 * LOOK),
        vec![rationed(&kept("cadence.timer, pain-hear.timer"), 2)],
        "and names both once both keep starting, as the hour's second line"
    );
}

#[test]
fn a_look_that_didnt_hold_agents_timers_says_nothing_of_their_staying_stopped() {
    for what in ["timers", "timers' list", "work"] {
        let mut tending = Tending::default();
        let again = restarted("stop-all-1", &["cadence.timer"]);
        tending.lines(&again, 0);
        tending.lines(&again, LOOK);
        let unheld = Tended {
            unheld: vec![Unheld {
                what: what.to_owned(),
                why: format!("couldn't hold {what}"),
            }],
            ..waiting("stop-all-1")
        };
        let said = tending.lines(&unheld, 6 * MINUTE);
        assert!(
            !said.iter().any(|line| line.starts_with(STAYED)),
            "a look whose {what} failed doesn't say agents' timers stay stopped, as it \
             may have left one running: {said:?}"
        );
        let said = tending.lines(&waiting("stop-all-1"), 6 * MINUTE + LOOK);
        assert_eq!(
            said.iter().filter(|line| *line == STAYED).count(),
            1,
            "the look after that held them says it: {said:?}"
        );
    }
}

#[test]
fn another_stop_or_none_standing_starts_the_timers_telling_over() {
    let mut tending = Tending::default();
    let again = restarted("stop-all-1", &["cadence.timer"]);
    tending.lines(&again, 0);
    tending.lines(&again, LOOK);
    assert_eq!(
        tending.lines(&restarted("stop-all-2", &["cadence.timer"]), 2 * LOOK),
        vec![once("cadence.timer")],
        "under another stop a timer running again is told plainly, as that stop's first"
    );
    tending.lines(&restarted("stop-all-2", &["cadence.timer"]), 3 * LOOK);
    let none: Vec<String> = (1..=4)
        .flat_map(|minute| tending.lines(&Tended::default(), 3 * LOOK + minute * 2 * MINUTE))
        .collect();
    assert_eq!(
        none,
        Vec::<String>::new(),
        "and once no stop stands nothing is said of timers staying stopped, as a resume \
         starts them"
    );
}

#[test]
fn the_end_says_where_the_hours_lines_of_timers_starting_are_spent() {
    let mut tending = Tending::default();
    let names = ["a.timer", "b.timer", "c.timer", "d.timer", "e.timer"];
    tending.lines(&restarted("stop-all-1", &names), 0);
    for (look, (nth, timer)) in (1..).zip(names.iter().take(4).enumerate()) {
        assert_eq!(
            tending.lines(&restarted("stop-all-1", &[timer]), look * LOOK),
            vec![rationed(&kept(timer), nth + 1)],
            "each timer that keeps starting is one of the hour's four lines"
        );
    }
    assert_eq!(
        tending.lines(&restarted("stop-all-1", &["e.timer"]), 5 * LOOK),
        Vec::<String>::new(),
        "a fifth goes untold"
    );
    assert_eq!(
        tending.lines(&waiting("stop-all-1"), 5 * LOOK + 5 * MINUTE + 1),
        vec![spent(STAYED, "their starting")],
        "and the end says the hour's lines are spent"
    );
}
