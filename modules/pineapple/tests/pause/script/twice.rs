//! A stop the script runs twice on one machine, as one whose plan named
//! the machine twice was: it leaves one mark or the other, its own or
//! the one that keeps starts as refused before it, and its resume lets
//! go what the stop asked refused and leaves what it found so, as it
//! lets go where a script before this one left both.

use std::fs;
use std::path::Path;

use pineapple::pause;

use super::super::scratch;
use super::super::shell::{listing, script_against, script_ends, script_in, script_run};
use super::{HELD, REFUSAL};

/// Whether the stop `stop-all-1` left its own mark in the stops of
/// `home`, and whether it left the one that keeps starts as refused
/// before it.
fn marks(home: &Path) -> (bool, bool) {
    let stops = home.join(".local/state/pineapple/stops");
    (
        stops.join("stop-all-1.stopped").exists(),
        stops.join("stop-all-1.starts-kept").exists(),
    )
}

#[test]
fn a_stop_run_twice_there_keeps_no_start_as_refused_before_it_and_is_let_go() {
    let home = scratch("script-twice");
    let said = pause::record("stop-all-1", "here", 1);
    let first = script_run(&home, &said, "stop", false);
    let again = script_run(&home, &said, "stop", true);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    let after = script_run(&home, &said, "resume", false);
    assert!(
        first == "starts list\nstarts stop\n"
            && again == "starts list\n"
            && left == (true, false)
            && resume == "starts resume\n"
            && after.is_empty(),
        "a stop that finds refused the starts its own earlier run refused asks \
         nothing more and keeps none of them as refused before it, so its resume \
         lets them go, once: {first:?} {again:?} {left:?} {resume:?} {after:?}"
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
    let resume = script_in(&home, &said, "resume", Some("work"), false, 0);
    let after = script_in(&home, &said, "resume", Some("work"), false, 0);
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

#[test]
fn starts_kept_as_refused_before_a_stop_stay_kept_where_its_second_run_cant_list_them() {
    let home = scratch("script-twice-unlisted");
    let said = pause::record("stop-all-1", "here", 1);
    let first = script_run(&home, &said, "stop", true);
    let kept = marks(&home);
    // The second run's list fails, and its hold is answered as held.
    let unlisted = listing(&[(HELD, 1)], HELD, 0);
    let again = script_against(&home, &said, "stop", None, &unlisted);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    assert!(
        first == "starts list\n"
            && kept == (false, true)
            && (again.asked.as_str(), again.ended) == ("starts list\nstarts stop\n", Some(0))
            && left == (false, true)
            && resume.is_empty(),
        "a stop that kept starts as refused before it, run again where their list \
         doesn't say, asks its hold and leaves no mark of its own, so its resume \
         leaves them as the stop found them: {first:?} {kept:?} {:?} {left:?} {resume:?}",
        (&again.asked, again.ended, again.told())
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn starts_let_go_since_a_stop_kept_them_are_its_own_once_its_second_run_refuses_them() {
    let home = scratch("script-twice-let-go");
    let said = pause::record("stop-all-1", "here", 1);
    let first = script_run(&home, &said, "stop", true);
    let again = script_run(&home, &said, "stop", false);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    assert!(
        first == "starts list\n"
            && again == "starts list\nstarts stop\n"
            && left == (true, false)
            && resume == "starts resume\n",
        "starts a stop kept as refused before it, whose list says they stand open \
         when it runs again, were let go since: it refuses them as its own, keeps \
         them no longer, and its resume lets them go: {first:?} {again:?} {left:?} \
         {resume:?}"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_refused_on_its_second_run_with_no_list_leaves_its_first_runs_mark_to_its_resume() {
    let home = scratch("script-twice-refused");
    let said = pause::record("stop-all-1", "here", 1);
    let first = script_run(&home, &said, "stop", false);
    // The second run's list fails, and the node refuses its hold.
    let refusing = listing(&[(HELD, 1)], REFUSAL, 0);
    let again = script_against(&home, &said, "stop", None, &refusing);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    let told = format!(
        "agents' starts weren't refused again, nor listed, so a resume asks: mycelium \
         answered {REFUSAL}"
    );
    assert!(
        first == "starts list\nstarts stop\n"
            && (again.asked.as_str(), again.ended) == ("starts list\nstarts stop\n", Some(70))
            && again.told() == Some(told.as_str())
            && left == (true, false)
            && resume == "starts resume\n",
        "a second run the node refuses, whose list never said, is told failed and \
         leaves the mark its first run left, whose hold may stand, so its resume lets \
         that go: {first:?} {:?} {left:?} {resume:?}",
        (&again.asked, again.ended, again.told())
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_whose_first_ask_failed_takes_starts_it_then_finds_refused_as_its_own() {
    let home = scratch("script-twice-failed");
    let said = pause::record("stop-all-1", "here", 1);
    let first = script_ends(&home, &said, "stop", false, 1);
    let again = script_run(&home, &said, "stop", true);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    assert!(
        first == ("starts list\nstarts stop\n".to_owned(), Some(70))
            && again == "starts list\n"
            && left == (true, false)
            && resume == "starts resume\n",
        "a stop whose ask failed leaves its mark, as its hold may have landed, so \
         starts its second run finds refused are taken as the ones it asked \
         refused, as a single run's are, and its resume lets them go: {first:?} \
         {again:?} {left:?} {resume:?}"
    );
    let _ = fs::remove_dir_all(&home);
}
