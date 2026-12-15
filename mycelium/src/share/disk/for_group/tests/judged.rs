//! One file an older build laid, judged where it stands with its
//! folder's mode given as a number, and what a walk says of what it
//! counted. No case here needs a folder that passes its group on,
//! so each judges on a system that refuses that bit, as a build's
//! sandbox does.

use std::fs;
use std::io::{self, Write as _};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use super::super::{Gave, Walked, gave};

/// The mode of a folder its group works in.
const WORKED: u32 = 0o2770;

/// The quest a walk's line names.
pub(super) const QUEST: &str = "QEST-20261013-4UHC5Q";

/// A file named `name` under `dir`, at `mode`.
pub(super) fn file_at(dir: &Path, name: &str, mode: u32) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, "words").expect("the file written");
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).expect("its mode set");
    path
}

/// The mode the file at `path` stands at, every bit of it, read by
/// its name and never through a link.
pub(super) fn mode_at(path: &Path) -> u32 {
    let held = fs::symlink_metadata(path).expect("the file read");
    held.permissions().mode() & 0o7777
}

/// What became of a file, in words a failed case shows.
fn became(found: &Gave) -> String {
    match found {
        Gave::Given => "given".to_owned(),
        Gave::Whole => "whole".to_owned(),
        Gave::NamedTwice => "named twice".to_owned(),
        Gave::Unopened(error) => format!("unopened: {error}"),
        Gave::Unchanged(error) => format!("unchanged: {error}"),
    }
}

/// What a walk that counted each of `found` says of the quest.
fn said_of(found: impl IntoIterator<Item = Gave>) -> Option<String> {
    let mut walked = Walked::default();
    for one in found {
        walked.count(one);
    }
    walked.said(QUEST)
}

/// The line of a walk that gave to `given` files, going on `rest`.
fn line(given: usize, rest: &str) -> String {
    format!(
        "{QUEST}: the folder's group is now given what the owner has on {given} of the \
         files laid here earlier{rest}"
    )
}

/// A refusal of the system's, in the words given.
fn refused(words: &str) -> io::Error {
    io::Error::other(words.to_owned())
}

/// Says on the standard error itself, which a test's run holds
/// nothing back of, that the case given, named as its build names
/// it, judged nothing, and `why`.
pub(super) fn judged_nothing<C: Fn() + Copy>(_case: C, why: &str) {
    let case = std::any::type_name::<C>();
    let mut aloud = io::stderr().lock();
    writeln!(aloud, "{case} judged nothing: {why}").expect("said aloud");
}

// A file that lacks what its folder's group is given is given it
// where it stands: its group gains what its owner has.
#[test]
fn a_file_that_lacks_its_groups_bits_is_given_them_where_it_stands() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = file_at(dir.path(), "note.md", 0o644);
    assert_eq!(
        became(&gave(&file, WORKED)),
        "given",
        "the file lacked its group's write and its account may change it"
    );
    assert_eq!(
        mode_at(&file),
        0o664,
        "its group has what its owner has, and nobody else gained"
    );
}

// The folder decides: in one that gives its group no write, or
// passes its group on to nothing, the same file lacks nothing.
#[test]
fn a_file_in_a_folder_its_group_doesnt_work_in_lacks_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = file_at(dir.path(), "note.md", 0o644);
    for folder in [0o755, 0o2750, 0o770] {
        assert_eq!(
            became(&gave(&file, folder)),
            "whole",
            "a folder at {folder:o} is not one its group works in"
        );
    }
    assert_eq!(mode_at(&file), 0o644, "its mode is as it stood");
}

// A file that lacks nothing is judged by its name and never opened:
// one whose mode lets nobody read it is whole, not one that
// couldn't be opened, whatever account asks.
#[test]
fn a_file_that_lacks_nothing_is_whole_though_nobody_may_open_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = file_at(dir.path(), "note.md", 0o000);
    assert_eq!(
        became(&gave(&file, WORKED)),
        "whole",
        "a file that gives its owner nothing lacks nothing, so it is never opened"
    );
    assert_eq!(mode_at(&file), 0o000, "its mode is as it stood");
}

