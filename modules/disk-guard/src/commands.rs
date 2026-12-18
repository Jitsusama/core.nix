//! Commands the guard runs: producers' collections, podman's prunes and
//! predicates. None can hang it: a command runs without a shell or input,
//! in a process group of its own that a timeout kills whole, and its
//! output is read against the same deadline, capped, the rest drained so
//! it never blocks writing; or, for output too long to hold, handed on
//! a piece at a time as it comes. Its priority is the guard's own, from
//! its unit, which children inherit.

use std::ffi::OsString;
use std::io::{self, Read};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub struct Job {
    pub argv: Vec<OsString>,
    pub cwd: Option<PathBuf>,
    /// Added to the guard's own environment.
    pub env: Vec<(OsString, OsString)>,
    pub timeout: Duration,
    /// How much of each stream is kept.
    pub limit: usize,
    /// Whether it runs at idle priority, for the processor and the disk.
    pub idle: bool,
}

#[derive(Debug, Default)]
pub struct Output {
    /// Its exit code, or `None` when a signal ended it.
    pub status: Option<i32>,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
    /// Whether either stream ran past the limit.
    pub truncated: bool,
}

#[derive(Debug)]
pub enum Ran {
    Finished(Output),
    TimedOut,
    /// Asked to stop before it finished, by its caller or the guard's
    /// unit, and ended or killed.
    Stopped,
}

/// How often a command is looked at while its output is quiet.
const TICK: Duration = Duration::from_millis(50);

/// How long output is waited for once the command itself has exited, in
/// case something it started holds the streams open.
const GRACE: Duration = Duration::from_millis(200);

/// Puts the calling thread at idle priority for the processor and the
/// disk. Best effort: a command the kernel won't lower still runs, at the
/// guard's own priority, and its timeout bounds it either way. Done in the
/// child alone, since an account can't raise a thread back from idle.
#[cfg(target_os = "linux")]
pub fn idle() {
    const IOPRIO_WHO_PROCESS: libc::c_int = 1;
    const IOPRIO_CLASS_IDLE: libc::c_int = 3;
    const IOPRIO_CLASS_SHIFT: libc::c_int = 13;
    let param = libc::sched_param { sched_priority: 0 };
    // SAFETY: both act on the calling thread alone, with valid arguments.
    unsafe {
        libc::sched_setscheduler(0, libc::SCHED_IDLE, &raw const param);
        libc::syscall(
            libc::SYS_ioprio_set,
            IOPRIO_WHO_PROCESS,
            0,
            IOPRIO_CLASS_IDLE << IOPRIO_CLASS_SHIFT,
        );
    }
}

/// Whether the calling thread is at idle priority for the processor, as
/// `idle` leaves one.
#[cfg(target_os = "linux")]
#[must_use]
pub fn at_idle() -> bool {
    // SAFETY: it reads the calling thread's own policy and nothing else.
    let policy = unsafe { libc::sched_getscheduler(0) };
    policy & !libc::SCHED_RESET_ON_FORK == libc::SCHED_IDLE
}

/// Puts the calling process in the background band, where macOS throttles
/// both its processor and its disk, best effort as on Linux.
#[cfg(target_os = "macos")]
fn idle() {
    // SAFETY: it acts on the calling process alone, with valid arguments.
    unsafe {
        libc::setpriority(libc::PRIO_DARWIN_PROCESS, 0, libc::PRIO_DARWIN_BG);
    }
}

/// Puts the calling thread in the background band, and no other of
/// the process's: what a thread of the guard's own that reads a disk
/// whole lowers itself by, where `idle` lowers a command the guard is
/// about to become.
#[cfg(target_os = "macos")]
pub fn idle_thread() {
    // SAFETY: it acts on the calling thread alone, with valid arguments.
    unsafe {
        libc::setpriority(libc::PRIO_DARWIN_THREAD, 0, libc::PRIO_DARWIN_BG);
    }
}

