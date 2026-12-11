//! A place costly to walk rests: its size stands for a day, the holder
//! says when it is of, a clear ends the rest, and the journal names the
//! costliest walks a measure made.

use super::holders::{home, taken};
use disk_guard::anchor::Dir;
use disk_guard::config::Config;
use disk_guard::holders::{
    self, Asking, COSTLY, Clears, Kind, LastWalk, Measured, Offers, Owner, Place, RESTS, SAID,
    Sized, Unkept, holders, places,
};
use disk_guard::journal::{Journal, Line};
use disk_guard::ledger::Noted;
use disk_guard::subvolume::Stamp;
use std::cell::Cell;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// What stamps a place for a case's measure: none where no subvolume's
/// record is told.
pub(super) type Stamps<'a> = &'a dyn Fn(&Path, &Dir) -> Option<Stamp>;

/// A measure no place rests in, its reads untold: each place's size and
/// how many were spared, or none once `stop` cut it short.
pub(super) fn plain(
    places: Vec<Place>,
    kept: &mut Sized,
    stamp: Stamps,
    stop: &dyn Fn() -> bool,
) -> Option<(Vec<(Place, u64)>, usize)> {
    let asking = Asking {
        now: 0.0,
        stamp: &|path, dir| stamp(path, dir).ok_or(Unkept::Unstamped),
        stop,
        size: &holders::size,
        read: &|| None,
        cleared: &Clears::new(),
        rest: Some(RESTS),
    };
    holders::measure(places, kept, &asking).map(|measured| (measured.sized, measured.spared))
}

/// As `plain`, nothing stopping it, by the sizes kept in `state`.
pub(super) fn plain_kept(
    state: &Path,
    places: Vec<Place>,
    boot: Option<String>,
    stamp: Stamps,
) -> Option<(Vec<(Place, u64)>, usize)> {
    let asking = Asking {
        now: 0.0,
        stamp: &|path, dir| stamp(path, dir).ok_or(Unkept::Unstamped),
        stop: &|| false,
        size: &holders::size,
        read: &|| None,
        cleared: &Clears::new(),
        rest: Some(RESTS),
    };
    holders::measure_kept(state, places, boot, &asking)
        .map(|measured| (measured.sized, measured.spared))
}

/// A subvolume's stamp, as Btrfs would tell it: the subvolume `id`, last
/// changed in `transaction`.
pub(super) fn stamp(id: u64, transaction: u64) -> Stamp {
    Stamp {
        id,
        transaction,
        seconds: 1_796_688_000,
        nanos: 0,
    }
}

/// What tells each place's stamp from `stamps`, by the folder's name: none
/// for a folder not named there, as for one that lies in no subvolume.
pub(super) fn told<'a>(
    stamps: &'a [(&'a str, Stamp)],
) -> impl Fn(&Path, &Dir) -> Option<Stamp> + 'a {
    |path, _| {
        let name = path.file_name()?.to_str()?;
        stamps
            .iter()
            .find(|(named, _)| *named == name)
            .map(|(_, stamp)| *stamp)
    }
}

/// A wall time to measure at: 9 December 2026, 14:23 UTC.
pub(super) const THEN: f64 = 1_796_826_180.0;

/// An hour, in seconds.
pub(super) const HOUR: f64 = 3600.0;

/// A disk whose walks read what `costs` says of each place, by its
/// folder's name, and nothing of a place not named.
pub(super) struct Disk<'a> {
    costs: &'a [(&'a str, u64)],
    pub(super) stamps: &'a [(&'a str, Stamp)],
    /// What the thread has read so far, and what the walk of the place
    /// last stamped reads.
    read: Cell<u64>,
    next: Cell<u64>,
    /// How many places it has stamped.
    asked: Cell<usize>,
    /// The paths clears took from, and when.
    pub(super) cleared: Clears,
    /// How old a walk a place may rest on, if any.
    pub(super) rest: Option<f64>,
}

