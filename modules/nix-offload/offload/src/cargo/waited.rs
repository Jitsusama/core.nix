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
//! A program waited for within a time ([`within`]) is told to stop when
//! that time passes, and once told, by its time or by a stop passed on,
//! has [`GRACE`] to end and is then ended: one deaf to the stop would
//! otherwise hold this process, and whoever stopped it, for as long as
//! it liked. How it ended is said apart ([`Ended`]), since a program
//! ended that way stopped nothing it had started. Only the program is
//! ended: what it started on this machine is its own to end. A program
//! waited for with no time named ([`waited`]), as cargo itself is, is
//! never ended from here: it has each stop passed on, and ends as it
//! does.
//!
//! Whether it has ended is learnt by a thread that waits for it without
//! taking its status, so its number stays its own until this thread has
//! done with it: no stop goes to a number another process has since
//! been given. The stops are heard only while a program is waited for,
//! and one this process was started to ignore is never caught.

use std::io;
use std::process::{Command, ExitStatus};
use std::ptr;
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

/// A stop the program couldn't be sent, and nothing until one can't.
static UNSENT: AtomicI32 = AtomicI32::new(0);

/// Sends `signal` to `process`, a child of this one not yet reaped, and
/// answers whether it went: to a program that runs as another account
/// none does. It only calls `kill`, safe where a signal lands.
fn sent(process: i32, signal: libc::c_int) -> bool {
    // No test can start a program of another account, so a case says
    // here that none goes, and reads what follows.
    #[cfg(test)]
    if tests::NONE_GOES.load(Ordering::SeqCst) {
        return false;
    }
    // SAFETY: kill reads nothing of this process but its arguments.
    unsafe { libc::kill(process, signal) == 0 }
}

/// Passes a stop sent to this process on to the program, or keeps it for
/// one not started yet. It only reads and stores atomics and calls
/// `kill`, each safe where a signal lands. A stop the program couldn't
/// be sent is kept apart: counted as passed on, what the program ended
/// with was read as its word on a stop it never heard. Such a `kill`
/// leaves its error in the number of the thread the stop landed on,
/// which nothing here puts back.
extern "C" fn pass_on(signal: libc::c_int) {
    let waited = WAITED.load(Ordering::SeqCst);
    if waited > 0 {
        let kept = if sent(waited, signal) {
            &PASSED
        } else {
            &UNSENT
        };
        let _ = kept.compare_exchange(0, signal, Ordering::SeqCst, Ordering::SeqCst);
    } else {
        EARLY.store(signal, Ordering::SeqCst);
    }
}

/// How a program waited for ended.
#[derive(Debug)]
pub enum Ended {
    /// By itself, with no stop passed on.
    As(ExitStatus),
    /// After a stop was passed on to it, inside its grace where it has
    /// one: what it ended with is then its word on being stopped, not
    /// on what it ran.
    Stopped(ExitStatus),
    /// Its time passed and it was told to stop. It `heeded` that only
    /// where it then ended by itself, with the code held here, which is
    /// its word on the stop: one the stop simply ended, or that was
    /// ended [`GRACE`] later, stopped nothing it had started.
    Outlasted { heeded: Option<i32> },
    /// A stop was passed on to it, it hadn't ended [`GRACE`] later, and
    /// it was ended, having stopped nothing itself.
    Deaf,
    /// It couldn't be told to stop, by its time where it `outlasted`
    /// that and else by a stop sent to this process, or couldn't be
    /// ended [`GRACE`] after it was, as a program that runs as another
    /// account can't: it goes on, no longer waited for.
    Held { outlasted: bool },
    /// It started, and how it ended couldn't be read. It is kept apart
    /// from a program that couldn't start: read as that one, a run that
    /// happened was said as one that never did.
    Unread(io::Error),
}

/// How the wait for a program came to its end.
enum Wait {
    /// The program ended with nothing done to it but a stop passed on,
    /// where one was.
    Over,
    /// Its time passed, and it `ended` at the stop or was ended.
    Outlasted { ended: bool },
    /// It was ended, deaf to a stop passed on.
    Deaf,
    /// It couldn't be stopped, its time having passed where it
    /// `outlasted` that, and goes on.
    Held { outlasted: bool },
    /// Nothing could watch it, so it hasn't ended yet.
    Unwatched,
}

