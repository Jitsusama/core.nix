//! A writer found frozen with nothing remembering it: which disk it
//! is held for is a guess, made as it is taken and again before it
//! is thawed.

use super::Watched;
use super::outage::SAID_AGAIN;
use super::running::Running;
use crate::WARNING_LEVEL;
use crate::band::Band;
use crate::clock::Tick;
use crate::state::Memory;
use crate::writers::{self, Frozen};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Whether a disk of the band `known`, or one nothing has measured
/// where none is, has the room a frozen writer is thawed for.
pub(super) fn has_room(known: Option<Band>) -> bool {
    known.is_some_and(|band| band < Band::NearlyFull)
}

/// The watched disk process `pid` has a file open on that most holds
/// a writer frozen: one known critically full, then one known nearly
/// full, then one nothing has measured, then the fullest of the
/// rest. One nothing has measured ranks over a roomy one: taken for
/// the healthy one it starts as, it lost to that one. With it, why
/// the process may have a file open on another, where it may
/// (`Running::walked_on`).
fn fullest<'a>(
    running: &Running,
    watched: &'a BTreeMap<u64, Watched>,
    pid: u32,
) -> (Option<&'a Watched>, Option<String>) {
    let (open, unread) = running.walked_on(pid, watched);
    let disks = watched.iter().filter(|(disk, _)| open.contains(disk));
    let fullest = disks.max_by_key(|(_, disk)| match disk.known_band() {
        Some(short) if short >= Band::NearlyFull => (2, Some(short)),
        None => (1, None),
        known => (0, known),
    });
    (fullest.map(|(_, fullest)| fullest), unread)
}

/// The record of `sample`, found frozen in `unit` with nothing
/// remembering it: its disk the fullest it has a file open on, or
/// none where it has none open, and marked as a guess.
pub(super) fn taken_as_frozen(
    running: &Running,
    watched: &BTreeMap<u64, Watched>,
    unit: String,
    sample: &writers::Sample,
    wall: f64,
) -> Frozen {
    let (fullest, _) = fullest(running, watched, sample.pid);
    let path = fullest.map(|disk| disk.path.clone());
    Frozen {
        unit,
        pid: sample.pid,
        start: sample.start,
        name: sample.name.clone(),
        path: path.unwrap_or_default(),
        at: wall,
        unrecorded: true,
    }
}

/// Whether `frozen`, whose disk has room, is held on all the same.
/// One taken with no record is thawed only once every watched disk
/// it has a file open on has room: while one is nearly full,
/// critically full or measured by nothing it stays frozen, and its
/// record moves to the fullest of them, for what tells of it to
/// name. Held for the one disk guessed, either guess let a writer
/// go wrongly: thawed as a nearly full disk eased, onto an unmeasured
/// one it was frozen for, or as an unmeasured disk read roomy, onto
/// the nearly full one a remembered freeze still holds a writer for;
/// and a writer in a scope of the guard's is never frozen again. A
/// writer wrongly held is one its owner can thaw. One frozen with a
/// record keeps the disk it was frozen for. Only the writer's own
/// files are read, and only while the process of its pid may be the
/// writer still: a pid come round again to another process has no
/// file of the writer's to read, nor has a writer gone or a zombie,
/// whatever the others of its scope have open, so each holds nothing
/// on. A start that won't read may be the writer's, as when
/// descriptors run short, so its files are asked for all the same:
/// taken for another's, one failed read thawed the writer for good.
/// Its files may not read then either. Where a fault of the moment
/// keeps the guard from them, none it did read is on a short disk
/// and a disk watched is short, the writer may have one open there,
/// and stays frozen where it is until they read: read as having
/// none, a guard out of open files thawed it onto the disk it was
/// frozen for. With room on every disk watched, wherever the file
/// lies has room, and the writer is thawed. The hold is said as it
/// begins and a day on, as an outage that lasts is, by the time
/// `memory` keeps of it, and not at each step: a step whose files
/// read keeps that time, so one that fails after says nothing new.
pub(super) fn holds_on(
    frozen: &mut Frozen,
    (running, watched): (&Running, &BTreeMap<u64, Watched>),
    memory: &mut Memory,
    tick: &Tick,
) -> bool {
    if !may_hold(frozen, &running.processes) {
        return false;
    }
    let short = |disk: &&Watched| !has_room(disk.known_band());
    let (fullest, unread) = fullest(running, watched, frozen.pid);
    if let Some(short) = fullest.filter(short) {
        // Said before the guard asks whether it is frozen still, so of
        // what the guard does and not of how the writer stands.
        say!("{}", held_on(&frozen.unit, short));
        frozen.path.clone_from(&short.path);
        memory.files_unread.remove(&frozen.unit);
        return true;
    }
    // A file unread may lie on any disk watched, so it holds only
    // where one of them is short.
    let Some(why) = unread.filter(|_| watched.values().any(|disk| short(&disk))) else {
        return false;
    };
    let said = memory.files_unread.get(&frozen.unit).map(|(said, _)| *said);
    let said = said.filter(|said| tick.wall - said < SAID_AGAIN);
    let said = said.unwrap_or_else(|| {
        say!("{}", held_unread(&frozen.unit, &why));
        tick.wall
    });
    let asked = (said, tick.monotonic);
    memory.files_unread.insert(frozen.unit.clone(), asked);
    true
}

