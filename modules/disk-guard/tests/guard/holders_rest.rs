//! A place costly to walk rests: its size stands for a day, the holder
//! says when it is of, a clear ends the rest, and the journal names the
//! costliest walks a measure made.

use super::holders::{home, taken};
use disk_guard::anchor::Dir;
use disk_guard::config::Config;
use disk_guard::holders::{
    self, Asking, COSTLY, Kind, LastWalk, Measured, Offers, Owner, Place, RESTS, SAID, Sized,
    Unkept, holders, places,
};
use disk_guard::journal::{Journal, Line};
use disk_guard::ledger::Noted;
use disk_guard::subvolume::Stamp;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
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
        read: &|| None,
        cleared: &BTreeSet::new(),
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
        read: &|| None,
        cleared: &BTreeSet::new(),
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
const THEN: f64 = 1_796_826_180.0;

/// An hour, in seconds.
const HOUR: f64 = 3600.0;

/// A disk whose walks read what `costs` says of each place, by its
/// folder's name, and nothing of a place not named.
struct Disk<'a> {
    costs: &'a [(&'a str, u64)],
    stamps: &'a [(&'a str, Stamp)],
    /// What the thread has read so far, and what the walk of the place
    /// last stamped reads.
    read: Cell<u64>,
    next: Cell<u64>,
    /// How many places it has stamped.
    asked: Cell<usize>,
    /// The paths clears took from.
    cleared: BTreeSet<PathBuf>,
}

impl<'a> Disk<'a> {
    fn new(costs: &'a [(&'a str, u64)]) -> Self {
        Disk {
            costs,
            stamps: &[],
            read: Cell::new(0),
            next: Cell::new(0),
            asked: Cell::new(0),
            cleared: BTreeSet::new(),
        }
    }

    /// A measure at `now` nothing stops.
    fn measure(&self, config: &Config, kept: &mut Sized, now: f64) -> Measured {
        self.measure_until(config, kept, now, &|| false)
            .expect("a measure nothing stopped was cut short")
    }

    /// A measure at `now`, or none once `stop` cut it short. A place is
    /// stamped just before its walk, which is how its cost is known as
    /// the walk reads.
    fn measure_until(
        &self,
        config: &Config,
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
            read: &reading,
            cleared: &self.cleared,
        };
        holders::measure(places(config), kept, &asking)
    }
}

/// Writes `kib` KiB more into the place at `path` under `root`.
fn grow(root: &Path, path: &str, kib: usize) {
    fs::write(root.join(path), vec![7u8; kib * 1024]).unwrap();
}

/// A home, its root, and a disk where the worktree's walk is costly and
/// the checkout's cheap.
const COSTS: [(&str, u64); 2] = [("fix-1", COSTLY), ("app", COSTLY - 1)];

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
    assert_eq!(kept.rested, within.rested, "kept for a guard started again");
    let after = disk.measure(&config, &mut kept, THEN + RESTS);
    assert_eq!(after.rested, BTreeMap::new(), "a day on, the rest is over");
    assert!(
        taken(&after.sized, "fix-1") >= taken(&first.sized, "fix-1") + 256 * 1024,
        "a day on the costly place wasn't walked: {after:?}"
    );
    assert_eq!(kept.walks[&tree].at, THEN + RESTS, "its rest begins anew");
}

#[test]
fn a_place_a_clear_took_from_is_sized_whatever_rest_it_had() {
    let dir = tempfile::tempdir().unwrap();
    let root = fs::canonicalize(dir.path()).unwrap();
    let config = home(&root);
    let tree = root.join("trees/fix-1");
    // A clear of something within the place, of a folder holding it, and
    // of the place beside it.
    let cases = [
        (tree.join("target"), false),
        (root.join("trees"), false),
        (tree.clone(), false),
        (root.join("trees/fix-10"), true),
        (root.join("src/app"), true),
    ];
    for (took, rests) in cases {
        let mut disk = Disk::new(&COSTS);
        let mut kept = Sized::default();
        disk.measure(&config, &mut kept, THEN);
        disk.cleared.insert(took.clone());
        let again = disk.measure(&config, &mut kept, THEN + HOUR);
        assert_eq!(
            again.rested.contains_key(&tree),
            rests,
            "after a clear took from {}",
            took.display()
        );
    }
}

