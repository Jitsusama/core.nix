use disk_guard::linux::{lock_waiters, processes, started};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

pub(crate) fn text(root: &Path, path: &str, value: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, value).unwrap();
}

pub(crate) fn link(root: &Path, path: &str, to: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    symlink(to, path).unwrap();
}

/// `/proc/<pid>/stat` with its name, flags and start in clock ticks.
pub(crate) fn stat(pid: u32, name: &str, flags: u64, start: u64) -> String {
    let mut fields = vec!["0".to_string(); 49];
    fields[0] = "S".into();
    fields[6] = flags.to_string();
    fields[19] = start.to_string();
    format!("{pid} ({name}) {}\n", fields.join(" "))
}

/// A fake `/proc` that opens its hidden directory again when dropped, or
/// the temp directory holding it couldn't be removed.
struct FakeProc(tempfile::TempDir);

impl FakeProc {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        fake_proc(dir.path());
        FakeProc(dir)
    }

    fn path(&self) -> &Path {
        self.0.path()
    }
}

impl Drop for FakeProc {
    fn drop(&mut self) {
        let hidden = self.0.path().join("200/fd");
        let _ = fs::set_permissions(hidden, fs::Permissions::from_mode(0o700));
    }
}

/// A fake `/proc`: a cargo build, a process of another account whose
/// details are hidden, and a kernel thread.
fn fake_proc(root: &Path) {
    text(root, "100/stat", &stat(100, "cargo) (build", 0, 500));
    text(
        root,
        "100/status",
        "Name:\tcargo\nUid:\t1000\t1000\t1000\t1000\n",
    );
    text(root, "100/cmdline", "cargo\0build\0--release\0");
    text(
        root,
        "100/environ",
        "HOME=/home/u\0CARGO_TARGET_DIR=/home/u/t\0SECRET=x\0CARGO_HOME=/home/u/.dev/cargo/a\0",
    );
    link(root, "100/cwd", "/home/u/src/app");
    link(root, "100/exe", "/nix/store/abc-cargo/bin/cargo");
    link(root, "100/fd/0", "/dev/null");
    link(root, "100/fd/3", "/home/u/src/app/target/debug/.cargo-lock");
    link(root, "100/fd/4", "socket:[12345]");
    text(
        root,
        "100/maps",
        "55d0-55d1 r-xp 00000000 00:23 10 /home/u/src/app/target/debug/deps/app-0123 (deleted)\n\
         7f00-7f01 r--p 00000000 00:00 0 [heap]\n\
         7f02-7f03 r-xp 00000000 00:23 11 /nix/store/abc-glibc/lib/libc.so.6\n",
    );
    text(
        root,
        "100/io",
        "rchar: 1\nwchar: 2\nread_bytes: 3\nwrite_bytes: 4096\n",
    );
    text(
        root,
        "100/cgroup",
        "0::/user.slice/user-1000.slice/app.slice/kitty.scope\n",
    );

    text(root, "200/stat", &stat(200, "sshd", 0, 7));
    text(root, "200/status", "Name:\tsshd\nUid:\t0\t0\t0\t0\n");
    text(root, "200/cmdline", "sshd: listener\0");
    text(root, "200/cgroup", "0::/system.slice/sshd.service\n");
    fs::create_dir_all(root.join("200/fd")).unwrap();
    fs::set_permissions(root.join("200/fd"), fs::Permissions::from_mode(0o000)).unwrap();

    text(root, "2/stat", &stat(2, "kthreadd", 0x0020_0000, 0));
    text(root, "2/status", "Name:\tkthreadd\nUid:\t0\t0\t0\t0\n");
    text(root, "self/stat", "not a process\n");
}