/// `command` started and waited for with no time named, each stop sent
/// to this process passed on to it meanwhile. It is never ended from
/// here, so it ends [`Ended::As`] itself or [`Ended::Stopped`], or is
/// [`Ended::Held`] where a stop couldn't be passed on.
///
/// A stop that can't be heard, as a kill is, still ends this process
/// alone and leaves the program running.
pub fn waited(command: &mut Command) -> io::Result<Ended> {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    alone(command, None, None)
}

/// `command` started and waited for `longest` at the most, each stop
/// sent to this process passed on to it meanwhile. Told to stop, by
/// its time or by such a stop, it has [`GRACE`] to end.
///
/// A stop that can't be heard, as a kill is, still ends this process
/// alone and leaves the program running.
pub fn within(command: &mut Command, longest: Duration) -> io::Result<Ended> {
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    alone(command, Some(longest), Some(GRACE))
}

/// `command` started and waited for by a caller that holds [`ONE`]:
/// `longest` at the most where one is given, and ended `grace` after it
/// was told to stop where one is given. The one error is of a program
/// that couldn't start.
fn alone(
    command: &mut Command,
    longest: Option<Duration>,
    grace: Option<Duration>,
) -> io::Result<Ended> {
    PASSED.store(0, Ordering::SeqCst);
    UNSENT.store(0, Ordering::SeqCst);
    let stood = heard();
    let ended = command.spawn().map(|mut child| {
        let process = i32::try_from(child.id()).unwrap_or(0);
        WAITED.store(process, Ordering::SeqCst);
        let early = EARLY.swap(0, Ordering::SeqCst);
        if early != 0 {
            pass_on(early);
        }
        let wait = watched(process, longest, grace);
        if matches!(wait, Wait::Unwatched) {
            // Still running, so its stops are still passed on while it
            // is waited for the one way left, with no time and no end
            // but its own.
            let status = child.wait();
            WAITED.store(0, Ordering::SeqCst);
            return status.map_or_else(Ended::Unread, ended_by_itself);
        }
        // Ended and not yet reaped, or never to be ended, its number is
        // still its own: from here no stop goes to it, whoever is given
        // the number next.
        WAITED.store(0, Ordering::SeqCst);
        if let Wait::Held { outlasted } = wait {
            return Ended::Held { outlasted };
        }
        let status = match child.wait() {
            Ok(status) => status,
            Err(error) => return Ended::Unread(error),
        };
        match wait {
            Wait::Over | Wait::Unwatched => ended_by_itself(status),
            // A program the stop itself ended did nothing about it.
            Wait::Outlasted { ended } => Ended::Outlasted {
                heeded: status.code().filter(|_| ended),
            },
            Wait::Deaf => Ended::Deaf,
            Wait::Held { outlasted } => Ended::Held { outlasted },
        }
    });
    unheard(&stood);
    // A stop that came once the program had ended is nobody's to pass
    // on: kept, it would go to the next program waited for.
    EARLY.store(0, Ordering::SeqCst);
    ended
}

/// How a program that ended with `status`, nothing done to it from
/// here, is said to have: stopped, where a stop was passed on to it.
fn ended_by_itself(status: ExitStatus) -> Ended {
    if PASSED.load(Ordering::SeqCst) == 0 {
        Ended::As(status)
    } else {
        Ended::Stopped(status)
    }
}

/// What a stop did before it was heard here, or nothing where it is
/// left as it was.
type Stood = Option<libc::sigaction>;

/// Has each stop passed on from here, and answers what each did before.
/// One this process was started to ignore is left ignored and never
/// caught, as a run begun under nohup asks: caught for a moment, a stop
/// landing then would be passed on and end the run it was begun to
/// outlive.
fn heard() -> [Stood; 3] {
    STOPS.map(|stop| {
        // SAFETY: a sigaction is whole when zeroed; each call reads or
        // writes only the structs it is handed, which outlive it; and
        // the handler only reads and stores atomics and calls kill.
        unsafe {
            let mut stood: libc::sigaction = std::mem::zeroed();
            if libc::sigaction(stop, ptr::null(), &raw mut stood) != 0
                || stood.sa_sigaction == libc::SIG_IGN
            {
                return None;
            }
            let mut passes: libc::sigaction = std::mem::zeroed();
            passes.sa_sigaction = pass_on as *const () as libc::sighandler_t;
            // A call the stop interrupts is made again, as `signal`
            // asks for one.
            passes.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&raw mut passes.sa_mask);
            (libc::sigaction(stop, &raw const passes, ptr::null_mut()) == 0).then_some(stood)
        }
    })
}

