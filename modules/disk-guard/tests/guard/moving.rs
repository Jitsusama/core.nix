//! Whether a disk is being moved: what the kernel's line names, and a
//! count's watch of it, over a file a case writes as the kernel would.

use disk_guard::moving::{Watch, moved, moving, operation};
use std::fs;
use std::time::Duration;

/// Long enough that a watch never looks a second time by itself.
const NEVER: Duration = Duration::from_secs(3600);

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
fn a_path_on_no_btrfs_disk_has_no_line_and_nothing_moving_it() {
    let folder = tempfile::tempdir().unwrap();
    let nowhere = folder.path().join("gone");
    assert_eq!(moving(&nowhere), None, "no disk there is one to wait for");
    assert!(!Watch::on(&nowhere).seen(), "nor one to watch");
}

#[test]
fn a_watch_goes_on_saying_an_operation_it_once_saw() {
    let folder = tempfile::tempdir().unwrap();
    let line = folder.path().join("exclusive_operation");
    fs::write(&line, "none\n").unwrap();
    let watch = Watch::over(Some(line.clone()), Duration::ZERO);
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
    let folder = tempfile::tempdir().unwrap();
    let line = folder.path().join("exclusive_operation");
    fs::write(&line, "balance\n").unwrap();
    let moved_at_first = Watch::over(Some(line.clone()), NEVER);
    assert!(moved_at_first.seen(), "it looks as it is made");
    fs::write(&line, "none\n").unwrap();
    let watch = Watch::over(Some(line.clone()), NEVER);
    fs::write(&line, "resize\n").unwrap();
    assert!(!watch.seen(), "not looked at again so soon");
    let ended = watch.ended();
    assert_eq!(ended.as_deref(), Some("resize"), "but looked at as it ends");
}

#[test]
fn a_line_that_isnt_there_names_nothing_and_one_that_wont_read_is_waited_for() {
    let folder = tempfile::tempdir().unwrap();
    let absent = Watch::over(Some(folder.path().join("absent")), Duration::ZERO);
    assert_eq!(absent.ended(), None, "an older kernel has no line");
    assert_eq!(
        Watch::over(None, Duration::ZERO).ended(),
        None,
        "nor no disk"
    );
    // A folder reads as no file does.
    let unread = Watch::over(Some(folder.path().to_owned()), Duration::ZERO);
    let said = unread.ended().unwrap_or_default();
    assert!(said.contains("wouldn't read"), "a count can't tell: {said}");
}

#[test]
fn a_count_moved_under_fails_as_busy_and_names_what_moved_it() {
    let failed = moved("balance");
    assert_eq!(failed.kind(), std::io::ErrorKind::ResourceBusy, "{failed}");
    let said = failed.to_string();
    assert_eq!(
        said, "the disk's balance moves what a count reads",
        "{said}"
    );
}
