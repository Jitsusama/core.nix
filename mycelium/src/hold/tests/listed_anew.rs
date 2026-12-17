//! What has a reader that asks what is held again and again told
//! the truth of it. A node asks how many sessions it holds running
//! ([`running`]) at every measure of its machine, and what it is
//! answered must be what a listing made that moment would say,
//! however long the folder stood unmoved before: a hold taken or let
//! go, a socket gone, a holder that ended where it stood, a record
//! written over where it lies. A folder written this moment, and one
//! whose hold says no count of its joins, is listed at every ask.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, SystemTime};

use crate::hold::{Held, counted, running, socket};
use crate::stand_in::{Process, stood_an_hour};

/// What a holder that counts its joins keeps of the hold `id` in
/// `dir`, held by the process `holder`.
fn kept_of(dir: &Path, id: &str, holder: u32) -> Held {
    Held {
        id: id.to_owned(),
        command: vec!["pi".to_owned()],
        folder: dir.to_owned(),
        holder,
        pid: holder,
        parked: false,
        since: "2026-11-23T13:11:00Z".to_owned(),
        joined: Some(0),
        unjoined_since: None,
        windows: Vec::new(),
    }
}

/// Writes `one` as its hold's record in `dir`, over the one that
/// lies there if one does, followed by spaces, as JSON lets one be,
/// until it is [`LONG`] bytes: two records of one hold are then of
/// one length.
fn recorded(dir: &Path, one: &Held) {
    let mut record = serde_json::to_vec(one).expect("a record");
    assert!(
        record.len() <= LONG,
        "a record here is at most {LONG} bytes"
    );
    record.resize(LONG, b' ');
    fs::write(dir.join(format!("{}.json", one.id)), record).expect("its record is written");
}

/// How long each record written here is.
const LONG: usize = 512;

/// Keeps in `dir` a hold `id` held by the process `holder`: its
/// record, as a holder that counts its joins writes one, and its
/// socket.
pub(super) fn holds(dir: &Path, id: &str, holder: u32) {
    recorded(dir, &kept_of(dir, id, holder));
    fs::write(socket(dir, id), b"").expect("its socket stands in");
}

/// Has the file or folder at `path` say it was last written at `at`.
fn written_at(path: &Path, at: SystemTime) {
    let file = fs::File::open(path).expect("it opens");
    file.set_modified(at).expect("its time is set");
}

/// How many times `dir` was listed while what runs there was asked
/// `asks` times.
pub(super) fn listed_for(dir: &Path, asks: usize) -> usize {
    let before = counted::listings(dir);
    for _ in 0..asks {
        let _ = running(dir);
    }
    counted::listings(dir) - before
}

// A hold taken in a folder that stood unmoved is held from the ask
// after it.
#[test]
fn a_hold_taken_in_a_folder_long_unmoved_is_counted_at_the_next_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", std::process::id());
    stood_an_hour(dir.path());
    assert_eq!(running(dir.path()), 1, "the one hold there runs");

    holds(dir.path(), "cd34", std::process::id());
    assert_eq!(running(dir.path()), 2, "the hold taken since is counted");
}

// A holder lets its hold go by taking its record and its socket
// away; one that lost its socket alone serves nobody.
#[test]
fn a_hold_let_go_or_left_with_no_socket_is_counted_no_more() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    for id in ["ab12", "cd34", "ef56"] {
        holds(dir.path(), id, std::process::id());
    }
    stood_an_hour(dir.path());
    assert_eq!(running(dir.path()), 3, "the three holds there run");

    fs::remove_file(dir.path().join("ab12.json")).expect("a record goes");
    fs::remove_file(socket(dir.path(), "ab12")).expect("its socket goes");
    assert_eq!(running(dir.path()), 2, "one let go is counted no more");

    stood_an_hour(dir.path());
    assert_eq!(running(dir.path()), 2, "the two left run");
    fs::remove_file(socket(dir.path(), "cd34")).expect("a socket goes");
    assert_eq!(running(dir.path()), 1, "nor is one with no socket");
}

