//! Agents' work and timers started while a stop on everything stands,
//! as a switch starts timers: each is written into what the stop paused
//! before it is frozen or stopped, so the stop's resume undoes it, and
//! one that can't be written down runs on. What systemd couldn't list,
//! stop or freeze is told, and never as paused.

use std::fs;
use std::path::Path;
use std::sync::PoisonError;

use pineapple::pause;

use pineapple::pause::{Runs, Tended};

use super::standing::{tended, whys};
use super::{FORKS, FROZEN, Machine, asked_with, json, machine, plan, resumed, running, scratch};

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
            && unwritten.found_running == ["cadence.timer"]
            && told.len() == 2
            && unwritten.unheld[0].what == "work"
            && told[0].starts_with(
                "couldn't note agents' work or timers started since the stop, so they run \
                 on, as a pause nothing wrote down is one no resume undoes: "
            )
            && told[0].ends_with("; the note is tried again at each look")
            && told[1].starts_with("couldn't note that agents' starts are asked refused"),
        "which is told, the timer found running said as that and nothing as new, and \
         the look goes on to agents' starts, told too: {told:?}"
    );
    fs::remove_dir(&way).expect("the way cleared");
    here.timers.push("cadence.timer".to_owned());
    let written = tended(&plan(), &state, 60_003, &mut here);
    assert_eq!(
        (
            written.froze,
            written.found_running,
            written.unheld.len(),
            written.asked_starts,
            asked_with(&here, "systemctl --user stop")
        ),
        (
            ["work-9-9.scope", "pain-hear.timer"]
                .map(str::to_owned)
                .to_vec(),
            vec!["cadence.timer".to_owned()],
            0,
            true,
            vec!["systemctl --user stop -- pain-hear.timer cadence.timer".to_owned()]
        ),
        "once the record can be written the work is frozen, each timer stopped, the one \
         the stop had noted said apart from what is new, and the starts listed"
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

/// What Joel is told where systemd can't list agents' work, and then
/// their timers, and refuses saying so.
const WORK_UNLISTED: &str = "couldn't list agents' work: refused here, so any started since the \
                             stop runs on; it is listed again at each look";
const TIMERS_UNLISTED: &str = "couldn't list agents' timers: refused here, so any started since \
                               the stop runs on; they are listed again at each look";

/// What each thing a tend couldn't hold is told as being of.
fn whats(tended: &Tended) -> Vec<&str> {
    tended.unheld.iter().map(|one| one.what.as_str()).collect()
}

#[test]
fn work_systemd_cant_list_is_told_and_what_the_record_names_is_frozen_again() {
    let state = scratch("work-unlisted");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    // The jobs sorter thaws one the stop froze, another ends, and a
    // switch starts a timer the stop never saw.
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    here.units.retain(|unit| unit.id != "timed.service");
    here.timers.push("pain-hear.timer".to_owned());
    here.refusing = Some("list-units --type=service");
    let unlisted = tended(&plan(), &state, 2, &mut here);
    let froze = asked_with(&here, "systemctl --user freeze").join(" ");
    assert!(
        froze.contains("work-1-2.scope")
            && froze.contains("timed.service")
            && !froze.contains("work-9-9.scope")
            && here.unit("work-1-2.scope").is_some_and(|unit| unit.frozen),
        "work the stop wrote down is frozen again though systemd lists none, and work \
         started since runs on: {froze}"
    );
    assert_eq!(
        (whats(&unlisted), whys(&unlisted)),
        (vec!["work's list"], vec![WORK_UNLISTED]),
        "which is told, with what it leaves running, where it went unsaid; a unit the \
         record names that ended since fails the freeze of them all, and is as good as \
         frozen and no failure"
    );
    assert_eq!(
        (
            unlisted.froze,
            named(&state, "pain-hear.timer"),
            &here.timers
        ),
        (vec!["pain-hear.timer".to_owned()], 1, &Vec::new()),
        "and a timer started since is written down, stopped and said paused all the same"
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
    // A switch starts a timer the stop stopped and one it never saw, and
    // takes another the stop stopped away; agents' work starts too.
    here.timers
        .extend(["cadence.timer", "pain-hear.timer"].map(str::to_owned));
    here.gone.push("cadence-day.timer");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    here.refusing = Some("list-units --type=timer");
    let unlisted = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (asked_with(&here, "systemctl --user stop"), &here.timers),
        (
            [
                "systemctl --user stop -- cadence.timer cadence-day.timer",
                "systemctl --user stop -- cadence.timer"
            ]
            .map(str::to_owned)
            .to_vec(),
            &vec!["pain-hear.timer".to_owned()]
        ),
        "the timers the stop wrote down are stopped again though systemd lists none, \
         and one started since runs on; the one it no longer knows fails the stop of \
         them all, so the one still running is asked stopped once more without it"
    );
    assert_eq!(
        (
            whats(&unlisted),
            whys(&unlisted),
            named(&state, "pain-hear.timer")
        ),
        (vec!["timers' list"], vec![TIMERS_UNLISTED], 0),
        "which is told, and none is written down that wasn't listed; a timer the record \
         names that systemd no longer knows is as good as stopped and no failure"
    );
    assert!(
        unlisted.froze == ["work-9-9.scope"]
            && here.unit("work-9-9.scope").is_some_and(|unit| unit.frozen),
        "and work started since is frozen and said paused all the same: {:?}",
        unlisted.froze
    );
    here.refusing = Some("list-units");
    let neither = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (whats(&neither), whys(&neither)),
        (
            vec!["work's list", "timers' list"],
            vec![WORK_UNLISTED, TIMERS_UNLISTED]
        ),
        "where systemd lists neither, each is told as a thing of its own that couldn't \
         be held, so that neither spends the other's lines in the journal"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn systemd_that_gives_no_answer_is_asked_to_hold_nothing_it_didnt_list() {
    let state = scratch("systemd-unanswering");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // The jobs sorter thaws one the stop froze, and a switch starts a
    // timer it stopped.
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    here.timers.push("cadence.timer".to_owned());
    here.refusal = Some("no answer in 6 s");
    here.refusing = Some("list-units");
    let unlisted = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        asked_with(&here, "systemctl"),
        [
            "systemctl --user list-units --type=service,scope --state=running --plain \
             --no-legend --no-pager",
            "systemctl --user list-units --type=timer --state=active --plain --no-legend \
             --no-pager -- cadence*.timer pain-hear.timer"
        ],
        "a systemd that gave a list no answer would answer a hold of what the record \
         names no sooner, and each wait holds up the look and a resume, so only the lists \
         are asked, the timers' of the plan's own after the word that ends its options"
    );
    assert_eq!(
        whys(&unlisted),
        [
            "couldn't list agents' work: no answer in 6 s, so any started since the stop \
             runs on, and what the stop froze isn't frozen again while systemd doesn't \
             answer; it is listed again at each look",
            "couldn't list agents' timers: no answer in 6 s, so any started since the stop \
             runs on, and those the stop stopped aren't stopped again while systemd doesn't \
             answer; they are listed again at each look"
        ],
        "and Joel is told what that leaves running"
    );
    here.refusing = Some("--user stop");
    let unstopped = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        (
            whys(&unstopped),
            asked_with(&here, "systemctl --user show ")
                .iter()
                .filter(|asked| asked.ends_with(" -- cadence.timer"))
                .count(),
            here.unit("work-1-2.scope").is_some_and(|unit| unit.frozen)
        ),
        (
            vec![
                "couldn't stop agents' timers cadence.timer: no answer in 6 s; they are \
                 stopped again at each look"
            ],
            0,
            true
        ),
        "a stop it gave no answer isn't followed by asking which timers still run, each \
         being told as running, while the work it does list is frozen"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_show_of_all_that_runs_given_no_answer_still_has_the_records_work_frozen_again() {
    let state = scratch("show-unanswering");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // The jobs sorter thaws one the stop froze, and work starts beside
    // it, under a load that has a show of every running unit run out.
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    here.refusal = Some("no answer in 6 s");
    here.refusing = Some("--user show");
    here.asked.clear();
    let look = tended(&plan(), &state, 2, &mut here);
    let frozen = |unit: &str, here: &mut Machine| here.unit(unit).is_some_and(|unit| unit.frozen);
    assert_eq!(
        (
            whys(&look),
            asked_with(&here, "systemctl --user freeze"),
            frozen("work-1-2.scope", &mut here),
            frozen("work-9-9.scope", &mut here),
        ),
        (
            vec![
                "couldn't list agents' work: systemd named the running units, and showing \
                 them all got no answer in 6 s, so any started since the stop runs on; it \
                 is listed again at each look"
            ],
            vec![format!("systemctl --user freeze -- {FROZEN}")],
            true,
            false,
        ),
        "a systemd that named what runs and gave the show of it all no answer is still \
         asked to freeze what the record names, a far smaller ask, and Joel is told \
         only that work started since runs on"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn systemd_that_refuses_every_ask_has_each_told_and_nothing_said_paused() {
    let state = scratch("systemd-refusing");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    here.unit("work-1-2.scope")
        .expect("frozen at the stop")
        .frozen = false;
    here.timers.push("cadence.timer".to_owned());
    let record = json(&state.join("paused/stop-all-1.json"));
    // As a user's manager that is starting again refuses each.
    here.refusing = Some("systemctl");
    let look = tended(&plan(), &state, 2, &mut here);
    let unfrozen = format!(
        "couldn't freeze {}: refused here, and systemd wouldn't show which are left: refused \
         here; it is frozen again at each look",
        FROZEN.replace(' ', ", ")
    );
    assert_eq!(
        whats(&look),
        ["work's list", "timers' list", "timers", "work's freeze"],
        "each way systemd failed the look is a thing of its own"
    );
    assert_eq!(
        (look.froze.len(), whys(&look)),
        (
            0,
            vec![
                WORK_UNLISTED,
                TIMERS_UNLISTED,
                "couldn't stop agents' timers cadence.timer, cadence-day.timer: refused \
                 here, and systemd wouldn't show which are left: refused here; they are \
                 stopped again at each look",
                unfrozen.as_str()
            ]
        ),
        "each ask systemd refused is told, the stop and the freeze of what the record \
         names among them, every name being told where it won't say which still run"
    );
    assert_eq!(
        json(&state.join("paused/stop-all-1.json")),
        record,
        "and nothing is written down that it never listed"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_that_wont_freeze_under_new_names_never_spends_the_lines_of_a_list_that_fails() {
    let state = scratch("work-rationed");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = pause::Tending::default();
    let started = [
        "a-1.scope",
        "b-1.scope",
        "c-1.scope",
        "d-1.scope",
        "e-1.scope",
    ];
    let told: Vec<Vec<String>> = started
        .into_iter()
        .zip(2..)
        .map(|(unit, at)| {
            here.units.push(running(unit, "jobs.slice"));
            here.stuck.push(unit);
            tending.lines(&tended(&plan(), &state, at, &mut here), at)
        })
        .collect();
    assert_eq!(
        told.iter().map(Vec::len).collect::<Vec<_>>(),
        [1, 1, 1, 1, 0],
        "work that won't freeze is told in new words as more starts, four times an hour: \
         {told:?}"
    );
    assert!(
        told[3][0].starts_with("<4>couldn't freeze a-1.scope, b-1.scope, c-1.scope, d-1.scope:"),
        "each time naming all that runs on: {told:?}"
    );
    here.refusing = Some("list-units --type=service");
    let after = tending.lines(&tended(&plan(), &state, 7, &mut here), 7);
    assert!(
        after.len() == 1
            && after[0].starts_with(&format!("<4>{WORK_UNLISTED}; "))
            && after[0].ends_with("line 1 of at most 4 in the last hour"),
        "and a list that then fails, leaving all started since to run on, is told at \
         once, its lines being its own: {after:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_that_wont_freeze_again_after_it_did_is_told_again_though_no_starts_were_asked() {
    let state = scratch("work-refrozen");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let mut tending = pause::Tending::default();
    let mut told =
        |here: &mut super::Machine, at: u64| tending.lines(&tended(&plan(), &state, at, here), at);
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    here.stuck.push("work-9-9.scope");
    assert_eq!(
        (told(&mut here, 2).len(), told(&mut here, 3).len()),
        (1, 0),
        "work that won't freeze is told once while it fails the same way"
    );
    here.stuck.clear();
    assert_eq!(
        told(&mut here, 4),
        ["none of agents' work systemd lists as running is left unfrozen"],
        "the look that freezes it says so, as the journal's last word on it would \
         otherwise be that it couldn't be frozen"
    );
    assert!(
        here.unit("work-9-9.scope").is_some_and(|unit| unit.frozen),
        "and it is frozen"
    );
    // The jobs sorter thaws it by its cgroup, systemd going on saying
    // it is frozen, and systemd refuses the freeze again.
    here.unit("work-9-9.scope").expect("still running").frozen = false;
    here.stuck.push("work-9-9.scope");
    let again = told(&mut here, 5);
    assert!(
        again.len() == 1 && again[0].starts_with("<4>couldn't freeze work-9-9.scope: "),
        "a failure that ended at a look is told when it comes back in the same words, \
         as the work is looked at in every look and not only as starts are asked; and \
         it is told of the unit systemd names though systemd still says it is frozen, \
         and of none of those it froze beside it: {again:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_timer_systemd_wont_stop_or_work_it_wont_freeze_is_told_and_not_as_paused() {
    let stop = "couldn't stop agents' timers pain-hear.timer: refused here; they are stopped \
                again at each look";
    let freeze = "couldn't freeze work-9-9.scope: Failed to freeze unit work-9-9.scope: Device \
                  or resource busy (exit status: 1); it is frozen again at each look";
    let unstopped: fn(&mut super::Machine) = |here| here.refusing = Some("--user stop");
    let unfrozen: fn(&mut super::Machine) = |here| here.stuck.push("work-9-9.scope");
    for (name, fails, paused, told) in [
        ("timer-unstopped", unstopped, "work-9-9.scope", stop),
        ("work-unfrozen", unfrozen, "pain-hear.timer", freeze),
    ] {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        here.units.push(running("work-9-9.scope", "jobs.slice"));
        here.timers.push("pain-hear.timer".to_owned());
        fails(&mut here);
        let look = tended(&plan(), &state, 2, &mut here);
        assert_eq!(
            (look.froze.as_slice(), whys(&look)),
            (&[paused.to_owned()][..], vec![told]),
            "what systemd refused to hold is told as running on, the units it names \
             among them, and only what it held is said paused"
        );
        assert_eq!(
            asked_with(&here, "systemctl --user stop"),
            ["systemctl --user stop -- pain-hear.timer"],
            "a stop is asked once, refused or not, where every timer it named still runs"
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
        here.stuck.clear();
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

#[test]
fn a_timer_the_stop_noted_that_runs_again_is_said_found_running_and_not_as_new() {
    let state = scratch("timer-again");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // Something starts a timer the stop stopped, before each look.
    for at in [2, 3] {
        here.timers.push("cadence.timer".to_owned());
        let look = tended(&plan(), &state, at, &mut here);
        assert_eq!(
            (
                look.froze,
                look.found_running,
                &here.timers,
                named(&state, "cadence.timer")
            ),
            (Vec::new(), vec!["cadence.timer".to_owned()], &Vec::new(), 1),
            "it is stopped and said as found running at each look, never as new to \
             the stop, and stays written down once"
        );
    }
    here.timers.push("cadence.timer".to_owned());
    here.refusing = Some("--user stop");
    let look = tended(&plan(), &state, 4, &mut here);
    assert_eq!(
        (whys(&look), &look.froze, &look.found_running),
        (
            vec![
                "couldn't stop agents' timers cadence.timer: refused here; they are \
                 stopped again at each look"
            ],
            &Vec::new(),
            &Vec::new()
        ),
        "and one systemd wouldn't stop isn't said stopped"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The fake machine, with `timer` started before each list of agents'
/// timers, as something starting it inside a look does.
struct Starting {
    machine: Machine,
    timer: &'static str,
}

impl Runs for Starting {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let listed = args.iter().any(|arg| arg == "--type=timer");
        if listed && !self.machine.timers.iter().any(|one| one == self.timer) {
            self.machine.timers.push(self.timer.to_owned());
        }
        self.machine.run(program, args)
    }
}

#[test]
fn a_timer_two_stops_noted_that_starts_between_them_in_a_look_is_named_once() {
    let state = scratch("timer-twice");
    let mut here = Starting {
        machine: machine(),
        timer: "cadence.timer",
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here.machine).expect("stops");
    // Running again as the second stop is said, so both note it.
    here.machine.timers.push("cadence.timer".to_owned());
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here.machine).expect("stops again");
    here.machine.asked.clear();
    let look = {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        pause::tend(&plan(), &state, "here", 3, &mut here).expect("tends")
    };
    let stop = "systemctl --user stop -- cadence.timer".to_owned();
    assert_eq!(
        (
            asked_with(&here.machine, "systemctl --user stop"),
            look.froze,
            look.found_running
        ),
        (
            vec![stop.clone(), stop],
            Vec::new(),
            vec!["cadence.timer".to_owned()]
        ),
        "each stop finds it running and stops it, and the look names it once, so its \
         line reads the same from look to look and is rationed as one"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_timer_that_ends_as_the_stop_of_the_rest_is_refused_isnt_told_as_running() {
    let state = scratch("timer-ended");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // A switch starts the timers the stop stopped and one it never saw,
    // and takes one away again once the look has listed them.
    here.timers
        .extend(["cadence.timer", "cadence-day.timer", "pain-hear.timer"].map(str::to_owned));
    here.gone.push("cadence-day.timer");
    here.refusing = Some("stop -- cadence.timer pain-hear.timer");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        asked_with(&here, "systemctl --user stop"),
        [
            "systemctl --user stop -- cadence.timer cadence-day.timer pain-hear.timer",
            "systemctl --user stop -- cadence.timer pain-hear.timer"
        ],
        "the timer systemd no longer knows fails the stop of them all, so the two still \
         running are asked stopped once more without it"
    );
    assert_eq!(
        (whys(&look), &look.froze, &look.found_running),
        (
            vec![
                "couldn't stop agents' timers cadence.timer, pain-hear.timer: refused here; \
                 they are stopped again at each look"
            ],
            &Vec::new(),
            &vec!["cadence-day.timer".to_owned()]
        ),
        "and where that is refused, only those two are told as running, with why they \
         were refused and not what was said of the other, which is as good as stopped \
         and, as one the stop had noted, said found running and not as new"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_refused_stop_systemd_then_wont_show_is_told_with_each_in_its_own_words() {
    let state = scratch("timer-unshown");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // A switch starts two timers and takes one away once the look has
    // listed them, so their stop fails; and systemd then shows nothing,
    // saying so in more than one line.
    here.timers
        .extend(["cadence.timer", "cadence-day.timer"].map(str::to_owned));
    here.gone.push("cadence-day.timer");
    here.refusing = Some("--user show");
    here.refusal = Some("\u{200b}\nno show here\nlater");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look)[1..],
        [
            "couldn't stop agents' timers cadence.timer, cadence-day.timer: Failed to \
          enqueue jobs: Unit cadence-day.timer not loaded. (exit status: 5), and systemd \
          wouldn't show which are left: no show here; they are stopped again at each look"
        ],
        "what the stop said comes first and what the show said after, each its first \
         line that says something, and both timers are told as none is known stopped"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_freeze_that_names_no_unit_or_gets_no_answer_has_every_unit_told() {
    let which = format!(
        "systemctl --user show --property=Id,Slice,FreezerState,ActiveState,LoadState -- {FROZEN}"
    );
    for (name, refusal, shown) in [
        ("freeze-unnamed", "refused here", 1),
        ("freeze-unanswered", "no answer in 6 s", 0),
    ] {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        here.refusal = Some(refusal);
        here.refusing = Some("--user freeze");
        let look = tended(&plan(), &state, 2, &mut here);
        let unfrozen = format!(
            "couldn't freeze {}: {refusal}; it is frozen again at each look",
            FROZEN.replace(' ', ", ")
        );
        assert_eq!(
            (whys(&look), asked_with(&here, &which).len()),
            (vec![unfrozen.as_str()], shown),
            "systemd says each unit is frozen, as it does of one the jobs sorter thawed, \
             so where the freeze failed and named none, nothing says which froze and \
             every one is told, with what the freeze said; one given no answer isn't \
             followed by asking which did ({refusal})"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn work_a_failed_freeze_doesnt_name_is_told_where_systemd_says_it_runs() {
    let state = scratch("freeze-cut-short");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    // As a systemctl other than the one read here, 262, which goes on
    // past a unit it couldn't freeze: one that stopped at the first,
    // asking nothing of the rest, staged to show that what systemd says
    // runs is told though the freeze doesn't name it.
    here.refusal = Some("Failed to freeze unit jobs.service: Device or resource busy");
    here.refusing = Some("--user freeze");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look),
        [
            "couldn't freeze jobs.service, work-9-9.scope: Failed to freeze unit jobs.service: \
             Device or resource busy; it is frozen again at each look"
        ],
        "the unit the freeze names is told, and so is one it doesn't name that systemd \
         says still runs, while those it says are frozen and doesn't name are passed over"
    );
    let _ = fs::remove_dir_all(&state);
}
