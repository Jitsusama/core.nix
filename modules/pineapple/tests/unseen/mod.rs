//! What Joel is told of a stop whose record couldn't be read where no
//! resume's line says it, run as the command: after the stops it
//! lists, and by a resume that found no stop its scope names; and of
//! what a stop paused here that couldn't be read, by such a resume.
//! And what the list says, after both, of a stop that may stand on
//! another machine with none standing here for it.
//!
//! Run from an agent's shell the resume's case checks only that it is
//! refused, and says so.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::{agents_run_this, pineapple, record, scratch};

/// The one stop a scratch state is made with, as the list says it.
const LISTED: &str = "slack:C1:1.0  (noted only: nothing was stopped)\n  \
    stops pr:example/shop#12\n  \
    said by U0OTHER001, https://example.slack.com/archives/C1/p1\n";

/// Puts a folder in a record's place among the stops of `state`, which
/// reads as no record and as nothing gone, and answers its path.
fn unread(state: &Path) -> PathBuf {
    let unread = state.join("pineapple/stops/folder.json");
    fs::create_dir_all(&unread).expect("a folder in a record's place");
    unread
}

/// What is said of the folder `unread` in a record's place.
fn may_stand(unread: &Path) -> String {
    format!(
        "a stop that couldn't be read here may stand ({}: Is a directory (os error 21))",
        unread.display()
    )
}

/// Notes under `state` that `machine` may hold a stop kept here no
/// longer, and answers what the list says of it, each run of blanks
/// in its name closed to one and the name then marked as shown
/// other than it is.
fn end_owed(state: &Path, machine: &str) -> String {
    let carried = state.join("pineapple/carried");
    fs::create_dir_all(&carried).expect("a folder for the notes");
    let note = json!({"machines": [{"machine": machine, "realm": null, "holds": null}]});
    fs::write(carried.join("gone.json"), note.to_string()).expect("a note of a stop given");
    let named = machine.split_whitespace().collect::<Vec<_>>().join(" ");
    let named = if named != machine {
        format!("(not to the letter) '{named}'")
    } else if named.contains(' ') {
        format!("'{named}'")
    } else {
        named
    };
    format!(
        "{named} is still owed the end of a stop kept here no longer, which the daemon \
         gives, trying until it takes it; the daemon's notes of what it gave are under {}",
        carried.display()
    )
}

/// What the list says a stop on everything that stands no longer
/// holds still, where it froze the jobs' service.
const HELD: &str = "a stop on everything that doesn't read as standing here isn't all undone, \
    as what is kept of it reads: still jobs.service frozen";

/// Takes away the one stop a scratch state is made with.
fn none_read(state: &Path) {
    fs::remove_file(state.join("pineapple/stops/slack-C1-1.0.json")).expect("the stop taken away");
}

/// What `pineapple stops` says of `state` on its output, where it
/// ends well and says nothing on its error output, as it does of a
/// record that couldn't be read as of none.
fn listing(state: &Path) -> String {
    let said = pineapple(state, &["stops"], false);
    assert!(
        said.status.code() == Some(0) && said.stderr.is_empty(),
        "listing the stops ends well and says nothing beside its list, whatever went \
         unread: {said:?}"
    );
    String::from_utf8_lossy(&said.stdout).into_owned()
}

