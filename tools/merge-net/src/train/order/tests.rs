//! The order riders are read back to ride in, from their files.

use std::fs;

use super::super::tests::root;
use super::super::{board, folder, riders};
use super::Rider;

/// A rider at `head`, from `branch`, boarded at `at`, sharing files with
/// main when `shares`.
fn rider(head: &str, branch: &str, at: u64, shares: bool) -> Rider {
    Rider {
        head: head.to_owned(),
        branch: branch.to_owned(),
        at,
        shares,
        tell: None,
    }
}

/// The heads of the train's riders under `root`, in the order they ride.
fn heads(root: &std::path::Path) -> Vec<String> {
    riders(root).into_iter().map(|rider| rider.head).collect()
}

#[test]
fn a_revert_or_a_named_rider_rides_first_and_a_sharing_one_last() {
    let root = root("ride-order");
    board(&root, &rider("a1", "jitsusama/a", 10, true)).unwrap();
    board(&root, &rider("b2", "jitsusama/b", 20, false)).unwrap();
    board(&root, &rider("c3", "revert-7600-jitsusama/x", 30, true)).unwrap();
    board(&root, &rider("d4", "jitsusama/d", 40, false)).unwrap();
    board(&root, &rider("e5", "jitsusama/e", 50, false)).unwrap();
    assert_eq!(
        heads(&root),
        ["c3", "b2", "d4", "e5", "a1"],
        "a revert didn't ride first, or a sharing rider rode before one sharing nothing"
    );
    fs::write(
        folder(&root).join("urgent"),
        "# a switch waits on these\n\njitsusama/e  # by branch\nd4\n",
    )
    .unwrap();
    assert_eq!(
        heads(&root),
        ["c3", "d4", "e5", "b2", "a1"],
        "riders the urgent file names, by head or by branch, didn't ride first in the order \
         they boarded"
    );
    assert_eq!(
        super::urgent_heads(&root, &riders(&root)),
        ["c3", "d4", "e5"],
        "the urgent riders named weren't the revert and those the file names"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_head_named_by_its_first_seven_characters_or_more_is_urgent() {
    let root = root("ride-short");
    let long = "0123456789abcdef0123456789abcdef01234567";
    board(&root, &rider("a1", "jitsusama/a", 10, false)).unwrap();
    board(&root, &rider(long, "jitsusama/b", 20, false)).unwrap();
    board(&root, &rider("c3", "jitsusama/c", 30, false)).unwrap();
    fs::write(folder(&root).join("urgent"), "0123456789ab\n").unwrap();
    assert_eq!(
        heads(&root),
        [long, "a1", "c3"],
        "a head named by the 12 characters the train's log prints didn't ride first"
    );
    fs::write(folder(&root).join("urgent"), "0123456\n").unwrap();
    assert_eq!(
        heads(&root),
        [long, "a1", "c3"],
        "a head named by exactly its first 7 characters didn't ride first"
    );
    fs::write(folder(&root).join("urgent"), "012345\nc\n").unwrap();
    assert_eq!(
        heads(&root),
        ["a1", long, "c3"],
        "a name shorter than 7 characters made a head urgent by its prefix"
    );
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_rider_kept_before_sharing_was_said_reads_as_sharing_nothing() {
    let root = root("ride-unsaid");
    board(&root, &rider("a1", "jitsusama/a", 10, true)).unwrap();
    let riders_folder = folder(&root).join("riders");
    fs::write(
        riders_folder.join("b2.json"),
        "{\"head\":\"b2\",\"branch\":\"jitsusama/b\",\"at\":20}\n",
    )
    .unwrap();
    assert_eq!(
        riders(&root),
        [
            rider("b2", "jitsusama/b", 20, false),
            rider("a1", "jitsusama/a", 10, true)
        ],
        "a rider's file from before sharing was kept wasn't read, or wasn't read as sharing \
         nothing"
    );
    fs::remove_dir_all(&root).unwrap();
}
