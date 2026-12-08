//! A door's daemon for one connection (`nix-offload door -- COMMAND...`):
//! runs the Nix daemon a door's unit names, on the connection the unit was
//! started with, and tells a caller's leaving from a fault by what the
//! daemon said, since the daemon ends both with 1.
//!
//! On 7 December the day's health read listed two dozen of the agents'
//! door units as failed. Each had ended 1, by no signal, with no build
//! failed: its caller had left. Measured on Nix 2.35.6 through a socket of
//! its own, a caller killed or stopped mid-answer ends its daemon with 1
//! and no error said; one that hangs up before a word ends it with 1
//! saying "unexpected end-of-file"; and the journal of that day had one
//! say "Connection reset by peer". But a flag the daemon doesn't know, or
//! a feature it has off, ends it with 1 too, so counting every 1 a clean
//! end would leave a door shut to everyone told by nothing.
//!
//! So an end with 1 is a clean end here unless the daemon said an error
//! other than those two, and every other end passes through as it is.
//! What the daemon says goes on to the journal as it comes. A wording this
//! doesn't know reads as a fault, so a Nix that rewords a caller's leaving
//! makes the units fail again rather than hiding a door that is shut.

use std::io::{self, Read, Write};
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use terminal_kit::{Exit, Failure};

use crate::ended;

/// What Nix's daemon says of a caller that left, as seen: before a word,
/// and mid-answer.
const LEFT: [&str; 2] = ["unexpected end-of-file", "Connection reset by peer"];

/// The most of one line that is weighed: a line is the daemon's, though a
/// caller may have a hand in its length.
const WEIGHED: usize = 4096;

/// How long the rest of what the daemon said is waited for once it has
/// ended: something it started may hold its end open after it, and the
/// unit ends, as it did before, when its daemon does.
const DRAINED: Duration = Duration::from_secs(1);

/// Whether `line`, one the daemon said, is an error other than a caller's
/// leaving.
fn faults(line: &str) -> bool {
    line.contains("error:") && !LEFT.iter().any(|left| line.contains(left))
}

/// What the daemon has said so far, weighed a line at a time as it comes
/// in parts.
#[derive(Default)]
struct Heard {
    line: Vec<u8>,
    faulted: bool,
}

impl Heard {
    /// Weighs `part`, the next the daemon said.
    fn hears(&mut self, part: &[u8]) {
        for &byte in part {
            if byte == b'\n' {
                self.weighs();
            } else if self.line.len() < WEIGHED {
                self.line.push(byte);
            }
        }
    }

    /// Weighs the line so far, and begins the next.
    fn weighs(&mut self) {
        self.faulted |= faults(&String::from_utf8_lossy(&self.line));
        self.line.clear();
    }

    /// Whether the daemon, now ended, said an error other than a caller's
    /// leaving; its last line may have had no end.
    fn faulted(&mut self) -> bool {
        self.weighs();
        self.faulted
    }
}

/// The code the door ends with: 0 where the daemon ended `code` 1 having
/// said no fault, its own code otherwise, and 128 and the signal's number
/// where a `signal` ended it.
fn ends(code: Option<i32>, signal: Option<i32>, faulted: bool) -> i32 {
    match (code, signal) {
        (Some(1), _) if !faulted => 0,
        (Some(code), _) => code,
        (None, signal) => 128 + signal.unwrap_or(0),
    }
}

