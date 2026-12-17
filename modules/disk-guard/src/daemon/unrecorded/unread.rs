//! A writer taken with no record whose open files a fault of the
//! moment keeps the guard from: held on until they read.

use super::holds_on;
use crate::band::Band::{CriticallyFull, Healthy, NearlyFull};
use crate::band::Space;
use crate::clock::Tick;
use crate::daemon::Watched;
use crate::daemon::put_off::forget;
use crate::daemon::put_off::tests::{HalfAway, Refusing, UNIT, at};
use crate::daemon::runaways::thaw;
use crate::daemon::running::Running;
use crate::daemon::running::tests::{Looked, writer};
use crate::daemon::tests::{running, watched_at};
use crate::journal::Journal;
use crate::state::Memory;
use crate::writers::Frozen;
use std::collections::{BTreeMap, BTreeSet};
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

/// The writer 700 listed under a home of its own, started at the
/// tick its record says, with two files open whose disks are looked
/// up as `answers` says, and each look it is given.
fn writing(answers: fn(&str) -> io::Result<u64>) -> (tempfile::TempDir, (Running, Looked)) {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("file");
    let open = ["3", "4"].map(|link| (link, file.as_path()));
    let writer = writer(home.path(), &open, answers);
    let stat = format!("700 (dd) S{} 1", " 0".repeat(18));
    std::fs::write(home.path().join("proc/700/stat"), stat).unwrap();
    (home, writer)
}

/// What `holds_on` answers at each of `walls` of the writer 700,
/// frozen for `/eight`, which has room, with two files open whose
/// disks are looked up as `answers` says: with it, where its record
/// lies after and when its files were last said unread. Of the
/// `disks` watched, 7 is `/seven`, nearly full, and any other has
/// room; `said` is when its files were said unread before.
fn held_at(
    answers: fn(&str) -> io::Result<u64>,
    disks: &[u64],
    (said, walls): (Option<f64>, &[f64]),
) -> (Vec<bool>, PathBuf, Option<f64>) {
    let (_home, (running, _)) = writing(answers);
    let disk = |disk: &u64| match *disk {
        7 => (7, watched_at("/seven", NearlyFull, Some(ROOM))),
        other => (other, watched_at("/eight", Healthy, Some(ROOM))),
    };
    let watched: BTreeMap<u64, Watched> = disks.iter().map(disk).collect();
    let (mut frozen, mut memory) = (taken(700, 1, "/eight"), Memory::default());
    let before = said.map(|said| (UNIT.to_owned(), (said, 0.0)));
    memory.files_unread.extend(before);
    let held = |wall: &f64| {
        let tick = Tick {
            wall: *wall,
            ..at(0.0)
        };
        holds_on(&mut frozen, (&running, &watched), &mut memory, &tick)
    };
    let held = walls.iter().map(held).collect();
    let said = memory.files_unread.get(UNIT).map(|(said, _)| *said);
    (held, frozen.path, said)
}

