//! A writer taken with no record whose open files a fault of the
//! moment keeps the guard from: held on until they read.

use super::holds_on;
use crate::band::Band::{CriticallyFull, Healthy, NearlyFull};
use crate::band::Space;
use crate::clock::Tick;
use crate::daemon::Watched;
use crate::daemon::put_off::forget;
use crate::daemon::put_off::tests::{HalfAway, UNIT, at};
use crate::daemon::runaways::thaw;
use crate::daemon::running::tests::writer;
use crate::daemon::tests::{running, watched_at};
use crate::journal::Journal;
use crate::state::Memory;
use crate::writers::Frozen;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

const ROOM: Space = Space {
    total: 1000,
    free: 200,
    btrfs: None,
};

/// The writer of `pid`, started at `start`, taken with no record
/// and frozen for `path`.
fn taken(pid: u32, start: u64, path: &str) -> Frozen {
    Frozen {
        unit: UNIT.to_owned(),
        pid,
        start,
        name: "dd".to_owned(),
        path: PathBuf::from(path),
        at: 0.0,
        unrecorded: true,
    }
}

/// What `holds_on` answers at each of `walls` of the writer 700,
/// frozen for `/eight`, which has room, with two files open whose
/// disks are looked up as `answers` says: with it, where its record
/// lies after and when its files were last said unread. Of the
/// `disks` watched, 7 is `/seven`, nearly full, and `said` is when
/// its files were said unread before.
fn held_at(
    answers: fn(&str) -> io::Result<u64>,
    disks: &[u64],
    (said, walls): (Option<f64>, &[f64]),
) -> (Vec<bool>, PathBuf, Option<f64>) {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("file");
    let open = ["3", "4"].map(|link| (link, file.as_path()));
    let (running, _) = writer(home.path(), &open, answers);
    // Its stat, which says it started at the tick its record does.
    let stat = format!("700 (dd) S{} 1", " 0".repeat(18));
    std::fs::write(home.path().join("proc/700/stat"), stat).unwrap();
    let disk = |disk: &u64| match *disk {
        7 => (7, watched_at("/seven", NearlyFull, Some(ROOM))),
        other => (other, watched_at("/eight", Healthy, Some(ROOM))),
    };
    let watched: BTreeMap<u64, Watched> = disks.iter().map(disk).collect();
    let (mut frozen, mut memory) = (taken(700, 1, "/eight"), Memory::default());
    let before = said.map(|said| (UNIT.to_owned(), said));
    memory.files_unread.extend(before);
    let held = |wall: &f64| {
        let tick = Tick {
            wall: *wall,
            ..at(0.0)
        };
        holds_on(&mut frozen, (&running, &watched), &mut memory, &tick)
    };
    let held = walls.iter().map(held).collect();
    (held, frozen.path, memory.files_unread.get(UNIT).copied())
}

// With descriptors short the guard can't always say which disk a
// file of a writer's lies on, and a file it couldn't was on none: a
// writer taken with no record was thawed with a file open on a disk
// still short. It is held where it is until its files read, which
// is said as it begins and a day on, and not at each step. A fault
// that is none of the moment's leaves a file on no disk, as ever,
// and one met before a file was found on each watched disk holds
// nothing: there is no other disk for a file to lie on.
#[test]
fn a_writer_whose_files_a_fault_of_the_moment_keeps_unread_stays_frozen_until_they_read() {
    static FIRST: AtomicBool = AtomicBool::new(true);
    fn short() -> io::Result<u64> {
        Err(io::Error::from_raw_os_error(libc::EMFILE))
    }
    let one_short = |link: &str| if link == "3" { Ok(8) } else { short() };
    let one_stale = |link: &str| match link {
        "3" => Ok(8),
        _ => Err(io::Error::other("stale")),
    };
    // The first file looked up, whichever the folder lists first.
    let first_short = |_: &str| {
        if FIRST.swap(false, Ordering::Relaxed) {
            short()
        } else {
            Ok(8)
        }
    };
    let (eight, day) = (PathBuf::from("/eight"), 86_400.0);
    assert_eq!(
        [
            held_at(one_short, &[7, 8], (None, &[10.0, 15.0])),
            held_at(one_short, &[7, 8], (None, &[10.0, 10.0 + day])),
            held_at(one_stale, &[7, 8], (Some(10.0), &[15.0])),
            held_at(first_short, &[8], (None, &[10.0])),
        ],
        [
            (vec![true, true], eight.clone(), Some(10.0)),
            (vec![true, true], eight.clone(), Some(10.0 + day)),
            (vec![false], eight.clone(), None),
            (vec![false], eight, None),
        ],
        "a writer with a file a fault of the moment kept from being looked up, and no \
         file found on the nearly full disk watched beside its own, wasn't held where \
         it is, or was said so again a step on, or not again a day on; or one whose \
         file is stale was held, or said unread still; or one found on every disk \
         watched was held for a fault met before"
    );
    let mut memory = Memory::default();
    memory.files_unread.insert(UNIT.to_owned(), 10.0);
    forget(&mut memory, &[]);
    assert_eq!(
        memory.files_unread.len(),
        0,
        "a writer let go is held as said unread still"
    );
}

