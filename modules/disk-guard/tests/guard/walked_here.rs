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

/// A count by this case of the disk held as `on`, asked of `path`,
/// its disk held beneath a state folder of the count's own.
fn walked(
    on: &std::os::fd::OwnedFd,
    path: &Path,
    classes: &BTreeMap<String, Class>,
) -> std::io::Result<Option<disk_guard::accounting::Counted>> {
    let state = tempfile::tempdir().unwrap();
    let never: (&dyn Fn() -> bool, &dyn Fn() -> bool) = (&|| false, &|| false);
    disk_guard::walked::disk(on, path, classes, &[], state.path(), "this case", never)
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
    let counted = walked(&opened(&dir), &dir, &classes);
    let counted = counted.unwrap().unwrap();
    // Kept under the topmost folder above the path asked of that is
    // still on its disk, which any account reaches: a root may lie in
    // a folder only its owner opens.
    let of = counted.walked_of.as_deref().unwrap();
    let pool = |path: &Path| disk_guard::pool::pool(path).unwrap();
    let above = of.parent().map(pool);
    assert_eq!(
        (dir.starts_with(of), pool(of), above == Some(counted.disk)),
        (true, counted.disk, false),
        "the count isn't kept under a folder above the path it was asked of, on its \
         disk, with none above that on it too: {}",
        of.display()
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
    assert!(counted.whole, "and it met all it was asked of");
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
    let counted = walked(&opened(&dir), &dir, &classes);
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
    let counted = walked(&asked, elsewhere, &other);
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
    let counted = walked(&opened(&dir), &dir, &classes);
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
    assert!(
        !counted.whole,
        "with two roots unread it met less than asked"
    );
    let none = BTreeMap::new();
    let classless = walked(&opened(&dir), &dir, &none);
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
    let counted = walked(&asked, named, &classes);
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
fn this_machine_s_walk_holds_its_disk_while_it_walks_and_no_longer() {
    use disk_guard::counting::said::{Answer, answer};
    use std::cell::{Cell, RefCell};
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    fs::create_dir(dir.join("a")).unwrap();
    filled(&dir.join("a/file"));
    let classes = BTreeMap::from([("a".to_owned(), class(&dir.join("a")))]);
    let state = tempfile::tempdir().unwrap();
    let count = |stop: &dyn Fn() -> bool| {
        let (asked, state) = (opened(&dir), state.path());
        let asks: (&dyn Fn() -> bool, &dyn Fn() -> bool) = (stop, &|| false);
        disk_guard::walked::disk(&asked, &dir, &classes, &[], state, "this case", asks)
    };
    // A walk is asked whether to stop at each folder it walks, so a
    // count asked from there is asked while the first one walks.
    let walked = Cell::new(false);
    let beside = RefCell::new(None);
    let first = count(&|| {
        beside.borrow_mut().get_or_insert_with(|| {
            count(&|| {
                walked.set(true);
                false
            })
        });
        false
    });
    let beside = beside.into_inner().expect("a walk asks whether to stop");
    assert_eq!(
        (beside.as_ref().err().and_then(answer), walked.get()),
        (Some(Answer::UnderWay), false),
        "a count asked while a walk of its disk ran wasn't answered as one under way, or \
         walked before it was answered: {beside:?}"
    );
    assert!(
        matches!(first, Ok(Some(_))),
        "the walk another count was asked beside didn't count its disk: {first:?}"
    );
    let after = count(&|| false);
    assert!(
        matches!(after, Ok(Some(_))),
        "a walk didn't count its disk once the count before it had ended: {after:?}"
    );
}

#[test]
fn a_count_lets_its_disk_go_though_a_command_begun_meanwhile_holds_its_files() {
    let state = tempfile::tempdir().unwrap();
    let account = state.path().join("account");
    let held = disk_guard::counting::alone(&account, 7).unwrap();
    // As a command the guard starts stands between its beginning and
    // its becoming its program: with a copy of every file open then.
    let copies = super::locks::Forked::now();
    drop(held);
    let again = disk_guard::counting::alone(&account, 7);
    drop(copies);
    assert!(
        again.is_ok(),
        "a disk a count had let go was still held, by the copy of its lock a command \
         begun meanwhile holds: {:?}",
        again.err()
    );
}

// Told to end as its walk begins, the first root already listed: on
// this machine's own folders, where an open refused must leave the
// walk going over what it holds.
#[test]
fn this_machine_s_walk_told_to_end_keeps_what_it_read_and_says_why_it_isnt_whole() {
    use std::cell::Cell;
    let dir = tempfile::tempdir().unwrap();
    let dir = fs::canonicalize(dir.path()).unwrap();
    let (first, second) = (dir.join("a"), dir.join("b"));
    fs::create_dir_all(first.join("inner")).unwrap();
    fs::create_dir(&second).unwrap();
    filled(&first.join("top"));
    filled(&first.join("inner/file"));
    filled(&second.join("own"));
    let classes = BTreeMap::from([
        ("a".to_owned(), class(&first)),
        ("b".to_owned(), class(&second)),
    ]);
    let state = tempfile::tempdir().unwrap();
    // A walk asks whether to stop as it begins on a folder it has
    // listed: the first root's, here, and it is told to end from then.
    let told = Cell::new(false);
    let begun = || {
        told.set(true);
        false
    };
    let asks: (&dyn Fn() -> bool, &dyn Fn() -> bool) = (&begun, &|| told.get());
    let asked = opened(&dir);
    let counted =
        disk_guard::walked::disk(&asked, &dir, &classes, &[], state.path(), "this case", asks);
    let counted = counted.unwrap().expect("a walk told to end isn't stopped");
    let top = fs::metadata(first.join("top")).unwrap().blocks() * 512;
    let held: Vec<_> = counted
        .classes
        .iter()
        .map(|class| (class.name.as_str(), class.own))
        .collect();
    assert_eq!(
        (
            held,
            counted.subvolumes,
            counted.read,
            counted.whole,
            counted.ended
        ),
        (vec![("a", top)], 2, 1, false, true),
        "a walk told to end as it began on its first root didn't keep that root's own \
         file alone, or read a folder after, or is said whole, or isn't said ended: {:?}",
        counted.notes
    );
    let inner = first.join("inner");
    assert!(
        !counted
            .notes
            .iter()
            .any(|note| note.contains(inner.to_str().unwrap())),
        "a count told to end names a folder it stood at, which any account then reads: {:?}",
        counted.notes
    );
    assert_eq!(
        counted.notes.get(1).map(String::as_str),
        Some(disk_guard::walked::ENDED),
        "why it isn't whole isn't said before what went unread: {:?}",
        counted.notes
    );
    // The second root holds no folder, so a walk of it alone has read
    // all of it by the time it is told to end.
    let classes = BTreeMap::from([("b".to_owned(), class(&second))]);
    told.set(false);
    let whole =
        disk_guard::walked::disk(&asked, &dir, &classes, &[], state.path(), "this case", asks);
    let whole = whole.unwrap().unwrap();
    let says_ended = |notes: &[String]| notes.iter().any(|note| note == disk_guard::walked::ENDED);
    assert!(
        whole.whole && !whole.ended && !says_ended(&whole.notes),
        "a count that had read everything before it was told to end says it was \
         told to: {:?}",
        whole.notes
    );
    // Not whole for a reason of its own, a root that is a link, and
    // told to end with nothing left to read: no folder was refused.
    let link = dir.join("link");
    std::os::unix::fs::symlink(&second, &link).unwrap();
    let classes = BTreeMap::from([
        ("b".to_owned(), class(&second)),
        ("l".to_owned(), class(&link)),
    ]);
    told.set(false);
    let short =
        disk_guard::walked::disk(&asked, &dir, &classes, &[], state.path(), "this case", asks);
    let short = short.unwrap().unwrap();
    assert!(
        !short.whole && !short.ended && !says_ended(&short.notes),
        "a count short of a root that is a link, which had read the rest before it \
         was told to end, is said whole or says its end is why it isn't: {:?}",
        short.notes
    );
}

// A count by hand may be the first thing to need the machine's state
// folder, as on a Mac whose guard never started: made with the count's
// own folders it would be root's alone, and the count kept in it
// closed to every account that asks what the disk holds.
#[test]
fn a_count_that_makes_the_state_folder_leaves_it_any_account_s_to_pass_through() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let state = dir.path().join("state");
    let held = disk_guard::counting::alone(&state.join("account"), 7).unwrap();
    let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(
        (mode(&state), mode(&state.join("account"))),
        (0o711, 0o700),
        "the state folder a count made, and the folder of its own working files"
    );
    drop(held);
}
