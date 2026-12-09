//! A stop's script that comes to a machine after its resume ran there:
//! it is run once on a machine and nothing is sent after it, so it
//! leaves the record as the resume left it and refuses no start.

use std::fs;
use std::path::Path;

use pineapple::pause;
use serde_json::{Value, json};

use super::super::shell::{script_bare, script_in, script_run};
use super::super::{json as kept, scratch};

/// The stop said, and the same stop resumed.
fn said_and_resumed() -> (Value, Value) {
    let said = pause::record("stop-all-1", "here", 1);
    let mut resumed = said.clone();
    resumed["resumed"] = json!({"at": 2, "by": "joel"});
    (said, resumed)
}

/// Where the stops of the machine whose home is `home` are kept.
fn stops(home: &Path) -> std::path::PathBuf {
    home.join(".local/state/pineapple/stops")
}

/// A mycelium with only what sh itself does, which writes down what it
/// is asked, says starts stand open, and where asked to refuse them
/// does as a resume run meanwhile would have: leaves the resume's mark
/// and says them refused. Its answer to a resume says them `LET`.
const MEANWHILE: &str = "#!/bin/sh\necho \"$@\" >>\"$HOME/asked\"\ncase \"$2\" in\n\
    stop) : >\"$HOME/.local/state/pineapple/stops/stop-all-1.resumed\"\n\
    echo '{\"Ok\":{\"Starts\":{\"stopped\":true}}}';;\n\
    resume) echo '{\"Ok\":{\"Starts\":{\"stopped\":LET}}}';;\n\
    *) echo '{\"Ok\":{\"Starts\":{\"stopped\":false}}}';;\nesac\n";

#[test]
fn a_stop_that_comes_after_its_resume_found_none_there_does_nothing() {
    let home = scratch("script-late-unlanded");
    let (said, resumed) = said_and_resumed();
    assert_eq!(
        script_run(&home, &resumed, "resume", false),
        "",
        "the resume of a stop that never came asks nothing"
    );
    assert!(
        stops(&home).join("stop-all-1.resumed").exists()
            && !stops(&home).join("stop-all-1.json").exists(),
        "and leaves its mark, with no record written"
    );
    assert_eq!(
        script_run(&home, &said, "stop", false),
        "",
        "the stop, come after it, asks nothing: no start is refused that nothing \
         sent after would let go"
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
        script_run(&home, &said, "stop", false),
        "",
        "the stop's run come again asks nothing"
    );
    assert_eq!(
        kept(&stops(&home).join("stop-all-1.json")),
        resumed,
        "and the record stays as the resume left it"
    );
    // Each realm has a resume of its own: a stop in one whose resume
    // hasn't run here lands, and is let go by that resume.
    assert_eq!(
        (
            script_in(&home, &said, "stop", Some("work"), false, 0).asked,
            script_in(&home, &resumed, "resume", Some("work"), false, 0).asked,
            script_in(&home, &said, "stop", Some("work"), false, 0).asked,
        ),
        (
            "starts list --realm work\nstarts stop --realm work\n".to_owned(),
            "starts resume --realm work\n".to_owned(),
            String::new(),
        ),
        "a realm's stop lands where only another realm's resume ran, and does \
         nothing once its own has"
    );
    let _ = fs::remove_dir_all(&home);
}

#[test]
fn a_stop_whose_resume_ran_while_it_asked_lets_go_what_it_refused() {
    let home = scratch("script-late-meanwhile");
    let (said, _) = said_and_resumed();
    let stop = script_bare(
        &home,
        &said,
        "stop",
        Some(&MEANWHILE.replace("LET", "false")),
    );
    assert_eq!(
        (stop.ended, stop.asked.as_str()),
        (Some(0), "starts list\nstarts stop\nstarts resume\n"),
        "a stop that finds its resume ran while it asked lets the starts go \
         again, as nothing sent after it would: {:?}",
        stop.said
    );
    let _ = fs::remove_dir_all(&home);

    let home = scratch("script-late-kept");
    let stop = script_bare(
        &home,
        &said,
        "stop",
        Some(&MEANWHILE.replace("LET", "true")),
    );
    assert_eq!(
        (stop.ended, stop.told()),
        (
            Some(70),
            Some(
                "agents' starts, refused after the stop's resume ran, weren't let go: \
                 mycelium answered {\"Ok\":{\"Starts\":{\"stopped\":true}}}"
            )
        ),
        "and where they can't be let go, the stop ends failed and says so"
    );
    let _ = fs::remove_dir_all(&home);
}
