//! The moves of the last hours, as the machine that made the others
//! reads them: one line of how many there were and how long they
//! took, and a line a move.

use std::path::Path;

use crate::timings::{Carry, Took};

#[cfg(test)]
mod tests;

/// How a move landed, as its arrival says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Landed {
    /// Its arrival says it came whole, its scratch laid and nothing
    /// needed left behind.
    Whole,
    /// Its arrival says it did not, or that its scratch was laid only
    /// after.
    Short,
    /// No arrival's file of this carry says, or it says only that it
    /// is arriving.
    Unknown,
}

/// How a move ended, as its carry's line says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// Its session was seen running where it went.
    Ran,
    /// Its carry failed at this step.
    Failed(String),
    /// Its line was laid as the answer step began and none came after,
    /// as from a machine stopped before its carry ended.
    Unsaid,
}

/// One move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Move {
    /// The session moved, or the quest where its carry names none.
    pub of: String,
    /// Its quest.
    pub quest: String,
    /// The machine it left.
    pub from: String,
    /// The machine it went to.
    pub to: String,
    /// When it was asked, where its line says, else when it ended.
    pub at: String,
    /// How long its carry took, in milliseconds.
    pub ms: u64,
    /// Each step, in the order they finished.
    pub steps: Vec<Took>,
    /// How it ended.
    pub end: End,
    /// How it landed.
    pub landed: Landed,
    /// Whether software began it, rather than a cell or a hand.
    pub software: bool,
}

impl Move {
    /// Its longest step.
    #[must_use]
    pub fn slowest(&self) -> Option<&Took> {
        self.steps.iter().max_by_key(|took| took.ms)
    }

    /// The move as one line of `key=value` words.
    #[must_use]
    pub fn said(&self) -> String {
        todo!()
    }
}

/// What a machine holds of moves.
#[derive(Debug, Clone, Copy)]
pub struct Held<'a> {
    /// The carries its own timings keep.
    pub own: &'a [Carry],
    /// Its quests' scratch folders.
    pub scratch: &'a Path,
    /// Its name.
    pub machine: &'a str,
}

/// The moves that ended from `since` until `until` that `held` holds
/// a line of.
#[must_use]
pub fn read(held: &Held, (since, until): (jiff::Timestamp, jiff::Timestamp)) -> Vec<Move> {
    let _ = (held, since, until);
    todo!()
}

/// The one line of `moves` over the last `hours`.
#[must_use]
pub fn said(moves: &[Move], hours: u16) -> Option<String> {
    let _ = (moves, hours);
    todo!()
}
