//! Running the daemons: one per scope, stepping until told to stop, and
//! the system daemon answering over its socket for the processes a user
//! daemon can't read, and hearing user daemons that drive its passes.

#[cfg(target_os = "linux")]
use crate::anchor::Dir;
use crate::daemon::{Guard, Hearing, Senses};
use crate::moments::{Power, Powers};
use crate::notices::Change;
use crate::socket::{self, Reply, Request, Responder, Server};
use crate::vouch;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::Duration;

/// The processes an asker named, or every one when it named none.
fn read(proc: &Path, pids: &[u32]) -> io::Result<Vec<crate::activity::Process>> {
    if pids.is_empty() {
        crate::sys::processes(proc)
    } else {
        crate::sys::named(proc, pids)
    }
}

/// Takes the lock that keeps one daemon to a state directory, or None
/// while another daemon holds it. It's held as long as the file is open,
/// and the kernel lets it go when the daemon dies however it dies.
pub fn hold(state: &Path) -> io::Result<Option<File>> {
    let file = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(state.join("lock"))?;
    match rustix::fs::flock(&file, rustix::fs::FlockOperation::NonBlockingLockExclusive) {
        Ok(()) => Ok(Some(file)),
        Err(rustix::io::Errno::WOULDBLOCK) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// Answers on `socket`, from a thread of its own, each account asking each
/// kind of request at most once `every`: which processes read from `proc`
/// touch what the asker owns; which of the filesystems a user daemon
/// watches hold the store, on device `store`, noting that it spoke for
/// them; and a collect there, handed to the guard through what it hears.
pub fn answering(
    socket: &Path,
    proc: &Path,
    every: Duration,
    store: Option<u64>,
) -> io::Result<Hearing> {
    let mut server = Server::bind(socket, every)?;
    let proc: PathBuf = proc.to_owned();
    let spoken = Arc::new(Mutex::new(HashMap::new()));
    let (passing, collects) = mpsc::channel();
    let hearing = Hearing {
        spoken: Arc::clone(&spoken),
        collects,
    };
    let device = |path: &Path| crate::pool::pool(path).ok();
    std::thread::Builder::new()
        .name("answering".to_owned())
        .spawn(move || {
            loop {
                let answered = server.serve(&mut |uid, request, responder| {
                    let reply = match request {
                        Request::Processes { roots, pids, raw } => match read(&proc, &pids) {
                            Ok(processes) => {
                                let answer = vouch::answer(&processes, &roots, |path| {
                                    vouch::reached_by(path, uid)
                                });
                                // An asker from before would read the path
                                // as naming nothing, and the process as
                                // touching none of its files.
                                if raw || answer.plain() {
                                    Reply::Answer(answer)
                                } else {
                                    Reply::Error(crate::socket::UNREAD_FORM.to_owned())
                                }
                            }
                            Err(error) => Reply::Error(error.to_string()),
                        },
                        Request::Watching { paths } => {
                            let held: Vec<PathBuf> = paths
                                .into_iter()
                                .filter(|path| store.is_some() && device(path) == store)
                                .collect();
                            if let (Some(store), false) = (store, held.is_empty()) {
                                let mut spoken =
                                    spoken.lock().unwrap_or_else(PoisonError::into_inner);
                                spoken.insert(store, std::time::Instant::now());
                            }
                            Reply::Collects(held)
                        }
                        Request::Footprint { paths } => {
                            let walk = move || Reply::Footprints(footprints(&paths, uid));
                            return apart(&WALKING, socket::WALKING, "footprint", responder, walk);
                        }
                        Request::Leftovers { path } => {
                            let asker = responder.asker();
                            if asker.is_some_and(|pid| in_the_guards_unit(&proc, pid, uid)) {
                                let empty = move || handed_over(&path, uid);
                                return apart(
                                    &EMPTYING,
                                    socket::EMPTYING,
                                    "leftovers",
                                    responder,
                                    empty,
                                );
                            }
                            say!("{}", refusal(uid, &path, asker));
                            Reply::Error(socket::NOT_THE_GUARD.to_owned())
                        }
                        Request::Collect { path, band } => {
                            if store.is_none() || device(&path) != store {
                                Reply::Error(format!(
                                    "no garbage is collected on {}",
                                    crate::quoted(&path)
                                ))
                            } else {
                                // Answered by the guard once its pass ends.
                                if let Err(mpsc::SendError((_, _, responder))) =
                                    passing.send((path, band, responder))
                                {
                                    responder
                                        .send(&Reply::Error("the guard has stopped".to_owned()));
                                }
                                return;
                            }
                        }
                    };
                    responder.send(&reply);
                });
                if let Err(error) = answered {
                    // Out of descriptors, most likely; a moment may free one.
                    say!("disk-guard: answering: {error}");
                    std::thread::sleep(Duration::from_millis(500));
                }
            }
        })?;
    Ok(hearing)
}

/// Whether a footprint is being walked.
static WALKING: AtomicBool = AtomicBool::new(false);

/// Whether an account's leftovers are being emptied.
static EMPTYING: AtomicBool = AtomicBool::new(false);

/// Answers an ask from a thread of its own, since a walk can take seconds
/// and mustn't hold up what others ask meanwhile, and one of its kind at a
/// time, so asking often can't pile them up: one asked while `busy` hears
/// `refusal`. It works at idle priority, as the account's sizing does, so
/// it never slows what the person or a build does. A Mac's only way lowers
/// the whole daemon, so there it runs as it is.
fn apart(
    busy: &'static AtomicBool,
    refusal: &str,
    name: &str,
    responder: Responder,
    work: impl FnOnce() -> Reply + Send + 'static,
) {
    if busy.swap(true, Ordering::AcqRel) {
        return responder.send(&Reply::Error(refusal.to_owned()));
    }
    let working = std::thread::Builder::new()
        .name(name.to_owned())
        .spawn(move || {
            #[cfg(target_os = "linux")]
            crate::commands::idle();
            let reply = work();
            busy.store(false, Ordering::Release);
            responder.send(&reply);
        });
    if let Err(error) = working {
        busy.store(false, Ordering::Release);
        say!("disk-guard: {name}: {error}");
    }
}

/// The unit an account's guard runs as under its own manager, as home.nix
/// names it.
const GUARD_UNIT: &str = "disk-guard.service";

/// Whether a process whose control groups read `cgroup`, as /proc says
/// them, runs in the guard's own unit under the manager of the account
/// `uid`. Only that guard moved a trash aside, so only it is heard
/// handing one over: the socket is open to every process of the account,
/// one run fenced among them, which root's reach would let past its
/// fence. An account's own unfenced process can still put itself in such
/// a group, and gains by it nothing it couldn't do by renaming.
pub fn guards(cgroup: &str, uid: u32) -> bool {
    let manager = format!("user@{uid}.service");
    cgroup
        .lines()
        .filter_map(|line| line.strip_prefix("0::"))
        .any(|path| {
            let mut parts = path.split('/');
            parts.next_back() == Some(GUARD_UNIT) && parts.any(|part| part == manager)
        })
}

/// Whether the process `pid`, read from `proc`, is the guard of the
/// account `uid`.
fn in_the_guards_unit(proc: &Path, pid: u32, uid: u32) -> bool {
    // One gone since it asked, or whose groups can't be read, is taken
    // for no guard, and its hand-over refused.
    std::fs::read_to_string(proc.join(pid.to_string()).join("cgroup"))
        .is_ok_and(|cgroup| guards(&cgroup, uid))
}

/// What's said of a hand-over refused to the process `asker` of the
/// account `uid`. The folder is named as its asker wrote it, any process
/// of the account, so it's said quoted, a line break in it escaped: one
/// said bare would write a line of its own, reading as the guard's.
pub fn refusal(uid: u32, folder: &Path, asker: Option<u32>) -> String {
    let asker = asker.map_or_else(
        || "a process the kernel didn't name".to_owned(),
        |pid| format!("process {pid}"),
    );
    let folder = crate::quoted(folder);
    format!("disk-guard: account {uid}'s hand-over of {folder} is refused: {asker} isn't its guard")
}

/// Empties what the guard of the account `uid` handed over in `folder`,
/// and says in the journal what came of it: root removed files on an
/// account's word, and nothing else would tell who asked or for what.
/// The folder is said quoted, as a refusal says it.
fn handed_over(folder: &Path, uid: u32) -> Reply {
    let began = std::time::Instant::now();
    let emptied = leftovers(folder, uid);
    let folder = crate::quoted(folder);
    match emptied {
        Ok(trashes) => {
            say!(
                "disk-guard: emptied {trashes} of the trashes account {uid}'s guard handed \
                 over in {folder}, in {:.1} s",
                began.elapsed().as_secs_f64()
            );
            Reply::Emptied
        }
        Err(error) => {
            say!(
                "disk-guard: emptying what account {uid}'s guard handed over in {folder}: {error}"
            );
            Reply::Error(error.to_string())
        }
    }
}

/// Empties, as root, every trash a pass of the account `uid` left in
/// `folder` for what it holds that only root may remove, and says how
/// many it emptied. The folder has
/// to be the account's own, by a path with no link on it: what lies in a
/// folder is its owner's to move or rename already, so root removes
/// nothing its asker couldn't have put out of reach. Emptying follows no
/// link and goes through no mount; a subvolume lying in a trash goes with
/// it unless it's a read-only snapshot, where the emptying ends. Each
/// trash is tried, so one root can't empty keeps none of the others, and
/// the first failure is what's said.
#[cfg(target_os = "linux")]
pub fn leftovers(folder: &Path, uid: u32) -> io::Result<usize> {
    let dir = Dir::open_unlinked(folder)?;
    if dir.owner()? != uid {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "not the asker's own folder",
        ));
    }
    let mut emptied = 0;
    let mut failed = None;
    for trash in dir.leftovers()? {
        match trash.empty() {
            Ok(()) => emptied += 1,
            Err(error) => {
                failed.get_or_insert(error);
            }
        }
    }
    failed.map_or(Ok(emptied), Err)
}

