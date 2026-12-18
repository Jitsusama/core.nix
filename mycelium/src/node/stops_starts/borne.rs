//! Which lines of its own links file a node follows: a stand-in
//! that follows every line, laid with the cases.

use std::collections::BTreeSet;
use std::path::Path;

use super::armed::Armed;
use crate::link::discovery;

/// What the links file at `file` says as discovery follows it: as
/// it reads, yet.
///
/// # Errors
///
/// When the file isn't taken or can't be read, in words.
pub fn read_borne(file: &Path) -> Result<String, String> {
    discovery::read(file)
}

/// `said` with each way left out that `armed` doesn't bear out,
/// root's file naming a mark or none, `marked`, and the places
/// those led to: none left out yet.
pub(super) fn borne_by(said: &str, _armed: &Armed, _marked: bool) -> (String, BTreeSet<String>) {
    (said.to_owned(), BTreeSet::new())
}
