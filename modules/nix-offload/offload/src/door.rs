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
//! error other than a leaving's, heard to its end, and nothing past a
//! leaving but another. The daemon starts with the signal a write to a
//! stream that went away raises ignored, as its unit started it, and an
//! end by that signal all the same is held to the same two. Every other
//! end passes through as it is, but one by a signal systemd counts a
//! clean end of a unit's own process, which the daemon was before a door
//! ran it.
//!
//! What the daemon says goes on to the journal as it comes, and the door
//! adds a line of its own saying how it judged an end it didn't pass
//! through, so a failed unit's journal says which of these it was. A
//! wording this doesn't know, a line too long to weigh whole, words said
//! past a leaving and words not heard to their end each read as a fault,
//! so a Nix that rewords a caller's leaving makes the units fail again
//! rather than hiding a door that is shut.
//!
//! A fault the daemon tells its caller of over the connection was never
//! its unit's to tell, and isn't a door's. Measured with the daemon
//! behind a door out of reach: the caller was told so and left, and the
//! door's daemon ended 0, alone as through a door.
//!
//! Long because its tests, over half of it, stay beside the private
//! judgment they pin: each end, each word a door says of one, and what a
//! real connection reads as once its other end has left.

use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd, OwnedFd};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

use terminal_kit::{Exit, Failure};

use crate::{asking, ended};

/// What Nix says of a stream whose other end left, each the end of its
/// line: read before a word and mid-answer, as the doors' daemons were
/// seen to say it, and written to, as update-to-main saw this Nix say it
/// (its src/system.rs). The last is forgiven only as the others are, with
/// the caller's own connection read as left.
const LEFT: [&str; 3] = [
    "unexpected end-of-file",
    "Connection reset by peer",
    "Broken pipe",
];

/// The most of one line that is weighed: a line is the daemon's, though a
/// caller may have a hand in its length, so a longer one is a fault.
const WEIGHED: usize = 4096;

/// How long the rest of what the daemon said is waited for once it has
/// ended: something it started may hold its end open after it, and the
/// unit ends, as it did before, when its daemon does.
const DRAINED: Duration = Duration::from_secs(5);

/// The signals systemd counts a clean end of a unit's own process, as it
/// did of the daemon before a door ran it (systemd.service(5)), but the
/// one a write to a stream that went away raises. The daemon starts with
/// that one ignored, as its unit started it, so it ends by it only where
/// it took the default back, and such an end is weighed as an end with 1.
const CLEAN: [i32; 3] = [libc::SIGHUP, libc::SIGINT, libc::SIGTERM];

/// The most reads a caller's connection is given to reach its end: a
/// caller still sending past them hasn't left.
const UNREAD: usize = 64;

/// Whether `line`, one the daemon said, is an error that is a caller's
/// leaving. A leaving's words end their line, so one quoted mid-line, as
/// a path or a name a caller chose might be, clears nothing.
fn leaves(line: &str) -> bool {
    let line = line.trim_end();
    line.contains("error:") && LEFT.iter().any(|left| line.ends_with(left))
}

/// Whether `line`, one the daemon said, is an error other than a caller's
/// leaving.
fn faults(line: &str) -> bool {
    line.contains("error:") && !leaves(line)
}

/// What the daemon's words came to, once it had ended.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Said {
    /// No error but a caller's leaving, heard to the end.
    #[default]
    NoFault,
    /// An error other than a caller's leaving.
    Fault,
    /// A line too long to weigh whole.
    Long,
    /// Words not heard to their end.
    Unheard,
}

