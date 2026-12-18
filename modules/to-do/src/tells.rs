//! Tells a to-do's owner that he cleared it, not done, and that he
//! took a clear back (acts/owner.rs says which is owed whom).

use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use serde_json::{Value, json};

use crate::acts::Wake;
use crate::owed::{Book, Done};
use crate::sends::{Clock, Say, Unsteered};

/// The sends of a clear after which the journal is told that it is not
/// yet told, and the most sends of a clear taken back.
pub const SENDS: u32 = 6;

/// What hands a word to a session, a clear taken back where the flag
/// is set, or says why it couldn't.
pub type Hand = Box<dyn Fn(&Done, bool) -> Result<(), Unsteered> + Send + Sync>;

/// The node's ask that tells a session of his clear on its to-do.
#[must_use]
pub fn steer_of(_word: &Done, _back: bool) -> Value {
    json!({})
}

/// What is owed, which of it says a clear was taken back, what was
/// handed over since that was last asked, and whether something moved
/// since the thread last looked.
#[derive(Default)]
struct Held {
    book: Book,
    back: Vec<Done>,
    handed: Vec<Done>,
    stirred: bool,
}

/// What tells owners of his clears, and again while one is owed.
pub struct Tells {
    held: Mutex<Held>,
    stir: Condvar,
    hand: Hand,
    wake: Wake,
    clock: Clock,
    say: Say,
}

impl Tells {
    /// What sends through `hand`, reads the time by `clock`, calls
    /// `wake` as a clear is handed over and tells the journal by `say`.
    pub fn new(hand: Hand, (wake, say): (Wake, Say), clock: Clock) -> Arc<Self> {
        Arc::new(Tells {
            held: Mutex::default(),
            stir: Condvar::new(),
            hand,
            wake,
            clock,
            say,
        })
    }

    /// What sends through the node at `node`, on a thread of its own.
    pub fn through(_node: PathBuf, wake: Wake) -> Arc<Self> {
        let hand: Hand = Box::new(|_, _| Ok(()));
        let say: Say = Box::new(|line| eprintln!("{line}"));
        Self::new(hand, (wake, say), Box::new(Instant::now))
    }

    /// Owes `word` its session from now, a clear taken back where
    /// `back`; says whether it is owed.
    pub fn owe(&self, _word: Done, _back: bool) -> bool {
        false
    }

    /// Each word owed, and whether it says a clear was taken back.
    pub fn owed(&self) -> Vec<(Done, bool)> {
        Vec::new()
    }

    /// Owes nothing more on the to-do `key` that `of` says.
    pub fn drop_on(&self, _key: &str, _of: &str) {}

    /// The clears handed over since this was last asked.
    pub fn handed(&self) -> Vec<Done> {
        Vec::new()
    }

    /// Takes that the node said the session going by `address` again.
    pub fn reached(&self, _address: &str) {}

    /// Tells the journal `line`.
    pub fn say(&self, _line: &str) {}

    /// One turn: sends each that is due.
    pub fn turn(&self) -> Option<Instant> {
        None
    }
}

#[cfg(test)]
pub(crate) mod tests;
