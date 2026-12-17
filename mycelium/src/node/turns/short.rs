//! One turn at a time while the machine is short of memory. A resumed
//! session takes its memory as its program reads its record, and
//! four starting together on a machine with little free stall what
//! its person runs there, where four with memory free cost nothing.
//!
//! The turns read no memory themselves. The node's look to ease its
//! machine already judges it, by its own kernel, and holds the
//! machine short until its readings have been clear of its memory
//! limit for as long as the sessions it asked to park stay asked
//! (`Easing::still_short`); each look tells the turns what it holds.
//! A node that makes no such look, or whose kernel says nothing of
//! its memory, tells them nothing, so there four go at once.
//!
//! Only how many are let through changes: a turn that runs as the
//! machine is first read short runs on, and one that waits keeps its
//! place and its order.

use super::{AT_ONCE, Turns};

/// How many resumed sessions run their first turn at once while the
/// machine is short of memory.
const AT_ONCE_SHORT: usize = 1;

impl Turns {
    /// Takes whether the node's look to ease its machine holds it
    /// `short` of memory, for the turns given from here on.
    pub fn short(&mut self, short: bool) {
        self.short = short;
    }

    /// How many resumed sessions may run their first turn at once as
    /// the machine was last read: [`AT_ONCE`], or one while it is
    /// short of memory.
    pub(super) fn at_once(&self) -> usize {
        if self.short { AT_ONCE_SHORT } else { AT_ONCE }
    }
}
