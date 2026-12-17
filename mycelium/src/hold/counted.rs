//! How many times a folder of holds was listed whole, for a case
//! that holds a reader to the listings it makes.
//!
//! A listing reads every record in the folder, looks for each one's
//! socket and asks whether its holder runs, so a reader that lists
//! twice where once would do pays for every hold twice. Counted by
//! folder, so cases that run at once, each over a folder of its own,
//! count apart.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

static LISTED: Mutex<Option<HashMap<PathBuf, usize>>> = Mutex::new(None);

/// Counts one listing of `dir`.
pub(super) fn listed(dir: &Path) {
    let mut listed = LISTED.lock().unwrap_or_else(PoisonError::into_inner);
    let counts = listed.get_or_insert_with(HashMap::new);
    *counts.entry(dir.to_owned()).or_default() += 1;
}

/// How many times `dir` was listed since this process began.
#[must_use]
pub fn listings(dir: &Path) -> usize {
    let listed = LISTED.lock().unwrap_or_else(PoisonError::into_inner);
    let counts = listed.as_ref();
    counts
        .and_then(|counts| counts.get(dir).copied())
        .unwrap_or(0)
}
