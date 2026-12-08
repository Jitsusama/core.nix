//! A resume's start of the timers its stop stopped. systemd starts
//! several as one job, so one a switch took away while the stop stood
//! fails the start of them all, as does one masked since: the rest are
//! asked once more without it, and only what is still left to start
//! keeps the resume unfinished.

use std::fs;
use std::path::{Path, PathBuf};

use pineapple::pause;

use super::{Machine, asked_with, machine, plan, resumed, scratch, tend};

/// The start of the three timers the stop stopped, and of the two left
/// once cadence-day.timer is gone.
const ALL: &str = "systemctl --user start -- cadence.timer cadence-day.timer pain-hear.timer";
const REST: &str = "systemctl --user start -- cadence.timer pain-hear.timer";
/// The three as a line names them; what is left of a resume that
/// started none of them; and what Joel is told of one that undid
/// everything.
const THREE: &str = "cadence.timer, cadence-day.timer, pain-hear.timer";
const EVERY: &str = "cadence.timer, cadence-day.timer, pain-hear.timer stopped";
const RESUMED: &str = "resuming every session on here and mac";

/// What Joel is told of a resume that couldn't start `timers`, for
/// `why`.
fn couldnt_start(timers: &str, why: &str) -> String {
    format!(
        "{RESUMED}; here couldn't start agents' timers {timers}: {why}, tried again each minute"
    )
}

/// A machine whose stop stopped three of agents' timers, resumed since,
/// in a state folder named `name`.
fn stopped(name: &str) -> (PathBuf, Machine) {
    let state = scratch(name);
    let mut here = machine();
    here.timers.push("pain-hear.timer".to_owned());
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.asked.clear();
    (state, here)
}

/// What Joel is told of the resume's undo on `here`, and each start it
/// asked of systemd.
fn undone(state: &Path, here: &mut Machine) -> (String, Vec<String>) {
    let took = pause::settle(&plan(), state, "here", 2, here).expect("settles");
    (
        pause::said("resuming", &took, None),
        asked_with(here, "systemctl --user start"),
    )
}

