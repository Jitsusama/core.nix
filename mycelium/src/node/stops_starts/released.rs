//! How a node asks for its own machine to be stopped once its
//! keeper releases it: where root armed it for that and the word of
//! its keeper lies on the machine, it lays the request a look would
//! ([`super::stops_itself`]) once nothing is on the machine for
//! [`QUIET`] together, and powers nothing off itself.
//!
//! Its cases stand in `tests/released.rs`; what they hold it to is
//! not yet written here.

use std::path::{Path, PathBuf};
use std::time::Duration;

use tokio::time::Instant;

use super::super::Shared;
use super::stops_itself::Ended;
use crate::store::Store;

/// How often a node reads root's file, and its keeper's word where
/// that file names a place for one: half a minute.
pub(super) const READ_EVERY: Duration = Duration::from_secs(30);

/// For how long nothing is on a machine its keeper released before
/// its node asks for its stop: five minutes together.
pub(super) const QUIET: Duration = Duration::from_secs(300);

/// Where the file at `file` says the word of `own`'s keeper lies,
/// taken only where the user `owner` owns it and its folder: none
/// where there is no file, or one that names no place or not this
/// machine; or why the file isn't taken.
pub(super) fn place_as(_file: &Path, _owner: u32, _own: &str) -> Result<Option<PathBuf>, String> {
    todo!()
}

/// What lies where a keeper's word goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Word {
    /// No file: its keeper hasn't released the machine.
    None,
    /// A file that isn't taken as its keeper's word, and why.
    Untaken(String),
    /// Its keeper's word, whole as it lies.
    Lies(String),
}

/// What lies at `place` for the machine `own`.
pub(super) fn word_at(_place: &Path, _own: &str) -> Word {
    todo!()
}

/// What one reading takes in: where root's file says the word lies,
/// and what lies there, read only where the file names a place.
pub(super) type Read = (Result<Option<PathBuf>, String>, Option<Word>);

/// One reading for the machine `own` by the file at `file`, taken
/// as `owner`'s, the word read by `word` only where that file names
/// a place.
pub(super) fn read_as(
    (_file, _owner): (&Path, u32),
    _own: &str,
    _word: impl FnOnce(&Path, &str) -> Word,
) -> Read {
    todo!()
}

/// What a node keeps of asking for its machine's stop by its
/// keeper's word, in memory alone.
#[derive(Debug, Default)]
pub(super) struct Count;

impl Count {
    /// Takes in a reading made at `now`, answering whether the node
    /// is to ask and what its log is told.
    pub(super) fn takes(
        &mut self,
        _read: Read,
        _keeps: impl FnOnce() -> Vec<String>,
        _now: Instant,
    ) -> (bool, Vec<String>) {
        todo!()
    }
}

/// Asks for `machine`'s stop at `at` by its keeper's word, its
/// request laid in `state`, the node's state folder.
pub(super) fn done(_state: &Path, _at: &str, _machine: &str) -> Ended {
    todo!()
}

impl<S: Store> Shared<S> {
    /// One reading by the file at `file`, taken as `owner`'s:
    /// root's, but for a test.
    pub(super) async fn released_as(
        &self,
        (_file, _owner): (&Path, u32),
        _count: &mut Count,
        _state: &Path,
    ) {
        todo!()
    }
}
