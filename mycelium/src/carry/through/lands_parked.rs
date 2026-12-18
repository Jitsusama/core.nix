//! Whether a session's done file says its session lands parked
//! where it is carried to: the word of the harness that packed it,
//! that the session was at rest and has nothing to run there until
//! it is woken.
//!
//! The word decides which start a carry asks of the machine it goes
//! to, so it is read from the done file as the carry read it and no
//! other: the file is read again, by the road every done file is
//! read, and says nothing where it hashes other than it did when
//! the carry looked, as one written anew since does. A done file
//! that says nothing of it, as every one an older harness writes,
//! or says it in any word but a plain yes, starts its session by
//! the arrival that wakes it.

use std::path::Path;

use serde_json::Value;

use super::done_read;
use crate::share::tree::content;

/// The key of a done file under which the harness that packed its
/// session says it lands parked, with a plain `true`.
const LANDS_PARKED: &str = "landsParked";

/// Whether the done file at `path` still hashes as `read`, as the
/// carry read it, and says its session lands parked. Never where
/// the carry read none there, or it reads no more, or as no object.
pub(super) fn said(path: &Path, read: Option<&str>) -> bool {
    let Some((read, now)) = read.zip(done_read(path).ok()) else {
        return false;
    };
    content(now.as_bytes()).hash == read
        && serde_json::from_str::<Value>(&now)
            .is_ok_and(|done| done.get(LANDS_PARKED) == Some(&Value::Bool(true)))
}
