//! The tests that a build's file is read where its look found it:
//! the link, or a link among the build's folders, pointed anew
//! between the look and the read is not followed anew. Each case
//! moves the way itself, at that step and by no clock, so a file
//! read by the path it was told fails its case at every run, and
//! each asks after that the way did move.

use std::path::Path;
use std::time::Duration;

use super::super::super::BuiltFrom;
use super::super::super::built_from::{Looked, stands_at};
use super::{COMMIT, OTHER, laid, linked, pointed_at, profile};

/// The commit a measure says its sessions start under where its
/// link is `link`, `moves` run once the look has found the build's
/// file and before that file is read. The reading is waited for
/// half a minute, so a busy machine reds no case; one that says
/// nothing fails here, in words of its own, since no case here asks
/// for a reading that says none.
fn read_after(link: &Path, moves: impl FnOnce() + Send + 'static) -> String {
    let look = move |link: &Path| {
        Looked::at_by(link, |link| {
            let found = stands_at(link);
            moves();
            found
        })
    };
    let read = BuiltFrom::starts_under_by(link, Duration::from_secs(30), look);
    let read = read.expect(
        "a reading done and a commit read: none is, where the case's own move failed, no \
         thread could be begun for the reading, it wasn't done within half a minute, or it \
         said nothing of its build",
    );
    read.commit
}

// A link pointed at another build once the look has found its
// build's file says the commit of the build that was looked at:
// the place found is read, and the link is not followed again.
// What a measure says then is that commit beside the time of the
// link as it stands after, the later one's: a word read across
// the two, which the next measure mends. No assert here asks the
// time; the reading begun after shows the commit mended.
#[test]
fn a_link_pointed_anew_between_the_look_and_the_read_says_the_build_looked_at() {
    let home = tempfile::tempdir().expect("a folder");
    pointed_at(home.path(), "build", Some(COMMIT));
    let link = profile(home.path());
    let under = home.path().to_owned();
    let says = read_after(&link, move || {
        pointed_at(&under, "later", Some(OTHER));
    });
    assert_eq!(
        says, COMMIT,
        "the build its look found is the one read, though the link names another by then"
    );
    assert_eq!(
        read_after(&link, || ()),
        OTHER,
        "and the link was pointed anew, as a reading begun after says"
    );
}

// A link among a build's folders pointed at another of them once
// the look has found the build's file is not followed anew either:
// the file read is the one the look's own walk ended at. This case
// alone tells the real place from the walk's own path to it: where
// no link lies among a build's folders the two are one path.
#[test]
fn a_link_in_the_build_pointed_anew_between_the_look_and_the_read_is_not_followed_again() {
    let home = tempfile::tempdir().expect("a folder");
    let build = home.path().join("build");
    for (folder, commit) in [("first", COMMIT), ("second", OTHER)] {
        let says = build.join(folder).join("agentic-harness");
        laid(&says);
        std::fs::write(says.join("commit"), commit).expect("the file that names a commit");
    }
    let share = build.join("share");
    linked(Path::new("first"), &share);
    let link = profile(home.path());
    linked(&build, &link);
    let says = read_after(&link, move || {
        std::fs::remove_file(&share).expect("the link in the build let go");
        linked(Path::new("second"), &share);
    });
    assert_eq!(
        says, COMMIT,
        "the file its look's walk ended at is the one read, though the way leads to another by then"
    );
    assert_eq!(
        read_after(&link, || ()),
        OTHER,
        "and the link in the build was pointed anew, as a reading begun after says"
    );
}
