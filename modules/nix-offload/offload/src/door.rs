//! A door's daemon for one connection (`nix-offload door -- COMMAND...`):
//! runs the Nix daemon a door's unit names, on the connection the unit was
//! started with, and tells a caller's leaving from a fault, since the
//! daemon ends both with 1.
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
//! So an end with 1 is a clean end here only where two things hold. The
//! caller has left, read from its own connection once the daemon has
//! ended: the words alone can't say whose leaving it was, since the daemon
//! behind the door hanging up is worded the same. And the daemon said no
//! error other than those two, heard to its end. Every other end passes
//! through as it is, but one by a signal systemd counts a clean end of a
//! unit's own process, which the daemon was before a door ran it.
//!
//! What the daemon says goes on to the journal as it comes. A wording this
//! doesn't know, a line too long to weigh whole and words not heard to
//! their end each read as a fault, so a Nix that rewords a caller's
//! leaving makes the units fail again rather than hiding a door that is
//! shut.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use terminal_kit::{Exit, Failure};

use crate::{asking, ended};

/// What Nix's daemon says of a caller that left, as seen: before a word,
/// and mid-answer.
const LEFT: [&str; 2] = ["unexpected end-of-file", "Connection reset by peer"];

/// The most of one line that is weighed: a line is the daemon's, though a
/// caller may have a hand in its length, so a longer one is a fault.
const WEIGHED: usize = 4096;

/// How long the rest of what the daemon said is waited for once it has
/// ended: something it started may hold its end open after it, and the
/// unit ends, as it did before, when its daemon does.
const DRAINED: Duration = Duration::from_secs(5);

/// The signals systemd counts a clean end of a unit's own process, as it
/// did of the daemon before a door ran it (systemd.service(5)).
const CLEAN: [i32; 4] = [libc::SIGHUP, libc::SIGINT, libc::SIGTERM, libc::SIGPIPE];

/// The most reads a caller's connection is given to reach its end: a
/// caller still sending past them hasn't left.
const UNREAD: usize = 64;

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
    cut: bool,
    faulted: bool,
}

impl Heard {
    /// Weighs `part`, the next the daemon said. A return ends a line as a
    /// newline does, since the daemon writes over a status with one and an
    /// error may follow any number of those.
    fn hears(&mut self, part: &[u8]) {
        for &byte in part {
            if byte == b'\n' || byte == b'\r' {
                self.weighs();
            } else if self.line.len() < WEIGHED {
                self.line.push(byte);
            } else {
                self.cut = true;
            }
        }
    }

    /// Weighs the line so far, and begins the next.
    fn weighs(&mut self) {
        self.faulted |= self.cut || faults(&String::from_utf8_lossy(&self.line));
        self.cut = false;
        self.line.clear();
    }

    /// Whether the daemon, now ended, said an error other than a caller's
    /// leaving; its last line may have had no end.
    fn faulted(&mut self) -> bool {
        self.weighs();
        self.faulted
    }
}

/// Whether the other end of `caller`, a connection read without waiting,
/// has left it. It is read to its end, since the daemon that read it has
/// ended and what is unread is no one's now.
fn gone(mut caller: impl Read) -> bool {
    let mut unread = [0; 8192];
    for _ in 0..UNREAD {
        match caller.read(&mut unread) {
            Ok(0) => return true,
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            // Reset is how a connection reads once its other end left
            // what it was sent unread; any other error, one that would
            // wait among them, isn't a leaving.
            Err(error) => return error.kind() == io::ErrorKind::ConnectionReset,
        }
    }
    false
}

/// Whether the caller on this door's connection, its standard input, has
/// left it.
fn caller_left() -> bool {
    let Ok(caller) = io::stdin().as_fd().try_clone_to_owned() else {
        return false;
    };
    // As a socket only to be read without waiting, then as a file, which
    // reads whatever a door was started on: its unit's socket, or a
    // check's pipe or nothing at all.
    let caller = UnixStream::from(caller);
    caller.set_nonblocking(true).is_ok() && gone(File::from(OwnedFd::from(caller)))
}

/// The code the door ends with: 0 where the daemon ended `code` 1 for its
/// caller's leaving (`left`) or by a `signal` systemd counts clean, its
/// own code otherwise, and 128 and the signal's number for another signal.
fn ends(code: Option<i32>, signal: Option<i32>, left: bool) -> i32 {
    match (code, signal) {
        (Some(1), _) if left => 0,
        (Some(code), _) => code,
        (None, Some(signal)) if CLEAN.contains(&signal) => 0,
        (None, signal) => 128 + signal.unwrap_or(0),
    }
}

/// Runs `command`, a door's daemon, on this connection until it ends.
pub fn door(command: &[String]) -> Result<(), Failure> {
    ran(command, caller_left)
}

