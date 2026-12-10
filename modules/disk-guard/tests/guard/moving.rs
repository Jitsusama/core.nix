//! Whether a disk is being moved: what the kernel's line names, a
//! count's watch of it, over a file a case writes as the kernel would,
//! and a count of `places.rs`'s made-up filesystem under that watch.

use crate::places::{CLASSES, Disk, FIRST, HOME, SWAP, TREE_A, TREE_B};
use disk_guard::counting::{Asked, Count};
use disk_guard::moving::{Watch, moved, moving, operation, watched};
use disk_guard::tree_search::TOP;
use std::cell::Cell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Long enough that a watch never looks a second time by itself.
const NEVER: Duration = Duration::from_secs(3600);
const SECOND: Duration = Duration::from_secs(1);

/// A folder holding a disk's line, which says `said`.
fn line(said: &str) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    let line = folder.path().join("exclusive_operation");
    fs::write(&line, said).unwrap();
    (folder, line)
}

#[test]
fn a_disk_is_being_moved_under_any_operation_but_none_and_a_paused_balance() {
    assert_eq!(operation("none\n"), None, "nothing is under way");
    let paused = operation("balance paused\n");
    assert_eq!(paused, None, "a paused balance moves nothing");
    assert_eq!(operation("balance\n"), Some("balance"), "named as said");
    let removal = operation("device remove\n");
    assert_eq!(removal, Some("device remove"), "as any other is");
    let unnamed = operation("\n");
    assert_eq!(unnamed, Some("unnamed operation"), "one left unnamed waits");
}

#[test]
fn a_path_that_isnt_there_has_nothing_moving_it_and_a_folder_with_no_line_no_watch() {
    let folder = tempfile::tempdir().unwrap();
    let nowhere = folder.path().join("gone");
    assert_eq!(moving(&nowhere), None, "no disk there is one to wait for");
    let unwatched = Watch::on(folder.path()).map(|_| ()).unwrap_err();
    let said = unwatched.to_string();
    assert!(said.contains("5.10"), "a count there couldn't tell: {said}");
    let (folder, _line) = line("none\n");
    let watch = Watch::on(folder.path()).unwrap();
    assert_eq!(watch.ended(), None, "a folder with the line is watched");
}

#[test]
fn a_watch_goes_on_saying_an_operation_it_once_saw() {
    let (_folder, line) = line("none\n");
    let watch = Watch::over(line.clone(), Duration::ZERO);
    assert!(!watch.seen(), "a still disk has nothing seen");
    assert_eq!(watch.ended(), None, "nor as its count ends");
    fs::write(&line, "balance\n").unwrap();
    assert!(watch.seen(), "a balance begun is seen at the next look");
    fs::write(&line, "none\n").unwrap();
    assert!(watch.seen(), "and stays seen once it ends");
    let ended = watch.ended();
    assert_eq!(ended.as_deref(), Some("balance"), "named as the count ends");
}

#[test]
fn a_watch_looks_again_only_after_a_while_but_always_as_its_count_ends() {
    let (_folder, line) = line("balance\n");
    let moved_at_first = Watch::over(line.clone(), NEVER);
    assert!(moved_at_first.seen(), "it looks as it is made");
    fs::write(&line, "none\n").unwrap();
    let watch = Watch::over(line.clone(), NEVER);
    fs::write(&line, "resize\n").unwrap();
    assert!(!watch.seen(), "not looked at again so soon");
    let ended = watch.ended();
    assert_eq!(ended.as_deref(), Some("resize"), "but looked at as it ends");
}

#[test]
fn a_watch_times_its_next_look_from_its_last_one() {
    let (_folder, line) = line("none\n");
    let (began, passed) = (Instant::now(), Rc::new(Cell::new(Duration::ZERO)));
    let read = Rc::clone(&passed);
    let watch = Watch::timed(line.clone(), SECOND, Box::new(move || began + read.get()));
    passed.set(SECOND);
    assert!(!watch.seen(), "a still disk, looked at a second on");
    fs::write(&line, "balance\n").unwrap();
    passed.set(SECOND + SECOND / 2);
    assert!(!watch.seen(), "not again half a second after that look");
    passed.set(2 * SECOND);
    assert!(watch.seen(), "but a second after it");
}

#[test]
fn a_line_gone_from_under_a_watch_or_one_that_wont_read_is_taken_as_an_operation() {
    let folder = tempfile::tempdir().unwrap();
    let absent = Watch::over(folder.path().join("absent"), Duration::ZERO);
    let said = absent.ended().unwrap_or_default();
    assert!(said.contains("line is gone"), "a count can't tell: {said}");
    // A folder reads as no file does.
    let unread = Watch::over(folder.path().to_owned(), Duration::ZERO);
    let said = unread.ended().unwrap_or_default();
    assert!(said.contains("wouldn't read"), "nor here: {said}");
}

