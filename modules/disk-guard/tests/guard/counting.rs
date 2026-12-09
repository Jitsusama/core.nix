//! A disk counted from its trees: every subvolume's runs read once,
//! placed in a class and tallied, an unchanged subvolume never read
//! again, and a count that was stopped going on from where it stopped.
//! The filesystem is `places.rs`'s made-up one.

use crate::places::{
    ACCOUNT, CLASSES, DEEP, Disk, FIRST, HOME, NESTED, SCRATCH, SWAP, SWAPFILE, TREE_A, TREE_B,
};
use disk_guard::counting::{Asked, Count, count, due, fingerprint, may_go};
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
    let left: Vec<std::path::PathBuf> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "new"))
        .collect();
    assert!(left.is_empty(), "the subvolume it stopped in left {left:?}");
    assert!(!dir.path().join(format!("{TREE_A}.0.runs")).exists());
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
    assert!(dir.path().join(format!("{TREE_A}.1.runs")).exists());
    assert!(!dir.path().join(format!("{TREE_A}.2.runs")).exists());
    assert_eq!(count.tally.runs, many, "each run once across both");
    assert_eq!(held(&count, 2, Some("tree-a")), blocks(many, 0));
    scanned(&disk);
    // Rewritten far smaller: the second file is no longer its.
    disk.files.get_mut(&TREE_A).unwrap()[0].runs.truncate(2);
    disk.touch(TREE_A);
    let count = counted(&disk, dir.path());
    assert_eq!(held(&count, 2, Some("tree-a")), blocks(2, 0));
    assert!(!dir.path().join(format!("{TREE_A}.1.runs")).exists());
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
fn a_count_goes_only_in_its_hours_with_no_hold_and_most_of_a_day_after_the_last() {
    // Local time is the test's own, so the hours are given as all or none.
    let always = Hours::parse("00:00-23:59").unwrap();
    let noon = 1_796_817_600.0;
    assert!(may_go(None, noon, false), "with no hours, at any");
    assert!(may_go(Some(&always), noon, false));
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
    use disk_guard::config::{Class, Scope};
    use std::time::Duration;

    /// A guard of `scope` whose machine declares its own folder a class,
    /// to be counted at any hour, stepped three times a moment apart.
    fn stepped(scope: Scope) -> Home {
        let home = Home::new();
        let mut config = home.config("100%", "100%");
        config.scope = scope;
        config.account.hours = None;
        let class = Class {
            roots: vec![home.root.clone()],
            ..Class::default()
        };
        config.account.classes.insert("all of it".to_owned(), class);
        let mut guard = home.guard(config);
        for step in 0..3 {
            guard.step(&tick_at(f64::from(step) * 5.0), &CALM).unwrap();
            // The count is a thread of its own, which the next step ends.
            std::thread::sleep(Duration::from_millis(100));
        }
        home
    }

    #[test]
    fn a_disk_whose_trees_cant_be_read_is_left_uncounted_and_the_guard_steps_on() {
        // The test's own disk is no Btrfs one, or one only root may
        // search: a real count is the VM test's to prove.
        // SAFETY: geteuid only reads the process's own credentials.
        if unsafe { libc::geteuid() } == 0 {
            return;
        }
        let home = stepped(Scope::System);
        assert!(
            !home.root.join("state/account.json").exists(),
            "no count is kept of a disk that couldn't be counted"
        );
        assert_eq!(walks(&home, "account"), [0u8; 0], "nor a walk journalled");
    }

    #[test]
    fn an_accounts_guard_counts_nothing_whatever_its_config_declares() {
        let home = stepped(Scope::User);
        assert!(
            !home.root.join("state/account").exists(),
            "only the machine's guard may read a disk's trees"
        );
    }
}
