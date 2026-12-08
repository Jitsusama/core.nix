//! What the tests of the daemon's own folder share: the daemon started
//! keeping its verdicts in a folder of its own, heard or not, and what
//! it kept read back.

use std::fs;
use std::path::Path;
use std::sync::mpsc;

use serde_json::Value;

use crate::common::{Running, state};
use crate::said::heard;
use crate::started::{begun, command};

/// Starts the daemon over `dir` keeping its verdicts in `dir/own` too, a
/// folder it alone writes; the verdicts read are the ones it keeps there.
pub fn start_keeping(dir: &Path) -> Running {
    let mut command = command(dir, Path::new("none"));
    command.arg("--own").arg(dir.join("own"));
    Running {
        child: begun(&mut command),
        verdicts: dir.join("own/verdicts.json"),
    }
}

/// Starts the daemon as `start_keeping` does, with what it says to its
/// journal heard a line at a time.
pub fn start_heard(dir: &Path) -> (Running, mpsc::Receiver<String>) {
    let mut command = command(dir, Path::new("none"));
    command.arg("--own").arg(dir.join("own"));
    heard(command, dir.join("own/verdicts.json"))
}

/// Whether the file at `path` says `key` done.
pub fn says_done(path: &Path, key: &str) -> bool {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|said| state(&said, key) == Some("done"))
}
