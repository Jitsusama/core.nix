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
//! A program told to stop, by its time passing or by a stop passed on,
//! has [`GRACE`] to end and is then ended: one deaf to the stop would
//! otherwise hold this process, and whoever stopped it, for as long as
//! it liked. How it ended is said apart ([`Ended`]), since a program
//! ended that way stopped nothing it had started.
//!
//! Whether it has ended is learnt by a thread that waits for it without
//! taking its status, so its number stays its own until this thread has
//! done with it: no stop goes to a number another process has since
//! been given. The stops are heard only while a program is waited for,
//! and one this process was started to ignore stays ignored.

use std::io;
use std::process::{Command, ExitStatus};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

/// The stops passed on to the program.
const STOPS: [libc::c_int; 3] = [libc::SIGHUP, libc::SIGINT, libc::SIGTERM];

/// How long a program told to stop has to end before it is ended.
pub const GRACE: Duration = Duration::from_secs(10);

/// How often a stop passed on is looked for while the program is waited
/// for. A signal's handler can wake nothing here, only store a number,
/// so the number is read this often: a tenth of a second late against
/// the ten of [`GRACE`].
const LOOK: Duration = Duration::from_millis(100);

/// One program is waited for at a time: the stops, and the numbers
/// below, are the whole process's.
static ONE: Mutex<()> = Mutex::new(());

/// The program's process while it's waited for, and nothing before.
static WAITED: AtomicI32 = AtomicI32::new(0);

/// A stop that came before the program had started, to pass on once it
/// has.
static EARLY: AtomicI32 = AtomicI32::new(0);

/// The first stop passed on to the program, and nothing until one is.
static PASSED: AtomicI32 = AtomicI32::new(0);

/// Passes a stop sent to this process on to the program, or keeps it for
/// one not started yet. It only reads and stores atomics and calls
/// `kill`, each safe where a signal lands.
extern "C" fn pass_on(signal: libc::c_int) {
    let waited = WAITED.load(Ordering::SeqCst);
    if waited > 0 {
        // SAFETY: kill reads nothing of this process but its arguments.
        unsafe { libc::kill(waited, signal) };
        let _ = PASSED.compare_exchange(0, signal, Ordering::SeqCst, Ordering::SeqCst);
    } else {
        EARLY.store(signal, Ordering::SeqCst);
    }
}

/// How a program waited for ended.
#[derive(Debug)]
pub enum Ended {
    /// By itself, or at a stop passed on that it heeded.
    As(ExitStatus),
    /// Its time passed and it was told to stop. Where it didn't heed
    /// that it was ended [`GRACE`] later, having stopped nothing itself.
    Outlasted { heeded: bool },
    /// A stop was passed on to it, it hadn't ended [`GRACE`] later, and
    /// it was ended, having stopped nothing itself.
    Deaf,
}

/// How the wait for a program came to its end.
enum Wait {
    /// The program ended with nothing done to it but a stop passed on.
    Over,
    /// Its time passed, and it ended at the stop or was ended.
    Outlasted { heeded: bool },
    /// It was ended, deaf to a stop passed on.
    Deaf,
}

/// `command` started and waited for, `longest` at the most where one is
/// given, each stop sent to this process passed on to it meanwhile.
///
/// A stop that can't be heard, as a kill is, still ends this process
/// alone and leaves the program running.
pub fn waited(command: &mut Command, longest: Option<Duration>) -> io::Result<Ended> {
    within(command, longest, GRACE)
}

/// As [`waited`], a program told to stop given `grace` to end.
fn within(command: &mut Command, longest: Option<Duration>, grace: Duration) -> io::Result<Ended> {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    alone(command, longest, grace)
}

