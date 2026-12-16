//! The walk of a disk's classes over this machine's own folders, where
//! only a real folder's opening and listing can say what holds.

use disk_guard::config::Class;
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// A class of the one root `root`.
fn class(root: &Path) -> Class {
    Class {
        roots: vec![root.to_owned()],
        ..Class::default()
    }
}

/// The folder `path` held open, as whoever asks for a count holds the
/// disk it asked about.
fn opened(path: &Path) -> std::os::fd::OwnedFd {
    fs::File::open(path).unwrap().into()
}

/// A file a byte over 64 KiB at `path`, written out: it takes a whole
/// block for that byte, so what it takes of the disk isn't its length.
fn filled(path: &Path) {
    let mut file = fs::File::create(path).unwrap();
    file.write_all(&vec![7; (1 << 16) + 1]).unwrap();
    file.sync_all().unwrap();
}

/// A state folder of a count's own to hold its disk under.
fn state() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

/// Whether `error` is a walk's refusal of a disk no class has a root
/// on, and no other failure.
fn refuses_a_disk_of_no_root(error: &std::io::Error) -> bool {
    error.kind() == std::io::ErrorKind::Unsupported
        && error.to_string().contains("no class declares a root")
}

#[test]
fn this_machine_s_walk_counts_a_file_s_second_name_once() {
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    let (first, second) = (dir.join("a"), dir.join("b"));
    fs::create_dir_all(first.join("inner")).unwrap();
    fs::create_dir(&second).unwrap();
    filled(&first.join("inner/file"));
    filled(&second.join("own"));
    fs::hard_link(first.join("inner/file"), second.join("name")).unwrap();
    // A second file of two names: told from the first by its number.
    fs::hard_link(second.join("own"), second.join("own-too")).unwrap();
    let classes = BTreeMap::from([
        ("a".to_owned(), class(&first)),
        ("b".to_owned(), class(&second)),
    ]);
    let counted = disk_guard::walked::disk(
        &opened(&dir),
        &dir,
        &classes,
        &[],
        state().path(),
        "this case",
        &|| false,
    );
    let counted = counted.unwrap().unwrap();
    assert_eq!(
        counted.walked_of.as_deref(),
        Some(dir.as_path()),
        "the count doesn't keep the path it was asked of, to be found again by"
    );
    let took = |path: &Path| fs::metadata(path).unwrap().blocks() * 512;
    let (whole, own) = (took(&first.join("inner/file")), took(&second.join("own")));
    let held: Vec<_> = counted
        .classes
        .iter()
        .map(|class| (class.name.as_str(), class.own))
        .collect();
    assert!(whole > 1 << 16, "the file takes {whole} bytes of the disk");
    assert_eq!(
        (held, counted.runs, counted.subvolumes, counted.read),
        (vec![("a", whole), ("b", own)], 2, 2, 2),
        "a file wasn't laid what it takes of the disk, to the class whose root it \
         lies beneath; or a second name was counted again, or taken for another \
         file's: {:?}",
        counted.notes
    );
}

// A Linux machine's stat says nothing of which files share bytes, which
// the count's first note owns up to, and a root on a filesystem of its
// own, as /proc is on any machine, is no part of another disk's count.
#[cfg(target_os = "linux")]
#[test]
fn this_machine_s_walk_says_what_a_stat_can_t_and_leaves_another_disk_s_root() {
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    filled(&dir.join("file"));
    let elsewhere = Path::new("/proc/sys/vm");
    let classes = BTreeMap::from([
        ("here".to_owned(), class(&dir)),
        ("never".to_owned(), class(&elsewhere.join("never/made"))),
        ("proc".to_owned(), class(elsewhere)),
    ]);
    let counted = disk_guard::walked::disk(
        &opened(&dir),
        &dir,
        &classes,
        &[],
        state().path(),
        "this case",
        &|| false,
    );
    let counted = counted.unwrap().unwrap();
    let named: Vec<_> = counted
        .classes
        .iter()
        .map(|class| class.name.as_str())
        .collect();
    let owned = counted
        .notes
        .first()
        .is_some_and(|note| note.contains("where the filesystem lets two files share bytes"));
    assert_eq!(
        (
            named,
            counted.subvolumes,
            counted.read,
            owned,
            counted.notes.len()
        ),
        (vec!["here"], 1, 1, true, 1),
        "a root on another filesystem, there or never made, was counted, given or \
         said; or the count didn't say that files sharing bytes are counted in each: {:?}",
        counted.notes
    );
    let other = BTreeMap::from([("here".to_owned(), class(&dir))]);
    let asked = opened(elsewhere);
    let counted = disk_guard::walked::disk(
        &asked,
        elsewhere,
        &other,
        &[],
        state().path(),
        "this case",
        &|| false,
    );
    assert!(
        counted.as_ref().is_err_and(refuses_a_disk_of_no_root),
        "a disk no class has a root on was counted: {counted:?}"
    );
}