/// A Mac's open can't refuse a link on the way to a folder, so there
/// nothing is emptied on an account's word.
#[cfg(not(target_os = "linux"))]
pub fn leftovers(_folder: &Path, _uid: u32) -> io::Result<usize> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

/// What the files under each of `paths` take on the disk, for the account
/// `uid`: each path is resolved first, so a link the account made can't
/// lead the walk to what isn't theirs, and the walk never follows one.
pub fn footprints(paths: &[PathBuf], uid: u32) -> Vec<Option<u64>> {
    paths
        .iter()
        .map(|path| {
            let path = std::fs::canonicalize(path).ok()?;
            if !vouch::reached_by(&path, uid) {
                return None;
            }
            crate::footprint::footprint(&path)
        })
        .collect()
}

/// Why the desktop last refused a notice, or the power last couldn't
/// be read, so a refusal said once isn't said again on every pass: a
/// session with no notification server would otherwise fill its
/// journal with it.
#[derive(Debug, Default)]
pub struct Unheard {
    last: Option<String>,
}

impl Unheard {
    /// What to say of how the desktop took a notice, or of how a
    /// reading went, if anything.
    pub fn said(&mut self, told: Result<(), String>) -> Option<String> {
        let why = told.err();
        let changed = why != self.last;
        self.last.clone_from(&why);
        why.filter(|_| changed)
    }
}

