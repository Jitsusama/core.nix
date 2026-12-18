//! What a presence another program writes whole costs a store
//! whose watch stands: how often its file is opened to be read,
//! by the system's own count ([`Opens`]), and how often the
//! store's readers are told of it.
//!
//! The measure these hold: at the far end of a worker's link, one
//! of 28 workers under 1,000 sessions, the store's watch thread
//! took two fifths of the end's processor time, two thirds of
//! that in the system. A whole write stages its file and renames
//! it into place, and a watch tells of the rename twice, by the
//! name it took and by both names. Told of each, the watch opened
//! the file to learn whose process it names and told the store's
//! readers, and the look after opened it a third time; every file
//! so read there was another machine's, which names no process
//! here. Here twelve far sessions are written whole once each:
//! 36 opens and 24 tellings on the code before, twelve of each
//! where the look alone reads a file and a record is told once a
//! stamp.
//!
//! Each count ends once the watch has told of a message written
//! after the presences, since a watch tells in the order things
//! were written; no look is made before it, so none keeps a file
//! the watch has yet to be told of. Each case says beside it the
//! fault of its own that turns it red. They are a Linux's alone,
//! as the count of opens is its inotify's.

use std::fs;
use std::path::Path;

use serde_json::json;

use super::super::super::write_whole;
use super::closed::watched;
use super::opened::Opens;
use super::{WITHIN, far, sessions};
use crate::store::{Change, Changes};

/// The far sessions written whole.
const FAR: usize = 12;

/// How often `changes` tells of a presence before it tells of the
/// message `last`, written now into `messages` as another program
/// writes one: all the watch told of what was written before it.
async fn told_before(changes: &mut Changes, messages: &Path, last: &str) -> usize {
    let body = json!({"id": last});
    write_whole(messages, &format!("{last}.json"), &body).expect("the last message");
    let counted = async {
        let mut told = 0;
        loop {
            match changes.changes.recv().await {
                Some(Change::Presence) => told += 1,
                Some(Change::Message(id)) if id == last => return told,
                Some(_) => {}
                None => panic!("the store's changes ended before the last message was told"),
            }
        }
    };
    let told = tokio::time::timeout(WITHIN, counted).await;
    told.expect("the watch tells of the message written last")
}

/// How often a far session's file is opened to be read, and how
/// often a store's readers are told of a presence, where another
/// program writes [`FAR`] far sessions whole under the store's
/// watch and the store then looks at them.
async fn written_whole_under_a_watch() -> (usize, usize) {
    let (dir, store, mut changes) = watched();
    let presence = dir.path().join("mesh/presence");
    let opens = Opens::of(&[&presence]);
    for n in 0..FAR {
        let session = format!("s-far-{n}");
        write_whole(&presence, &format!("{session}.json"), &far(&session)).expect("written");
    }
    let messages = dir.path().join("mesh/messages");
    let told = told_before(&mut changes, &messages, "m-last").await;
    assert_eq!(sessions(&store).len(), FAR, "the look reads each");
    (opens.counted(), told)
}

// Its own fault: a watch that opens each file an event names as
// written, to learn whose process it names, where the look after
// it reads the same file and hands that on.
#[tokio::test]
async fn a_presence_written_whole_is_opened_by_the_look_alone() {
    let (opened, _told) = written_whole_under_a_watch().await;
    assert_eq!(
        opened, FAR,
        "twelve far sessions written whole, each file opened once, by the look, \
         where the watch opened each twice before it, 36 times in all"
    );
}

// Its own fault: readers told at every event that names a record,
// so a rename told by the name taken and by both names is told
// twice.
#[tokio::test]
async fn a_presence_written_whole_is_told_to_readers_once() {
    let (_opened, told) = written_whole_under_a_watch().await;
    assert_eq!(
        told, FAR,
        "twelve far sessions written whole, each told to the store's readers \
         once, where each was told twice, 24 times in all"
    );
}

// Its own fault: a record told only where none was told by its
// name before, or not told as it goes, so a file written whole
// again, taken away or laid again goes untold.
#[tokio::test]
async fn each_whole_write_of_one_record_and_its_going_are_told_once_each() {
    let (dir, _store, mut changes) = watched();
    let presence = dir.path().join("mesh/presence");
    let messages = dir.path().join("mesh/messages");
    let mut told = Vec::new();
    for last in ["m-first", "m-again"] {
        write_whole(&presence, "s-far.json", &far("s-far")).expect("written");
        told.push(told_before(&mut changes, &messages, last).await);
    }
    fs::remove_file(presence.join("s-far.json")).expect("taken away");
    told.push(told_before(&mut changes, &messages, "m-gone").await);
    write_whole(&presence, "s-far.json", &far("s-far")).expect("laid again");
    told.push(told_before(&mut changes, &messages, "m-laid").await);
    assert_eq!(
        told,
        [1, 1, 1, 1],
        "a record written whole, written whole again as it stood, taken away \
         and laid again: each told once"
    );
}