#[test]
fn a_timer_a_switch_took_away_doesnt_keep_the_rest_from_starting() {
    let (state, mut here) = stopped("start-gone");
    here.gone.push("cadence-day.timer");
    assert_eq!(
        undone(&state, &mut here),
        (RESUMED.to_owned(), vec![ALL.to_owned(), REST.to_owned()]),
        "the timer systemd no longer knows fails the start of them all, so the two it \
         knows are asked started once more without it, and nothing is told of a timer \
         that has nothing left to start"
    );
    assert_eq!(
        (here.timers.as_slice(), pause::left(&state).len()),
        (
            ["cadence.timer".to_owned(), "pain-hear.timer".to_owned()].as_slice(),
            0
        ),
        "both run again and the resume is finished, where it was asked again each \
         minute for as long as the timer stayed gone, starting none"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_timer_masked_since_is_left_and_doesnt_keep_the_rest_from_starting() {
    const DAY: &str = "systemctl --user start -- cadence-day.timer";
    const LAST: &str = "systemctl --user start -- pain-hear.timer";
    let (state, mut here) = stopped("start-masked");
    here.gone.push("cadence.timer");
    here.unloaded.push(("cadence-day.timer", "masked"));
    assert_eq!(
        undone(&state, &mut here),
        (
            couldnt_start("cadence-day.timer", "cadence-day.timer is masked"),
            vec![ALL.to_owned(), LAST.to_owned()]
        ),
        "the timer systemd won't start fails the start of them all, as the gone one \
         does, so the one it will is asked started once more without either, and Joel \
         is told the masked one by name with what systemd says of it, not what the \
         start said of the gone one"
    );
    assert_eq!(
        (here.timers.as_slice(), pause::left(&state)),
        (
            ["pain-hear.timer".to_owned()].as_slice(),
            vec!["cadence-day.timer stopped".to_owned()]
        ),
        "that one runs again and only the masked one is left, where all three stayed \
         stopped for as long as it was masked"
    );
    here.asked.clear();
    tend(&state, 2 + 60_000, &mut here);
    assert_eq!(
        (
            asked_with(&here, "systemctl --user start"),
            pause::left(&state).len()
        ),
        (vec![DAY.to_owned()], 1),
        "a minute on it alone is asked started, once, and is still left"
    );
    here.asked.clear();
    here.unloaded.clear();
    tend(&state, 2 + 120_000, &mut here);
    assert_eq!(
        (here.asked.as_slice(), pause::left(&state).len()),
        ([DAY.to_owned()].as_slice(), 0),
        "and once it is unmasked the next look starts it and the resume is finished"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn each_timer_systemd_hasnt_loaded_is_told_with_what_its_unit_is() {
    let (state, mut here) = stopped("start-two-unloaded");
    here.unloaded.push(("cadence.timer", "masked"));
    here.unloaded.push(("cadence-day.timer", "bad-setting"));
    assert_eq!(
        undone(&state, &mut here),
        (
            couldnt_start(
                "cadence.timer, cadence-day.timer",
                "cadence.timer is masked, cadence-day.timer is bad-setting"
            ),
            vec![
                ALL.to_owned(),
                "systemctl --user start -- pain-hear.timer".to_owned()
            ]
        ),
        "Joel is told of each timer left what systemd says its unit is, in the order \
         the stop stopped them, and the one systemd has loaded is asked started alone"
    );
    assert_eq!(
        (here.timers.as_slice(), pause::left(&state)),
        (
            ["pain-hear.timer".to_owned()].as_slice(),
            vec!["cadence.timer, cadence-day.timer stopped".to_owned()]
        ),
        "that one runs again and both of the others are left"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_stop_that_stopped_no_timer_has_its_resume_ask_no_start() {
    let state = scratch("start-none");
    let mut here = machine();
    here.timers.clear();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.asked.clear();
    assert_eq!(
        undone(&state, &mut here),
        (RESUMED.to_owned(), Vec::new()),
        "a start that names no timer is one systemctl refuses, so none is asked"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn only_the_timers_still_left_to_start_keep_a_resume_unfinished() {
    let (state, mut here) = stopped("start-rest-refused");
    here.gone.push("cadence-day.timer");
    here.refusing = Some("start -- cadence.timer pain-hear.timer");
    assert_eq!(
        undone(&state, &mut here),
        (
            couldnt_start("cadence.timer, pain-hear.timer", "refused here"),
            vec![ALL.to_owned(), REST.to_owned()]
        ),
        "where the start of the rest is refused, Joel is told the two left and why that \
         was, not what was said of the timer that is gone"
    );
    assert_eq!(
        pause::left(&state),
        ["cadence.timer, pain-hear.timer stopped"],
        "and only those two are left, the gone one as good as started"
    );
    here.asked.clear();
    here.refusing = None;
    tend(&state, 2 + 60_000, &mut here);
    assert_eq!(
        (here.asked.as_slice(), pause::left(&state).len()),
        ([REST.to_owned()].as_slice(), 0),
        "so a minute on only they are asked started, in one start that nothing fails"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_refusal_is_told_by_its_first_line_cut_on_its_own_with_what_is_said_beside_it() {
    // As systemctl says more than a line: nothing drawn, why, and more.
    const LINES: &str = "\u{200b}\nrefused first\nlater";
    // As it says one line in colour, longer than is told of a cause,
    // with how it ended set after the colour's end as a run sets it;
    // leaked, as what the machine refuses with is held for the run.
    let said = "x".repeat(350);
    let ended = format!("{said} (exit status: 1)");
    let long: &'static str = format!("\u{1b}[0;1;31m{said}\u{1b}[0m (exit status: 1)").leak();
    let cut = |kept| format!("{} ... {}", &ended[..kept], &ended[ended.len() - 100..]);
    // Each: what is refused and what it says, a timer systemd hasn't
    // loaded, and why Joel is told the three are left.
    let rows = [
        (
            "start-lines-unloaded",
            ("--user start", LINES),
            Some(("cadence-day.timer", "bad-setting")),
            "refused first, and cadence-day.timer is bad-setting".to_owned(),
        ),
        (
            "start-lines-unshown",
            ("--user s", LINES),
            None,
            "refused first, and systemd wouldn't show which are left: refused first".to_owned(),
        ),
        (
            "start-long-unloaded",
            ("--user start", long),
            Some(("cadence-day.timer", "bad-setting")),
            format!("{}, and cadence-day.timer is bad-setting", cut(257)),
        ),
        (
            "start-long-unshown",
            ("--user s", long),
            None,
            format!(
                "{0}, and systemd wouldn't show which are left: {0}",
                cut(73)
            ),
        ),
    ];
    for (name, (refusing, refusal), unloaded, why) in rows {
        let (state, mut here) = stopped(name);
        here.refusing = Some(refusing);
        here.refusal = Some(refusal);
        here.unloaded.extend(unloaded);
        assert_eq!(
            undone(&state, &mut here).0,
            couldnt_start(THREE, &why),
            "{name}: of a refusal's lines the first that says something is why, so what \
             an unloaded timer's unit is, or that systemd wouldn't show the timers, is \
             still told beside it and not lost behind the lines after; a long one is \
             cut on its own, without its colours and to what the other leaves, so \
             what is said beside it stays"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_refused_start_leaves_what_systemd_doesnt_say_is_started_or_gone() {
    // Each: what the machine does before the start is refused; then
    // what Joel is told, what is left, and how many times systemd is
    // asked to start and to show the timers.
    type Staged = fn(&mut Machine);
    type Came = (String, &'static [&'static str], (usize, usize));
    let rows: [(&str, Staged, Came); 6] = [
        (
            "start-running-already",
            |here| {
                let ran = ["cadence.timer", "cadence-day.timer", "pain-hear.timer"];
                here.timers.extend(ran.map(str::to_owned));
            },
            (RESUMED.to_owned(), &[], (1, 1)),
        ),
        (
            "start-all-refused",
            |_| {},
            (couldnt_start(THREE, "refused here"), &[EVERY], (1, 1)),
        ),
        (
            "start-unshown",
            |here| {
                here.gone.push("cadence.timer");
                here.unshown.push("pain-hear.timer");
                here.timers.push("cadence-day.timer".to_owned());
            },
            (
                couldnt_start("pain-hear.timer", "refused here"),
                &["pain-hear.timer stopped"],
                (2, 1),
            ),
        ),
        (
            "start-unloaded-rest-refused",
            |here| here.unloaded.push(("cadence-day.timer", "bad-setting")),
            (
                couldnt_start(THREE, "refused here, and cadence-day.timer is bad-setting"),
                &[EVERY],
                (2, 1),
            ),
        ),
        (
            "start-show-refused",
            |here| {
                // Only the show is refused: the start fails on the
                // timer that is gone, which a show that answered
                // would say, and the rest would be started without.
                here.gone.push("cadence-day.timer");
                here.refusing = Some("--user show");
            },
            (
                couldnt_start(
                    THREE,
                    "Failed to enqueue jobs: Unit cadence-day.timer not found. (exit status: \
                     5), and systemd wouldn't show which are left: refused here",
                ),
                &[EVERY],
                (1, 1),
            ),
        ),
        (
            "start-unanswered",
            |here| here.refusal = Some("no answer in 6 s"),
            (couldnt_start(THREE, "no answer in 6 s"), &[EVERY], (1, 0)),
        ),
    ];
    for (name, staged, (told, left, asked)) in rows {
        let (state, mut here) = stopped(name);
        here.refusing = Some("--user start");
        staged(&mut here);
        let (said, starts) = undone(&state, &mut here);
        let shows = asked_with(&here, "systemctl --user show").len();
        assert_eq!(
            (said, pause::left(&state), (starts.len(), shows)),
            (
                told,
                left.iter().map(|one| (*one).to_owned()).collect::<Vec<_>>(),
                asked
            ),
            "{name}: a timer that runs already or is gone has nothing left to start; \
             one systemd says nothing of is still left; where the start of the rest is \
             refused one systemd hasn't loaded is left with them, and what its unit \
             is is told beside why; where it won't say of any every one is, and why says \
             it wouldn't show them; and where it gave the start no answer and so isn't \
             asked, every one is. Each line names the timers left"
        );
        let _ = fs::remove_dir_all(&state);
    }
}
