//! Cases of a step out on its own measure: what the heartbeat's
//! thread does meanwhile, and how the measure is held as out no
//! longer. With the guard whose status says two disks, which the
//! cases of the beats share.

use super::Beaten;
use super::beat_on;
use super::out::{Asking, By};
use crate::band::{Band, Space, Thresholds};
use crate::daemon::tests::{watched_at, watching};
use crate::daemon::{Guard, Why};
use crate::units::Span;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A guard whose status says two disks, each with 50 of 100 bytes
/// free, and the folder it keeps its files in. Their places are on
/// no disk, so neither says which disk it is on.
pub(super) fn of_two_disks() -> (tempfile::TempDir, Guard) {
    let home = tempfile::tempdir().unwrap();
    let mut guard = watching(home.path());
    for (disk, path) in [(1, "/one"), (2, "/two")] {
        let watched = watched_at(path, Band::Healthy, Some(room(50)));
        guard.watched.insert(disk, watched);
    }
    let status = guard.status(0.0);
    guard.beaten.lock().unwrap().status = Some(status);
    (home, guard)
}

pub(super) fn room(free: u64) -> Space {
    let total = 100;
    Space {
        total,
        free,
        btrfs: None,
    }
}

type Beat = Box<dyn FnMut() + Send>;

/// What has a guard make a measure as its step makes one.
type Makes<'a> = &'a dyn Fn(&Guard);

/// What the heartbeat's thread did within a measure the step made:
/// each disk a measure was asked of, the step's own first, and the
/// file's heartbeat once its beat was made, none where no file is.
type Within = (Vec<PathBuf>, Option<Option<f64>>);

/// Has `guard` make a measure as its step `makes` them, the
/// heartbeat's beat made once while that measure is out, and
/// answers what was found within it and whether the step is held
/// as out after.
fn stepped_through_a_beat(
    home: &Path,
    guard: &mut Guard,
    makes: impl FnOnce(&Guard),
) -> (Within, bool) {
    let heartbeat: Arc<Mutex<Option<Beat>>> = Arc::default();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let stamped = Arc::new(Mutex::new(None));
    let (within, asks, found) = (
        Arc::clone(&heartbeat),
        Arc::clone(&asked),
        Arc::clone(&stamped),
    );
    let written = home.join("status.json");
    guard.measure_with(Arc::new(move |path| {
        asks.lock().unwrap().push(path.to_owned());
        let beat = within.lock().unwrap().take();
        if let Some(mut beat) = beat {
            beat();
            *found.lock().unwrap() = Some(heartbeat_of(&written));
        }
        Ok(room(60))
    }));
    *heartbeat.lock().unwrap() = Some(guard.beats());
    makes(guard);
    let asked = std::mem::take(&mut *asked.lock().unwrap());
    let stamped = stamped.lock().unwrap().take();
    ((asked, stamped), guard.beaten.lock().unwrap().waits())
}

/// Has `guard` measure `/one` as a step does a disk at its start.
fn measures_one(guard: &Guard) {
    guard.space(Path::new("/one")).unwrap();
}

/// The heartbeat the status file at `written` says, none where
/// there is no file.
fn heartbeat_of(written: &Path) -> Option<f64> {
    let said = std::fs::read_to_string(written).ok()?;
    let said: serde_json::Value = serde_json::from_str(&said).ok()?;
    said["heartbeat"].as_f64()
}

