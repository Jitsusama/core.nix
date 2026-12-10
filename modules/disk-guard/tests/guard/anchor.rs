use disk_guard::anchor::{Counted, Dir};
use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::Path;

const MIB: u64 = 1 << 20;

type Child = fn(&Dir, &Path) -> io::Result<Dir>;

/// Both ways of opening beneath: the kernel's own resolution, and the
/// one a component at a time that platforms without `openat2` use.
const BOTH: [(&str, Child); 2] = [("openat2", Dir::child), ("stepwise", Dir::child_stepwise)];

fn sandbox() -> crate::sandbox::Sandbox {
    crate::sandbox::Sandbox::new()
}

/// Bytes that won't compress or share extents, so the filesystem has to
/// allocate all of them.
fn noise(path: &Path, bytes: u64) {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let data: Vec<u8> = (0..bytes)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            crate::low_byte(state)
        })
        .collect();
    fs::write(path, data).unwrap();
}

#[test]
fn a_root_opens_real_directories_beneath_it() {
    let root = sandbox();
    fs::create_dir_all(root.path().join("a/b")).unwrap();
    let dir = Dir::open(root.path()).unwrap();
    for (how, child) in BOTH {
        assert!(child(&dir, Path::new("a/b")).is_ok(), "{how}");
        assert!(child(&dir, Path::new("./a/b/")).is_ok(), "{how}");
        assert!(child(&dir, Path::new("a/missing")).is_err(), "{how}");
    }
}

#[test]
fn the_empty_path_beneath_a_root_is_the_root() {
    let root = sandbox();
    fs::create_dir_all(root.path().join("a")).unwrap();
    let dir = Dir::open(root.path()).unwrap();
    for (how, child) in BOTH {
        let itself = child(&dir, Path::new("")).unwrap();
        assert!(child(&itself, Path::new("a")).is_ok(), "{how}");
    }
}

#[test]
fn nothing_beneath_a_root_is_reached_through_a_symlink() {
    let root = sandbox();
    let elsewhere = sandbox();
    fs::create_dir_all(elsewhere.path().join("b")).unwrap();
    symlink(elsewhere.path(), root.path().join("a")).unwrap();
    fs::create_dir_all(root.path().join("c")).unwrap();
    symlink(elsewhere.path(), root.path().join("c/d")).unwrap();
    let dir = Dir::open(root.path()).unwrap();
    for (how, child) in BOTH {
        assert!(child(&dir, Path::new("a")).is_err(), "{how}");
        assert!(child(&dir, Path::new("a/b")).is_err(), "{how}");
        assert!(child(&dir, Path::new("c/d/b")).is_err(), "{how}");
    }
}

#[test]
fn nothing_above_a_root_is_reached() {
    let root = sandbox();
    fs::create_dir_all(root.path().join("a")).unwrap();
    let dir = Dir::open(&root.path().join("a")).unwrap();
    for (how, child) in BOTH {
        assert!(child(&dir, Path::new("..")).is_err(), "{how}");
        assert!(child(&dir, Path::new("../a")).is_err(), "{how}");
        assert!(child(&dir, root.path()).is_err(), "{how}");
    }
}

#[test]
fn a_file_is_not_a_directory() {
    let root = sandbox();
    fs::write(root.path().join("f"), "x").unwrap();
    assert!(
        Dir::open(&root.path().join("f")).is_err(),
        "a file opened as a directory"
    );
    let dir = Dir::open(root.path()).unwrap();
    for (how, child) in BOTH {
        assert!(child(&dir, Path::new("f")).is_err(), "{how}");
    }
}

/// The work broker clones each tree as a subvolume, so a build the walk
/// finds in one has to be opened through it to be reclaimed. A read-only
/// snapshot can't be emptied, and the walk never offers what's in one.
#[test]
fn a_writable_subvolume_beneath_a_root_is_reached_and_a_read_only_one_isnt() {
    let root = sandbox();
    if !crate::pool::on_btrfs(root.path()) {
        eprintln!("skipped: {} isn't on Btrfs", root.path().display());
        return;
    }
    fs::create_dir_all(root.path().join("a")).unwrap();
    crate::pool::subvolume(&root.path().join("a"), "clone");
    crate::pool::subvolume(&root.path().join("a"), "frozen");
    fs::create_dir_all(root.path().join("a/clone/inside")).unwrap();
    fs::create_dir_all(root.path().join("a/frozen/inside")).unwrap();
    crate::pool::read_only(&root.path().join("a/frozen"), true);
    let dir = Dir::open(root.path()).unwrap();
    for (how, child) in BOTH {
        assert!(child(&dir, Path::new("a")).is_ok(), "{how}");
        assert!(child(&dir, Path::new("a/clone")).is_ok(), "{how}");
        assert!(child(&dir, Path::new("a/clone/inside")).is_ok(), "{how}");
        let inside = child(&dir, Path::new("a/clone")).and_then(|c| child(&c, Path::new("inside")));
        assert!(inside.is_ok(), "{how}: on from the subvolume itself");
        assert!(child(&dir, Path::new("a/frozen")).is_err(), "{how}");
        assert!(child(&dir, Path::new("a/frozen/inside")).is_err(), "{how}");
    }
    crate::pool::read_only(&root.path().join("a/frozen"), false);
}

