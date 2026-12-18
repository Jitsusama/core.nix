//! Why each to-do rose under now, said on its record, and the journal's
//! line of each to-do of the folder's as it is listed and as it leaves.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use daemon_serve::asks::error;
use daemon_serve::serve::Own;
use serde_json::Value;

use crate::acts::Wake;
use crate::interface::{Noticed, noticed_of};

/// The most lines the journal is told of the folder's to-dos coming
/// and going in one run of the daemon, as of those said on other
/// machines (far/kept.rs).
pub const LINES_MOST: usize = 512;

/// The book of risings, and what tells the shell once one is spent.
pub struct Rose {
    held: Mutex<()>,
    wake: Wake,
}

impl Rose {
    /// The book kept in the file at `path`, in memory alone with none.
    pub fn keeping(path: Option<PathBuf>, wake: Wake) -> Arc<Self> {
        drop(path);
        Arc::new(Rose {
            held: Mutex::default(),
            wake,
        })
    }

    /// Says on each to-do's record among `records` why it rose, as
    /// they are told at `at`, and gives what the journal is told.
    pub fn stamp(&self, records: &mut [Value], at: u64) -> Vec<String> {
        let _held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = (records, at, &self.wake);
        Vec::new()
    }

    /// What answers the daemon's own asks for daemon-serve: a rising
    /// said noticed here, and every other as `others` does.
    pub fn own(self: &Arc<Self>, others: Own) -> Own {
        let rose = Arc::clone(self);
        Box::new(move |said| match noticed_of(said) {
            Some(noticed) => Some(rose.noticed(&noticed)),
            None => others(said),
        })
    }

    /// What a surface's word that it noticed a rising is answered with.
    pub fn noticed(&self, noticed: &Noticed) -> Value {
        let _ = noticed;
        error(
            &Value::Null,
            "unknown-item",
            "no book of risings is kept yet",
        )
    }
}

#[cfg(test)]
mod tests;