/// Steps `guard` until `wait`, given how long to wait, says to stop:
/// as long as `every` says after each step (`crate::stepping`). A
/// step that fails is told of on `err` and the next goes on, since what
/// failed (a filesystem gone, a full disk refusing the status file) may
/// not fail next time, and a guard that stopped would guard nothing.
pub fn steps(
    guard: &mut Guard,
    mut every: impl crate::stepping::Waits,
    mut wait: impl FnMut(Duration) -> bool,
    desk: &mut dyn Desk,
    err: &mut dyn Write,
) {
    let mut unheard = Unheard::default();
    // A notice the desktop didn't take, told again each step until it
    // does or a newer one replaces it, a writer still frozen told
    // before the newer: the guard starts in the same second
    // as the notification server at a boot or a switch, and a notice lost
    // then was never told.
    let mut untold: Option<crate::notices::Change> = None;
    // The status the desktop was last told by. A step that fails has
    // moved the guard all the same, and one taken afresh at the next
    // step held that move already: a disk a failed step measured with
    // room again kept its notice of being full for good.
    let mut told_by: Option<crate::daemon::Status> = None;
    // What the last look took of the power, and why it last couldn't
    // be read, said once as a refused notice is.
    let (mut powers, mut unread) = (Powers::default(), Unheard::default());
    loop {
        let stepped = crate::sys::tick().and_then(|tick| {
            let before = told_by.get_or_insert_with(|| guard.status(tick.wall));
            for summary in desk.heed() {
                let _ = writeln!(
                    err,
                    "disk-guard: the notice \"{summary}\" was put away on the desktop: it \
                     isn't shown again until there is something else to tell"
                );
            }
            let read = desk.power();
            if let Some(why) = unread.said(read.as_ref().map(|_| ()).map_err(Clone::clone)) {
                let _ = writeln!(
                    err,
                    "disk-guard: reading the power: {why}: the last reading stands until \
                     it reads again"
                );
            }
            let power = powers.taking(read.ok(), tick.wall);
            guard.step(&tick, &desk.senses(power))?;
            let after = guard.status(tick.wall);
            let newer = crate::notices::change(before, &after);
            let change = crate::notices::to_tell(newer, untold.take(), &after);
            told_by = Some(after);
            if let Some(change) = change {
                let told = desk.tell(&change);
                if told.is_err() {
                    untold = Some(change);
                }
                if let Some(why) = unheard.said(told) {
                    let _ = writeln!(err, "disk-guard: telling the desktop: {why}");
                }
            }
            Ok(())
        });
        if let Err(error) = &stepped {
            let _ = writeln!(err, "disk-guard: {error}");
        }
        // What the step built and dropped isn't kept while it waits.
        crate::sys::give_back();
        // A disk nothing has measured yet is in no status, so a step
        // that left one is as one that failed to what says the wait.
        let left = stepped.ok().and(told_by.as_ref());
        let left = left.filter(|status| status.filesystems.len() == guard.disks_watched());
        if wait(every.after(left)) {
            // The journal shows how long after systemd's stop signal the
            // guard took it, which a step can hold up.
            let _ = writeln!(err, "disk-guard: stopping");
            return;
        }
    }
}

