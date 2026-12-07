//! Agents' work and timers started while a stop on everything stands,
//! as a switch starts timers: each is written into what the stop paused
//! before it is frozen or stopped, so the stop's resume undoes it, and
//! one that can't be written down runs on. What systemd couldn't list,
//! stop or freeze is told, and never as paused.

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
            vec!["systemctl --user stop -- pain-hear.timer".to_owned()],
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
            vec!["systemctl --user stop -- cadence.timer".to_owned()],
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
            vec!["systemctl --user stop -- pain-hear.timer cadence.timer".to_owned()]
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

#[test]
fn work_systemd_cant_list_is_told_and_what_the_record_names_is_frozen_again() {
    let state = scratch("work-unlisted");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    // The jobs sorter thaws one the stop froze.
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    here.refusing = Some("list-units --type=service");
    let unlisted = tended(&plan(), &state, 2, &mut here);
    let froze = asked_with(&here, "systemctl --user freeze").join(" ");
    assert!(
        froze.contains("work-1-2.scope")
            && !froze.contains("work-9-9.scope")
            && here.unit("work-1-2.scope").is_some_and(|unit| unit.frozen),
        "work the stop wrote down is frozen again though systemd lists none, and work \
         started since runs on: {froze}"
    );
    assert_eq!(
        (
            unlisted.froze.len(),
            unlisted.unheld[0].what.as_str(),
            whys(&unlisted)
        ),
        (
            0,
            "work",
            vec![
                "couldn't list agents' work: refused here, so any started since the stop \
                 runs on; it is listed again at each look"
            ]
        ),
        "which is told, with what it leaves running, where it went unsaid"
    );
    here.refusing = None;
    let listed = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (listed.froze, listed.unheld.len()),
        (vec!["work-9-9.scope".to_owned()], 0),
        "once systemd lists it, the work started since is frozen"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn timers_systemd_cant_list_are_told_and_those_the_record_names_are_stopped_again() {
    let state = scratch("timers-unlisted");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // A switch starts a timer the stop stopped, and one it never saw.
    here.timers
        .extend(["cadence.timer", "pain-hear.timer"].map(str::to_owned));
    here.refusing = Some("list-units --type=timer");
    let unlisted = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (asked_with(&here, "systemctl --user stop"), &here.timers),
        (
            vec!["systemctl --user stop -- cadence.timer cadence-day.timer".to_owned()],
            &vec!["pain-hear.timer".to_owned()]
        ),
        "the timers the stop wrote down are stopped again though systemd lists none, \
         and one started since runs on"
    );
    assert_eq!(
        (
            unlisted.froze.len(),
            named(&state, "pain-hear.timer"),
            whys(&unlisted)
        ),
        (
            0,
            0,
            vec![
                "couldn't list agents' timers: refused here, so any started since the \
                 stop runs on; they are listed again at each look"
            ]
        ),
        "which is told, and none is said paused or written down that wasn't listed"
    );
    here.refusing = Some("list-units");
    let neither = tended(&plan(), &state, 3, &mut here);
    let told = whys(&neither);
    assert!(
        told.len() == 1
            && told[0].starts_with("couldn't list agents' work: refused here, so ")
            && told[0].contains("; couldn't list agents' timers: refused here, so "),
        "where systemd lists neither, both are told as one thing that couldn't be held, \
         so the journal's hour of lines is one hour's: {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_timer_systemd_wont_stop_or_work_it_wont_freeze_is_told_and_not_as_paused() {
    let stop = "couldn't stop agents' timers pain-hear.timer: refused here; they are stopped \
                again at each look";
    let freeze = "couldn't freeze work-9-9.scope; it is frozen again at each look";
    for (name, refusing, paused, told) in [
        ("timer-unstopped", "--user stop", "work-9-9.scope", stop),
        ("work-unfrozen", "--user freeze", "pain-hear.timer", freeze),
    ] {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        here.units.push(running("work-9-9.scope", "jobs.slice"));
        here.timers.push("pain-hear.timer".to_owned());
        here.refusing = Some(refusing);
        let look = tended(&plan(), &state, 2, &mut here);
        assert_eq!(
            (look.froze.as_slice(), whys(&look)),
            (&[paused.to_owned()][..], vec![told]),
            "what systemd refused to hold is told as running on, the units it names \
             among them, and only what it held is said paused"
        );
        let record = json(&state.join("paused/stop-all-1.json"));
        let names = |key: &str, name: &str| {
            record[key]
                .as_array()
                .is_some_and(|all| all.iter().any(|one| one == name))
        };
        assert!(
            names("froze", "work-9-9.scope") && names("timers", "pain-hear.timer"),
            "each was written down before it was asked, so a resume undoes whichever \
             a later look holds: {record}"
        );
        here.refusing = None;
        let held = tended(&plan(), &state, 3, &mut here);
        assert!(
            held.unheld.is_empty()
                && here.timers.is_empty()
                && here.unit("work-9-9.scope").is_some_and(|unit| unit.frozen),
            "and the next look holds it: {:?}",
            held.unheld
        );
        let _ = fs::remove_dir_all(&state);
    }
}
