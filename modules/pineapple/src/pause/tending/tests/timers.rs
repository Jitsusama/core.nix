//! What the journal is told of a timer the stop had noted that a look
//! finds running and stops, once as a switch brings and rationed where
//! something is starting it.

use super::*;

const FOUND: &str = "stopped agents' timers the stop had noted, found running";
const STAYED: &str = "agents' timers the stop had noted are no longer found running";
const LOOK: u64 = 2_000;

/// A tend while `stop` stood that found each of `timers`, which the
/// stop had noted, running and stopped it.
fn found(stop: &str, timers: &[&str]) -> Tended {
    Tended {
        found_running: timers.iter().map(|timer| (*timer).to_owned()).collect(),
        ..waiting(stop)
    }
}

/// The plain line for `timers` found running.
fn once(timers: &str) -> String {
    format!("{FOUND}: {timers}")
}

/// The warning for `timers` found running within minutes.
fn kept(timers: &str) -> String {
    format!(
        "<4>{FOUND}, as within the five minutes before: {timers}; something is starting \
         what the stop stops, so a timer may fire between looks"
    )
}

/// What looks that find none running say, one every two seconds for
/// `looks` of them after `from`.
fn quiet(tending: &mut Tending, from: u64, looks: u64) -> Vec<String> {
    (1..=looks)
        .flat_map(|look| tending.lines(&waiting("stop-all-1"), from + look * LOOK))
        .collect()
}

#[test]
fn a_timer_something_keeps_starting_is_told_once_then_hourly_and_its_end_once() {
    let mut tending = Tending::default();
    let again = found("stop-all-1", &["cadence.timer"]);
    assert_eq!(
        tending.lines(&again, 0),
        vec![once("cadence.timer")],
        "a timer the stop noted, running as a switch starts it, is told plainly"
    );
    assert_eq!(
        tending.lines(&again, LOOK),
        vec![rationed(&kept("cadence.timer"), 1)],
        "found running at the next look it is a warning: something is starting it"
    );
    let untold: Vec<String> = (2..1800)
        .flat_map(|look| tending.lines(&again, look * LOOK))
        .collect();
    assert_eq!(
        untold,
        Vec::<String>::new(),
        "and it isn't told at each look of the hour, as it was thirty times a minute"
    );
    let hour = 60 * MINUTE + LOOK;
    assert_eq!(
        tending.lines(&again, hour),
        vec![rationed(&kept("cadence.timer"), 1)],
        "it is told again once the hour is out"
    );
    assert_eq!(
        quiet(&mut tending, hour, 150),
        Vec::<String>::new(),
        "five minutes of looks that find it stopped say nothing yet"
    );
    let still = waiting("stop-all-1");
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
        "running after that it is told plainly, and as a warning if it goes on, the \
         hour's line still counting"
    );
}

#[test]
fn a_timer_found_running_past_five_minutes_reads_as_a_switch_does() {
    let mut tending = Tending::default();
    let again = found("stop-all-1", &["cadence.timer"]);
    tending.lines(&again, 0);
    assert_eq!(
        tending.lines(&again, 5 * MINUTE + 1),
        vec![once("cadence.timer")],
        "more than five minutes on, a timer running again is told plainly"
    );
    assert_eq!(
        tending.lines(&again, 10 * MINUTE + 1),
        vec![rationed(&kept("cadence.timer"), 1)],
        "and at five minutes to the millisecond it is one something is starting"
    );
}

