//! The moment a packed session was parked, as its done file says
//! it, kept for the end of its claim.
//!
//! The program that ends a claim takes away the marker of the park
//! that was packed, and of no park made since. It tells the two
//! apart by the moment the packed one was parked. Read from the done
//! file as that program runs, the moment is whatever lies in the
//! handover by then, which a fenced command may have written. So
//! the node reads it once, as its watcher first finds the done file
//! its own run left, and hands that to the claim's end. It is kept
//! in memory alone: a node started again hands none, and the
//! program reads the done file as it did.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use serde_json::Value;

use super::super::super::Shared;
use crate::store::Store;

/// What a done file says of the park it was packed from, and in it
/// the moment of that park.
const PARKED: (&str, &str) = ("parked", "parkedAt");

/// The most moments kept: a carry that fails takes none, so the
/// oldest is let go past this many.
const KEPT_MOST: usize = 64;

/// The moments read and not yet handed on: the folder of holds of
/// the node that read each, the carry by its id and the moment as
/// its done file wrote it.
static READ: Mutex<Vec<(PathBuf, String, String)>> = Mutex::new(Vec::new());

/// The moment the done file `done` says its session was parked, as
/// written; nothing where it can't be read or says none.
fn said_in(done: &Path) -> Option<String> {
    let said: Value = serde_json::from_slice(&std::fs::read(done).ok()?).ok()?;
    let moment = said.get(PARKED.0)?.get(PARKED.1)?.as_str()?;
    (!moment.is_empty()).then(|| moment.to_owned())
}

impl<S: Store> Shared<S> {
    /// Keeps the moment `done`, the done file the pack of `carry`
    /// left, says its session was parked.
    pub(super) fn park_read(&self, carry: &str, done: &Path) {
        let Some(moment) = said_in(done) else {
            return;
        };
        let mut read = READ.lock().unwrap_or_else(PoisonError::into_inner);
        read.retain(|(held, one, _)| *held != self.held || one != carry);
        if read.len() >= KEPT_MOST {
            read.remove(0);
        }
        read.push((self.held.clone(), carry.to_owned(), moment));
    }

    /// The moment this node read for `carry`, handed on once.
    pub(in crate::node) fn parked_at(&self, carry: &str) -> Option<String> {
        let mut read = READ.lock().unwrap_or_else(PoisonError::into_inner);
        let at = (read.iter()).position(|(held, one, _)| *held == self.held && one == carry)?;
        Some(read.swap_remove(at).2)
    }
}