#[test]
fn a_stop_that_couldnt_be_read_is_said_after_the_stops_listed() {
    let state = scratch("unseen-listed");
    let may = may_stand(&unread(&state));
    let beside = listing(&state);
    none_read(&state);
    let alone = listing(&state);
    assert_eq!(
        (beside, alone),
        (
            format!("{LISTED}{may}\n"),
            format!("no stop that could be read stands\n{may}\n")
        ),
        "a record that couldn't be read is said once, by its path and why, straight \
         after the stops that were, and where none was read no stop is said to \
         stand of those read only"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_listing_says_after_what_went_unread_what_may_stand_on_another_machine() {
    let state = scratch("unseen-elsewhere");
    let owed = end_owed(&state, "far    off");
    let alone = listing(&state);
    let may = may_stand(&unread(&state));
    let beside = listing(&state);
    assert_eq!(
        (alone, beside),
        (
            format!("{LISTED}{owed}\n"),
            format!("{LISTED}{may}\n{owed}\n")
        ),
        "a machine noted as one that may hold a stop kept here no longer is named \
         after the stops listed, none of which is that stop, on a line of its own \
         laid out as the list's other words from outside are, and after what went \
         unread where something did"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_listing_with_no_stop_here_says_so_of_here_alone_where_something_is_held_still() {
    let state = scratch("unseen-none-here");
    none_read(&state);
    let owed = end_owed(&state, "far");
    let alone = listing(&state);
    let said = pineapple(&state, &["stops", "--json"], false);
    let answer: Option<Value> = serde_json::from_slice(&said.stdout).ok();
    let notes = String::from_utf8_lossy(&said.stderr).trim().to_owned();
    // A stop on everything whose record is gone, not yet undone.
    let paused = state.join("pineapple/paused");
    fs::create_dir_all(&paused).expect("the pauses' folder");
    let pause = json!({"id": "stop-all-1", "undone": null, "froze": ["jobs.service"],
        "machines": [{"machine": "mac", "realm": null, "asked": true}]});
    fs::write(paused.join("stop-all-1.json"), pause.to_string()).expect("a pause not yet undone");
    let held = format!("{HELD}, mac not yet resumed");
    assert_eq!(
        (alone, answer, notes, listing(&state)),
        (
            format!("no stop stands here\n{owed}\n"),
            Some(json!({"schema": "pineapple.stops/1", "stops": []})),
            owed.clone(),
            format!("no stop stands here\n{held}\n{owed}\n")
        ),
        "with no stop standing here and a machine that may hold one, the list says \
         none stands here, not that none stands, and names the machine; a program \
         is answered no stop, with the note; and what a stop on everything that \
         stands no longer holds still, a machine its press reached among it, is \
         said before what the daemon's notes say"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_answer_for_a_program_notes_what_may_stand_on_another_machine_too() {
    let state = scratch("unseen-json-elsewhere");
    let owed = end_owed(&state, "far");
    let may = may_stand(&unread(&state));
    let said = pineapple(&state, &["stops", "--json"], false);
    let answer: Option<Value> = serde_json::from_slice(&said.stdout).ok();
    let notes = String::from_utf8_lossy(&said.stderr);
    assert_eq!(
        (answer, notes.trim(), said.status.code()),
        (
            Some(json!({"schema": "pineapple.stops/1", "stops": [record(&state)]})),
            format!("{may}\n{owed}").as_str(),
            Some(0)
        ),
        "a program is answered the stops read and nothing else, and what may stand \
         on another machine is a note on its error output, after the note of what \
         went unread: {said:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_listing_names_what_went_unread_first_whatever_holds_an_undo_back() {
    let state = scratch("unseen-first");
    none_read(&state);
    let may = may_stand(&unread(&state));
    let held = state.join("pineapple/stops/stop-all-1.json");
    fs::create_dir_all(&held).expect("a folder in the place of a paused stop's record");
    let paused = state.join("pineapple/paused");
    fs::create_dir_all(&paused).expect("the pauses' folder");
    let pause = json!({"id": "stop-all-1", "undone": null, "froze": ["jobs.service"]});
    fs::write(paused.join("stop-all-1.json"), pause.to_string()).expect("a pause not yet undone");
    assert_eq!(
        listing(&state),
        format!("no stop that could be read stands\n{may}\n{HELD}\n"),
        "what the list says went unread it takes from no pause, so of two records \
         unread it names the first as \
         they sort, where what stands after a resume that resumed or undid something \
         names the one that holds its pause's undo back, as the cases of what stands \
         after a resume hold; what the stop whose record went unread holds still is \
         said after it, under no word that no stop stands here, since one may"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_listing_with_every_record_read_says_nothing_of_one_unread() {
    let state = scratch("unseen-none");
    let beside = listing(&state);
    none_read(&state);
    let alone = listing(&state);
    assert_eq!(
        (beside.as_str(), alone.as_str()),
        (LISTED, "no stop stands\n"),
        "where every record was read the listing is as it was, to the byte, and \
         with none it says no stop stands"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_record_unread_under_a_name_padded_with_blanks_is_said_on_one_closed_line() {
    let state = scratch("unseen-padded");
    none_read(&state);
    let padded = state.join("pineapple/stops/a    no stop stands    b.json");
    fs::create_dir_all(&padded).expect("a folder in a record's place");
    let said = listing(&state);
    let closed = state.join("pineapple/stops/a no stop stands b.json");
    assert_eq!(
        said,
        format!(
            "no stop that could be read stands\n{}\n",
            may_stand(&closed)
        ),
        "each run of blanks in a name from outside is closed to one, as the list \
         lays out its other words, so none pads the line to where a terminal \
         wraps it into a row of its own"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn the_answer_for_a_program_is_the_same_beside_a_record_unread_which_a_note_says() {
    let state = scratch("unseen-json");
    let read = pineapple(&state, &["stops", "--json"], false);
    let may = may_stand(&unread(&state));
    let said = pineapple(&state, &["stops", "--json"], false);
    let answer: Option<Value> = serde_json::from_slice(&said.stdout).ok();
    let note = String::from_utf8_lossy(&said.stderr);
    assert_eq!(
        (answer, note.trim(), said.status.code()),
        (
            Some(json!({"schema": "pineapple.stops/1", "stops": [record(&state)]})),
            may.as_str(),
            Some(0)
        ),
        "a program is answered the stops read and nothing else, as before: a word \
         for one unread would be a wire word, which this doesn't add. That one may \
         stand is a note on its error output, so whoever reads that hears of it: \
         {said:?}"
    );
    assert!(
        read.stderr.is_empty() && read.stdout == said.stdout,
        "and with every record read the same answer comes with no note: {read:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_answered_for_a_program_notes_a_record_unread_beside_its_answer() {
    let state = scratch("unseen-json-resumed");
    // What the list alone says, so the note is weighed against it.
    let _ = end_owed(&state, "far");
    let may = may_stand(&unread(&state));
    let under_pi = agents_run_this("the resume for a program beside a record unread");
    let said = pineapple(&state, &["resume", "pr:example/shop#12", "--json"], false);
    let answer: Option<Value> = serde_json::from_slice(&said.stdout).ok();
    let note = String::from_utf8_lossy(&said.stderr);
    assert!(
        if under_pi {
            said.status.code() == Some(77)
        } else {
            said.status.code() == Some(0)
                && answer.is_some_and(|answer| answer["resumed"] == json!(["slack:C1:1.0"]))
                && note.trim() == may
        },
        "out of pi's reach a resume answers a program what it resumed, as before, \
         and notes on its error output that a stop its read left unread may stand, \
         which is among none of those resumed, and nothing else; under pi it is \
         refused: {said:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_that_finds_no_stop_names_first_the_pause_nothing_undoes() {
    let state = scratch("unseen-unpaused");
    none_read(&state);
    let paused = state.join("pineapple/paused");
    fs::create_dir_all(&paused).expect("the pauses' folder");
    fs::write(paused.join("stop-all-1.json"), "{}").expect("a record naming no stop");
    let case = "the resume that finds only a pause unread";
    let under_pi = agents_run_this(case);
    let said = pineapple(&state, &["resume", "all"], false);
    // However the kit wraps what failed and why, its words stay in order.
    let unspaced = |words: &str| words.split_whitespace().collect::<String>();
    let why = unspaced(&String::from_utf8_lossy(&said.stderr));
    let expected = unspaced(&format!(
        "no stop standing is named by all what a stop paused here couldn't be read \
         ({}: it names no stop), so what it froze, stopped or refused here may stay so \
         until it reads; the resume is still kept, so",
        paused.join("stop-all-1.json").display()
    ));
    assert!(
        if under_pi {
            said.status.code() == Some(77)
        } else {
            said.status.code() == Some(66)
                && why.contains(&expected)
                && why.ends_with("trypineapplestops")
        },
        "out of pi's reach a resume that ended and undid nothing says first what a \
         stop paused here that couldn't be read, by its path and why, which nothing \
         undoes, as the list says too; under pi it is refused: {said:?}"
    );
    let _ = fs::remove_dir_all(&state);
}

#[test]
fn a_resume_that_finds_no_stop_says_one_that_couldnt_be_read_may_stand() {
    let state = scratch("unseen-resumed");
    none_read(&state);
    let may = may_stand(&unread(&state));
    let case = "the resume that finds only a record unread";
    let under_pi = agents_run_this(case);
    let said = pineapple(&state, &["resume", "all"], false);
    // However the kit wraps what failed and why, its words stay in order.
    let unspaced = |words: &str| words.split_whitespace().collect::<String>();
    let why = unspaced(&String::from_utf8_lossy(&said.stderr));
    let expected = unspaced(&format!(
        "no stop standing is named by all {may}; the resume is still kept, so"
    ));
    assert!(
        if under_pi {
            said.status.code() == Some(77)
        } else {
            said.status.code() == Some(66)
                && why.contains(&expected)
                && why.ends_with("trypineapplestops")
        },
        "out of pi's reach a resume that found no stop its scope names says first \
         that one which couldn't be read may stand, by its path and why, then what \
         it says of the resume kept, and still sends Joel to the list; under pi it \
         is refused: {said:?}"
    );
    let _ = fs::remove_dir_all(&state);
}
