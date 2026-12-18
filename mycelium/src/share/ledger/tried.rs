//! When a ledger whose write failed is tried again.
//!
//! A ledger held back unwritten is written a moment after it changed
//! ([`super::Held::keep_soon`]), so a share's wait, a process of its
//! own that reads the file, learns soon what a worker holds. One
//! whose write failed stays held back and is tried again
//! [`TRIED_AFTER`] times as long on, two seconds: a disk that takes no
//! write is asked, and its failure said, that often a ledger and no
//! oftener.

use std::path::Path;
use std::time::Instant;

use super::held_back::{Stood, unwritten, unwritten_for};

/// How many times as long as a ledger may stay unwritten one whose
/// write failed waits before it is tried again.
const TRIED_AFTER: u32 = 8;

/// Counts how long the ledger at `path` may stay unwritten from now,
/// as after a write of it that failed: it is tried again, by a keep
/// or by a look, no sooner than [`TRIED_AFTER`] times as long on as
/// a change kept now would be written.
pub(super) fn tried_later(path: &Path) {
    if let Some((since, _, _)) = unwritten().get_mut(path) {
        *since = Stood::tried_from(Instant::now() + unwritten_for() * (TRIED_AFTER - 1));
    }
}
