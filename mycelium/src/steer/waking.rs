//! Waking a parked session by its holder's wake file, which steers
//! wake none, and what is said where the folder of holds that file
//! lies in is there and can't be read.

use std::path::Path;
use std::{fs, io};

use serde_json::{Map, Value};

use crate::hold;

/// Whether `folder`, of holds, is there and can't be read
/// ([`hold::can_be_read`]): it says nothing of its holders then, so
/// none of them is taken as gone. One that isn't there holds none.
pub(super) fn shut(folder: &Path) -> bool {
    fs::symlink_metadata(folder).is_ok() && !hold::can_be_read(folder)
}

/// Whether a node wakes no session already parked for a steer saying
/// `body`: a park, which asks what is already so and must say when it
/// was asked. A pause and a stop still wake: either may say no time,
/// and one read at a later start is then acted on, whatever was done
/// since.
fn asleep(body: &Map<String, Value>) -> bool {
    body.get("act").and_then(Value::as_str) == Some(super::PARK)
}

impl super::Steer {
    /// Whether it leaves a parked session asleep ([`asleep`]).
    #[must_use]
    pub fn leaves_asleep(&self) -> bool {
        asleep(&self.body)
    }
}

/// Whether `path` counts as a steer waiting unread: a JSON file not
/// still being written under a dotted name, but a park, which a node
/// wakes no parked session for ([`asleep`]). One that can't be read,
/// or holds no JSON object, counts.
pub(super) fn waits(path: &Path) -> bool {
    let whole = |name: &str| !name.starts_with('.');
    let left_asleep = |said: Vec<u8>| {
        serde_json::from_slice::<Map<String, Value>>(&said).is_ok_and(|body| asleep(&body))
    };
    path.is_file()
        && path.extension().is_some_and(|ext| ext == "json")
        && path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(whole)
        // One that can't be read counts, since what it asks can't be told.
        && !fs::read(path).is_ok_and(left_asleep)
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