/// How long a stop may wait on a step before the guard leaves mid-step:
/// under the 3 s systemd gives the account's guard before it kills it,
/// with room for the guard's own leaving after it. Short, as a switch's
/// restart of the guard waits on it.
pub const STOP_PATIENCE: Duration = Duration::from_millis(250);

/// How often the watch looks for a stop held up.
#[cfg(target_os = "linux")]
const STOP_LOOK: Duration = Duration::from_millis(50);

/// How long the account's unit gives a stop before systemd kills the
/// guard (home.nix's `TimeoutStopSec`).
#[cfg(target_os = "linux")]
const ACCOUNT_STOP_TIMEOUT: Duration = Duration::from_secs(3);

/// How long leaving takes for each fanotify group the guard holds, the
/// kernel closing it: on 4 December a guard holding 226 took 0.50 s from
/// leaving mid-step to systemd's word that it had stopped, about 2.2 ms
/// each.
#[cfg(target_os = "linux")]
const LEAVING_A_GROUP_MICROS: u64 = 2_500;

/// How long the guard takes to leave once the stop is let through, with
/// as many groups as it may hold. With 500 ms of patience and no room for
/// this, systemd killed the guard at a switch on 4 December.
#[cfg(target_os = "linux")]
const LEAVING: Duration =
    Duration::from_micros(LEAVING_A_GROUP_MICROS * crate::opens::MOST_GROUPS_EVER as u64);

