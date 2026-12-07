//! Agents' work and timers started while a stop on everything stands,
//! as a switch starts timers: each is written into what the stop paused
//! before it is frozen or stopped, so the stop's resume undoes it, and
//! one that can't be written down runs on.

use std::fs;
use std::path::Path;

use pineapple::pause;

use super::standing::{tended, whys};
use super::{asked_with, json, machine, plan, resumed, running, scratch};

/// How many times the record of `stop-all-1` names `timer` among those
/// it stopped.
fn named(state: &Path, timer: &str) -> usize {
    json(&state.join("paused/stop-all-1.json"))["timers"]
        .as_array()
        .map_or(0, |all| all.iter().filter(|one| *one == timer).count())
}

#[test]
fn a_timer_started_since_with_no_work_beside_it_is_written_down_and_stopped() {
    let state = scratch("timer-alone");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // A switch starts a timer the stop never saw, and no agents' work.
    here.timers.push("pain-hear.timer".to_owned());
    let look = tended(&plan(), &state, 60_001, &mut here);
    assert_eq!(
        (
            asked_with(&here, "systemctl --user stop"),
            look.froze,
            named(&state, "pain-hear.timer")
        ),
        (
            vec!["systemctl --user stop pain-hear.timer".to_owned()],
            vec!["pain-hear.timer".to_owned()],
            1
        ),
        "a timer alone is stopped, told and written down once"
    );
    resumed(&state, 200_000);
    here.asked.clear();
    pause::settle(&plan(), &state, "here", 200_000, &mut here).expect("settles");
    let started = asked_with(&here, "systemctl --user start").join(" ");
    assert!(
        started.contains("pain-hear.timer"),
        "so the stop's resume starts it again: {started}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_timer_started_since_that_cant_be_written_down_runs_on() {
    let state = scratch("timer-unwritable");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    fs::create_dir_all(state.join("paused/stop-all-1.new")).expect("a folder in the way");
    here.timers.push("pain-hear.timer".to_owned());
    let look = tended(&plan(), &state, 60_001, &mut here);
    let whats: Vec<&str> = look.unheld.iter().map(|one| one.what.as_str()).collect();
    assert_eq!(
        (
            asked_with(&here, "systemctl --user stop").len(),
            &here.timers,
            look.froze.len(),
            whats
        ),
        (
            0,
            &vec!["pain-hear.timer".to_owned()],
            0,
            vec!["work", "record"]
        ),
        "a timer nothing could write down isn't stopped, as no resume would start it \
         again, and that is told beside the starts that couldn't be asked"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_started_since_that_cant_be_written_down_runs_on_and_the_look_goes_on() {
    let state = scratch("work-unwritable");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let way = state.join("paused/stop-all-1.new");
    fs::create_dir_all(&way).expect("a folder in the way");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    // A switch starts a timer the stop stopped, and one it never saw.
    here.timers
        .extend(["cadence.timer", "pain-hear.timer"].map(str::to_owned));
    // The jobs sorter thaws one the stop froze.
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    let unwritten = tended(&plan(), &state, 60_001, &mut here);
    let froze = asked_with(&here, "systemctl --user freeze").join(" ");
    assert!(
        froze.contains("work-1-2.scope") && !froze.contains("work-9-9.scope"),
        "what the stop wrote down is frozen again, and work it couldn't write down runs \
         on, since nothing would thaw it at the resume: {froze}"
    );
    assert_eq!(
        (asked_with(&here, "systemctl --user stop"), &here.timers),
        (
            vec!["systemctl --user stop cadence.timer".to_owned()],
            &vec!["pain-hear.timer".to_owned()]
        ),
        "so too of timers: the one the stop wrote down is stopped again, and the one it \
         couldn't write down runs on"
    );
    let told = whys(&unwritten);
    assert!(
        unwritten.froze.is_empty()
            && told.len() == 2
            && unwritten.unheld[0].what == "work"
            && told[0].starts_with(
                "couldn't note agents' work or timers started since the stop, so they run \
                 on, as a pause nothing wrote down is one no resume undoes: "
            )
            && told[0].ends_with("; the note is tried again at each look")
            && told[1].starts_with("couldn't note that agents' starts are asked refused"),
        "which is told, and the look goes on to agents' starts, told too: {told:?}"
    );
    fs::remove_dir(&way).expect("the way cleared");
    here.timers.push("cadence.timer".to_owned());
    let written = tended(&plan(), &state, 60_003, &mut here);
    assert_eq!(
        (
            written.froze,
            written.unheld.len(),
            written.asked_starts,
            asked_with(&here, "systemctl --user stop")
        ),
        (
            ["work-9-9.scope", "pain-hear.timer", "cadence.timer"]
                .map(str::to_owned)
                .to_vec(),
            0,
            true,
            vec!["systemctl --user stop pain-hear.timer cadence.timer".to_owned()]
        ),
        "once the record can be written the work is frozen, each timer stopped and the \
         starts listed"
    );
    let record = json(&state.join("paused/stop-all-1.json"));
    let times = |key: &str, name: &str| {
        record[key]
            .as_array()
            .map(|all| all.iter().filter(|one| *one == name).count())
    };
    assert_eq!(
        (
            times("froze", "work-9-9.scope"),
            times("timers", "pain-hear.timer"),
            times("timers", "cadence.timer")
        ),
        (Some(1), Some(1), Some(1)),
        "and each is written down once, for the resume to undo: {record}"
    );
    let _ = fs::remove_dir_all(&state);
}
