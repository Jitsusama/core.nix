//! A disk counted from its trees: every subvolume's runs read once,
//! placed in a class and tallied, an unchanged subvolume never read
//! again, and a count that was stopped going on from where it stopped.
//! The filesystem is `places.rs`'s made-up one.

use crate::places::{
    ACCOUNT, CLASSES, DEEP, Disk, FIRST, HOME, NESTED, SCRATCH, SWAP, SWAPFILE, TREE_A, TREE_B,
};
use disk_guard::counting::{Asked, Count, KEPT_FOR, count, due, fingerprint, let_go, may_go};
use disk_guard::hours::Hours;
use disk_guard::places::Mark;
use disk_guard::runs::Held;
use disk_guard::tree_search::{Root, TOP};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

const BLOCK: u64 = 4096;

/// The made-up filesystem with files in it: one of the account's own,
/// one deep in a quest's scratch, the swap file, and a file in each work
/// tree, the two sharing a run as a copy by reference does.
fn disk() -> Disk {
    let mut disk = Disk::new();
    disk.file(HOME, 500, ACCOUNT, "notes", &[(10 * BLOCK, 2 * BLOCK)]);
    disk.file(HOME, 501, DEEP, "log", &[(20 * BLOCK, 3 * BLOCK)]);
    disk.file(
        SWAP,
        SWAPFILE,
        TOP,
        "swapfile",
        &[(100 * BLOCK, 50 * BLOCK)],
    );
    disk.file(
        TREE_A,
        257,
        TOP,
        "source",
        &[(30 * BLOCK, BLOCK), (40 * BLOCK, 4 * BLOCK)],
    );
    disk.file(
        TREE_B,
        257,
        TOP,
        "source",
        &[(40 * BLOCK, 4 * BLOCK), (50 * BLOCK, 5 * BLOCK)],
    );
    disk.file(NESTED, 257, TOP, "built", &[(60 * BLOCK, 6 * BLOCK)]);
    disk
}

fn classes() -> Vec<String> {
    CLASSES.iter().map(|&class| class.to_owned()).collect()
}

/// Counts `disk` into `folder` by `marks`, declared as `declared`.
fn counted_by(
    disk: &Disk,
    folder: &Path,
    marks: HashMap<(u64, u64), Mark>,
    declared: u64,
) -> Option<Count> {
    let classes = classes();
    let asked = Asked {
        classes: &classes,
        marks,
        declared,
        folder,
        stop: &|| disk.stopped.get(),
    };
    count(disk, &asked).unwrap()
}

fn counted(disk: &Disk, folder: &Path) -> Count {
    counted_by(disk, folder, Disk::marks(), 1).expect("nothing stopped it")
}

/// What the item `item` of the class numbered `class` holds, or the
/// class itself with none.
fn held(count: &Count, class: u32, item: Option<&str>) -> Held {
    let wanted = (class, item.map(str::to_owned));
    let place = count.places.iter().position(|place| *place == wanted);
    place.map_or_else(Held::default, |place| count.tally.places[place])
}

fn blocks(own: u64, shared: u64) -> Held {
    Held {
        own: own * BLOCK,
        shared: shared * BLOCK,
    }
}

/// The subvolumes searched whole since the last asking.
fn scanned(disk: &Disk) -> Vec<u64> {
    std::mem::take(&mut *disk.scans.borrow_mut())
}

#[test]
fn every_run_is_counted_once_in_its_class_and_its_item() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    let count = counted(&disk, dir.path());
    assert_eq!(
        scanned(&disk),
        [FIRST, HOME, SWAP, TREE_A, TREE_B, NESTED],
        "the first count reads every subvolume"
    );
    assert_eq!((count.subvolumes, count.read), (6, 6));
    assert_eq!(count.tree_bytes, 6 * 16_384, "what their trees take");
    assert_eq!(
        count.tally.classes,
        [
            blocks(0, 0),
            blocks(2, 0),
            blocks(16, 0),
            blocks(3, 0),
            blocks(50, 0)
        ],
        "home, the trees, the scratch and the swap file, each its own"
    );
    assert_eq!(
        held(&count, 2, Some("tree-a")),
        blocks(7, 4),
        "its own file's run and the nested subvolume's; the run copied by reference shared"
    );
    assert_eq!(held(&count, 2, Some("tree-b")), blocks(5, 4));
    assert_eq!(held(&count, 3, Some("quest-a")), blocks(3, 0));
    assert_eq!(held(&count, 4, None), blocks(50, 0), "the swap file");
    assert_eq!(count.tally.between, 0, "no class shares with another");
    assert_eq!((count.tally.runs, count.tally.bytes), (7, 71 * BLOCK));
    assert!(count.kept_bytes > 0, "the runs are kept");
}

