//! The tests that a build's file is read where its look found it,
//! and of what that holds and what it doesn't. Held: the link, or
//! a link among the build's folders, pointed anew between the look
//! and the read is not followed anew. Not held: a plain folder of
//! the place found, or the file itself, changed for a link in that
//! while is followed, since the read opens that place by its name.
//! Each case moves the way itself, at that step and by no clock,
//! and asks after that the way did move, so a file read by the
//! path it was told fails each case of what is held at every run.

use std::path::Path;
use std::time::Duration;

use super::super::super::BuiltFrom;
use super::super::super::built_from::Looked;
use super::{COMMIT, FILE, OTHER, SO, laid, linked, pointed_at, profile};

/// The commit a measure says its sessions start under where its
/// link is `link`, `moves` run once the look has found the build's
/// file and before that file is read. The reading is waited for
/// half a minute, so a busy machine reds no case; one that says
/// nothing fails here, in words of its own, since no case here asks
/// for a reading that says none.
fn read_after(link: &Path, moves: impl FnOnce() + Send + 'static) -> String {
    let look = move |link: &Path| Looked::at_by(link, moves);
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

// A plain folder of the place a look found, or the file itself,
// changed for a link once the look has found the build's file, is
// followed: the read opens that place by its name, and a link laid
// on a folder of that name, or on the file's own, leads it out of
// the build. This is the side a look doesn't hold, as the crate's
// page of the socket says of `starts_under`: whoever can change a
// folder of a build can lay a file of their own in it, and what
// the read is led to elsewhere is said only where it holds forty
// of 0-9 and a-f alone. The look after finds the way leaves the
// build, tells the log so and says nothing.
#[test]
fn a_folder_or_the_file_of_the_place_found_changed_for_a_link_before_the_read_is_followed() {
    for part in ["share", FILE] {
        let home = tempfile::tempdir().expect("a folder");
        let build = pointed_at(home.path(), "build", Some(COMMIT));
        let elsewhere = home.path().join("elsewhere");
        laid(&elsewhere.join("agentic-harness"));
        let other = elsewhere.join("agentic-harness/commit");
        std::fs::write(&other, OTHER).expect("the file that names a commit");
        let link = profile(home.path());
        let moved = build.join(part);
        let leads = if part == FILE {
            other.clone()
        } else {
            elsewhere
        };
        let says = read_after(&link, move || {
            std::fs::rename(&moved, moved.with_file_name("aside")).expect("it is moved aside");
            linked(&leads, &moved);
        });
        assert_eq!(
            says, OTHER,
            "the place its look found is opened by its name, so a link laid on its {part} is \
             followed to the file it leads to"
        );
        assert_eq!(
            BuiltFrom::starts_under_by(&link, Duration::from_secs(30), Looked::at),
            None,
            "and a reading begun after the link was laid on its {part} says nothing"
        );
        let out = other.canonicalize().expect("where the way ends");
        let told = format!(
            "{} is reached by a link that leads out of its build, to {}, {SO}",
            link.join(FILE).display(),
            out.display()
        );
        assert_eq!(
            crate::lines::said_holding(&home.path().display().to_string()),
            [told],
            "since its look finds the way leaves the build, as the log is told, for its {part}"
        );
    }
}