#[test]
fn a_count_moved_under_fails_as_busy_and_names_what_moved_it() {
    let failed = moved("balance");
    assert_eq!(failed.kind(), io::ErrorKind::ResourceBusy, "{failed}");
    let said = failed.to_string();
    assert_eq!(
        said, "the disk's balance moves what a count reads",
        "{said}"
    );
}

/// The made-up filesystem with a file in each work tree.
fn trees() -> Disk {
    let mut disk = Disk::new();
    disk.file(TREE_A, 257, TOP, "source", &[(4096, 4096)]);
    disk.file(TREE_B, 257, TOP, "source", &[(8192, 4096)]);
    disk
}

/// Counts `disk` into `folder` under `watch`, asking `stop` whether to
/// stop.
fn counted(
    disk: &Disk,
    folder: &Path,
    watch: &Watch,
    stop: &dyn Fn() -> bool,
) -> io::Result<Option<Count>> {
    let classes: Vec<String> = CLASSES.iter().map(|&class| class.to_owned()).collect();
    let asked = Asked {
        classes: &classes,
        marks: Disk::marks(),
        declared: 1,
        folder,
        stop,
    };
    watched(disk, &asked, watch)
}

/// Whether `ended` is a count failed as busy, and what it said.
fn busy(ended: io::Result<Option<Count>>) -> (bool, String) {
    let failed = ended.map(|_| ()).unwrap_err();
    let kind = failed.kind();
    (kind == io::ErrorKind::ResourceBusy, failed.to_string())
}

#[test]
fn a_count_of_a_still_disk_is_whole_and_one_begun_beside_an_operation_reads_nothing() {
    let (folder, line) = line("none\n");
    let kept = folder.path().join("kept");
    let disk = trees();
    let watch = Watch::over(line.clone(), Duration::ZERO);
    let count = counted(&disk, &kept, &watch, &|| false).unwrap().unwrap();
    assert_eq!(count.read, disk.subvolumes.len(), "every subvolume is read");
    let stopped = trees();
    stopped.pending.set(true);
    let told = counted(&stopped, &folder.path().join("told"), &watch, &|| true);
    assert_eq!(told.unwrap(), None, "one told to stop stops as any does");
    assert!(stopped.pending.get(), "with no commit asked of the disk");
    // Begun after the watch was made, which no look as it goes meets.
    let disk = trees();
    disk.pending.set(true);
    let watch = Watch::over(line.clone(), NEVER);
    fs::write(&line, "balance\n").unwrap();
    let unread = folder.path().join("unread");
    let (refused, said) = busy(counted(&disk, &unread, &watch, &|| false));
    assert!(
        refused && said.contains("balance"),
        "refused as busy: {said}"
    );
    assert_eq!(disk.scans.borrow().len(), 0, "before any subvolume is read");
    assert!(disk.pending.get(), "or the disk is asked to commit");
}

#[test]
fn a_move_over_before_a_count_whose_last_change_waits_for_a_commit_fails_no_count() {
    let (folder, line) = line("none\n");
    let kept = folder.path().join("kept");
    let disk = trees();
    // A relocation that ended a moment ago: the kernel's line says
    // nothing moves the disk, and the tree of moves is stamped once
    // more at the next commit.
    disk.pending.set(true);
    let watch = Watch::over(line, Duration::ZERO);
    let whole = counted(&disk, &kept, &watch, &|| false).unwrap();
    assert!(whole.is_some(), "the count has the disk commit first");
    assert_eq!(disk.moves.get(), 1, "which stamped what was pending");
}

#[test]
fn a_move_begun_between_a_counts_stamp_and_its_opening_look_is_found_by_the_stamp() {
    let (folder, line) = line("none\n");
    let kept = folder.path().join("kept");
    let disk = Rc::new(trees());
    let (began, readings) = (Instant::now(), Cell::new(0));
    let moved = Rc::clone(&disk);
    // A watch reads its clock twice as it is made and once at each
    // look. Its fourth reading is the look a count makes once it has
    // its stamp: the relocation begins there, and is over before any
    // look after.
    let clock = move || {
        readings.set(readings.get() + 1);
        if readings.get() == 4 {
            moved.moves.set(moved.moves.get() + 1);
        }
        began
    };
    let watch = Watch::timed(line, NEVER, Box::new(clock));
    let (moved, said) = busy(counted(&disk, &kept, &watch, &|| false));
    assert!(
        moved && said.contains("relocation"),
        "the stamp was taken before that look: {said}"
    );
}

