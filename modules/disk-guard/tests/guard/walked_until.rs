//! A count told to end before it had read all it was asked of: what it
//! had read is kept and what it hadn't is said, where a walk stopped
//! says nothing.

use super::walked::{Made, WHO, classes, held, row};
use disk_guard::walked::{Entry, Folders, MOST, Most, Until, count};
use std::cell::Cell;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};

/// Why a folder is refused a count told to end.
const WHY: &str = "the count was told to end before it came to it";

/// The folders of `made`, whose count is told to end once the folder
/// `at` has been listed: by what the walk has read, as a signal comes
/// to a count part of the way through a disk. `late` says whether a
/// folder was opened after that.
struct Told<'a> {
    made: &'a Made,
    at: &'a Path,
    ended: Cell<bool>,
    late: Cell<bool>,
}

impl Folders for Told<'_> {
    type Folder = PathBuf;

    fn root(&self, path: &Path) -> io::Result<PathBuf> {
        self.made.root(path)
    }

    fn open(&self, parent: &PathBuf, name: &OsStr) -> io::Result<PathBuf> {
        if self.ended.get() {
            self.late.set(true);
        }
        self.made.open(parent, name)
    }

    fn device(&self, folder: &PathBuf) -> u64 {
        self.made.device(folder)
    }

    fn id(&self, folder: &PathBuf) -> u64 {
        self.made.id(folder)
    }

    fn disk(&self, folder: &PathBuf) -> io::Result<u64> {
        self.made.disk(folder)
    }

    fn list(&self, folder: &PathBuf, room: usize) -> io::Result<Vec<Entry>> {
        let listed = self.made.list(folder, room);
        if folder == self.at {
            self.ended.set(true);
        }
        listed
    }

    fn mounted(&self, parent: &PathBuf, name: &OsStr) -> io::Result<Option<u64>> {
        self.made.mounted(parent, name)
    }

    fn most(&self) -> Most {
        self.made.most()
    }
}

/// Two roots: the first holds files of its own, a folder holding a
/// file and a folder, and a second folder; the other holds one file.
fn made() -> Made {
    let mut made = Made::default();
    made.folder("/a", 1)
        .file("/a/f", 4)
        .folder("/a/b", 1)
        .file("/a/b/x", 8)
        .folder("/a/b/c", 1)
        .file("/a/b/c/deep", 100)
        .folder("/a/d", 1)
        .file("/a/d/y", 200)
        .file("/a/z", 16)
        .folder("/z", 1)
        .file("/z/q", 1_000);
    made
}

/// What a walk says of a class none of whose roots it read.
fn left_out(class: &str) -> String {
    format!(
        "{class} is left out, none of its roots read: what it holds is in what no class \
         counted"
    )
}

#[test]
fn a_walk_told_to_end_keeps_what_it_had_listed_and_says_what_it_was_refused() {
    let made = made();
    let told = Told {
        made: &made,
        at: Path::new("/a/b"),
        ended: Cell::new(false),
        late: Cell::new(false),
    };
    let declared = classes(&[("a", &["/a"], false), ("z", &["/z"], false)]);
    let ended = || told.ended.get();
    let walked = count(&Until::told(&told, &ended), &declared, &[], 1, WHO, &|| {
        false
    });
    let walked = walked.expect("a walk told to end isn't stopped");
    assert_eq!(
        (held(&walked), walked.roots, walked.read, walked.whole),
        (
            (
                // Its own files and the listed folder's: 4, 16 and 8.
                vec![row("a", 28, &[])],
                vec![
                    format!("z's root /z wasn't read by {WHO}: {WHY}"),
                    format!(
                        "2 of what lies beneath a's roots weren't come to by {WHO} \
                         before its count was told to end: it holds more than is said"
                    ),
                    left_out("z"),
                ]
            ),
            2,
            1,
            false
        ),
        "a walk told to end once it had listed a folder didn't keep the files of the \
         folders it had listed by then; or it opened or listed a folder after; or what \
         it was refused isn't said, by class as how many with no folder named and a \
         root by the name declared; or its count is said whole"
    );
    assert!(
        !told.late.get(),
        "a walk told to end opened a folder after, which reads the disk for a folder \
         it won't list"
    );
    // Every root read, and folders beneath one never come to.
    told.ended.set(false);
    let declared = classes(&[("a", &["/a"], false)]);
    let walked = count(&Until::told(&told, &ended), &declared, &[], 1, WHO, &|| {
        false
    });
    let walked = walked.unwrap();
    assert_eq!(
        (walked.roots, walked.read, walked.whole),
        (1, 1, false),
        "a walk that read each root, and was refused folders beneath one, says its \
         count is whole"
    );
}