// With descriptors short the guard can't always say which disk a
// file of a writer's lies on, and a file it couldn't was on none: a
// writer taken with no record was thawed with a file open on a disk
// still short. It is held where it is until its files read, which
// is said as it begins and a day on, and not at each step. A fault
// that is none of the moment's leaves a file on no disk, as ever,
// and keeps when the hold was said, so a step that reads between two
// that don't brings no second line. One met before a file was found
// on each watched disk holds nothing: there is no other disk for a
// file to lie on. A file read on a short disk holds the writer for
// that disk, whatever else is unread, and with room on every disk
// watched nothing holds it: wherever the file lies has room.
#[test]
fn a_writer_whose_files_a_fault_of_the_moment_keeps_unread_stays_frozen_until_they_read() {
    static FIRST: AtomicBool = AtomicBool::new(true);
    fn short() -> io::Result<u64> {
        Err(io::Error::from_raw_os_error(libc::EMFILE))
    }
    let one_short = |link: &str| if link == "3" { Ok(8) } else { short() };
    let one_stale = |link: &str| match link {
        "3" => Ok(8),
        _ => Err(io::Error::from_raw_os_error(libc::ESTALE)),
    };
    let one_on_the_short = |link: &str| if link == "3" { Ok(7) } else { short() };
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
            held_at(one_on_the_short, &[7, 8], (Some(10.0), &[15.0])),
            held_at(one_short, &[8, 9], (None, &[10.0])),
        ],
        [
            (vec![true, true], eight.clone(), Some(10.0)),
            (vec![true, true], eight.clone(), Some(10.0 + day)),
            (vec![false], eight.clone(), Some(10.0)),
            (vec![false], eight.clone(), None),
            (vec![true], PathBuf::from("/seven"), None),
            (vec![false], eight, None),
        ],
        "a writer with a file a fault of the moment kept from being looked up, and no \
         file found on the nearly full disk watched beside its own, wasn't held where \
         it is, or was said so again a step on, or not again a day on; or one whose \
         file is stale was held, or forgot when it was said; or one found on every \
         disk watched was held for a fault met before; or one with a file read on the \
         nearly full disk wasn't held for that disk, or kept when it was said; or one \
         was held with room on every disk watched"
    );
    let mut memory = Memory::default();
    memory.files_unread.insert(UNIT.to_owned(), (10.0, 0.0));
    forget(&mut memory, &[]);
    assert_eq!(
        memory.files_unread.len(),
        0,
        "a writer let go is held as said unread still"
    );
}

// A folder of a writer's files that won't list for good, as one
// refused or one that is no folder, has none open, as ever, and none
// unread: held for it, such a writer would stay frozen for as long
// as a disk is short.
#[test]
fn a_folder_of_files_that_wont_list_for_good_holds_no_writer() {
    let (home, (running, _)) = writing(|_| Ok(8));
    let files = home.path().join("proc/700/fd");
    std::fs::remove_dir_all(&files).unwrap();
    std::fs::write(&files, "").unwrap();
    let watched = BTreeMap::from([(7, watched_at("/seven", NearlyFull, Some(ROOM)))]);
    assert_eq!(
        running.walked_on(700, &watched),
        (BTreeSet::new(), None),
        "a writer whose folder of files is no folder had a file open, or one unread"
    );
}

// A writer held with its files unread has them asked for again a
// minute on, as a thaw refused is tried: asked at every five-second
// step, a guard short of open files opened every file its writer
// has open twelve times a minute.
#[test]
fn a_writer_held_with_its_files_unread_is_asked_of_them_again_a_minute_on() {
    let (_home, (running, looked)) = writing(|_| Err(io::Error::from_raw_os_error(libc::EMFILE)));
    let watched = BTreeMap::from([
        (7, watched_at("/seven", NearlyFull, Some(ROOM))),
        (8, watched_at("/eight", Healthy, Some(ROOM))),
    ]);
    let mut memory = Memory {
        frozen: vec![taken(700, 1, "/eight")],
        ..Memory::default()
    };
    let mut journal = Journal::new(Path::new("/nonexistent/disk-guard/journal"), 0);
    let mut manager = Refusing { away: false };
    let looks = [3600.0, 3605.0, 3665.0].map(|step| {
        let by = (&running, &watched);
        thaw(&mut manager, by, &mut memory, &mut journal, &at(step));
        looked.lock().unwrap().len()
    });
    assert_eq!(
        looks,
        [2, 2, 4],
        "a writer's two files, unread, weren't looked up at the first step, or were \
         again five seconds on, or weren't a minute on"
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
            "{}disk-guard: {UNIT}, taken as frozen with no record, isn't thawed while \
             its open files won't read (\"/proc/{writer}/fd\": Too many open files (os \
             error 24)); `systemctl --user thaw {UNIT}` thaws it by hand",
            crate::WARNING_LEVEL
        );
        assert_eq!(
            said.matches(&held).count(),
            2,
            "over two tries two minutes apart and a third a day on, a writer held with \
             its files unread wasn't warned of once and once more, by the folder of \
             its files and why: {said}"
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
    // the writer is frozen, is asked again, and the third a day on.
    let day_on = Tick {
        wall: 86_400.0,
        ..at(3840.0)
    };
    for tick in [at(3600.0), at(3720.0), day_on] {
        thaw(&mut HalfAway, by, &mut memory, &mut journal, &tick);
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
