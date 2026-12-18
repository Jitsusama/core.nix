//! A count says what of each run nothing reads, by item, by class and
//! for the disk, from what each file's parts read of the runs they are
//! kept in. The filesystem is `places.rs`'s made-up one.

use super::counting::{classes, counted, disk, scanned};
use crate::places::{Disk, HOME, SCRATCH, TREE_A, TREE_B};
use disk_guard::config::Class;
use disk_guard::counting::by_class;
use disk_guard::runs::Part;
use disk_guard::tree_search::TOP;
use std::collections::BTreeMap;
use std::fs;

const BLOCK: u64 = 4096;

/// The stretch from block `from`, `blocks` long, of a run `of` blocks
/// long once read.
fn part(from: u32, blocks: u32, of: u32) -> Part {
    Part {
        from: from * 4096,
        bytes: blocks * 4096,
        of: of * 4096,
    }
}

/// A file of the subvolume `tree`, in `folder`, that reads only
/// `parts` of the run at block `at`, which is `of` blocks long: one
/// rewritten in place since the run was written.
fn rewritten(disk: &mut Disk, tree: u64, folder: u64, (at, of): (u64, u32), parts: &[(u32, u32)]) {
    disk.file(tree, 900, folder, "ledger", &[]);
    let file = disk.files.get_mut(&tree).unwrap().last_mut().unwrap();
    let parts = parts.iter();
    file.partly = parts
        .map(|&(from, blocks)| (at * BLOCK, u64::from(of) * BLOCK, part(from, blocks, of)))
        .collect();
}

/// The machine's declaration of the trees and the scratch, each folder
/// of which is counted apart.
fn declared() -> BTreeMap<String, Class> {
    ["trees", "scratch"]
        .map(|name| {
            let class = Class {
                roots: vec![format!("/{name}").into()],
                each: true,
                made_by: "a case".to_owned(),
                what_for: "showing".to_owned(),
                part: String::new(),
            };
            (name.to_owned(), class)
        })
        .into()
}

#[test]
fn a_file_rewritten_in_place_counts_what_its_runs_keep_unread_and_a_fresh_file_counts_none() {
    // The folder of a quest that holds one file and nothing else.
    const ALONE: u64 = 399;
    let dir = tempfile::tempdir().unwrap();
    let mut disk = disk();
    // A work tree's, a subvolume of its own, which reads two quarters
    // of its run; and a quest's, placed file by file in the home's
    // subvolume, which reads a quarter of its. The quest holds nothing
    // else, as a folder of one image rewritten in place: no run read
    // whole names its place.
    disk.folder(HOME, ALONE, SCRATCH, "quest-b");
    rewritten(&mut disk, TREE_B, TOP, (70, 32), &[(0, 8), (16, 8)]);
    rewritten(&mut disk, HOME, ALONE, (200, 8), &[(0, 2)]);
    let count = counted(&disk, dir.path());
    assert_eq!(
        count.tally.unread.disk,
        22 * BLOCK,
        "half of the one run and three quarters of the other: {count:?}"
    );
    let said = by_class(&classes(), &declared(), &[], &count);
    let class = |name: &str| said.iter().find(|class| class.name == name).unwrap();
    let unread = |name: &str, item: &str| {
        let items = &class(name).items;
        items
            .iter()
            .find(|found| found.name == item)
            .unwrap()
            .unread
    };
    assert_eq!(
        class("trees").unread,
        Some(16 * BLOCK),
        "by class: {said:?}"
    );
    assert_eq!(class("scratch").unread, Some(6 * BLOCK), "{said:?}");
    assert_eq!(
        unread("trees", "tree-b"),
        Some(16 * BLOCK),
        "and by item, the tree whose file was rewritten: {said:?}"
    );
    assert_eq!(
        (unread("scratch", "quest-b"), unread("scratch", "quest-a")),
        (Some(6 * BLOCK), Some(0)),
        "a place only runs read in part name was counted to another: {said:?}"
    );
    assert_eq!(
        (unread("trees", "tree-a"), class("home").unread),
        (Some(0), Some(0)),
        "a tree and a class of fresh files keep nothing unread, and say so: {said:?}"
    );
    let held = &class("trees").items;
    let tree_b = held.iter().find(|item| item.name == "tree-b").unwrap();
    assert_eq!(
        (tree_b.own, tree_b.shared),
        (37 * BLOCK, 4 * BLOCK),
        "the run is held whole in what the tree holds, as it was before it was said apart"
    );
}

#[test]
fn runs_kept_by_a_guard_from_before_they_said_what_is_read_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    let first = counted(&disk, dir.path());
    scanned(&disk);
    // The second tree's two runs as that guard kept them: each as how
    // far it starts past the last and its length, in blocks.
    let kept = dir.path().join(format!("{TREE_B}.0.runs"));
    fs::write(
        &kept,
        b"{\"unit\":4096,\"bytes\":4,\"places\":null}\n\x28\x04\x0a\x05",
    )
    .unwrap();
    let second = counted(&disk, dir.path());
    assert_eq!(
        scanned(&disk),
        [TREE_B],
        "its subvolume is read afresh though nothing wrote to it"
    );
    assert_eq!(second.tally, first.tally, "and counts as it did");
}

// A count that read a subvolume anew and then couldn't save its note
// leaves files of the new layout under a note from before, which says
// how many files there were then. Each file opens, and where a
// subvolume came out in more of them the note names too few.
#[test]
fn a_note_from_before_the_layout_has_its_subvolume_read_again_though_each_file_opens() {
    let dir = tempfile::tempdir().unwrap();
    let disk = disk();
    let first = counted(&disk, dir.path());
    scanned(&disk);
    let note = dir.path().join("read.json");
    let raw = fs::read_to_string(&note).unwrap();
    let mut kept: serde_json::Value = serde_json::from_str(&raw).unwrap();
    for read in kept.as_object_mut().unwrap().values_mut() {
        let layout = read.as_object_mut().unwrap().remove("layout");
        assert!(layout.is_some(), "a note says no layout: {raw}");
    }
    fs::write(&note, kept.to_string()).unwrap();
    let second = counted(&disk, dir.path());
    assert_eq!(
        scanned(&disk).len(),
        6,
        "a subvolume whose note says no layout was taken as read"
    );
    assert_eq!(second.tally, first.tally, "and counts as it did");
    counted(&disk, dir.path());
    assert_eq!(
        scanned(&disk),
        [0u64; 0],
        "once noted anew, none is read again"
    );
}

#[test]
fn runs_read_in_part_fill_a_file_of_runs_twice_as_fast_as_runs_read_whole() {
    let dir = tempfile::tempdir().unwrap();
    let mut disk = Disk::new();
    let many: u64 = (1 << 19) + 3;
    disk.file(TREE_A, 257, TOP, "huge", &[]);
    let file = &mut disk.files.get_mut(&TREE_A).unwrap()[0];
    file.partly = (0..many)
        .map(|index| (index * 4 * BLOCK, 2 * BLOCK, part(0, 1, 2)))
        .collect();
    let count = counted(&disk, dir.path());
    let file = |index: u32| dir.path().join(format!("{TREE_A}.{index}.runs"));
    assert_eq!(
        [file(0).exists(), file(1).exists(), file(2).exists()],
        [true, true, false],
        "half a million to a file, since each is held with the part read of it, and the \
         three past them in a second"
    );
    assert_eq!(count.tally.runs, many, "each run once across both");
    assert_eq!(count.tally.unread.disk, many * BLOCK, "half of each");
}
