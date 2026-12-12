//! The rule that reads three looks at a folder, `another_file`,
//! asked by itself with looks these cases make up, each a stamp
//! of a file they lay, no file, or a failed look: one for the
//! look at the name before, one for the look at the session's
//! own name, and one for the look at the name after.
//!
//! Not run here: the three looks a store itself takes, which
//! `misnamed.rs` runs on a folder that stands still and
//! `symlinked.rs` with a symbolic link at the session's own name;
//! a look taken through a folder, each stamp here being taken by
//! path; stamps of two folders; and a stamp that counts no link,
//! whose cases sit in `folder.rs`'s own tests, where a count can
//! be set by hand.

use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::store::folder::{Stamp, stamp_at};
use crate::store::folders::another_file;

/// A look as a case hands it to the rule, asked anew each time.
type Look<'a> = &'a dyn Fn() -> io::Result<Option<Stamp>>;

/// The stamp of the plain file `name` in `dir`, taken by path.
fn look(dir: &Path, name: &str) -> Stamp {
    (stamp_at(&dir.join(name)).expect("looked at")).expect("there")
}

/// A folder holding the plain files `own.json` and `other.json`,
/// and the stamp of each.
fn two_files() -> (tempfile::TempDir, Stamp, Stamp) {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let laid = |name: &str| {
        fs::write(dir.path().join(name), name).expect("laid");
        let stamp = look(dir.path(), name);
        assert!(
            stamp.same_file(&stamp),
            "a plain file is one entry with itself, or every case here is off: {stamp:?}"
        );
        stamp
    };
    let (own, other) = (laid("own.json"), laid("other.json"));
    (dir, own, other)
}

/// A failed look, made up.
fn failed() -> io::Result<Option<Stamp>> {
    Err(io::Error::other("a made-up failure"))
}

/// A failed look that is not made up: a stamp asked by path of a
/// symbolic link laid in `dir`, which is refused.
fn at_a_symlink(dir: &Path) -> io::Result<Option<Stamp>> {
    let link = dir.join("link.json");
    if fs::symlink_metadata(&link).is_err() {
        std::os::unix::fs::symlink("own.json", &link).expect("a symbolic link laid");
    }
    let refused = stamp_at(&link);
    assert!(
        refused.is_err(),
        "a symbolic link's look was not refused: {refused:?}"
    );
    refused
}

#[test]
fn a_file_is_its_sessions_own_by_the_look_before_or_the_look_after() {
    let (_dir, own, other) = two_files();
    for (first, again, another, what) in [
        (own, own, false, "the very file at both looks"),
        (own, other, false, "at the look before alone"),
        (other, own, false, "at the look after alone"),
        (other, other, true, "another file at both"),
    ] {
        assert_eq!(
            another_file(Ok(Some(first)), Ok(Some(own)), Ok(Some(again))),
            another,
            "{what}"
        );
    }
}

#[test]
fn no_file_at_a_look_at_the_name_leaves_the_other_look_to_answer() {
    let (_dir, own, other) = two_files();

    assert!(
        !another_file(Ok(None), Ok(Some(own)), Ok(Some(own))),
        "none before, the session's own after"
    );
    assert!(
        !another_file(Ok(Some(own)), Ok(Some(own)), Ok(None)),
        "the session's own before, none after"
    );
    assert!(
        another_file(Ok(None), Ok(Some(own)), Ok(Some(other))),
        "none before, another file after"
    );
    assert!(
        another_file(Ok(Some(other)), Ok(Some(own)), Ok(None)),
        "another file before, none after"
    );
    assert!(
        another_file(Ok(None), Ok(Some(own)), Ok(None)),
        "none at either"
    );
}

