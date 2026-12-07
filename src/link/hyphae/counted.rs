//! Notes, in tests alone, each read the walk that says which quests
//! an end reaches makes of this machine's quests, so a test can hold
//! one look to reading each quest once however many machines it
//! judges: on 7 December 2026 a node with forty rooms read the same
//! READMEs and ledgers over for each of them, on about two cores.

use std::cell::RefCell;

thread_local! {
    /// The reads this thread's walks made since last asked, each said
    /// as what was read and of which quest.
    static MADE: RefCell<Vec<String>> = RefCell::default();
}

/// Notes one read made on this thread.
pub(super) fn read(what: String) {
    MADE.with_borrow_mut(|made| made.push(what));
}

/// The reads made on this thread since this was last asked.
pub(super) fn reads() -> Vec<String> {
    MADE.with_borrow_mut(std::mem::take)
}

thread_local! {
    /// The marks this thread's walks asked the disk for since last
    /// asked, each said as which mark and of which machine or quest.
    static MARKS: RefCell<Vec<String>> = RefCell::default();
}

/// Notes one mark asked of the disk on this thread.
pub(super) fn mark(what: String) {
    MARKS.with_borrow_mut(|marks| marks.push(what));
}

/// The marks asked of the disk on this thread since this was last
/// asked.
pub(super) fn marks() -> Vec<String> {
    MARKS.with_borrow_mut(std::mem::take)
}