/// Whether a stop signal has come and waits, blocked, for the guard to take
/// it between steps. systemd sends a unit's stop signal once, so a command
/// started after it would run unasked until systemd kills the whole unit,
/// as it did when a stop's SIGTERM ended one nix and the pass started the
/// next. A pacer asks too, so a pass stops resting once a stop waits.
#[must_use]
pub fn stop_waiting() -> bool {
    // SAFETY: waiting is a valid sigset_t, filled by sigpending before it's
    // read.
    unsafe {
        let mut waiting = std::mem::zeroed::<libc::sigset_t>();
        if libc::sigpending(&raw mut waiting) != 0 {
            return false;
        }
        [libc::SIGTERM, libc::SIGINT, libc::SIGHUP]
            .iter()
            .any(|&signal| libc::sigismember(&raw const waiting, signal) == 1)
    }
}

/// Holds SIGTERM from the calling thread, and from every thread it
/// starts after, so that a command told to end is ended by nothing
/// before it has kept what it was doing: it asks `end_waiting` whether
/// it was. What it is not held from ends it as before, as a hand's
/// interrupt does.
///
/// # Errors
///
/// Where the signal can't be held.
pub fn hold_end() -> io::Result<()> {
    // SAFETY: a set made on the stack, filled, and then only read.
    unsafe {
        let mut held = std::mem::zeroed::<libc::sigset_t>();
        libc::sigemptyset(&raw mut held);
        libc::sigaddset(&raw mut held, libc::SIGTERM);
        match libc::pthread_sigmask(libc::SIG_BLOCK, &raw const held, std::ptr::null_mut()) {
            0 => Ok(()),
            refused => Err(io::Error::from_raw_os_error(refused)),
        }
    }
}

/// Whether a SIGTERM has come and waits, held by `hold_end`.
#[must_use]
pub fn end_waiting() -> bool {
    // SAFETY: waiting is a valid sigset_t, filled by sigpending before it's
    // read.
    unsafe {
        let mut waiting = std::mem::zeroed::<libc::sigset_t>();
        libc::sigpending(&raw mut waiting) == 0
            && libc::sigismember(&raw const waiting, libc::SIGTERM) == 1
    }
}

/// Lets the command take every signal. The guard blocks its stop signals in
/// each of its threads so it stops between steps, and a child keeps the mask
/// it's forked with, which left what a step waited on deaf to the SIGTERM
/// systemd once sent the whole unit, until its stop timeout killed both.
fn answer_stops() {
    // SAFETY: an empty set made on the stack, then sigprocmask, which is
    // async-signal-safe.
    unsafe {
        let mut none = std::mem::zeroed::<libc::sigset_t>();
        libc::sigemptyset(&raw mut none);
        libc::sigprocmask(libc::SIG_SETMASK, &raw const none, std::ptr::null_mut());
    }
}

/// Runs `job` as `run` does, until `stop` is set: then its group is asked
/// to end, and killed if it hasn't within `grace`.
pub fn stoppable(job: &Job, stop: &AtomicBool, grace: Duration) -> io::Result<Ran> {
    running(job, Some((stop, grace)), &[])
}

pub fn run(job: &Job) -> io::Result<Ran> {
    running(job, None, &[])
}

/// What takes a command's standard output a piece at a time, in the
/// order it came.
pub type Sink<'a> = &'a mut dyn FnMut(&[u8]) -> io::Result<()>;

/// Runs `job` as `run` does, handing what it prints to `sink` as it
/// comes in place of keeping it: for a listing too long to hold, which
/// the job's limit doesn't bound. Its error stream is kept as `run`
/// keeps it. A sink that fails ends the command, and its failure is
/// what this gives. As `stoppable` does, it ends once `stop` is set.
pub fn streamed(job: &Job, stop: &AtomicBool, grace: Duration, sink: Sink) -> io::Result<Ran> {
    spawned(job, Some((stop, grace)), &[], Some(sink))
}

/// Runs `job` as `run` does, with `input` on its standard input, for what
/// is too long for a command line; no input reads as none at all, as
/// `run` gives.
pub fn fed(job: &Job, input: &[u8]) -> io::Result<Ran> {
    running(job, None, input)
}