// A mode changed by one name is changed under every other, wherever
// those are, so a file with a second name is left and named so.
#[test]
fn a_file_with_a_second_name_is_left_and_said_so() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = file_at(dir.path(), "note.md", 0o644);
    let second = dir.path().join("second.md");
    fs::hard_link(&file, &second).expect("a second name for the file");
    assert_eq!(
        became(&gave(&file, WORKED)),
        "named twice",
        "the file lacks its group's write and has two names"
    );
    assert_eq!(
        [mode_at(&file), mode_at(&second)],
        [0o644, 0o644],
        "its mode is as it stood under both names"
    );
}

// A file that lacks it and that this account may not open is left,
// with the system's own error. An account that opens any file,
// as root does, can't judge this.
#[test]
fn a_file_its_account_may_not_open_is_left_with_the_systems_error() {
    let case = a_file_its_account_may_not_open_is_left_with_the_systems_error;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = file_at(dir.path(), "note.md", 0o200);
    let Err(denied) = fs::File::open(&file) else {
        let why = "this account opens a file whose mode gives it no read";
        judged_nothing(case, why);
        return;
    };
    assert_eq!(
        became(&gave(&file, WORKED)),
        format!("unopened: {denied}"),
        "the file lacks its group's write and can't be opened"
    );
    assert_eq!(mode_at(&file), 0o200, "its mode is as it stood");
}

// A name the system can't read a file by is no file gone: it is
// counted as one that couldn't be opened, with the system's error.
#[test]
fn a_name_the_system_cant_read_is_left_with_the_systems_error() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = dir.path().join("n".repeat(300));
    let unread = fs::symlink_metadata(&file).expect_err("no system reads a name so long");
    assert_ne!(
        unread.kind(),
        io::ErrorKind::NotFound,
        "the control: a name too long is refused, not found missing"
    );
    assert_eq!(
        became(&gave(&file, WORKED)),
        format!("unopened: {unread}"),
        "a name the system refuses is said with its error"
    );
}

// A file gone since the walk listed it has nothing to be given.
#[test]
fn a_file_that_is_gone_is_whole() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = dir.path().join("gone.md");
    assert_eq!(
        became(&gave(&file, WORKED)),
        "whole",
        "a file that is not there lacks nothing"
    );
}

// A link in a file's place gives nothing to what it points at: the
// name is judged without following it, and the open after refuses
// a link, so each guard stands behind the other.
#[test]
fn a_link_in_a_files_place_gives_nothing_to_what_it_points_at() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let elsewhere = tempfile::tempdir().expect("a folder elsewhere");
    let target = file_at(elsewhere.path(), "target.md", 0o644);
    let link = dir.path().join("note.md");
    std::os::unix::fs::symlink(&target, &link).expect("a link in the file's place");
    assert_eq!(
        became(&gave(&link, WORKED)),
        "whole",
        "a link is no plain file, whatever it points at"
    );
    assert_eq!(
        mode_at(&target),
        0o644,
        "the file the link points at is as it stood"
    );
}

// A walk that gave to some and left none says on how many, and
// nothing after.
#[test]
fn a_walk_that_left_none_says_only_how_many_it_gave() {
    assert_eq!(
        said_of([Gave::Given, Gave::Whole, Gave::Given]),
        Some(line(2, "")),
        "two files were given and one lacked nothing"
    );
}

// A walk that found nothing to do says nothing: none given, none
// left, and its last file reached.
#[test]
fn a_walk_that_found_nothing_to_do_says_nothing() {
    assert_eq!(said_of([]), None, "a walk over no file says nothing");
    assert_eq!(
        said_of([Gave::Whole, Gave::Whole]),
        None,
        "a walk over files that lack nothing says nothing"
    );
}