#[test]
fn a_size_told_to_stop_ends_there() {
    let root = sandbox();
    for n in 0..30 {
        fs::create_dir_all(root.path().join(format!("t/{n}/deps"))).unwrap();
    }
    let asked = std::cell::Cell::new(0);
    let stop = crate::discover::stop_after(3, &asked);
    let sized = Dir::open(root.path())
        .unwrap()
        .size_until(&mut Counted::default(), &stop);
    let ended = sized.unwrap_err();
    assert_eq!(ended.kind(), io::ErrorKind::Interrupted);
    assert!(
        disk_guard::anchor::told_to_stop(&ended),
        "a walk told to stop didn't say that it was"
    );
    assert_eq!(asked.get(), 4, "it ends at the first ask that says stop");
}

// The kernel answers a call a signal cut into with the kind a walk told
// to stop ends with. Only the walk's own word is a stop: a measure that
// took the kernel's for one began again at every step and finished none.
#[test]
fn a_call_a_signal_interrupted_is_no_word_to_stop() {
    let interrupted = io::Error::from_raw_os_error(libc::EINTR);
    assert_eq!(interrupted.kind(), io::ErrorKind::Interrupted);
    assert!(
        !disk_guard::anchor::told_to_stop(&interrupted),
        "the kernel's interrupted call was read as a word to stop"
    );
    let worded = io::Error::new(io::ErrorKind::Interrupted, "interrupted system call");
    assert!(
        !disk_guard::anchor::told_to_stop(&worded),
        "another's interrupted error was read as a word to stop"
    );
    assert!(
        disk_guard::anchor::told_to_stop(&disk_guard::anchor::stopped()),
        "the walk's own word to stop wasn't read as one"
    );
}

#[test]
fn size_counts_what_is_allocated_beneath() {
    let root = sandbox();
    fs::create_dir_all(root.path().join("t/deps")).unwrap();
    noise(&root.path().join("t/deps/one"), MIB);
    noise(&root.path().join("t/two"), 2 * MIB);
    let size = Dir::open(root.path())
        .unwrap()
        .child(Path::new("t"))
        .unwrap()
        .size()
        .unwrap();
    assert!((3 * MIB..3 * MIB + 256 * 1024).contains(&size), "{size}");
}

/// A tree cloned with its builds inside shares their blocks, and they're
/// freed only once every tree holding them goes: measured together, what
/// they share counts once, for the first measured. A clone within one
/// directory counts once too.
#[test]
fn blocks_shared_between_directories_count_once_when_measured_together() {
    let root = sandbox();
    if !crate::pool::on_btrfs(root.path()) {
        eprintln!("skipped: {} isn't on Btrfs", root.path().display());
        return;
    }
    for dir in ["a", "b"] {
        fs::create_dir(root.path().join(dir)).unwrap();
    }
    noise(&root.path().join("a/lib"), 4 * MIB);
    crate::pool::clone_file(&root.path().join("a/lib"), &root.path().join("a/lib-again"));
    crate::pool::clone_file(&root.path().join("a/lib"), &root.path().join("b/lib"));
    noise(&root.path().join("b/own"), 2 * MIB);
    // An extent lies somewhere on the disk once its writes are flushed.
    for file in ["a/lib", "a/lib-again", "b/lib", "b/own"] {
        fs::File::open(root.path().join(file))
            .unwrap()
            .sync_all()
            .unwrap();
    }
    let dir = |name: &str| Dir::open(&root.path().join(name)).unwrap();
    let near = |size: u64, want: u64| (want..want + 256 * 1024).contains(&size);
    let alone = (dir("a").size().unwrap(), dir("b").size().unwrap());
    assert!(
        near(alone.0, 4 * MIB),
        "a clone in one directory counts once: {alone:?}"
    );
    assert!(
        near(alone.1, 6 * MIB),
        "alone, each holds all it shares: {alone:?}"
    );
    let mut counted = Counted::default();
    let together = (
        dir("a").size_counted(&mut counted).unwrap(),
        dir("b").size_counted(&mut counted).unwrap(),
    );
    assert!(near(together.0, 4 * MIB), "{together:?}");
    assert!(
        near(together.1, 2 * MIB),
        "b's clone was counted with a: {together:?}"
    );
}