/// When the files of the writer in `unit` were last asked for and
/// wouldn't read, by the monotonic clock. They are asked for again a
/// minute on, as a thaw refused is tried: each ask opens every file
/// its writer has open, which a guard short of open files did at
/// every five-second step.
pub(super) fn unread_since(memory: &Memory, unit: &str) -> Option<f64> {
    memory.files_unread.get(unit).map(|(_, asked)| *asked)
}

/// What the log says of the writer in `unit` held on while `why`
/// keeps its open files from being read, asking for a hand: the
/// guard can't say when they will read.
fn held_unread(unit: &str, why: &str) -> String {
    format!(
        "{WARNING_LEVEL}disk-guard: {unit}, taken as frozen with no record, isn't thawed \
         while its open files won't read ({why}); `systemctl --user thaw {unit}` thaws it \
         by hand"
    )
}

/// Whether the files `frozen` has open say which disks hold it:
/// taken with no record, and of a pid that may be the writer's still.
fn may_hold(frozen: &Frozen, processes: &Path) -> bool {
    let anothers = |start: Option<u64>| start != Some(frozen.start);
    frozen.unrecorded && !crate::sys::started(processes, frozen.pid).is_ok_and(anothers)
}

/// The watched disks `frozen` waits on beside the one it is frozen
/// for, for a pass on the disk `but` that gives way to its thaw:
/// each other one it has a file open on, where [`holds_on`] would
/// read them, one nothing has measured among them. The pass's own
/// disk is left out, which has room where the pass gives way to a
/// thaw at all. Its files are walked once for all the disks.
pub(super) fn also_on(
    frozen: &Frozen,
    running: &Running,
    watched: &BTreeMap<u64, Watched>,
    but: u64,
) -> Vec<PathBuf> {
    if !may_hold(frozen, &running.processes) {
        return Vec::new();
    }
    let open = running.open_on(frozen.pid, watched);
    let held = |(disk, other): (&u64, &Watched)| {
        let held = *disk != but && other.path != frozen.path && open.contains(disk);
        held.then(|| other.path.clone())
    };
    watched.iter().filter_map(held).collect()
}

/// What the log says of the writer in `unit` held on for `short`:
/// what its thaw waits for, which is a measure where the step read
/// none of the disk, and how its owner thaws it by hand. A disk
/// held as last measured stays in its band until a measure reads,
/// as one nothing has measured stays unknown: said to wait for room
/// alone, either sent its owner to free room the guard can't see.
fn held_on(unit: &str, short: &Watched) -> String {
    let path = short.path.display();
    let waits = match short.as_left() {
        Some(_) => "has room",
        None => "is measured and has room",
    };
    format!(
        "disk-guard: {unit}, taken as frozen with no record, isn't thawed until {path} \
         {waits}; `systemctl --user thaw {unit}` thaws it by hand"
    )
}

