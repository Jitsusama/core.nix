//! A stop the script runs twice on one machine, as one whose plan named
//! the machine twice was: the starts its second run finds refused are
//! the ones its first refused, so nothing is kept as refused before it
//! and its resume lets them go, as it does where a stop before this
//! kept them so.

use std::fs;

use pineapple::pause;

use super::super::scratch;
use super::super::shell::{script_in, script_run};

#[test]
fn a_stop_run_twice_there_keeps_no_start_as_refused_before_it_and_is_let_go() {
    let home = scratch("script-twice");
    let said = pause::record("stop-all-1", "here", 1);
    let stops = home.join(".local/state/pineapple/stops");
    let first = script_run(&home, &said, "stop", false);
    let again = script_run(&home, &said, "stop", true);
    let kept = stops.join("stop-all-1.starts-kept").exists();
    let resume = script_run(&home, &said, "resume", true);
    let after = script_run(&home, &said, "resume", true);
    assert!(
        first == "starts list\nstarts stop\n"
            && again == "starts list\n"
            && !kept
            && resume == "starts resume\n"
            && after.is_empty(),
        "a stop that finds refused the starts its own earlier run refused asks \
         nothing more and keeps none of them as refused before it, so its resume \
         lets them go, once: {first:?} {again:?} {kept} {resume:?} {after:?}"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn starts_a_stop_refused_are_let_go_though_an_older_run_kept_them_as_refused_before() {
    let home = scratch("script-twice-older");
    let said = pause::record("stop-all-1", "here", 1);
    let stops = home.join(".local/state/pineapple/stops");
    let stop = script_in(&home, &said, "stop", Some("work"), false, 0);
    // As a stop before this one left it, run a second time: the starts
    // its first run refused, kept as refused before the stop.
    fs::write(stops.join("stop-all-1.starts-kept-work"), "").expect("the older run's mark");
    let resume = script_in(&home, &said, "resume", Some("work"), true, 0);
    let after = script_in(&home, &said, "resume", Some("work"), true, 0);
    assert!(
        stop.asked == "starts list --realm work\nstarts stop --realm work\n"
            && resume.asked == "starts resume --realm work\n"
            && after.asked.is_empty()
            && (stop.ended, resume.ended, after.ended) == (Some(0), Some(0), Some(0)),
        "where a stop's own mark says it refused a realm's starts, its resume lets \
         them go whatever says they were refused before it, and once: {:?} {:?} {:?}",
        (&stop.asked, stop.ended),
        (&resume.asked, resume.ended, resume.told()),
        (&after.asked, after.ended)
    );
    let _ = fs::remove_dir_all(&home);
}