/// Puts each stop back to what it did before it was `heard`.
fn unheard(stood: &[Stood; 3]) {
    for (stop, stood) in STOPS.into_iter().zip(stood) {
        if let Some(stood) = stood {
            // SAFETY: `stood` is what sigaction answered for this stop.
            unsafe { libc::sigaction(stop, ptr::from_ref(stood), ptr::null_mut()) };
        }
    }
}

/// Waits for `process`, a child of this one, to end, its status left
/// for its own `wait`. Past `longest`, where one is given, it is told
/// to stop; and `grace` after it was told, by that or by a stop passed
/// on, it is ended, where one is given.
fn watched(process: i32, longest: Option<Duration>, grace: Option<Duration>) -> Wait {
    let (tell, told) = mpsc::channel();
    let watcher = std::thread::Builder::new().spawn(move || {
        over(process);
        // Nobody listens once the wait below has given up, which it
        // does only after the process has been ended or can't be.
        let _ = tell.send(());
    });
    if let Err(error) = watcher {
        // The program has started, and may have begun a run: ended for
        // this, it would be a run nobody stops, said as one that never
        // started.
        eprintln!(
            "nix-offload: nothing could be started to watch the program's time ({error}), so \
             it is waited for with none"
        );
        return Wait::Unwatched;
    }
    let began = Instant::now();
    // When it was told to stop, and whether by its time passing.
    let mut stopped: Option<(Instant, bool)> = None;
    loop {
        let next = match (stopped, longest, grace) {
            (Some((at, _)), _, Some(grace)) => grace.saturating_sub(at.elapsed()),
            (None, Some(longest), _) => longest.saturating_sub(began.elapsed()),
            _ => LOOK,
        };
        if told.recv_timeout(next.min(LOOK)).is_ok() {
            return match stopped {
                Some((_, true)) => Wait::Outlasted { ended: true },
                _ => Wait::Over,
            };
        }
        match (stopped, grace) {
            // Never told, it has nothing to heed, and whoever sent the
            // stop is owed an end: waited for all the same, this
            // process could be stopped by nothing but a kill.
            (None, _) if UNSENT.load(Ordering::SeqCst) != 0 => {
                return Wait::Held { outlasted: false };
            }
            (None, _) if PASSED.load(Ordering::SeqCst) != 0 => {
                stopped = Some((Instant::now(), false));
            }
            (None, _) if longest.is_some_and(|longest| began.elapsed() >= longest) => {
                if !sent(process, libc::SIGTERM) {
                    // Waited for its grace untold, one that then ended
                    // by itself was said as having put its run down.
                    return Wait::Held { outlasted: true };
                }
                stopped = Some((Instant::now(), true));
            }
            (Some((at, outlasted)), Some(grace)) if at.elapsed() >= grace => {
                if !sent(process, libc::SIGKILL) {
                    // Not this account's to end: waited for all the
                    // same, it would hold this process as a deaf one
                    // does.
                    return Wait::Held { outlasted };
                }
                let _ = told.recv();
                return if outlasted {
                    Wait::Outlasted { ended: false }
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
        if waited == 0 {
            if !goes_on(ended.si_code) {
                return;
            }
            std::thread::sleep(LOOK);
            continue;
        }
        // A stop passed on interrupts the wait, which is asked again;
        // any other failure means there's no such child to wait for.
        if io::Error::last_os_error().kind() != io::ErrorKind::Interrupted {
            return;
        }
    }
}

/// Whether a child whose wait answered with `code` goes on. The wait
/// asks only of a child that ended, but a kernel that answers for one
/// that was merely stopped would have it read as over, and its stops go
/// nowhere from then on, so such an answer is asked again. Any other is
/// an end: asked again unless it named one, a kernel that leaves the
/// code unsaid for a child that exited held the wait for ever, with
/// nothing said.
fn goes_on(code: libc::c_int) -> bool {
    [libc::CLD_STOPPED, libc::CLD_TRAPPED, libc::CLD_CONTINUED].contains(&code)
}

impl Ended {
    /// The program's status, for a caller that waits with no time named:
    /// none where it was told to stop and ended for it.
    pub const fn status(&self) -> Option<ExitStatus> {
        match self {
            Self::As(status) | Self::Stopped(status) => Some(*status),
            Self::Outlasted { .. } | Self::Deaf | Self::Held { .. } | Self::Unread(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::process::Stdio;
    use std::sync::atomic::AtomicBool;

    /// Whether no signal goes to a program, as none does to one that
    /// runs as another account. Set only under [`ONE`].
    pub(super) static NONE_GOES: AtomicBool = AtomicBool::new(false);

    /// Held by each case here while it waits for a program: the
    /// lender's cases stop this very process to see a stop heard, and a
    /// stop landing while a handler of these cases stood went to a
    /// program of theirs, or ended the whole run of tests.
    fn unstopped() -> impl Drop {
        crate::tests::unstopped()
    }

    /// A grace short enough to wait out in a test.
    const SHORT: Duration = Duration::from_millis(200);

    /// `sh` running `script`, deaf to a stop from the moment it starts,
    /// so no stop can reach it before it is.
    fn deaf_to_a_stop(script: &str) -> Command {
        let mut deaf = Command::new("sh");
        deaf.args(["-c", script]);
        // SAFETY: signal is safe between fork and exec, and what is
        // ignored there stays ignored in the program and what it runs.
        unsafe {
            deaf.pre_exec(|| {
                libc::signal(libc::SIGTERM, libc::SIG_IGN);
                Ok(())
            });
        }
        deaf
    }

    /// A program that goes on for a minute, deaf to a stop.
    fn deaf() -> Command {
        deaf_to_a_stop("exec sleep 60")
    }

    /// `command` waited for alone, `grace` given it, with a termination
    /// that came as its handler would have kept it: before the program
    /// had started, to be passed on the moment it has.
    fn stopped_at_once(command: &mut Command, grace: Option<Duration>) -> Ended {
        stopped_by(libc::SIGTERM, command, grace)
    }

    /// As [`stopped_at_once`], the stop being `stop`. The lock is held
    /// from the stop to the wait's end, so the stop goes to no other
    /// case's program.
    fn stopped_by(stop: libc::c_int, command: &mut Command, grace: Option<Duration>) -> Ended {
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        pass_on(stop);
        alone(command, None, grace).expect("the program starts")
    }

    /// What `stop` does now.
    fn does(stop: libc::c_int) -> libc::sighandler_t {
        // SAFETY: a sigaction is whole when zeroed, and with no new one
        // named the call only writes what stands into it.
        unsafe {
            let mut stands: libc::sigaction = std::mem::zeroed();
            libc::sigaction(stop, ptr::null(), &raw mut stands);
            stands.sa_sigaction
        }
    }

    /// A handler of the test's own, to tell from every other.
    extern "C" fn marked(_: libc::c_int) {}

    #[test]
    fn a_program_that_ends_in_its_time_ends_as_it_did() {
        let _unstopped = unstopped();
        let ended = within(
            Command::new("sh").args(["-c", "exit 3"]),
            Duration::from_secs(60),
        )
        .expect("the shell starts");
        assert!(
            matches!(&ended, Ended::As(status) if status.code() == Some(3)),
            "a shell that ended 3 was read as {ended:?}"
        );
        let ended = waited(Command::new("sh").args(["-c", "exit 4"])).expect("the shell starts");
        assert!(
            matches!(&ended, Ended::As(status) if status.code() == Some(4)),
            "a shell waited for with no time ended as {ended:?}"
        );
    }

    // Said as one that had stopped its run until 18 December: a program
    // the stop simply ends has done nothing about what it started.
    #[test]
    fn a_program_its_times_stop_simply_ends_isnt_read_as_heeding_it() {
        let _unstopped = unstopped();
        // Timed from under the lock: read before it, the time held what
        // this case stood behind the others for, and a busy host failed
        // it with the wait itself right.
        let one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let began = Instant::now();
        let ended = alone(
            Command::new("sleep").arg("60"),
            Some(Duration::from_millis(300)),
            Some(GRACE),
        )
        .expect("sleep starts");
        let took = began.elapsed();
        drop(one);
        assert!(
            matches!(ended, Ended::Outlasted { heeded: None }),
            "a sleep the stop ended was read as {ended:?}"
        );
        assert!(
            took < GRACE,
            "a program the stop ended was waited for past the grace of one deaf to it"
        );
    }

    #[test]
    fn a_program_that_ends_by_itself_at_its_times_stop_heeded_it() {
        let _unstopped = unstopped();
        // Long enough on a host this busy for the shell to reach its
        // trap: told before it, the stop ends it and it heeds nothing.
        let longest = test_pace::allowance(Duration::from_secs(1), test_pace::busyness());
        let ended = within(
            Command::new("sh").args(["-c", "trap 'kill $!; exit 7' TERM; sleep 60 & wait"]),
            longest,
        )
        .expect("the shell starts");
        assert!(
            matches!(ended, Ended::Outlasted { heeded: Some(7) }),
            "a shell that ended by itself when told to stop was read as {ended:?}"
        );
    }

    // Unproven until 18 December: every stand-in heeded its stop, so
    // the line that ends a deaf program could go and nothing failed,
    // though it is what keeps this process from waiting for ever.
    #[test]
    fn a_program_deaf_to_its_time_passing_is_ended_and_said_so() {
        let _unstopped = unstopped();
        let began = Instant::now();
        let ended = {
            let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
            alone(&mut deaf(), Some(SHORT), Some(SHORT)).expect("sleep starts")
        };
        assert!(
            matches!(ended, Ended::Outlasted { heeded: None }),
            "a program ended for not heeding its stop was read as {ended:?}"
        );
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "a deaf program was waited out, not ended"
        );
    }

    #[test]
    fn a_program_deaf_to_a_stop_passed_on_is_ended_after_its_grace() {
        let _unstopped = unstopped();
        let began = Instant::now();
        let ended = stopped_at_once(&mut deaf(), Some(SHORT));
        assert!(
            matches!(ended, Ended::Deaf),
            "a program deaf to a stop passed on was read as {ended:?}"
        );
        assert!(
            began.elapsed() < Duration::from_secs(30),
            "a deaf program held the wait, though a stop was passed on"
        );
    }

    // A stop that never went was counted as passed on, and the time's
    // as told: a program that then ended by itself was said as having
    // put its run down, of a stop it never heard.
    #[test]
    fn a_program_that_cant_be_told_to_stop_is_no_longer_waited_for() {
        let _unstopped = unstopped();
        let one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        // It goes on long past any wait a busy host makes of the time
        // below, and past this case, which can't end it either: so it
        // is given none of this process's streams to hold open.
        let mut ends_done = Command::new("sh");
        ends_done
            .args(["-c", "sleep 30; exit 0"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        NONE_GOES.store(true, Ordering::SeqCst);
        pass_on(libc::SIGTERM);
        let stopped = alone(&mut ends_done, None, Some(GRACE));
        let outlasted = alone(&mut ends_done, Some(SHORT), Some(GRACE));
        NONE_GOES.store(false, Ordering::SeqCst);
        drop(one);
        assert!(
            matches!(stopped, Ok(Ended::Held { outlasted: false })),
            "a program a stop couldn't be passed on to was read as {stopped:?}"
        );
        assert!(
            matches!(outlasted, Ok(Ended::Held { outlasted: true })),
            "a program its time's stop couldn't be sent to was read as {outlasted:?}"
        );
    }

    // With no grace given, as cargo typed for here is waited for, a
    // program that takes its time over a stop ends as it does, and what
    // it ends with is read as its word on the stop. That `waited` gives
    // none is its one line: a case that held it would wait out a
    // program deaf for longer than the ten seconds of a handed run.
    #[test]
    fn a_program_stopped_with_no_grace_given_ends_as_it_does() {
        let _unstopped = unstopped();
        let ended = stopped_at_once(&mut deaf_to_a_stop("sleep 1; exit 5"), None);
        assert!(
            matches!(&ended, Ended::Stopped(status) if status.code() == Some(5)),
            "a program that ignored a stop and ended by itself was read as {ended:?}"
        );
    }

    // Each stop goes on as the signal it was. Only the termination was
    // ever sent, so a hangup or an interrupt passed on as one, or not at
    // all, failed nothing, and an interrupt is the stop a person sends.
    #[test]
    fn a_program_that_heeds_a_stop_passed_on_ends_as_it_did() {
        let _unstopped = unstopped();
        for stop in STOPS {
            let mut sleep = Command::new("sleep");
            sleep.arg("60");
            // SAFETY: signal is safe between fork and exec. A run of
            // tests begun to ignore a stop would hand that on to the
            // program, which the stop then couldn't end.
            unsafe {
                sleep.pre_exec(move || {
                    libc::signal(stop, libc::SIG_DFL);
                    Ok(())
                });
            }
            let ended = stopped_by(stop, &mut sleep, Some(GRACE));
            assert!(
                matches!(&ended, Ended::Stopped(status) if status.signal() == Some(stop)),
                "a sleep sent signal {stop} was read as {ended:?}"
            );
        }
    }

    // Each stop is given a handler of the test's own first, under the
    // lock every wait takes: read against whatever stood, a wait before
    // this one that left its handler behind made the two readings equal.
    #[test]
    fn the_stops_are_heard_only_while_a_program_is_waited_for() {
        let _unstopped = unstopped();
        let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        let marked = marked as *const () as libc::sighandler_t;
        // SAFETY: the handler does nothing, and what stood is put back.
        let stood = STOPS.map(|stop| unsafe { libc::signal(stop, marked) });
        alone(Command::new("sh").args(["-c", "exit 0"]), None, None).expect("the shell starts");
        let after = STOPS.map(does);
        // Each of the three is passed on while it is heard. Read once
        // the hangup was ignored, as below, a hangup never heard at all
        // failed nothing.
        let hearing = heard();
        let passing = STOPS.map(does);
        unheard(&hearing);
        // An ignored stop is never caught, so it is ignored after too.
        // SAFETY: SIG_IGN is a disposition signal takes.
        unsafe { libc::signal(libc::SIGHUP, libc::SIG_IGN) };
        let ignoring = heard();
        let ignored = does(libc::SIGHUP);
        unheard(&ignoring);
        let still = does(libc::SIGHUP);
        for (stop, stood) in STOPS.into_iter().zip(stood) {
            // SAFETY: `stood` is what signal answered for this stop.
            unsafe { libc::signal(stop, stood) };
        }
        assert_eq!(
            after, [marked; 3],
            "a stop was left to be passed on with no program to pass it to"
        );
        assert_eq!(
            (ignored, still),
            (libc::SIG_IGN, libc::SIG_IGN),
            "a stop this process ignored was caught while a program was waited for, or after"
        );
        assert_eq!(
            passing, [pass_on as *const () as libc::sighandler_t; 3],
            "a stop wasn't passed on while a program was waited for"
        );
    }

    // Only a child that exited, was killed or dumped counted as ended,
    // and any other answer was asked again for ever: a kernel that
    // leaves the code unsaid held the wait with nothing said.
    #[test]
    fn only_a_child_stopped_traced_or_continued_is_waited_for_again() {
        for ended in [libc::CLD_EXITED, libc::CLD_KILLED, libc::CLD_DUMPED, 0] {
            assert!(
                !goes_on(ended),
                "a wait that answered {ended} was asked again"
            );
        }
        for stopped in [libc::CLD_STOPPED, libc::CLD_TRAPPED, libc::CLD_CONTINUED] {
            assert!(
                goes_on(stopped),
                "a child that goes on ({stopped}) was read as ended"
            );
        }
    }

    #[test]
    fn a_program_that_cant_start_says_so() {
        let _unstopped = unstopped();
        let failed = waited(&mut Command::new("/nowhere/at/all"));
        assert!(failed.is_err(), "a program that isn't there started");
    }
}
