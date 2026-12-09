//! A stop's script that begins on a machine after its resume ran there:
//! each run of a stop is sent before its resume, so this one came late
//! and nothing sent after it would let go what it refused. It leaves
//! the record as the resume left it, refuses no start, and ends as a
//! failure of its own, saying why.

use std::fs;
use std::path::Path;

use pineapple::pause;
use serde_json::{Value, json};

use super::super::shell::{Ran, script_in, script_run};
use super::super::{json as kept, scratch};

/// What a stop that came after its resume says of itself.
const LATE: &str = "the stop's resume ran here before it, so it stops nothing here";

/// The stop said, and the same stop resumed.
pub(super) fn said_and_resumed() -> (Value, Value) {
    let said = pause::record("stop-all-1", "here", 1);
    let mut resumed = said.clone();
    resumed["resumed"] = json!({"at": 2, "by": "joel"});
    (said, resumed)
}

/// Where the stops of the machine whose home is `home` are kept.
pub(super) fn stops(home: &Path) -> std::path::PathBuf {
    home.join(".local/state/pineapple/stops")
}

/// What a run asked of mycelium, how it ended and what Joel is told.
fn came_to(ran: &Ran) -> (&str, Option<i32>, Option<&str>) {
    (ran.asked.as_str(), ran.ended, ran.told())
}

#[test]
fn a_stop_that_comes_after_its_resume_found_none_there_does_nothing() {
    let home = scratch("script-late-unlanded");
    let (said, resumed) = said_and_resumed();
    assert_eq!(
        script_run(&home, &resumed, "resume", false),
        "",
        "the resume of a stop that never came asks nothing, so starts Joel \
         refused there himself stay refused"
    );
    assert!(
        stops(&home).join("stop-all-1.resumed").exists()
            && !stops(&home).join("stop-all-1.json").exists(),
        "and leaves its mark, with no record written"
    );
    assert_eq!(
        came_to(&script_in(&home, &said, "stop", None, false, 0)),
        ("", Some(70), Some(LATE)),
        "the stop, come after it, asks nothing: no start is refused that nothing \
         sent after would let go, and whoever still listens is told so"
    );
    let left: Vec<String> = fs::read_dir(stops(&home))
        .expect("the stops' folder")
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    assert_eq!(
        left,
        ["stop-all-1.resumed"],
        "and writes nothing: no record that would stand unresumed, and no mark"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_run_again_after_its_resume_leaves_the_record_resumed_and_starts_open() {
    let home = scratch("script-late-again");
    let (said, resumed) = said_and_resumed();
    script_run(&home, &said, "stop", false);
    assert_eq!(
        script_run(&home, &resumed, "resume", false),
        "starts resume\n",
        "the stop's starts are let go by its resume"
    );
    assert_eq!(
        came_to(&script_in(&home, &said, "stop", None, false, 0)),
        ("", Some(70), Some(LATE)),
        "the stop's run come again asks nothing, and says why"
    );
    assert_eq!(
        kept(&stops(&home).join("stop-all-1.json")),
        resumed,
        "and the record stays as the resume left it"
    );
    // Each realm has a resume of its own: a stop in one whose resume
    // hasn't run here lands, and is let go by that resume.
    let lands = script_in(&home, &said, "stop", Some("work"), false, 0);
    let let_go = script_in(&home, &resumed, "resume", Some("work"), false, 0);
    let late = script_in(&home, &said, "stop", Some("work"), false, 0);
    assert_eq!(
        (came_to(&lands), came_to(&let_go), came_to(&late)),
        (
            (
                "starts list --realm work\nstarts stop --realm work\n",
                Some(0),
                None
            ),
            ("starts resume --realm work\n", Some(0), None),
            ("", Some(70), Some(LATE)),
        ),
        "a realm's stop lands where only another realm's resume ran, and does \
         nothing once its own has"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_record_put_back_standing_is_ended_again_by_its_resume_sent_again() {
    let home = scratch("script-late-put-back");
    let (said, resumed) = said_and_resumed();
    script_run(&home, &said, "stop", false);
    script_run(&home, &resumed, "resume", false);
    // Put back as a copy of the stop given here late would be.
    let record = stops(&home).join("stop-all-1.json");
    fs::write(&record, said.to_string()).expect("the record is put back standing");
    assert_eq!(
        (
            script_run(&home, &resumed, "resume", false).as_str(),
            kept(&record)
        ),
        ("", resumed),
        "a resume sent again over its own mark asks nothing, the starts having \
         been let go, and writes the record resumed all the same"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_realms_resume_that_found_no_record_has_its_late_stop_do_nothing() {
    // A machine asked in a realm, as each is where the plan names
    // realms: its stop didn't come before its resume.
    let home = scratch("script-late-realm");
    let (said, resumed) = said_and_resumed();
    let unlanded = script_in(&home, &resumed, "resume", Some("work"), false, 0);
    let marks: Vec<String> = fs::read_dir(stops(&home))
        .expect("the stops' folder")
        .filter_map(|entry| Some(entry.ok()?.file_name().to_string_lossy().into_owned()))
        .collect();
    let late = script_in(&home, &said, "stop", Some("work"), false, 0);
    assert_eq!(
        (came_to(&unlanded), marks, came_to(&late)),
        (
            ("", Some(0), None),
            vec!["stop-all-1.resumed-work".to_owned()],
            ("", Some(70), Some(LATE)),
        ),
        "a realm's resume that finds no record leaves that realm's mark, and its \
         stop come after does nothing"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_realms_resume_that_found_nothing_to_let_go_has_its_late_stop_do_nothing() {
    // A machine in two realms is sent a stop for each. One realm's
    // lands, so the other's resume finds a record and nothing of its
    // own to let go, as its starts were never refused.
    let home = scratch("script-late-other-realm");
    let (said, resumed) = said_and_resumed();
    let lands = script_in(&home, &said, "stop", Some("work"), false, 0);
    let nothing = script_in(&home, &resumed, "resume", Some("home"), false, 0);
    let late = script_in(&home, &said, "stop", Some("home"), false, 0);
    assert_eq!(
        (came_to(&lands).1, came_to(&nothing), came_to(&late)),
        (Some(0), ("", Some(0), None), ("", Some(70), Some(LATE))),
        "a realm's resume that finds the record another realm's stop wrote, and \
         no start its own refused, leaves its mark all the same, so its stop come \
         after does nothing"
    );
    assert_eq!(
        kept(&stops(&home).join("stop-all-1.json")),
        resumed,
        "and the record stays as that resume left it"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_resume_with_nothing_to_undo_ends_well_though_its_mark_cant_be_written() {
    let home = scratch("script-late-unmarked");
    let (_, resumed) = said_and_resumed();
    // A folder where the mark would go: nothing can be written there.
    fs::create_dir_all(stops(&home).join("stop-all-1.resumed").join("in-its-way"))
        .expect("a folder is made in the mark's place");
    assert_eq!(
        came_to(&script_in(&home, &resumed, "resume", None, false, 0)),
        ("", Some(0), None),
        "a resume of a stop that never came has nothing to undo, so it fails on \
         nothing, its mark least of all, and is tried no more"
    );
    let _ = fs::remove_dir_all(&home);
}
