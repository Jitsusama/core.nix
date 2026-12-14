//! Waking a parked session by its holder's wake file, and what is
//! said where the folder of holds that file lies in is there and
//! can't be read.

use std::path::Path;
use std::{fs, io};

use crate::hold;

/// Whether `folder`, of holds, is there and can't be read
/// ([`hold::can_be_read`]): it says nothing of its holders then, so
/// none of them is taken as gone. One that isn't there holds none.
pub(super) fn shut(folder: &Path) -> bool {
    fs::symlink_metadata(folder).is_ok() && !hold::can_be_read(folder)
}

/// Whether a node wakes no session already parked for a steer saying
/// `body`, as of `now`. A stand-in that fails, so the case that asks
/// it is red until the node's rule is written.
pub(super) fn asleep(
    _body: &serde_json::Map<String, serde_json::Value>,
    _now: jiff::Timestamp,
) -> bool {
    todo!()
}

/// Wakes the session whose wake file is `file`, for the steer left for
/// `address`: its holder reads the file once it appears and removes it.
///
/// # Errors
///
/// When the file can't be written. Where its folder is there and
/// can't be read (`shut`), the error says that folder and what
/// mends it, for whoever steered to read.
pub fn wake(file: &Path, address: &str) -> io::Result<()> {
    let said = serde_json::json!({ "steered": address, "at": super::named_now() });
    fs::write(file, format!("{said}\n")).map_err(|error| unwritten(file, error))
}

/// The `error` that kept `file` from being written, saying the folder
/// of holds it lies in and what mends it where that folder is there
/// and can't be read; as it came of any other folder.
fn unwritten(file: &Path, error: io::Error) -> io::Error {
    match file.parent().filter(|folder| shut(folder)) {
        Some(folder) => io::Error::new(
            error.kind(),
            format!(
                "its hold's folder {} can't be read ({error}). Steer it again once this \
                 node's account can read that folder.",
                folder.display()
            ),
        ),
        None => error,
    }
}