/// Writes `input` to `child`'s standard input apart, so a command that
/// answers before it has read it all still has its answers read; one that
/// exits without reading it all says why in what it prints and its status,
/// so a write it broke off has nothing more to say. A machine that can't
/// make the thread ends the command rather than the guard, as a loaded one
/// at its task limit can't.
fn feed(child: &mut Child, input: &[u8]) -> io::Result<()> {
    let Some(mut stdin) = child.stdin.take() else {
        return Ok(());
    };
    let input = input.to_vec();
    let writing = std::thread::Builder::new().spawn(move || {
        let _ = io::Write::write_all(&mut stdin, &input);
    });
    if let Err(error) = writing {
        signal(child, libc::SIGKILL);
        child.wait()?;
        return Err(error);
    }
    Ok(())
}

fn running(job: &Job, stop: Option<(&AtomicBool, Duration)>, input: &[u8]) -> io::Result<Ran> {
    spawned(job, stop, input, None)
}

fn spawned(
    job: &Job,
    stop: Option<(&AtomicBool, Duration)>,
    input: &[u8],
    sink: Option<Sink>,
) -> io::Result<Ran> {
    let Some((program, args)) = job.argv.split_first() else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "no program"));
    };
    if stop_waiting() {
        return Err(io::Error::new(io::ErrorKind::Interrupted, "stopping"));
    }
    let mut command = Command::new(program);
    command
        .args(args)
        .envs(job.env.iter().map(|(name, value)| (name, value)))
        .stdin(if input.is_empty() {
            Stdio::null()
        } else {
            Stdio::piped()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .process_group(0);
    if let Some(cwd) = &job.cwd {
        command.current_dir(cwd);
    }
    let idling = job.idle;
    // SAFETY: between fork and exec, only system calls that are safe in a
    // forked child, touching nothing of the parent's.
    unsafe {
        command.pre_exec(move || {
            answer_stops();
            if idling {
                idle();
            }
            Ok(())
        });
    }
    let mut child = command.spawn()?;
    feed(&mut child, input)?;
    let deadline = Instant::now() + job.timeout;
    let printed = child.stdout.take();
    let erred = child.stderr.take();
    let mut streams = [
        Stream::new(printed.map(|out| Box::new(out) as Box<dyn ReadFd>), sink)?,
        Stream::new(erred.map(|err| Box::new(err) as Box<dyn ReadFd>), None)?,
    ];
    let mut exited = None;
    let mut truncated = false;
    // When it was asked to end, and so must have by.
    let mut ending: Option<Instant> = None;
    loop {
        let now = Instant::now();
        if exited.is_none()
            && let Some(status) = child.try_wait()?
        {
            exited = Some((status, now));
        }
        // A stop the unit was sent ends what's running at once, by SIGKILL:
        // Nix aborts on SIGTERM in the middle of a delete, dumping core,
        // and dies no less, while a kill leaves the store as safe and the
        // journal clean. The unit sends its stop to the guard alone, so it's
        // the guard's to end its commands.
        if exited.is_none() && stop_waiting() {
            signal(&child, libc::SIGKILL);
            child.wait()?;
            return Ok(Ran::Stopped);
        }
        if let Some((stop, grace)) = stop {
            match (ending, exited) {
                (None, None) if stop.load(Ordering::Relaxed) => {
                    signal(&child, libc::SIGTERM);
                    // From the ask itself: `now` was read before the
                    // flag, so a grace counted from it ended that much
                    // short of the one whoever set the flag was promised.
                    ending = Some(Instant::now() + grace);
                }
                (Some(by), None) if now >= by => {
                    kill(child)?;
                    return Ok(Ran::Stopped);
                }
                // Whatever it said on the way out, it didn't finish.
                (Some(_), Some(_)) => return Ok(Ran::Stopped),
                _ => {}
            }
        }
        let open = streams.iter().any(|stream| stream.reader.is_some());
        match exited {
            Some((status, _)) if !open => {
                return Ok(Ran::Finished(finish(status, streams, truncated)));
            }
            Some((status, at)) if now >= at + GRACE => {
                return Ok(Ran::Finished(finish(status, streams, truncated)));
            }
            _ if now >= deadline => return kill(child),
            _ => {}
        }
        let wait = TICK.min(deadline.saturating_duration_since(now));
        wait_readable(&streams, wait)?;
        for stream in &mut streams {
            match stream.drain(job.limit) {
                Ok(dropped) => truncated |= dropped,
                // A sink that failed, or a stream that won't read: what
                // the command still has to say goes nowhere, so it ends.
                Err(error) => {
                    signal(&child, libc::SIGKILL);
                    child.wait()?;
                    return Err(error);
                }
            }
        }
    }
}

fn finish(status: std::process::ExitStatus, streams: [Stream<'_>; 2], truncated: bool) -> Output {
    let [stdout, stderr] = streams;
    Output {
        status: status.code(),
        stdout: stdout.kept,
        stderr: stderr.kept,
        truncated,
    }
}

fn kill(mut child: Child) -> io::Result<Ran> {
    signal(&child, libc::SIGKILL);
    child.wait()?;
    Ok(Ran::TimedOut)
}

/// Signals the child's whole group, which is its pid; whatever it started
/// is in it unless it left on purpose.
fn signal(child: &Child, signal: libc::c_int) {
    // SAFETY: a plain system call; the group is the child's own.
    unsafe { libc::kill(-(child.id() as libc::pid_t), signal) };
}

trait ReadFd: Read + AsRawFd {}
impl<T: Read + AsRawFd> ReadFd for T {}

/// How many pieces of a stream are read before its command's stop and
/// deadline are looked at again: a mebibyte, at 64 KiB a piece.
const PIECES: usize = 16;

struct Stream<'a> {
    reader: Option<Box<dyn ReadFd>>,
    kept: Vec<u8>,
    /// What takes each piece read in place of its being kept.
    sink: Option<Sink<'a>>,
}

impl<'a> Stream<'a> {
    fn new(reader: Option<Box<dyn ReadFd>>, sink: Option<Sink<'a>>) -> io::Result<Stream<'a>> {
        if let Some(reader) = &reader {
            let fd = reader.as_raw_fd();
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
            if flags < 0 || unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0
            {
                return Err(io::Error::last_os_error());
            }
        }
        Ok(Stream {
            reader,
            kept: Vec::new(),
            sink,
        })
    }

    /// Reads what is waiting, keeping up to `limit`: true if some had
    /// to be dropped. With a sink, each piece goes to it and none is
    /// kept or dropped. At most [`PIECES`] a call, so a command that
    /// writes as fast as it is read, as one whose sink is slow, never
    /// keeps its runner from its stop and its deadline.
    fn drain(&mut self, limit: usize) -> io::Result<bool> {
        let Some(reader) = &mut self.reader else {
            return Ok(false);
        };
        let mut dropped = false;
        let mut buffer = vec![0; 64 << 10];
        for _ in 0..PIECES {
            match reader.read(&mut buffer) {
                Ok(0) => {
                    self.reader = None;
                    return Ok(dropped);
                }
                Ok(read) => {
                    if let Some(sink) = &mut self.sink {
                        sink(&buffer[..read])?;
                    } else {
                        let room = limit.saturating_sub(self.kept.len()).min(read);
                        self.kept.extend_from_slice(&buffer[..room]);
                        dropped |= room < read;
                    }
                }
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(dropped),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
        Ok(dropped)
    }
}

fn wait_readable(streams: &[Stream<'_>], wait: Duration) -> io::Result<()> {
    let mut fds: Vec<libc::pollfd> = streams
        .iter()
        .filter_map(|stream| stream.reader.as_ref())
        .map(|reader| libc::pollfd {
            fd: reader.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        })
        .collect();
    if fds.is_empty() {
        std::thread::sleep(wait);
        return Ok(());
    }
    let millis = i32::try_from(wait.as_millis()).unwrap_or(i32::MAX);
    let count = libc::nfds_t::try_from(fds.len()).map_err(io::Error::other)?;
    if unsafe { libc::poll(fds.as_mut_ptr(), count, millis) } < 0 {
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
    Ok(())
}
