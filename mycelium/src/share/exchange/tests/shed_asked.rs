//! An ended quest's scratch on a machine whose sessions run as
//! another account than its node. Once the node's own taking of the
//! scratch has ended, that account is asked to take what is left, by
//! the quest's id: never while the scratch is in use and the quest
//! stays shared, and never where no such account is asked. Which
//! machine that is, the exchange that sweeps judges by who keeps the
//! scratches, so a link's own process asks as its node's does.

use std::os::unix::fs::MetadataExt;
use std::sync::atomic::{AtomicBool, Ordering};

use super::*;
use crate::share::shed::{self, Sheds};

#[test]
fn an_ended_quests_scratch_is_asked_of_the_sessions_account_once_this_nodes_taking_ends() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", &shared_readme("active"));
    share(&skiff, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    let dir = tempfile::tempdir().expect("a folder");
    let sheds = Sheds::new(shed::stand_in(dir.path(), "exit 1"));
    let _asked = shed::in_this_case(&sheds);
    let working = Arc::new(AtomicBool::new(true));
    far.users = Box::new(Working(Arc::clone(&working)));
    // Skiff's own scratch stays in use throughout, so its taking never
    // ends and whatever is asked is asked of kestrel's.
    near.users = Box::new(Working(Arc::new(AtomicBool::new(true))));
    let skiffs = skiff.places.scratch.join(QUEST).join("notes");
    fs::create_dir_all(skiffs).expect("skiff's scratch is made");
    talk(&mut near, &mut far);
    let notes = kestrel.places.scratch.join(QUEST).join("notes");
    fs::create_dir_all(&notes).expect("kestrel's scratch is made");
    // A program never asked wrote nothing down, which reads as that.
    let given = || fs::read_to_string(dir.path().join("given")).unwrap_or_default();

    skiff.write("README.md", &shared_readme("concluded"));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    sheds.rests();
    let in_use = given();

    working.store(false, Ordering::SeqCst);
    far.sweep_again.clear();
    for _ in 0..2 {
        talk(&mut near, &mut far);
    }
    sheds.rests();
    assert_eq!(
        (in_use, given(), notes.exists()),
        (String::new(), format!("shed {QUEST}\n"), false),
        "asked of nothing while the scratch is in use, and once, by the quest's id, \
         after this node took the scratch away"
    );
}

#[test]
fn an_ended_hyphas_scratch_this_account_keeps_is_asked_of_nobody() {
    let skiff = Machine::new("skiff");
    let kestrel = Machine::new("kestrel");
    skiff.write("README.md", &shared_readme("active"));
    share(&skiff, QUEST);
    let (mut near, mut far) = (skiff.exchange(&kestrel), kestrel.exchange(&skiff));
    talk(&mut near, &mut far);
    let notes = kestrel.places.scratch.join(QUEST).join("notes");
    fs::create_dir_all(&notes).expect("kestrel's scratch is made");
    let scratches = fs::metadata(&kestrel.places.scratch).expect("the scratches are read");
    let dir = tempfile::tempdir().expect("a folder");
    let sheds = Sheds::new(shed::stand_in(dir.path(), "exit 1"));
    let _asked = shed::in_this_case_as(&sheds, scratches.uid());

    skiff.write("README.md", &shared_readme("concluded"));
    for _ in 0..3 {
        talk(&mut near, &mut far);
    }
    sheds.rests();
    // A program never asked wrote nothing down, which reads as that.
    let given = fs::read_to_string(dir.path().join("given")).unwrap_or_default();
    assert_eq!(
        (given, notes.exists()),
        (String::new(), false),
        "wanted the scratch taken away by this end's own hand and no program asked, \
         since the account that sweeps keeps the scratches itself"
    );
}
