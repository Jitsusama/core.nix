//! Whether a session's name can name a mark in a handover, and
//! whether a line is the one line a mark keeps.

use std::ffi::OsStr;
use std::path::Path;

/// Whether a mark can be named for `session` and hold it as its first
/// line: one name in a folder, with no control character.
pub(super) fn names_a_mark(session: &str) -> bool {
    Path::new(session).file_name() == Some(OsStr::new(session)) && !controls(session)
}

/// Whether `line` holds a control character, a line's end among them,
/// so it would read as more or other than the one line it is to be.
pub(super) fn controls(line: &str) -> bool {
    line.chars().any(char::is_control)
}