#[test]
fn a_process_is_read_from_its_proc_directory() {
    let root = FakeProc::new();
    let all = processes(root.path()).unwrap();
    let cargo = all
        .iter()
        .find(|p| p.pid == 100)
        .expect("cargo wasn't read");
    assert_eq!(cargo.uid, 1000);
    assert_eq!(cargo.name, "cargo) (build");
    assert_eq!(cargo.start_ticks, 500);
    assert!(cargo.readable, "cargo's folder, files or maps went unread");
    assert_eq!(cargo.cwd.as_deref(), Some(Path::new("/home/u/src/app")));
    assert_eq!(
        cargo.exe.as_deref(),
        Some(Path::new("/nix/store/abc-cargo/bin/cargo"))
    );
    let words: Vec<OsString> = ["cargo", "build", "--release"].map(OsString::from).into();
    assert_eq!(cargo.cmdline, words);
    // Only build variables are kept from the environment.
    assert_eq!(
        cargo.env,
        vec![
            (
                OsString::from("CARGO_TARGET_DIR"),
                OsString::from("/home/u/t")
            ),
            (
                OsString::from("CARGO_HOME"),
                OsString::from("/home/u/.dev/cargo/a")
            )
        ]
    );
    let files: Vec<PathBuf> = ["/dev/null", "/home/u/src/app/target/debug/.cargo-lock"]
        .map(PathBuf::from)
        .into();
    assert_eq!(cargo.files, files);
    let maps: Vec<PathBuf> = [
        "/home/u/src/app/target/debug/deps/app-0123",
        "/nix/store/abc-glibc/lib/libc.so.6",
    ]
    .map(PathBuf::from)
    .into();
    assert_eq!(cargo.maps, maps);
    assert_eq!(cargo.write_bytes, Some(4096));
    assert_eq!(
        cargo.cgroup.as_deref(),
        Some("/user.slice/user-1000.slice/app.slice/kitty.scope")
    );
}

#[test]
fn a_process_whose_details_are_hidden_is_unreadable() {
    let root = FakeProc::new();
    let all = processes(root.path()).unwrap();
    let sshd = all.iter().find(|p| p.pid == 200).expect("sshd wasn't read");
    assert_eq!(sshd.uid, 0);
    assert!(!sshd.readable, "sshd's hidden files were taken as read");
    assert_eq!(sshd.cgroup.as_deref(), Some("/system.slice/sshd.service"));
}

#[test]
fn kernel_threads_and_other_entries_are_left_out() {
    let root = FakeProc::new();
    let mut pids: Vec<u32> = processes(root.path())
        .unwrap()
        .iter()
        .map(|p| p.pid)
        .collect();
    pids.sort_unstable();
    assert_eq!(pids, [100, 200]);
}

/// A name is any bytes the process chose, cut at fifteen wherever that
/// falls, and a process named outside text holds its files as any does.
#[test]
fn a_process_whose_name_is_not_text_is_read_and_runs() {
    let root = FakeProc::new();
    let named = |before: &str, after: &str| {
        let mut line = before.as_bytes().to_vec();
        line.extend_from_slice(b"caf\xc3");
        line.extend_from_slice(after.as_bytes());
        line
    };
    let whole = stat(300, "", 0, 9);
    let (before, after) = whole.split_once("()").expect("a stat without its name");
    fs::create_dir_all(root.path().join("300")).unwrap();
    fs::write(
        root.path().join("300/stat"),
        named(&format!("{before}("), &format!("){after}")),
    )
    .unwrap();
    let status = named("Name:\t", "\nUid:\t1000\t1000\t1000\t1000\n");
    fs::write(root.path().join("300/status"), status).unwrap();
    assert_eq!(
        started(root.path(), 300).ok(),
        Some(Some(9)),
        "a running process named outside text read as gone"
    );
    let all = processes(root.path()).unwrap();
    let read = all.iter().find(|process| process.pid == 300);
    assert_eq!(
        read.map(|process| (process.uid, process.start_ticks)),
        Some((1000, 9)),
        "a process named outside text was left out of what runs"
    );
}

/// A control group is named in any bytes its maker chose too: read as
/// text, a process in one named outside it was in no group that's
/// known, so nothing told which unit holds it.
#[test]
fn a_process_whose_group_is_not_text_is_read_with_its_group() {
    let root = FakeProc::new();
    fs::write(
        root.path().join("100/cgroup"),
        b"0::/user.slice/caf\xc3.scope\n",
    )
    .unwrap();
    let all = processes(root.path()).unwrap();
    let cargo = all.iter().find(|process| process.pid == 100);
    assert_eq!(
        cargo.and_then(|process| process.cgroup.as_deref()),
        Some("/user.slice/caf\u{fffd}.scope"),
        "a process in a group named outside text was read with no group"
    );
}