#[test]
fn a_walk_told_to_end_before_it_began_reads_no_root_and_says_each() {
    let made = made();
    let declared = classes(&[("a", &["/a"], false), ("z", &["/z"], false)]);
    let walked = count(
        &Until::told(&made, &|| true),
        &declared,
        &[],
        1,
        WHO,
        &|| false,
    );
    let walked = walked.expect("a walk told to end isn't stopped");
    assert_eq!(
        (held(&walked), walked.roots, walked.read, walked.whole),
        (
            (
                vec![],
                vec![
                    format!("a's root /a wasn't read by {WHO}: {WHY}"),
                    format!("z's root /z wasn't read by {WHO}: {WHY}"),
                    left_out("a"),
                    left_out("z"),
                ]
            ),
            2,
            0,
            false
        ),
        "a walk told to end before its first root listed one, or said a class it \
         never read as holding nothing, or its count as whole"
    );
}

// On a thread of its own: a signal held is held by the thread that
// asked, and one sent to that thread alone goes with it.
#[test]
fn a_command_that_holds_its_end_is_told_of_one_and_ended_by_none() {
    use disk_guard::commands::{end_waiting, hold_end};
    let asked = std::thread::spawn(|| {
        let before = end_waiting();
        hold_end().unwrap();
        // SAFETY: a signal to this thread alone, which holds it.
        let sent = unsafe { libc::pthread_kill(libc::pthread_self(), libc::SIGTERM) };
        (before, sent, end_waiting())
    });
    assert_eq!(
        asked.join().unwrap(),
        (false, 0, true),
        "a command told to end while it holds its end isn't told so when it asks, or \
         is told so of none"
    );
}

#[test]
fn a_walk_never_told_to_end_reads_as_one_nothing_could_tell() {
    let made = made();
    let declared = classes(&[("a", &["/a"], false), ("z", &["/z"], false)]);
    let plain = count(&made, &declared, &[], 1, WHO, &|| false).unwrap();
    let until = count(
        &Until::told(&made, &|| false),
        &declared,
        &[],
        1,
        WHO,
        &|| false,
    );
    let until = until.unwrap();
    assert_eq!(
        (held(&until), until.whole),
        (
            (vec![row("a", 328, &[]), row("z", 1_000, &[])], vec![]),
            true
        ),
        "a walk nothing told to end didn't read all it was asked of"
    );
    assert_eq!(
        held(&until),
        held(&plain),
        "and it reads as a walk nothing could tell to end"
    );
}

// What a walk asks of its folders beside opening and listing them:
// what is mounted on one, which a folder's own answer says where the
// trait's says nothing is known, and how much to keep in mind, here
// less than the folders it meets.
#[test]
fn a_walk_never_told_to_end_asks_its_folders_all_that_a_plain_walk_asks() {
    let mut bound = made();
    bound.mounted_on("/a/volume").mounted_on("/a/share");
    bound.over.insert("/a/volume".into(), Some(1));
    bound.over.insert("/a/share".into(), None);
    bound.keeping(Most { minded: 2, ..MOST });
    let declared = classes(&[("a", &["/a"], false), ("z", &["/z"], false)]);
    let plain = count(&bound, &declared, &[], 1, WHO, &|| false).unwrap();
    let until = count(
        &Until::told(&bound, &|| false),
        &declared,
        &[],
        1,
        WHO,
        &|| false,
    );
    let until = until.unwrap();
    let whole = count(&made(), &declared, &[], 1, WHO, &|| false).unwrap();
    assert_ne!(
        held(&plain),
        held(&whole),
        "the folders mounted on and the little kept in mind change nothing a walk says, \
         so this case would see no answer of theirs dropped"
    );
    assert_eq!(
        (held(&until), until.whole),
        (held(&plain), plain.whole),
        "a walk nothing told to end wasn't answered what is mounted on a folder, or \
         how much to keep in mind, as the folders it reads answer"
    );
}