#[test]
fn an_operation_that_begins_as_a_count_reads_fails_it_with_what_it_finished_kept() {
    let (folder, line) = line("none\n");
    let kept = folder.path().join("kept");
    let disk = trees();
    // Begun as the first work tree is read.
    let balanced = || {
        if disk.scans.borrow().contains(&TREE_A) {
            fs::write(&line, "balance\n").unwrap();
        }
        false
    };
    let watch = Watch::over(line.clone(), Duration::ZERO);
    let (moved, said) = busy(counted(&disk, &kept, &watch, &balanced));
    assert!(moved && said.contains("balance"), "failed as busy: {said}");
    assert_eq!(
        *disk.scans.borrow().last().unwrap(),
        TREE_A,
        "it reads no more"
    );
    let read = fs::read_to_string(kept.join("read.json")).unwrap();
    let read: serde_json::Value = serde_json::from_str(&read).unwrap();
    let mut finished: Vec<&String> = read.as_object().unwrap().keys().collect();
    finished.sort();
    let before = [HOME, SWAP, FIRST].map(|tree| tree.to_string());
    assert_eq!(finished, before.iter().collect::<Vec<_>>(), "{read}");
}

#[test]
fn an_operation_met_only_by_the_look_as_a_count_ends_fails_it_whatever_else_did() {
    let (folder, line) = line("none\n");
    let kept = folder.path().join("kept");
    let disk = trees();
    // Begun once the count reads: one begun before its stamp is taken
    // is met by the look after it, with nothing read.
    let began = || {
        if !disk.scans.borrow().is_empty() {
            fs::write(&line, "resize\n").unwrap();
        }
        false
    };
    // No look falls between the first and the last.
    let watch = Watch::over(line.clone(), NEVER);
    let (moved, said) = busy(counted(&disk, &kept, &watch, &began));
    assert!(moved && said.contains("resize"), "failed as busy: {said}");
    assert_eq!(disk.scans.borrow().len(), 6, "though it read to its end");
    // A count that fails of something else beside one says the move.
    let (disk, again) = (trees(), folder.path().join("again"));
    fs::write(&line, "none\n").unwrap();
    let broke = || {
        if again.is_dir() {
            fs::remove_dir_all(&again).unwrap();
            fs::write(&again, "").unwrap();
            fs::write(&line, "balance\n").unwrap();
        }
        false
    };
    let watch = Watch::over(line.clone(), NEVER);
    let (moved, said) = busy(counted(&disk, &again, &watch, &broke));
    assert!(
        moved && said.contains("balance"),
        "not its own failure: {said}"
    );
    // Nor beside a move that only the stamp shows.
    let (disk, third) = (trees(), folder.path().join("third"));
    fs::write(&line, "none\n").unwrap();
    disk.moved_in.set(Some(TREE_A));
    let broke = || {
        if disk.scans.borrow().contains(&TREE_A) && third.is_dir() {
            fs::remove_dir_all(&third).unwrap();
            fs::write(&third, "").unwrap();
        }
        false
    };
    let watch = Watch::over(line.clone(), NEVER);
    let (moved, said) = busy(counted(&disk, &third, &watch, &broke));
    assert!(
        moved && said.contains("relocation"),
        "not its own failure: {said}"
    );
}

#[test]
fn a_disk_moved_as_it_was_read_with_no_look_meeting_it_fails_the_count() {
    let (folder, line) = line("none\n");
    let kept = folder.path().join("kept");
    let disk = trees();
    disk.moved_in.set(Some(TREE_A));
    // With no look as it goes, the stamp is compared as the count ends.
    let watch = Watch::over(line.clone(), NEVER);
    let (moved, said) = busy(counted(&disk, &kept, &watch, &|| false));
    assert!(
        moved && said.contains("relocation"),
        "found by its stamp: {said}"
    );
    assert_eq!(disk.scans.borrow().len(), 6, "having read to its end");
    // A look as it goes compares the stamp too, and ends the count there.
    let (disk, sooner) = (trees(), folder.path().join("sooner"));
    disk.moved_in.set(Some(TREE_A));
    let watch = Watch::over(line.clone(), Duration::ZERO);
    let (moved, said) = busy(counted(&disk, &sooner, &watch, &|| false));
    assert!(
        moved && said.contains("relocation"),
        "found by its stamp: {said}"
    );
    let last = *disk.scans.borrow().last().unwrap();
    assert_eq!(last, TREE_A, "it reads no more");
    disk.moved_in.set(None);
    let watch = Watch::over(line, Duration::ZERO);
    let whole = counted(&disk, &sooner, &watch, &|| false).unwrap();
    assert!(whole.is_some(), "and the count after it is whole");
}
