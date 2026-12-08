//! What the tests that hear the daemon share: what it says to its
//! journal heard a line at a time, and the next line it says of
//! verdicts it couldn't write.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::common::Running;
use crate::started::begun;

/// Starts `command`, whose verdicts are read at `verdicts`, with what
/// it says to its journal heard a line at a time.
pub fn heard(mut command: Command, verdicts: PathBuf) -> (Running, mpsc::Receiver<String>) {
    let mut running = Running {
        child: begun(command.stderr(Stdio::piped())),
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
