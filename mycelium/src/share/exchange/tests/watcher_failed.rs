//! What a link's look asks of the watcher of its shared quests after
//! a look that failed: nothing for a quest whose record that look's
//! batch had watched, though the quest is new to the link still.

use std::sync::atomic::Ordering::SeqCst;

use super::watcher_asked::{readmes_said, watched_counting};
use super::*;
use crate::watching::counting::Counting;

// A quest stays new to a link until a look that stands has said
// it, and a look that fails says none. A quest whose record an
// earlier look's batch had watched is put to no batch again: the
// look after a look that failed asks the watcher nothing, as a
// look did before looks asked together, where a batch of every
// quest still unsaid would ask once at each look until one
// stands. The watcher here tells of nothing, so the folder made
// anew for the look that stands is asked for by no look either:
// that last count is this stand-in's, and the records' alone.
#[test]
fn a_look_after_one_that_failed_asks_nothing_for_quests_its_batch_had_watched() {
    let (skiff, tern) = (Machine::new("skiff"), Machine::new("tern"));
    let (counting, _) = Counting::made();
    let asks = counting.asks();
    let (quests, mut near) = watched_counting(&skiff, &tern, 2, counting);
    let all: BTreeSet<String> = quests.iter().cloned().collect();
    let scratch = skiff.places.scratch.join(&quests[1]);
    let notes = scratch.join("notes");
    fs::create_dir_all(&notes).expect("made");
    let offered = skiff.places.offer(&quests[1], &["notes".to_owned()]);
    offered.expect("its notes shared");
    fs::remove_dir(&notes).expect("removed");
    fs::write(&notes, "no folder\n").expect("written");

    let failed = |near: &mut Exchange| near.look().err().map(|error| error.to_string());
    let first = failed(&mut near);
    assert!(
        first
            .as_deref()
            .is_some_and(|why| why.contains("Not a directory")),
        "the control: a look fails at the folder that is a file: {first:?}"
    );
    assert_eq!(
        asks.load(SeqCst),
        1,
        "its batch asked once, for both quests"
    );
    let second = failed(&mut near);
    assert_eq!(second, first, "and so does the look after it");
    assert_eq!(
        asks.load(SeqCst),
        1,
        "which asks nothing: each record and the folder is watched"
    );
    fs::remove_file(&notes).expect("removed");
    put(&scratch, "notes/a.md", "a note\n");
    let said = near.look().expect("skiff looks, the folder a folder again");
    assert_eq!(
        (readmes_said(&said), asks.load(SeqCst)),
        (all, 1),
        "the look that stands says both quests and asks for neither record again"
    );
}
