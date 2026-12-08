//! What a look tells where more than one stop stands. Each stop's look
//! holds what its own record names, so what a look that can't list
//! agents' work or timers says runs on is what no standing stop's
//! record names, and not all that its own doesn't.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use pineapple::pause::{self, Runs, Tending};

use super::standing::{tended, whys};
use super::{FORKS, Machine, asked_with, json, machine, plan, resumed, scratch};

/// Two stops standing on `here`: the first having listed agents' work
/// and timers, the second said while the machine refuses `refusing`.
fn two_stops(name: &str, mut here: Machine, refusing: &'static str) -> (PathBuf, Machine) {
    let state = scratch(name);
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = Some(refusing);
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
    here.refusing = None;
    (state, here)
}

/// What a look tells of `things` it couldn't list, refused, where the
/// record of no stop standing names any.
fn none_named(things: &str) -> String {
    let (run, held, are) = if things == "work" {
        ("runs", "freeze", "it is")
    } else {
        ("run", "stop", "they are")
    };
    format!(
        "couldn't list agents' {things}: refused here, so agents' {things}, if any, {run} \
         on, the stop's record naming none to {held} again; {are} listed again at each look"
    )
}

#[test]
fn a_look_that_cant_list_work_says_only_what_no_standing_stop_names_runs_on() {
    let (state, mut here) = two_stops("beside-work-refused", machine(), "--user show");
    here.refusing = Some("--type=service,scope");
    let look = tended(&plan(), &state, 3, &mut here);
    let told = "couldn't list agents' work: refused here, so any that no standing stop's \
                record names runs on; it is listed again at each look";
    assert_eq!(
        (
            whys(&look),
            asked_with(&here, "systemctl --user freeze").len()
        ),
        (vec![told, told], 1),
        "the stop whose record names none says what the one that names some does, and \
         not that all of agents' work runs on, which the other's look froze again"
    );
    let lines = Tending::default().lines(&look, 3);
    assert!(
        lines.len() == 1 && lines[0].starts_with("<4>couldn't list agents' work: "),
        "so the journal is told one line of it, not two that differ: {lines:?}"
    );
    let _ = fs::remove_dir_all(&state);
    // The stop that names none is the older here, and read first.
    let state = scratch("beside-work-older");
    let mut here = machine();
    here.refusing = Some("--user show");
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    here.refusing = None;
    pause::stop(&plan(), &state, "stop-all-2", "here", 2, &mut here).expect("stops again");
    here.refusing = Some("--type=service,scope");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        whys(&look),
        [told, told],
        "a record that names none is weighed by one read after it that names some, as \
         by one read before it"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn only_a_stop_whose_record_names_work_says_it_isnt_frozen_again_unanswered() {
    let (state, mut here) = two_stops("beside-work-unanswered", machine(), "--user show");
    here.refusal = Some("no answer in 6 s");
    here.refusing = Some("--type=service,scope");
    let look = tended(&plan(), &state, 3, &mut here);
    let told = whys(&look);
    let so = ", so any that no standing stop's record names runs on";
    let unfrozen = format!(
        "{so}, and what the stop froze isn't frozen again while systemd doesn't answer; it \
         is listed again at each look"
    );
    assert!(
        told.len() == 2
            && told
                .iter()
                .all(|why| why.starts_with("couldn't list agents' work: "))
            && told[0].ends_with(&unfrozen)
            && told[1].ends_with(&format!("{so}; it is listed again at each look")),
        "the second stop froze nothing, and saying that what the stop froze isn't \
         frozen again would read as of the first's, which says so itself: {told:?}"
    );
    assert_eq!(
        asked_with(&here, "systemctl --user freeze").len(),
        0,
        "none of it is asked frozen again of a systemd that doesn't answer"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn where_no_standing_stop_names_any_a_look_says_all_of_it_runs_on() {
    let state = scratch("beside-none-named");
    let mut here = machine();
    here.refusing = Some("--user show");
    for (id, at) in [("stop-all-1", 1), ("stop-all-2", 2)] {
        pause::stop(&plan(), &state, id, "here", at, &mut here).expect("stops");
    }
    here.refusing = Some("--type=service,scope");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        whys(&look),
        [none_named("work"), none_named("work")],
        "two stops that listed no work hold none between them, and each says so"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn what_runs_on_is_weighed_by_the_other_stops_names_of_the_same_kind() {
    let (state, mut here) = two_stops("beside-timers", machine(), "--user show");
    here.refusing = Some("--type=timer");
    let look = tended(&plan(), &state, 3, &mut here);
    let timers = "couldn't list agents' timers: refused here, so any that no standing stop's \
                  record names runs on; they are listed again at each look";
    assert_eq!(
        whys(&look),
        [timers, timers],
        "the second stop found no timer running, the first having stopped them, and \
         doesn't say agents' timers run on beside the first, whose record names them"
    );
    let _ = fs::remove_dir_all(&state);
    // The first names work and no timers, so timers are held by neither.
    let mut idle = machine();
    idle.timers.clear();
    let (state, mut here) = two_stops("beside-no-timers", idle, "--user show");
    here.refusing = Some("--type=timer");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        whys(&look),
        [none_named("timers"), none_named("timers")],
        "work the first stop's record names holds no timer"
    );
    let _ = fs::remove_dir_all(&state);
    // And the first names timers and no work, so work is held by neither.
    let mut idle = machine();
    idle.units.clear();
    let (state, mut here) = two_stops("beside-no-work", idle, "--user show");
    here.refusing = Some("--type=service,scope");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        whys(&look),
        [none_named("work"), none_named("work")],
        "nor do timers the first stop's record names hold any work"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn work_a_stop_resumed_and_not_yet_undone_left_frozen_is_told_as_running_on() {
    let state = scratch("beside-resumed");
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    resumed(&state, 2);
    here.refusing = Some("--user show");
    pause::stop(&plan(), &state, "stop-all-2", "here", 3, &mut here).expect("stops again");
    here.refusing = Some("--type=service,scope");
    let look = tended(&plan(), &state, 4, &mut here);
    assert_eq!(
        (whys(&look), &look.stood),
        (
            vec![none_named("work").as_str()],
            &vec!["stop-all-2".to_owned()]
        ),
        "the resumed stop's undo waits while the newer one stands, so the work its \
         record names is still frozen; but no look freezes it again, so the one \
         standing, whose record names none, says more runs on than does, not less"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_marked_undone_holds_nothing_though_its_stop_still_stands() {
    let (state, mut here) = two_stops("beside-undone", machine(), "--user show");
    let path = state.join("paused/stop-all-1.json");
    let mut first = json(&path);
    first["undone"] = 2.into();
    fs::write(&path, first.to_string()).expect("writes the record");
    here.refusing = Some("--type=service,scope");
    let look = tended(&plan(), &state, 3, &mut here);
    assert_eq!(
        whys(&look),
        [none_named("work")],
        "a look holds nothing of a record marked undone, so the stop beside it says \
         all of agents' work runs on"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn one_stop_among_three_whose_record_names_some_is_enough() {
    let (state, mut here) = two_stops("beside-three", machine(), "--user show");
    here.refusing = Some("--user show");
    pause::stop(&plan(), &state, "stop-all-3", "here", 3, &mut here).expect("stops a third");
    here.refusing = Some("list-units");
    let look = tended(&plan(), &state, 4, &mut here);
    let told = whys(&look);
    let named = "refused here, so any that no standing stop's record names runs on; ";
    assert!(
        told.len() == 6 && told.iter().all(|why| why.contains(named)),
        "the first stop's record names work and timers, and the two after it none: \
         none of the three says all of either runs on, whichever is read last: {told:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

/// A machine that refuses the listing of the running units from the
/// `from`th time it is asked.
struct Flaky {
    machine: Machine,
    from: usize,
    asked: usize,
}

impl Runs for Flaky {
    fn run(&mut self, program: &Path, args: &[String]) -> Result<String, String> {
        if args.iter().any(|arg| arg == "--type=service,scope") {
            self.asked += 1;
            if self.asked >= self.from {
                return Err("refused here".to_owned());
            }
        }
        self.machine.run(program, args)
    }
}

#[test]
fn what_one_stops_look_notes_is_weighed_by_the_next_in_the_same_look() {
    let state = scratch("beside-same-look");
    let mut here = machine();
    here.refusing = Some("--user show");
    for (id, at) in [("stop-all-1", 1), ("stop-all-2", 2)] {
        pause::stop(&plan(), &state, id, "here", at, &mut here).expect("stops");
    }
    here.refusing = None;
    let mut here = Flaky {
        machine: here,
        from: 2,
        asked: 0,
    };
    let look = {
        let _held = FORKS.lock().unwrap_or_else(PoisonError::into_inner);
        pause::tend(&plan(), &state, "here", 3, &mut here).expect("tends")
    };
    assert_eq!(
        (look.missed.len(), whys(&look)),
        (
            5,
            vec![
                "couldn't list agents' work: refused here, so any that no standing stop's \
                 record names runs on; it is listed again at each look"
            ]
        ),
        "the first stop's look lists and freezes the work neither stop could, and the \
         second's, which can't list it, doesn't say that all of it runs on"
    );
    let _ = fs::remove_dir_all(&state);
}
