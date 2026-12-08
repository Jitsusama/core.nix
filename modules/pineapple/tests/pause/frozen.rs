//! What is told of agents' work systemd wouldn't freeze or thaw, and of
//! a timer it wouldn't stop, by what it then shows of each: which it
//! takes as ended, which as running still, and which it names.

use std::fs;
use std::path::Path;
use std::sync::PoisonError;

use pineapple::pause::{self, Runs};

use super::standing::{tended, whys};
use super::{FORKS, FROZEN, Machine, asked_with, json, machine, plan, resumed, running, scratch};

/// What systemctl says of a unit it couldn't freeze, where it is the
/// only one.
fn busy(verb: &str, unit: &str) -> String {
    format!("Failed to {verb} unit {unit}: Device or resource busy (exit status: 1)")
}

#[test]
fn work_systemd_wont_freeze_has_ended_only_where_it_shows_it_inactive_or_failed() {
    for (shown, runs) in [
        ("deactivating", true),
        ("reloading", true),
        ("failed", false),
        ("inactive", false),
    ] {
        let state = scratch(&format!("freeze-shown-{shown}"));
        let mut here = machine();
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        here.units.push(running("work-9-9.scope", "jobs.slice"));
        here.stuck.push("work-9-9.scope");
        here.shown_as.push(("work-9-9.scope", shown));
        let look = tended(&plan(), &state, 2, &mut here);
        let told = format!(
            "couldn't freeze work-9-9.scope: {}; it is frozen again at each look",
            busy("freeze", "work-9-9.scope")
        );
        let (paused, why) = if runs {
            (Vec::new(), vec![told.as_str()])
        } else {
            (vec!["work-9-9.scope".to_owned()], Vec::new())
        };
        assert_eq!(
            (&look.froze, whys(&look)),
            (&paused, why),
            "work systemd refused to freeze and shows as {shown} is told as running on, \
             and not said paused, unless that is how it shows work that ended, which is \
             as good as frozen"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn work_whose_name_ends_that_of_work_that_wont_freeze_is_said_paused() {
    let state = scratch("freeze-name-ends");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.units.push(running("x-work-9-9.scope", "jobs.slice"));
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    here.stuck.push("x-work-9-9.scope");
    let look = tended(&plan(), &state, 2, &mut here);
    let told = format!(
        "couldn't freeze x-work-9-9.scope: {}; it is frozen again at each look",
        busy("freeze", "x-work-9-9.scope")
    );
    assert_eq!(
        (&look.froze, whys(&look)),
        (&vec!["work-9-9.scope".to_owned()], vec![told.as_str()]),
        "what systemctl said names the one that wouldn't freeze, whose name ends in the \
         other's, and the other froze: only a unit named whole is taken as named"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_systemd_wont_thaw_and_says_nothing_of_is_told_as_frozen_still() {
    let state = scratch("thaw-unshown");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.stuck.push("work-1-2.scope");
    here.unshown.push("work-1-2.scope");
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    assert_eq!(
        pause::said("resuming", &took, None),
        format!(
            "resuming every session on here and mac; here couldn't thaw work-1-2.scope: {}, \
             tried again each minute",
            busy("thaw", "work-1-2.scope")
        ),
        "a unit systemd refused to thaw and then shows nothing of isn't known to have \
         ended, so it is told and tried again"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_timer_systemd_wont_stop_and_says_nothing_of_is_told_as_running_still() {
    let state = scratch("stop-unshown");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // A switch starts a timer the stop stopped.
    here.timers.push("cadence.timer".to_owned());
    here.refusing = Some("--user stop");
    here.unshown.push("cadence.timer");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (whys(&look), &look.found_running),
        (
            vec![
                "couldn't stop agents' timers cadence.timer: refused here; they are stopped \
                 again at each look"
            ],
            &Vec::new()
        ),
        "a timer systemd refused to stop and then shows nothing of isn't known to have \
         stopped, so it is told, and not said found running and stopped"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_systemd_wont_freeze_at_the_stop_is_told_with_why_and_frozen_again_at_a_look() {
    let state = scratch("freeze-at-stop");
    let mut here = machine();
    here.stuck.push("work-1-2.scope");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        pause::said("stopping", &took, None),
        format!(
            "stopping every session on here and mac; here couldn't freeze work-1-2.scope: {}",
            busy("freeze", "work-1-2.scope")
        ),
        "the stop's own line names the work systemd wouldn't freeze, and not what froze \
         beside it, with what systemctl said of it"
    );
    assert_eq!(
        json(&state.join("paused/stop-all-1.json"))["froze"],
        serde_json::json!(FROZEN.split(' ').collect::<Vec<_>>()),
        "and the record names it with the rest"
    );
    here.stuck.clear();
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (
            whys(&look),
            here.unit("work-1-2.scope").map(|unit| unit.frozen)
        ),
        (Vec::new(), Some(true)),
        "so the next look freezes it, once systemd will"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_look_after_a_stop_that_listed_nothing_says_nothing_of_theirs_is_held() {
    let state = scratch("unlisted-at-stop");
    let mut here = machine();
    // Under a load that has a show of every running unit run out.
    here.refusal = Some("no answer in 6 s");
    here.refusing = Some("--user show");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        took[0].failed,
        [
            "couldn't list agents' work: systemd named the running units, and showing them \
          all got no answer in 6 s, so none is frozen until a look lists it"
        ],
        "the stop says it couldn't list agents' work, in words that count no units, and \
         that it froze none"
    );
    here.units.push(running("work-9-9.scope", "jobs.slice"));
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        (
            whys(&look),
            asked_with(&here, "systemctl --user freeze").len()
        ),
        (
            vec![
                "couldn't list agents' work: systemd named the running units, and showing \
                 them all got no answer in 6 s, so agents' work, if any, runs on, the \
                 stop's record naming none to freeze again; it is listed again at each look"
            ],
            0
        ),
        "a look under the same load has no work of the record's to freeze again, and \
         says that all of it runs on, not only what started since, in the same words \
         however many units run"
    );
    let _ = fs::remove_dir_all(&state);
    // A systemd that lists neither work nor timers, at the stop and after.
    let state = scratch("unlisted-both-at-stop");
    let mut here = machine();
    here.refusing = Some("list-units");
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look),
        [
            "couldn't list agents' work: refused here, so agents' work, if any, runs on, \
             the stop's record naming none to freeze again; it is listed again at each look",
            "couldn't list agents' timers: refused here, so agents' timers, if any, run \
             on, the stop's record naming none to stop again; they are listed again at \
             each look"
        ],
        "and so it is told of timers, where the record names none of those either"
    );
    let _ = fs::remove_dir_all(&state);
    // A systemd that gives neither list an answer, at the stop and after.
    let state = scratch("unanswered-both-at-stop");
    let mut here = machine();
    here.refusal = Some("no answer in 6 s");
    here.refusing = Some("list-units");
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look),
        [
            "couldn't list agents' work: no answer in 6 s, so agents' work, if any, runs \
             on, the stop's record naming none to freeze again; it is listed again at each \
             look",
            "couldn't list agents' timers: no answer in 6 s, so agents' timers, if any, \
             run on, the stop's record naming none to stop again; they are listed again at \
             each look"
        ],
        "and so it is where systemd gave the lists no answer: nothing is told as what \
         the stop froze or stopped and isn't held again, since it held nothing"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_freeze_refused_whose_show_fails_is_told_with_what_each_said() {
    let state = scratch("freeze-unshown");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.stuck.push("work-1-2.scope");
    here.refusal = Some("no answer in 6 s");
    here.refusing = Some("--user show");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look)[1..],
        [format!(
            "couldn't freeze {}: {}, and systemd wouldn't show which are left: no answer \
             in 6 s; it is frozen again at each look",
            FROZEN.replace(' ', ", "),
            busy("freeze", "work-1-2.scope")
        )],
        "what the freeze said comes first and what the show said after, each its own, \
         and every unit asked is told, since none is known to have frozen"
    );
    let _ = fs::remove_dir_all(&state);
}

/// The fake machine `inner`, whose every freeze is done and then
/// answered as refused with `said`.
struct Saying<Inner: Runs> {
    inner: Inner,
    said: String,
}

impl<Inner: Runs> Runs for Saying<Inner> {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let answer = self.inner.run(program, args);
        if args.iter().any(|arg| arg == "freeze") {
            return Err(self.said.clone());
        }
        answer
    }
}

#[test]
fn work_named_by_a_line_that_says_nothing_isnt_told_with_what_was_said_of_other_work() {
    let state = scratch("left-untold");
    let mut here = Saying {
        inner: machine(),
        said: format!(
            "\u{1b}]0;freeze work-1-2.scope\u{7}\n{} (exit status: 1)",
            "Failed to freeze unit timed.service: Device or resource busy"
        ),
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here.inner).expect("stops");
    // Systemd shows the one whose cause is said as ended, so it isn't
    // left, and the other as frozen, though a title names it.
    here.inner.shown_as.push(("timed.service", "inactive"));
    let look = {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        pause::tend(&plan(), &state, "here", 2, &mut here).expect("tends")
    };
    assert_eq!(
        whys(&look),
        ["couldn't freeze work-1-2.scope: it failed; it is frozen again at each look"],
        "work a title alone names is left, though systemd shows it frozen, and where no \
         line that says something names none of the work asked it is told as failed \
         with no cause, never with the cause of other work that ended"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn what_a_refused_freezes_lines_name_says_which_work_is_left_and_which_line_is_told() {
    let cause = "Failed to freeze: Connection timed out (exit status: 1)";
    let ended = "Failed to freeze unit timed.service: Device or resource busy";
    let own = "Failed to freeze unit work-1-2.scope: Device or resource busy (exit status: 1)";
    let running = FROZEN.replace("timed.service ", "").replace(' ', ", ");
    let rows = [
        (
            "left-of-none",
            format!("\u{1b}]0;freeze timed.service\u{7}\n{cause}"),
            running.as_str(),
            cause,
            "a title naming other work gives no why of it, so no work is named: each \
             still running is told, with the cause that names none",
        ),
        (
            "left-beside",
            format!("{ended}\n{cause}"),
            running.as_str(),
            cause,
            "a cause that names no work may be of any, so beside a line saying why of \
             other work none shown frozen is passed over: each still running is told, \
             with the cause that names none",
        ),
        (
            "left-named-past-none",
            format!("Warning: the bus is slow\n{own}"),
            running.as_str(),
            own,
            "a line naming none has each still running told, and the line told is the \
             one that names work left and says why, though the other comes first",
        ),
        (
            "left-of-a-title",
            "\u{1b}]0;freeze timed.service\u{7}".to_owned(),
            running.as_str(),
            "it failed",
            "a title alone names no other work, so nothing says which froze: each still \
             running is told, as failed with no cause and not as said of other work",
        ),
        (
            "left-of-nothing",
            "\u{1b}[0m".to_owned(),
            running.as_str(),
            "it failed",
            "a refusal that says nothing names no work, so each still running is told, \
             as failed with no cause and not as said of other work",
        ),
        (
            "left-of-a-status",
            format!("{ended}\n\u{1b}[0m (exit status: 1)"),
            running.as_str(),
            "(exit status: 1)",
            "the runner sets how systemctl ended after its last line, so one that only \
             ends a colour there becomes a line that names no work: each still running \
             is told, with the status alone",
        ),
        (
            "left-of-others",
            ended.replace("timed.service", "\u{1b}[1mtimed.service\u{1b}[0m"),
            "work-1-2.scope",
            "systemd said why of other work only, and doesn't show this frozen",
            "where each line that says something names other work, set in colour too, \
             that is what is told, and not that work's cause",
        ),
    ];
    for (name, said, units, why, holds) in rows {
        let state = scratch(name);
        let mut here = Saying {
            inner: Unmoved {
                machine: machine(),
                unit: "work-1-2.scope",
            },
            said,
        };
        let own = &mut here.inner.machine;
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, own).expect("stops");
        // The other work named has ended, and systemd doesn't show one
        // frozen of which systemctl named nothing.
        own.shown_as.push(("timed.service", "inactive"));
        let look = {
            let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
            pause::tend(&plan(), &state, "here", 2, &mut here).expect("tends")
        };
        assert_eq!(
            whys(&look),
            [format!(
                "couldn't freeze {units}: {why}; it is frozen again at each look"
            )],
            "{name}: {holds}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

/// The fake machine, with `unit` shown after each freeze or thaw as
/// what wasn't asked of it, though systemctl said nothing of it: work
/// systemd doesn't show as asked and gave no word of.
struct Unmoved {
    machine: Machine,
    unit: &'static str,
}

impl Runs for Unmoved {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        let answer = self.machine.run(program, args);
        let asked = |verb: &str| args.iter().any(|arg| arg == verb);
        if let Some(unit) = self.machine.unit(self.unit) {
            if asked("freeze") {
                unit.says_frozen = false;
            } else if asked("thaw") {
                unit.says_frozen = true;
            }
        }
        answer
    }
}

#[test]
fn work_left_that_systemctl_said_nothing_of_isnt_told_with_what_it_said_of_other_work() {
    let state = scratch("left-unnamed");
    let mut here = Unmoved {
        machine: machine(),
        unit: "work-1-2.scope",
    };
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here.machine).expect("stops");
    // One the stop froze ends, so each ask names it and no other, and
    // systemd won't list agents' work, so the record's is frozen again.
    here.machine.units.retain(|unit| unit.id != "timed.service");
    here.machine.refusing = Some("list-units --type=service");
    let look = {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        pause::tend(&plan(), &state, "here", 2, &mut here).expect("tends")
    };
    assert_eq!(
        whys(&look)[1..],
        [
            "couldn't freeze work-1-2.scope: systemd said why of other work only, and doesn't \
          show this frozen; it is frozen again at each look"
        ],
        "work systemd doesn't show frozen, where systemctl named only work that ended, \
         isn't told with what was said of that"
    );
    here.machine.refusing = None;
    resumed(&state, 3);
    let took = pause::settle(&plan(), &state, "here", 3, &mut here).expect("settles");
    assert_eq!(
        took[0].failed,
        [
            "couldn't thaw work-1-2.scope: systemd said why of other work only, and doesn't \
          show this thawed"
        ],
        "and so it is at a thaw, of work it still shows frozen"
    );
    let _ = fs::remove_dir_all(&state);
}