/// What a directory holds, by name, sorted, with trash shown as one name.
fn listing(path: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .map(|name| {
            if name.starts_with(".disk-guard-trash-") {
                "trash".into()
            } else {
                name
            }
        })
        .collect();
    names.sort();
    names
}

fn target(root: &Path) -> std::path::PathBuf {
    let target = root.join("target");
    fs::create_dir_all(target.join("debug/deps")).unwrap();
    fs::create_dir_all(target.join("criterion/base")).unwrap();
    fs::write(target.join("debug/deps/libx.rlib"), "rlib").unwrap();
    fs::write(target.join("criterion/base/estimates.json"), "{}").unwrap();
    fs::write(target.join("CACHEDIR.TAG"), "tag").unwrap();
    target
}

#[test]
fn detaching_moves_all_but_what_is_kept_into_one_trash() {
    let root = sandbox();
    let target = target(root.path());
    let dir = Dir::open(&target).unwrap();
    let detached = dir.detach(&["criterion"]).unwrap();
    assert_eq!(listing(&target), ["criterion", "trash"]);
    let trash = target.join(detached.name());
    assert_eq!(listing(&trash), ["CACHEDIR.TAG", "debug"]);
}

#[test]
fn restoring_puts_everything_back_as_it_was() {
    let root = sandbox();
    let target = target(root.path());
    let dir = Dir::open(&target).unwrap();
    dir.detach(&["criterion"]).unwrap().restore().unwrap();
    assert_eq!(listing(&target), ["CACHEDIR.TAG", "criterion", "debug"]);
    assert_eq!(
        fs::read_to_string(target.join("debug/deps/libx.rlib")).unwrap(),
        "rlib"
    );
}

#[test]
fn emptying_removes_the_trash_and_nothing_it_points_at() {
    let root = sandbox();
    let elsewhere = sandbox();
    fs::write(elsewhere.path().join("precious"), "keep").unwrap();
    let target = target(root.path());
    symlink(elsewhere.path(), target.join("debug/away")).unwrap();
    symlink(elsewhere.path().join("precious"), target.join("debug/file")).unwrap();
    // Go's module cache makes its directories read-only.
    fs::create_dir_all(target.join("debug/locked/inner")).unwrap();
    fs::write(target.join("debug/locked/inner/f"), "x").unwrap();
    for path in ["debug/locked/inner", "debug/locked"] {
        fs::set_permissions(target.join(path), fs::Permissions::from_mode(0o555)).unwrap();
    }
    fs::create_dir_all(target.join("debug/shut/inner")).unwrap();
    fs::set_permissions(target.join("debug/shut"), fs::Permissions::from_mode(0o000)).unwrap();
    let dir = Dir::open(&target).unwrap();
    dir.detach(&["criterion"]).unwrap().empty().unwrap();
    assert_eq!(listing(&target), ["criterion"]);
    assert_eq!(
        fs::read_to_string(elsewhere.path().join("precious")).unwrap(),
        "keep"
    );
}

fn mode(path: &Path) -> u32 {
    fs::symlink_metadata(path).unwrap().permissions().mode() & 0o777
}

/// A target holding read-only and unreadable directories right at its top,
/// as a module cache's are, which a move into the trash has to change.
fn locked_down(root: &Path) -> std::path::PathBuf {
    let target = target(root);
    fs::create_dir_all(target.join("sealed/inner")).unwrap();
    fs::write(target.join("sealed/inner/f"), "x").unwrap();
    fs::set_permissions(target.join("sealed"), fs::Permissions::from_mode(0o555)).unwrap();
    fs::create_dir_all(target.join("shut")).unwrap();
    fs::set_permissions(target.join("shut"), fs::Permissions::from_mode(0o000)).unwrap();
    target
}

