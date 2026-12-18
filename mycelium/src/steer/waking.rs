//! Waking a parked session by its holder's wake file, which steers
//! wake none and which of those are kept for it, and what is said
//! where the folder of holds that file lies in is there and can't be
//! read.

use std::path::Path;
use std::{fs, io};

use jiff::Timestamp;
use serde_json::{Map, Value};

use super::turns::ask_no_turn;
use crate::hold;

/// Whether `folder`, of holds, is there and can't be read
/// ([`hold::can_be_read`]): it says nothing of its holders then, so
/// none of them is taken as gone. One that isn't there holds none.
pub(super) fn shut(folder: &Path) -> bool {
    fs::symlink_metadata(folder).is_ok() && !hold::can_be_read(folder)
}

/// Whether a node wakes no session already parked for a steer saying
/// `body`, as of `now`: a park whose `at` reads as a time no later than
/// `now`, which asks what is already so. A park dated ahead of `now`
/// could take hold at a later start, so the node wakes for it; so it
/// does for one whose `at` reads as no time here, since its reader may
/// read a time there, and for a pause and a stop, since either may say
/// no time. Nor does it wake one for an again, whenever it is dated:
/// an again asks a program that runs to begin again, a parked session
/// has none, and it begins again as it wakes. Nor for a laid, which
/// asks nothing of its session and is read as it next wakes, nor for
/// words that ask no turn ([`ask_no_turn`]), which are read so too.
pub(super) fn asleep(body: &Map<String, Value>, now: Timestamp) -> bool {
    let at = body.get("at").and_then(Value::as_str);
    match body.get("act").and_then(Value::as_str) {
        Some(super::PARK) => at.is_some_and(|at| at.parse().is_ok_and(|at: Timestamp| at <= now)),
        Some(super::AGAIN | super::acts::LAID) => true,
        _ => ask_no_turn(body),
    }
}

impl super::Steer {
    /// Whether it leaves a parked session asleep as of now ([`asleep`]).
    #[must_use]
    pub fn leaves_asleep(&self) -> bool {
        asleep(&self.body, Timestamp::now())
    }

    /// Whether it tells its session what the session doesn't hold, so
    /// it is kept for a session that rests parked though it wakes none:
    /// a laid, or words that ask no turn. A park or an again that
    /// leaves one asleep asks only what is already so, and is kept
    /// nowhere there.
    #[must_use]
    pub fn tells_one_asleep(&self) -> bool {
        let laid = self.body.get("act").and_then(Value::as_str) == Some(super::acts::LAID);
        laid || ask_no_turn(&self.body)
    }
}

/// Whether `path` counts as a steer waiting unread as of `now`: a JSON
/// file not still being written under a dotted name, but a park a
/// node wakes no parked session for ([`asleep`]). One that can't be
/// read, or holds no JSON object, counts.
pub(super) fn waits(path: &Path, now: Timestamp) -> bool {
    let whole = |name: &str| !name.starts_with('.');
    let left_asleep = |said: Vec<u8>| {
        serde_json::from_slice::<Map<String, Value>>(&said).is_ok_and(|body| asleep(&body, now))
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