/// Runs `command` until it ends, `caller_left` saying, once it has ended
/// 1 with no fault said, whether its caller has left.
fn ran(command: &[String], caller_left: impl FnOnce() -> bool) -> Result<(), Failure> {
    // Every word past the `--` is the daemon's, and none before it is the
    // door's, which takes no option of its own.
    let Some((program, arguments)) = command
        .strip_prefix(&["--".to_owned()])
        .and_then(<[String]>::split_first)
    else {
        return Err(ended::asked_wrongly("door needs -- COMMAND", "door"));
    };
    let mut daemon = Command::new(program);
    daemon.args(arguments).stderr(Stdio::piped());
    // The daemon gets the names its unit gave and no other, so none of
    // what this set for the ssh it starts elsewhere.
    for name in asking::SET {
        daemon.env_remove(name);
    }
    let mut daemon = daemon
        .spawn()
        .map_err(|error| Failure::new(Exit::Failed, format!("couldn't run {program}: {error}")))?;
    let heard = Arc::new(Mutex::new(Heard::default()));
    let (done, drained) = mpsc::channel();
    if let Some(mut said) = daemon.stderr.take() {
        let heard = Arc::clone(&heard);
        thread::spawn(move || {
            let mut part = [0; 8192];
            let whole = loop {
                match said.read(&mut part) {
                    Ok(0) => break true,
                    Ok(read) => {
                        if let Ok(mut heard) = heard.lock() {
                            heard.hears(&part[..read]);
                        }
                        // A journal that can't be written to is no reason
                        // to end a build.
                        let _ = io::stderr().write_all(&part[..read]);
                    }
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(_) => break false,
                }
            };
            let _ = done.send(whole);
        });
    } else {
        drop(done);
    }
    let status = daemon.wait().map_err(|error| {
        Failure::new(
            Exit::Failed,
            format!("couldn't wait for {program}: {error}"),
        )
    })?;
    // Words not heard to their end in time, or broken off, leave nothing
    // to trust: a fault, as is a reader that broke mid-line.
    let whole = matches!(drained.recv_timeout(DRAINED), Ok(true));
    let faulted = !whole || heard.lock().map_or(true, |mut heard| heard.faulted());
    let left = status.code() == Some(1) && !faulted && caller_left();
    ended::status(ends(status.code(), status.signal(), left), || {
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

    /// How a door ends that runs `script` as its daemon, its caller `left`
    /// or not: the code it fails with, or none where it ends clean.
    fn door_of(script: &str, left: bool) -> Option<u8> {
        let command = ["--", "sh", "-c", script].map(str::to_owned);
        ran(&command, || left).err().map(|failure| failure.code())
    }

    /// A connection's two ends, ours read without waiting, as a door
    /// reads its caller's.
    fn connection() -> (File, UnixStream) {
        let (ours, theirs) = UnixStream::pair().expect("a pair of sockets");
        ours.set_nonblocking(true).expect("a socket read unwaited");
        (File::from(OwnedFd::from(ours)), theirs)
    }

    #[test]
    fn a_caller_gone_before_a_word_is_no_fault() {
        assert!(
            !heard(&["error: unexpected end-of-file\n"]),
            "a caller gone before a word read as a fault"
        );
    }

    #[test]
    fn a_caller_gone_mid_answer_is_no_fault() {
        assert!(
            !heard(&[
                "\rshutting down\u{1b}[Kerror: read of 32768 bytes: Connection reset by peer\n"
            ]),
            "a connection its caller reset read as a fault"
        );
        assert!(
            !heard(&["\rshutting down\u{1b}[K"]),
            "a daemon that said no error read as a fault"
        );
    }

    #[test]
    fn a_daemon_that_cant_start_is_a_fault() {
        assert!(
            heard(&["error: unrecognised flag '--no-such-flag'\n"]),
            "a flag the daemon doesn't know read as a caller's leaving"
        );
        assert!(
            heard(&[
                "error: experimental Nix feature 'daemon-trust-override' is disabled; \
                 add '--extra-experimental-features daemon-trust-override' to enable it\n"
            ]),
            "a feature the daemon has off read as a caller's leaving"
        );
    }

    #[test]
    fn a_fault_is_held_past_a_leaving_said_after_it() {
        assert!(
            heard(&[
                "error: cannot open the store\n",
                "error: unexpected end-of-file\n"
            ]),
            "a leaving said after a fault hid the fault"
        );
    }

    #[test]
    fn a_line_is_weighed_whole_however_it_comes_in_parts() {
        assert!(
            heard(&["err", "or: no such ", "store"]),
            "an error that came in parts, with no end, wasn't read as one"
        );
        assert!(
            !heard(&["error: unexpected ", "end-of-file", "\n"]),
            "a leaving that came in parts read as a fault"
        );
    }

    #[test]
    fn an_error_past_any_number_of_statuses_written_over_is_a_fault() {
        let statuses = "\rshutting down\u{1b}[K".repeat(WEIGHED);
        assert!(
            heard(&[&statuses, "error: cannot open the store\n"]),
            "an error after statuses longer than a line is weighed to wasn't read"
        );
        assert!(
            !heard(&[&statuses, "error: unexpected end-of-file\n"]),
            "a leaving after statuses written over read as a fault"
        );
    }

    #[test]
    fn a_line_too_long_to_weigh_whole_is_a_fault() {
        let long = "x".repeat(2 * WEIGHED);
        assert!(
            heard(&[&long, " error: unexpected end-of-file\n"]),
            "a line cut short of its error read as a caller's leaving"
        );
        let mut held = Heard::default();
        held.hears(long.as_bytes());
        assert_eq!(held.line.len(), WEIGHED);
    }

    #[test]
    fn a_caller_that_closed_its_end_has_left() {
        let (ours, theirs) = connection();
        drop(theirs);
        assert!(
            gone(&ours),
            "a connection its other end closed read as held"
        );
    }

    #[test]
    fn a_caller_that_left_words_unread_behind_it_has_left() {
        let (ours, mut theirs) = connection();
        theirs.write_all(b"asked and gone").expect("a write");
        drop(theirs);
        assert!(gone(&ours), "words left unread hid their sender's leaving");
    }

    #[test]
    fn a_caller_that_left_what_it_was_sent_unread_has_left() {
        let (mut ours, theirs) = connection();
        ours.write_all(b"answered").expect("a write");
        drop(theirs);
        assert!(gone(&ours), "a reset connection read as held");
    }

    #[test]
    fn a_caller_still_there_hasnt_left_whether_it_spoke_or_not() {
        let (ours, mut theirs) = connection();
        assert!(!gone(&ours), "a silent caller still there read as gone");
        theirs.write_all(b"asking").expect("a write");
        assert!(!gone(&ours), "a caller that spoke and stayed read as gone");
    }

    #[test]
    fn only_an_end_with_one_for_a_leaving_or_by_a_clean_signal_is_made_clean() {
        assert_eq!(ends(Some(1), None, true), 0);
        assert_eq!(ends(Some(1), None, false), 1);
        assert_eq!(ends(Some(0), None, false), 0);
        assert_eq!(ends(Some(2), None, true), 2);
        for signal in CLEAN {
            assert_eq!(ends(None, Some(signal), false), 0);
        }
        assert_eq!(ends(None, Some(libc::SIGKILL), true), 137);
    }

    #[test]
    fn a_door_ends_clean_where_its_daemons_caller_left() {
        assert_eq!(
            door_of("echo 'error: unexpected end-of-file' >&2; exit 1", true),
            None
        );
        assert_eq!(door_of("exit 0", false), None);
    }

    /// The widest thing a door forgives: measured, a caller killed
    /// mid-answer ends its daemon with 1 and no error said.
    #[test]
    fn a_door_ends_clean_where_its_daemon_ended_one_saying_nothing_its_caller_gone() {
        assert_eq!(door_of("exit 1", true), None);
    }

    #[test]
    fn a_door_fails_where_its_daemon_ended_one_and_its_caller_is_still_there() {
        assert_eq!(door_of("exit 1", false), Some(1));
        assert_eq!(
            door_of("echo 'error: unexpected end-of-file' >&2; exit 1", false),
            Some(1)
        );
    }

    #[test]
    fn a_door_fails_as_its_daemon_did_where_it_said_a_fault() {
        assert_eq!(
            door_of("echo 'error: unrecognised flag' >&2; exit 1", true),
            Some(1)
        );
        assert_eq!(door_of("exit 3", true), Some(3));
        assert_eq!(door_of("kill -KILL $$", true), Some(137));
    }

    #[test]
    fn a_door_ends_clean_where_a_signal_systemd_counts_clean_ended_its_daemon() {
        assert_eq!(door_of("kill -TERM $$", false), None);
        assert_eq!(door_of("kill -PIPE $$", false), None);
    }

    #[test]
    fn a_door_ends_with_its_daemon_though_what_it_started_still_speaks() {
        // Held short of the twenty seconds what it started holds its
        // words open, so a door that waited them out fails however busy
        // the machine.
        let began = test_pace::Timed::start().short_of(Duration::from_secs(20));
        // Its words not heard to their end, it fails as its daemon did.
        assert_eq!(door_of("sleep 20 >/dev/null & exit 1", true), Some(1));
        assert!(
            began.within(2 * DRAINED),
            "the door outwaited its daemon by what it started: {}",
            began.said(2 * DRAINED)
        );
    }

    #[test]
    fn a_door_given_no_command_past_two_dashes_is_asked_wrongly() {
        assert_eq!(door(&[]).err().map(|failure| failure.code()), Some(64));
        let dashes = ["--"].map(str::to_owned);
        assert_eq!(door(&dashes).err().map(|failure| failure.code()), Some(64));
        // An option before the dashes is none of the door's.
        let optioned = ["--apply", "x", "x"].map(str::to_owned);
        assert_eq!(
            door(&optioned).err().map(|failure| failure.code()),
            Some(64)
        );
        let bare = ["sh", "-c", "exit 0"].map(str::to_owned);
        assert_eq!(door(&bare).err().map(|failure| failure.code()), Some(64));
    }

    #[test]
    fn a_daemon_that_cant_be_run_fails_the_door() {
        let missing = ["--", "/nonexistent/daemon"].map(str::to_owned);
        assert_eq!(door(&missing).err().map(|failure| failure.code()), Some(1));
    }
}