// A guard at work is found out by the heartbeat's beats too: a
// pass at rest asks its disk every second, and a step asks every
// folder and disk. Its thread reaches its status between them,
// as it comes to write it, or a beat of a pass's pacer, so two
// beats that each meet an asking are no run: named
// there, a disk that answers was warned of. A step with no news
// writes no status for half a minute and has reached it all the
// same: counted by the status's stamp, a guard whose steps each
// met a beat was warned of as held. With neither reached since,
// the beat after names what the step is out on.
#[test]
fn a_step_found_out_at_two_beats_with_its_status_reached_between_is_a_guard_at_work() {
    let (_home, mut guard) = of_two_disks();
    guard.write_status(0.0).unwrap();
    let found = |guard: &Guard, folder: &str, now: f64| {
        let (folder, mut beaten) = (Path::new(folder), guard.beaten.lock().unwrap());
        beaten.steps((folder, Asking::Place), now);
        let said = beaten.asks(now + 9.0, By::Heartbeat).1;
        beaten.returned(folder, By::Step);
        said
    };
    let mut said = vec![found(&guard, "/a", 0.0)];
    guard.write_status(10.0).unwrap();
    let unwritten = guard.written.as_ref().map(|(at, _)| *at) == Some(0.0);
    said.push(found(&guard, "/b", 30.0));
    guard.beaten.lock().unwrap().asks(40.0, By::Step);
    said.extend([("/c", 60.0), ("/d", 90.0)].map(|(folder, now)| found(&guard, folder, now)));
    let named = format!(
        "{}disk-guard: the heartbeat's thread found the step out at 2 of its last 2 \
         beats, the step's thread having reached neither its status nor a beat of a \
         pass for at least 30 s: it is out now on a lookup of /d, for 9 s",
        crate::WARNING_LEVEL
    );
    assert_eq!(
        (unwritten, said),
        (true, vec![vec![], vec![], vec![], vec![named]]),
        "the step's second write of its status had news, so the case proves nothing \
         of one with none; or a step found out at two beats was named though \
         its thread reached its status between them with no news to write, or a \
         pacer's beat was made between them; or wasn't at the beat after, with \
         neither reached since"
    );
}

// A guard with no pass at work measures each disk itself every
// step, and waits there for one that won't answer. Held as out by
// nothing, the heartbeat's thread went out on that disk after it
// or stamped the status all the while: a guard a silent disk kept
// from every step read as at work for good. The step's own measure
// is out as a pacer's beat is, so the heartbeat's beat asks no
// disk and writes nothing: at the measure a step makes of a disk,
// at the one a pass's pacer asks whether its disk is pressed by,
// and at a pass's look at the disks beside its own. Not the other
// disk either: one disk answers to more than one path, so a beat
// that asked the others went out on the disk that held the step.
#[test]
fn the_heartbeats_thread_writes_nothing_while_the_step_is_out_on_its_own_measure() {
    let pressed = |guard: &Guard| {
        let short = Thresholds {
            filling: u64::MAX,
            nearly_full: u64::MAX,
            critically_full: 0,
            target: u64::MAX,
            margin: 0,
        };
        // Pressed at the rest's first look, which then sleeps none.
        guard.pacer(Path::new("/one"), Band::Filling, short).rest();
    };
    let looks = |guard: &Guard| {
        let giving = guard.gives_way(0.0, 1, Band::Healthy, Why::Upkeep);
        assert_eq!(giving.looks(), None, "a disk with room was given way to");
    };
    let makes: [(&str, Makes, &str); 3] = [
        ("a step's measure of a disk", &measures_one, "/one"),
        (
            "a pacer's, of whether its disk is pressed",
            &pressed,
            "/one",
        ),
        ("a pass's look at the disk beside its own", &looks, "/two"),
    ];
    for (which, makes, own) in makes {
        let (home, mut guard) = of_two_disks();
        guard.config.pacing.rest = Span(Duration::from_secs(20));
        let ((asked, stamped), held) = stepped_through_a_beat(home.path(), &mut guard, makes);
        let asked_after = Arc::new(Mutex::new(Vec::new()));
        let asks = Arc::clone(&asked_after);
        guard.measure_with(Arc::new(move |path| {
            asks.lock().unwrap().push(path.to_owned());
            Ok(room(60))
        }));
        guard.beats()();
        let after = (
            std::mem::take(&mut *asked_after.lock().unwrap()),
            heartbeat_of(&home.path().join("status.json")).is_some(),
        );
        let both = vec![PathBuf::from("/one"), PathBuf::from("/two")];
        assert_eq!(
            (asked, stamped, held, after),
            (vec![PathBuf::from(own)], Some(None), false, (both, true)),
            "at {which}: the heartbeat's thread wrote a status while the step was out \
             on its own measure, or asked a disk then; or the step was held as out \
             once its measure answered, or a beat made then left a disk unasked or \
             wrote no status"
        );
    }
}

