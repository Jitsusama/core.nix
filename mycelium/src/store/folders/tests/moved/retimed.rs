//! A link says each minute that a session it carried here still
//! stands by giving its file the time now, which moves the file's
//! stamp and no byte of it. Each case here keeps a far session's
//! file so and reads the store after: what another program wrote
//! is read, what another machine carries is left as it stands, and
//! a file given its time and nothing else is read as it was kept.
//!
//! The measure these hold: an idle node on a worker machine of 473
//! presences opened one 78 times a second, each file read by its
//! keep and again by the look after it, with nothing changed. Each
//! case says beside it the fault of its own that turns it red.

use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;

use serde_json::json;

use super::super::super::Folders;
use super::super::{PATIENCE, age, aged, store, time, write_over};
use super::{put, sessions, title, until};
use crate::store::Store;

/// A store no watch tells, with tern's session `s-far` kept in it
/// under the title `first` and read once, so that a look has kept
/// its file; and that file.
fn kept_far() -> (tempfile::TempDir, Folders, PathBuf) {
    let (dir, store) = store();
    put(&store, "s-far", "first");
    assert_eq!(sessions(&store), ["s-far"], "the first reading keeps it");
    let file = dir.path().join("mesh/presence/s-far.json");
    (dir, store, file)
}

// Its own fault: what is kept of a file moved to the file's new
// time though the file stood at another stamp than it was kept at,
// so one another program wrote in place before the keep, to the
// very length, reads as it was kept.
#[test]
fn a_presence_written_in_place_before_its_keep_is_read_after_it() {
    let (_dir, store, file) = kept_far();
    let (kept, was) = (fs::read_to_string(&file), time(&file));
    let other = kept.expect("its file reads").replace("first", "other");
    // Only its time tells such a file from the one kept, so it is
    // written until that has moved.
    until("a write in place moves the file's time", || {
        fs::write(&file, &other).expect("written in place");
        time(&file) != was
    });
    store.keep_presence("s-far", "tern").expect("kept");
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("other"),
        "what another program wrote before the keep is read after it"
    );
}

// Its own fault: what is kept moved to a file's new time while a
// look is under way, which then keeps over it what it read before,
// or the file given its time then told of to nobody.
#[test]
fn a_keep_beside_a_look_under_way_is_told_as_a_write_is() {
    let (_dir, store, _file) = kept_far();
    let (begun, begins) = mpsc::channel();
    let (open, opens) = mpsc::channel();
    *store.scan_gate.lock().expect("the gate") = Some((begun, opens));
    let held = std::thread::spawn({
        let store = store.clone();
        move || store.presences().len()
    });
    begins.recv_timeout(PATIENCE).expect("the look begins");
    let before = store.presence_generation();
    store.keep_presence("s-far", "tern").expect("kept");
    let moved = store.presence_generation() - before;
    let _ = open.send(());
    assert_eq!(
        held.join().expect("the held look ends"),
        1,
        "the held look reads the session"
    );
    assert!(
        moved > 0,
        "a file given its time beside a look under way moves the generation"
    );
}

// Its own fault: the keep asking what is kept of a file though its
// stamp has moved since, so a session another machine's word took
// since the last look is vouched for by the link that carried it
// before.
#[test]
fn a_presence_another_machine_took_since_the_last_look_is_not_kept_by_the_old_one() {
    let (dir, store, file) = kept_far();
    let kestrels = json!({"session": "s-far", "machine": "kestrel"});
    write_over(&dir.path().join("mesh/presence"), "s-far", &kestrels);
    age(&file);
    store.keep_presence("s-far", "tern").expect("nothing kept");
    assert_eq!(
        time(&file),
        Some(aged()),
        "tern's link gives no time to a file that says kestrel carries it"
    );
}

// Its own fault: the keep taking a file that is kept as it stands
// for one its own machine carries, whichever machine it is kept as.
#[test]
fn a_presence_kept_as_one_machines_is_given_no_time_by_anothers_keep() {
    let (_dir, store, file) = kept_far();
    age(&file);
    assert_eq!(sessions(&store), ["s-far"], "read as it stands, aged");
    store
        .keep_presence("s-far", "kestrel")
        .expect("nothing kept");
    assert_eq!(
        time(&file),
        Some(aged()),
        "kestrel's link gives no time to a file kept as tern's"
    );
    store.keep_presence("s-far", "tern").expect("kept");
    assert_ne!(
        time(&file),
        Some(aged()),
        "and tern's link vouches for it by its file's time"
    );
}

// Its own fault: a file given the time now and nothing else told
// of as a write of the store's own is, so each reading is made anew
// for a keep that moved no word of any.
#[test]
fn a_keep_of_a_presence_as_it_was_last_read_moves_its_time_and_no_generation() {
    let (_dir, store, file) = kept_far();
    age(&file);
    assert_eq!(sessions(&store), ["s-far"], "read as it stands, aged");
    let before = store.presence_generation();
    store.keep_presence("s-far", "tern").expect("kept");
    assert_ne!(
        time(&file),
        Some(aged()),
        "its link vouches for it by its file's time"
    );
    assert_eq!(
        store.presence_generation() - before,
        0,
        "a file given a time and nothing else moves no generation"
    );
    assert_eq!(
        title(&store, "s-far").as_deref(),
        Some("first"),
        "and it reads as it did"
    );
}
