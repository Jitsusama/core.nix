//! Whether a call is on, as each account's calls-heard (modules/calls)
//! keeps it in the account's runtime folder: `on` or `off` in a file
//! written again every two seconds. The guard reads the file each step
//! rather than ask PipeWire, which would cost a process a look and have
//! root's guard become each account to ask.

use std::fs::File;
use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// The file calls-heard keeps in an account's runtime folder.
const FILE: &str = "calls-heard";

/// How old the file may be and still say what it says: calls-heard writes
/// it every two seconds, so one older than five of those has stopped.
const STALE: Duration = Duration::from_secs(10);

/// The most of a file that is read, which says `on` or `off` and no more.
const LONGEST: u64 = 16;

/// How long a call last heard on is taken to go on while no account's
/// file says anything: calls-heard starts again whenever PipeWire does,
/// and a pass begun in that gap would run beside the call. No longer, or a
/// follower that stopped mid-call would hold the disks for good.
pub const UNSURE: f64 = 60.0;

/// What the accounts' files say between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// A call is on, as this file says.
    On(PathBuf),
    /// No call is on, as every file that says anything says.
    Off,
    /// No file says anything: none is there, none is fresh, or none is
    /// this guard's to read.
    Nothing,
}

/// What the accounts whose runtime folders lie under `runtimes` say of a
/// call as of `now`, the first by name that says one is on. An account's
/// folder this guard can't read says nothing, as another's is to an
/// account's guard.
#[must_use]
pub fn heard(runtimes: &Path, now: SystemTime) -> Heard {
    let Ok(entries) = std::fs::read_dir(runtimes) else {
        return Heard::Nothing;
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path().join(FILE))
        .collect();
    files.sort();
    let mut heard = Heard::Nothing;
    for file in files {
        match said(&file, now) {
            Some(true) => return Heard::On(file),
            Some(false) => heard = Heard::Off,
            None => {}
        }
    }
    heard
}

/// Whether `file` says a call is on, or nothing where it isn't a plain
/// file written within [`STALE`] of `now` that says `on` or `off`. A link
/// isn't followed, as the folder is the account's to fill and root's
/// guard reads it too, and nothing that isn't a file is waited on.
fn said(file: &Path, now: SystemTime) -> Option<bool> {
    let mut open = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(file)
        .ok()?;
    let meta = open.metadata().ok()?;
    let written = meta.modified().ok()?;
    // Either way, so a clock set back by less doesn't silence a call.
    let age = now
        .duration_since(written)
        .unwrap_or_else(|ahead| ahead.duration());
    if !meta.is_file() || age > STALE {
        return None;
    }
    let mut text = String::new();
    open.by_ref().take(LONGEST).read_to_string(&mut text).ok()?;
    match text.trim() {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}