/// Set where the case below runs again as a process of its own, which
/// may run out of open files without starving the suite's.
const STARVED: &str = "DISK_GUARD_TEST_WRITER_OUT_OF_OPEN_FILES";

// A guard out of open files can't list the files a writer has open,
// nor read when it started. Read as having none open, a writer taken
// with no record was thawed as its own disk came to have room, with a
// file open on one critically full, and a writer in a scope of the
// guard's is never frozen again. This process is the writer, and the
// case runs again in a process of its own that may open no file more.
#[test]
fn a_guard_out_of_open_files_thaws_no_writer_whose_files_it_cant_list() {
    use std::os::fd::AsRawFd;
    if std::env::var_os(STARVED).is_none() {
        let case = "daemon::unrecorded::unread::\
                    a_guard_out_of_open_files_thaws_no_writer_whose_files_it_cant_list";
        let again = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--test-threads=1", case])
            .env(STARVED, "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let writer = again.id();
        let ran = again.wait_with_output().unwrap();
        let told = String::from_utf8_lossy(&ran.stdout);
        let said = String::from_utf8_lossy(&ran.stderr);
        assert!(
            ran.status.success() && told.contains("1 passed"),
            "{told}\n{said}"
        );
        let held = format!(
            "disk-guard: {UNIT}, taken as frozen with no record, isn't thawed while its \
             open files won't read (\"/proc/{writer}/fd\": Too many open files (os error \
             24)); `systemctl --user thaw {UNIT}` thaws it by hand"
        );
        assert_eq!(
            said.matches(&held).count(),
            1,
            "over two tries two minutes apart, a writer held with its files unread \
             wasn't said so once, by the folder of its files and why: {said}"
        );
        return;
    }
    let open = std::fs::File::open("/proc/self/stat").unwrap();
    let second = crate::pool::pool(Path::new("/proc/self/stat")).unwrap();
    let pid = std::process::id();
    let start = crate::sys::started(Path::new("/proc"), pid).unwrap();
    let watched = BTreeMap::from([
        (second, watched_at("/second", CriticallyFull, Some(ROOM))),
        (u64::MAX, watched_at("/first", Healthy, Some(ROOM))),
    ]);
    let mut memory = Memory {
        frozen: vec![taken(pid, start.unwrap(), "/first")],
        ..Memory::default()
    };
    let mut journal = Journal::new(Path::new("/nonexistent/disk-guard/journal"), 0);
    let by = (&running(Path::new("/proc")), &watched);
    // No file more from here on, for as long as this process lasts:
    // its limit is the lowest descriptor free.
    let lowest = std::fs::File::open("/dev/null").unwrap().as_raw_fd();
    let lowest = libc::rlim_t::try_from(lowest).unwrap();
    let none = libc::rlimit {
        rlim_cur: lowest,
        rlim_max: lowest,
    };
    // SAFETY: the call sets this process's own limit from a struct
    // that lives across it.
    let lowered = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const none) };
    assert_eq!(lowered, 0, "lowered");
    // The second try comes once the manager, which won't say whether
    // the writer is frozen, is asked again.
    for step in [3600.0, 3720.0] {
        thaw(&mut HalfAway, by, &mut memory, &mut journal, &at(step));
    }
    let held: Vec<PathBuf> = (memory.frozen.iter())
        .map(|held| held.path.clone())
        .collect();
    assert_eq!(
        held,
        [PathBuf::from("/first")],
        "a writer whose files the guard couldn't list was thawed, or its record moved"
    );
    drop(open);
}