impl<'a> Disk<'a> {
    pub(super) fn new(costs: &'a [(&'a str, u64)]) -> Self {
        Disk {
            costs,
            stamps: &[],
            read: Cell::new(0),
            next: Cell::new(0),
            asked: Cell::new(0),
            cleared: Clears::new(),
            rest: Some(RESTS),
        }
    }

    /// A measure at `now` nothing stops.
    pub(super) fn measure(&self, config: &Config, kept: &mut Sized, now: f64) -> Measured {
        self.measure_of(places(config), kept, now)
    }

    /// A measure of `places` at `now` nothing stops: for a case whose
    /// place is no longer a folder, which a config's roots wouldn't
    /// name.
    pub(super) fn measure_of(&self, places: Vec<Place>, kept: &mut Sized, now: f64) -> Measured {
        self.measure_until(places, kept, now, &|| false)
            .expect("a measure nothing stopped was cut short")
    }

    /// A measure at `now`, or none once `stop` cut it short. A place is
    /// stamped just before its walk, which is how its cost is known as
    /// the walk reads.
    fn measure_until(
        &self,
        places: Vec<Place>,
        kept: &mut Sized,
        now: f64,
        stop: &dyn Fn() -> bool,
    ) -> Option<Measured> {
        let named = |path: &Path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        };
        let stamping = |path: &Path, dir: &Dir| {
            let cost = self
                .costs
                .iter()
                .find(|(name, _)| named(path).as_deref() == Some(name));
            self.next.set(cost.map_or(0, |(_, cost)| *cost));
            self.asked.set(self.asked.get() + 1);
            told(self.stamps)(path, dir).ok_or(Unkept::Unstamped)
        };
        // Asked before a walk and after it: the walk between reads its
        // place's cost.
        let reading = || {
            let so_far = self.read.get();
            self.read.set(so_far + self.next.get());
            Some(so_far)
        };
        let asking = Asking {
            now,
            stamp: &stamping,
            stop,
            size: &holders::size,
            read: &reading,
            cleared: &self.cleared,
            rest: self.rest,
        };
        holders::measure(places, kept, &asking)
    }
}

/// Writes `kib` KiB more into the place at `path` under `root`.
pub(super) fn grow(root: &Path, path: &str, kib: usize) {
    fs::write(root.join(path), vec![7u8; kib * 1024]).unwrap();
}

/// A home, its root, and a disk where the worktree's walk is costly and
/// the checkout's cheap.
pub(super) const COSTS: [(&str, u64); 2] = [("fix-1", COSTLY), ("app", COSTLY - 1)];

#[test]
fn a_place_costly_to_walk_keeps_its_size_for_a_day_and_a_cheap_one_is_walked_each_time() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let disk = Disk::new(&COSTS);
    let mut kept = Sized::default();
    let first = disk.measure(&config, &mut kept, THEN);
    assert_eq!(first.rested, BTreeMap::new(), "nothing was walked before");
    grow(&root, "trees/fix-1/more", 256);
    grow(&root, "src/app/more", 256);
    let tree = root.join("trees/fix-1");
    let within = disk.measure(&config, &mut kept, THEN + RESTS - 1.0);
    assert_eq!(
        within.rested,
        BTreeMap::from([(tree.clone(), THEN)]),
        "the costly place alone rests, its size of the walk that gave it"
    );
    assert_eq!(
        taken(&within.sized, "fix-1"),
        taken(&first.sized, "fix-1"),
        "a rested place was walked"
    );
    assert!(
        taken(&within.sized, "app") >= taken(&first.sized, "app") + 256 * 1024,
        "a place a byte short of costly wasn't walked: {within:?}"
    );
    assert_eq!(within.spared, 0, "a rest isn't a spare: no stamp vouched");
    let after = disk.measure(&config, &mut kept, THEN + RESTS);
    assert_eq!(after.rested, BTreeMap::new(), "a day on, the rest is over");
    assert!(
        taken(&after.sized, "fix-1") >= taken(&first.sized, "fix-1") + 256 * 1024,
        "a day on the costly place wasn't walked: {after:?}"
    );
    assert_eq!(kept.walks[&tree].at, THEN + RESTS, "its rest begins anew");
}

