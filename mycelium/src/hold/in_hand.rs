//! Work a node has in hand that is no session, counted with the
//! sessions its machine holds running ([`super::running`]): a
//! carried session's scratch parts being sent by the bulk road.
//!
//! A machine that says it holds nothing is one a link is let rest
//! with and one that may be stopped, and a session whose parts are
//! still crossing has ended there, so nothing else would say the
//! machine is busy. The count is read by the node and by each end of
//! a link that comes in, which is a process of its own, so it is kept
//! where both read: a mark a piece of work, in a folder of the holds'
//! own folder, locked by the node for as long as the work lasts. A
//! mark whose lock is free counts nothing: its node ended with no
//! time to take it away, and the next mark laid takes it away.

use std::io;
use std::path::Path;

/// The folder, within the folder of holds, the marks lie in.
const FOLDER: &str = "in-hand";

/// A piece of work counted as in hand, until this is dropped.
#[derive(Debug)]
pub struct InHand;

/// Counts one piece of work as in hand among what is held in `dir`,
/// until what is returned is dropped.
///
/// # Errors
///
/// When the mark can't be laid: the work is then counted by nothing.
pub fn laid(dir: &Path) -> io::Result<InHand> {
    todo!("a mark laid under {}", dir.join(FOLDER).display())
}

/// How many pieces of work are in hand among what is held in `dir`.
#[must_use]
pub fn counted(dir: &Path) -> u32 {
    todo!("the marks counted under {}", dir.join(FOLDER).display())
}

#[cfg(test)]
mod tests {
    use super::{FOLDER, counted, laid};

    #[test]
    fn work_in_hand_is_counted_from_its_mark_until_it_is_dropped() {
        let dir = tempfile::tempdir().expect("a folder of holds");
        assert_eq!(counted(dir.path()), 0, "work is counted where none began");

        let first = laid(dir.path()).expect("a mark is laid");
        let second = laid(dir.path()).expect("a second is laid");
        assert_eq!(
            (counted(dir.path()), counted(dir.path())),
            (2, 2),
            "two pieces of work in hand are counted otherwise, or a count moved the next"
        );

        drop(first);
        assert_eq!(
            counted(dir.path()),
            1,
            "a piece of work that ended is still counted"
        );
        drop(second);
        assert_eq!(
            counted(dir.path()),
            0,
            "work is counted once all of it ended"
        );
        let left = std::fs::read_dir(dir.path().join(FOLDER)).expect("the marks' folder");
        assert_eq!(left.count(), 0, "a mark outlived its work");
    }

    // A node killed where it stands takes no mark away. Its lock went
    // with it, so its mark counts nothing, and the next piece of work
    // begun takes it away.
    #[test]
    fn a_mark_nothing_holds_counts_nothing_and_goes_as_the_next_is_laid() {
        let dir = tempfile::tempdir().expect("a folder of holds");
        let folder = dir.path().join(FOLDER);
        std::fs::create_dir_all(&folder).expect("the marks' folder");
        std::fs::write(folder.join("4242-0"), "").expect("a mark a node left");
        assert_eq!(
            counted(dir.path()),
            0,
            "a mark whose node ended is counted as work in hand"
        );

        let work = laid(dir.path()).expect("a mark is laid");

        assert_eq!(counted(dir.path()), 1, "the work begun isn't counted alone");
        assert!(
            !folder.join("4242-0").exists(),
            "the mark a node left stayed as the next was laid"
        );
        drop(work);
    }
}
