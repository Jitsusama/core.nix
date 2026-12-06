//! What the tests of the daemon's own folder share: the daemon started
//! keeping its verdicts in a folder of its own, what it says to its
//! journal heard a line at a time, and what it kept read back.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::common::{Running, state};
use crate::started::command;

/// Starts the daemon over `dir` keeping its verdicts in `dir/own` too, a
/// folder it alone writes; the verdicts read are the ones it keeps there.
pub fn start_keeping(dir: &Path) -> Running {
    let mut command = command(dir, Path::new("none"));
    command.arg("--own").arg(dir.join("own"));
    Running {
        child: command.spawn().unwrap(),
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

/// Starts `command`, whose verdicts are read at `verdicts`, with what
/// it says to its journal heard a line at a time.
pub fn heard(mut command: Command, verdicts: PathBuf) -> (Running, mpsc::Receiver<String>) {
    let mut running = Running {
        child: command.stderr(Stdio::piped()).spawn().unwrap(),
        verdicts,
    };
    let said = BufReader::new(running.child.stderr.take().unwrap());
    let (tell, told) = mpsc::channel();
    thread::spawn(move || {
        for line in said.lines().map_while(Result::ok) {
            if tell.send(line).is_err() {
                break;
            }
        }
    });
    (running, told)
}

/// The next line the daemon says of verdicts it couldn't write, within
/// five seconds.
pub fn refusal(told: &mpsc::Receiver<String>) -> Option<String> {
    let deadline = Instant::now() + Duration::from_secs(5);
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match told.recv_timeout(left) {
            Ok(line) if line.contains("couldn't be written") => return Some(line),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    None
}

/// Whether the file at `path` says `key` done.
pub fn says_done(path: &Path, key: &str) -> bool {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|said| state(&said, key) == Some("done"))
}