/// A mapped file's name is any bytes too: read as text, a process that
/// maps one named outside it read as hiding its files, which keeps
/// every candidate, and had none of its mappings in hand.
#[test]
fn a_process_that_maps_a_file_named_outside_text_is_read_whole() {
    use std::os::unix::ffi::OsStrExt;
    let root = FakeProc::new();
    let mut maps = b"55d0-55d1 r-xp 00000000 00:23 10 /home/u/lib/caf\xe9.so\n".to_vec();
    maps.extend_from_slice(
        b"7f02-7f03 r-xp 00000000 00:23 11 /nix/store/abc-glibc/lib/libc.so.6\n",
    );
    fs::write(root.path().join("100/maps"), maps).unwrap();
    let named = PathBuf::from(std::ffi::OsStr::from_bytes(b"/home/u/lib/caf\xe9.so"));
    let all = processes(root.path()).unwrap();
    let cargo = all.iter().find(|process| process.pid == 100);
    let cargo = cargo.expect("cargo wasn't read");
    assert!(cargo.readable, "it read as hiding its files");
    assert!(cargo.maps.contains(&named), "{:?}", cargo.maps);
    let hands = disk_guard::linux::hands(root.path());
    let in_hand = hands.iter().any(|hand| hand.files.contains(&named));
    assert!(in_hand, "the file it maps isn't in its hand");
}

/// A stat that is there and won't read says nothing of its process
/// having gone: descriptors run out part way through a scan, or a
/// `/proc` mounted to hide it. Taken for gone it held nothing, and its
/// tree's builds went while it worked there. A folder where the file
/// should be reads as neither text nor absent.
#[test]
fn a_process_whose_stat_or_status_wont_read_is_there_and_cant_be_judged() {
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("300/stat")).unwrap();
    text(root.path(), "301/stat", &stat(301, "pi", 0, 9));
    fs::create_dir_all(root.path().join("301/status")).unwrap();
    fs::create_dir_all(root.path().join("302")).unwrap();
    assert!(started(root.path(), 300).is_err(), "read as gone");
    assert_eq!(started(root.path(), 301).ok(), Some(Some(9)), "read");
    assert_eq!(started(root.path(), 302).ok(), Some(None), "with no stat");
    let mut all = processes(root.path()).unwrap();
    all.sort_by_key(|process| process.pid);
    let read: Vec<(u32, Option<u64>, bool)> = all
        .iter()
        .map(|process| {
            let start = (!process.start_unread).then_some(process.start_ticks);
            (process.pid, start, process.readable)
        })
        .collect();
    let unjudged = [(300, None, false), (301, Some(9), false)];
    assert_eq!(read, unjudged, "each is there and unreadable, and no other");
}

/// Set where the case below runs again as a process of its own, which
/// may run short of descriptors without starving the suite's.
const SHORT: &str = "DISK_GUARD_TEST_PROCS_SHORT_OF_DESCRIPTORS";

// The listing lets its descriptor go before a process is read. Held
// across them, it took the one a stat wanted: a kernel thread and a
// zombie were then unreadable for the life of the scan, which nobody
// vouches for, and a process of the account's own had none of its
// files. The listing here takes the last descriptor its process may
// have.
#[test]
fn a_listing_that_took_the_last_descriptor_leaves_each_stat_its_own() {
    use std::os::fd::AsRawFd;
    if std::env::var_os(SHORT).is_none() {
        let case = "procs::a_listing_that_took_the_last_descriptor_leaves_each_stat_its_own";
        crate::quests_unread::said_in(case, SHORT, "1");
        return;
    }
    let root = FakeProc::new();
    text(root.path(), "301/stat", "301 (gone) Z 0 0\n");
    let lowest = fs::File::open("/dev/null").unwrap().as_raw_fd();
    let mut kept = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: each call reads or sets this process's own limit through
    // a struct that lives across it.
    let all = unsafe {
        assert_eq!(
            libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut kept),
            0,
            "the limit"
        );
        let short = libc::rlimit {
            rlim_cur: u64::try_from(lowest).unwrap() + 1,
            ..kept
        };
        assert_eq!(
            libc::setrlimit(libc::RLIMIT_NOFILE, &raw const short),
            0,
            "lowered"
        );
        let all = processes(root.path());
        assert_eq!(
            libc::setrlimit(libc::RLIMIT_NOFILE, &raw const kept),
            0,
            "raised"
        );
        all.unwrap()
    };
    let mut read: Vec<(u32, bool, bool)> = all
        .iter()
        .map(|process| (process.pid, process.readable, process.start_unread))
        .collect();
    read.sort_unstable();
    assert_eq!(
        read,
        [(100, true, false), (200, false, false)],
        "a stat went without the descriptor its listing held"
    );
}