// Until a guard has a status of its own the heartbeat's thread
// stamps the one the last guard left, so a restart's long first
// step reads as a guard at work. A first step held on a measure is
// no such step: stamped all the same, a guard that never made its
// first status read as at work for as long as the disk was silent.
#[test]
fn a_guard_held_at_its_first_measure_stamps_no_status_the_last_guard_left() {
    let home = tempfile::tempdir().unwrap();
    let mut guard = watching(home.path());
    let written = home.path().join("status.json");
    std::fs::write(&written, r#"{"heartbeat": 1.0, "filesystems": []}"#).unwrap();
    let (within, held) = stepped_through_a_beat(home.path(), &mut guard, measures_one);
    guard.beats()();
    let after = heartbeat_of(&written);
    assert_eq!(
        (within, held, after.is_some_and(|stamped| stamped > 1.0)),
        ((vec![PathBuf::from("/one")], Some(Some(1.0))), false, true),
        "the heartbeat's thread stamped the status the last guard left while this \
         guard's first measure was out, or asked a disk no status says; or a beat \
         made once the measure answered stamped it no later: {after:?}"
    );
}

// The heartbeat's thread finds out the disks the status says. The
// step goes out on one it doesn't say yet, at a guard's first step
// and of a disk first watched: uncounted there, no line named the
// disk that kept the guard from saying it at all. Its own
// thread's measure is none it finds out, and it goes out on none
// while the step is.
#[test]
fn a_disk_the_step_is_out_on_is_named_whether_the_status_says_it_or_not() {
    let (_home, guard) = of_two_disks();
    let mut beaten = guard.beaten.lock().unwrap();
    let (unsaid, other) = (Path::new("/three"), Path::new("/four"));
    let before = beaten.begins(other, 100.0, By::Heartbeat);
    beaten.begins(unsaid, 100.0, By::Step);
    beaten.begins(Path::new("/one"), 100.0, By::Step);
    let went = (
        before,
        beaten.begins(Path::new("/two"), 100.0, By::Heartbeat),
    );
    let found = [110.0, 140.0, 170.0].map(|now| beaten.asks(now, By::Heartbeat));
    let warns = crate::WARNING_LEVEL;
    let line = |path: &str| {
        format!(
            "{warns}disk-guard: {path} hasn't answered a measure for 40 s; until it \
             does the guard's steps wait on it, and its status goes unstamped"
        )
    };
    assert_eq!(
        (went, found),
        (
            (true, false),
            [
                (vec![], vec![]),
                (vec![], vec![line("/three"), line("/one")]),
                (vec![], vec![]),
            ]
        ),
        "a disk the step is out on isn't named once, at the second beat to find it \
         so, where the status says it and where it doesn't; or a disk the \
         heartbeat's own thread is out on is named; or the heartbeat's thread asks \
         a disk, or goes out on one, while the step is out"
    );
}

// A folder the step is out looking up is the step's own asking,
// as a measure is: the heartbeat's thread asks no disk while it
// is, and names the folder at its second beat. Named as a measure
// there, the line said a disk's room went unread, of a folder
// whose disk had answered every beat.
#[test]
fn a_folder_the_step_is_out_looking_up_is_named_as_a_lookup() {
    let (_home, guard) = of_two_disks();
    let mut beaten = guard.beaten.lock().unwrap();
    let folder = Path::new("/one/cache");
    let alone = beaten.steps((folder, Asking::Place), 100.0);
    let found = [110.0, 140.0].map(|now| beaten.asks(now, By::Heartbeat));
    let out = beaten.returned(folder, By::Step);
    let answered = out.and_then(|out| out.answered(150.0, None));
    let warns = crate::WARNING_LEVEL;
    let unanswered = format!(
        "{warns}disk-guard: /one/cache hasn't answered a lookup for 40 s; until it does \
         the guard's steps wait on it, and its status goes unstamped"
    );
    assert_eq!(
        (alone, found, answered),
        (
            None,
            [(vec![], vec![]), (vec![], vec![unanswered])],
            Some("disk-guard: /one/cache answered its lookup after 50 s".to_owned())
        ),
        "a folder the step is out looking up isn't named as a lookup at the second \
         beat to find it so, or as it answers; or the heartbeat's thread asks a disk \
         while the step is out on the look"
    );
}

// Each look the step makes for a folder's disk is named as a lookup
// of what it asks: the folder at its first, each directory above a
// disk first watched in turn, and the place a disk whose folder fails
// its lookup was mounted. Held as one asking of the folder, a
// directory above that didn't answer was said as a folder that had;
// and held as a measure, as a disk whose room went unread.
#[test]
fn each_look_for_a_folders_disk_is_named_as_a_lookup_of_what_it_asks() {
    let home = tempfile::tempdir().unwrap();
    let scratch = home.path().join("scratch");
    let mut guard = watching(home.path());
    let looks = Arc::new(Mutex::new(Vec::new()));
    let (looked, beaten) = (Arc::clone(&looks), Arc::clone(&guard.beaten));
    guard.lookup_with(Arc::new(move |path| {
        let mut beaten = beaten.lock().unwrap();
        let said = [1.0e10, 2.0e10].map(|now| beaten.asks(now, By::Heartbeat).1);
        let look = (path.to_owned(), said.concat());
        looked.lock().unwrap().push(look);
        crate::pool::pool(path)
    }));
    let tick = crate::clock::Tick {
        wall: 0.0,
        monotonic: 0.0,
        suspended: 0.0,
        boot: String::new(),
    };
    guard.watch(&tick);
    let mounted = guard.watched.values().map(|disk| disk.path.clone()).next();
    let watched = looks.lock().unwrap().len();
    std::fs::remove_dir(&scratch).unwrap();
    std::os::unix::fs::symlink(&scratch, &scratch).unwrap();
    guard.watch(&tick);
    let looks = std::mem::take(&mut *looks.lock().unwrap());
    let warns = crate::WARNING_LEVEL;
    let misnamed = looks.iter().filter(|(asked, said)| {
        let asked = asked.display();
        let named = format!("{warns}disk-guard: {asked} hasn't answered a lookup for ");
        let unanswered = said.iter().filter(|line| line.contains("hasn't answered"));
        unanswered
            .map(|line| line.starts_with(&named))
            .collect::<Vec<bool>>()
            != [true]
    });
    let paths: Vec<_> = looks.iter().map(|(asked, _)| asked.clone()).collect();
    let (first, again) = paths.split_at(watched);
    let above = |asked: &PathBuf| *asked != scratch && Some(asked) != mounted.as_ref();
    let found = (misnamed.count(), first.first(), first.iter().any(above));
    assert_eq!(
        (found, again),
        ((0, Some(&scratch), true), mounted.as_slice()),
        "a look for a folder's disk wasn't named, at the second beat to find the step \
         out on it, as a lookup of the very path it asked; or the first watch's looks \
         didn't begin at the folder or asked no directory above it but where the disk \
         is mounted, or the second's weren't of that place alone: {looks:?}"
    );
}

// A step looks up which disk each folder lies on before it
// measures any. Held as out by nothing, the look left the
// heartbeat's thread to stamp the status all the while a folder
// wouldn't be looked up, the disk above it answering every beat:
// the beat made within a look asks no disk and writes nothing.
#[test]
fn the_heartbeats_thread_writes_nothing_while_the_step_looks_a_folder_up() {
    let (home, mut guard) = of_two_disks();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let asks = Arc::clone(&asked);
    guard.measure_with(Arc::new(move |path| {
        asks.lock().unwrap().push(path.to_owned());
        Ok(room(60))
    }));
    let written = home.path().join("status.json");
    let mut beat = guard.beats();
    let look = (Path::new("/one/cache"), Asking::Place);
    let within = super::held_as_out(&guard.beaten, look, || {
        beat();
        let asked = std::mem::take(&mut *asked.lock().unwrap());
        Ok((asked, heartbeat_of(&written)))
    });
    let held = guard.beaten.lock().unwrap().waits();
    beat();
    let after = (
        std::mem::take(&mut *asked.lock().unwrap()),
        heartbeat_of(&written).is_some(),
    );
    let both = vec![PathBuf::from("/one"), PathBuf::from("/two")];
    assert_eq!(
        (within.unwrap(), held, after),
        ((vec![], None), false, (both, true)),
        "the heartbeat's thread asked a disk or wrote a status while the step was out \
         looking a folder up; or the step was held as out once the look answered, or \
         a beat made then left a disk unasked or wrote no status"
    );
}

// The step gives up no measure, so it goes out whoever else is:
// behind the heartbeat's thread, first to a disk that won't
// answer, it left no beat to count that disk out, and the guard
// went silent with no line of which disk. The step says the
// heartbeat's measure as it goes, at its own measure and at a
// pacer's beat alike: of the disk beside it, again as it comes to
// ask that very disk, and of one a pacer's beats have named too,
// whose line says nothing of a step held beside the disk.
#[test]
fn a_step_that_follows_the_heartbeat_out_says_which_disk_that_thread_waits_on() {
    let (_home, guard) = of_two_disks();
    let mut beaten = guard.beaten.lock().unwrap();
    let (one, two) = (Path::new("/one"), Path::new("/two"));
    let alone = beaten.steps((one, Asking::Room), 90.0);
    beaten.returned(one, By::Step);
    beaten.begins(two, 100.0, By::Heartbeat);
    let follows = beaten.steps((one, Asking::Room), 103.0);
    beaten.returned(one, By::Step);
    let onto = beaten.steps((two, Asking::Room), 104.0);
    beaten.returned(two, By::Step);
    beaten.returned(two, By::Heartbeat);
    beaten.begins(two, 200.0, By::Heartbeat);
    let pacers = [
        beaten.begun(two, 203.0, By::Step),
        beaten.begun(one, 204.0, By::Step),
    ];
    beaten.returned(one, By::Step);
    beaten.returned(two, By::Heartbeat);
    beaten.begins(two, 300.0, By::Heartbeat);
    let named = [310.0, 320.0].map(|now| beaten.asks(now, By::Step).1.len());
    let after = beaten.steps((one, Asking::Room), 330.0);
    let warns = crate::WARNING_LEVEL;
    let unanswered = |lasted: &str, asks: &str| {
        format!(
            "{warns}disk-guard: /two hasn't answered the heartbeat's measure for \
             {lasted}, and the step now measures {asks} the guard does nothing, and \
             its status goes unstamped"
        )
    };
    let beside = "/one: while neither answers";
    assert_eq!(
        (alone, follows, onto, pacers, named, after),
        (
            None,
            Some(unanswered("3 s", beside)),
            Some(unanswered("4 s", "it too: until it answers")),
            [(false, None), (true, Some(unanswered("4 s", beside)))],
            [0, 1],
            Some(unanswered("30 s", beside))
        ),
        "a step that went out with nobody else out said a line; or one that went out \
         behind the heartbeat's thread, at its own measure or a pacer's beat, didn't \
         say which disk that thread waits on and which it asks, and again as it came \
         to ask that very disk; or a pacer's beat measured a disk the heartbeat's \
         thread is out on; or the step said nothing of a measure a pacer's second \
         beat had named"
    );
}

/// What the heartbeat's thread keeps in `guard`'s state, file by
/// file: before any beat, after a first beat the step goes out
/// within, and after the beat made once it has answered. The step
/// goes out as that first beat's second measure is made, so the
/// beat comes to its keepers with one disk read and a day's least
/// owed, on real folders that say which disk they are on.
fn kept_through_a_step_out(home: &Path, mut guard: Guard) -> [BTreeMap<String, Vec<u8>>; 3] {
    let state = guard.state().to_owned();
    guard.watched.clear();
    for disk in [1, 2] {
        let path = home.join(format!("disk-{disk}"));
        std::fs::create_dir(&path).unwrap();
        let watched = watched_at(path.to_str().unwrap(), Band::Healthy, Some(room(50)));
        guard.watched.insert(disk, watched);
    }
    let status = guard.status(0.0);
    guard.beaten.lock().unwrap().status = Some(status);
    let kept = || -> BTreeMap<_, _> {
        let files = std::fs::read_dir(&state).into_iter().flatten().flatten();
        let read = |file: std::fs::DirEntry| {
            let name = file.file_name().to_string_lossy().into_owned();
            Some((name, std::fs::read(file.path()).ok()?))
        };
        files.filter_map(read).collect()
    };
    let held = Path::new("/held");
    let (beaten, made) = (Arc::clone(&guard.beaten), AtomicU32::new(0));
    guard.measure_with(Arc::new(move |_| {
        if made.fetch_add(1, Ordering::Relaxed) == 1 {
            beaten.lock().unwrap().steps((held, Asking::Room), 0.0);
        }
        Ok(room(60))
    }));
    let mut beat = guard.beats();
    let before = kept();
    beat();
    let within = kept();
    guard.beaten.lock().unwrap().returned(held, By::Step);
    beat();
    [before, within, kept()]
}

// What the heartbeat's thread keeps beside the status lies in the
// guard's state, on a disk it watches and as likely the one that
// holds the step. Kept all the same while the step was out, that
// thread went out on the disk under no measure, before the second
// beat that names it. Each keeper is held to it with something to
// keep: an account's guard keeps a day's least and swap's most,
// the machine's a day's least and what its disks were written.
#[test]
fn the_heartbeats_thread_keeps_nothing_while_the_step_is_out() {
    use crate::config::Scope;
    let swapped = "SwapTotal: 2048 kB\nSwapFree: 1024 kB\n";
    let stat = "5 0 80 9 7 0 4096 11 0 20 30 3 0 8192 4 2 1\n";
    let kept = [Scope::User, Scope::System].map(|scope| {
        let home = tempfile::tempdir().unwrap();
        let (processes, disk) = (
            home.path().join("proc"),
            home.path().join("sys/block/nvme0n1"),
        );
        for folder in [&processes.join("sys/kernel/random"), &disk] {
            std::fs::create_dir_all(folder).unwrap();
        }
        std::fs::write(processes.join("meminfo"), swapped).unwrap();
        std::fs::write(processes.join("sys/kernel/random/boot_id"), "one\n").unwrap();
        std::fs::write(disk.join("stat"), stat).unwrap();
        std::os::unix::fs::symlink("../../nvme0", disk.join("device")).unwrap();
        let mut guard = watching(home.path());
        guard.config.scope = scope;
        let [before, within, after] = kept_through_a_step_out(home.path(), guard);
        let after: Vec<_> = after
            .into_keys()
            .filter(|file| !before.contains_key(file))
            .collect();
        (within == before, after)
    });
    let files = |kept: [&str; 2]| (true, kept.map(str::to_owned).to_vec());
    assert_eq!(
        kept,
        [
            files([crate::least::FILE, crate::swap::FILE]),
            files([crate::least::FILE, crate::written::FILE])
        ],
        "the heartbeat's thread wrote into the guard's state at a beat the step went \
         out within, an account's guard or the machine's; or kept no day's least, \
         swap's most or what the disks were written at the beat made once the step \
         had answered"
    );
}

// What the heartbeat's thread keeps lies in the guard's state, and
// a write there that doesn't return holds that thread under no
// measure: a step that went out after it found nobody out and
// said nothing, and where its disk didn't answer either, no thread
// was left to name one. The keepers are held as out on the state
// for as long as they keep, so the step says as it goes that the
// heartbeat's write is out, and are held so no longer once they
// are done. The beat is held inside swap's keeper by what it
// reads: a pipe, which opens for a write only once that thread
// reads it.
#[cfg(target_os = "linux")]
#[test]
fn what_the_heartbeats_thread_keeps_is_held_as_out_on_the_guards_state() {
    use rustix::fs::{CWD, Mode, OFlags, mkfifoat, open};
    use std::io::Write;
    let (home, guard) = of_two_disks();
    let meminfo = home.path().join("proc/meminfo");
    std::fs::create_dir_all(meminfo.parent().unwrap()).unwrap();
    mkfifoat(CWD, &meminfo, Mode::RUSR | Mode::WUSR).unwrap();
    let (mut beat, read) = (guard.beats(), meminfo.clone());
    let (written, waits) = std::sync::mpsc::channel::<()>();
    let beating = std::thread::spawn(move || {
        let unwound = catch_unwind(AssertUnwindSafe(&mut beat)).is_err();
        // For a beat that read no swap, or unwound: a reader held
        // until the case has written, so the case fails and
        // doesn't wait for good.
        let reader = open(&read, OFlags::RDONLY | OFlags::NONBLOCK, Mode::empty());
        waits.recv().ok();
        drop(reader);
        unwound
    });
    let mut swapped = std::fs::OpenOptions::new()
        .write(true)
        .open(&meminfo)
        .unwrap();
    let (one, state) = (Path::new("/one"), guard.state());
    let within = guard.beaten.lock().unwrap().steps((one, Asking::Room), 0.0);
    guard.beaten.lock().unwrap().returned(one, By::Step);
    let wrote = swapped.write_all(b"SwapTotal: 2048 kB\nSwapFree: 1024 kB\n");
    drop(swapped);
    written.send(()).ok();
    let unwound = beating.join().unwrap();
    let after = guard.beaten.lock().unwrap().returned(state, By::Heartbeat);
    let kept = state.join(crate::swap::FILE).exists();
    let said = format!(
        "disk-guard: the heartbeat's write into {} is out as the step measures /one: \
         should neither answer, the guard does nothing, and its status goes unstamped",
        state.display()
    );
    assert_eq!(
        (within, wrote.is_ok(), after.is_none(), kept, unwound),
        (Some(said), true, true, true, false),
        "a step that went out while the heartbeat's thread kept swap's most didn't \
         say that thread's write into the guard's state was out; or the beat read \
         no swap; or its keeping was held as out once it was done, or kept nothing; \
         or the beat unwound"
    );
}

// What the heartbeat's thread keeps is let go as it leaves, by a
// keeper's unwinding as by its end: left held as out on the
// state, every later step said that thread's write was out, with
// no write made.
#[test]
fn what_the_heartbeats_thread_keeps_is_let_go_where_a_keeper_unwinds() {
    let (_home, guard) = of_two_disks();
    let (state, mut began) = (guard.state(), false);
    let unwound = catch_unwind(AssertUnwindSafe(|| {
        let kept = Beaten::keeps(&guard.beaten, state, |_| ());
        began = kept.is_some();
        std::panic::resume_unwind(Box::new("a keeper unwinds, as the case means"));
    }));
    let held = guard.beaten.lock().unwrap().returned(state, By::Heartbeat);
    assert_eq!(
        (began, unwound.is_err(), held.is_some()),
        (true, true, false),
        "the heartbeat's thread wasn't held as out on the state as it began to \
         keep; or its keeper didn't unwind; or it was held as out once it had"
    );
}

// A pass at rest feels its disk through a small synced write in
// the guard's state, once a second, and waits there with nothing
// else to do. Held as out by nothing, a state that stopped taking
// writes held the pass with the heartbeat's thread stamping the
// status as at work, and no line named a disk. The probe's opening
// and each of its writes is the step's own asking: behind a
// measure of the heartbeat's long out, each warns of it, as that
// measure's answer then tells.
#[cfg(target_os = "linux")]
#[test]
fn a_resting_passs_probe_is_held_as_out_on_the_guards_state() {
    let (home, guard) = of_two_disks();
    std::fs::create_dir_all(guard.state()).unwrap();
    let silent = Path::new("/one");
    let warned = |asks: &mut dyn FnMut()| {
        (guard.beaten.lock().unwrap()).begins(silent, 0.0, By::Heartbeat);
        asks();
        let out = guard.beaten.lock().unwrap().returned(silent, By::Heartbeat);
        out.and_then(|out| out.answered(1.0, None)).is_some()
    };
    let mut probe = None;
    let opened = warned(&mut || probe = guard.probe(home.path()));
    let mut synced = None;
    let wrote = warned(&mut || synced = probe.as_mut().and_then(|probe| probe.sync()));
    assert_eq!(
        (opened, wrote, synced.is_some()),
        (true, true, true),
        "a pass's probe was opened in the guard's state, or wrote there, held as \
         out by nothing: the step that did so behind a measure of the heartbeat's \
         long out didn't warn of it; or the probe wasn't made, or didn't write"
    );
}

// The step's own goes out on a disk whoever else is, so two may be
// out on one disk, and each returns as its own: taken for the
// heartbeat's, the step's answer left the step held as out for
// good, the status unstamped under a guard at work, and the
// heartbeat's thread free to ask a disk it is out on already.
#[test]
fn a_measure_that_returns_leaves_anothers_of_the_same_disk_out() {
    let (_home, mut guard) = of_two_disks();
    let one = Path::new("/one");
    guard.measure_with(Arc::new(|_| Ok(room(60))));
    let began = guard.beaten.lock().unwrap().begins(one, 0.0, By::Heartbeat);
    guard.space(one).unwrap();
    let mut beaten = guard.beaten.lock().unwrap();
    let (held, out) = (
        beaten.waits(),
        beaten.returned(one, By::Heartbeat).is_some(),
    );
    assert_eq!(
        (began, held, out),
        (true, false, true),
        "the heartbeat's thread didn't go out on the disk; or the step's measure of \
         it, made and answered meanwhile, left the step held as out, or took the \
         heartbeat's with it as it returned"
    );
}

// A measure that unwinds returns no answer to take: left held as
// out, the step's own kept the heartbeat's thread from every write
// for as long as the guard ran.
#[test]
fn a_steps_measure_that_unwinds_is_held_as_out_no_longer() {
    let (_home, mut guard) = of_two_disks();
    guard.measure_with(Arc::new(|_| {
        panic!("the measure unwinds, as the case means")
    }));
    let unwound = catch_unwind(AssertUnwindSafe(|| guard.space(Path::new("/one")))).is_err();
    let held = guard.beaten.lock().unwrap().waits();
    assert_eq!(
        (unwound, held),
        (true, false),
        "the step's measure didn't unwind, or was held as out once it had"
    );
}

// Nothing joins the heartbeat's thread, so a beat that unwound
// ended it unseen: a guard at work had no heartbeat after, and its
// status went unstamped through every long step.
#[test]
fn a_heartbeat_that_unwinds_is_followed_by_the_next() {
    let made = Arc::new(AtomicU32::new(0));
    let makes = Arc::clone(&made);
    let mut beat: Beat = Box::new(move || {
        let nth = makes.fetch_add(1, Ordering::Relaxed);
        assert!(nth > 0, "the first beat unwinds, as the case means it to");
    });
    beat_on(&mut beat);
    beat_on(&mut beat);
    assert_eq!(
        made.load(Ordering::Relaxed),
        2,
        "a beat that unwound took the heartbeat's thread with it, and none was made after"
    );
}

// A run's line weighs its last eight beats, and the next of its
// level is due a gap on from the line, its warnings begun anew
// by eight quiet beats. Named next at twice the beats so far,
// the crawl behind a folder that held the step through four
// beats was named at its first beat and its sixth. Weighed with
// the quiet beats before it, or named at a gap its lines had
// doubled, the crawl behind a survey was said plainly for as
// long as it had lasted, or as its run had said lines.
#[test]
fn the_crawl_behind_quiet_beats_is_warned_of_at_its_fifth_beat() {
    let (_home, guard) = of_two_disks();
    let beaten = || guard.beaten.lock().unwrap();
    // The beat numbered `at`, thirty seconds after the one before,
    // which finds the step out on a folder of its own where `out`,
    // and what it says that isn't of one asking.
    let beat = |at: u32, out: bool| {
        let (folder, now) = (PathBuf::from(format!("/{at}")), f64::from(at) * 30.0);
        if out {
            beaten().steps((&folder, Asking::Place), now);
        }
        let mut said = beaten().asks(now + 9.0, By::Heartbeat).1;
        if out {
            beaten().returned(&folder, By::Step).unwrap();
        }
        said.retain(|line| !line.contains(" hasn't answered "));
        said.into_iter().map(move |line| (at, line))
    };
    let held = Path::new("/held");
    beaten().steps((held, Asking::Place), 0.0);
    let mut said: Vec<(u32, String)> = (0..4).flat_map(|at| beat(at, false)).collect();
    beaten().returned(held, By::Step).unwrap();
    let quiet = |at: &u32| *at == 11 || (13..32).contains(at) || (41..51).contains(at);
    said.extend((4..56).flat_map(|at| beat(at, !quiet(&at))));
    drop(Beaten::stepped(&guard.beaten));
    said.extend(beat(56, false));
    let run = |level: &str, (out, beats): (u32, u32), lasted: &str, at: u32| {
        let line = format!(
            "{level}disk-guard: the heartbeat's thread found the step out at {out} of \
             its last {beats} beats, the step's thread having reached neither its \
             status nor a beat of a pass for at least {lasted}: it is out now on a \
             lookup of /{at}, for 9 s"
        );
        (at, line)
    };
    let ended = "disk-guard: the heartbeat's thread finds the step's thread reached its \
                 status or a beat of a pass again, 28 m after it first found the \
                 step out";
    let warns = crate::WARNING_LEVEL;
    let expected = vec![
        run(warns, (5, 5), "2 m", 4),
        run(warns, (7, 7), "3 m", 6),
        run(warns, (8, 8), "5 m", 10),
        run("", (2, 8), "16 m 30 s", 33),
        run("", (4, 8), "17 m 30 s", 35),
        run(warns, (5, 8), "18 m", 36),
        run(warns, (7, 8), "19 m", 38),
        run("", (2, 8), "26 m", 52),
        run(warns, (5, 8), "27 m 30 s", 55),
        (56, ended.to_owned()),
    ];
    assert_eq!(
        said, expected,
        "the crawl behind a folder that held the step through four beats wasn't \
         named at its first beat, two beats on and four beats on from that, each \
         line counting the run's last eight beats, or all it had had; or the \
         crawl behind nineteen quiet beats, after three warnings, wasn't said \
         plainly at its second and fourth beats, as two and four of eight, and \
         warned of at its fifth and two beats on; or the crawl behind ten quiet \
         beats more wasn't said plainly once, its plain lines' gap grown, and \
         warned of at its fifth; or the run's end wasn't said"
    );
}