#[test]
fn a_walk_whose_reads_cant_be_told_or_whose_size_isnt_whole_never_rests() {
    let walk = |read, unkept| LastWalk {
        at: THEN,
        bytes: 5 << 30,
        seconds: 90.0,
        read,
        unkept,
        folder: None,
    };
    let rests = |walk: &LastWalk| walk.rests(THEN + HOUR, RESTS);
    assert!(
        rests(&walk(Some(COSTLY), None)),
        "costly and whole, it rests"
    );
    for why in [Unkept::Unstamped, Unkept::Unsettled] {
        assert!(
            rests(&walk(Some(COSTLY), Some(why))),
            "a size no stamp keeps is whole all the same: {why:?}"
        );
    }
    assert!(!rests(&walk(None, None)), "reads untold, as on a Mac");
    assert!(
        !rests(&walk(Some(COSTLY - 1), None)),
        "a byte short of costly"
    );
    for why in [Unkept::Missed, Unkept::Failed] {
        assert!(
            !rests(&walk(Some(COSTLY), Some(why))),
            "a size short of the place stood for a day: {why:?}"
        );
    }
    let costly = walk(Some(COSTLY), None);
    assert!(
        costly.rests(THEN, RESTS),
        "at the very measure that walked it"
    );
    assert!(
        !costly.rests(THEN - 1.0, RESTS),
        "kept from ahead of a clock set back"
    );
    assert!(!costly.rests(THEN + RESTS, RESTS), "a day on");
    // A measure may ask for a newer walk than a day's, as one begun
    // within its hours does, and never for an older.
    assert!(
        costly.rests(THEN + HOUR, 2.0 * HOUR) && !costly.rests(THEN + HOUR, HOUR),
        "a walk an hour old rests where one two hours old may, and not where it must be newer"
    );
    assert!(
        !costly.rests(THEN + RESTS, 2.0 * RESTS),
        "a walk a day old rested for a measure that asked for two days"
    );
}

// A night's measure begins seconds apart from the last night's: resting
// on any walk within the day, every other night would say the sizes of
// the night before.
#[test]
fn a_place_rests_only_on_a_walk_as_new_as_its_measure_asks() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let mut disk = Disk::new(&COSTS);
    let mut kept = Sized::default();
    let first = disk.measure(&config, &mut kept, THEN);
    grow(&root, "trees/fix-1/more", 256);
    // An hour on, a measure whose hours began half an hour before.
    disk.rest = Some(HOUR / 2.0);
    let nightly = disk.measure(&config, &mut kept, THEN + HOUR);
    assert_eq!(
        nightly.rested.len(),
        0,
        "a place rested on a walk made before its measure's hours began: {nightly:?}"
    );
    assert!(
        taken(&nightly.sized, "fix-1") >= taken(&first.sized, "fix-1") + 256 * 1024,
        "the costly place wasn't walked: {nightly:?}"
    );
    // Ten minutes on in the same hours, as for a clear asked for.
    disk.rest = Some(HOUR / 2.0 + 600.0);
    let again = disk.measure(&config, &mut kept, THEN + HOUR + 600.0);
    assert_eq!(
        again.rested.get(&root.join("trees/fix-1")),
        Some(&(THEN + HOUR)),
        "a place walked since its measure's hours began didn't rest: {again:?}"
    );
}