#[test]
fn a_subvolume_nothing_changed_isnt_read_again_and_one_changed_is() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    let first = counted(&disk, dir.path());
    scanned(&disk);
    let second = counted(&disk, dir.path());
    assert_eq!(
        scanned(&disk),
        [0u64; 0],
        "nothing changed, so nothing is read"
    );
    assert_eq!(second.read, 0);
    assert_eq!(second.tally, first.tally, "and the count says the same");
    // The second tree's file is rewritten, its copied run let go.
    disk.files.get_mut(&TREE_B).unwrap()[0].runs = vec![(70 * BLOCK, 9 * BLOCK)];
    disk.touch(TREE_B);
    let third = counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [TREE_B], "only the one that changed");
    assert_eq!(third.read, 1);
    assert_eq!(held(&third, 2, Some("tree-b")), blocks(9, 0));
    assert_eq!(
        held(&third, 2, Some("tree-a")),
        blocks(11, 0),
        "the run they shared is now the first tree's own"
    );
}

/// What the tree of roots says of the subvolume `tree`, to change.
fn root(disk: &mut Disk, tree: u64) -> &mut Root {
    let mut roots = disk.subvolumes.iter_mut().map(|found| &mut found.root);
    roots.find(|root| root.id == tree).unwrap()
}

#[test]
fn either_half_of_a_subvolumes_stamp_changing_alone_has_it_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    counted(&disk, dir.path());
    scanned(&disk);
    root(&mut disk, TREE_A).generation += 1;
    counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [TREE_A], "a later transaction alone");
    root(&mut disk, TREE_B).at += 16_384;
    counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [TREE_B], "its top block moved alone");
}

#[test]
fn a_count_that_is_stopped_keeps_what_it_read_and_the_next_goes_on_from_there() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    disk.stops_in.set(Some(TREE_A));
    assert!(
        counted_by(&disk, dir.path(), Disk::marks(), 1).is_none(),
        "a count stopped says nothing rather than a part"
    );
    assert_eq!(scanned(&disk), [FIRST, HOME, SWAP, TREE_A]);
    assert!(
        !dir.path().join(format!("{TREE_A}.0.runs")).exists(),
        "nothing is kept of the subvolume it stopped in"
    );
    disk.stops_in.set(None);
    disk.stopped.set(false);
    let count = counted(&disk, dir.path());
    assert_eq!(
        scanned(&disk),
        [TREE_A, TREE_B, NESTED],
        "those read before the stop aren't read again"
    );
    assert_eq!(count.read, 3);
    let whole = tempfile::tempdir().unwrap();
    assert_eq!(
        count.tally,
        counted(&disk, whole.path()).tally,
        "and it counts what a count never stopped does"
    );
}

#[test]
fn a_subvolume_gone_is_counted_no_more_and_its_runs_are_let_go() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    counted(&disk, dir.path());
    scanned(&disk);
    let kept = dir.path().join(format!("{NESTED}.0.runs"));
    assert!(
        kept.exists(),
        "each subvolume's runs are kept by its number"
    );
    fs::write(
        dir.path().join("stray.new"),
        "left by a guard that was killed",
    )
    .unwrap();
    disk.subvolumes
        .retain(|subvolume| subvolume.root.id != NESTED);
    let count = counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [0u64; 0], "nothing is read to forget one");
    assert_eq!(count.subvolumes, 5);
    assert_eq!(held(&count, 2, Some("tree-a")), blocks(1, 4));
    assert!(!kept.exists(), "its file of runs is removed");
    assert!(
        !dir.path().join("stray.new").exists(),
        "as any stray file is"
    );
}