// What keeps a walk run as root inside its roots: no link is gone
// through, on the way to a root or beneath one, which only a real
// folder's opening shows.
#[test]
fn this_machine_s_walk_goes_through_no_link() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    let (real, outside) = (dir.join("real"), dir.join("outside"));
    fs::create_dir_all(real.join("inner")).unwrap();
    fs::create_dir(&outside).unwrap();
    filled(&real.join("file"));
    filled(&outside.join("large"));
    symlink(&outside, real.join("aside")).unwrap();
    symlink(outside.join("large"), real.join("to-large")).unwrap();
    symlink(&real, dir.join("link")).unwrap();
    let classes = BTreeMap::from([
        ("linked".to_owned(), class(&dir.join("link"))),
        ("past".to_owned(), class(&dir.join("link/inner"))),
        ("real".to_owned(), class(&real)),
    ]);
    let counted = disk_guard::walked::disk(
        &opened(&dir),
        &dir,
        &classes,
        &[],
        state().path(),
        "this case",
        &|| false,
    );
    let counted = counted.unwrap().unwrap();
    let whole = fs::metadata(real.join("file")).unwrap().blocks() * 512;
    let held: Vec<_> = counted
        .classes
        .iter()
        .map(|class| (class.name.as_str(), class.own))
        .collect();
    let linked = "it is a link or reached through one";
    let said = counted.notes.iter().filter(|note| note.contains(linked));
    assert_eq!(
        (
            held,
            said.count(),
            counted.notes.len(),
            counted.subvolumes,
            counted.read
        ),
        // What a walk says of itself, then each root and each class left out.
        (vec![("real", whole)], 2, 1 + 2 + 2, 3, 1),
        "a root that is a link, or lies past one, was walked or wasn't said as \
         one; or a link beneath a root, to a folder or a file, was gone through \
         or said as something unread: {:?}",
        counted.notes
    );
    let none = BTreeMap::new();
    let classless = disk_guard::walked::disk(
        &opened(&dir),
        &dir,
        &none,
        &[],
        state().path(),
        "this case",
        &|| false,
    );
    assert!(
        classless.as_ref().is_err_and(refuses_a_disk_of_no_root),
        "a disk no class has a root on was counted: {classless:?}"
    );
}

// What keeps the disk asked about and the disk walked one: whoever
// asks holds the folder open, says of that handle what kind of disk it
// is, and the count is of the handle's disk. A name asked a second time
// could say another disk by then, as where a folder on the way to it
// was aimed elsewhere between the two.
#[test]
fn this_machine_s_walk_counts_the_disk_it_was_handed_whatever_the_name_says_since() {
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    filled(&dir.join("file"));
    let classes = BTreeMap::from([("here".to_owned(), class(&dir))]);
    let (asked, named) = (opened(&dir), Path::new("/dev"));
    let counted = disk_guard::walked::disk(
        &asked,
        named,
        &classes,
        &[],
        state().path(),
        "this case",
        &|| false,
    );
    let here = disk_guard::pool::pool(&dir).unwrap();
    assert_ne!(
        disk_guard::pool::pool(named).ok(),
        Some(here),
        "the case's folder is on the disk /dev is, so the name says no other disk"
    );
    assert_eq!(
        counted
            .map(|counted| counted.map(|counted| (counted.disk, counted.subvolumes)))
            .ok(),
        Some(Some((here, 1))),
        "the walk counted the disk its name says, where no class has a root"
    );
}

#[test]
fn this_machine_s_walk_stands_aside_while_another_count_holds_its_disk() {
    use disk_guard::counting::said::{Answer, answer};
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    fs::create_dir(dir.join("a")).unwrap();
    filled(&dir.join("a/file"));
    let classes = BTreeMap::from([("a".to_owned(), class(&dir.join("a")))]);
    let state = state();
    let count = || {
        let asked = opened(&dir);
        disk_guard::walked::disk(
            &asked,
            &dir,
            &classes,
            &[],
            state.path(),
            "this case",
            &|| false,
        )
    };
    let first = count().unwrap().unwrap();
    // The lock that count left, held as a count under way holds it.
    let folder = state.path().join(format!("account/{:016x}", first.disk));
    let lock = fs::File::open(folder.join("lock")).unwrap();
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive).unwrap();
    let second = count().unwrap_err();
    assert_eq!(
        answer(&second),
        Some(Answer::UnderWay),
        "a walk of a disk another count holds wasn't answered as one under way: {second}"
    );
    drop(lock);
    let third = count();
    assert!(
        matches!(third, Ok(Some(_))),
        "a walk didn't count its disk once the other count let it go: {third:?}"
    );
}