#[test]
fn a_spared_place_keeps_what_its_last_walk_cost_and_rests_once_it_changes() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let tree = root.join("trees/fix-1");
    let mut disk = Disk::new(&COSTS);
    let was = [("fix-1", stamp(258, 40))];
    disk.stamps = &was;
    let mut kept = Sized::default();
    let first = disk.measure(&config, &mut kept, THEN);
    assert_eq!(kept.walks[&tree].unkept, None, "a stamp keeps its size");
    let still = disk.measure(&config, &mut kept, THEN + HOUR);
    assert_eq!(
        (still.spared, still.rested.len()),
        (1, 0),
        "spared by its stamp"
    );
    assert_eq!(
        kept.walks[&tree].at, THEN,
        "a spare forgot what the walk cost"
    );
    grow(&root, "trees/fix-1/more", 256);
    let now = [("fix-1", stamp(258, 41))];
    disk.stamps = &now;
    let changed = disk.measure(&config, &mut kept, THEN + 2.0 * HOUR);
    assert_eq!(
        (changed.spared, changed.rested.get(&tree)),
        (0, Some(&THEN)),
        "changed within the day of a costly walk, it rests"
    );
    assert_eq!(
        taken(&changed.sized, "fix-1"),
        taken(&first.sized, "fix-1"),
        "a rested place was walked"
    );
}

#[test]
fn a_measure_names_its_costliest_walks_costliest_first_and_why_no_stamp_keeps_each() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let costs = [
        ("app", 2 * COSTLY),
        ("fix-1", 4 * COSTLY),
        ("sccache", 3 * COSTLY),
        ("QEST-20261026-ABCDEF", 5),
    ];
    let mut disk = Disk::new(&costs);
    let stamps = [("fix-1", stamp(258, 40))];
    disk.stamps = &stamps;
    let measured = disk.measure(&config, &mut Sized::default(), THEN);
    let said: Vec<_> = measured
        .costliest
        .iter()
        .map(|(path, walk)| (path.clone(), walk.read, walk.unkept))
        .collect();
    assert_eq!(
        said,
        [
            (root.join("trees/fix-1"), Some(4 * COSTLY), None),
            (
                root.join("cache/sccache"),
                Some(3 * COSTLY),
                Some(Unkept::Unstamped)
            ),
            (
                root.join("src/app"),
                Some(2 * COSTLY),
                Some(Unkept::Unstamped)
            ),
        ],
        "the {SAID} costliest of four, each with why no stamp keeps it"
    );
    let (_, costliest) = &measured.costliest[0];
    assert_eq!(
        (costliest.at, costliest.bytes),
        (THEN, taken(&measured.sized, "fix-1")),
        "a walk says when its measure began and the size it gave"
    );
    // A rested place was not walked, so it isn't among the walks made.
    let again = disk.measure(&config, &mut Sized::default(), THEN);
    assert_eq!(
        again.costliest.len(),
        SAID,
        "a first measure walks them all"
    );
    let mut kept = Sized::default();
    disk.measure(&config, &mut kept, THEN);
    let rested = disk.measure(&config, &mut kept, THEN + HOUR);
    assert_eq!(
        (rested.spared, rested.rested.len(), rested.costliest.len()),
        (1, 2, 0),
        "one spared and two rested, and the one walked read too little to be named"
    );
}

#[test]
fn a_measure_cut_short_keeps_what_the_walks_before_the_stop_cost() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let costs = [("sccache", COSTLY), ("fix-1", COSTLY)];
    let disk = Disk::new(&costs);
    let mut kept = Sized::default();
    // The hold begins as the third place is come to, the cache and the
    // checkout sized before it.
    let stopped = disk.measure_until(places(&config), &mut kept, THEN, &|| disk.asked.get() > 2);
    assert!(stopped.is_none(), "a measure told to stop ended whole");
    let walked: Vec<_> = kept.walks.keys().cloned().collect();
    assert_eq!(
        walked,
        [root.join("cache/sccache"), root.join("src/app")],
        "what it walked before the stop, and nothing it never reached"
    );
    let again = disk.measure(&config, &mut kept, THEN + 60.0);
    assert_eq!(
        again.rested,
        BTreeMap::from([(root.join("cache/sccache"), THEN)]),
        "begun again, it walks only what the cut one didn't size"
    );
}