#[test]
fn a_tree_moved_to_another_class_is_counted_there_without_being_read() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    counted(&disk, dir.path());
    scanned(&disk);
    // The first work tree is moved into the quests' scratch: the folder
    // that holds it changes, and nothing within it does.
    let moved = disk
        .subvolumes
        .iter_mut()
        .find(|subvolume| subvolume.root.id == TREE_A)
        .unwrap();
    moved.lies.as_mut().unwrap().folder = SCRATCH;
    disk.touch(HOME);
    let count = counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [HOME], "only home, whose folders changed");
    assert_eq!(held(&count, 3, Some("tree-a")), blocks(7, 4));
    assert_eq!(held(&count, 2, Some("tree-a")), blocks(0, 0));
    assert_eq!(
        count.tally.between,
        4 * BLOCK,
        "the run it shares with the tree left behind is now between classes"
    );
    let own: u64 = count.tally.classes.iter().map(|class| class.own).sum();
    assert_eq!(own + count.tally.between, count.tally.bytes);
}

#[test]
fn classes_declared_anew_reread_only_the_subvolumes_a_root_lies_in() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    counted(&disk, dir.path());
    scanned(&disk);
    // The scratch is no longer counted apart from the rest of home.
    let mut marks = Disk::marks();
    marks.remove(&(HOME, SCRATCH));
    let count = counted_by(&disk, dir.path(), marks, 2).unwrap();
    assert_eq!(
        scanned(&disk),
        [HOME, SWAP],
        "the work trees' files were never placed one by one"
    );
    assert_eq!(
        count.tally.classes[1],
        blocks(5, 0),
        "the scratch is home's"
    );
    assert_eq!(count.tally.classes[3], blocks(0, 0));
    // A subvolume a root is newly declared in is read to place its files.
    let mut marks = Disk::marks();
    marks.insert(
        (TREE_B, TOP),
        Mark {
            class: 3,
            each: true,
        },
    );
    let count = counted_by(&disk, dir.path(), marks, 3).unwrap();
    assert_eq!(scanned(&disk), [HOME, SWAP, TREE_B]);
    assert_eq!(held(&count, 3, Some("source")), blocks(5, 4));
}

#[test]
fn a_file_with_no_name_left_and_a_subvolume_under_no_root_are_in_no_class() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    // Deleted while a program still holds it open.
    disk.file(HOME, 502, 0, "", &[(80 * BLOCK, 8 * BLOCK)]);
    disk.file(FIRST, 257, TOP, "stray", &[(90 * BLOCK, BLOCK)]);
    let count = counted(&disk, dir.path());
    assert_eq!(
        count.tally.classes[0],
        blocks(9, 0),
        "counted, and said as in no class"
    );
    assert_eq!(count.tally.classes[1], blocks(2, 0), "home holds no more");
}

#[test]
fn a_subvolume_of_more_runs_than_one_file_holds_is_kept_in_several() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = Disk::new();
    let many = (1 << 20) + 3;
    let runs: Vec<(u64, u64)> = (0..many).map(|index| (index * 2 * BLOCK, BLOCK)).collect();
    disk.file(TREE_A, 257, TOP, "huge", &runs);
    let count = counted(&disk, dir.path());
    let file = |index: u32| dir.path().join(format!("{TREE_A}.{index}.runs"));
    assert_eq!(
        [file(0).exists(), file(1).exists(), file(2).exists()],
        [true, true, false],
        "a million runs to a file, and the three past them in a second"
    );
    assert_eq!(count.tally.runs, many, "each run once across both");
    assert_eq!(held(&count, 2, Some("tree-a")), blocks(many, 0));
    scanned(&disk);
    // Rewritten far smaller: the second file is no longer its.
    disk.files.get_mut(&TREE_A).unwrap()[0].runs.truncate(2);
    disk.touch(TREE_A);
    let count = counted(&disk, dir.path());
    assert_eq!(held(&count, 2, Some("tree-a")), blocks(2, 0));
    assert!(!file(1).exists(), "the second file is let go");
}