// A holder killed where it stands writes nothing: its record and
// its socket lie as they did, and only the process is gone.
#[test]
fn a_holder_that_ended_where_it_stood_holds_nothing_at_the_next_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let holder = Process::start(Command::new("sleep").arg("3600"));
    holds(dir.path(), "ab12", holder.pid());
    stood_an_hour(dir.path());
    assert_eq!(running(dir.path()), 1, "its holder runs");

    holder.end();
    assert_eq!(running(dir.path()), 0, "a holder gone holds nothing");
}

// A holder renames each record into place, but nothing keeps a
// record from being written over where it lies, and one so written
// may be given the time it had: its length, its place and its time
// are then as they were, and it says something else.
#[test]
fn a_record_written_over_where_it_lies_is_read_again_though_its_time_is_as_it_was() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", std::process::id());
    stood_an_hour(dir.path());
    assert_eq!(running(dir.path()), 1, "the hold there runs");
    let record = dir.path().join("ab12.json");
    let written = fs::metadata(&record).expect("its record is there");
    let written = written.modified().expect("it says when it was written");

    let mut parked = kept_of(dir.path(), "ab12", std::process::id());
    (parked.parked, parked.pid) = (true, 0);
    recorded(dir.path(), &parked);
    written_at(&record, written);
    assert_eq!(running(dir.path()), 0, "it is read as parked now");
}

// A record that reads as none is passed over, and is a hold's once
// it is written whole.
#[test]
fn a_record_that_read_as_none_is_read_again_once_it_is_written_over() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", std::process::id());
    let record = dir.path().join("ab12.json");
    fs::write(&record, " ".repeat(LONG)).expect("a record that says nothing");
    stood_an_hour(dir.path());
    assert_eq!(running(dir.path()), 0, "a record of spaces is no hold's");
    let written = fs::metadata(&record).expect("its record is there");
    let written = written.modified().expect("it says when it was written");

    recorded(dir.path(), &kept_of(dir.path(), "ab12", std::process::id()));
    written_at(&record, written);
    assert_eq!(running(dir.path()), 1, "written whole, it is a hold's");
}

// A folder that isn't there holds nothing, and what is held in it
// once it is made is counted.
#[test]
fn a_folder_made_since_it_was_asked_of_is_listed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let held = dir.path().join("held");
    assert_eq!(running(&held), 0, "a folder not there holds nothing");

    fs::create_dir(&held).expect("the folder is made");
    holds(&held, "ab12", std::process::id());
    stood_an_hour(&held);
    assert_eq!(running(&held), 1, "what is held there now is counted");
}

// A write sets a file's time by a clock that ticks, so a listing made
// in the tick a folder was last written in can't tell a write after
// it by any time: such a folder is listed at every ask. Its time is
// set an hour ahead here, so no machine, however slow, reads it as
// written long ago.
#[test]
fn a_folder_written_this_moment_is_listed_at_every_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", std::process::id());
    stood_an_hour(dir.path());
    written_at(dir.path(), SystemTime::now() + Duration::from_secs(3600));

    let listed = listed_for(dir.path(), 3);
    assert_eq!(listed, 3, "each of three asks lists the folder");
}

// A holder from before the count of joins says none in its record,
// and its joins are counted by the locks on their marks, which a
// join's end lets go with no file written: nothing says when to
// count again, so a folder that holds one is listed at every ask.
#[test]
fn a_folder_whose_hold_says_no_count_of_its_joins_is_listed_at_every_ask() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    holds(dir.path(), "ab12", std::process::id());
    let mut uncounted = kept_of(dir.path(), "cd34", std::process::id());
    uncounted.joined = None;
    recorded(dir.path(), &uncounted);
    fs::write(socket(dir.path(), "cd34"), b"").expect("its socket stands in");
    stood_an_hour(dir.path());

    let listed = listed_for(dir.path(), 3);
    assert_eq!(listed, 3, "each of three asks lists the folder");
    assert_eq!(running(dir.path()), 2, "and both holds are counted");
}