#[test]
fn what_a_walk_cost_outlives_a_boot_and_a_guard_started_again_says_when_each_size_is_of() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let state = root.join("state");
    fs::create_dir(&state).unwrap();
    let tree = root.join("trees/fix-1");
    let disk = Disk::new(&COSTS);
    let measure = |boot: &str, now: f64| {
        let stamping = |path: &Path, _: &Dir| {
            let costly = path.ends_with("fix-1");
            disk.next.set(if costly { COSTLY } else { 0 });
            Err(Unkept::Unstamped)
        };
        let reading = || {
            let so_far = disk.read.get();
            disk.read.set(so_far + disk.next.get());
            Some(so_far)
        };
        let asking = Asking {
            now,
            stamp: &stamping,
            stop: &|| false,
            size: &holders::size,
            read: &reading,
            cleared: &disk.cleared,
            rest: Some(RESTS),
        };
        holders::measure_kept(&state, places(&config), Some(boot.to_owned()), &asking)
            .expect("a measure nothing stopped was cut short")
    };
    measure("first", THEN);
    let second = measure("second", THEN + HOUR);
    let rested = BTreeMap::from([(tree, THEN)]);
    assert_eq!(second.rested, rested, "a rest was let go with the boot");
    second.record(&state, THEN + HOUR).unwrap();
    let (at, sized, noted) = disk_guard::ledger::last(&state, places(&config))
        .expect("a guard started again found no measure");
    assert_eq!(
        (at, noted.sized_at),
        (THEN + HOUR, rested),
        "the last measure, with when each size it rested is of"
    );
    assert_eq!(sized.len(), second.sized.len(), "every place it sized");
}

#[test]
fn a_rested_holder_says_the_day_and_minute_its_size_is_of() {
    let place = |path: &str, name: &str| Place {
        path: PathBuf::from(path),
        owner: Owner {
            kind: Kind::Other,
            name: name.to_owned(),
        },
    };
    let measured = [
        (place("/home/u/src/app", "app"), 10 << 30),
        (place("/home/u/src/lib", "lib"), 4 << 30),
    ];
    let noted = Noted {
        sized_at: BTreeMap::from([(PathBuf::from("/home/u/src/app"), THEN)]),
        ..Noted::default()
    };
    let offers = Offers::default();
    let said = holders(
        &measured,
        Some(&offers),
        &[],
        &noted,
        Some(Path::new("/home/u")),
    );
    assert_eq!(
        (said[0].as_of, said[0].says.as_str()),
        (
            Some(THEN),
            "~/src/app holds 10.0 GiB; nothing in it is a build or cache the guard clears. \
             That's its size on 2026-12-09 at 14:23 UTC: costly to size, it's sized at most once a day."
        ),
        "a rested holder"
    );
    assert_eq!(
        (said[1].as_of, said[1].says.as_str()),
        (
            None,
            "~/src/lib holds 4.0 GiB; nothing in it is a build or cache the guard clears."
        ),
        "one the measure sized says no day"
    );
    let told = serde_json::to_value(&said).unwrap();
    assert_eq!(
        (&told[0]["as_of"], &told[1]["as_of"]),
        (&serde_json::json!(THEN), &serde_json::Value::Null),
        "as the status file tells it"
    );
}

#[test]
fn the_journal_says_how_many_places_a_measure_rested_and_each_costly_walk() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("journal.jsonl");
    let mut journal = Journal::new(&path, 1 << 20);
    let walked = Line::Walk {
        at: THEN,
        step: "holders",
        seconds: 195.0,
        read: Some(7 << 30),
        spared: Some(821),
        rested: Some(14),
        short: Some(2),
        cut_short: false,
    };
    let sized = Line::Sized {
        at: THEN,
        path: PathBuf::from("/home/u/world/git"),
        walk: LastWalk {
            at: THEN,
            bytes: 156 << 30,
            seconds: 120.5,
            read: Some(5 << 30),
            unkept: Some(Unkept::Unsettled),
            folder: Some((64_768, 257)),
        },
    };
    journal.write(&walked).unwrap();
    journal.write(&sized).unwrap();
    let lines: Vec<serde_json::Value> = fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        lines,
        [
            serde_json::json!({
                "event": "walk", "at": THEN, "step": "holders", "seconds": 195.0,
                "read": 7u64 << 30, "spared": 821, "rested": 14, "short": 2,
            }),
            serde_json::json!({
                "event": "sized", "at": THEN, "path": "/home/u/world/git",
                "bytes": 156u64 << 30, "seconds": 120.5, "read": 5u64 << 30,
                "unkept": "unsettled",
            }),
        ],
        "a measure's walk, then a place it walked"
    );
}