/// As [`within`], for a caller that holds [`ONE`] itself.
fn alone(command: &mut Command, longest: Option<Duration>, grace: Duration) -> io::Result<Ended> {
    PASSED.store(0, Ordering::SeqCst);
    let stood = heard();
    let ended = command.spawn().and_then(|mut child| {
        let process = i32::try_from(child.id()).unwrap_or(0);
        WAITED.store(process, Ordering::SeqCst);
        let early = EARLY.swap(0, Ordering::SeqCst);
        if early != 0 {
            pass_on(early);
        }
        let wait = watched(process, longest, grace);
        // Ended and not yet reaped, its number is still its own: from
        // here no stop goes to it, whoever is given the number next.
        WAITED.store(0, Ordering::SeqCst);
        let status = child.wait()?;
        Ok(match wait {
            Wait::Over => Ended::As(status),
            Wait::Outlasted { heeded } => Ended::Outlasted { heeded },
            Wait::Deaf => Ended::Deaf,
        })
    });
    unheard(stood);
    // A stop that came once the program had ended is nobody's to pass
    // on: kept, it would go to the next program waited for.
    EARLY.store(0, Ordering::SeqCst);
    ended
}

/// Has each stop passed on from here, and answers what each did before.
/// One this process was started to ignore stays ignored, as a run begun
/// under nohup asks: caught, it would be passed on and end the run it
/// was begun to outlive.
fn heard() -> [libc::sighandler_t; 3] {
    let handler = pass_on as *const () as libc::sighandler_t;
    STOPS.map(|stop| {
        // SAFETY: the handler only reads and stores atomics and calls
        // kill, and SIG_IGN is a disposition signal takes.
        unsafe {
            let stood = libc::signal(stop, handler);
            if stood == libc::SIG_IGN {
                libc::signal(stop, libc::SIG_IGN);
            }
            stood
        }
    })
}

/// Puts each stop back to what it did before it was `heard`.
fn unheard(stood: [libc::sighandler_t; 3]) {
    for (stop, stood) in STOPS.into_iter().zip(stood) {
        if stood != libc::SIG_ERR {
            // SAFETY: `stood` is what signal answered for this stop.
            unsafe { libc::signal(stop, stood) };
        }
    }
}

