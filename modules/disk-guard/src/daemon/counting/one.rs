//! The count of one disk within a night's pass: asked through a root,
//! kept where it was made, and said where it failed.

use super::by_night::{Hears, With, said};
use crate::config::Class;
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// How the count of one disk ended.
pub(super) enum One {
    /// Counted and kept: the disk it counted, and how many
    /// subvolumes it spared a read.
    Kept { disk: u64, spared: usize },
    /// One the count reads nothing of: a Btrfs disk whose trees
    /// are out of reach, or one of another kind no walk is asked of.
    Other,
    /// Moved by an operation as it was read.
    Moved,
    /// Held by another count of it: left for the night's next
    /// pass, with nothing read.
    Held,
    /// Not counted through this root, which is none to count a
    /// disk through: its disk is left to the next root on it.
    Unrooted,
    /// Failed, told to stop, or counted and not kept.
    Unkept,
}

/// Says what a count through `root` failed with, and gives how it
/// ended for the night.
fn failed(root: &Path, error: &io::Error, hears: Option<&Hears>) -> One {
    use crate::counting::said::Answer;
    let on = root.display();
    let (line, one) = match crate::counting::said::answer(error) {
        // A disk the count reads nothing of is none to count: by
        // what the count says of it, not by the kind of error,
        // which a call the kernel doesn't offer gives too.
        Some(Answer::AnotherKind) => return One::Other,
        Some(Answer::NoRoot) => (
            format!(
                "disk-guard: the disk that {on} was found on is left to another root \
                 on it by night: {error}"
            ),
            One::Unrooted,
        ),
        // Said by the night, once.
        Some(Answer::UnderWay) => return One::Held,
        None if error.kind() == io::ErrorKind::ResourceBusy => (
            format!(
                "disk-guard: the count of the disk that {on} is on stands down, to \
                 begin again once the disk is still: {error}"
            ),
            One::Moved,
        ),
        None => {
            // The path as a shell reads it back, since the line
            // names a command to run as root.
            let typed = crate::cli::shell_path(root);
            let failed = format!(
                "disk-guard: counting the disk that {on} is on, which is tried \
                 again tomorrow, or now by `sudo disk-guard account --count {typed}`: \
                 {error}"
            );
            (failed, One::Unkept)
        }
    };
    said(hears, &line);
    one
}

/// Counts the disk `root` is on, keeps the count, and says what
/// went wrong where something did.
pub(super) fn count_one(
    root: &Path,
    classes: &BTreeMap<String, Class>,
    swaps: &[PathBuf],
    state: &Path,
    with: &With,
) -> One {
    let on = root.display();
    let hears = with.hears;
    match (with.by)(root, classes, swaps, state, with.stop) {
        Ok(Some(counted)) => {
            // A walk reads every root it can, and a root it
            // couldn't read is no read spared.
            let unread = counted.subvolumes.saturating_sub(counted.read);
            let spared = if counted.walked_of.is_some() {
                0
            } else {
                unread
            };
            let disk = counted.disk;
            // Only a count kept is one made: one that never
            // reached the account is journalled as cut short and
            // leaves the night to a guard started after, as a
            // count that failed does.
            match crate::accounting::keep(state, counted) {
                Ok(()) => One::Kept { disk, spared },
                Err(error) => {
                    let unkept = format!(
                        "disk-guard: keeping the disks' account, so this count of \
                         the disk that {on} is on is as none made: {error}"
                    );
                    said(hears, &unkept);
                    One::Unkept
                }
            }
        }
        Ok(None) => One::Unkept,
        Err(error) => failed(root, &error, hears),
    }
}
