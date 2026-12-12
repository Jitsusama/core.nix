//! Counts, in tests alone, the work a link does as presence wakes it,
//! so a test can hold a wake to what moved however many links stand
//! and however many sessions live: the node's links share one thread,
//! and on 7 December 2026 forty of them each judged every one of
//! ninety sessions at every change to any.

use std::cell::RefCell;
use std::collections::BTreeMap;

thread_local! {
    /// What this thread's links have done since last asked, by name.
    static DONE: RefCell<BTreeMap<&'static str, usize>> = RefCell::default();
}

/// Counts one `what` done on this thread.
pub fn one(what: &'static str) {
    DONE.with_borrow_mut(|done| *done.entry(what).or_default() += 1);
}

/// How many of `what` this thread has done since this was last asked
/// of anything.
pub fn taken(what: &str) -> usize {
    DONE.with_borrow_mut(std::mem::take)
        .get(what)
        .copied()
        .unwrap_or_default()
}

/// How many of each of `what` this thread has done since this, or
/// [`taken`], was last asked of anything.
pub fn taken_each<const N: usize>(what: [&str; N]) -> [usize; N] {
    let done = DONE.with_borrow_mut(std::mem::take);
    what.map(|what| done.get(what).copied().unwrap_or_default())
}