#[test]
fn a_note_that_wont_read_or_a_file_of_runs_gone_has_the_subvolume_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    let first = counted(&disk, dir.path());
    scanned(&disk);
    fs::remove_file(dir.path().join(format!("{TREE_B}.0.runs"))).unwrap();
    let second = counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [TREE_B], "its runs are read afresh");
    assert_eq!(second.tally, first.tally);
    fs::write(dir.path().join("read.json"), "{ cut sho").unwrap();
    let third = counted(&disk, dir.path());
    assert_eq!(scanned(&disk).len(), 6, "with no note, every one is");
    assert_eq!(third.tally, first.tally);
}

#[test]
fn a_file_of_runs_that_wont_read_has_its_subvolume_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    let first = counted(&disk, dir.path());
    let kept = dir.path().join(format!("{TREE_B}.0.runs"));
    let whole = fs::read(&kept).unwrap();
    for (damaged, how) in [
        (&whole[..whole.len() - 1], "cut short"),
        (&b""[..], "empty"),
        (&b"{ not an opening"[..], "opened wrongly"),
    ] {
        scanned(&disk);
        fs::write(&kept, damaged).unwrap();
        let again = counted(&disk, dir.path());
        assert_eq!(scanned(&disk), [TREE_B], "one {how} is read afresh");
        assert_eq!(again.tally, first.tally, "and counts as before");
    }
}

#[test]
fn runs_spoiled_where_they_stand_fail_one_count_and_the_next_reads_all_again() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    let first = counted(&disk, dir.path());
    scanned(&disk);
    let kept = dir.path().join(format!("{TREE_B}.0.runs"));
    let mut spoiled = fs::read(&kept).unwrap();
    // As long as its opening says, and ending within a run.
    *spoiled.last_mut().unwrap() |= 0x80;
    fs::write(&kept, spoiled).unwrap();
    let classes = classes();
    let asked = Asked {
        classes: &classes,
        marks: Disk::marks(),
        declared: 1,
        folder: dir.path(),
        stop: &|| false,
    };
    let error = count(&disk, &asked).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData, "{error}");
    assert_eq!(
        scanned(&disk),
        [0u64; 0],
        "nothing says which until the tally"
    );
    let again = counted(&disk, dir.path());
    assert_eq!(scanned(&disk).len(), 6, "so the next reads every subvolume");
    assert_eq!(again.tally, first.tally, "and counts as before");
}

#[test]
fn a_subvolume_deleted_since_it_was_listed_is_left_out_and_the_rest_counted() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    disk.gone.set(Some(TREE_B));
    let count = counted(&disk, dir.path());
    assert_eq!(
        scanned(&disk),
        [FIRST, HOME, SWAP, TREE_A, NESTED],
        "the others are read"
    );
    assert_eq!(count.read, 5);
    assert_eq!(held(&count, 2, Some("tree-b")), blocks(0, 0));
    assert_eq!(
        held(&count, 2, Some("tree-a")),
        blocks(11, 0),
        "the run it shared with the one gone is its own"
    );
    // It was kept before, and is deleted before its turn at the next.
    disk.gone.set(None);
    let mut disk = disk;
    counted(&disk, dir.path());
    disk.touch(TREE_B);
    disk.gone.set(Some(TREE_B));
    let count = counted(&disk, dir.path());
    assert_eq!(held(&count, 2, Some("tree-b")), blocks(0, 0));
    assert!(
        !dir.path().join(format!("{TREE_B}.0.runs")).exists(),
        "the runs kept of it are let go"
    );
}

#[test]
fn a_subvolume_a_root_lies_in_is_read_again_when_it_comes_to_lie_elsewhere() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    // A root within the second work tree: a folder of it is scratch,
    // and its file at the top is still the tree's.
    disk.folder(TREE_B, 400, TOP, "scratch");
    disk.file(TREE_B, 258, 400, "log", &[(200 * BLOCK, 2 * BLOCK)]);
    let mut marks = Disk::marks();
    let scratch = Mark {
        class: 3,
        each: false,
    };
    marks.insert((TREE_B, 400), scratch);
    let count = counted_by(&disk, dir.path(), marks.clone(), 1).unwrap();
    assert_eq!(held(&count, 2, Some("tree-b")), blocks(5, 4));
    assert_eq!(held(&count, 3, None), blocks(2, 0));
    scanned(&disk);
    // The tree is moved into the account's own folder: nothing in it
    // changes, and its file at the top is no longer a work tree's.
    let moved = disk
        .subvolumes
        .iter_mut()
        .find(|subvolume| subvolume.root.id == TREE_B)
        .unwrap();
    moved.lies.as_mut().unwrap().folder = ACCOUNT;
    disk.touch(HOME);
    let count = counted_by(&disk, dir.path(), marks, 1).unwrap();
    assert_eq!(
        scanned(&disk),
        [HOME, TREE_B],
        "home, whose folders changed, and the tree, whose place did"
    );
    assert_eq!(held(&count, 2, Some("tree-b")), blocks(0, 0));
    assert_eq!(
        count.tally.classes[1],
        blocks(7, 4),
        "its file at the top is home's now"
    );
    assert_eq!(held(&count, 3, None), blocks(2, 0), "its scratch stays");
}