#[test]
fn a_walk_whose_reads_cant_be_told_or_whose_size_isnt_whole_never_rests() {
    let walk = |read, unkept| LastWalk {
        at: THEN,
        bytes: 5 << 30,
        seconds: 90.0,
        read,
        unkept,
    };
    let rests = |walk: &LastWalk| walk.rests(THEN + HOUR);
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
    assert!(costly.rests(THEN), "at the very measure that walked it");
    assert!(
        !costly.rests(THEN - 1.0),
        "kept from ahead of a clock set back"
    );
    assert!(!costly.rests(THEN + RESTS), "a day on");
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
    let walked: Vec<_> = rested.costliest.iter().map(|(path, _)| path).collect();
    assert_eq!(
        walked,
        [&root.join("cache/quests/QEST-20261026-ABCDEF")],
        "three rested, and the one walked is the costliest of those made"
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
    let stopped = disk.measure_until(&config, &mut kept, THEN, &|| disk.asked.get() > 2);
    assert!(stopped.is_none(), "a measure told to stop ended whole");
    let walked: Vec<_> = kept.walks.keys().cloned().collect();
    assert_eq!(
        walked,
        [root.join("cache/sccache"), root.join("src/app")],
        "what it walked before the stop, and nothing it never reached"
    );
    assert_eq!(
        kept.rested,
        BTreeMap::new(),
        "a cut measure says nothing rested"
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
            read: &reading,
            cleared: &disk.cleared,
        };
        holders::measure_kept(&state, places(&config), Some(boot.to_owned()), &asking)
            .expect("a measure nothing stopped was cut short")
    };
    assert_eq!(
        holders::rested(&state),
        BTreeMap::new(),
        "before any measure"
    );
    measure("first", THEN);
    let second = measure("second", THEN + HOUR);
    let rested = BTreeMap::from([(tree, THEN)]);
    assert_eq!(second.rested, rested, "a rest was let go with the boot");
    assert_eq!(
        holders::rested(&state),
        rested,
        "as the state folder keeps it"
    );
    disk_guard::ledger::record(&state, THEN + HOUR, &second.sized).unwrap();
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
fn a_rested_holder_says_the_day_and_hour_its_size_is_of() {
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
             That's its size on 2026-12-09 at 14:23 UTC: costly to size, it's sized once a day."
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
                "read": 7u64 << 30, "spared": 821, "rested": 14,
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
mod on_a_machine {
    use super::{COSTLY, HOUR};
    use crate::cli::Machine;
    use crate::counting_by_night::until;
    use crate::daemon::{Home, walks, wall};
    use std::fs;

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

    /// The scratch's holder, as the status file tells it.
    fn scratch(home: &Home) -> serde_json::Value {
        let holders = home.status()["holders"].clone();
        let scratch = home.root.join("scratch");
        holders
            .as_array()
            .and_then(|holders| {
                holders
                    .iter()
                    .find(|holder| holder["path"].as_str() == scratch.to_str())
            })
            .cloned()
            .unwrap_or_else(|| panic!("no holder is the scratch: {holders}"))
    }

    // A walk in a test reads nothing from disk, its files in memory, so
    // a costly walk is laid in the state folder as a guard before left it.
    #[test]
    fn a_guard_rests_a_costly_place_says_when_its_size_is_of_and_sizes_it_once_a_clear_took_from_it()
     {
        let home = Home::new();
        // Fresh, so no pass clears it yet.
        fs::create_dir_all(home.root.join("scratch/fresh")).unwrap();
        fs::write(home.root.join("scratch/fresh/out"), "x".repeat(8192)).unwrap();
        let began = wall();
        let costly = began - HOUR;
        let state = home.root.join("state");
        fs::create_dir_all(&state).unwrap();
        let walk = serde_json::json!({
            "at": costly, "bytes": 5u64 << 30, "seconds": 60.0, "read": COSTLY,
            "unkept": "unstamped",
        });
        let place = home.root.join("scratch").to_string_lossy().into_owned();
        let walks_kept = serde_json::json!({
            "boot": null, "places": {}, "walks": serde_json::Map::from_iter([(place, walk)]),
        });
        fs::write(state.join("sized.json"), walks_kept.to_string()).unwrap();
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
        // A pass clears a cold folder in it, and hours on a measure is due.
        home.cold_scratch("old");
        let cleared = || !home.root.join("scratch/old").exists();
        until(&mut guard, began + HOUR, &cleared);
        until(&mut guard, began + 7.0 * HOUR, &|| {
            walks(&home, "holders").len() > 1
        });
        let walked = walks(&home, "holders");
        assert_eq!(
            walked[1]["rested"], 0,
            "a place a clear took from rested all the same: {walked:?}"
        );
        until(&mut guard, began + 7.0 * HOUR, &|| {
            scratch(&home)["as_of"].is_null()
        });
        let sized = scratch(&home);
        assert!(
            sized["bytes"].as_u64() < Some(1 << 20),
            "the place wasn't sized anew: {sized}"
        );
        let said: Vec<_> = home
            .journal()
            .into_iter()
            .filter(|line| line["event"] == "sized")
            .collect();
        assert!(
            said.iter().any(
                |line| line["path"].as_str() == home.root.join("scratch").to_str()
                    && line["unkept"].is_string()
            ),
            "the journal names no walk of the scratch: {said:?}"
        );
    }
}
