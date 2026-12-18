//! A program run in cargo's stead and waited for: a stop sent to this
//! process is passed on to it, and it may be given only so long.
//!
//! Waited for with no more, a stop to this process alone left the
//! program running with nobody to read it: a build typed for here went
//! on compiling (`typed.rs`), and a run handed to the machine's program
//! went on elsewhere with its caller gone (`handed.rs`). So each stop
//! this process can hear goes to the program, and it is the program
//! that ends.
//!
//! A program given only so long is told to stop when its time passes
//! and, where it hasn't ended [`GRACE`] later, ended. Whether it has
//! ended is learnt by a thread that waits for it without taking its
//! status, so its number stays its own until this thread has done with
//! it: no stop goes to a number another process has since been given.

use std::io;
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc;
use std::time::Duration;

/// The stops passed on to the program.
const STOPS: [libc::c_int; 3] = [libc::SIGHUP, libc::SIGINT, libc::SIGTERM];

/// How long a program told to stop has to end before it is ended.
pub const GRACE: Duration = Duration::from_secs(10);

/// The program's process while it's waited for, and nothing before.
static WAITED: AtomicI32 = AtomicI32::new(0);

/// A stop that came before the program had started, to pass on once it
/// has.
static EARLY: AtomicI32 = AtomicI32::new(0);

/// Passes a stop sent to this process on to the program, or keeps it for
/// one not started yet. It only reads and stores atomics and calls
/// `kill`, each safe where a signal lands.
extern "C" fn pass_on(signal: libc::c_int) {
    let waited = WAITED.load(Ordering::SeqCst);
    if waited > 0 {
        // SAFETY: kill reads nothing of this process but its arguments.
        unsafe { libc::kill(waited, signal) };
    } else {
        EARLY.store(signal, Ordering::SeqCst);
    }
}

/// How a program waited for ended.
#[derive(Debug)]
pub enum Ended {
    /// By itself, or by a stop passed on to it.
    As(ExitStatus),
    /// Its time passed, and it was stopped.
    Outlasted,
}

/// `command` started and waited for, `longest` at the most where one is
/// given, each stop sent to this process passed on to it meanwhile.
///
/// A stop that can't be heard, as a kill is, still ends this process
/// alone and leaves the program running.
pub fn waited(command: &mut Command, longest: Option<Duration>) -> io::Result<Ended> {
    // SAFETY: the handler only reads and stores atomics and calls kill.
    unsafe {
        let handler = pass_on as *const () as libc::sighandler_t;
        for stop in STOPS {
            libc::signal(stop, handler);
        }
    }
    let mut child = command.spawn()?;
    let process = i32::try_from(child.id()).unwrap_or(0);
    WAITED.store(process, Ordering::SeqCst);
    let early = EARLY.swap(0, Ordering::SeqCst);
    if early != 0 {
        pass_on(early);
    }
    let outlasted = longest.is_some_and(|longest| outlasts(process, longest));
    let status = child.wait();
    // Reaped, its number may be another process's: no stop goes to it.
    WAITED.store(0, Ordering::SeqCst);
    if outlasted {
        return Ok(Ended::Outlasted);
    }
    status.map(Ended::As)
}

/// Whether `process`, a child of this one, is still running `longest`
/// from now: it is then told to stop, and ended where it hasn't by
/// [`GRACE`] later. It returns once the process has ended, its status
/// left for its own `wait`.
fn outlasts(process: i32, longest: Duration) -> bool {
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        over(process);
        // Nobody listens once the wait below has given up, which it
        // does only after the process has been ended.
        let _ = tell.send(());
    });
    if told.recv_timeout(longest).is_ok() {
        return false;
    }
    // SAFETY: kill reads nothing of this process but its arguments, and
    // the process is this one's child, not yet reaped.
    unsafe { libc::kill(process, libc::SIGTERM) };
    if told.recv_timeout(GRACE).is_err() {
        // SAFETY: as above.
        unsafe { libc::kill(process, libc::SIGKILL) };
        let _ = told.recv();
    }
    true
}

/// Waits until `process`, a child of this one, has ended, leaving its
/// status to be taken by its own `wait`.
fn over(process: i32) {
    let Ok(id) = libc::id_t::try_from(process) else {
        return;
    };
    loop {
        // SAFETY: waitid writes only the one struct it's handed, which
        // is whole when zeroed, and reads nothing else of this process.
        let mut ended: libc::siginfo_t = unsafe { std::mem::zeroed() };
        // SAFETY: as above; `ended` outlives the call.
        let waited = unsafe {
            libc::waitid(
                libc::P_PID,
                id,
                &raw mut ended,
                libc::WEXITED | libc::WNOWAIT,
            )
        };
        // A stop passed on interrupts the wait, which is asked again;
        // any other failure means there's no such child to wait for.
        if waited == 0 || io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return;
        }
    }
}

impl Ended {
    /// The program's status, for a caller that waits with no time named:
    /// none where its time passed.
    pub const fn status(&self) -> Option<ExitStatus> {
        match self {
            Self::As(status) => Some(*status),
            Self::Outlasted => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn shell(script: &str) -> Command {
        let mut shell = Command::new("sh");
        shell.args(["-c", script]);
        shell
    }

    #[test]
    fn a_program_that_ends_in_its_time_ends_as_it_did() {
        let ended =
            waited(&mut shell("exit 3"), Some(Duration::from_secs(60))).expect("the shell starts");
        assert!(
            matches!(&ended, Ended::As(status) if status.code() == Some(3)),
            "a shell that ended 3 was read as {ended:?}"
        );
        let ended = waited(&mut shell("exit 4"), None).expect("the shell starts");
        assert!(
            matches!(&ended, Ended::As(status) if status.code() == Some(4)),
            "a shell waited for with no time ended as {ended:?}"
        );
    }

    #[test]
    fn a_program_that_outlasts_its_time_is_stopped() {
        let began = Instant::now();
        // It ends at the stop, well inside the grace a deaf one is given:
        // its sleep is what the stop cuts short, never a time waited out.
        let ended = waited(
            &mut shell("trap 'kill $!; exit 0' TERM; sleep 60 & wait"),
            Some(Duration::from_millis(300)),
        )
        .expect("the shell starts");
        assert!(
            matches!(ended, Ended::Outlasted),
            "a shell that never ends was read as {ended:?}"
        );
        assert!(
            began.elapsed() < GRACE,
            "a shell that heeds a stop was waited for past the grace of one that doesn't"
        );
    }

    #[test]
    fn a_program_that_cant_start_says_so() {
        let failed = waited(&mut Command::new("/nowhere/at/all"), None);
        assert!(failed.is_err(), "a program that isn't there started");
    }
}
