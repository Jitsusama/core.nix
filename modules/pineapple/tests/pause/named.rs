//! How the units and timers a line names are told: each made plain, so
//! a name can't write a journal line of its own, and past the most a
//! line tells the rest only counted.

use std::fs;

use pineapple::pause;

use super::standing::{tended, whys};
use super::{machine, plan, resumed, running, scratch};

/// A unit's name holding an escape, which a terminal would act on, as
/// something standing in for systemd could say it.
const ODD: &str = "odd\u{1b}-9.scope";

/// What systemctl says of [`ODD`] where it can't `verb` it, made plain.
fn busy(verb: &str) -> String {
    format!("Failed to {verb} unit odd -9.scope: Device or resource busy (exit status: 1)")
}

#[test]
fn work_that_wont_freeze_or_thaw_is_named_plainly_at_a_stop_a_look_and_a_resume() {
    let state = scratch("named-plainly");
    let mut here = machine();
    here.units.push(running(ODD, "jobs.slice"));
    here.stuck.push(ODD);
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        took[0].failed,
        vec![format!("couldn't freeze odd -9.scope: {}", busy("freeze"))],
        "the stop names work it couldn't freeze with its escape made a blank"
    );
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look),
        vec![format!(
            "couldn't freeze odd -9.scope: {}; it is frozen again at each look",
            busy("freeze")
        )],
        "a look names it so too"
    );
    let _ = fs::remove_dir_all(&state);
    // Work the stop froze, which systemd then won't thaw.
    let state = scratch("named-plainly-thaw");
    let mut here = machine();
    here.units.push(running(ODD, "jobs.slice"));
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.stuck.push(ODD);
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    assert_eq!(
        took[0].failed,
        vec![format!("couldn't thaw odd -9.scope: {}", busy("thaw"))],
        "and so does a resume that can't thaw what the stop froze"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_freeze_refused_past_a_line_of_nothing_drawn_is_told_with_the_line_that_says_why() {
    let state = scratch("named-cause");
    let mut here = machine();
    here.units = vec![running("work-7-7.scope", "jobs.slice")];
    here.refusing = Some("freeze --");
    here.refusal = Some("\u{200b} \u{200b}\nno cgroup to freeze in\nlater");
    let took = pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    assert_eq!(
        took[0].failed,
        vec!["couldn't freeze work-7-7.scope: no cgroup to freeze in"],
        "what systemd said names none of the work, so its first line that says \
         something is why, not the line of nothing drawn ahead of it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_started_while_two_stops_stand_is_named_once_by_a_look() {
    let state = scratch("named-once");
    let mut here = machine();
    for (id, at) in [("stop-all-1", 1), ("stop-all-2", 2)] {
        pause::stop(&plan(), &state, id, "here", at, &mut here).expect("stops");
    }
    here.units.push(running("work-7-7.scope", "jobs.slice"));
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        look.froze,
        ["work-7-7.scope"],
        "each stop's record takes the work as started since its own, and the look \
         names it once, so what a line counts past the most it names is never work \
         it has named"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn timers_a_resume_cant_start_past_the_most_a_line_names_are_counted() {
    let state = scratch("named-started");
    let mut here = machine();
    here.timers = (10..52).map(|n| format!("cadence-{n}.timer")).collect();
    let stopped = here.timers.clone();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.refusing = Some("--user start");
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    assert_eq!(
        took[0].failed,
        vec![format!(
            "couldn't start agents' timers {} and 2 more: refused here",
            stopped[..40].join(", ")
        )],
        "a resume names forty of the timers it left and counts the two past them, as \
         a look does those it can't stop"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn timers_a_look_cant_stop_past_the_most_a_line_names_are_counted() {
    let state = scratch("named-counted");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    // A switch starts more timers than a line names.
    let started: Vec<String> = (10..52).map(|n| format!("cadence-{n}.timer")).collect();
    here.timers.extend(started.iter().cloned());
    here.refusing = Some("--user stop");
    let look = tended(&plan(), &state, 2, &mut here);
    assert_eq!(
        whys(&look),
        vec![format!(
            "couldn't stop agents' timers {} and 2 more: refused here; they are stopped \
             again at each look",
            started[..40].join(", ")
        )],
        "forty are named and the two past them counted, so the line stays one the \
         journal keeps whole however many run"
    );
    let _ = fs::remove_dir_all(&state);
}