/// What the daemon has said so far, weighed a line at a time as it comes
/// in parts.
#[derive(Default)]
struct Heard {
    line: Vec<u8>,
    cut: bool,
    /// What the lines so far came to: a line too long over a fault.
    said: Said,
    /// Whether a line so far was a caller's leaving.
    left: bool,
    /// Whether the last it said, passed on as it came, ended no line
    /// of the journal: a status the daemon writes over ends none.
    open: bool,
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
        if let Some(&last) = part.last() {
            self.open = last != b'\n';
        }
    }

    /// Weighs the line so far, and begins the next. A leaving is the last
    /// the daemon says, so words past one, a status among them, but
    /// another leaving, are a fault: an error quoting a name with a line's
    /// end in it would else end in a leaving's words there, its rest read
    /// as no error.
    fn weighs(&mut self) {
        let line = String::from_utf8_lossy(&self.line);
        let leaves = leaves(&line);
        let past = self.left && !leaves && !line.trim().is_empty();
        if self.cut {
            self.said = Said::Long;
        } else if self.said == Said::NoFault && (past || faults(&line)) {
            self.said = Said::Fault;
        }
        self.left |= leaves;
        self.cut = false;
        self.line.clear();
    }

    /// What the daemon, now ended, said, heard to its end; its last line
    /// may have had no end.
    fn said(&mut self) -> Said {
        self.weighs();
        self.said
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

/// A door's connection, read without waiting: a read that would wait is
/// an error instead. It is asked each time whether it has anything to
/// read, rather than set to read without waiting, since that setting is
/// the connection's and not this hold's, and whatever else holds it, a
/// shell a door was typed at among them, reads it after the door.
struct Unwaited(File);

impl Read for Unwaited {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let mut asked = libc::pollfd {
            fd: self.0.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: poll is given the one pollfd above, which names a
        // descriptor this holds open, and is told there is one.
        match unsafe { libc::poll(&raw mut asked, 1, 0) } {
            0 => Err(io::ErrorKind::WouldBlock.into()),
            ready if ready < 0 => Err(io::Error::last_os_error()),
            _ => self.0.read(into),
        }
    }
}

/// Whether the other end of `caller`, a door's connection, has left it.
fn has_left(caller: OwnedFd) -> bool {
    // As a file, which reads whatever a door was started on: its unit's
    // socket, or a check's pipe or nothing at all.
    gone(Unwaited(File::from(caller)))
}

/// Whether the caller on this door's connection, its standard input, has
/// left it.
fn caller_left() -> bool {
    io::stdin().as_fd().try_clone_to_owned().is_ok_and(has_left)
}

/// The code the door ends with, and what it says of its daemon where it
/// judged the end rather than passing it through. The daemon ended with
/// `code` or by `signal`, having `said` what it did, and `caller_left`
/// says, asked only where all else allows a clean end, whether its caller
/// has left. The end is 0 where the daemon ended 1, or by the signal a
/// write to a stream that went away raises, with no fault said and its
/// caller gone, or by a signal systemd counts clean; its own code
/// otherwise, and 128 and the signal's number for another signal. A
/// caller that isn't seen to have left may be one whose connection
/// couldn't be read, so the word says no more than that.
fn judged(
    code: Option<i32>,
    signal: Option<i32>,
    said: Said,
    caller_left: impl FnOnce() -> bool,
) -> (i32, Option<String>) {
    let (failed, how) = match (code, signal) {
        (Some(1), _) => (1, "ended 1".to_owned()),
        (Some(code), _) => return (code, None),
        (None, Some(libc::SIGPIPE)) => (
            128 + libc::SIGPIPE,
            format!("was ended by signal {}", libc::SIGPIPE),
        ),
        (None, Some(signal)) if CLEAN.contains(&signal) => {
            let word = format!("was ended by signal {signal}, a clean end of its unit");
            return (0, Some(word));
        }
        (None, signal) => {
            let signal = signal.unwrap_or(0);
            let word = format!("was ended by signal {signal}, so its unit fails");
            return (128 + signal, Some(word));
        }
    };
    let (ends, why) = match said {
        Said::Fault => (failed, "having said an error, so its unit fails"),
        Said::Long => (
            failed,
            "having said a line too long to weigh, so its unit fails",
        ),
        Said::Unheard => (
            failed,
            "and what it said wasn't heard to its end, so its unit fails",
        ),
        Said::NoFault if caller_left() => (0, "with its caller gone, a clean end of its unit"),
        Said::NoFault => (
            failed,
            "with its caller not seen to have left, so its unit fails",
        ),
    };
    (ends, Some(format!("{how} {why}")))
}

/// Runs `command`, a door's daemon, on this connection until it ends.
pub fn door(command: &[String]) -> Result<(), Failure> {
    ran(command, caller_left, io::stderr())
}

/// Runs `command` until it ends, `caller_left` saying, once it has ended
/// as a caller's leaving may end it with no fault said, whether its
/// caller has left. What the daemon says, and what the door says of its
/// end, go to `journal`.
fn ran(
    command: &[String],
    caller_left: impl FnOnce() -> bool,
    journal: impl Write + Send + 'static,
) -> Result<(), Failure> {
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
    // The daemon gets no name this set for the ssh it starts elsewhere,
    // whether its unit gave one of those or not, and each other name
    // its unit gave.
    for name in asking::SET {
        daemon.env_remove(name);
    }
    // The daemon starts with the signal a write to a stream that went
    // away raises ignored, as its unit started it. A child is given that
    // signal's default back, and by it a caller leaving mid-write would
    // end the daemon where under its unit the write failed and it said so.
    // SAFETY: the closure only calls signal, which is async-signal-safe.
    unsafe {
        daemon.pre_exec(|| {
            libc::signal(libc::SIGPIPE, libc::SIG_IGN);
            Ok(())
        });
    }
    let mut daemon = daemon
        .spawn()
        .map_err(|error| Failure::new(Exit::Failed, format!("couldn't run {program}: {error}")))?;
    let heard = Arc::new(Mutex::new(Heard::default()));
    let journal = Arc::new(Mutex::new(journal));
    let (done, drained) = mpsc::channel();
    if let Some(mut said) = daemon.stderr.take() {
        let heard = Arc::clone(&heard);
        let journal = Arc::clone(&journal);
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
                        if let Ok(mut journal) = journal.lock() {
                            let _ = journal.write_all(&part[..read]);
                        }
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
    let (said, open) = heard.lock().map_or((Said::Unheard, false), |mut heard| {
        let said = if whole { heard.said() } else { Said::Unheard };
        (said, heard.open)
    });
    let (ends, word) = judged(status.code(), status.signal(), said, caller_left);
    // In plain words, since a line the kit marks an error would read as
    // one in the journal at every caller's leaving, and on a line of its
    // own, since the daemon's last is a status it ended no line with.
    // A journal that can't be written to changes no end either.
    if let (Some(word), Ok(mut journal)) = (word, journal.lock()) {
        let fresh = if open { "\n" } else { "" };
        let _ = writeln!(journal, "{fresh}nix-offload: this door's daemon {word}");
    }
    ended::status(ends, || "the door's daemon failed".to_owned())
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;

    use super::*;

    fn heard(parts: &[&str]) -> bool {
        let mut heard = Heard::default();
        for part in parts {
            heard.hears(part.as_bytes());
        }
        heard.said() != Said::NoFault
    }

    /// A journal kept to be read: what a door's daemon said and what the
    /// door said of its end, in the order they came.
    #[derive(Clone, Default)]
    struct Kept(Arc<Mutex<Vec<u8>>>);

    impl Write for Kept {
        fn write(&mut self, part: &[u8]) -> io::Result<usize> {
            self.0.lock().expect("the words kept").extend(part);
            Ok(part.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A journal that can't be written to.
    struct Shut;

    impl Write for Shut {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// How a door ends that runs `script` as its daemon, its caller `left`
    /// or not, and what reached its journal: the code it fails with, or
    /// none where it ends clean.
    fn door_said(script: &str, left: bool) -> (Option<u8>, String) {
        let command = ["--", "sh", "-c", script].map(str::to_owned);
        let kept = Kept::default();
        let ended = ran(&command, || left, kept.clone());
        let said = String::from_utf8_lossy(&kept.0.lock().expect("the words kept")).into_owned();
        (ended.err().map(|failure| failure.code()), said)
    }

    /// How a door ends that runs `script` as its daemon, its caller `left`
    /// or not.
    fn door_of(script: &str, left: bool) -> Option<u8> {
        door_said(script, left).0
    }

    /// A connection's two ends, each as a socket is made: read with
    /// waiting, as a unit hands a door its caller's.
    fn connection() -> (UnixStream, UnixStream) {
        UnixStream::pair().expect("a pair of sockets")
    }

    /// Whether the other end of `ours` has left, read as a door reads
    /// its caller's connection.
    fn left(ours: &UnixStream) -> bool {
        has_left(OwnedFd::from(ours.try_clone().expect("a second hold")))
    }

    /// Whether the other end of `ours`, closed a moment ago, is read
    /// as having left, asked once, after up to two seconds for every
    /// hold of that end to be gone. A case beside this one that starts
    /// a program holds every descriptor of this process from its fork
    /// to its exec, the end just closed among them, so for that moment
    /// the connection is still held: on 8 December these cases failed
    /// 1, 3, 1 and 2 at a time in four whole runs on a busy machine,
    /// and passed run alone. A door has no such sibling. The wait reads
    /// nothing, since `left` reads the connection to its end and a
    /// second ask would find only that end, whatever the first found.
    fn left_soon(ours: &UnixStream) -> bool {
        let mut asked = libc::pollfd {
            fd: ours.as_raw_fd(),
            events: 0,
            revents: 0,
        };
        // SAFETY: poll is given the one pollfd above, which names a
        // descriptor `ours` holds open, and is told there is one. Asked
        // for no event, it comes back only for a hang-up or an error,
        // or when its two seconds end; `left` then says which it was.
        unsafe { libc::poll(&raw mut asked, 1, 2000) };
        left(ours)
    }

    /// What a door ends with and says of it, its daemon ended with `code`
    /// or by `signal` having `said`, its caller `gone` or not: no word
    /// where it passes the end through.
    fn judged_of(code: Option<i32>, signal: Option<i32>, said: Said, gone: bool) -> (i32, String) {
        let (ends, word) = judged(code, signal, said, || gone);
        (ends, word.unwrap_or_default())
    }

    /// An end and the door's word of it, as `judged_of` gives them.
    fn end(code: i32, word: &str) -> (i32, String) {
        (code, word.to_owned())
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
    fn a_caller_gone_mid_write_is_no_fault() {
        assert!(
            !heard(&["error: write of 22872 bytes: Broken pipe\n"]),
            "a write to a caller that left read as a fault"
        );
    }

    #[test]
    fn a_leavings_words_mid_line_clear_no_error() {
        assert!(
            heard(&["error: opening '/x/Connection reset by peer': Permission denied\n"]),
            "a leaving's words in a path cleared the error naming it"
        );
        assert!(
            heard(&["error: unexpected end-of-file in '/x/y.drv'\n"]),
            "a leaving's words before the line's end cleared its error"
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
    fn words_past_a_leaving_but_another_leaving_are_a_fault() {
        assert!(
            heard(&["error: opening '/x/Broken pipe\ny': Permission denied\n"]),
            "a line's end in a name cleared the error naming it"
        );
        assert!(
            heard(&["error: opening '/x/Broken pipe\ry': Permission denied\n"]),
            "a return in a name cleared the error naming it"
        );
        assert!(
            !heard(&[
                "error: write of 8 bytes: Broken pipe\n",
                "\n",
                "error: unexpected end-of-file\n"
            ]),
            "a second leaving, or an empty line, past a leaving read as a fault"
        );
        assert!(
            heard(&[
                "error: write of 8 bytes: Broken pipe\n",
                "\rshutting down\u{1b}[K"
            ]),
            "a status written past a leaving read as no fault"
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
        assert_eq!(held.said(), Said::Long);
    }

    #[test]
    fn what_was_said_is_a_fault_or_none() {
        let mut fault = Heard::default();
        fault.hears(b"error: cannot open the store\n");
        assert_eq!(fault.said(), Said::Fault);
        let mut none = Heard::default();
        none.hears(b"error: unexpected end-of-file\n");
        assert_eq!(none.said(), Said::NoFault);
    }

    #[test]
    fn a_status_written_over_leaves_the_journals_line_open() {
        let mut heard = Heard::default();
        assert!(!heard.open, "a daemon that said nothing left a line open");
        heard.hears(b"\rshutting down\x1b[K");
        assert!(heard.open, "a status with no end read as a line ended");
        heard.hears(b"error: unexpected end-of-file\n");
        assert!(!heard.open, "a line ended read as one left open");
        heard.hears(b"");
        assert!(!heard.open, "nothing said opened a line");
    }

    #[test]
    fn a_caller_that_closed_its_end_has_left() {
        let (ours, theirs) = connection();
        drop(theirs);
        assert!(
            left_soon(&ours),
            "a connection its other end closed read as held"
        );
    }

    #[test]
    fn a_caller_that_left_words_unread_behind_it_has_left() {
        let (ours, mut theirs) = connection();
        theirs.write_all(b"asked and gone").expect("a write");
        drop(theirs);
        assert!(
            left_soon(&ours),
            "words left unread hid their sender's leaving"
        );
    }

    #[test]
    fn a_caller_that_left_what_it_was_sent_unread_has_left() {
        let (mut ours, theirs) = connection();
        ours.write_all(b"answered").expect("a write");
        drop(theirs);
        assert!(left_soon(&ours), "a reset connection read as held");
    }

    #[test]
    fn a_caller_still_there_hasnt_left_whether_it_spoke_or_not() {
        let (ours, mut theirs) = connection();
        assert!(!left(&ours), "a silent caller still there read as gone");
        theirs.write_all(b"asking").expect("a write");
        assert!(!left(&ours), "a caller that spoke and stayed read as gone");
    }

    #[test]
    fn asking_whether_a_caller_left_leaves_its_connection_waiting() {
        let (ours, _theirs) = connection();
        assert!(!left(&ours), "a silent caller still there read as gone");
        // SAFETY: fcntl only reads the flags of a descriptor held open here.
        let flags = unsafe { libc::fcntl(ours.as_raw_fd(), libc::F_GETFL) };
        assert!(flags >= 0, "the connection's flags weren't read");
        assert_eq!(
            flags & libc::O_NONBLOCK,
            0,
            "the asking left the connection, shared with all who hold it, read without waiting"
        );
    }

    #[test]
    fn a_caller_still_sending_past_what_is_read_hasnt_left() {
        assert!(
            !gone(io::repeat(0)),
            "a caller that never stops sending read as gone"
        );
    }

    #[test]
    fn an_end_with_one_is_clean_only_for_a_leaving_and_says_which_it_was() {
        assert_eq!(
            judged_of(Some(1), None, Said::NoFault, true),
            end(0, "ended 1 with its caller gone, a clean end of its unit")
        );
        assert_eq!(
            judged_of(Some(1), None, Said::NoFault, false),
            end(
                1,
                "ended 1 with its caller not seen to have left, so its unit fails"
            )
        );
        assert_eq!(
            judged_of(Some(1), None, Said::Fault, true),
            end(1, "ended 1 having said an error, so its unit fails")
        );
        assert_eq!(
            judged_of(Some(1), None, Said::Long, true),
            end(
                1,
                "ended 1 having said a line too long to weigh, so its unit fails"
            )
        );
        assert_eq!(
            judged_of(Some(1), None, Said::Unheard, true),
            end(
                1,
                "ended 1 and what it said wasn't heard to its end, so its unit fails"
            )
        );
    }

    #[test]
    fn another_code_passes_through_with_no_word() {
        assert_eq!(judged_of(Some(0), None, Said::NoFault, false), end(0, ""));
        assert_eq!(judged_of(Some(2), None, Said::NoFault, true), end(2, ""));
    }

    #[test]
    fn only_the_three_signals_systemd_counts_clean_end_clean() {
        for (signal, number) in [(libc::SIGHUP, 1), (libc::SIGINT, 2), (libc::SIGTERM, 15)] {
            assert_eq!(
                judged_of(None, Some(signal), Said::Fault, false),
                end(
                    0,
                    &format!("was ended by signal {number}, a clean end of its unit")
                )
            );
        }
        assert_eq!(
            judged_of(None, Some(libc::SIGQUIT), Said::NoFault, true),
            end(131, "was ended by signal 3, so its unit fails")
        );
        assert_eq!(
            judged_of(None, Some(libc::SIGKILL), Said::NoFault, true),
            end(137, "was ended by signal 9, so its unit fails")
        );
    }

    #[test]
    fn an_end_by_a_write_to_a_stream_gone_is_weighed_as_an_end_with_one() {
        let pipe = Some(libc::SIGPIPE);
        assert_eq!(
            judged_of(None, pipe, Said::NoFault, true),
            end(
                0,
                "was ended by signal 13 with its caller gone, a clean end of its unit"
            )
        );
        assert_eq!(
            judged_of(None, pipe, Said::NoFault, false),
            end(
                141,
                "was ended by signal 13 with its caller not seen to have left, so its unit fails"
            )
        );
        assert_eq!(
            judged_of(None, pipe, Said::Fault, true),
            end(
                141,
                "was ended by signal 13 having said an error, so its unit fails"
            )
        );
    }

    #[test]
    fn a_caller_is_asked_after_only_where_all_else_allows_a_clean_end() {
        let unasked = || -> bool { panic!("the caller's connection was read") };
        assert_eq!(judged(Some(1), None, Said::Fault, unasked).0, 1);
        assert_eq!(judged(Some(3), None, Said::NoFault, unasked).0, 3);
        assert_eq!(
            judged(None, Some(libc::SIGTERM), Said::NoFault, unasked).0,
            0
        );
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
        assert_eq!(door_of("kill -HUP $$", false), None);
    }

    #[test]
    fn a_doors_daemon_starts_deaf_to_a_write_to_a_stream_gone_as_its_unit_started_it() {
        // Ended by the signal, its caller gone, the door would end clean.
        assert_eq!(door_of("kill -PIPE $$; exit 3", true), Some(3));
    }

    #[test]
    fn a_door_says_how_it_judged_on_a_line_of_its_own() {
        // The daemon's last word as Nix leaves it: a status, its line
        // not ended.
        assert_eq!(
            door_said("printf '\\rshutting down' >&2; exit 1", true),
            (
                None,
                "\rshutting down\nnix-offload: this door's daemon ended 1 with its caller \
                 gone, a clean end of its unit\n"
                    .to_owned()
            )
        );
        assert_eq!(
            door_said("echo 'error: no such flag' >&2; exit 1", true),
            (
                Some(1),
                "error: no such flag\nnix-offload: this door's daemon ended 1 having said \
                 an error, so its unit fails\n"
                    .to_owned()
            )
        );
        assert_eq!(door_said("exit 3", true), (Some(3), String::new()));
    }

    #[test]
    fn a_journal_that_cant_be_written_to_changes_no_end() {
        let leaving = ["--", "sh", "-c", "echo status >&2; exit 1"].map(str::to_owned);
        assert!(
            ran(&leaving, || true, Shut).is_ok(),
            "a leaving failed its door for a journal that was shut"
        );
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