// The patience, a look to see the stop, a look to let it through and the
// guard's leaving fit under the account's unit's timeout, said where
// they're set rather than timed, since a busy host can't time a margin
// this small.
#[cfg(target_os = "linux")]
const _: () = assert!(
    STOP_PATIENCE.as_millis() + 2 * STOP_LOOK.as_millis() + LEAVING.as_millis()
        < ACCOUNT_STOP_TIMEOUT.as_millis(),
    "the stop's patience leaves no room under the account's unit's timeout"
);

/// Lets one of `signals` end the guard once it has waited `STOP_PATIENCE`
/// on a step. Most steps ask after a stop as they go, but a walk that
/// doesn't (a footprint, a listing of caches or holders) held one until
/// systemd killed the guard on 14 November, failing the unit at each
/// switch that caught it. The watch unblocks them in its own thread, so
/// the one waiting is taken there and ends the guard as it ends any
/// program, which systemd counts a clean stop. That's as safe as its kill:
/// state is written beside and renamed into place, and systemd kills the
/// commands the guard leaves behind.
#[cfg(target_os = "linux")]
pub fn leave_when_held_up(
    signals: &'static [i32],
    err: impl Write + Send + 'static,
) -> io::Result<()> {
    let mut err = err;
    std::thread::Builder::new()
        .name("stop-watch".to_owned())
        .spawn(move || {
            held_up(
                &crate::commands::stop_waiting,
                STOP_PATIENCE,
                STOP_LOOK,
                &mut std::thread::sleep,
            );
            let _ = writeln!(err, "disk-guard: stopping in the middle of a step");
            if let Err(error) = unblock(signals) {
                let _ = writeln!(err, "disk-guard: the stop can't be let through: {error}");
            }
        })?;
    Ok(())
}

/// The same on macOS, where a stop all threads block waits on one of
/// them, and `sigpending` in another doesn't see it, nor does unblocking
/// it there let it through: the watch never left, and a held step kept
/// the stop (a Mac, 14 November). So the watch hears the stop on a
/// kqueue of its own, and once the guard has run on past its patience,
/// unblocks that signal in its own thread and sends it there, ending the
/// guard by it. A stop the loop took between steps has ended the guard
/// by then.
#[cfg(target_os = "macos")]
pub fn leave_when_held_up(
    signals: &'static [i32],
    err: impl Write + Send + 'static,
) -> io::Result<()> {
    use std::os::fd::AsRawFd;
    let queue = signal_queue(signals)?;
    let mut err = err;
    std::thread::Builder::new()
        .name("stop-watch".to_owned())
        .spawn(move || {
            let mut event = std::mem::MaybeUninit::<libc::kevent>::zeroed();
            let got = loop {
                // SAFETY: event has room for the one event asked for, and
                // no timeout means it waits until one comes.
                let got = unsafe {
                    libc::kevent(
                        queue.as_raw_fd(),
                        std::ptr::null(),
                        0,
                        event.as_mut_ptr(),
                        1,
                        std::ptr::null(),
                    )
                };
                if got >= 0 || io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
                    break got;
                }
            };
            if got <= 0 {
                let _ = writeln!(err, "disk-guard: the stop watch can't hear stops");
                return;
            }
            // SAFETY: kevent filled in the one event it said it got.
            let heard = unsafe { event.assume_init() };
            let Ok(signal) = i32::try_from(heard.ident) else {
                return;
            };
            // The patience a step has to finish and the loop to take the
            // stop, ending the guard; past it, the step is holding it up.
            std::thread::sleep(STOP_PATIENCE);
            let _ = writeln!(err, "disk-guard: stopping in the middle of a step");
            if let Err(error) = unblock(&[signal]) {
                let _ = writeln!(err, "disk-guard: the stop can't be let through: {error}");
                return;
            }
            // SAFETY: pthread_kill sends a signal to this thread, which now
            // takes it, and touches no memory.
            unsafe { libc::pthread_kill(libc::pthread_self(), signal) };
        })?;
    Ok(())
}

