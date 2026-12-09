//! What a resume does with each machine as its stop kept it: one that
//! took the stop, one kept before stops said whom they had asked, and
//! one an older stop kept twice.

use std::fs;
use std::path::PathBuf;

use pineapple::pause;
use serde_json::Value;

use super::super::{Machine, NEVER_RAN, asked_with, json, machine, plan, resumed, scratch, tend};

/// Stops `stop-all-1` with the Mac taking it, resumes it, and answers the
/// Mac's resume as `answer` sets the Mac up to, with what the stop kept
/// of the Mac as `kept` says.
fn resumed_answering(
    name: &str,
    kept: impl Fn(&mut Value),
    answer: impl Fn(&mut Machine),
) -> (PathBuf, Machine, String) {
    let state = scratch(name);
    let mut here = machine();
    pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
    let path = state.join("paused/stop-all-1.json");
    let mut paused = json(&path);
    kept(&mut paused["machines"][0]);
    fs::write(&path, paused.to_string()).expect("rewritten");
    resumed(&state, 2);
    answer(&mut here);
    let took = pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
    let said = pause::said("resuming", &took, None);
    (state, here, said)
}

/// Clears what a stop kept saying it asked the machine, as stops before
/// it was kept did.
fn kept_before(mac: &mut Value) {
    mac.as_object_mut().expect("a machine kept").remove("asked");
}

#[test]
fn a_machine_that_took_the_stop_is_resumed_until_it_can_be() {
    let (state, mut here, said) =
        resumed_answering("took-it", |_| {}, |mac| mac.unreached = Some("machine=mac"));
    assert_eq!(
        said,
        format!(
            "resuming every session on here; mac couldn't resume there: {NEVER_RAN}, \
             tried again each minute"
        ),
        "a machine whose agents the stop holds is never given up on"
    );
    here.asked.clear();
    here.unreached = None;
    tend(&state, 2 + 60_000, &mut here);
    assert_eq!(
        asked_with(&here, "machine=mac").len(),
        1,
        "its resume is asked again after a minute: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_kept_before_stops_said_they_asked_is_let_go_once_it_never_ran() {
    let (state, mut here, said) = resumed_answering("kept-before", kept_before, |mac| {
        mac.unreached = Some("machine=mac");
    });
    assert_eq!(
        said, "resuming every session on here",
        "a machine kept by an older stop, whose resume mycelium never ran, isn't named"
    );
    here.asked.clear();
    tend(&state, 2 + 60_000, &mut here);
    assert!(
        asked_with(&here, "machine=mac").is_empty() && pause::left(&state).is_empty(),
        "nor tried again each minute: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_machine_a_stop_kept_twice_is_one_machine_asked_where_either_naming_was() {
    let mac = |asked: bool| serde_json::json!({"machine": "mac", "realm": null, "asked": asked});
    for (name, asked, held) in [
        ("twice-first", [true, false], true),
        ("twice-last", [false, true], true),
        ("twice-both", [true, true], true),
        ("twice-neither", [false, false], false),
    ] {
        let state = scratch(name);
        let mut here = machine();
        pause::stop(&plan(), &state, "stop-all-1", "here", 1, &mut here).expect("stops");
        // As a pineapple that told no two namings apart kept it.
        let path = state.join("paused/stop-all-1.json");
        let mut paused = json(&path);
        paused["machines"] = asked.iter().map(|asked| mac(*asked)).collect();
        fs::write(&path, paused.to_string()).expect("rewritten");
        resumed(&state, 2);
        let mut before = pause::left(&state);
        before.retain(|one| one.contains("mac"));
        here.asked.clear();
        here.unreached = Some("machine=mac");
        pause::settle(&plan(), &state, "here", 2, &mut here).expect("settles");
        let after = json(&path);
        let kept = held.then(|| after["machines"].clone());
        assert_eq!(
            (
                before,
                asked_with(&here, "machine=mac").len(),
                kept,
                after["undone"].is_null()
            ),
            (
                vec!["mac not yet resumed".to_owned()],
                1,
                held.then(|| serde_json::json!([mac(true)])),
                held
            ),
            "a machine a stop kept twice is said once as not yet resumed and its \
             resume asked once; where mycelium never ran it there, it is kept, once and \
             as asked, if either naming says the stop asked it, whichever came first, \
             and let go with the pause undone if neither does: {name} {after}"
        );
        let _ = fs::remove_dir_all(&state);
    }
}

#[test]
fn a_machine_kept_before_stops_said_they_asked_is_kept_while_its_resume_may_have_run() {
    let (state, mut here, said) = resumed_answering("kept-before-refused", kept_before, |mac| {
        mac.refusing = Some("machine=mac");
    });
    assert_eq!(
        said,
        "resuming every session on here; mac couldn't resume there: refused here, \
         tried again each minute",
        "a resume that ran and failed there leaves the Mac to try again"
    );
    here.asked.clear();
    here.refusing = None;
    tend(&state, 2 + 60_000, &mut here);
    assert_eq!(
        asked_with(&here, "machine=mac").len(),
        1,
        "and it is tried after a minute: {:?}",
        here.asked
    );
    let _ = fs::remove_dir_all(&state);
}
