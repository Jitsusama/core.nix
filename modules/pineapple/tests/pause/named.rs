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