/// Waits for `process`, a child of this one, to end, its status left
/// for its own `wait`. Past `longest`, where one is given, it is told
/// to stop; and `grace` after it was told, by that or by a stop passed
/// on, it is ended.
fn watched(process: i32, longest: Option<Duration>, grace: Duration) -> Wait {
    let (tell, told) = mpsc::channel();
    std::thread::spawn(move || {
        over(process);
        // Nobody listens once the wait below has given up, which it
        // does only after the process has been ended.
        let _ = tell.send(());
    });
    let began = Instant::now();
    // When it was told to stop, and whether by its time passing.
    let mut stopped: Option<(Instant, bool)> = None;
    loop {
        let next = match (stopped, longest) {
            (Some((at, _)), _) => grace.saturating_sub(at.elapsed()),
            (None, Some(longest)) => longest.saturating_sub(began.elapsed()),
            (None, None) => LOOK,
        };
        if told.recv_timeout(next.min(LOOK)).is_ok() {
            return match stopped {
                Some((_, true)) => Wait::Outlasted { heeded: true },
                _ => Wait::Over,
            };
        }
        match stopped {
            None if PASSED.load(Ordering::SeqCst) != 0 => {
                stopped = Some((Instant::now(), false));
            }
            None if longest.is_some_and(|longest| began.elapsed() >= longest) => {
                // SAFETY: kill reads nothing of this process but its
                // arguments, and the process is this one's child, not
                // yet reaped.
                unsafe { libc::kill(process, libc::SIGTERM) };
                stopped = Some((Instant::now(), true));
            }
            Some((at, outlasted)) if at.elapsed() >= grace => {
                // SAFETY: as above.
                unsafe { libc::kill(process, libc::SIGKILL) };
                let _ = told.recv();
                return if outlasted {
                    Wait::Outlasted { heeded: false }
                } else {
                    Wait::Deaf
                };
            }
            _ => {}
        }
    }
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
    /// none where it was told to stop and ended for it.
    pub const fn status(&self) -> Option<ExitStatus> {
        match self {
            Self::As(status) => Some(*status),
            Self::Outlasted { .. } | Self::Deaf => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::CommandExt;

    /// A grace short enough to wait out in a test.
    const SHORT: Duration = Duration::from_millis(200);

    /// A program that goes on for a minute and is deaf to a stop from
    /// the moment it starts, so no stop can reach it before it is.
    fn deaf() -> Command {
        let mut deaf = Command::new("sleep");
        deaf.arg("60");
        // SAFETY: signal is safe between fork and exec, and what is
        // ignored there stays ignored in the program.
        unsafe {
            deaf.pre_exec(|| {
                libc::signal(libc::SIGTERM, libc::SIG_IGN);
                Ok(())
            });
        }
        deaf
    }

    /// `command` waited for alone, `grace` given it, with a stop that
    /// came as its handler would have kept it: before the program had
    /// started, to be passed on the moment it has. The lock is held
    /// from the stop to the wait's end, so the stop goes to no other
    /// case's program.
    fn stopped_at_once(command: &mut Command, grace: Duration) -> Ended {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        pass_on(libc::SIGTERM);
        alone(command, None, grace).expect("the program starts")
    }

    /// What each stop does now, read under the lock every wait takes.
    fn stops_do() -> [libc::sighandler_t; 3] {
        STOPS.map(|stop| {
            // SAFETY: the disposition is read by laying the default and
            // put back at once.
            unsafe {
                let stood = libc::signal(stop, libc::SIG_DFL);
                libc::signal(stop, stood);
                stood
            }
        })
    }

    #[test]
    fn a_program_that_ends_in_its_time_ends_as_it_did() {
        let ended = waited(
            Command::new("sh").args(["-c", "exit 3"]),
            Some(Duration::from_secs(60)),
        )
        .expect("the shell starts");
        assert!(
            matches!(&ended, Ended::As(status) if status.code() == Some(3)),
            "a shell that ended 3 was read as {ended:?}"
        );
        let ended =
            waited(Command::new("sh").args(["-c", "exit 4"]), None).expect("the shell starts");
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
            Command::new("sleep").arg("60"),
            Some(Duration::from_millis(300)),
        )
        .expect("sleep starts");
        assert!(
            matches!(ended, Ended::Outlasted { heeded: true }),
            "a sleep that never ends was read as {ended:?}"
        );
        assert!(
            began.elapsed() < GRACE,
            "a program that heeds a stop was waited for past the grace of one that doesn't"
        );
    }

    // Unproven until 18 December: every stand-in heeded its stop, so
    // the line that ends a deaf program could go and nothing failed,
    // though it is what keeps this process from waiting for ever.
    #[test]
    fn a_program_deaf_to_its_time_passing_is_ended_and_said_so() {
        let began = Instant::now();
        let ended = within(&mut deaf(), Some(SHORT), SHORT).expect("sleep starts");
        assert!(
            matches!(ended, Ended::Outlasted { heeded: false }),
            "a program ended for not heeding its stop was read as {ended:?}"
        );
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "a deaf program was waited out, not ended"
        );
    }

    #[test]
    fn a_program_deaf_to_a_stop_passed_on_is_ended_after_its_grace() {
        let began = Instant::now();
        let ended = stopped_at_once(&mut deaf(), SHORT);
        assert!(
            matches!(ended, Ended::Deaf),
            "a program deaf to a stop passed on was read as {ended:?}"
        );
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "a deaf program held the wait, though a stop was passed on"
        );
    }

    #[test]
    fn a_program_that_heeds_a_stop_passed_on_ends_as_it_did() {
        let ended = stopped_at_once(Command::new("sleep").arg("60"), GRACE);
        assert!(
            matches!(&ended, Ended::As(status) if status.code().is_none()),
            "a sleep the stop ended was read as {ended:?}"
        );
    }

    #[test]
    fn the_stops_are_heard_only_while_a_program_is_waited_for() {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let before = stops_do();
        alone(Command::new("sh").args(["-c", "exit 0"]), None, GRACE).expect("the shell starts");
        let after = stops_do();
        assert_eq!(
            before, after,
            "a stop was left to be passed on with no program to pass it to"
        );
    }

    #[test]
    fn a_program_that_cant_start_says_so() {
        let failed = waited(&mut Command::new("/nowhere/at/all"), None);
        assert!(failed.is_err(), "a program that isn't there started");
    }
}
