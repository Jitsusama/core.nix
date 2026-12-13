//! The pseudo-terminal a join runs on, read so that its hanging up never
//! costs what it said last. The screen's thread reads the join's words
//! and draws them once the screen is free; while the window is using the
//! screen it reads on, and if that next read fails, as it does on Linux
//! once the join has gone, it drops what it had read and not yet drawn.
//! A join that fails says why and ends at once, just as the window opens
//! and draws, so those words were the ones most often lost. Here a
//! hang-up reads as nothing more to read for now: the thread keeps what
//! it holds until the screen is free, and hears of the join's end as it
//! always did, from the join's own exit.
//!
//! The program a join runs is hung up on and seen to its end by the
//! screen's thread once the join is let go, which waits on nothing
//! of the window's. A portal that begins again in its own place
//! (again.rs) lets its joins go and is another program a moment
//! later, with that thread gone before it had seen the program end:
//! the program ended with nobody left who knew of it, and stayed in
//! the system's list of programs as one ended and unseen for as
//! long as the window lived, one more at each time it began again.
//! So each join's program is listed here until its thread has seen
//! it end, and a portal about to give its place away sees the ones
//! still listed end itself, for a moment and no longer ([`left`]).

use std::fs::File;
use std::io::{self, Read};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use alacritty_terminal::event::{OnResize, WindowSize};
use alacritty_terminal::tty::{ChildEvent, EventedPty, EventedReadWrite, Pty};
use polling::{Event, PollMode, Poller};

/// The error a read gives once the other end of a pseudo-terminal has
/// hung up: EIO, which is 5 on Linux and on a Mac alike.
const HUNG_UP: i32 = 5;

/// The join's end of the pseudo-terminal, read without a hang-up being
/// an error.
pub struct Unhurried(File);

impl Read for Unhurried {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self.0.read(buffer) {
            Err(gone) if gone.raw_os_error() == Some(HUNG_UP) => {
                Err(io::ErrorKind::WouldBlock.into())
            }
            read => read,
        }
    }
}

/// A pseudo-terminal whose reads outlast its join.
pub struct Patient {
    /// Dropped first, which hangs up on its program and sees it end.
    pty: Pty,
    reader: Unhurried,
    /// Dropped after it, so the program is listed until then.
    _listed: Listed,
}

/// The programs that joins of this portal run and no thread of
/// theirs has seen end yet, each by the number the system knows it
/// by.
static RUNNING: Mutex<Vec<u32>> = Mutex::new(Vec::new());

/// How long apart a program let go is looked at for its end.
const APART: Duration = Duration::from_millis(5);

/// One program's place in that list, for as long as this is kept.
struct Listed(u32);

impl Listed {
    fn new(program: u32) -> Self {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        running.push(program);
        Self(program)
    }
}

impl Drop for Listed {
    fn drop(&mut self) {
        let mut running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
        running.retain(|program| *program != self.0);
    }
}

/// Sees the programs of the joins let go end, for no longer than
/// `within`: for a portal about to give its place to another
/// program, after which nothing here would see them end. A program
/// that takes longer over a hang-up than that is left as it was
/// before, unseen.
pub fn left(within: Duration) {
    let running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
    let running = running.clone();
    seen_to_end(&running, within);
}

/// Looks at each of `programs` until it has ended or `within` has
/// passed, and gives how many run still. One a thread saw end first
/// is as one seen to end here.
fn seen_to_end(programs: &[u32], within: Duration) -> usize {
    let until = Instant::now() + within;
    let known = |program: &u32| libc::pid_t::try_from(*program).ok();
    let mut running: Vec<libc::pid_t> = programs.iter().filter_map(known).collect();
    loop {
        running.retain(|program| {
            // SAFETY: it is given no place to write to, and asks only
            // of a program this one started, by its number.
            let ended = unsafe { libc::waitpid(*program, std::ptr::null_mut(), libc::WNOHANG) };
            // Nought is the system's word for one that runs still.
            ended == 0
        });
        if running.is_empty() || Instant::now() >= until {
            return running.len();
        }
        thread::sleep(APART);
    }
}

impl Patient {
    /// Wraps a pseudo-terminal, reading it through a second handle on
    /// the same open file.
    ///
    /// # Errors
    ///
    /// The handle couldn't be made.
    pub fn new(pty: Pty) -> io::Result<Self> {
        let reader = Unhurried(pty.file().try_clone()?);
        let listed = Listed::new(pty.child().id());
        Ok(Self {
            pty,
            reader,
            _listed: listed,
        })
    }
}

impl EventedReadWrite for Patient {
    type Reader = Unhurried;
    type Writer = File;

    unsafe fn register(
        &mut self,
        poll: &Arc<Poller>,
        interest: Event,
        mode: PollMode,
    ) -> io::Result<()> {
        // SAFETY: what's registered is the pseudo-terminal's own, which
        // this holds for as long as the loop that registers it holds
        // this, as the caller promises of this.
        unsafe { self.pty.register(poll, interest, mode) }
    }

    fn reregister(
        &mut self,
        poll: &Arc<Poller>,
        interest: Event,
        mode: PollMode,
    ) -> io::Result<()> {
        self.pty.reregister(poll, interest, mode)
    }

    fn deregister(&mut self, poll: &Arc<Poller>) -> io::Result<()> {
        self.pty.deregister(poll)
    }

    fn reader(&mut self) -> &mut Unhurried {
        &mut self.reader
    }

    fn writer(&mut self) -> &mut File {
        self.pty.writer()
    }
}

impl EventedPty for Patient {
    fn next_child_event(&mut self) -> Option<ChildEvent> {
        self.pty.next_child_event()
    }
}

impl OnResize for Patient {
    fn on_resize(&mut self, size: WindowSize) {
        self.pty.on_resize(size);
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// A shell that does as `said`, started and left unwaited for.
    fn shell(said: &str) -> std::process::Child {
        let started = Command::new("sh").args(["-c", said]).spawn();
        started.expect("the system's shell runs")
    }

    #[test]
    fn a_program_let_go_is_seen_to_end_and_one_that_runs_on_is_left_at_the_bound() {
        // Long enough for a shell to start and end on a busy host;
        // the look ends as soon as it has.
        let patient = Duration::from_secs(30);
        let mut ended = shell("exit 0");
        assert_eq!(seen_to_end(&[ended.id()], patient), 0, "one that ended");
        // Seen to its end already, it is nobody's to wait for again.
        let again = ended.try_wait();
        assert!(again.is_err(), "it wasn't seen to end here: {again:?}");
        // One that runs on is looked at for the bound and then left.
        let brief = Duration::from_millis(50);
        let mut runs = shell("exec sleep 600");
        let began = Instant::now();
        assert_eq!(seen_to_end(&[runs.id()], brief), 1, "one that runs on");
        assert!(
            began.elapsed() >= brief,
            "it wasn't looked at for the bound"
        );
        runs.kill().expect("it runs still, to be ended");
        let went = runs.wait();
        assert!(went.is_ok(), "one left running was seen to end: {went:?}");
    }

    #[test]
    fn a_join_s_program_is_listed_until_what_listed_it_is_let_go() {
        let listed = |program: u32| {
            let running = RUNNING.lock().unwrap_or_else(PoisonError::into_inner);
            running.contains(&program)
        };
        // No program of this number is run: the list is all it reads.
        let program = u32::MAX - 7;
        let kept = Listed::new(program);
        assert!(listed(program), "a join's program isn't listed");
        drop(kept);
        assert!(!listed(program), "it stays listed once its join is gone");
    }
}