#[test]
fn read_only_directories_at_the_top_are_detached_and_emptied() {
    let root = sandbox();
    let target = locked_down(root.path());
    let dir = Dir::open(&target).unwrap();
    dir.detach(&["criterion"]).unwrap().empty().unwrap();
    assert_eq!(listing(&target), ["criterion"]);
}

#[test]
fn read_only_directories_at_the_top_are_restored_as_they_were() {
    let root = sandbox();
    let target = locked_down(root.path());
    let dir = Dir::open(&target).unwrap();
    dir.detach(&["criterion"]).unwrap().restore().unwrap();
    assert_eq!(
        listing(&target),
        ["CACHEDIR.TAG", "criterion", "debug", "sealed", "shut"]
    );
    assert_eq!(mode(&target.join("sealed")), 0o555);
    assert_eq!(mode(&target.join("shut")), 0o000);
    fs::set_permissions(target.join("sealed"), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        fs::read_to_string(target.join("sealed/inner/f")).unwrap(),
        "x"
    );
}

/// A folder copied out of the Nix store: read-only all through, itself
/// included, so there's nowhere to make a trash until its owner may write.
fn copied_from_the_store(root: &Path) -> std::path::PathBuf {
    let copy = root.join("copy");
    fs::create_dir_all(copy.join("shots")).unwrap();
    fs::write(copy.join("first.png"), "png").unwrap();
    fs::write(copy.join("shots/last.png"), "png").unwrap();
    for path in ["first.png", "shots/last.png"] {
        fs::set_permissions(copy.join(path), fs::Permissions::from_mode(0o444)).unwrap();
    }
    for path in ["shots", ""] {
        fs::set_permissions(copy.join(path), fs::Permissions::from_mode(0o555)).unwrap();
    }
    copy
}

#[test]
fn a_directory_read_only_itself_is_detached_and_emptied() {
    let root = sandbox();
    let copy = copied_from_the_store(root.path());
    let dir = Dir::open(&copy).unwrap();
    dir.detach(&[]).unwrap().empty().unwrap();
    assert_eq!(listing(&copy), Vec::<String>::new());
}