/// Unblocks `signals` in this thread alone.
fn unblock(signals: &[i32]) -> io::Result<()> {
    // SAFETY: set is a sigset_t filled before it's read, and only this
    // thread's mask changes.
    let failed = unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&raw mut set);
        for &signal in signals {
            libc::sigaddset(&raw mut set, signal);
        }
        libc::pthread_sigmask(libc::SIG_UNBLOCK, &raw const set, std::ptr::null_mut())
    };
    if failed == 0 {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(failed))
    }
}

/// Returns once `waiting` has said a stop waits for `patience` without a
/// break, looking every `look`. A stop the loop takes between steps ends
/// its wait, so only one a step holds up is ever left for.
pub fn held_up(
    waiting: &dyn Fn() -> bool,
    patience: Duration,
    look: Duration,
    sleep: &mut dyn FnMut(Duration),
) {
    let mut held = Duration::ZERO;
    loop {
        if !waiting() {
            held = Duration::ZERO;
        } else if held >= patience {
            return;
        } else {
            held += look;
        }
        sleep(look);
    }
}

/// Blocks `signals` in this thread, and in every thread it starts after,
/// and gives a wait that ends early, saying so, once one of them comes.
/// A signal during a step waits for the step to finish, or for
/// `leave_when_held_up`'s patience; a survey, which only reads, asks
/// whether one waits and ends early. Call it before starting any thread,
/// or a thread that doesn't block them takes them and dies.
#[cfg(target_os = "linux")]
pub fn stopping(signals: &[i32]) -> io::Result<impl FnMut(Duration) -> bool + use<>> {
    let set = block(signals)?;
    Ok(move |wait: Duration| {
        let deadline = std::time::Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let timeout = timespec(left);
            // SAFETY: set and timeout are valid for the call; no siginfo
            // is asked for.
            let taken = unsafe {
                libc::sigtimedwait(&raw const set, std::ptr::null_mut(), &raw const timeout)
            };
            if taken > 0 {
                return true;
            }
            // Woken by another signal, wait out the rest; timed out, done.
            if io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) || left.is_zero() {
                return false;
            }
        }
    })
}

/// The same on macOS, which has no sigtimedwait: a kqueue records each
/// signal sent, blocked or not, and waits with a timeout, and sigwait then
/// takes the signal, which is pending by then. One that came before the
/// queue could hear it is pending already.
#[cfg(target_os = "macos")]
pub fn stopping(signals: &[i32]) -> io::Result<impl FnMut(Duration) -> bool + use<>> {
    use std::os::fd::AsRawFd;
    let set = block(signals)?;
    let queue = signal_queue(signals)?;
    let signals = signals.to_vec();
    Ok(move |wait: Duration| {
        if take_pending(set, &signals) {
            return true;
        }
        let deadline = std::time::Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            let timeout = timespec(left);
            let mut event = std::mem::MaybeUninit::<libc::kevent>::zeroed();
            // SAFETY: event has room for the one event asked for, and
            // timeout is valid for the call.
            let got = unsafe {
                libc::kevent(
                    queue.as_raw_fd(),
                    std::ptr::null(),
                    0,
                    event.as_mut_ptr(),
                    1,
                    &raw const timeout,
                )
            };
            if got > 0 {
                // Sent, so it's pending now: taken, so the next wait
                // doesn't hear it again.
                take_pending(set, &signals);
                return true;
            }
            if got == 0 || left.is_zero() {
                return false;
            }
            if io::Error::last_os_error().raw_os_error() != Some(libc::EINTR) {
                return false;
            }
        }
    })
}