#[test]
fn a_count_told_to_stop_once_every_subvolume_is_read_stops_in_the_tally() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    let first = counted(&disk, dir.path());
    scanned(&disk);
    disk.stopped.set(true);
    assert!(
        counted_by(&disk, dir.path(), Disk::marks(), 1).is_none(),
        "with nothing to read, only the tally could have asked"
    );
    disk.stopped.set(false);
    let again = counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [0u64; 0], "and nothing is read for it");
    assert_eq!(again.tally, first.tally);
}

#[test]
fn the_runs_of_a_disk_not_counted_for_thirty_days_are_let_go_unless_one_counts_it() {
    let dir = tempfile::tempdir().unwrap();
    let now = std::time::SystemTime::now();
    let folder = |name: &str| dir.path().join(name);
    for (name, noted) in [
        ("ours", Some(KEPT_FOR)),
        ("gone", Some(KEPT_FOR)),
        ("counting", Some(KEPT_FOR)),
        ("counted", Some(KEPT_FOR / 2)),
        ("first", None),
    ] {
        fs::create_dir(folder(name)).unwrap();
        fs::write(folder(name).join("lock"), "").unwrap();
        if let Some(ago) = noted {
            let note = fs::File::create(folder(name).join("read.json")).unwrap();
            note.set_modified(now - ago).unwrap();
        }
    }
    let held = fs::File::open(folder("counting").join("lock")).unwrap();
    rustix::fs::flock(&held, rustix::fs::FlockOperation::LockExclusive).unwrap();
    let_go(dir.path(), &folder("ours"), now);
    let stand = ["ours", "gone", "counting", "counted", "first"].map(|name| folder(name).exists());
    assert_eq!(
        stand,
        [true, false, true, true, true],
        "only the one counted thirty days ago that nothing counts now"
    );
}

#[test]
fn a_count_goes_only_in_its_hours_with_no_hold_and_most_of_a_day_after_the_last() {
    // Local time is the test's own, so the hours are given as all or none.
    let always = Hours::parse("00:00-23:59").unwrap();
    let noon = 1_796_817_600.0;
    assert!(may_go(None, noon, false), "with no hours, at any");
    assert!(may_go(Some(&always), noon, false), "and within them");
    assert!(!may_go(None, noon, true), "never while writers are held");
    // Whatever the test's own time, noon there falls in one half of the day.
    let (morning, evening) = ("00:00-12:00", "12:00-00:00");
    let halves = [morning, evening].map(|half| Hours::parse(half).unwrap());
    let goes = halves.map(|half| may_go(Some(&half), noon, false));
    assert_ne!(goes[0], goes[1], "outside its hours it waits");
    assert!(due(None, noon), "a disk never counted is due");
    assert!(!due(Some(noon - 19.0 * 3600.0), noon), "not twice a night");
    assert!(due(Some(noon - 20.0 * 3600.0), noon), "but each night");
    assert_ne!(
        fingerprint("[\"\", \"home\"]"),
        fingerprint("[\"\", \"home\", \"trees\"]"),
        "a declaration changed is told from the one before"
    );
    assert_eq!(fingerprint(""), 0xcbf2_9ce4_8422_2325, "FNV-1a's start");
}