#[test]
fn a_timer_found_running_after_minutes_unlooked_isnt_said_to_have_stayed_stopped() {
    let mut tending = Tending::default();
    let again = found("stop-all-1", &["cadence.timer"]);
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
fn a_timer_found_running_as_five_calm_minutes_run_out_isnt_said_to_stay_stopped() {
    let mut tending = Tending::default();
    let again = found("stop-all-1", &["cadence.timer"]);
    tending.lines(&again, 0);
    tending.lines(&again, LOOK);
    assert_eq!(
        quiet(&mut tending, LOOK, 150),
        Vec::<String>::new(),
        "looks that find it stopped say nothing for five minutes"
    );
    let back = 152 * LOOK;
    assert_eq!(
        tending.lines(&again, back),
        vec![once("cadence.timer")],
        "the look past them, finding it running, says that alone and not that it is \
         no longer found running"
    );
    assert_eq!(
        quiet(&mut tending, back, 150),
        Vec::<String>::new(),
        "and five more minutes of looks that find it stopped say nothing"
    );
    assert_eq!(
        tending.lines(&waiting("stop-all-1"), back + 5 * MINUTE + 1),
        vec![STAYED.to_owned()],
        "before the end of the warning told is said"
    );
}

/// What a time no look watched says at `at`, where anything stood in
/// for the look.
type Unwatched<'a> = &'a dyn Fn(&mut Tending, u64) -> Vec<String>;

#[test]
fn minutes_no_look_watched_arent_counted_towards_timers_staying_stopped() {
    let passed = Tended {
        skipped: true,
        ..Tended::default()
    };
    let failed = || -> io::Result<Tended> { Err(io::Error::other("the folder can't be opened")) };
    let unwatched: [Unwatched; 3] = [
        &|_, _| Vec::new(),
        &|tending, at| tending.lines(&passed, at),
        &|tending, at| tending.told(&failed(), at),
    ];
    for (way, unwatched) in unwatched.iter().enumerate() {
        let mut tending = Tending::default();
        let again = found("stop-all-1", &["cadence.timer"]);
        tending.lines(&again, 0);
        tending.lines(&again, LOOK);
        let between: Vec<String> = (1..=12)
            .flat_map(|half| unwatched(&mut tending, LOOK + half * MINUTE / 2))
            .collect();
        let said = quiet(&mut tending, 6 * MINUTE + LOOK, 151);
        assert!(
            !between
                .iter()
                .chain(&said)
                .any(|line| line.contains(STAYED)),
            "six minutes with no look, each passed over or each tend failing whole (way \
             {way}), show nothing of a timer started every few seconds, so neither they \
             nor the five minutes of looks after say it stays stopped: {between:?} {said:?}"
        );
        let last = tending.lines(&waiting("stop-all-1"), 11 * MINUTE + 2 * LOOK + 1);
        assert_eq!(
            last.iter().filter(|line| *line == STAYED).count(),
            1,
            "which is said once looks on end have found none running for longer than \
             five minutes (way {way}): {last:?}"
        );
    }
}

#[test]
fn a_clock_stepped_back_starts_the_looks_that_find_none_running_over() {
    let mut tending = Tending::default();
    let again = found("stop-all-1", &["cadence.timer"]);
    tending.lines(&again, 60 * MINUTE);
    tending.lines(&again, 60 * MINUTE + LOOK);
    assert_eq!(
        quiet(&mut tending, 60 * MINUTE + LOOK, 100),
        Vec::<String>::new(),
        "looks that find it stopped say nothing for some minutes"
    );
    let said = quiet(&mut tending, 0, 151);
    assert_eq!(
        said,
        Vec::<String>::new(),
        "the clock stepped back an hour, five minutes of looks from the step say nothing"
    );
    assert_eq!(
        tending.lines(&waiting("stop-all-1"), 152 * LOOK),
        vec![STAYED.to_owned()],
        "and past them its end is said, an hour before the clock passes when it was \
         last found running"
    );
    let mut tending = Tending::default();
    tending.lines(&again, 0);
    tending.lines(&again, LOOK);
    quiet(&mut tending, LOOK, 140);
    assert_eq!(
        quiet(&mut tending, 125 * LOOK, 151),
        Vec::<String>::new(),
        "a step back of half a minute starts them over too: five minutes of looks from \
         it say nothing, though more than five have been watched since the timer ran"
    );
    assert_eq!(
        tending.lines(&waiting("stop-all-1"), 277 * LOOK),
        vec![STAYED.to_owned()],
        "and the look past them says its end"
    );
}

#[test]
fn a_timer_first_found_running_is_told_apart_from_one_something_is_starting() {
    let mut tending = Tending::default();
    tending.lines(&found("stop-all-1", &["cadence.timer"]), 0);
    let both = found("stop-all-1", &["cadence.timer", "pain-hear.timer"]);
    assert_eq!(
        tending.lines(&both, LOOK),
        vec![once("pain-hear.timer"), rationed(&kept("cadence.timer"), 1)],
        "the warning names only the timer found running before, the other told plainly"
    );
    assert_eq!(
        tending.lines(&both, 2 * LOOK),
        vec![rationed(&kept("cadence.timer, pain-hear.timer"), 2)],
        "and names both once both go on starting, as the hour's second line"
    );
}

#[test]
fn a_look_that_didnt_hold_agents_timers_starts_the_looks_that_find_none_running_over() {
    for what in ["timers", "timers' list", "work"] {
        let mut tending = Tending::default();
        let again = found("stop-all-1", &["cadence.timer"]);
        tending.lines(&again, 0);
        tending.lines(&again, LOOK);
        assert_eq!(
            quiet(&mut tending, LOOK, 149),
            Vec::<String>::new(),
            "looks that find it stopped say nothing until five minutes are out"
        );
        let unheld = Tended {
            unheld: vec![Unheld {
                what: what.to_owned(),
                why: format!("couldn't hold {what}"),
            }],
            ..waiting("stop-all-1")
        };
        let at = 152 * LOOK;
        let said = tending.lines(&unheld, at);
        assert!(
            !said.iter().any(|line| line.starts_with(STAYED)),
            "a look past them whose {what} failed doesn't say agents' timers stay \
             stopped, as it may have left one running: {said:?}"
        );
        let said = quiet(&mut tending, at, 151);
        assert!(
            !said.iter().any(|line| line.starts_with(STAYED)),
            "nor do five minutes of looks after it that held them: {said:?}"
        );
        let said = tending.lines(&waiting("stop-all-1"), at + 152 * LOOK);
        assert_eq!(
            said.iter().filter(|line| *line == STAYED).count(),
            1,
            "the look past those says it: {said:?}"
        );
    }
}

#[test]
fn another_stop_or_none_standing_starts_the_timers_telling_over() {
    let mut tending = Tending::default();
    let again = found("stop-all-1", &["cadence.timer"]);
    tending.lines(&again, 0);
    tending.lines(&again, LOOK);
    let other = found("stop-all-2", &["cadence.timer"]);
    assert_eq!(
        (
            tending.lines(&other, 2 * LOOK),
            tending.lines(&other, 3 * LOOK)
        ),
        (
            vec![once("cadence.timer")],
            vec![rationed(&kept("cadence.timer"), 1)]
        ),
        "under another stop a timer found running is told plainly, as that stop's \
         first, and its warning as the first of an hour of its own"
    );
    let none: Vec<String> = (1..=200)
        .flat_map(|look| tending.lines(&Tended::default(), 3 * LOOK + look * LOOK))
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
    tending.lines(&found("stop-all-1", &names), 0);
    for (look, (nth, timer)) in (1..).zip(names.iter().take(4).enumerate()) {
        assert_eq!(
            tending.lines(&found("stop-all-1", &[timer]), look * LOOK),
            vec![rationed(&kept(timer), nth + 1)],
            "each timer something is starting is one of the hour's four lines"
        );
    }
    assert_eq!(
        tending.lines(&found("stop-all-1", &["e.timer"]), 5 * LOOK),
        Vec::<String>::new(),
        "a fifth goes untold"
    );
    assert_eq!(
        quiet(&mut tending, 5 * LOOK, 150),
        Vec::<String>::new(),
        "five minutes of looks that find none running say nothing"
    );
    assert_eq!(
        tending.lines(&waiting("stop-all-1"), 5 * LOOK + 5 * MINUTE + 1),
        vec![spent(STAYED, "their starting")],
        "and the end says the hour's lines are spent"
    );
}