// Two reasons are said in one line, each with its own count, the
// second names first.
#[test]
fn two_reasons_files_were_left_are_said_in_one_line_each_with_its_count() {
    let found = [
        Gave::Unopened(refused("no read")),
        Gave::NamedTwice,
        Gave::Given,
        Gave::NamedTwice,
    ];
    let rest = ", and 3 that lack it are left as they were: 2 with a second name; 1 this \
                account could not open, the first because: no read; each is tried again \
                the next time a link first says the quest";
    assert_eq!(
        said_of(found),
        Some(line(1, rest)),
        "one was given, two have a second name and one couldn't be opened"
    );
}

// Of the files one reason left, the count is of them all and the
// error is the first one's alone: one line stays one line however
// many were refused.
#[test]
fn of_two_files_that_couldnt_be_opened_only_the_firsts_error_is_said() {
    let found = [
        Gave::Unopened(refused("the first refusal")),
        Gave::Unopened(refused("the second refusal")),
    ];
    let rest = ", and 2 that lack it are left as they were: 2 this account could not \
                open, the first because: the first refusal; each is tried again the next \
                time a link first says the quest";
    assert_eq!(
        said_of(found),
        Some(line(0, rest)),
        "two couldn't be opened, and the line holds the first's error alone"
    );
}

// A file opened whose mode then couldn't be changed is said apart
// from one that couldn't be opened, each with its first error.
#[test]
fn a_mode_that_couldnt_be_changed_is_said_apart_from_a_file_unopened() {
    let found = [
        Gave::Unchanged(refused("no change")),
        Gave::Unopened(refused("no read")),
    ];
    let rest = ", and 2 that lack it are left as they were: 1 this account could not \
                open, the first because: no read; 1 this account could not change, the \
                first because: no change; each is tried again the next time a link \
                first says the quest";
    assert_eq!(
        said_of(found),
        Some(line(0, rest)),
        "one couldn't be opened and one couldn't be changed"
    );
}

// A walk that ended before its last file says so, though it gave
// and left nothing: more may lack it than it could count.
#[test]
fn a_walk_that_ended_early_says_so_though_it_gave_and_left_nothing() {
    let walked = Walked {
        cut: Some("no folder read".to_owned()),
        ..Walked::default()
    };
    let rest = "; the walk of its files ended early, so more may lack it: no folder read";
    assert_eq!(
        walked.said(QUEST),
        Some(line(0, rest)),
        "the walk ended early with nothing given or left"
    );
}

// What a walk that ended early gave and left until then is said
// before its ending, so nothing it did is lost to the error.
#[test]
fn a_walk_that_ended_early_says_first_what_it_gave_and_left() {
    let mut walked = Walked {
        cut: Some("no folder read".to_owned()),
        ..Walked::default()
    };
    walked.count(Gave::Given);
    walked.count(Gave::NamedTwice);
    let rest = ", and 1 that lack it are left as they were: 1 with a second name; each is \
                tried again the next time a link first says the quest; the walk of its \
                files ended early, so more may lack it: no folder read";
    assert_eq!(
        walked.said(QUEST),
        Some(line(1, rest)),
        "one was given and one left before the walk ended early"
    );
}

// The bits above who may read, write and run a file stay as they
// stood: giving its group what its owner has takes none of them
// away. A system that keeps no such bit on a file can't judge this.
#[test]
fn a_file_given_its_groups_bits_keeps_the_bits_above_them() {
    let case = a_file_given_its_groups_bits_keeps_the_bits_above_them;
    let dir = tempfile::tempdir().expect("a temporary folder");
    let file = file_at(dir.path(), "note.md", 0o1644);
    if mode_at(&file) != 0o1644 {
        judged_nothing(case, "this system keeps no sticky bit on a file");
        return;
    }
    assert_eq!(
        became(&gave(&file, WORKED)),
        "given",
        "the control: the file lacked its group's write"
    );
    assert_eq!(
        mode_at(&file),
        0o1664,
        "wanted the sticky bit kept through the change that gave its group write"
    );
}