#[cfg(target_os = "linux")]
mod by_the_guard {
    use crate::daemon::{CALM, Home, tick_at, walks};
    use disk_guard::accounting::{Counted, kept};
    use disk_guard::clock::Tick;
    use disk_guard::config::{Class, Config, Scope};
    use disk_guard::daemon::{Counter, Guard, Senses};
    use disk_guard::units::Size;
    use std::fs;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::{Duration, Instant};

    /// How long a case waits for the count's thread before it fails: far
    /// longer than the thread takes on a loaded machine.
    const PATIENCE: Duration = Duration::from_secs(60);

    /// A machine's config that declares its home's folder a class, to
    /// be counted at any hour.
    fn declaring(home: &Home) -> Config {
        let mut config = home.config("100%", "100%");
        config.scope = Scope::System;
        config.account.hours = None;
        let class = Class {
            roots: vec![home.root.clone()],
            ..Class::default()
        };
        config.account.classes.insert("all of it".to_owned(), class);
        config
    }

    /// What a count of the disk `root` is on found, made up.
    fn found(root: &std::path::Path) -> std::io::Result<Option<Counted>> {
        Ok(Some(Counted {
            disk: disk_guard::pool::pool(root)?,
            at: 1.0,
            classes: Vec::new(),
            between: 0,
            runs: 7,
            subvolumes: 3,
            read: 2,
            seconds: 0.0,
            disk_read: None,
            kept_bytes: 0,
            notes: Vec::new(),
        }))
    }

    /// Has `guard` count with a counter that notes each asking in
    /// `asked`. Its first count reads until it is told to stop where
    /// `held`, and says nothing then; every other counts at once.
    fn counting(guard: &mut Guard, asked: &Arc<AtomicUsize>, held: bool) {
        let asked = Arc::clone(asked);
        let counter: Counter = Arc::new(move |root, _, _, _, stop| {
            if asked.fetch_add(1, Ordering::Relaxed) > 0 || !held {
                return found(root);
            }
            while !stop() {
                std::thread::yield_now();
            }
            Ok(None)
        });
        guard.count_with(counter);
    }

    /// The `step`th tick of a guard, five seconds after the one before,
    /// at the wall time `wall`.
    fn tick(wall: f64, step: u32) -> Tick {
        Tick {
            wall,
            ..tick_at(f64::from(step) * 5.0)
        }
    }

    /// Steps `guard` at `wall` until `done`, failing when it never is.
    fn until(guard: &mut Guard, wall: f64, done: &dyn Fn() -> bool) {
        let began = Instant::now();
        let mut step = 0;
        while !done() {
            assert!(began.elapsed() < PATIENCE, "the count never got there");
            step += 1;
            guard.step(&tick(wall, step), &CALM).unwrap();
            std::thread::yield_now();
        }
    }

    const NIGHT: f64 = 1_796_850_000.0;

    #[test]
    fn the_machines_guard_counts_once_a_night_keeps_it_and_journals_the_read() {
        let home = Home::new();
        let mut guard = home.guard(declaring(&home));
        let asked = Arc::new(AtomicUsize::new(0));
        counting(&mut guard, &asked, false);
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        let walk = &walks(&home, "account")[0];
        assert_eq!(walk["spared"], 1, "of three subvolumes, two read: {walk}");
        assert_eq!(walk.get("cut_short"), None, "and it ran through: {walk}");
        let all = kept(&home.root.join("state"));
        assert_eq!(all.len(), 1, "the count is kept for any account");
        assert_eq!(all[0].runs, 7, "as the counter gave it");
        // Most of a day on it isn't counted again, and a day on it is.
        let nineteen = NIGHT + 19.0 * 3600.0;
        for step in 0..20 {
            guard.step(&tick(nineteen, 1000 + step), &CALM).unwrap();
        }
        assert_eq!(asked.load(Ordering::Relaxed), 1, "not twice a night");
        let next = NIGHT + 20.0 * 3600.0;
        until(&mut guard, next, &|| asked.load(Ordering::Relaxed) == 2);
    }