#[cfg(target_os = "linux")]
pub(super) mod on_a_machine {
    use super::{COSTLY, HOUR};
    use crate::cli::Machine;
    use crate::counting_by_night::{until, until_or};
    use crate::daemon::{Home, walks, wall};
    use std::fs;
    use std::path::Path;

    /// Lays in the `home`'s state folder what a guard before left of a
    /// costly walk of `place` at `at`: a walk in a test reads nothing
    /// from disk, its files in memory.
    pub(crate) fn laid(home: &Home, place: &Path, at: f64) {
        laid_in(&home.root, place, at);
    }

    /// As `laid`, for a guard whose state folder lies in `root`.
    pub(crate) fn laid_in(root: &Path, place: &Path, at: f64) {
        use std::os::unix::fs::MetadataExt;
        let folder = fs::metadata(place).unwrap();
        let walk = serde_json::json!({
            "at": at, "bytes": 5u64 << 30, "seconds": 60.0, "read": COSTLY,
            "unkept": "unstamped", "folder": [folder.dev(), folder.ino()],
        });
        let place = place.to_string_lossy().into_owned();
        let walks_kept = serde_json::json!({
            "boot": null, "places": {}, "walks": serde_json::Map::from_iter([(place, walk)]),
        });
        let state = root.join("state");
        fs::create_dir_all(&state).unwrap();
        fs::write(state.join("sized.json"), walks_kept.to_string()).unwrap();
    }

    #[test]
    fn the_journals_text_says_a_walks_rests_and_each_costly_place_with_no_band() {
        let machine = Machine::new();
        let at = wall() - 60.0;
        let lines = [
            serde_json::json!({
                "event": "walk", "at": at, "step": "holders", "seconds": 95.0,
                "read": 9u64 << 30, "spared": 821, "rested": 14,
            }),
            serde_json::json!({
                "event": "sized", "at": at, "path": "/home/u/world/git",
                "bytes": 156u64 << 30, "seconds": 95.0, "read": 5u64 << 30,
                "unkept": "unsettled",
            }),
            serde_json::json!({
                "event": "sized", "at": at, "path": "/home/u/src/app",
                "bytes": 2u64 << 30, "seconds": 95.0, "read": 1u64 << 30, "unkept": null,
            }),
        ];
        let text = lines.map(|line| line.to_string()).join("\n");
        fs::write(machine.env.state.join("journal.jsonl"), text + "\n").unwrap();
        let (code, out, _) = machine.run("journal");
        assert_eq!(code, 0, "{out}");
        let span = disk_guard::words::span(95.0);
        assert!(
            out.contains(&format!("in {span}, 821 spared, 14 rested")),
            "a walk that rested any should say how many: {out}"
        );
        let row = |place: &str| {
            out.lines()
                .find(|row| row.contains(place))
                .unwrap_or_else(|| panic!("no row names {place}: {out}"))
        };
        let unkept = row("/home/u/world/git");
        assert!(
            unkept.contains("sized")
                && unkept.contains("holders")
                && unkept.contains("5.0 GiB")
                && unkept.ends_with(&format!(
                    "/home/u/world/git in {span}, holding 156.0 GiB, kept by no stamp: its \
                     subvolume had just changed"
                ))
                && !unkept.contains('?'),
            "a place sized should say what its walk read, for how long, what it holds, why \
             no stamp keeps it, and no band: {out}"
        );
        assert!(
            row("/home/u/src/app")
                .ends_with(&format!("/home/u/src/app in {span}, holding 2.0 GiB")),
            "a place a stamp keeps says no more: {out}"
        );
    }

