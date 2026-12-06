//! A rider's file that can't be read turns merging beside off, said.

use std::os::unix::fs::PermissionsExt;

use super::super::super::{Rider, board, riders_read};
use super::*;

// A file among the train's riders that doesn't read as one closes
// its run to every change beside it, and nothing takes such a file
// away: a boarding that a full disk stopped leaves one for good.
// Said nowhere, every change apart then waited each run out, told
// only that the train runs, which is the wait merging beside was
// written to end, back with no word why. So the change is told
// which file, each time it boards for it, and the train's log is
// told as each run begins. Beside no run nothing is said of it.
#[test]
fn a_riders_file_that_cant_be_read_is_named_to_the_change_and_the_trains_log() {
    let (repo, main) = repository("beside-unread-said");
    let rider = commit(&repo, &main, &[("rider.txt", "the rider's\n")], &[]);
    let own = commit(&repo, &main, &[("own.txt", "its own\n")], &[]);
    let root = root("beside-unread-said-state");
    fs::create_dir_all(folder(&root)).unwrap();
    aboard(&root, &rider);
    let half = folder(&root).join("riders/bbb.json");
    fs::write(&half, "{\"head\": \"bb").unwrap();
    let decided = |held: Option<&str>| {
        let mut told = Vec::new();
        let boards = || held.map(str::to_owned);
        let here = (repo.as_path(), main.as_str());
        let said = decided(&root, 160, here, &own, &mut |line| told.push(line), boards);
        (said, told.join("\n"))
    };
    assert_eq!(
        decided(Some("it boards")),
        (Some("it boards".to_owned()), String::new()),
        "a change beside no run was told of a rider's file"
    );
    let begun = begins(&root, 100).join("\n");
    assert!(
        begun.contains("bbb.json") && begun.contains("doesn't read as a rider"),
        "the train's log wasn't told, as its run began, which rider's file closes it to \
         every change beside it: {begun:?}"
    );
    fs::write(folder(&root).join("runs"), "100\n").unwrap();
    let (said, told) = decided(Some("it boards"));
    assert!(
        said.as_deref() == Some("it boards")
            && told.contains("bbb.json")
            && told.contains("doesn't read as a rider"),
        "a change that boards for a rider's file that can't be read wasn't told which: \
         {said:?}, {told:?}"
    );
    assert_eq!(
        decided(None),
        (None, String::new()),
        "a change that merges alone was told of a rider's file"
    );
    fs::remove_file(&half).unwrap();
    assert_eq!(
        begins(&root, 100),
        Vec::<String>::new(),
        "the train's log was told something of a run whose riders all read"
    );
    let (said, told) = decided(Some("it boards"));
    assert!(
        said.is_none() && told.contains("merges beside"),
        "a change apart didn't merge beside a run whose riders all read: {said:?}, {told:?}"
    );
    // A mark that can't be written is said too, as every change
    // then boards the run with no other word why.
    let mark = folder(&root).join("beside");
    fs::remove_file(&mark).unwrap();
    fs::create_dir(&mark).unwrap();
    let begun = begins(&root, 200).join("\n");
    assert!(
        begun.contains("couldn't say that a change may merge beside its run"),
        "the train's log wasn't told that its mark couldn't be written: {begun:?}"
    );
    for folder in [repo, root] {
        fs::remove_dir_all(folder).unwrap();
    }
}

// The file that closes a run for good was the train's own leaving:
// a boarding writes its rider's file in place, so a write a full
// disk stopped left it there empty, and where that head never asked
// again nothing wrote it whole. Every clear run from then on took no
// change beside it. So a boarding that can't write takes away what
// it left, which needs no room on a full disk, as a fall does with
// a reason it couldn't write whole. No case can fill a disk: here
// the rider's file stands empty and read-only where the boarding
// writes, so its write fails with the file there.
#[test]
fn a_boarding_that_cant_write_leaves_no_file_to_close_a_run() {
    let root = root("beside-unread-boarding");
    let head = "a".repeat(40);
    let file = folder(&root).join(format!("riders/{head}.json"));
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "").unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o444)).unwrap();
    let rider = Rider {
        head,
        branch: "its-branch".to_owned(),
        at: 100,
        shares: false,
        tell: None,
    };
    let boarded = board(&root, &rider);
    let unread = riders_read(&root).1;
    assert!(
        boarded.is_err() && unread.is_empty() && !file.exists(),
        "a boarding whose write failed was taken as written, or left its rider's file \
         behind to close every run: {boarded:?}, unread {unread:?}"
    );
    fs::remove_dir_all(&root).unwrap();
}