#[test]
fn a_failed_look_at_the_name_leaves_the_other_look_to_answer() {
    let (dir, own, other) = two_files();
    let refused = || at_a_symlink(dir.path());
    let kinds: [(&str, Look<'_>); 2] = [("made up", &failed), ("at a symbolic link", &refused)];

    for (kind, fails) in kinds {
        assert!(
            another_file(fails(), Ok(Some(own)), fails()),
            "{kind}, at both looks at the name"
        );
        assert!(
            !another_file(fails(), Ok(Some(own)), Ok(Some(own))),
            "{kind}, before: the session's own after"
        );
        assert!(
            !another_file(Ok(Some(own)), Ok(Some(own)), fails()),
            "{kind}, after: the session's own before"
        );
        assert!(
            another_file(fails(), Ok(Some(own)), Ok(Some(other))),
            "{kind}, before: another file after"
        );
        assert!(
            another_file(Ok(Some(other)), Ok(Some(own)), fails()),
            "{kind}, after: another file before"
        );
        assert!(
            another_file(fails(), Ok(Some(own)), Ok(None)),
            "{kind}, before: no file after"
        );
        assert!(
            another_file(Ok(None), Ok(Some(own)), fails()),
            "{kind}, after: no file before"
        );
    }
}

#[test]
fn no_file_or_a_failed_look_at_the_sessions_own_name_is_another_file() {
    let (dir, own, other) = two_files();
    let refused = || at_a_symlink(dir.path());
    let none = || Ok(None);
    let at_own: [(&str, Look<'_>); 3] = [
        ("no file", &none),
        ("a made-up failure", &failed),
        ("a symbolic link", &refused),
    ];
    let the_own = || Ok(Some(own));
    let the_other = || Ok(Some(other));
    let at_name: [(&str, Look<'_>); 5] = [
        ("the file `own.json`", &the_own),
        ("another file", &the_other),
        ("no file", &none),
        ("a made-up failure", &failed),
        ("a symbolic link", &refused),
    ];

    for (there, own_look) in at_own {
        for (before, first) in at_name {
            for (after, again) in at_name {
                assert!(
                    another_file(first(), own_look(), again()),
                    "{there} at the session's own name, {before} before, {after} after"
                );
            }
        }
    }
}

#[test]
fn a_file_written_again_in_place_between_two_looks_is_still_its_sessions_own() {
    let (dir, own, _other) = two_files();
    let path = dir.path().join("own.json");
    fs::write(&path, "written again, and longer").expect("written again");
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).expect("its mode set");
    let later = look(dir.path(), "own.json");

    assert!(later != own, "the stamp moved");
    assert!(
        later.same_file(&own),
        "the later look, asked of the earlier"
    );
    assert!(
        own.same_file(&later),
        "the earlier look, asked of the later"
    );
    assert!(
        !another_file(Ok(Some(own)), Ok(Some(later)), Ok(None)),
        "written again after the look before"
    );
    assert!(
        !another_file(Ok(None), Ok(Some(own)), Ok(Some(later))),
        "written again after the look at the session's own name"
    );
}

/// A folder where `own.json` was given the second link
/// `linked.json`: the stamp of `own.json` from before, and its
/// stamp while the second link stands, which is the stamp of
/// `linked.json` too.
fn before_and_with_a_second_link() -> (tempfile::TempDir, Stamp, Stamp) {
    let (dir, before, _other) = two_files();
    fs::hard_link(dir.path().join("own.json"), dir.path().join("linked.json")).expect("linked");
    let with = look(dir.path(), "own.json");
    assert_eq!(
        with,
        look(dir.path(), "linked.json"),
        "one file gives one stamp under either of its links"
    );
    assert!(
        !with.same_file(&with),
        "the second link shows in the count, or the cases of it are off: {with:?}"
    );
    (dir, before, with)
}

#[test]
fn a_look_at_the_sessions_own_name_while_the_file_has_a_second_link_is_another_file() {
    let (_dir, before, with) = before_and_with_a_second_link();

    for (first, again, what) in [
        (with, with, "the same stamp at both looks at the name"),
        (before, with, "the stamp from before at the look before"),
        (with, before, "the stamp from before at the look after"),
        (
            before,
            before,
            "the stamp from before at both looks at the name",
        ),
    ] {
        assert!(
            another_file(Ok(Some(first)), Ok(Some(with)), Ok(Some(again))),
            "{what}"
        );
    }
}

#[test]
fn a_look_at_the_name_while_the_file_has_a_second_link_leaves_the_other_look_to_answer() {
    let (dir, before, with) = before_and_with_a_second_link();

    assert!(
        another_file(Ok(Some(with)), Ok(Some(before)), Ok(Some(with))),
        "at both looks at the name"
    );
    assert!(
        another_file(Ok(Some(with)), Ok(Some(before)), Ok(None)),
        "at the look before, with no file after"
    );
    assert!(
        another_file(Ok(None), Ok(Some(before)), Ok(Some(with))),
        "at the look after, with no file before"
    );

    // As the rule stands, with the other look taken while the file
    // had its one link: the session's own.
    assert!(
        !another_file(Ok(Some(before)), Ok(Some(before)), Ok(Some(with))),
        "at the look after, the other from before the second link"
    );
    fs::remove_file(dir.path().join("linked.json")).expect("the second link taken away");
    let after = look(dir.path(), "own.json");
    assert!(
        !another_file(Ok(Some(with)), Ok(Some(after)), Ok(Some(after))),
        "at the look before, the other from after the second link went"
    );
}
