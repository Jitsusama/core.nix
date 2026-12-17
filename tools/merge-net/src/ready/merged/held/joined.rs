//! The main a head's gate was joined on, whose room its own rise in a
//! held count is weighed against (`fits.rs`): the shape its cases are
//! written against, which reads no main yet, so the cases beside this
//! fail first.

use std::ffi::OsString;
use std::path::Path;

use crate::ready::{harness, writers};

/// What this ask's environment names by a word.
pub(super) type Named<'a> = &'a dyn Fn(&str) -> Option<OsString>;

/// The mains the gates of a head were joined on, in the repository at
/// `repo`: none, yet.
pub(super) fn mains(
    _repo: &Path,
    _asked: (&str, &str, &str),
    _named: Named,
) -> Option<Vec<String>> {
    None
}

#[cfg(test)]
#[path = "joined_tests.rs"]
mod tests;