// Descriptors run out part way through a scan and are there again a
// moment later: held to a start of nothing, the process read as gone
// the moment its stat read, and nothing held what it might use.
#[test]
fn a_process_whose_start_was_never_read_has_exited_only_once_its_pid_is_gone() {
    let root = tempfile::tempdir().unwrap();
    let process = |start_ticks: u64, start_unread: bool| disk_guard::activity::Process {
        pid: 300,
        start_ticks,
        start_unread,
        ..Default::default()
    };
    text(root.path(), "300/stat", &stat(300, "pi", 0, 9));
    let (unread, another) = (process(0, true), process(8, false));
    assert!(!unread.exited(root.path()), "gone, its stat reading again");
    assert!(another.exited(root.path()), "there, its pid another's now");
    assert!(
        !process(9, false).exited(root.path()),
        "gone, as it started"
    );
    fs::remove_dir_all(root.path().join("300")).unwrap();
    assert!(
        unread.exited(root.path()),
        "there, with no process of its pid"
    );
}

// A scan drops a process it couldn't read once that process has gone.
// One whose stat won't say whether it has is still there to be kept
// for: dropped, nothing would hold what it might use.
#[test]
fn a_scan_keeps_a_process_whose_stat_wont_read() {
    use disk_guard::host::Scan;
    let root = tempfile::tempdir().unwrap();
    fs::create_dir_all(root.path().join("300/stat")).unwrap();
    crate::host::hidden(root.path(), 301, 9);
    let locks = root.path().join("locks");
    let mut scan = Scan::new(root.path(), &locks, 42, std::time::Duration::ZERO);
    let mut kept: Vec<u32> = scan.processes().unwrap().iter().map(|p| p.pid).collect();
    kept.sort_unstable();
    assert_eq!(kept, [300, 301], "each is there still");
    fs::remove_dir_all(root.path().join("301")).unwrap();
    let kept: Vec<u32> = scan.processes().unwrap().iter().map(|p| p.pid).collect();
    assert_eq!(kept, [300], "the one gone is dropped, and no other");
}

// The guard's look asks the same of a tree's holder as its survey does.
#[test]
fn a_build_whose_holders_stat_wont_read_is_kept_until_the_holder_is_gone() {
    use crate::daemon::{CALM, Home, held_tree, owned_trees, tick, tick_at};
    let home = Home::new();
    let built = held_tree(&home, 400);
    let mut guard = home.guard(owned_trees(&home));
    guard.step(&tick(), &CALM).unwrap();
    let stat = home.root.join("proc/400/stat");
    fs::remove_file(&stat).unwrap();
    fs::create_dir(&stat).unwrap();
    guard.step(&tick_at(3661.0), &CALM).unwrap();
    assert!(built.exists(), "taken with its holder's stat unread");
    fs::remove_dir_all(home.root.join("proc/400")).unwrap();
    guard.step(&tick_at(3722.0), &CALM).unwrap();
    assert!(!built.exists(), "kept with its holder gone");
}

/// `/proc/locks` as Linux writes it. The guard (pid 42) holds cargo's
/// lock (inode 7) by flock with a build waiting on it, and a rustc session
/// lock (inode 8) by OFD, which shows no pid, with another waiting. Another
/// filesystem has a lock of its own on an inode 7, with a waiter of its own.
pub(crate) const LOCKS: &str = "\
1: FLOCK  ADVISORY  WRITE 42 00:23:7 0 EOF
1: -> FLOCK  ADVISORY  WRITE 500 00:23:7 0 EOF
2: OFDLCK ADVISORY  WRITE -1 00:23:8 0 EOF
2: -> OFDLCK ADVISORY  WRITE -1 00:23:8 0 EOF
3: FLOCK  ADVISORY  WRITE 900 fd:01:7 0 EOF
3: -> FLOCK  ADVISORY  WRITE 901 fd:01:7 0 EOF
4: POSIX  ADVISORY  READ 77 00:23:9 0 EOF
5: FLOCK  ADVISORY  WRITE 42 00:23:10 0 EOF
";

