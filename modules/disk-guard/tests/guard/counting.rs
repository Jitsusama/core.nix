//! A disk counted from its trees: every subvolume's runs read once,
//! placed in a class and tallied, an unchanged subvolume never read
//! again, and a count that was stopped going on from where it stopped.
//! The filesystem is `places.rs`'s made-up one.

use crate::places::{
    ACCOUNT, CLASSES, DEEP, Disk, FIRST, HOME, NESTED, SCRATCH, SWAP, SWAPFILE, TREE_A, TREE_B,
    TREES,
};
use disk_guard::config::Class;
use disk_guard::counting::{Asked, Count, by_class, count};
use disk_guard::places::Mark;
use disk_guard::runs::Held;
use disk_guard::tree_search::{Root, TOP};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

const BLOCK: u64 = 4096;

/// The made-up filesystem with files in it: one of the account's own,
/// one deep in a quest's scratch, the swap file, and a file in each work
/// tree, the two sharing a run as a copy by reference does.
pub(super) fn disk() -> Disk {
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

pub(super) fn classes() -> Vec<String> {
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

pub(super) fn counted(disk: &Disk, folder: &Path) -> Count {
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
pub(super) fn scanned(disk: &Disk) -> Vec<u64> {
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

#[test]
fn a_thing_deleted_is_named_no_more_though_another_subvolumes_runs_stand_unread() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    let first = counted(&disk, dir.path());
    let quest = (3, Some("quest-a".to_owned()));
    assert!(first.places.contains(&quest), "named while it stands");
    // The quest's one file goes. The swap file's subvolume, read after
    // the home's and holding nothing of the quest, stands unread.
    let files = disk.files.get_mut(&HOME).unwrap();
    files.retain(|file| file.folder != DEEP);
    disk.touch(HOME);
    scanned(&disk);
    let second = counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [HOME], "only the home is read again");
    let named = &second.places;
    assert!(
        !named.contains(&quest),
        "a thing gone is named no more: {named:?}"
    );
}

#[test]
fn runs_kept_by_a_build_whose_files_named_every_place_are_read_again_once() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    counted(&disk, dir.path());
    scanned(&disk);
    // As that build kept them: declared as the count was asked, no more.
    let note = dir.path().join("read.json");
    let mut kept: serde_json::Value = serde_json::from_slice(&fs::read(&note).unwrap()).unwrap();
    for read in kept.as_object_mut().unwrap().values_mut() {
        read["declared"] = 1.into();
    }
    fs::write(&note, kept.to_string()).unwrap();
    counted(&disk, dir.path());
    let marked = [HOME, SWAP];
    assert_eq!(scanned(&disk), marked, "each a root lies in, and no other");
    counted(&disk, dir.path());
    assert_eq!(scanned(&disk), [0u64; 0], "and only the once");
}

#[test]
fn what_a_count_found_is_said_by_class_with_the_largest_of_each_first() {
    let dir = tempfile::tempdir().unwrap();
    let mut count = counted(&disk(), dir.path());
    let is_second = |(_, item): &(u32, Option<String>)| item.as_deref() == Some("tree-b");
    let second = count.places.iter().position(is_second).unwrap();
    // The second tree comes to hold the most; a file lies in no class;
    // the home, the scratch and the swap file hold nothing.
    count.tally.places[second] = blocks(9, 0);
    count.tally.classes[0] = blocks(1, 0);
    for emptied in [1, 3, 4] {
        count.tally.classes[emptied] = blocks(0, 0);
    }
    let declared: BTreeMap<String, Class> = ["trees", "scratch"]
        .map(|name| {
            let class = Class {
                roots: vec![format!("/{name}").into()],
                each: true,
                made_by: "a case".to_owned(),
                what_for: "showing".to_owned(),
                part: format!("{name}part"),
            };
            (name.to_owned(), class)
        })
        .into();
    let swaps = [PathBuf::from("/swap/swapfile")];
    let said = by_class(&classes(), &declared, &swaps, &count);
    let names = |said: &[disk_guard::accounting::Class]| -> Vec<String> {
        said.iter().map(|class| class.name.clone()).collect()
    };
    assert_eq!(
        names(&said),
        ["in no class", "trees", "scratch", "swap files"],
        "the home, undeclared and empty, is left out; the scratch, declared, isn't"
    );
    let trees = &said[1];
    let items: Vec<&str> = trees.items.iter().map(|item| item.name.as_str()).collect();
    assert_eq!(items, ["tree-b", "tree-a"], "the one holding most first");
    assert_eq!(trees.items[0].own, 9 * BLOCK, "with what it holds");
    let told = [&trees.made_by, &trees.what_for, &trees.part];
    assert_eq!(told, ["a case", "showing", "treespart"], "as declared");
    assert_eq!(trees.roots, [PathBuf::from("/trees")], "with its roots");
    assert_eq!(said[3].roots, swaps, "the swap files are the class's roots");
    let unswapped = by_class(&classes(), &declared, &[], &count);
    assert_eq!(
        names(&unswapped),
        ["in no class", "trees", "scratch"],
        "with no swap file there, an empty class of them is left out"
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
    // As a guard that lays its files out another way leaves one, where
    // its note failed to save after the file was written.
    let says = b"\"layout\":1";
    let at = whole.windows(says.len()).position(|part| part == says);
    let mut later = whole.clone();
    later[at.expect("a file of runs says no layout") + says.len() - 1] = b'2';
    for (damaged, how) in [
        (&whole[..whole.len() - 1], "cut short"),
        (&b""[..], "empty"),
        (&b"{ not an opening"[..], "opened wrongly"),
        (&later[..], "of a later layout"),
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
fn a_subvolume_whose_holder_was_deleted_is_left_out_where_roots_lie_in_it_and_in_no_class_else() {
    let dir = tempfile::tempdir().unwrap();
    let (plain, rooted) = (270, 271);
    let mut disk = disk();
    // Both lie deep in a quest's scratch in home; a root lies in one.
    disk.subvolume(plain, Some((HOME, DEEP, "plain")));
    disk.subvolume(rooted, Some((HOME, DEEP, "rooted")));
    disk.file(plain, 257, TOP, "kept", &[(70 * BLOCK, 7 * BLOCK)]);
    disk.file(rooted, 257, TOP, "kept", &[(80 * BLOCK, 8 * BLOCK)]);
    let mut marks = Disk::marks();
    let within = Mark {
        class: 2,
        each: false,
    };
    marks.insert((rooted, 400), within);
    let count = counted_by(&disk, dir.path(), marks.clone(), 1).unwrap();
    assert_eq!(held(&count, 3, Some("quest-a")), blocks(3 + 7 + 8, 0));
    scanned(&disk);
    // Home goes: its folders no longer say where they lie.
    disk.gone.set(Some(HOME));
    disk.touch(rooted);
    let count = counted_by(&disk, dir.path(), marks, 1).unwrap();
    assert_eq!(scanned(&disk), [0u64; 0], "the one roots lie in isn't read");
    assert_eq!(
        held(&count, 0, None),
        blocks(7, 0),
        "the other, read before, lies in no class now"
    );
    let kept = dir.path().join(format!("{rooted}.0.runs"));
    assert!(
        !kept.exists(),
        "and the runs of the one left out are let go"
    );
}

/// Holds a count's failure to be of keeping its runs, and said as that.
fn said_as_keeping(failed: &std::io::Error) {
    let said = failed.to_string();
    assert!(
        said.contains("keeping the runs"),
        "it says what failed: {said}"
    );
    assert_ne!(
        failed.kind(),
        std::io::ErrorKind::NotFound,
        "not as a path gone"
    );
}

#[test]
fn a_count_whose_own_files_are_taken_from_under_it_fails_rather_than_leaving_out_what_it_read() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("runs");
    let disk = disk();
    *disk.removes.borrow_mut() = Some(folder.clone());
    let classes = classes();
    let asked = Asked {
        classes: &classes,
        marks: Disk::marks(),
        declared: 1,
        folder: &folder,
        stop: &|| false,
    };
    let failed = count(&disk, &asked).expect_err("its runs had nowhere to be kept");
    said_as_keeping(&failed);
}

#[test]
fn a_count_whose_folder_goes_as_it_keeps_part_of_a_subvolume_fails_as_that_too() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("runs");
    let mut huge = Disk::new();
    let many = (1 << 20) + 3;
    let runs: Vec<(u64, u64)> = (0..many).map(|index| (index * 2 * BLOCK, BLOCK)).collect();
    // In the last subvolume listed: a count that took the failed write
    // for a subvolume gone and read on would have none left whose own
    // end said the same, and so would end otherwise.
    huge.file(NESTED, 257, TOP, "huge", &runs);
    // Gone once that subvolume's read is under way, so the first file
    // of its runs, written with more to read, has nowhere to go.
    let taken = std::cell::Cell::new(false);
    let take = || {
        if !taken.get() && huge.scans.borrow().contains(&NESTED) {
            fs::remove_dir_all(&folder).unwrap();
            taken.set(true);
        }
        false
    };
    let classes = classes();
    let asked = Asked {
        classes: &classes,
        marks: Disk::marks(),
        declared: 1,
        folder: &folder,
        stop: &take,
    };
    let failed = count(&huge, &asked).expect_err("its runs had nowhere to be kept");
    said_as_keeping(&failed);
}

#[test]
fn a_class_cut_short_as_a_subvolume_was_read_is_said_at_each_count_until_it_is_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = Disk::new();
    // The work trees take all but a few of the names a count gives, and
    // a subvolume whose top counts each file apart, as scratch, holds
    // more than are left.
    let trees = u64::try_from(disk_guard::places::PLACES).unwrap() - 10;
    let leaked = |name: String| -> &'static str { Box::leak(name.into_boxed_str()) };
    for tree in 0..trees {
        let name = leaked(format!("tree-{tree}"));
        disk.file(HOME, 1000 + tree, TREES, name, &[(tree * 2 * BLOCK, BLOCK)]);
    }
    for quest in 0..50 {
        let name = leaked(format!("quest-{quest}"));
        let at = (trees + quest) * 2 * BLOCK;
        disk.file(TREE_B, 300 + quest, TOP, name, &[(at, BLOCK)]);
    }
    let mut marks = Disk::marks();
    let each = Mark {
        class: 3,
        each: true,
    };
    marks.insert((TREE_B, TOP), each);
    let count = |disk: &Disk| counted_by(disk, dir.path(), marks.clone(), 1).unwrap();
    let first = count(&disk);
    let cut = first.unnamed.contains(&3);
    assert!(cut, "scratch is cut short as it is read: {first:?}");
    // The trees go, so home is read again and every name fits; the
    // subvolume cut short isn't, and its runs stay kept as they were.
    disk.files.get_mut(&HOME).unwrap().truncate(3);
    disk.touch(HOME);
    scanned(&disk);
    let second = count(&disk);
    assert_eq!(scanned(&disk), [HOME], "only home changed");
    assert_eq!(
        second.unnamed,
        [3],
        "the runs kept still hold some of scratch as the class"
    );
    assert_eq!(held(&second, 3, None), held(&first, 3, None));
    disk.touch(TREE_B);
    let third = count(&disk);
    assert_eq!(
        third.unnamed, [0u32; 0],
        "said no more once it is read whole"
    );
    assert_eq!(held(&third, 3, None), Held::default());
}

#[test]
fn a_class_cut_short_between_two_reads_isnt_kept_with_the_subvolume_read_after() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = Disk::new();
    // The work trees take every name a count gives, so the second work
    // tree, which a root lies in, is placed as its class alone before
    // it is read or passed over.
    let trees = u64::try_from(disk_guard::places::PLACES).unwrap();
    for tree in 0..trees {
        let name: &'static str = Box::leak(format!("tree-{tree}").into_boxed_str());
        disk.file(HOME, 1000 + tree, TREES, name, &[(tree * 2 * BLOCK, BLOCK)]);
    }
    disk.folder(TREE_B, 400, TOP, "scratch");
    let mut marks = Disk::marks();
    let scratch = Mark {
        class: 3,
        each: false,
    };
    marks.insert((TREE_B, 400), scratch);
    let count = |disk: &Disk| counted_by(disk, dir.path(), marks.clone(), 1).unwrap();
    assert_eq!(count(&disk).unnamed, [2], "the work trees are cut short");
    // Home is read again and spends the names again; the second work
    // tree stands, so it is placed, cut short, and passed over; the
    // subvolume after it changed, and is read.
    disk.touch(HOME);
    disk.touch(NESTED);
    scanned(&disk);
    assert_eq!(count(&disk).unnamed, [2], "as before");
    assert_eq!(scanned(&disk), [HOME, NESTED], "the tree between stood");
    // The trees go, so every name fits. Home is read again, and the
    // second work tree, which was kept as cut short; what the read
    // after the tree kept is asked as it stands.
    disk.files.get_mut(&HOME).unwrap().truncate(3);
    disk.touch(HOME);
    scanned(&disk);
    let third = count(&disk);
    let read_again = scanned(&disk);
    assert_eq!(read_again, [HOME, TREE_B], "and nothing after the tree");
    assert_eq!(
        third.unnamed, [0u32; 0],
        "the subvolume read after it kept nothing as cut short: none of its own was"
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