/// A kqueue that hears each of `signals` sent to the process, blocked or
/// not.
#[cfg(target_os = "macos")]
fn signal_queue(signals: &[i32]) -> io::Result<std::os::fd::OwnedFd> {
    use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
    // SAFETY: kqueue takes nothing and returns a new descriptor.
    let queue = unsafe { libc::kqueue() };
    if queue < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: queue is a new descriptor nothing else owns.
    let queue = unsafe { OwnedFd::from_raw_fd(queue) };
    let heard: Vec<libc::kevent> = signals
        .iter()
        .map(|&signal| {
            Ok(libc::kevent {
                ident: libc::uintptr_t::try_from(signal).map_err(io::Error::other)?,
                filter: libc::EVFILT_SIGNAL,
                flags: libc::EV_ADD,
                fflags: 0,
                data: 0,
                udata: std::ptr::null_mut(),
            })
        })
        .collect::<io::Result<_>>()?;
    let count = libc::c_int::try_from(heard.len()).map_err(io::Error::other)?;
    // SAFETY: heard is a list of that many kevents, and no events are
    // asked for back.
    let added = unsafe {
        libc::kevent(
            queue.as_raw_fd(),
            heard.as_ptr(),
            count,
            std::ptr::null_mut(),
            0,
            std::ptr::null(),
        )
    };
    if added < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(queue)
}

/// Takes one of `signals` if one is pending here, saying whether it did.
#[cfg(target_os = "macos")]
fn take_pending(set: libc::sigset_t, signals: &[i32]) -> bool {
    // SAFETY: waiting is a sigset_t sigpending fills in; both sets are
    // then only read, and sigwait returns at once for a pending signal.
    unsafe {
        let mut waiting: libc::sigset_t = std::mem::zeroed();
        if libc::sigpending(&raw mut waiting) != 0 {
            return false;
        }
        if !signals
            .iter()
            .any(|&signal| libc::sigismember(&raw const waiting, signal) == 1)
        {
            return false;
        }
        let mut taken = 0;
        libc::sigwait(&raw const set, &raw mut taken) == 0
    }
}

/// A span as the kernel takes one, the longest it holds standing in for
/// any longer.
fn timespec(span: Duration) -> libc::timespec {
    libc::timespec {
        tv_sec: libc::time_t::try_from(span.as_secs()).unwrap_or(libc::time_t::MAX),
        tv_nsec: libc::c_long::from(span.subsec_nanos()),
    }
}

/// Blocks `signals` in this thread and every thread it starts after, so
/// that only the wait takes them.
fn block(signals: &[i32]) -> io::Result<libc::sigset_t> {
    // SAFETY: set is a sigset_t the calls fill in and then only read.
    unsafe {
        let mut set: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&raw mut set);
        for &signal in signals {
            libc::sigaddset(&raw mut set, signal);
        }
        let blocked = libc::pthread_sigmask(libc::SIG_BLOCK, &raw const set, std::ptr::null_mut());
        if blocked != 0 {
            return Err(io::Error::from_raw_os_error(blocked));
        }
        Ok(set)
    }
}

/// The desktop a daemon answers to: whether its person asked to save
/// power, and where its notice goes.
pub trait Desk {
    fn saving(&mut self) -> bool;
    fn tell(&mut self, change: &Change) -> Result<(), String>;

    /// Takes in what the desktop said since the last step, where it
    /// says anything, waiting for nothing: what a desk hears between
    /// two tellings it would otherwise hold unread until the next. It
    /// answers the summary of each notice its person put away since
    /// it was last asked, which the journal then says once.
    fn heed(&mut self) -> Vec<String> {
        Vec::new()
    }

    /// Where the machine's power comes from at this look, read from it
    /// unless the desk says otherwise, as a test's does. The loop weighs
    /// it against its last look, so a reading that fails says why
    /// rather than standing in for one.
    fn power(&mut self) -> Result<Power, String> {
        crate::sys::power(Path::new("/sys/class/power_supply")).map_err(|error| error.to_string())
    }

    /// What the machine is doing on the `power` the loop took, read
    /// from it unless the desk says otherwise, as a test's does: read,
    /// a busy machine's stalls would decide what the guard spares.
    fn senses(&mut self, power: Power) -> Senses {
        senses(self.saving(), power)
    }
}

/// What the machine is doing on `power`, with `saver` saying whether
/// its person asked to save power. A stall that can't be read is taken
/// as least in the way: no stall to read is no stall.
pub fn senses(saver: bool, power: Power) -> Senses {
    Senses {
        power,
        saver,
        pressure: crate::sys::pressure(Path::new("/proc/pressure")).unwrap_or_default(),
    }
}