#[test]
fn waiters_on_the_guards_own_locks_are_found() {
    let root = tempfile::tempdir().unwrap();
    text(root.path(), "locks", LOCKS);
    let locks = root.path().join("locks");
    assert_eq!(lock_waiters(&locks, 42, &[7]).unwrap(), [500]);
    assert_eq!(lock_waiters(&locks, 42, &[7, 8]).unwrap(), [500, -1]);
}

#[test]
fn a_lock_no_one_waits_on_has_no_waiters() {
    let root = tempfile::tempdir().unwrap();
    text(root.path(), "locks", LOCKS);
    let locks = root.path().join("locks");
    assert_eq!(lock_waiters(&locks, 42, &[10]).unwrap(), [] as [i32; 0]);
}

/// The kernel lists locks a page at a time, and other locks coming and
/// going between pages can skip a record, so a lock the guard holds that
/// the listing doesn't show means its waiters can't be known.
#[test]
fn a_listing_without_a_lock_the_guard_holds_is_an_error() {
    let root = tempfile::tempdir().unwrap();
    text(root.path(), "locks", LOCKS);
    let locks = root.path().join("locks");
    lock_waiters(&locks, 42, &[9]).expect_err("took 9, pid 77's lock, as the guard's");
    lock_waiters(&locks, 43, &[7]).expect_err("took pid 43 as holding 7");
    lock_waiters(&locks, 42, &[7, 11]).expect_err("took the guard as holding 11");
}

/// The same paging can print a record twice.
#[test]
fn a_waiter_listed_twice_is_one_waiter() {
    let root = tempfile::tempdir().unwrap();
    let twice = format!(
        "{LOCKS}1: FLOCK  ADVISORY  WRITE 42 00:23:7 0 EOF\n1: -> FLOCK  ADVISORY  WRITE 500 00:23:7 0 EOF\n"
    );
    text(root.path(), "locks", &twice);
    let locks = root.path().join("locks");
    assert_eq!(lock_waiters(&locks, 42, &[7]).unwrap(), [500]);
}

#[test]
fn a_build_waiting_on_a_held_lock_is_seen() {
    use rustix::fs::{FlockOperation, flock};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".cargo-lock");
    let held = fs::File::create(&path).unwrap();
    flock(&held, FlockOperation::LockExclusive).unwrap();
    let inode = std::os::unix::fs::MetadataExt::ino(&held.metadata().unwrap());
    let waiter = {
        let path = path.clone();
        std::thread::spawn(move || {
            flock(fs::File::open(path).unwrap(), FlockOperation::LockExclusive).unwrap();
        })
    };
    let me = std::process::id();
    let mut waiters = Vec::new();
    crate::waiting::until("the thread to wait on the lock", || {
        waiters = lock_waiters(Path::new("/proc/locks"), me, &[inode]).unwrap();
        !waiters.is_empty()
    });
    assert_eq!(waiters, [me.cast_signed()]);
    drop(held);
    waiter.join().unwrap();
    let again = fs::File::open(&path).unwrap();
    flock(&again, FlockOperation::LockExclusive).unwrap();
    assert_eq!(
        lock_waiters(Path::new("/proc/locks"), me, &[inode]).unwrap(),
        [] as [i32; 0]
    );
}

#[test]
fn this_process_reads_as_itself() {
    let held = tempfile::NamedTempFile::new().unwrap();
    let all = processes(Path::new("/proc")).unwrap();
    let me = all
        .iter()
        .find(|p| p.pid == std::process::id())
        .expect("not found in /proc");
    assert!(me.readable, "its own folder, files or maps went unread");
    assert_eq!(
        me.cwd.as_deref(),
        Some(std::env::current_dir().unwrap().as_path())
    );
    assert_eq!(
        me.exe.as_deref(),
        Some(std::env::current_exe().unwrap().as_path())
    );
    // Resolved, as /proc gives it, since a TMPDIR may be a link.
    let held_at = fs::canonicalize(held.path()).unwrap();
    assert!(me.files.contains(&held_at), "{:?}", me.files);
    let exe = std::env::current_exe().unwrap();
    assert!(
        me.maps.contains(&exe),
        "{exe:?} isn't mapped: {:?}",
        me.maps
    );
}
