//! What is told of agents' work systemd wouldn't freeze or thaw, and of
//! a timer it wouldn't stop, by what it then shows of each: which it
//! takes as ended, which as running still, and which it names.

use std::fs;

use pineapple::pause;

use super::standing::{tended, whys};
use super::{machine, plan, resumed, running, scratch};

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