#[cfg(all(test, target_os = "linux"))]
mod unread;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::super::Watched;
    use super::super::put_off::tests::{HalfAway, UNIT, at, writer};
    use super::super::runaways::thaw;
    use super::super::tests::{running, watched_at, watching};
    use super::{also_on, held_on, holds_on, taken_as_frozen};
    use crate::band::Band::{self, CriticallyFull, Filling, Healthy, NearlyFull};
    use crate::band::Space;
    use crate::journal::Journal;
    use crate::state::{Memory, PutOff};
    use crate::writers::{Frozen, Sample};
    use std::collections::BTreeMap;
    use std::path::{Path, PathBuf};

    const ROOM: Space = Space {
        total: 1000,
        free: 200,
        btrfs: None,
    };

    /// Two files this process holds open, each on a filesystem of its
    /// own, and the disks watched: `/first` and `/second` where the
    /// files are, and `/third`, critically full, where this process
    /// has no file open.
    struct Disks {
        _open: (tempfile::NamedTempFile, std::fs::File),
        watched: BTreeMap<u64, Watched>,
    }

    impl Disks {
        /// With `/first` and `/second` each in the band a step
        /// measured, or measured by nothing where none. `/third`'s
        /// number is the last, which equals fall to, and no device's.
        fn in_bands(first: Option<Band>, second: Option<Band>) -> Disks {
            let open = (
                tempfile::NamedTempFile::new().unwrap(),
                std::fs::File::open("/proc/self/stat").unwrap(),
            );
            let device = |path: &Path| crate::pool::pool(path).unwrap();
            let devices = (device(open.0.path()), device(Path::new("/proc/self/stat")));
            let disk = |path: &str, band: Option<Band>| {
                watched_at(path, band.unwrap_or(Healthy), band.map(|_| ROOM))
            };
            let watched = BTreeMap::from([
                (devices.0, disk("/first", first)),
                (devices.1, disk("/second", second)),
                (u64::MAX, disk("/third", Some(CriticallyFull))),
            ]);
            Disks {
                _open: open,
                watched,
            }
        }

        /// With `/first` left in `band` by a pass since its step's
        /// measure, or since the last that read.
        fn left(mut self, band: Band) -> Disks {
            let first = |disk: &&mut Watched| disk.path == Path::new("/first");
            if let Some(disk) = self.watched.values_mut().find(first) {
                disk.left = Some((ROOM, band));
            }
            self
        }

        /// The number of the disk at `path`.
        fn device(&self, path: &str) -> u64 {
            let named = |(_, disk): &(&u64, &Watched)| disk.path == Path::new(path);
            *self.watched.iter().find(named).unwrap().0
        }

        /// The record of this process, found frozen with none.
        fn taken(&self) -> Frozen {
            let pid = std::process::id();
            let start = crate::sys::started(Path::new("/proc"), pid).unwrap();
            let sample = Sample {
                pid,
                start: start.unwrap(),
                parent: 0,
                uid: 0,
                name: "dd".to_owned(),
                written: 0,
                cgroup: None,
            };
            taken_as_frozen(
                &running(Path::new("/proc")),
                &self.watched,
                UNIT.to_owned(),
                &sample,
                0.0,
            )
        }
    }

    // A disk nothing has measured starts as healthy, which stands for
    // no measure: ranked by that it lost to a roomy disk beside it.
    // The record names the fullest, for what tells of the writer.
    #[test]
    fn a_writer_taken_as_frozen_is_held_for_the_fullest_disk_it_has_a_file_open_on() {
        let (critical, nearly) = (Some(CriticallyFull), Some(NearlyFull));
        let (filling, healthy) = (Some(Filling), Some(Healthy));
        let pairs = [
            (critical, nearly),
            (critical, None),
            (nearly, None),
            (None, filling),
            (None, healthy),
            (nearly, filling),
            (filling, healthy),
        ];
        // Each pair both ways round, since which is asked first is
        // by the device's number.
        let held = pairs.map(|(fuller, other)| {
            let taken = |first, second| Disks::in_bands(first, second).taken();
            let (one, other) = (taken(fuller, other), taken(other, fuller));
            (one.path, other.path, one.unrecorded && other.unrecorded)
        });
        let expected = pairs.map(|_| (PathBuf::from("/first"), PathBuf::from("/second"), true));
        assert_eq!(
            held, expected,
            "a writer with files open on two disks isn't held for the one known critically \
             full, then the one nearly full, then the one nothing has measured, then the \
             fuller of two with room, whichever of each pair has the lower number; or is \
             held for a disk it has no file open on, or isn't marked as taken with no record"
        );
    }

    // The band is the newest known: what a pass of the adopting step
    // left, and for a disk the step couldn't measure what was last
    // left of it.
    #[test]
    fn a_disk_ranks_for_a_writer_taken_as_frozen_by_the_band_last_known_of_it() {
        let eased = Disks::in_bands(Some(CriticallyFull), None).left(Healthy);
        let unread = Disks::in_bands(None, Some(NearlyFull)).left(CriticallyFull);
        assert_eq!(
            (eased.taken().path, unread.taken().path),
            (PathBuf::from("/second"), PathBuf::from("/first")),
            "a disk a pass left healthy outranked one nothing has measured by the band its \
             step read, or a disk last left critically full that its step couldn't measure \
             ranked under a nearly full one"
        );
    }

    // A take, a thaw's hold and a pass's wait need only which
    // watched disks a writer is on, so each ends its walk once a
    // file is found on each, and walks once for them all. Walked
    // whole at any of the three, a file past the last it needed,
    // on a disk that wouldn't answer, held that one off; and
    // walked for each disk in turn, a writer was walked whole
    // once more for every disk it has nothing open on.
    #[test]
    fn a_take_a_hold_and_a_wait_each_end_the_walk_once_each_watched_disk_is_found() {
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("file");
        let open = ["3", "4", "5"].map(|link| (link, file.as_path()));
        let walked = super::super::running::tests::writer;
        let (running, looked) = walked(home.path(), &open, |_| Ok(7));
        // Its stat, which says it started at the tick the sample did.
        let stat = format!("700 (dd) S{} 1", " 0".repeat(18));
        std::fs::write(home.path().join("proc/700/stat"), stat).unwrap();
        let seven = || (7, watched_at("/seven", NearlyFull, Some(ROOM)));
        let eight = (8, watched_at("/eight", Healthy, Some(ROOM)));
        let looks = || std::mem::take(&mut *looked.lock().unwrap()).len();
        let sample = Sample {
            pid: 700,
            start: 1,
            parent: 0,
            uid: 0,
            name: "dd".to_owned(),
            written: 0,
            cgroup: None,
        };
        let read = |watched: &BTreeMap<u64, Watched>| {
            let mut taken = taken_as_frozen(&running, watched, UNIT.to_owned(), &sample, 0.0);
            let take = looks();
            let by = (&running, watched);
            let stays = holds_on(&mut taken, by, &mut Memory::default(), &at(0.0));
            let thaw = looks();
            let also = also_on(&taken, &running, watched, 9);
            (taken.path, take, stays, thaw, also, looks())
        };
        let alone = read(&BTreeMap::from([seven()]));
        let lay = PathBuf::from("/seven");
        assert_eq!(
            [alone, read(&BTreeMap::from([seven(), eight]))],
            [
                (lay.clone(), 1, true, 1, Vec::new(), 1),
                (lay, 3, true, 3, Vec::new(), 3)
            ],
            "a writer with three files on a watched disk, nearly full, wasn't taken \
             for it, or held on it; or with that the one disk watched, a take, a \
             hold or a pass's wait looked up more of its files than the first; or \
             with a second watched that it has nothing open on, one of them didn't \
             look up each of its files once"
        );
    }

    /// Where the writer of this process's pid, taken with no record
    /// and held for `/first`, now healthy, is held after a thaw with
    /// `/second` as given, who runs read under `processes` and the
    /// memory changed by `change` first: nowhere once thawed.
    fn held_after(
        processes: &Path,
        second: Option<Band>,
        change: impl FnOnce(&mut Memory),
    ) -> Option<PathBuf> {
        held_with(processes, (Healthy, second), change)
    }

    /// As [`held_after`], with `/first` in the band given.
    fn held_with(
        processes: &Path,
        (first, second): (Band, Option<Band>),
        change: impl FnOnce(&mut Memory),
    ) -> Option<PathBuf> {
        let disks = Disks::in_bands(Some(first), second);
        let frozen = Frozen {
            path: PathBuf::from("/first"),
            ..disks.taken()
        };
        let mut memory = Memory {
            frozen: vec![frozen],
            ..Memory::default()
        };
        change(&mut memory);
        let mut journal = Journal::new(Path::new("/nonexistent/disk-guard/journal"), 0);
        let by = (&running(processes), &disks.watched);
        thaw(&mut HalfAway, by, &mut memory, &mut journal, &at(3600.0));
        let its = |held: &&Frozen| held.unit == UNIT;
        memory.frozen.iter().find(its).map(|held| held.path.clone())
    }

    // Which disk such a writer was frozen for is a guess, and held
    // for the one guessed it was let go wrongly either way: thawed as
    // a nearly full disk eased, onto an unmeasured one, or as an
    // unmeasured one read roomy, onto the nearly full one a
    // remembered freeze still holds for. One frozen with a record
    // keeps its one disk.
    #[test]
    fn a_writer_taken_with_no_record_is_thawed_once_every_disk_it_writes_on_has_room() {
        let taken = |second| held_after(Path::new("/proc"), second, |_| {});
        let recorded = |memory: &mut Memory| memory.frozen[0].unrecorded = false;
        let second = PathBuf::from("/second");
        assert_eq!(
            [
                taken(None),
                taken(Some(NearlyFull)),
                taken(Some(CriticallyFull)),
                taken(Some(Filling)),
                held_after(Path::new("/proc"), Some(CriticallyFull), recorded),
            ],
            [
                Some(second.clone()),
                Some(second.clone()),
                Some(second),
                None,
                None,
            ],
            "a writer taken with no record wasn't held on, with its record moved, for a \
             disk it writes on that nothing has measured or that is nearly or critically \
             full; or was held with every disk it writes on roomy, for a critically full \
             disk it has no file open on; or one frozen with a record was held for \
             another disk than its own"
        );
    }

    // A pid comes round again, and the files of the process that has
    // it now say nothing of the writer. A start that won't read, as
    // with descriptors short, may be the writer's still: taken for
    // another's, one failed read thawed for good a writer with a
    // file open on a full disk, as one in a scope of the guard's is
    // never frozen again.
    #[test]
    fn a_writer_is_held_on_by_its_own_files_and_by_them_still_where_its_start_wont_read() {
        let another = |memory: &mut Memory| memory.frozen[0].start += 1;
        // A folder where the stat belongs reads as neither text nor
        // gone, beside the files this process has open.
        let unread = tempfile::tempdir().unwrap();
        let its = unread.path().join(std::process::id().to_string());
        std::fs::create_dir_all(its.join("stat")).unwrap();
        std::os::unix::fs::symlink("/proc/self/fd", its.join("fd")).unwrap();
        // No stat at all reads as a writer gone, whose files, were
        // any listed still, are nobody's.
        let gone = tempfile::tempdir().unwrap();
        let its = gone.path().join(std::process::id().to_string());
        std::fs::create_dir_all(&its).unwrap();
        std::os::unix::fs::symlink("/proc/self/fd", its.join("fd")).unwrap();
        assert_eq!(
            (
                held_after(Path::new("/proc"), Some(CriticallyFull), another),
                held_after(unread.path(), Some(CriticallyFull), |_| {}),
                held_after(gone.path(), Some(CriticallyFull), |_| {}),
            ),
            (None, Some(PathBuf::from("/second")), None),
            "a writer whose pid is another process's now was held on by that one's files; \
             or one whose start wouldn't read, with a file open on a critically full \
             disk, was thawed as another's; or one gone was held on by files listed still"
        );
    }

    // A pass ends for a thaw its step makes, and the step makes
    // none while another disk the writer has a file open on is
    // short: named to the pass, each is measured before it gives
    // way. Read as `holds_on` reads them: of a writer taken with no
    // record, whose pid is its own still.
    #[test]
    fn a_writer_taken_with_no_record_waits_on_each_other_disk_it_has_a_file_open_on() {
        let disks = Disks::in_bands(Some(NearlyFull), Some(Healthy));
        let (taken, proc) = (disks.taken(), running(Path::new("/proc")));
        let also =
            |frozen: &Frozen, but: &str| also_on(frozen, &proc, &disks.watched, disks.device(but));
        let recorded = Frozen {
            unrecorded: false,
            ..taken.clone()
        };
        let another = Frozen {
            start: taken.start + 1,
            ..taken.clone()
        };
        assert_eq!(
            [
                also(&taken, "/third"),
                also(&taken, "/second"),
                also(&recorded, "/third"),
                also(&another, "/third"),
            ],
            [vec![PathBuf::from("/second")], vec![], vec![], vec![]],
            "a writer taken with no record for /first, with a file open on /second and \
             none on /third, isn't said to wait on /second alone; or waits on the disk \
             of the pass itself, or as one frozen with a record, or as one whose pid \
             is another process's now"
        );
        // The step holds a writer for a disk nothing has measured,
        // which is beside no pass: named all the same, the pass finds
        // it isn't beside it and gives no way.
        let unmeasured = Disks::in_bands(Some(NearlyFull), None);
        let third = unmeasured.device("/third");
        assert_eq!(
            also_on(&taken, &proc, &unmeasured.watched, third),
            vec![PathBuf::from("/second")],
            "a disk nothing has measured, which the writer has a file open on, isn't \
             among those it waits on, though its step holds the writer for it"
        );
    }

    // The read opens every file a writer has open, so the disks it
    // waits on are read only for a pass that could give way to its
    // thaw: one under nearly full, beside a disk nearly full as it
    // began. Each writer frozen for the disk is read as its own:
    // read as the first alone, the second waited on the first's
    // disks, or on none of its own; and as one frozen for that
    // disk, where the record holds another disk's writer before
    // it. A disk nothing has measured is waited on and beside no
    // pass; and one given way to already is given way to by none,
    // so no writer frozen for it is read.
    #[test]
    fn the_disks_a_writer_waits_on_are_read_only_for_a_pass_that_could_give_way_to_its_thaw() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = watching(home.path());
        guard.processes = PathBuf::from("/proc");
        let mut waited = |first: Band, second: Option<Band>, pass: Band, given: bool| {
            let disks = Disks::in_bands(Some(first), second);
            let taken = Frozen {
                path: PathBuf::from("/first"),
                ..disks.taken()
            };
            let recorded = Frozen {
                unrecorded: false,
                ..taken.clone()
            };
            let anothers = Frozen {
                path: PathBuf::from("/second"),
                ..recorded.clone()
            };
            guard.memory.frozen = vec![anothers, recorded, taken];
            let (third, held) = (disks.device("/third"), disks.device("/first"));
            guard.watched = disks.watched;
            if given {
                let disk = guard.watched.get_mut(&held).unwrap();
                disk.space = disk.measured(&at(0.0), Err(std::io::Error::other("unread")));
                guard.gave_way(Some(&crate::giving_way::Way::Short(PathBuf::from(
                    "/first",
                ))));
            }
            let beside = guard.elsewhere(third, pass);
            let also = |other: &crate::giving_way::Elsewhere| {
                let also = other.frozen.iter().map(|waiting| waiting.also.clone());
                (other.path.clone(), also.collect::<Vec<_>>())
            };
            // In the order of their paths: the disks' own is by
            // their numbers, which are the machine's.
            let mut beside = beside.iter().map(also).collect::<Vec<_>>();
            beside.sort();
            beside
        };
        let (first, second) = (PathBuf::from("/first"), PathBuf::from("/second"));
        let frozen = |also| (first.clone(), vec![vec![], also]);
        let beside = |also| vec![frozen(also), (second.clone(), vec![vec![]])];
        assert_eq!(
            [
                waited(NearlyFull, Some(Healthy), Filling, false),
                waited(NearlyFull, Some(Healthy), NearlyFull, false),
                waited(Filling, Some(Healthy), Healthy, false),
                waited(NearlyFull, None, Filling, false),
                waited(NearlyFull, Some(Healthy), Filling, true),
            ],
            [
                beside(vec![second.clone()]),
                beside(vec![]),
                beside(vec![]),
                vec![frozen(vec![second.clone()])],
                beside(vec![]),
            ],
            "a pass under nearly full, beside a nearly full disk two writers are frozen \
             for, isn't told the other disk the one taken with no record has a file \
             open on, as that writer's alone, whatever the record holds before it; \
             or the writer's files were read for a \
             nearly full pass, or beside a disk with room as the pass began, neither \
             of which gives way to a thaw; or a disk nothing has measured is beside \
             the pass, or isn't waited on; or the files were read for a disk a pass \
             gave way to already"
        );
    }

    // The step after a pass that gave way runs no pass on a disk it
    // can't measure. Held to have given way only at a step that
    // couldn't measure it, and until one does: kept of a disk the
    // step measured, or past its next measure, a disk grown short
    // again was given no way. The one disk given way to: held of
    // each the step couldn't measure, none of them was given way
    // to once. For its writer's thaw as for its room: the step
    // after thaws by the band last measured, so given way to
    // again for a thaw, the pass ended at every step for nothing.
    #[test]
    fn a_disk_is_held_as_given_way_to_only_while_no_step_measures_it() {
        let home = tempfile::tempdir().unwrap();
        let mut guard = watching(home.path());
        let disks = Disks::in_bands(Some(NearlyFull), Some(Healthy));
        let (first, third) = (disks.device("/first"), disks.device("/third"));
        let second = disks.device("/second");
        guard.watched = disks.watched;
        let short = crate::giving_way::Way::Short(PathBuf::from("/first"));
        let thaw = crate::giving_way::Way::Thaw {
            path: PathBuf::from("/first"),
            writer: crate::giving_way::Writer {
                name: "writer".to_owned(),
                unit: "app.scope".to_owned(),
            },
        };
        // Given way to, and how many of the disks beside a pass
        // on the third are held to have been.
        let given = |guard: &mut super::super::Guard, way| {
            guard.gave_way(Some(way));
            let beside = guard.elsewhere(third, Filling);
            beside.iter().filter(|other| other.given).count()
        };
        // As a step takes its measure of a disk.
        let stepped = |guard: &mut super::super::Guard, disk, found: std::io::Result<Space>| {
            let disk = guard.watched.get_mut(&disk).unwrap();
            disk.space = disk.measured(&at(0.0), found);
        };
        let measured = given(&mut guard, &short);
        for disk in [first, second] {
            stepped(&mut guard, disk, Err(std::io::Error::other("unread")));
        }
        let unmeasured = given(&mut guard, &short);
        stepped(&mut guard, first, Ok(ROOM));
        let read = guard.elsewhere(third, Filling);
        let read = read.iter().filter(|other| other.given).count();
        stepped(&mut guard, first, Err(std::io::Error::other("unread")));
        let thawed = given(&mut guard, &thaw);
        assert_eq!(
            (measured, unmeasured, read, thawed),
            (0, 1, 0, 1),
            "a disk its step measured was held as given way to, or one its step \
             couldn't measure wasn't, alone of the two beside the pass no step could \
             measure; or it was held so past the step that measured it again; or one \
             given way to for its writer's thaw wasn't held so"
        );
    }

    // The files are read only for a thaw about to be made: read at
    // every step one is put off, each look opened every file the
    // writer has open. The record unmoved stands for no file read
    // by the step, whose one function reads and moves. A pass's own
    // read, of what it gives way to, moves nothing and is no step's:
    // the case above holds it to a pass that could give way.
    #[test]
    fn a_thaw_put_off_reads_no_file_of_its_writer() {
        let put_off: [fn(&mut Memory); 4] = [
            // Asked half a minute before, with no answer.
            |memory| {
                let unanswered = (3570.0, String::new());
                memory.unanswered.insert(UNIT.to_owned(), unanswered);
            },
            // Owed its ask since then.
            |memory| {
                memory.put_off.insert(UNIT.to_owned(), PutOff::Owed(3570.0));
            },
            // Its thaw refused twice, the last then.
            |memory| {
                memory.thaws_refused.insert(UNIT.to_owned(), (3570.0, 2));
            },
            // Behind two writers the manager never answers for.
            |memory| {
                memory.frozen.splice(0..0, [writer(1000), writer(1100)]);
            },
        ];
        let held =
            put_off.map(|change| held_after(Path::new("/proc"), Some(CriticallyFull), change));
        // Where a held writer spends its steps: its record's disk
        // short still, with a fuller one a read would move it to.
        let short = held_with(
            Path::new("/proc"),
            (NearlyFull, Some(CriticallyFull)),
            |_| {},
        );
        assert_eq!(
            (held, short),
            (
                [(); 4].map(|()| Some(PathBuf::from("/first"))),
                Some(PathBuf::from("/first"))
            ),
            "the record of a writer taken with no record moved, so its files were read, \
             at a step that put its thaw off: asked half a minute before with no \
             answer, owed its ask, refused twice, or behind two writers unanswered for; \
             or at a step its record's disk was nearly full still"
        );
    }

    // The line is the one thing the owner of a writer wrongly held
    // finds. Said to wait for room alone, a disk nothing can measure
    // that has room sent its owner looking for what was never short,
    // and so did one last measured short that won't measure now,
    // whose band stands until a measure reads.
    #[test]
    fn a_writer_held_on_is_said_to_wait_for_a_measure_of_a_disk_its_step_read_none_of() {
        let disks = Disks::in_bands(Some(NearlyFull), None);
        let unread = Disks::in_bands(None, None).left(NearlyFull);
        let said_of = |disks: &Disks, path: &str| {
            let named = |disk: &&Watched| disk.path == Path::new(path);
            held_on(UNIT, disks.watched.values().find(named).unwrap())
        };
        let said = |path: &str| said_of(&disks, path);
        let line = |path: &str, waits: &str| {
            format!(
                "disk-guard: {UNIT}, taken as frozen with no record, isn't thawed until \
                 {path} {waits}; `systemctl --user thaw {UNIT}` thaws it by hand"
            )
        };
        assert_eq!(
            (said("/first"), said("/second"), said_of(&unread, "/first")),
            (
                line("/first", "has room"),
                line("/second", "is measured and has room"),
                line("/first", "is measured and has room")
            ),
            "a writer held on for a nearly full disk isn't said to wait for its room; or \
             one held on for a disk nothing has measured, or for one last left nearly \
             full that its step couldn't measure, for its measure and its room; each \
             with how its owner thaws it by hand"
        );
    }
}
