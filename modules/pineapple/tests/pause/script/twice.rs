//! A stop the script runs twice on one machine, one run after the other,
//! as one whose plan named the machine twice was: it writes neither
//! mark beside the other, its own or the one that keeps starts as
//! refused before it, and its resume lets go what the stop asked
//! refused and leaves what it found so, as it lets go where a script
//! before this one left both.

use std::fs;
use std::path::Path;

use pineapple::pause;

use super::super::scratch;
use super::super::shell::{listing, script_against, script_bare_with, script_in, script_run};
use super::{HELD, OPEN, REFUSAL};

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
    // The mark is planted under the name the script keeps by, as a stop
    // elsewhere that finds that realm's starts refused shows.
    let probe = scratch("script-twice-older-named");
    script_in(&probe, &said, "stop", Some("work"), true, 0);
    let named = probe
        .join(".local/state/pineapple/stops/stop-all-1.starts-kept-work")
        .exists();
    // This script's stop, run there again where the list doesn't say,
    // asks its hold and leaves the two as they are.
    let unlisted = listing(&[(HELD, 1)], HELD, 0);
    let again = script_against(&home, &said, "stop", Some("work"), &unlisted);
    let both = stops.join("stop-all-1.stopped-work").exists()
        && stops.join("stop-all-1.starts-kept-work").exists();
    let resume = script_in(&home, &said, "resume", Some("work"), false, 0);
    let after = script_in(&home, &said, "resume", Some("work"), false, 0);
    assert!(
        stop.asked == "starts list --realm work\nstarts stop --realm work\n"
            && again.asked == stop.asked
            && named
            && both
            && resume.asked == "starts resume --realm work\n"
            && after.asked.is_empty()
            && (stop.ended, again.ended, resume.ended, after.ended)
                == (Some(0), Some(0), Some(0), Some(0)),
        "where a stop's own mark says it asked a realm's starts refused, its resume \
         lets them go whatever says they were refused before it, and once, a run of \
         the stop since leaving both marks as an older one left them: {:?} {:?} \
         {named} {both} {:?} {:?}",
        (&stop.asked, stop.ended),
        (&again.asked, again.ended, again.told()),
        (&resume.asked, resume.ended, resume.told()),
        (&after.asked, after.ended)
    );
    let _ = fs::remove_dir_all(&home);
    let _ = fs::remove_dir_all(&probe);
}

#[test]
fn a_stop_whose_list_shows_a_hold_marked_as_it_was_asked_keeps_none_of_it_as_refused_before() {
    let home = scratch("script-twice-meanwhile");
    let said = pause::record("stop-all-1", "here", 1);
    // A mycelium whose list answers with the hold of another run of the
    // stop, which marked it while the list was asked.
    let marking = format!(
        "#!/bin/sh\necho \"$@\" >>\"$HOME/asked\"\ncase $2 in\nlist)\n\
         : >\"$HOME/.local/state/pineapple/stops/stop-all-1.stopped\"\n\
         echo '{HELD}'\n;;\n*) echo '{OPEN}' ;;\nesac\n"
    );
    let stop = script_bare_with(&home, &said, "stop", None, &[("mycelium", &marking)]);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    assert!(
        (stop.asked.as_str(), stop.ended) == ("starts list\n", Some(0))
            && left == (true, false)
            && resume == "starts resume\n",
        "a stop looks for its own mark once its list has answered, so a hold \
         marked by another run while it asked isn't kept as refused before the \
         stop, and its resume lets it go: {:?} {left:?} {resume:?}",
        (&stop.asked, stop.ended, stop.told())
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
fn starts_kept_as_refused_before_a_stop_stay_kept_where_its_second_run_is_refused_unlisted() {
    let home = scratch("script-twice-kept-refused");
    let said = pause::record("stop-all-1", "here", 1);
    let first = script_run(&home, &said, "stop", true);
    // The second run's list fails, and the node refuses its hold.
    let refusing = listing(&[(HELD, 1)], REFUSAL, 0);
    let again = script_against(&home, &said, "stop", None, &refusing);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    let told = format!(
        "agents' starts weren't refused, nor listed before, so a resume leaves them: \
         mycelium answered {REFUSAL}"
    );
    assert!(
        first == "starts list\n"
            && (again.asked.as_str(), again.ended) == ("starts list\nstarts stop\n", Some(70))
            && again.told() == Some(told.as_str())
            && left == (false, true)
            && resume.is_empty(),
        "a second run the node refuses, whose list never said, of a stop that kept \
         starts as refused before it and asked nothing, is told as a first run is: \
         the mark it kept stays and its resume leaves them: {first:?} {:?} {left:?} \
         {resume:?}",
        (&again.asked, again.ended, again.told())
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_second_run_refused_where_its_lists_say_starts_stand_open_takes_the_first_runs_mark() {
    let home = scratch("script-twice-open");
    let said = pause::record("stop-all-1", "here", 1);
    let first = script_run(&home, &said, "stop", false);
    // The second run's list says the starts stand open, let go since;
    // the node refuses its hold, and the list says so again.
    let open = listing(&[(OPEN, 0), (OPEN, 0)], REFUSAL, 0);
    let again = script_against(&home, &said, "stop", None, &open);
    let left = marks(&home);
    let resume = script_run(&home, &said, "resume", false);
    let told = format!("agents' starts weren't refused: mycelium answered {REFUSAL}");
    assert!(
        first == "starts list\nstarts stop\n"
            && (again.asked.as_str(), again.ended)
                == ("starts list\nstarts stop\nstarts list\n", Some(70))
            && again.told() == Some(told.as_str())
            && left == (false, false)
            && resume.is_empty(),
        "two lists that say the starts stand open show the first run's hold stands no \
         longer, so a second run the node refuses takes that run's mark away, and its \
         resume asks nothing of a node that would go on refusing: {first:?} {:?} \
         {left:?} {resume:?}",
        (&again.asked, again.ended, again.told())
    );
    let _ = fs::remove_dir_all(&home);
}