/// Runs `command`, a door's daemon, on this connection until it ends.
pub fn door(command: &[String]) -> Result<(), Failure> {
    let command = command.strip_prefix(&["--".to_owned()]).unwrap_or(command);
    let Some((program, arguments)) = command.split_first() else {
        return Err(ended::asked_wrongly(
            "door takes the daemon's COMMAND",
            "door",
        ));
    };
    let mut daemon = Command::new(program)
        .args(arguments)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| Failure::new(Exit::Failed, format!("couldn't run {program}: {error}")))?;
    let heard = Arc::new(Mutex::new(Heard::default()));
    let (done, drained) = mpsc::channel();
    if let Some(mut said) = daemon.stderr.take() {
        let heard = Arc::clone(&heard);
        thread::spawn(move || {
            let mut part = [0; 8192];
            while let Ok(read @ 1..) = said.read(&mut part) {
                if let Ok(mut heard) = heard.lock() {
                    heard.hears(&part[..read]);
                }
                // A journal that can't be written to is no reason to end a build.
                let _ = io::stderr().write_all(&part[..read]);
            }
            let _ = done.send(());
        });
    }
    let status = daemon.wait().map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("couldn't wait for {program}: {error}"),
        )
    })?;
    // Neither an end said nor none in time changes what was heard so far.
    let _ = drained.recv_timeout(DRAINED);
    // A reader that broke mid-line leaves nothing to trust: a fault.
    let faulted = heard.lock().map_or(true, |mut heard| heard.faulted());
    ended::status(ends(status.code(), status.signal(), faulted), || {
        "the door's daemon failed".to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(parts: &[&str]) -> bool {
        let mut heard = Heard::default();
        for part in parts {
            heard.hears(part.as_bytes());
        }
        heard.faulted()
    }

    fn ran(script: &str) -> Option<u8> {
        let command = ["--", "sh", "-c", script].map(str::to_owned);
        door(&command).err().map(|failure| failure.code())
    }

    #[test]
    fn a_caller_gone_before_a_word_is_no_fault() {
        assert!(!heard(&["error: unexpected end-of-file\n"]));
    }

    #[test]
    fn a_caller_gone_mid_answer_is_no_fault() {
        assert!(!heard(&[
            "\rshutting down\u{1b}[Kerror: read of 32768 bytes: Connection reset by peer\n"
        ]));
        assert!(!heard(&["\rshutting down\u{1b}[K"]));
    }

    #[test]
    fn a_daemon_that_cant_start_is_a_fault() {
        assert!(heard(&["error: unrecognised flag '--no-such-flag'\n"]));
        assert!(heard(&[
            "error: experimental Nix feature 'daemon-trust-override' is disabled; \
             add '--extra-experimental-features daemon-trust-override' to enable it\n"
        ]));
    }

    #[test]
    fn a_fault_is_held_past_a_leaving_said_after_it() {
        assert!(heard(&[
            "error: cannot open the store\n",
            "error: unexpected end-of-file\n"
        ]));
    }

    #[test]
    fn a_line_is_weighed_whole_however_it_comes_in_parts() {
        assert!(heard(&["err", "or: no such ", "store"]));
        assert!(!heard(&["error: unexpected ", "end-of-file", "\n"]));
    }

    #[test]
    fn a_long_line_is_weighed_by_its_start_and_held_to_its_most() {
        let long = format!("error: {}\n", "x".repeat(2 * WEIGHED));
        let mut heard = Heard::default();
        heard.hears(long.as_bytes());
        assert!(heard.line.is_empty() && heard.faulted);
        heard.hears("y".repeat(2 * WEIGHED).as_bytes());
        assert_eq!(heard.line.len(), WEIGHED);
    }

    #[test]
    fn only_an_end_with_one_and_no_fault_is_made_clean() {
        assert_eq!(ends(Some(1), None, false), 0);
        assert_eq!(ends(Some(1), None, true), 1);
        assert_eq!(ends(Some(0), None, false), 0);
        assert_eq!(ends(Some(2), None, false), 2);
        assert_eq!(ends(None, Some(9), false), 137);
    }

    #[test]
    fn a_door_ends_clean_where_its_daemons_caller_left() {
        assert_eq!(
            ran("echo 'error: unexpected end-of-file' >&2; exit 1"),
            None
        );
        assert_eq!(ran("exit 1"), None);
        assert_eq!(ran("exit 0"), None);
    }

    #[test]
    fn a_door_fails_as_its_daemon_did_where_it_said_a_fault() {
        assert_eq!(ran("echo 'error: unrecognised flag' >&2; exit 1"), Some(1));
        assert_eq!(ran("exit 3"), Some(3));
        assert_eq!(ran("kill -9 $$"), Some(137));
    }

    #[test]
    fn a_door_ends_with_its_daemon_though_what_it_started_still_speaks() {
        let began = std::time::Instant::now();
        assert_eq!(ran("sleep 20 & exit 1"), None);
        assert_eq!(
            ran("sleep 20 & echo 'error: no store' >&2; exit 1"),
            Some(1)
        );
        assert!(began.elapsed() < Duration::from_secs(15));
    }

    #[test]
    fn a_door_given_no_command_is_asked_wrongly() {
        assert_eq!(door(&[]).err().map(|failure| failure.code()), Some(64));
        let missing = ["--", "/nonexistent/daemon"].map(str::to_owned);
        assert_eq!(door(&missing).err().map(|failure| failure.code()), Some(1));
    }
}