#[test]
fn a_directory_read_only_itself_is_restored_as_it_was() {
    let root = sandbox();
    let copy = copied_from_the_store(root.path());
    let dir = Dir::open(&copy).unwrap();
    dir.detach(&[]).unwrap().restore().unwrap();
    assert_eq!(listing(&copy), ["first.png", "shots"]);
    assert_eq!(mode(&copy), 0o555);
    assert_eq!(mode(&copy.join("shots")), 0o555);
    fs::set_permissions(&copy, fs::Permissions::from_mode(0o755)).unwrap();
    fs::set_permissions(copy.join("shots"), fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn a_directory_that_took_the_name_meanwhile_keeps_its_own_mode() {
    let root = sandbox();
    let target = locked_down(root.path());
    let dir = Dir::open(&target).unwrap();
    let detached = dir.detach(&["criterion"]).unwrap();
    fs::create_dir(target.join("sealed")).unwrap();
    fs::set_permissions(target.join("sealed"), fs::Permissions::from_mode(0o750)).unwrap();
    detached
        .restore()
        .expect_err("restored over a directory that took the name");
    assert_eq!(mode(&target.join("sealed")), 0o750);
    assert_eq!(mode(&target.join("shut")), 0o000);
}

#[test]
fn restoring_never_overwrites_a_file_that_took_the_name() {
    let root = sandbox();
    let target = target(root.path());
    let dir = Dir::open(&target).unwrap();
    let detached = dir.detach(&["criterion"]).unwrap();
    let trash = target.join(detached.name());
    fs::write(target.join("CACHEDIR.TAG"), "theirs").unwrap();
    detached
        .restore()
        .expect_err("restored over a file that took the name");
    assert_eq!(
        fs::read_to_string(target.join("CACHEDIR.TAG")).unwrap(),
        "theirs"
    );
    assert_eq!(listing(&trash), ["CACHEDIR.TAG"], "ours stays in the trash");
    assert_eq!(
        listing(&target),
        ["CACHEDIR.TAG", "criterion", "debug", "trash"]
    );
}

/// A subvolume in what's emptied goes with it, as a folder does: a work
/// snapshot moved into scratch was put in a trash and left there by every
/// pass after. A read-only snapshot can't be emptied, so it stays whole.
#[test]
fn emptying_goes_on_into_a_writable_subvolume_and_leaves_a_read_only_one_whole() {
    let root = sandbox();
    let target = target(root.path());
    if !crate::pool::on_btrfs(&target) {
        eprintln!("skipped: {} isn't on Btrfs", target.display());
        return;
    }
    crate::pool::subvolume(&target.join("debug"), "moved");
    fs::create_dir_all(target.join("debug/moved/deep")).unwrap();
    fs::write(target.join("debug/moved/deep/left"), "scratch").unwrap();
    let dir = Dir::open(&target).unwrap();
    let detached = dir.detach(&["criterion"]).unwrap();
    let trash = target.join(detached.name());
    let emptied = detached.empty();
    assert!(emptied.is_ok(), "a writable subvolume: {emptied:?}");
    assert!(!trash.exists(), "the trash goes, the subvolume in it too");

    fs::create_dir_all(target.join("debug")).unwrap();
    crate::pool::subvolume(&target.join("debug"), "held");
    fs::write(target.join("debug/held/precious"), "keep").unwrap();
    fs::write(target.join("CACHEDIR.TAG"), "").unwrap();
    crate::pool::read_only(&target.join("debug/held"), true);
    let detached = dir.detach(&["criterion"]).unwrap();
    let trash = target.join(detached.name());
    let emptied = detached.empty();
    assert!(
        emptied
            .as_ref()
            .is_err_and(|error| error.to_string().contains("a read-only snapshot")),
        "a read-only snapshot: {emptied:?}"
    );
    assert_eq!(
        fs::read_to_string(trash.join("debug/held/precious")).unwrap(),
        "keep"
    );
    assert!(!trash.join("CACHEDIR.TAG").exists(), "the rest goes");
    crate::pool::read_only(&trash.join("debug/held"), false);
    fs::remove_dir_all(&trash).unwrap();
}

#[test]
fn a_trash_left_behind_is_found_and_never_moved_into_another() {
    let root = sandbox();
    let target = target(root.path());
    let dir = Dir::open(&target).unwrap();
    let first = dir.detach(&["criterion"]).unwrap().name().to_owned();
    fs::create_dir(target.join("release")).unwrap();
    let second = dir.detach(&["criterion"]).unwrap().name().to_owned();
    assert_ne!(first, second);
    assert_eq!(listing(&target.join(&second)), ["release"]);
    let leftovers = dir.leftovers().unwrap();
    assert_eq!(leftovers.len(), 2);
    for trash in leftovers {
        trash.empty().unwrap();
    }
    assert_eq!(listing(&target), ["criterion"]);
}

#[test]
fn a_size_short_of_what_this_account_may_not_read_missed_nothing() {
    // Root reads whatever the mode says, so this shows nothing as root.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let root = sandbox();
    let shut = root.path().join("t/deep/shut");
    fs::create_dir_all(&shut).unwrap();
    noise(&shut.join("hidden"), MIB);
    noise(&root.path().join("t/seen"), MIB);
    let size = || {
        let mut counted = Counted::default();
        let size = Dir::open(&root.path().join("t"))
            .unwrap()
            .size_counted(&mut counted)
            .unwrap();
        (size, counted.missed())
    };
    let (whole, missed) = size();
    assert!(whole >= 2 * MIB, "{whole}");
    assert!(!missed, "everything beneath it was read");
    // One that won't open, and one that opens and won't be searched. Each
    // is left out by every walk until its mode changes, which stamps its
    // subvolume, so a size without it is one to keep by the stamp.
    for mode in [0o000, 0o444] {
        fs::set_permissions(&shut, fs::Permissions::from_mode(mode)).unwrap();
        let (short, missed) = size();
        fs::set_permissions(&shut, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(short < whole - MIB / 2, "{short} of {whole} at {mode:o}");
        assert!(!missed, "a refusal at mode {mode:o} was taken for a fault");
    }
}

#[test]
fn size_follows_no_symlink_and_counts_a_link_once() {
    let root = sandbox();
    let elsewhere = sandbox();
    noise(&elsewhere.path().join("big"), 4 * MIB);
    fs::create_dir(root.path().join("t")).unwrap();
    symlink(elsewhere.path(), root.path().join("t/away")).unwrap();
    symlink(elsewhere.path().join("big"), root.path().join("t/big")).unwrap();
    noise(&root.path().join("t/one"), MIB);
    fs::hard_link(root.path().join("t/one"), root.path().join("t/again")).unwrap();
    let size = Dir::open(&root.path().join("t")).unwrap().size().unwrap();
    assert!((MIB..MIB + 128 * 1024).contains(&size), "{size}");
}