    #[test]
    fn a_count_under_way_stands_down_for_a_writers_hold_and_begins_again_after() {
        let home = Home::new();
        let mark = home.root.join("hold");
        let mut config = declaring(&home);
        config.writer_holds = vec![mark.clone()];
        let mut guard = home.guard(config);
        let asked = Arc::new(AtomicUsize::new(0));
        counting(&mut guard, &asked, true);
        until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 1);
        assert_eq!(walks(&home, "account"), [0u8; 0], "it reads on");
        fs::write(&mark, "").unwrap();
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        let walk = &walks(&home, "account")[0];
        assert_eq!(walk["cut_short"], true, "journalled as cut short: {walk}");
        assert_eq!(kept(&home.root.join("state")), [], "and nothing is kept");
        assert_eq!(asked.load(Ordering::Relaxed), 1, "nor begun in the hold");
        fs::remove_file(&mark).unwrap();
        until(&mut guard, NIGHT, &|| asked.load(Ordering::Relaxed) == 2);
    }

    /// Steps a guard of `config` sensing `senses` for a while, and gives
    /// how many counts it began.
    fn begun(home: &Home, config: Config, senses: &Senses) -> usize {
        let mut guard = home.guard(config);
        let asked = Arc::new(AtomicUsize::new(0));
        counting(&mut guard, &asked, false);
        for step in 0..40 {
            guard.step(&tick(NIGHT, step), senses).unwrap();
            std::thread::yield_now();
        }
        asked.load(Ordering::Relaxed)
    }

    #[test]
    fn no_count_begins_for_an_accounts_guard_a_hold_low_power_or_a_nearly_full_disk() {
        let home = Home::new();
        assert_eq!(begun(&home, declaring(&home), &CALM), 1, "it may");
        let again = Home::new();
        let mut config = declaring(&again);
        config.scope = Scope::User;
        assert_eq!(
            begun(&again, config, &CALM),
            0,
            "only the machine's guard may read a disk's trees"
        );
        let mut config = declaring(&again);
        config.account.classes.clear();
        assert_eq!(begun(&again, config, &CALM), 0, "no class is declared");
        let mark = again.root.join("hold");
        fs::write(&mark, "").unwrap();
        let mut config = declaring(&again);
        config.writer_holds = vec![mark.clone()];
        assert_eq!(begun(&again, config, &CALM), 0, "a writers' hold stands");
        fs::remove_file(&mark).unwrap();
        let saving = Senses {
            saver: true,
            ..CALM
        };
        assert_eq!(
            begun(&again, declaring(&again), &saving),
            0,
            "the machine is saving power"
        );
        // Something of the guard's on the disk, so it reads its band.
        again.cold_scratch("old");
        let mut config = declaring(&again);
        config.bands.nearly_full = Size::Percent(100.0);
        assert_eq!(
            begun(&again, config, &CALM),
            0,
            "a nearly full disk has no room for the runs a count keeps"
        );
        assert_eq!(begun(&again, declaring(&again), &CALM), 1, "then it may");
    }

    #[test]
    fn a_guard_started_again_counts_only_once_the_count_kept_is_most_of_a_day_old() {
        let home = Home::new();
        let state = home.root.join("state");
        fs::create_dir_all(&state).unwrap();
        let mut last = found(&home.root).unwrap().unwrap();
        last.at = NIGHT - 3600.0;
        disk_guard::accounting::keep(&state, last).unwrap();
        assert_eq!(
            begun(&home, declaring(&home), &CALM),
            0,
            "counted an hour before it started"
        );
    }

    #[test]
    fn a_count_that_fails_is_said_journalled_as_cut_short_and_left_until_tomorrow() {
        let home = Home::new();
        let mut guard = home.guard(declaring(&home));
        let asked = Arc::new(AtomicUsize::new(0));
        let noted = Arc::clone(&asked);
        let counter: Counter = Arc::new(move |_, _, _, _, _| {
            noted.fetch_add(1, Ordering::Relaxed);
            Err(std::io::Error::other("the tree wouldn't read"))
        });
        guard.count_with(counter);
        until(&mut guard, NIGHT, &|| !walks(&home, "account").is_empty());
        let walk = &walks(&home, "account")[0];
        assert_eq!(walk["cut_short"], true, "{walk}");
        for step in 0..20 {
            guard.step(&tick(NIGHT, 1000 + step), &CALM).unwrap();
        }
        assert_eq!(asked.load(Ordering::Relaxed), 1, "not again this night");
    }
}