    /// The holder at `place`, as the status file tells it.
    pub(crate) fn holder(home: &Home, place: &Path) -> serde_json::Value {
        let holders = home.status()["holders"].clone();
        holders
            .as_array()
            .and_then(|holders| {
                holders
                    .iter()
                    .find(|holder| holder["path"].as_str() == place.to_str())
            })
            .cloned()
            .unwrap_or_else(|| panic!("no holder is {}: {holders}", place.display()))
    }

    /// The scratch's holder, as the status file tells it.
    fn scratch(home: &Home) -> serde_json::Value {
        holder(home, &home.root.join("scratch"))
    }

    #[test]
    fn a_guard_rests_a_costly_place_says_when_its_size_is_of_and_sizes_it_once_a_clear_took_from_it()
     {
        let home = Home::new();
        // Fresh, so no pass clears it yet.
        fs::create_dir_all(home.root.join("scratch/fresh")).unwrap();
        fs::write(home.root.join("scratch/fresh/out"), "x".repeat(8192)).unwrap();
        let began = wall();
        let costly = began - HOUR;
        laid(&home, &home.root.join("scratch"), costly);
        let mut guard = home.guard(home.config("100%", "100%"));
        until(&mut guard, began, &|| !walks(&home, "holders").is_empty());
        let walked = walks(&home, "holders");
        assert_eq!(
            walked[0]["rested"], 1,
            "the costly place wasn't rested: {walked:?}"
        );
        until(&mut guard, began, &|| scratch(&home)["as_of"].is_number());
        let rested = scratch(&home);
        assert_eq!(
            (rested["bytes"].as_u64(), rested["as_of"].as_f64()),
            (Some(5 << 30), Some(costly)),
            "a rested holder says the size its last walk gave, and when: {rested}"
        );
        assert!(
            rested["says"]
                .as_str()
                .is_some_and(|says| says.contains("That's its size on ")),
            "{rested}"
        );
        let kept = disk_guard::ledger::load(&home.root.join("state"));
        assert_eq!(
            kept.last().map(|entry| entry.rested.clone()),
            Some([(home.root.join("scratch"), costly)].into()),
            "the ledger keeps when the rested size is of, for a guard started again"
        );
        // A pass clears a cold folder in it, and hours on a measure is due.
        home.cold_scratch("old");
        let cleared = || !home.root.join("scratch/old").exists();
        until(&mut guard, began + HOUR, &cleared);
        // Whichever measure comes after the clear, one the disk's own
        // movement began before it or not, the holder says no day once
        // one walked the place, and that measure's line says none
        // rested. The status can say the size a step before the line
        // is journalled, while the measure's thread has ended and the
        // guard has yet to take it up (`measure_holders`), so the wait
        // is for the two together. A guard that rested the place all
        // the same shows neither, and fails here saying which.
        let none_rested = || {
            let walked = walks(&home, "holders");
            walked.last().is_some_and(|walk| walk["rested"] == 0)
        };
        let sized_anew = || scratch(&home)["as_of"].is_null() && none_rested();
        let unmet = || {
            let (holder, walked) = (scratch(&home), walks(&home, "holders"));
            let which = match (holder["as_of"].is_null(), none_rested()) {
                (false, false) => "the holder still says a day and the last measure rested it",
                (false, true) => "the holder still says the day its size is of",
                (true, _) => "the last measure's line doesn't say none rested",
            };
            format!("a place a clear took from wasn't sized anew: {which}: {holder} {walked:?}")
        };
        until_or(&mut guard, began + 7.0 * HOUR, &sized_anew, &unmet);
        let sized = scratch(&home);
        assert!(
            matches!(sized["bytes"].as_u64(), Some(bytes) if bytes < 1 << 20),
            "the place wasn't sized anew: {sized}"
        );
        let said: Vec<_> = home
            .journal()
            .into_iter()
            .filter(|line| line["event"] == "sized")
            .collect();
        assert_eq!(
            said,
            [] as [serde_json::Value; 0],
            "a walk that read nothing from the disk was named"
        );
    }
}
