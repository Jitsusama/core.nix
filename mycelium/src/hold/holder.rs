//! The holder: one process keeping one program's terminal, and serving
//! any terminal that joins it. Every joined terminal is given the modes
//! the program asked for and the title it set last, then sees the
//! program's output and types into it, and the program's size is the one
//! the latest to join or resize gave. Leaving is closing the connection;
//! the program runs on.

use std::fs;
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::os::unix::process::ExitStatusExt;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use pty_process::OwnedWritePty;
use rustix::process::{Pid, kill_process, kill_process_group};
use tokio::io::AsyncWriteExt;
use tokio::io::unix::AsyncFd;
use tokio::net::UnixStream;
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::{broadcast, mpsc, watch};
use tokio::task::JoinSet;

use super::environment::{Environment, keeping_path};
use super::journal::{Ended, How, Journal, TooOften};
use super::modes::Modes;
use super::named::seat;
use super::outcome::{self, Counted, Outcome, Tail};
use super::steering::{Heard, Steers, Watching};
use super::title::Title;
use super::{
    GONE_SAID, Gone, Held, PARKED_SAID, REACHED_SAID, Said, Size, again, ending, fenced, gone,
    next, parked, reached, resume, socket, steers, turn, wake,
};
use crate::node;
use crate::record::Window;
use crate::timings::{self, Act, Log, Took, millis};

/// How many pieces of output a joined terminal may fall behind by before
/// it misses some; one that does is drawn whole again (`serve`).
const OUTPUT_BACKLOG: usize = 1024;

/// How long the program's last output may take to reach whoever is joined
/// once it has ended: a child it left running can keep its terminal open.
const LAST_WORDS: Duration = Duration::from_millis(500);

/// The longest a resumed program may take to first draw before its
/// resume is kept as having failed there: a pi coming back can take a
/// minute ([`REOPENING_LINE`]), and twice that is no resume at all.
const DRAWN_PATIENCE: Duration = Duration::from_secs(120);

/// The size a program starts at, before any terminal has joined.
const FIRST_SIZE: Size = Size { rows: 24, cols: 80 };

/// The exit code a held program parks with, rather than ending: sysexits'
/// `EX_TEMPFAIL`, as it stops only until it is woken. An `i32`, as the
/// holder reads it from a child's `ExitStatus::code`.
pub const PARKED: i32 = 75;

/// The exit code a held program ends with when it quit though nobody
/// asked it to, as a pi whose own code gave up does: just past sysexits'
/// range, where few tools exit. Its holder starts it again at once, as
/// for a restart, rather than ending its hold and taking its window with
/// it, up to [`UNASKED_MOST`] times within [`UNASKED_WITHIN`], then parks
/// it.
pub const UNASKED: i32 = 79;

/// The signal a held pi dies by when it quit though nobody asked it to
/// while a name lookup it can't cut short held its exit, so it is ended
/// as [`UNASKED`] is, started again at once.
pub const UNASKED_SIGNAL: i32 = rustix::process::Signal::USR2.as_raw();

/// The exit code that says [`UNASKED_SIGNAL`] ended a program its
/// holder doesn't start itself: a session a room runs is the child of
/// a first process of its own, which ends with 128 and the number of
/// the signal that ended its pi, as a shell does, so its holder sees
/// no signal.
pub const UNASKED_BELOW: i32 = 128 + UNASKED_SIGNAL;

/// Whether a run that ended as `status` quit though nobody asked it to:
/// with [`UNASKED`], killed by [`UNASKED_SIGNAL`], or with
/// [`UNASKED_BELOW`]. A program that exits with that last code of its
/// own accord is started again too, and parked where it keeps at it.
fn ended_unasked(status: ExitStatus) -> bool {
    matches!(status.code(), Some(UNASKED | UNASKED_BELOW))
        || status.signal() == Some(UNASKED_SIGNAL)
}

/// How many unasked quits within [`UNASKED_WITHIN`] of the newest are
/// started again, whatever ran between them; one more parks it, so a
/// program that quits as it starts can't start forever, and a key that
/// wakes it gives it as many again. One that runs longer than a third
/// of [`UNASKED_WITHIN`] each time is started again for as long as it
/// lasts, since it isn't spinning.
const UNASKED_MOST: usize = 3;

/// How close together unasked quits count toward [`UNASKED_MOST`].
const UNASKED_WITHIN: Duration = Duration::from_secs(60);

/// The exit code `mycelium attach --host` ends with when its host let the
/// conversation go back to plain pi, as a release does, rather than 0 for
/// any other leaving. Whatever runs in the window next starts plain pi on
/// the conversation's log on this code alone, so the window it was viewed
/// in carries on as that pi. A `u8`, as attach ends with it through
/// `ExitCode::from`, which takes no other.
pub const RELEASED: u8 = 3;

/// The exit code `mycelium attach --host` ends with when its host stayed
/// gone past its patience for a restart, or never answered a first join
/// within its patience for an answer, or found no host there at all:
/// sysexits' `EX_UNAVAILABLE`. Attach writes its gone file first
/// ([`super::say_gone`]), and on both the holder keeps its window, as for
/// [`PARKED`], saying the pi host is away, and starts the program again
/// at a key, a focus, a wake, or once [`gone_pause`] has passed, so the
/// window joins the host once it's back rather than closing as it does
/// for a person leaving (since 19 November 2026).
pub const GONE: u8 = 69;

/// How long a program whose pi host is gone stays down before its holder
/// first starts it again by itself: attach has already waited out its own
/// patience for a restart, so a short pause is enough between tries.
#[cfg(not(test))]
pub const GONE_AGAIN: Duration = Duration::from_secs(15);
/// How long a program whose pi host is gone stays down before its holder
/// first starts it again by itself, shortened for the unit tests.
#[cfg(test)]
pub const GONE_AGAIN: Duration = Duration::from_secs(10);

/// The longest pause between a gone program's tries by itself, each try
/// doubling the last while its host stays away, so a host that never
/// comes back costs a start every two minutes rather than every 15
/// seconds. A run lasting this long counts as the host having been back.
#[cfg(not(test))]
const GONE_AGAIN_MOST: Duration = Duration::from_secs(120);
#[cfg(test)]
const GONE_AGAIN_MOST: Duration = Duration::from_secs(40);

/// What every joined window shows while its program's pi host is away.
const GONE_LINE: &[u8] =
    b"\r\nIts pi host is away: this window joins it again by itself once it's back, or now at a key.\r\n";

/// What every joined window shows while no pi host by its program's name
/// has been here since the holder started, as for a mistyped realm or a
/// host taken away, so it isn't told a host it never had is away.
const UNSEEN_LINE: &[u8] =
    b"\r\nNo pi host by that name has run here since this window opened: it joins one by itself once one starts, or now at a key.\r\n";

/// How often a parked holder looks for its wake file. A stat a second
/// costs nothing, and a message waking a session waits a second at most.
const WAKE_LOOK: Duration = Duration::from_secs(1);

/// What every joined window shows while its program is parked.
const PARKED_LINE: &[u8] = b"\r\nParked, its memory given back. A key or a message wakes it.\r\n";

/// Asks a window to say when it gains and loses focus, as xterm's mode
/// 1004 does, so a parked program wakes as its window comes in front of
/// the person, before they type (Joel, 2026-11-11, switching between
/// windows: "i'm not able to tell if any of them were not drawing ...
/// except for parked ones which stay parked").
const FOCUS_ON: &[u8] = b"\x1b[?1004h";

/// Stops a window saying when it gains and loses focus, as the program
/// starts again: one that wants it asks for it itself.
const FOCUS_OFF: &[u8] = b"\x1b[?1004l";

/// What a window says as it gains focus, and as it loses it.
const FOCUS_IN: &[u8] = b"\x1b[I";
const FOCUS_OUT: &[u8] = b"\x1b[O";

/// What a window typed, its focus reports taken out: whether it said it
/// gained focus, and the rest.
fn focus_of(typed: &[u8]) -> (bool, Vec<u8>) {
    let mut gained = false;
    let mut rest = Vec::with_capacity(typed.len());
    let mut at = 0;
    while at < typed.len() {
        let here = &typed[at..];
        if here.starts_with(FOCUS_IN) {
            gained = true;
            at += FOCUS_IN.len();
        } else if here.starts_with(FOCUS_OUT) {
            at += FOCUS_OUT.len();
        } else {
            rest.push(typed[at]);
            at += 1;
        }
    }
    (gained, rest)
}

/// What wakes a parked program, said again after a start that failed.
const PARKED_WAKES: &str = "A key or a message tries again.";

/// Variables a program's first terminal set that would name the wrong
/// window once it is held, since it outlives that window: `COLUMNS` and
/// `LINES` among them, which would outrank the size of each window it is
/// attached to later.
const WINDOW_VARIABLES: [&str; 7] = [
    "KITTY_WINDOW_ID",
    "KITTY_LISTEN_ON",
    "KITTY_PID",
    "WINDOWID",
    "MYCELIUM_APP_ID",
    "COLUMNS",
    "LINES",
];

/// The variable naming the agent a program signs with over ssh.
const AGENT: &str = "SSH_AUTH_SOCK";

/// Variables naming other agents a program could sign with, which a held
/// program is never given: it signs only through the agents' proxy.
const OTHER_AGENTS: [&str; 1] = ["SSH_TPM_AUTH_SOCK"];

/// The agents' proxy's socket in the person's runtime folder: the one
/// agent a held program may sign with, which offers only the keys and
/// machines the person allowed agents, as hosted sessions are given. It
/// sits in its own folder, else at its old place, a link into that
/// folder kept for a machine whose proxy hasn't moved, as pi's fence
/// finds it.
const PROXY: [&str; 2] = ["pi-agent/agent.sock", "pi-agent.sock"];

/// The variable saying the agent again, for the login shell a node's
/// start runs through to name once the person's profile has run, since
/// a profile names the person's own agent ([`super::start`]): the
/// proxy, or empty for none.
const AGENT_SAID: &str = "MYCELIUM_AGENT";

/// What an agent's start says of agents, given the agents' proxy if one
/// is known, and whether it runs `through_login`, the login shell's
/// script that names the agent again once the profile has run: each
/// variable with its value, or none to take it away. On Linux it names
/// only the proxy, or no agent where none is known, and never another,
/// and says it again for the script only where there is one, so the
/// word is never left for what it starts. A Mac runs no proxy, and its
/// hosted sessions sign with the person's agent, so there an agent's
/// is left as the person's session has it. A program running as the
/// person could still reach their agent's socket by its path: this is
/// what it is told to sign with, not a fence.
pub fn agents(
    proxy: Option<&Path>,
    through_login: bool,
) -> Vec<(&'static str, Option<std::ffi::OsString>)> {
    if cfg!(target_os = "macos") {
        return Vec::new();
    }
    let named = proxy.map(|proxy| proxy.as_os_str().to_owned());
    let mut said = vec![(AGENT, named.clone())];
    if through_login {
        said.push((AGENT_SAID, Some(named.unwrap_or_default())));
    }
    said.extend(OTHER_AGENTS.map(|other| (other, None)));
    said
}

/// The agents' proxy's socket in the runtime folder this process has,
/// for a start that has no person's environment of its own to read.
#[must_use]
pub fn agents_proxy_here() -> Option<PathBuf> {
    agents_proxy(&[], std::env::var("XDG_RUNTIME_DIR").ok().as_deref())
}

/// The agents' proxy's socket, in the runtime folder `person` (the
/// person's environment as it is now) names, else the holder's `own`;
/// none where neither names one, so a held program is given no agent at
/// all rather than whichever the person's session has. Of its places,
/// the first there, else its own folder's, since a proxy not yet started
/// is started there and naming it grants nothing till it is.
fn agents_proxy(person: &[(String, String)], own: Option<&str>) -> Option<PathBuf> {
    let named = person
        .iter()
        .find(|(name, _)| name == "XDG_RUNTIME_DIR")
        .map(|(_, runtime)| runtime.as_str());
    let runtime = [named, own]
        .into_iter()
        .flatten()
        .find(|runtime| !runtime.is_empty())?;
    let places = PROXY.map(|place| Path::new(runtime).join(place));
    let there = places.iter().find(|place| place.symlink_metadata().is_ok());
    Some(there.unwrap_or(&places[0]).clone())
}

/// What to hold.
pub struct Holding<'a> {
    /// The realm's folder of held sessions.
    pub dir: &'a Path,
    /// The realm it is held in, which the program is in too.
    pub realm: &'a str,
    /// Its id.
    pub id: &'a str,
    /// The program and its arguments.
    pub command: &'a [String],
    /// The words each start of the program runs inside, the first and
    /// every one after a park: the login shell a node's start needs
    /// (`start::login_shell`), or none for a hold from a terminal, which
    /// has the person's environment already.
    pub through: &'a [String],
    /// The folder the program starts in.
    pub folder: &'a Path,
    /// The person's environment as it is now, which each start of the
    /// program is given over the holder's own.
    pub environment: &'a dyn Environment,
    /// Where each run's end is said.
    pub journal: &'a dyn Journal,
    /// What tells the holder to end its program, and so itself.
    pub ending: Ending,
    /// The node's socket, asked for a turn before a program that resumes
    /// a session first starts ([`turn`]); none starts it at once.
    pub node: Option<&'a Path>,
    /// Where how long each resume of the program took is kept; none keeps
    /// nothing.
    pub timed: Option<Timed<'a>>,
    /// Whether the session its program resumes is known to have had no
    /// terminal joined since it began, as whoever starts the holder
    /// read of the session's last hold ([`Counted`]): its record then
    /// says no time a last terminal left until one has joined and
    /// left, or its command comes to name another session.
    pub never_joined: bool,
}

/// What whoever starts a holder says of the echo its program's first
/// start finds. The holder reads no command for it: only the one
/// that made the command knows what it starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Echo {
    /// On, as a terminal is opened: what a program reading by the
    /// line wants, a shell held from a terminal among them.
    AsOpened,
    /// Off at the first start as at each after it: for a program
    /// that draws each key itself, which takes a while to set the
    /// echo off, each key typed in that while showing meanwhile as
    /// stray words in the person's window (`holder --no-echo`).
    Off,
}

/// Where a holder keeps how long each resume of its program took: a
/// parked one woken, or one waiting its turn given it, each timed from
/// then to its first drawing.
#[derive(Debug, Clone, Copy)]
pub struct Timed<'a> {
    /// The machine's timings.
    pub log: &'a Log,
    /// The machine, as its node names it.
    pub machine: &'a str,
}

/// What tells a holder to end its program, and so itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// A terminate signal or a hang-up, as its service manager sends
    /// stopping its scope as the person logs out.
    Signalled,
    /// Nothing: it ends only as its program does, as a test's holder,
    /// sharing its process with others, must.
    Unsignalled,
}

/// The longest a program told to end, as its holder was, has to save what
/// it holds and go before it's killed: well inside the five seconds a
/// service manager gives a scope stopping as the person logs out.
const ENDING_GRACE: Duration = Duration::from_secs(3);

/// Hears what tells a holder to end.
struct Told {
    signals: Option<(Signal, Signal)>,
}

impl Told {
    fn listening(ending: Ending) -> io::Result<Self> {
        let signals = match ending {
            Ending::Signalled => Some((
                signal(SignalKind::terminate())?,
                signal(SignalKind::hangup())?,
            )),
            Ending::Unsignalled => None,
        };
        Ok(Self { signals })
    }

    /// What `until` ends with, or none when the holder is told to end
    /// first.
    async fn before<T>(&mut self, until: impl Future<Output = T>) -> Option<T> {
        tokio::select! {
            ended = until => Some(ended),
            () = self.told() => None,
        }
    }

    /// Resolves once the holder is told to end.
    async fn told(&mut self) {
        match &mut self.signals {
            Some((terminate, hangup)) => tokio::select! {
                _ = terminate.recv() => {}
                _ = hangup.recv() => {}
            },
            None => std::future::pending().await,
        }
    }
}

/// Ends the program as `pid`, its holder told to end: tells it to end too
/// and waits while it saves what it holds, its terminal still there to
/// write to, killing it only past [`ENDING_GRACE`]. A holder that went
/// first would take the terminal with it, and a program whose terminal
/// has gone, as pi's has, stops at once and saves nothing more.
async fn ends(child: &mut tokio::process::Child, pid: u32) -> io::Result<ExitStatus> {
    // A service manager tells the program itself as well, and one told
    // twice ends once.
    if let Some(pid) = i32::try_from(pid).ok().and_then(Pid::from_raw) {
        let _ = kill_process(pid, rustix::process::Signal::TERM);
    }
    if let Ok(status) = tokio::time::timeout(ENDING_GRACE, child.wait()).await {
        return status;
    }
    child.start_kill()?;
    child.wait().await
}

/// The files a held program and whatever wakes it speak through.
struct Files {
    /// Wakes it once parked.
    waking: PathBuf,
    /// Where it may name its next command as it parks.
    naming: PathBuf,
    /// Where its next command is named for it from outside.
    chosen: PathBuf,
    /// Where its node names the command it resumes by, which stands in
    /// for its own once that can't be run again.
    resuming: PathBuf,
    /// Where it may say, as it parks, which steers wake it.
    steering: PathBuf,
    /// Where it says, as it exits [`GONE`], that its pi host is away.
    gone: PathBuf,
    /// Where it says, just before it quits to park, that it parks.
    parked: PathBuf,
    /// Where it says its pi host's socket is here, kept from run to run.
    reached: PathBuf,
    /// Where an end asked for is marked just before the program is told.
    ending: PathBuf,
    /// Where its node says, once it holds, which fence it started it in.
    fenced: PathBuf,
    /// Where its node marks that a run of it began with no tree.
    stood: PathBuf,
    /// Where a join that is its program keeps the session it last saw
    /// in the hold it joins.
    seat: PathBuf,
}

impl Files {
    /// The files of the program held as `id` in `dir`, any left from before
    /// it ran taken away, as they say nothing to it.
    fn fresh(dir: &Path, id: &str) -> Self {
        let files = Self {
            waking: wake(dir, id),
            naming: again(dir, id),
            chosen: next(dir, id),
            resuming: resume(dir, id),
            steering: steers(dir, id),
            gone: gone(dir, id),
            parked: parked(dir, id),
            reached: reached(dir, id),
            ending: ending(dir, id),
            fenced: fenced(dir, id),
            stood: super::stood::stood(dir, id),
            seat: seat(dir, id),
        };
        files.take_away();
        files
    }

    /// Whether an end asked for was marked for the run of `pid`, or for
    /// none, as one parked or waiting for its turn runs, where `pid` is 0.
    /// A mark naming another run was left from it, or planted, says
    /// nothing of this one and is taken away. One naming this run stays
    /// until these files go, after the hold's record: the node reads it
    /// as the program hangs up, which is as the holder takes the
    /// program's end, and a mark gone by then would have the node keep
    /// the session for a hold that starts nothing again. The holder ends
    /// once it reads its run's mark, so none is read twice as two ends.
    fn marked_for(&self, pid: u32) -> bool {
        let said = super::read_small(&self.ending);
        let run = if pid == 0 {
            String::new()
        } else {
            pid.to_string()
        };
        let ours = said.is_some_and(|said| said.trim() == run);
        if !ours {
            let _ = fs::remove_file(&self.ending);
        }
        ours
    }

    /// Takes every file away, as each says nothing once the program is
    /// over: a wake, a command named or steers left after it would be
    /// found by whoever looks, as though something still held it.
    fn take_away(&self) {
        for left in [
            &self.waking,
            &self.naming,
            &self.chosen,
            &self.resuming,
            &self.steering,
            &self.gone,
            &self.parked,
            &self.reached,
            &self.ending,
            &self.fenced,
            &self.stood,
            &self.seat,
        ] {
            let _ = fs::remove_file(left);
        }
    }
}

/// The files go however the holder leaves, an error's early return
/// included, as its record and socket do.
impl Drop for Files {
    fn drop(&mut self) {
        self.take_away();
    }
}

/// Why a program that was to start in `folder` didn't, by the system's
/// `error`: where it is the folder that can't be entered, as a room
/// login's home can't by the account its node holds as, said as that,
/// with the folder and how a start names another, since the system's
/// own words name neither. The folder is its asker's word, so it is
/// said escaped and within quotes, in one line that ends in these
/// words, and whoever reads it may stand on another machine or be
/// starting a parked program again. Only a failure of the kind the
/// folder itself gives is laid to it; any other is said as it was.
fn not_started(folder: &Path, error: io::Error) -> io::Error {
    // A folder is entered where what it holds can be looked up in it.
    let Err(entering) = fs::metadata(folder.join(".")) else {
        return error;
    };
    if entering.kind() != error.kind() {
        return error;
    }
    let folder = folder.display().to_string();
    io::Error::new(
        entering.kind(),
        format!(
            "it starts in \"{}\", which the account holding it can't enter ({entering}); \
             a start names another folder with --folder",
            folder.escape_debug()
        ),
    )
}

/// How `command` starts, as `holding` says, told its wake, next-command
/// and steers files.
fn starting(
    holding: &Holding<'_>,
    command: &[String],
    files: &Files,
) -> io::Result<tokio::process::Command> {
    let words: Vec<&String> = holding.through.iter().chain(command).collect();
    let Some((program, arguments)) = words.split_first() else {
        return Err(io::Error::other("there is nothing to start"));
    };
    // The person's environment goes first, so what the holder says and
    // takes away below is its own whatever that environment holds.
    let person = holding.environment.now();
    let proxy = agents_proxy(&person, std::env::var("XDG_RUNTIME_DIR").ok().as_deref());
    let mut command = tokio::process::Command::new(program);
    // A holder standing in its folder already, as one told to start
    // exactly where the node judged does, lets its program begin where it
    // stands, never finding the folder again by a name that may lead
    // elsewhere by then.
    if std::env::current_dir().ok().as_deref() != Some(holding.folder) {
        command.current_dir(holding.folder);
    }
    command
        .args(arguments)
        .envs(keeping_path(person, std::env::var("PATH").ok().as_deref()))
        .env("MYCELIUM_REALM", holding.realm)
        .env(super::HELD_SAID, holding.id)
        .env(super::WAKE_SAID, &files.waking)
        .env(super::AGAIN_SAID, &files.naming)
        .env("MYCELIUM_STEERS", &files.steering)
        .env(GONE_SAID, &files.gone)
        .env(PARKED_SAID, &files.parked)
        .env(REACHED_SAID, &files.reached);
    // Only the mark its node wrote says a run of this hold began with
    // no tree, never what the person's environment holds.
    if files.stood.try_exists().unwrap_or(false) {
        command.env(super::stood::STOOD_SAID, "1");
    } else {
        command.env_remove(super::stood::STOOD_SAID);
    }
    for variable in WINDOW_VARIABLES {
        command.env_remove(variable);
    }
    for (variable, value) in agents(proxy.as_deref(), !holding.through.is_empty()) {
        match value {
            Some(value) => command.env(variable, value),
            None => command.env_remove(variable),
        };
    }
    Ok(command)
}

/// Starts `command` with the terminal's child end `end` as its input,
/// output and errors, in a session of its own that has no controlling
/// terminal. A program the terminal controlled would let anything that
/// writes to a process's controlling terminal write over what it draws:
/// on a Mac, Santa's file-access rules write a "Process Path" notice to
/// that of any process touching a watched file, which stuck in pi's screen
/// whenever its grep started rg (A2VLJN, 24 November 2026). With none, it
/// has nowhere to write, and opening `/dev/tty` fails. Only on Linux may a
/// program take the terminal back, by opening it by name without
/// `O_NOCTTY` while it leads its session, as bash does as it starts, even
/// with `-c`; a Mac gives one only to a program asking with `TIOCSCTTY`,
/// and the notices are a Mac's. The program is told
/// a new size by [`Terminal::resize`] instead, as no terminal of its own
/// tells it, and reads a key that would interrupt as raw input, as pi does.
fn on_end(
    mut command: tokio::process::Command,
    end: BorrowedFd<'_>,
) -> io::Result<tokio::process::Child> {
    command
        .stdin(end.try_clone_to_owned()?)
        .stdout(end.try_clone_to_owned()?)
        .stderr(end.try_clone_to_owned()?);
    // SAFETY: setsid is async-signal-safe and touches no memory the fork
    // shares, which is all pre_exec asks of what runs in the child.
    #[expect(
        unsafe_code,
        reason = "std starts a program in a session of its own only through pre_exec"
    )]
    unsafe {
        command.pre_exec(|| rustix::process::setsid().map(drop).map_err(io::Error::from));
    }
    command.spawn()
}

/// Holds the program until it ends, answering its exit code, if it gave
/// one. Its `first` start finds the terminal's echo as whoever started
/// the holder said ([`Echo`]). `ready` is told what is held once a terminal can join it. Each
/// start of the program has the person's environment as it is then, over
/// the one the holder was started with. The program is told its realm in `MYCELIUM_REALM`, whatever realm the
/// environment it was held from said, its id in `MYCELIUM_HELD`, the file that wakes it once
/// parked in `MYCELIUM_WAKE`, the file it may name its next command in
/// as it parks in `MYCELIUM_AGAIN`, and the file it may say where its
/// steers land in as it parks in `MYCELIUM_STEERS`, which wakes it too as
/// one lands that would give it a turn, the file it writes as its pi
/// host is away in `MYCELIUM_GONE`, the file it writes just before it
/// quits to park in `MYCELIUM_PARKED`, and the one it writes once its pi
/// host answers in `MYCELIUM_REACHED`. On Linux it is told to sign over
/// ssh only through the agents' proxy in the runtime folder, never the
/// person's own agent, a login shell's profile notwithstanding
/// ([`agents`]). A program exiting with [`PARKED`], or ending any way
/// at all having written its parked file, is
/// started again on the same terminal when woken, with the command named
/// for it from outside if any was (see [`super::name_next`]), else with
/// the one it named itself; one whose wake file stood as it went is
/// restarting, and starts again at once, shown as parked only where
/// that start fails, as does one exiting
/// with [`UNASKED`] or [`UNASKED_BELOW`] or killed by
/// [`UNASKED_SIGNAL`], until it has quit so too often. One exiting with
/// [`GONE`] having written its gone file, its pi host away, is kept as a
/// parked one is and also starts
/// again by itself after [`gone_pause`]. How each run ended, parked,
/// restarting or neither, is said to the holding's journal.
#[expect(
    clippy::too_many_lines,
    reason = "a holder's one life, its first start to its end, reads best whole"
)]
pub async fn hold(
    holding: &Holding<'_>,
    first: Echo,
    ready: impl FnOnce(&Held) -> io::Result<()>,
) -> io::Result<Option<i32>> {
    if holding.command.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "there is nothing to hold: name a program",
        ));
    }
    // Heard from the first, so being told to end while the program starts
    // ends it as well, rather than the holder alone.
    let mut told = Told::listening(holding.ending)?;
    let socket = node::bind(&socket(holding.dir, holding.id))?;
    // How an earlier hold as this id ended says nothing of this one.
    outcome::forget(holding.dir, holding.id);
    let files = Files::fresh(holding.dir, holding.id);
    let (pty, end, starts) = ChildEnd::open(FIRST_SIZE, first)?;
    // The holder keeps the terminal's other end, so a parked program's
    // terminal outlives it and the program starts again on the same one.
    let start = |command: &[String], size: Size| {
        end.start(starting(holding, command, &files)?, size)
            .map_err(|error| not_started(holding.folder, error))
    };
    let running = |child: &tokio::process::Child| child.id().unwrap_or_default();
    let mut command = holding.command.to_vec();
    let waits = holding
        .node
        .and_then(|node| Some((node, turn::resumed(&command)?)));
    let first = match waits {
        Some(_) => None,
        None => Some(start(&command, FIRST_SIZE)?),
    };
    let since = jiff::Timestamp::now().to_string();
    let held = Held {
        id: holding.id.to_owned(),
        command: holding.command.to_vec(),
        folder: holding.folder.to_owned(),
        holder: std::process::id(),
        pid: first
            .as_ref()
            .and_then(tokio::process::Child::id)
            .unwrap_or_default(),
        // One waiting for its turn runs no process yet, and a key wakes
        // it, as a parked one.
        parked: first.is_none(),
        since: since.clone(),
        // No terminal is joined to it yet: the one that started it
        // joins once its record is written. None has left it either,
        // so the time said is its own start, but for one told that its
        // session never had a terminal joined: that says no time, as
        // its own start would read as when a last one left.
        joined: Some(0),
        unjoined_since: (!holding.never_joined).then_some(since),
        windows: Vec::new(),
    };
    let record = Arc::new(Record::write(holding.dir, &held)?);
    ready(&held)?;

    let reading = Reading::of(&pty)?;
    let (_, writing) = pty.into_split();
    let (output, _) = broadcast::channel(OUTPUT_BACKLOG);
    let terminal = Arc::new(Terminal {
        writing: tokio::sync::Mutex::new(writing),
        size: Mutex::new(FIRST_SIZE),
        drawn: output.clone(),
        parked: watch::Sender::new(false),
        running: AtomicU32::new(first.as_ref().map_or(0, running)),
    });
    let shown = Arc::new(Shown {
        modes: Mutex::new(Modes::default()),
        title: Mutex::new(Title::default()),
        output,
        over: watch::Sender::new(false),
        said: Mutex::new(None),
        standing: Mutex::new(None),
        typed: Mutex::new(Vec::new()),
        literal: Mutex::new(false),
        keyed: Mutex::new(false),
        echo: Mutex::new(Vec::new()),
        id: holding.id.to_owned(),
        saying: Mutex::new(None),
        log: logs,
        drew: watch::Sender::new(0),
        tail: Mutex::new(Tail::default()),
    });
    // Said before the program's output is read, so it comes first.
    if first.is_some() {
        shown.says_start();
    }
    let mut reader = tokio::spawn(read_output(reading, shown.clone(), starts));
    let mut joined = JoinSet::new();
    // A terminal may join whether the program runs or is parked.
    let serving = |stream| serve(stream, terminal.clone(), shown.clone(), record.clone());
    let first = match (first, waits) {
        (Some(child), _) => Some(child),
        (None, Some((node, session))) => {
            let mut resuming = Resuming::at(Instant::now());
            let waited = told.before(its_turn(node, &session, &terminal, &shown, &files));
            match joining_until(waited, &socket, &mut joined, &serving).await {
                Some(()) => {
                    resuming.finished("turn");
                    let drawn = shown.drew.subscribe();
                    let child = match start(&command, terminal.size()) {
                        Ok(child) => child,
                        Err(error) => {
                            resuming.finished("start");
                            times_resume(holding, &command, resuming, None);
                            // Kept, as nothing else says why a hold the
                            // node started went.
                            keeps(
                                holding,
                                &Outcome {
                                    id: holding.id.to_owned(),
                                    command: command.clone(),
                                    since: held.since.clone(),
                                    at: jiff::Timestamp::now().to_string(),
                                    code: None,
                                    signal: None,
                                    tail: vec![error.to_string()],
                                    asked: false,
                                    typed: false,
                                    pid: None,
                                    counted: record.counted(),
                                },
                            );
                            return Err(error);
                        }
                    };
                    resuming.finished("start");
                    times_resume(holding, &command, resuming, Some(drawn));
                    terminal.runs(running(&child));
                    record.runs(child.id().unwrap_or_default(), &command);
                    Some(child)
                }
                None => None,
            }
        }
        (None, None) => None,
    };
    // The process its program last ran as, kept with how it ended.
    let mut ran_as = None;
    // Told to end as it waited, it ends having started nothing.
    let last = if let Some(mut child) = first {
        // How many runs in a row have ended with their pi host gone, and
        // when the latest began, which comes with each child started.
        let mut gone_runs = 0u32;
        let mut began = Instant::now();
        // When each recent run that quit unasked ended.
        let mut unasked = Vec::new();
        // How its program last ended, and whether as asked.
        let ended_as = 'held: loop {
            let pid = child.id().unwrap_or_default();
            ran_as = Some(pid).filter(|pid| *pid != 0);
            let run = told.before(child.wait());
            let (status, telling) = match joining_until(run, &socket, &mut joined, &serving).await {
                Some(status) => (status?, false),
                None => (ends(&mut child, pid).await?, true),
            };
            // From its end on, so nothing typed before the next start
            // is shown by the terminal. A Mac's holder holds no end
            // open between the two, and sets no mode at a start.
            #[cfg(not(target_os = "macos"))]
            end.quiet();
            terminal.runs(0);
            // Taken whatever the code, so none is left to a later run; a
            // program exiting so with none written ends, as any other, and
            // so does one whose file a process under it wrote.
            let said = super::read_small(&files.gone);
            let _ = fs::remove_file(&files.gone);
            let exited_gone = status.code() == Some(i32::from(GONE));
            let how = said
                .as_deref()
                .and_then(|said| Gone::heard(said, pid))
                .filter(|_| exited_gone);
            if exited_gone
                && how.is_none()
                && let Some(said) = &said
            {
                // Said on the node's log, since the window ends as on any
                // exit: a wrapper that runs attach without exec passes its
                // 69 on with another pid's file. What the file held is
                // quoted with its escapes, since a program wrote it, and
                // the id escaped as every holder line names it.
                logs(&format!(
                    "mycelium: {} exited {GONE}, but its gone file ({said:?}) doesn't say \
                     {pid} saw its pi host go, so its window ends",
                    holding.id.as_bytes().escape_ascii(),
                ));
            }
            let gone = how.is_some();
            // A quit to park that hung is ended by a signal, which says no
            // code, so the program's word that it parked keeps it so.
            let said_parked = fs::remove_file(&files.parked).is_ok();
            let parking = said_parked || status.code() == Some(PARKED);
            let quit_unasked = !gone && !parking && ended_unasked(status);
            // An end asked for tells the program before its holder, so its
            // mark says so, and only its mark: a terminate signal or a
            // hang-up, as a machine shutting down sends, wasn't asked.
            let marked = files.marked_for(pid);
            let telling = marked || telling;
            // Told to end, a program that parked as it saved stays down.
            if telling || (!gone && !parking && !quit_unasked) {
                ended(holding, pid, &command, How::of(status));
                break (status, marked);
            }
            // One quitting as it starts is parked, saying why, rather than
            // started again forever; its window stays, so the person sees
            // it and a key tries again.
            let too_often = quit_unasked && quits_too_often(&mut unasked, Instant::now());
            gone_runs = gone_runs_after(gone_runs, gone, began.elapsed());
            // Its wake file is taken, quit too often or not, so none is
            // left to read a later park as a restart; but one left beside
            // a quit too often doesn't start it, or a program writing its
            // own would spin. Beside a file gone it is neither looked for
            // nor taken.
            let wake_stood = !gone && restarting(&files.waking);
            // Said only now, since a park and a start made again at once
            // end with the one code, told apart by that wake alone.
            let ending = if wake_stood && status.code() == Some(PARKED) {
                How::Again
            } else {
                How::of(status)
            };
            ended(holding, pid, &command, ending);
            let mut restarting = !gone && !too_often && (wake_stood || quit_unasked);
            // Parked before any window is told so, so a key typed the
            // moment it is told wakes it rather than going to no program.
            let mut parked = (!restarting).then(|| terminal.parks());
            if let Some(how) = how {
                away(&record, &shown, how);
            } else if too_often {
                // Said in the journal too, since no window may be joined to
                // see it, and a terminal's holder has no other log; one
                // joining later is shown it as one is a host away.
                holding.journal.too_often(&TooOften {
                    id: holding.id.to_owned(),
                    realm: holding.realm.to_owned(),
                    program: command.join(" "),
                    quits: UNASKED_MOST + 1,
                    within: UNASKED_WITHIN,
                });
                stands_parked(&record, &shown, UNASKED_LINE);
            } else if !restarting {
                parks(&record, &shown, PARKED_LINE);
            }
            let again = gone.then(|| gone_pause(gone_runs));
            // One that can't start again stays parked, saying why, rather than
            // ending: its session, its window and its next wake are all still
            // here, and a command named again may start.
            // Each start comes with the time it began, so a run's length is
            // always its own, never one from before it.
            (child, began) = loop {
                // Only a parked program woken resumes; one restarting
                // never stopped.
                let mut resuming = None;
                let mut woke = None;
                if !std::mem::take(&mut restarting) {
                    let parked = parked.take().unwrap_or_else(|| terminal.parks());
                    let waking = told.before(woken_within(parked, &terminal, &files, again));
                    // A parked program has saved all it holds, so being told
                    // to end then ends only the holder.
                    let Some(woken) = joining_until(waking, &socket, &mut joined, &serving).await
                    else {
                        break 'held (status, files.marked_for(0));
                    };
                    woke = woken;
                    // What stood until now no longer does, so it isn't drawn
                    // over what the program shows as it starts.
                    resuming = woken.map(|_| Resuming::at(Instant::now()));
                    shown.started();
                    shown.show(FOCUS_OFF);
                }
                // Where its steers land is said again at each park, so what
                // this one said is spent whether a wake or a restart ends it.
                let _ = fs::remove_file(&files.steering);
                // Each is taken, so the program's own never waits for a
                // later start; the one named for it wins. The one its
                // node resumes it by stands in only for the command it
                // ran as, so it never wins over a word the program
                // gave as it parked, as a carry's join is.
                let its_own = named(&files.naming);
                let resumes = named(&files.resuming);
                let ran = turn::resumed(&command);
                let chosen = named(&files.chosen);
                // One named for it is anybody's word of any session.
                let anybodys = chosen.is_some();
                command = chosen.or(its_own).or(resumes).unwrap_or(command);
                // What it counted, it counted of the session it ran.
                let runs = turn::resumed(&command);
                if runs.is_some() && runs != ran && (ran.is_some() || anybodys) {
                    record.names_another();
                }
                // A word that woke it waits its turn, as a first start does,
                // so a word to every session starts a few at a time.
                if woke == Some(Woke::Word)
                    && let Some(node) = holding.node
                    && let Some(session) = turn::resumed(&command)
                {
                    let waited = told.before(its_turn(node, &session, &terminal, &shown, &files));
                    if joining_until(waited, &socket, &mut joined, &serving)
                        .await
                        .is_none()
                    {
                        break 'held (status, files.marked_for(0));
                    }
                    if let Some(resuming) = &mut resuming {
                        resuming.finished("turn");
                    }
                }
                // Heard from before it starts, so its first drawing is.
                let drawn = shown.drew.subscribe();
                let started = start(&command, terminal.size());
                if let Some(mut resuming) = resuming {
                    resuming.finished("start");
                    let drawn = started.is_ok().then_some(drawn);
                    times_resume(holding, &command, resuming, drawn);
                }
                match started {
                    Ok(child) => {
                        terminal.runs(running(&child));
                        break (child, Instant::now());
                    }
                    Err(error) => {
                        parked = Some(terminal.parks());
                        parks(&record, &shown, &unstarted(&error));
                    }
                }
            };
            record.runs(child.id().unwrap_or_default(), &command);
        };
        Some(ended_as)
    } else {
        None
    };
    let code = last.and_then(|(status, _)| status.code());
    let mut ended = Outcome {
        id: holding.id.to_owned(),
        command,
        since: held.since,
        at: jiff::Timestamp::now().to_string(),
        code,
        signal: last.and_then(|(status, _)| status.signal()),
        tail: shown.last_words(),
        asked: asked_of(last, last.is_none() && files.marked_for(0)),
        typed: shown.typed_in(),
        pid: ran_as,
        counted: record.counted(),
    };
    // Kept before the record goes, so nobody asking after the hold finds
    // neither, and again once its last output is read, with its last
    // words among it.
    keeps(holding, &ended);
    // The terminal's other end goes with the program, so its last output
    // ends as it did, then whoever is joined is let go.
    drop(end);
    drop(socket);
    // The record goes first, so the node stops naming this hold before
    // its files go and nothing aims a wake at it in between.
    record.end();
    drop(files);
    if tokio::time::timeout(LAST_WORDS, &mut reader).await.is_err() {
        reader.abort();
    }
    let first = ended.clone();
    ended.tail = shown.last_words();
    ended.typed = shown.typed_in();
    // Only over what it kept first, as a hold started again as its id
    // since keeps its own.
    if ended != first
        && let Err(error) = outcome::rewrite(holding.dir, &first, &ended)
    {
        logs(&format!(
            "mycelium: {} ended, but its last words weren't kept: {error}",
            holding.id.as_bytes().escape_ascii(),
        ));
    }
    // Each window holds what is shown as long as it's joined, so it is
    // told the program is over rather than left to find out, which it
    // never would: a holder told to end would wait out its windows'
    // patience below, half a second of a shutdown's five, for nothing.
    shown.ends();
    drop(shown);
    let _ = tokio::time::timeout(LAST_WORDS, async {
        while joined.join_next().await.is_some() {}
    })
    .await;
    Ok(code)
}

/// Whether a hold whose program last ended as `last`, with whether an
/// end asked for was marked for it then, ended as asked: marked as it
/// ran or was parked, or, `marked` saying so, before its program ever
/// started.
fn asked_of(last: Option<(ExitStatus, bool)>, marked: bool) -> bool {
    last.map_or(marked, |(_, asked)| asked)
}

/// Keeps how the hold `holding` ended, saying on its log where it can't.
fn keeps(holding: &Holding<'_>, ended: &Outcome) {
    if let Err(error) = outcome::write(holding.dir, ended) {
        logs(&format!(
            "mycelium: {} ended, but how wasn't kept: {error}",
            holding.id.as_bytes().escape_ascii(),
        ));
    }
}

/// Waits until the node at `node` gives `session` its turn, or a key typed
/// in a joined window starts it now, each window joining meanwhile told
/// that it waits, and every window told once it is reopening. Only a key
/// starts it sooner: a wake file or a steer is a word sent to it, and a
/// word to every session would start them all at once.
async fn its_turn(node: &Path, session: &str, terminal: &Terminal, shown: &Shown, files: &Files) {
    let mut parked = terminal.parks();
    shown.says(WAITING_LINE);
    tokio::select! {
        () = turn::wait(node, session) => {}
        _ = parked.wait_for(|parked| !*parked) => {}
    }
    // Its turn may have come while it watched for a key.
    terminal.parked.send_replace(false);
    // A wake written as it waited is spent with its turn: left there, it
    // would stand at its next park, and restart it.
    let _ = fs::remove_file(&files.waking);
    shown.says(REOPENING_LINE);
}

/// A resume under way, begun as its wake was seen or its wait for a turn
/// began: each step finished so far, and when the one under way began.
struct Resuming {
    steps: Vec<Took>,
    step_began: Instant,
}

impl Resuming {
    /// A resume begun at `began`.
    fn at(began: Instant) -> Self {
        Self {
            steps: Vec::new(),
            step_began: began,
        }
    }

    /// Finishes the step under way, named `step`, now.
    fn finished(&mut self, step: &str) {
        let now = Instant::now();
        self.steps.push(Took {
            step: step.to_owned(),
            ms: millis(now.saturating_duration_since(self.step_began)),
        });
        self.step_began = now;
    }

    /// Its record, as `session` resumed on `machine`, failed at its last
    /// step where it `failed`.
    fn record(self, session: String, machine: String, failed: bool) -> timings::Record {
        timings::Record {
            at: jiff::Timestamp::now().to_string(),
            act: Act::Resume,
            subject: session,
            from: machine,
            to: None,
            failed: failed
                .then(|| self.steps.last().map(|last| last.step.clone()))
                .flatten(),
            // Its steps' sum, so the whole never reads a millisecond
            // apart from its parts.
            ms: self.steps.iter().map(|took| took.ms).sum(),
            steps: self.steps,
        }
    }
}

/// Keeps how long the resume of the session `command` names, or of the
/// hold where it names none, took, once its program first draws, as
/// `drawn` hears, with a last step `drawn`; where it never draws within
/// [`DRAWN_PATIENCE`], it is kept as failed there, and where it never
/// started, `drawn` being none, as failed at its start. One that drew is
/// kept from a blocking task, so the holder goes on as its program draws;
/// one that never started is kept before this returns, since the holder
/// may end next, and a task left to run would end unrun with it.
fn times_resume(
    holding: &Holding<'_>,
    command: &[String],
    mut resuming: Resuming,
    drawn: Option<watch::Receiver<u64>>,
) {
    let Some(timed) = holding.timed else {
        return;
    };
    let session = turn::resumed(command).unwrap_or_else(|| holding.id.to_owned());
    let log = timed.log.clone();
    let machine = timed.machine.to_owned();
    let Some(mut drawn) = drawn else {
        log.keep_today(&resuming.record(session, machine, true));
        return;
    };
    tokio::spawn(async move {
        // Only the program's own drawing, never the holder's lines nor
        // the echo of what was typed, and none before it started.
        let drew = tokio::time::timeout(DRAWN_PATIENCE, drawn.changed()).await;
        resuming.finished("drawn");
        let record = resuming.record(session, machine, !matches!(drew, Ok(Ok(()))));
        let _ = tokio::task::spawn_blocking(move || log.keep_today(&record)).await;
    });
}

/// How long a program waits to start again by itself once `runs` runs in
/// a row have ended with its pi host gone: [`GONE_AGAIN`] after the
/// first, doubling after each one more, to at most [`GONE_AGAIN_MOST`].
fn gone_pause(runs: u32) -> Duration {
    let doublings = runs.saturating_sub(1).min(GONE_DOUBLINGS);
    GONE_AGAIN
        .saturating_mul(1 << doublings)
        .min(GONE_AGAIN_MOST)
}

/// How many runs in a row have ended with their pi host gone, once one
/// more has ended, `gone` or not, having lasted `lasted`: one that lasted
/// [`GONE_AGAIN_MOST`] counts as the host having been back between.
fn gone_runs_after(runs: u32, gone: bool, lasted: Duration) -> u32 {
    match (gone, lasted < GONE_AGAIN_MOST) {
        (false, _) => 0,
        (true, true) => runs.saturating_add(1),
        (true, false) => 1,
    }
}

/// Whether a program quitting unasked `now` has quit so more than
/// [`UNASKED_MOST`] times within [`UNASKED_WITHIN`], counting `before`,
/// when each recent unasked quit ended. If so, it is parked, and `before`
/// is emptied, so it starts afresh once woken; else `now` is kept among
/// them, and those too old to count are let go.
fn quits_too_often(before: &mut Vec<Instant>, now: Instant) -> bool {
    before.retain(|at| now.saturating_duration_since(*at) < UNASKED_WITHIN);
    if before.len() >= UNASKED_MOST {
        before.clear();
        return true;
    }
    before.push(now);
    false
}

/// More doublings than any pause needs to reach [`GONE_AGAIN_MOST`], so
/// the shift stays far inside a `u32`.
const GONE_DOUBLINGS: u32 = 8;

/// Says to every joined window, and each joining until the program starts
/// again, that the program's pi host is away, or that none by its name has
/// run here since the holder began, as `how` says, with the program's
/// record parked. It stands over whatever the ended run's last output shows after
/// it, as attach saying why it left can be read only once this is said.
fn away(record: &Record, shown: &Shown, how: Gone) {
    stands_parked(
        record,
        shown,
        match how {
            Gone::Away => GONE_LINE,
            Gone::Unseen => UNSEEN_LINE,
        },
    );
}

/// Parks the program in its record, with `line` standing in every
/// joined window and each joining until it starts again.
fn stands_parked(record: &Record, shown: &Shown, line: &'static [u8]) {
    record.parks();
    shown.show(FOCUS_ON);
    shown.stands(line);
}

/// Waits as [`woken`] does, or until `after` has passed, if given: a
/// program whose pi host is gone tries again by itself, as the host may
/// be back. What woke it, or nothing where it tries again by itself,
/// which is no resume.
async fn woken_within(
    parked: watch::Receiver<bool>,
    terminal: &Terminal,
    files: &Files,
    after: Option<Duration>,
) -> Option<Woke> {
    let Some(after) = after else {
        return Some(woken(parked, terminal, &files.waking, &files.steering).await);
    };
    tokio::select! {
        woke = woken(parked, terminal, &files.waking, &files.steering) => Some(woke),
        () = tokio::time::sleep(after) => {
            terminal.parked.send_replace(false);
            None
        }
    }
}

/// Says to the holding's journal that the run of `command` as `pid` ended
/// as `how` says.
fn ended(holding: &Holding<'_>, pid: u32, command: &[String], how: How) {
    holding.journal.ended(&Ended {
        id: holding.id.to_owned(),
        realm: holding.realm.to_owned(),
        pid,
        program: command.join(" "),
        how,
    });
}

/// Whether a program that exited as parked is restarting: one whose
/// wake stood as it went and could be taken away, as a pi handing its
/// window to a pi host leaves it. Who wrote that wake isn't read, nor
/// when, so one a steer or a link wrote at any time in the run counts
/// the same.
/// It starts again at once, with no parked line drawn over its last
/// frame, and a key typed meanwhile reaches what starts rather than
/// being spent as a wake. Any other is parked, and its windows say so.
fn restarting(waking: &Path) -> bool {
    fs::remove_file(waking).is_ok()
}

/// What every joined window shows while its program waits for its turn
/// to resume, a key starting it at once. Focus wakes nothing here, as it
/// does a parked program: a restart opens every window, and each would
/// take its turn as it came in front.
const WAITING_LINE: &[u8] =
    b"\r\nWaiting its turn: sessions come back a few at a time. A key starts it now.\r\n";

/// What every joined window shows once its program's turn comes, or a key
/// starts it, below [`WAITING_LINE`], and what a window joining is shown
/// until the program draws: a program may draw nothing for a while as it
/// comes back, as an attach waiting on a busy pi host does, and a key
/// would otherwise look unheard (19 November).
const REOPENING_LINE: &[u8] =
    b"\r\nReopening it now: it shows itself once it is back, which can take a minute.\r\n";

/// What tests look for in [`REOPENING_LINE`].
#[cfg(test)]
const REOPENING_SAYS: &str = "Reopening it now";

/// What every window joined to a program just started shows, dim, until
/// the program first draws: pi can take minutes to draw on a loaded
/// machine, and its window was left blank all that while, so Joel asked
/// why (25 November). The cursor is kept where the line begins, and it
/// is written with autowrap off, so a narrow window cuts it at its edge
/// rather than wrapping it, and no wrap on the bottom row scrolls where
/// it began away: [`STARTING_CLEARED`] takes it away whole.
const STARTING_LINE: &[u8] =
    b"\x1b7\x1b[?7l\x1b[2mStarting it now: it shows itself once it has started, which can take a minute.\x1b[22m\x1b[?7h";

/// What takes [`STARTING_LINE`] away as its program first draws: the
/// cursor back where the line began, and the screen from there cleared,
/// so the program draws where it would have.
const STARTING_CLEARED: &[u8] = b"\x1b8\x1b[J";

/// What tests look for in [`STARTING_LINE`].
#[cfg(test)]
const STARTING_SAYS: &str = "Starting it now";

/// The most typed while [`STARTING_LINE`] stands that is kept to be told
/// from its echo; past it, an echo takes the line away, as drawing does.
const TYPED_KEPT: usize = 4096;

/// The most echo held back while [`STARTING_LINE`] stands; past it, the
/// line goes, as it does when the program draws.
const ECHO_HELD: usize = 2 * TYPED_KEPT;

/// The keys a terminal echoes only as [`ERASED`]: erase, kill and word
/// erase.
const ERASES: &[u8] = b"\x7f\x15\x17";

/// How a terminal's echo takes back a character erased.
const ERASED: &[u8] = b"\x08 \x08";

/// Where an erasing key was typed, in what [`as_echoed`] keeps: a run of
/// [`ERASED`] there is its echo, and none, as erasing an empty line
/// echoes nothing. Never kept for a byte typed, as the one key it is,
/// delete, is an erasing key.
const ERASING: u8 = 0x7f;

/// The keys a terminal takes without echoing them, as a pty starts it:
/// end of file, and stop and start under flow control.
const UNECHOED: &[u8] = b"\x04\x11\x13";

/// The key that has a terminal take the next one as itself, echoed as
/// `^` and a backspace, which that next key's echo draws over.
const LITERAL_NEXT: u8 = 0x16;

/// What `given` is echoed as by a terminal as a pty starts it: a line
/// end as one `\n`, which [`echoed`] matches with or without its `\r`,
/// another control key as `^` and its letter, an erasing key as
/// [`ERASING`], one of [`UNECHOED`] as nothing, and one after
/// [`LITERAL_NEXT`] as itself. A window gives each key a person presses
/// on its own, so a literal-next key can end one `given` and its key
/// begin the next: `literal` says, as this begins, whether the last key
/// before `given` was one, and is left saying whether its own last is.
/// Only near what Linux's line
/// discipline does: a tab erased echoes plain backspaces, macOS says a
/// status line for ^T, and may echo ^D. Where it's wrong, the echo reads
/// as drawing and the line goes early, with nothing lost.
fn as_echoed(given: &[u8], literal: &mut bool) -> Vec<u8> {
    let mut echo = Vec::with_capacity(given.len());
    for &byte in given {
        if std::mem::take(literal) {
            echoes_as_itself(&mut echo, byte);
            continue;
        }
        match byte {
            b'\r' | b'\n' => echo.push(b'\n'),
            LITERAL_NEXT => {
                echo.extend_from_slice(b"^\x08");
                *literal = true;
            }
            _ if ERASES.contains(&byte) => echo.push(ERASING),
            _ if UNECHOED.contains(&byte) => {}
            _ => echoes_as_itself(&mut echo, byte),
        }
    }
    echo
}

/// Adds to `echo` how a terminal echoes `byte` taken as itself: a tab as
/// itself, another control key as `^` and its letter, delete as `^?`.
fn echoes_as_itself(echo: &mut Vec<u8>, byte: u8) {
    match byte {
        b'\t' => echo.push(byte),
        0..=0x1f => echo.extend_from_slice(&[b'^', byte + 0x40]),
        0x7f => echo.extend_from_slice(b"^?"),
        _ => echo.push(byte),
    }
}

/// How much of `output` begins as the terminal's echo of `typed`, kept as
/// [`as_echoed`] makes it, with erasures only where an erasing key was
/// typed, and what is left of `typed` after it. What follows, from the
/// first byte that isn't an echo of what is still to come back, is the
/// program drawing: erasures nothing typed asked for are its own.
fn echoed(typed: &[u8], output: &[u8]) -> (Vec<u8>, usize) {
    let mut left = typed;
    let mut at = 0;
    while let Some(&byte) = output.get(at) {
        let Some((&next, rest)) = left.split_first() else {
            break;
        };
        if next == ERASING {
            // Kept while its erasures come, as a run may span reads.
            let tail = &output[at..];
            if tail.starts_with(ERASED) {
                at += ERASED.len();
            } else if ERASED.starts_with(tail) {
                // An erasure the read's end cut: what's left of it comes
                // first in the next, with the erasing key's place after.
                let mut kept = ERASED[tail.len()..].to_vec();
                kept.extend_from_slice(left);
                return (kept, output.len());
            } else {
                left = rest;
            }
            continue;
        }
        if next == b'\n' && output[at..].starts_with(b"\r\n") {
            at += 2;
        } else if next == b'\n' && &output[at..] == b"\r" {
            // A line end the read's end cut: its `\n` comes first in the
            // next, and is still to come back.
            at += 1;
            continue;
        } else if next == byte {
            at += 1;
        } else {
            break;
        }
        left = rest;
    }
    (left.to_vec(), at)
}

/// What a parked program's windows say when it couldn't start again.
fn unstarted(error: &io::Error) -> Vec<u8> {
    format!("\r\nIt couldn't start again: {error}. {PARKED_WAKES}\r\n").into_bytes()
}

/// What every window, joined or joining, is told while a program that
/// quit unasked too often is parked rather than started again: one more
/// than [`UNASKED_MOST`] within [`UNASKED_WITHIN`], as a test holds it.
const UNASKED_LINE: &[u8] =
    b"\r\nIt quit unasked 4 times within 60 s, so it's parked. A key starts it again.\r\n";

/// Says the program is parked, in its record and with `line` in every
/// joined window, each asked to say when it comes in front, which wakes
/// the program as a key does. A window joining while it's parked is
/// asked as it's given the modes.
fn parks(record: &Record, shown: &Shown, line: &[u8]) {
    record.parks();
    shown.show(&[FOCUS_ON, line].concat());
}

/// The command a parking program named in `naming`, a JSON list of its
/// program and arguments, taken away once read. One that names nothing a
/// program could be started as is no command, and the last one is kept.
fn named(naming: &Path) -> Option<Vec<String>> {
    let body = fs::read(naming).ok()?;
    let _ = fs::remove_file(naming);
    let command: Vec<String> = serde_json::from_slice(&body).ok()?;
    command
        .first()
        .is_some_and(|program| !program.is_empty())
        .then_some(command)
}

/// Serves each terminal that joins on `socket` until `until` ends,
/// answering what it ended with.
async fn joining_until<T, Serving: Future<Output = ()> + Send + 'static>(
    until: impl Future<Output = T>,
    socket: &node::Socket,
    joined: &mut JoinSet<()>,
    serving: &impl Fn(UnixStream) -> Serving,
) -> T {
    tokio::pin!(until);
    loop {
        tokio::select! {
            ended = &mut until => return ended,
            accepted = socket.accept() => {
                if let Ok(stream) = accepted {
                    joined.spawn(serving(stream));
                }
            }
            Some(_) = joined.join_next(), if !joined.is_empty() => {}
        }
    }
}

/// Waits while the program is `parked`, as [`Terminal::parks`] answered,
/// until a key is typed in a joined terminal, the file `waking` appears,
/// or a steer that wakes it lands in an inbox it named in `steering`,
/// then spends the wake, answering which it was. A key typed since it
/// parked wakes it at once, and counts as the key however else it woke.
async fn woken(
    mut parked: watch::Receiver<bool>,
    terminal: &Terminal,
    waking: &Path,
    steering: &Path,
) -> Woke {
    let steers = Steers::read(steering);
    let (mut watching, mut heard) = steers
        .as_ref()
        .and_then(Watching::of)
        .map_or((None, None), |(watching, heard)| {
            (Some(watching), Some(heard))
        });
    // Looked at once the watch is set, so a steer that landed as the
    // program parked, which no watch heard, wakes it too.
    let mut steered = watching.as_mut().is_some_and(Watching::arm);
    let mut look = tokio::time::interval(WAKE_LOOK);
    while !steered {
        tokio::select! {
            _ = parked.wait_for(|parked| !*parked) => break,
            _ = look.tick() => {
                if waking.exists() {
                    break;
                }
                // An inbox made since, or made again, is watched from now.
                steered = watching.as_mut().is_some_and(Watching::arm);
            }
            event = hearing(&mut heard) => {
                steered = watching
                    .as_mut()
                    .is_some_and(|watching| watching.heard(&event));
            }
        }
    }
    let woke = if terminal.parked.send_replace(false) {
        Woke::Word
    } else {
        Woke::Key
    };
    // The wake is spent once it has woken the program. One that can't be
    // taken away would only wake it again at its next park.
    let _ = fs::remove_file(waking);
    woke
}

/// What woke a parked program.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Woke {
    /// A key typed in a joined window, which starts it now.
    Key,
    /// Its wake file, or a steer landing in an inbox it named: a word
    /// sent to it, which waits its turn where its node gives turns.
    Word,
}

/// What the watch of a parked program's inboxes hears next; never, for a
/// program with none watched.
async fn hearing(heard: &mut Option<mpsc::UnboundedReceiver<Heard>>) -> Heard {
    if let Some(heard) = heard
        && let Some(event) = heard.recv().await
    {
        return event;
    }
    std::future::pending().await
}

/// The longest a program joined at the size it has is kept one column
/// narrower, for one that draws nothing when its size changes.
const NUDGE_HELD: Duration = Duration::from_millis(500);

/// How long the narrower size stands once the program has drawn, so one
/// that was drawing for its own reasons as the nudge came still reads it.
const NUDGE_SEEN: Duration = Duration::from_millis(50);

/// The program's terminal, as every joined terminal shares it. The
/// tests alone kill the program it names as it is dropped (their
/// `Drop` for it, below): a holder that goes leaves its program be.
struct Terminal {
    writing: tokio::sync::Mutex<OwnedWritePty>,
    size: Mutex<Size>,
    /// What the program draws, to know it has drawn since a nudge.
    drawn: broadcast::Sender<Arc<[u8]>>,
    /// Whether the program is parked, so a key typed wakes it.
    parked: watch::Sender<bool>,
    /// The program running, which leads a session and group of its own
    /// ([`on_end`]), or 0 while none runs.
    running: AtomicU32,
}

impl Terminal {
    /// Says `pid` runs now, 0 once none does, so the word of a new size
    /// never goes to a group whose leader has gone.
    fn runs(&self, pid: u32) {
        self.running.store(pid, std::sync::atomic::Ordering::SeqCst);
    }

    /// Tells the program running that its size changed, as a terminal it
    /// had for its own would. Its whole group is told, as a terminal tells
    /// what runs in front, and one already gone is told nothing.
    fn tells_size(&self) {
        let pid = self.running.load(std::sync::atomic::Ordering::SeqCst);
        if let Some(group) = i32::try_from(pid).ok().and_then(Pid::from_raw) {
            let _ = kill_process_group(group, rustix::process::Signal::WINCH);
        }
    }

    /// Wakes a parked program, answering whether it was parked: the key
    /// that woke it is then not the program's to read.
    fn wakes(&self) -> bool {
        self.parked.send_if_modified(std::mem::take)
    }

    /// Parks the program, so a key typed from now wakes it, answering
    /// what hears that wake. It is parked before any window is told so,
    /// as a key typed the moment one is told would otherwise reach no
    /// program and wake nothing, as one did on a loaded builder on 22
    /// November.
    fn parks(&self) -> watch::Receiver<bool> {
        let parked = self.parked.subscribe();
        self.parked.send_replace(true);
        parked
    }

    /// Whether the program is parked.
    fn is_parked(&self) -> bool {
        *self.parked.borrow()
    }

    /// The size the program was last given.
    fn size(&self) -> Size {
        *self.size.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives the program `size`. A terminal joining at the size the program
    /// already has nudges it one column narrower first, so the program is
    /// told of a change and draws itself again, as dtach's redraw does.
    /// A program reads its size once it is told it changed, and one told
    /// twice before it looks finds the size it had and draws nothing new,
    /// as pi does, so the narrower size stands until the program has drawn
    /// since.
    async fn resize(&self, size: Size, joining: bool) -> io::Result<()> {
        let writing = self.writing.lock().await;
        let was = std::mem::replace(
            &mut *self.size.lock().unwrap_or_else(PoisonError::into_inner),
            size,
        );
        if joining && was == size {
            let narrower = Size {
                cols: size.cols.saturating_sub(1).max(1),
                ..size
            };
            let mut drawn = self.drawn.subscribe();
            writing
                .resize(size_of(narrower))
                .map_err(io::Error::other)?;
            self.tells_size();
            let _ = tokio::time::timeout(NUDGE_HELD, async {
                // Drawing too much to keep up with, or ended, it has drawn
                // all the same.
                let _ = drawn.recv().await;
                tokio::time::sleep(NUDGE_SEEN).await;
            })
            .await;
        }
        writing.resize(size_of(size)).map_err(io::Error::other)?;
        self.tells_size();
        Ok(())
    }
}

/// What the program shows, and the modes it asked for and the title it
/// set in showing it, as every joined terminal takes them.
struct Shown {
    modes: Mutex<Modes>,
    /// Only ever taken while `modes` is held, so the two are read as one.
    title: Mutex<Title>,
    output: broadcast::Sender<Arc<[u8]>>,
    /// Whether the program has shown all it will, its last output read.
    over: watch::Sender<bool>,
    /// What the holder said that nothing has been shown over since, as
    /// that the program waits for its turn, so a window joining is told,
    /// as nothing else it is shown says so. Only ever taken while `modes`
    /// is held, so a window joining is never told it once drawn over.
    said: Mutex<Option<&'static [u8]>>,
    /// What the holder said that a window joining is told until the program
    /// starts again, whatever is shown meanwhile, as that its pi host is
    /// away. Only ever taken while `modes` is held, as `said` is.
    standing: Mutex<Option<&'static [u8]>>,
    /// What windows typed while [`STARTING_LINE`] stands that the
    /// terminal's echo hasn't shown back yet, so an echo isn't taken for
    /// the program drawing. Only ever taken while `modes` is held.
    typed: Mutex<Vec<u8>>,
    /// Whether the last key typed into `typed` was [`LITERAL_NEXT`], so
    /// the key given after it is kept as itself. Only ever taken while
    /// `modes` is held.
    literal: Mutex<bool>,
    /// Whether a window gave the program any key while [`STARTING_LINE`]
    /// stood, one a terminal echoes as nothing too, so the log quotes
    /// none of what came: a program reading keys itself may draw any of
    /// them. Only ever taken while `modes` is held.
    keyed: Mutex<bool>,
    /// The echo of what was typed, held back while [`STARTING_LINE`]
    /// stands and passed on just after [`STARTING_CLEARED`], so no echoed
    /// line end scrolls the line from where the cursor goes back to, and
    /// the screen ends as it would have with no line. Only ever taken
    /// while `modes` is held.
    echo: Mutex<Vec<u8>>,
    /// The hold's id, as the node's log names what it says of it.
    id: String,
    /// When [`STARTING_LINE`] was said, so the log says how long it stood.
    /// Only ever taken while `modes` is held.
    saying: Mutex<Option<Instant>>,
    /// Where what the holder says of the starting line goes: [`logs`], the
    /// node's log, but for a test, which reads what was said.
    log: fn(&str),
    /// How many times the program has drawn, more than the echo of what
    /// was typed, so a resume is timed to its first drawing and never to
    /// a line of the holder's own.
    drew: watch::Sender<u64>,
    /// The last of the program's output, kept so how its hold ended can
    /// say what it showed last ([`outcome`]).
    tail: Mutex<Tail>,
}

/// The most of what took [`STARTING_LINE`] away that the log quotes.
const SHOWN_LOGGED: usize = 48;

/// What the node's log says of `id`'s [`STARTING_LINE`] going after it
/// `stood`, as `why`, quoting the start of what was `shown` with its
/// escapes, since a program wrote it, or saying it quotes none where
/// nothing is, as once keys were typed. The id is escaped too, as
/// `holder --id` takes any words.
fn starting_line_went(id: &str, stood: Duration, why: &str, shown: Option<&[u8]>) -> String {
    let id = id.as_bytes().escape_ascii();
    match shown {
        Some(shown) => format!(
            "mycelium: {id}'s starting line went after {stood:?}, as {why}: \"{}\"",
            shown[..shown.len().min(SHOWN_LOGGED)].escape_ascii()
        ),
        None => format!(
            "mycelium: {id}'s starting line went after {stood:?}, as {why}, \
             unquoted as keys were typed"
        ),
    }
}

/// Says `line` on the node's log, the holder's stderr, as `main`'s
/// `tell!` does: in one write, so another holder's line can't split it,
/// and never panicking, as a hold outlives whatever read the log.
fn logs(line: &str) {
    crate::lines::tell(line);
}

impl Shown {
    /// Says the program has shown all it will, so each joined window is
    /// given what's left of it and let go.
    fn ends(&self) {
        // One ending before it drew leaves nothing saying it starts.
        self.unsays_start("it ended", Some(b""));
        self.over.send_replace(true);
    }

    /// Whether a key was typed in it, after which nothing it showed is
    /// kept.
    fn typed_in(&self) -> bool {
        self.tail
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .was_typed()
    }

    /// The last lines the program showed, as a terminal shows them.
    fn last_words(&self) -> Vec<String> {
        self.tail
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .lines()
    }

    /// Passes `bytes` to every joined terminal, reading them for modes
    /// and a title. While a line stands, it is passed again after them,
    /// with focus reporting on: the ended run's last output may be read
    /// only after the line was said, and attach's leaving the alternate
    /// screen and focus reporting would otherwise hide it from a window
    /// already joined, and leave a focus there waking nothing.
    ///
    /// Whether any of `bytes` was more than the echo of what was typed,
    /// which, of the program's output, is it drawing.
    fn show(&self, bytes: &[u8]) -> bool {
        self.shows(bytes, false)
    }

    /// Shows `bytes` the program wrote, as [`Self::show`] does, keeping
    /// what it drew among its last words, the echo of what was typed left
    /// out, as the log leaves it out.
    fn showed(&self, bytes: &[u8]) -> bool {
        self.shows(bytes, true)
    }

    /// Shows `bytes`, kept among the program's last words where `its`.
    fn shows(&self, bytes: &[u8], its: bool) -> bool {
        // Past the bound, what came is the echo of what was typed, which
        // `unsays_start` never quotes, as a key was typed to be echoed:
        // it alone decides what the log quotes.
        let (echo, why) = match self.holds_echo(bytes) {
            Some(echo) => (echo, "its program drew"),
            None => (0, "more echo came than it holds"),
        };
        // A read that is only echo leaves the line standing.
        let drew = echo == 0 || echo < bytes.len();
        if drew {
            if its {
                self.tail
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .keep(&bytes[echo..]);
            }
            self.unsays_start(why, Some(&bytes[echo..]));
            self.passes(&bytes[echo..], None);
        }
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        let standing = *self.standing.lock().unwrap_or_else(PoisonError::into_inner);
        drop(modes);
        if let Some(line) = standing {
            self.passes(FOCUS_ON, None);
            self.passes(line, None);
        }
        drew
    }

    /// Holds back as much of `bytes`, the program's output, as begins as
    /// the echo of what was typed while [`STARTING_LINE`] stands
    /// ([`echoed`]), as a key typed into a window still blank is, and
    /// says how much, or nothing where more echo came than it holds.
    /// Held under the lock the line is taken away under, so none is held
    /// once the line is gone.
    fn holds_echo(&self, bytes: &[u8]) -> Option<usize> {
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        let said = *self.said.lock().unwrap_or_else(PoisonError::into_inner);
        if said != Some(STARTING_LINE) {
            return Some(0);
        }
        let mut typed = self.typed.lock().unwrap_or_else(PoisonError::into_inner);
        let mut echo = self.echo.lock().unwrap_or_else(PoisonError::into_inner);
        let (left, length) = echoed(&typed, bytes);
        if echo.len() + length > ECHO_HELD {
            return None;
        }
        *typed = left;
        echo.extend_from_slice(&bytes[..length]);
        drop(echo);
        drop(typed);
        drop(modes);
        Some(length)
    }

    /// Keeps what a window gave the program while [`STARTING_LINE`]
    /// stands, so the terminal's echo of it is told apart from drawing.
    fn keeps_typed(&self, given: &[u8]) {
        if !given.is_empty() {
            // Its echo, or the program's drawing of it, may follow.
            self.tail
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .typed();
        }
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        let said = *self.said.lock().unwrap_or_else(PoisonError::into_inner);
        if said == Some(STARTING_LINE) {
            let mut typed = self.typed.lock().unwrap_or_else(PoisonError::into_inner);
            let mut literal = self.literal.lock().unwrap_or_else(PoisonError::into_inner);
            let room = TYPED_KEPT.saturating_sub(typed.len());
            typed.extend(as_echoed(given, &mut literal).into_iter().take(room));
            if !given.is_empty() {
                *self.keyed.lock().unwrap_or_else(PoisonError::into_inner) = true;
            }
        }
        drop(modes);
    }

    /// Takes [`STARTING_LINE`] away from every joined window while it
    /// stands, and passes on the echo held back behind it. The check, the
    /// claim and the sending are one step under the lock a window joins
    /// under, so it is taken away once however many ask, and no window
    /// joins between them to be told it. Said on the node's log, with
    /// `why` and the start of what was `shown`, as a line gone too soon,
    /// say as a login shell's own files set a title, is otherwise silent.
    /// Once a key was typed while the line stood, nothing `shown` is
    /// quoted: where the echo is read wrong, or its program draws a key
    /// again, what came holds a key the person pressed, and the log keeps
    /// none of them. The log is written once the locks are let go, so no
    /// lock is held across a write that may wait.
    fn unsays_start(&self, why: &str, shown: Option<&[u8]>) {
        let mut modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut said = self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let mut went = None;
        if *said == Some(STARTING_LINE) {
            *said = None;
            let stood = self
                .saying
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take()
                .map_or(Duration::ZERO, |at| at.elapsed());
            self.typed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clear();
            *self.literal.lock().unwrap_or_else(PoisonError::into_inner) = false;
            let echo =
                std::mem::take(&mut *self.echo.lock().unwrap_or_else(PoisonError::into_inner));
            let keyed =
                std::mem::take(&mut *self.keyed.lock().unwrap_or_else(PoisonError::into_inner));
            let quoted = shown.filter(|_| !keyed);
            went = Some(starting_line_went(&self.id, stood, why, quoted));
            // Neither a mode nor a title, so it needn't be read as `passes` does.
            let _ = self.output.send(Arc::from(STARTING_CLEARED));
            if !echo.is_empty() {
                modes.saw(&echo);
                self.title
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .saw(&echo);
                let _ = self.output.send(Arc::from(echo));
            }
        }
        drop(said);
        drop(modes);
        if let Some(line) = went {
            (self.log)(&line);
        }
    }

    /// Passes [`STARTING_LINE`] to every joined terminal, and to each
    /// joining until the program draws. It isn't read for modes, as
    /// `passes` reads what it passes: the autowrap it turns off and on
    /// again is the holder's, which a window joining isn't to be given.
    fn says_start(&self) {
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        *self.said.lock().unwrap_or_else(PoisonError::into_inner) = Some(STARTING_LINE);
        *self.saying.lock().unwrap_or_else(PoisonError::into_inner) = Some(Instant::now());
        let _ = self.output.send(Arc::from(STARTING_LINE));
        drop(modes);
    }

    /// Passes the holder's own `line` to every joined terminal, and to
    /// each joining until anything else is shown.
    fn says(&self, line: &'static [u8]) {
        self.unsays_start("the holder said another line", Some(line));
        self.passes(line, Some(line));
    }

    /// Passes the holder's own `line` to every joined terminal, and to
    /// each joining until the program starts again.
    fn stands(&self, line: &'static [u8]) {
        self.unsays_start("the holder said a line that stands", Some(line));
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        *self.standing.lock().unwrap_or_else(PoisonError::into_inner) = Some(line);
        drop(modes);
        self.passes(line, None);
    }

    /// Says the program is starting again, so what the holder said would
    /// stand until then is no longer told to a window joining, nor drawn
    /// again over what it shows.
    fn started(&self) {
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        *self.standing.lock().unwrap_or_else(PoisonError::into_inner) = None;
        drop(modes);
    }

    /// Passes `bytes` to every joined terminal, reading them for modes
    /// and a title, with what a terminal joining is told after them.
    fn passes(&self, bytes: &[u8], standing: Option<&'static [u8]>) {
        let mut modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        modes.saw(bytes);
        self.title
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .saw(bytes);
        *self.said.lock().unwrap_or_else(PoisonError::into_inner) = standing;
        // With nobody joined there is nobody to show it to.
        let _ = self.output.send(Arc::from(bytes));
    }

    /// Whether the program asked to be told when its window gains and
    /// loses focus, or the holder did while it's parked.
    fn reports_focus(&self) -> bool {
        self.modes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_set(1004)
    }

    /// What a terminal joining now is given first, and its share of all
    /// that is shown after. Both are had under the lock `show` takes, so
    /// no mode or title is missed between them, or given twice. The title
    /// comes after the modes, as it is no mode.
    fn join(&self) -> (Vec<u8>, broadcast::Receiver<Arc<[u8]>>) {
        let modes = self.modes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut first = modes.restored();
        first.extend(
            self.title
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .restored(),
        );
        let said = *self.said.lock().unwrap_or_else(PoisonError::into_inner);
        let standing = *self.standing.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(line) = standing.filter(|line| said != Some(*line)) {
            first.extend_from_slice(line);
        }
        if let Some(line) = said {
            first.extend_from_slice(line);
        }
        (first, self.output.subscribe())
    }
}

/// One joined terminal: it is given the program's modes, what it types
/// goes to the program, and the program's output comes back, until
/// either side ends. A terminal that falls so far behind that it misses
/// output is caught up as one joining is: given the modes again, and the
/// program nudged to draw itself whole, since what it missed would
/// otherwise leave a gap on its screen that nothing fills, such as a
/// typed letter the program had and the window never showed.
async fn serve(
    stream: UnixStream,
    terminal: Arc<Terminal>,
    shown: Arc<Shown>,
    record: Arc<Record>,
) {
    let (modes, mut output) = shown.join();
    let (mut reading, mut writing) = stream.into_split();
    let typing = async {
        let mut joining = true;
        // Its window leaves the record however the terminal goes.
        let mut window = Joined {
            record: &record,
            key: None,
        };
        // It leaves the record's count as its window does.
        let mut sat = None;
        while let Ok(Some(said)) = Said::read(&mut reading).await {
            let done = match said {
                Said::Typed(bytes) => typed(&terminal, &shown, bytes).await,
                Said::Size(size) => {
                    sat.get_or_insert_with(|| Sat::at(&record));
                    terminal.resize(size, std::mem::take(&mut joining)).await
                }
                Said::Window(said) => {
                    window.is(said);
                    Ok(())
                }
            };
            if done.is_err() {
                return;
            }
        }
    };
    let showing = async {
        if writing.write_all(&modes).await.is_err() {
            return;
        }
        let mut over = shown.over.subscribe();
        loop {
            let received = tokio::select! {
                // What was shown before the program was over goes first.
                biased;
                received = output.recv() => Some(received),
                _ = over.wait_for(|over| *over) => None,
            };
            let Some(received) = received else {
                showing_the_rest(&mut output, &mut writing).await;
                return;
            };
            match received {
                Ok(bytes) => {
                    if writing.write_all(&bytes).await.is_err() {
                        return;
                    }
                }
                Err(broadcast::error::RecvError::Lagged(missed)) => {
                    // Said on the node's log, as a window that fell behind
                    // is a stall worth finding, never a silent gap. The id
                    // is copied out first, so the record isn't held while
                    // the log is written.
                    let id = record.kept().held.id.clone();
                    logs(&format!(
                        "mycelium: a window of {} fell {missed} pieces of output behind, \
                         so its program draws it whole again",
                        id.as_bytes().escape_ascii()
                    ));
                    // What is still waiting is older than the redraw to
                    // come, so it is let go with what was missed.
                    let (modes, caught) = shown.join();
                    output = caught;
                    if writing.write_all(&modes).await.is_err()
                        || terminal.resize(terminal.size(), true).await.is_err()
                    {
                        return;
                    }
                }
                Err(broadcast::error::RecvError::Closed) => return,
            }
        }
    };
    tokio::select! {
        () = typing => {}
        () = showing => {}
    }
}

/// Gives a window what was shown and it hasn't had yet, the program over,
/// so its last words reach it before it's let go. A window that fell
/// behind as the program ended is given what's left after what it missed.
async fn showing_the_rest(
    output: &mut broadcast::Receiver<Arc<[u8]>>,
    writing: &mut (impl AsyncWriteExt + Unpin),
) {
    loop {
        match output.try_recv() {
            Ok(bytes) => {
                if writing.write_all(&bytes).await.is_err() {
                    return;
                }
            }
            Err(broadcast::error::TryRecvError::Lagged(_)) => {}
            Err(_) => return,
        }
    }
}

/// Takes what a window typed. A parked program is woken by a key or by
/// its window coming in front, and what woke it isn't the program's to
/// read; a window going behind wakes nothing. A running program is given
/// what was typed, without the focus reports it didn't ask for, which
/// it would read as keys.
async fn typed(terminal: &Terminal, shown: &Shown, bytes: Vec<u8>) -> io::Result<()> {
    let (gained, rest) = focus_of(&bytes);
    if terminal.is_parked() {
        if gained || !rest.is_empty() {
            terminal.wakes();
        }
        return Ok(());
    }
    let given = if shown.reports_focus() { bytes } else { rest };
    if given.is_empty() {
        return Ok(());
    }
    let mut writing = terminal.writing.lock().await;
    // Kept under the lock it's written under, so windows typing at once
    // are kept in the order they're written, and before, so no echo of
    // it comes back first.
    shown.keeps_typed(&given);
    writing.write_all(&given).await
}

/// Passes the program's output to every joined terminal until it ends.
async fn read_output(mut reading: Reading, shown: Arc<Shown>, starts: impl Again) {
    let mut buffer = vec![0u8; 8192];
    // A terminal whose program has gone reads as an error on Linux and as
    // its end elsewhere; there is no more unless a start opens it again.
    loop {
        match reading.read(&mut buffer).await {
            Ok(read) if read > 0 => {
                if shown.showed(&buffer[..read]) {
                    shown.drew.send_modify(|drawings| *drawings += 1);
                }
            }
            _ => {
                if !starts.again().await {
                    return;
                }
                reading.started();
            }
        }
    }
}

/// The terminal's parent end, as the program's output is read from it,
/// watched afresh at each start. Once the child end closes, the parent
/// end reads as ended to a watch begun before then, for good: a start
/// that opens the child end again leaves such a watch finding it ready
/// with nothing to read, at every turn. A watch begun after the start
/// waits for what the program shows.
struct Reading {
    parent: OwnedFd,
    watched: Option<AsyncFd<OwnedFd>>,
}

impl Reading {
    fn of(pty: &pty_process::Pty) -> io::Result<Self> {
        let parent = pty.as_fd().try_clone_to_owned()?;
        let watched = Some(watching(&parent)?);
        Ok(Self { parent, watched })
    }

    /// Watches the parent end afresh, as a start has opened its child end
    /// again. One that can't be watched reads as ended until the next,
    /// said on the holder's log, as output nobody sees is a gap worth
    /// finding.
    fn started(&mut self) {
        // The old watch goes first, so the two never overlap.
        self.watched = None;
        self.watched = watching(&self.parent)
            .inspect_err(|error| {
                logs(&format!(
                    "mycelium: a holder can't watch its terminal, so what this start \
                     shows goes unseen: {error}"
                ));
            })
            .ok();
    }

    /// Reads what the program shows into `buffer`, nothing once the
    /// terminal reads as ended to this watch.
    async fn read(&self, buffer: &mut [u8]) -> io::Result<usize> {
        let Some(watched) = &self.watched else {
            return Err(io::ErrorKind::NotConnected.into());
        };
        loop {
            let mut ready = watched.readable().await?;
            let ended = ready.ready().is_read_closed();
            match ready.try_io(|fd| Ok(rustix::io::read(fd, &mut *buffer)?)) {
                Ok(read) => return read,
                // Ended with nothing to read, it stays ended to this watch,
                // however long the program runs on an end opened again.
                Err(_) if ended => return Ok(0),
                Err(_) => {}
            }
        }
    }
}

/// Watches a copy of the terminal's parent end, from now on.
fn watching(parent: &OwnedFd) -> io::Result<AsyncFd<OwnedFd>> {
    let copy = parent.try_clone()?;
    // SAFETY: an `OwnedFd` is open, owned and the same descriptor for as
    // long as it lives, and the watch owns this one until it is dropped,
    // as `register` asks.
    #[expect(unsafe_code, reason = "tokio watches a descriptor only by register")]
    let watched = unsafe { AsyncFd::register(copy) };
    watched.map_err(|refused| refused.into_parts().1)
}

// The terminal's child end, which each start of the program is given,
// kept as its platform keeps it: Linux's in `kept`, macOS's in
// `reopened`. Each opens the terminal with its child end, answering what
// tells the reader of the program's output of each start.
#[cfg(not(target_os = "macos"))]
use kept::ChildEnd;
#[cfg(target_os = "macos")]
use reopened::ChildEnd;

/// What the reader of the program's output is told of each start by, as
/// each platform's child end tells it.
trait Again: Send + 'static {
    /// Whether output may come once the terminal has read as ended.
    fn again(&self) -> impl Future<Output = bool> + Send;
}

/// The child end as Linux has it: a program starts on the same end again
/// and again, and the holder keeping it open is what keeps a parked
/// program's terminal.
#[cfg(not(target_os = "macos"))]
mod kept {
    use std::io;
    use std::os::fd::AsFd;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::{Again, Echo, Size, on_end, size_of};

    /// The terminal's child end, open for as long as the holder holds it.
    pub(super) struct ChildEnd {
        pts: pty_process::Pts,
        /// The modes the end had as it was opened, none where they
        /// could not be read.
        modes: Option<rustix::termios::Termios>,
        /// Whether the start being made sets the echo off: a start
        /// was made on the end before, so this one starts its
        /// program again, or the holder was told the echo is off
        /// from the first.
        started: AtomicBool,
    }

    impl ChildEnd {
        /// Opens a terminal at `size`, answering its parent end, its child
        /// end kept open for every start, and that output never comes once
        /// it has read as ended. Its `first` start finds the echo as
        /// whoever started the holder said, and told it is off the
        /// end has it off from here. A key typed while that start
        /// waits its turn is dropped, shown by nothing whatever the
        /// echo; what this covers is what is typed once that wait is
        /// over, until the start sets the modes itself.
        pub(super) fn open(size: Size, first: Echo) -> io::Result<(pty_process::Pty, Self, Never)> {
            use rustix::termios::{LocalModes, OptionalActions, tcsetattr};
            let (pty, pts) = pty_process::open().map_err(io::Error::other)?;
            pty.resize(size_of(size)).map_err(io::Error::other)?;
            let modes = rustix::termios::tcgetattr(&pts).ok();
            if let (Echo::Off, Some(opened)) = (first, &modes) {
                let mut quiet = opened.clone();
                quiet
                    .local_modes
                    .remove(LocalModes::ECHO | LocalModes::ECHONL);
                // One that takes no modes is left as it is, as at a start.
                let _ = tcsetattr(&pts, OptionalActions::Now, &quiet);
            }
            let started = AtomicBool::new(first == Echo::Off);
            let end = Self {
                pts,
                modes,
                started,
            };
            Ok((pty, end, Never))
        }

        /// Starts `command` on the end at `size`, which the end, never
        /// closed, keeps from the last start. Its modes it keeps too,
        /// so they are set as they were when it was opened: a program
        /// ended by a signal put nothing back, and one that had the
        /// terminal hand each key over as typed left the next start
        /// one that read no line (our council 000135 of 10 December
        /// 2026). What was typed and not read is kept, as it was
        /// before: a person types on while a program starts again.
        ///
        /// Its echo alone is set off at every start after the first,
        /// and at the first where the holder was told so
        /// ([`Echo::Off`]). A program that draws each key itself, ended and started
        /// again as a session moved in place is, takes a while to
        /// turn the echo off again, and a terminal set echoing
        /// meanwhile showed every key typed in that while as stray
        /// words in the person's window, which nothing draws over.
        /// What the last run left says nothing of it: the runtime
        /// under a pi sets the modes it found at its own start again
        /// as it exits, so one that drew its own keys throughout left
        /// the echo on (a run of 10 December 2026), and until then
        /// the echo was kept off only where it was left off. A start
        /// after the first is most often the same hold's program
        /// coming back, since a holder starts again only after an
        /// end it starts again on ([`super::hold`]); but it runs the
        /// command its program named, or one named for it, where
        /// there is one, and that one starts with the echo off too.
        /// The cost: a program that reads by the line and sets no
        /// modes of its own, started after the first, a shell named
        /// to run next among them, reads each line and shows none of
        /// it. Where the modes couldn't be read as the terminal was
        /// opened none is set at any start.
        pub(super) fn start(
            &self,
            command: tokio::process::Command,
            _size: Size,
        ) -> io::Result<tokio::process::Child> {
            use rustix::termios::{LocalModes, OptionalActions, tcsetattr};
            let again = self.started.swap(true, Ordering::SeqCst);
            if let Some(opened) = &self.modes {
                let mut modes = opened.clone();
                if again {
                    modes
                        .local_modes
                        .remove(LocalModes::ECHO | LocalModes::ECHONL);
                }
                // A terminal that takes no modes starts its program
                // as it is, which is what every start did before.
                let _ = tcsetattr(&self.pts, OptionalActions::Now, &modes);
            }
            on_end(command, self.pts.as_fd())
        }

        /// Sets the end's echo off, as the program on it has ended,
        /// and leaves every other mode as that program left it. A
        /// program that draws each key itself may put the echo back
        /// as it ends, and the echo was set off only as the next
        /// start began: what reached the terminal between the two,
        /// as what is typed behind the key that wakes a parked
        /// program, one waiting its turn after a park among them,
        /// was shown in the person's window as stray words. It is
        /// kept for the program started next still, whichever that
        /// is, and no longer shown. What that run
        /// started that outlives it reads the same terminal still,
        /// and finds its echo off from here. A terminal whose modes
        /// can't be read or set is left as it is.
        pub(super) fn quiet(&self) {
            use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
            if let Ok(mut modes) = tcgetattr(&self.pts) {
                modes
                    .local_modes
                    .remove(LocalModes::ECHO | LocalModes::ECHONL);
                let _ = tcsetattr(&self.pts, OptionalActions::Now, &modes);
            }
        }
    }

    /// No start opens the terminal again, as its child end stays open
    /// until the program is done.
    pub(super) struct Never;

    impl Again for Never {
        /// Never: the terminal reads as ended only once the holder has let
        /// the child end go.
        fn again(&self) -> impl Future<Output = bool> + Send {
            std::future::ready(false)
        }
    }
}

/// The child end as macOS has it: it takes a terminal away from whatever
/// holds it once its session's leader ends, and pty-process starts on a
/// borrowed end only elsewhere, so each start opens the end again by its
/// name, as `pty_process::open` opens it.
#[cfg(target_os = "macos")]
mod reopened {
    use std::io;
    use std::os::fd::AsFd;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use super::{Again, Echo, Size, on_end, size_of};

    /// The terminal's child end by its name, opened anew at each start.
    pub(super) struct ChildEnd {
        named: std::ffi::CString,
        starts: Arc<Starts>,
    }

    impl ChildEnd {
        /// Opens a terminal at `size`, answering its parent end, its child
        /// end by name, closed until a start opens it anew, and each start
        /// as the reader of its output is told of it. No modes are
        /// set on it at any start, so what was said of its `first`
        /// start's echo changes nothing here.
        pub(super) fn open(
            size: Size,
            _first: Echo,
        ) -> io::Result<(pty_process::Pty, Self, Arc<Starts>)> {
            let (pty, pts) = pty_process::open().map_err(io::Error::other)?;
            // Sized while its child end is still open, as a start opens it
            // anew at its own size.
            pty.resize(size_of(size)).map_err(io::Error::other)?;
            let named = rustix::termios::ttyname(&pts, Vec::new())?;
            let starts = Arc::new(Starts::default());
            let end = Self {
                named,
                starts: starts.clone(),
            };
            Ok((pty, end, starts))
        }

        /// Starts `command` on the end opened anew at `size`, since macOS
        /// forgets a terminal's size once nothing holds its child end.
        pub(super) fn start(
            &self,
            command: tokio::process::Command,
            size: Size,
        ) -> io::Result<tokio::process::Child> {
            use rustix::fs::{Mode, OFlags};
            let flags = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
            let opened = rustix::fs::open(self.named.as_c_str(), flags, Mode::empty())?;
            rustix::termios::tcsetwinsize(
                &opened,
                rustix::termios::Winsize {
                    ws_row: size.rows,
                    ws_col: size.cols,
                    ws_xpixel: 0,
                    ws_ypixel: 0,
                },
            )?;
            // The program holds its own copies, so this one goes once it
            // has started, as the end then closes with the program.
            let child = on_end(command, opened.as_fd())?;
            self.starts.started.notify_one();
            Ok(child)
        }
    }

    /// The end goes as the holder is done with its program, so the reader
    /// of its output is told no start is coming, rather than waiting out
    /// its last words for one.
    impl Drop for ChildEnd {
        fn drop(&mut self) {
            self.starts.over.store(true, Ordering::SeqCst);
            self.starts.started.notify_one();
        }
    }

    /// Each start of the program, as the reader of its output is told of it.
    #[derive(Default)]
    pub(super) struct Starts {
        started: tokio::sync::Notify,
        /// Whether the holder is done starting the program.
        over: AtomicBool,
    }

    impl Again for Arc<Starts> {
        /// Once the program starts again, on its end opened anew, and never
        /// once the holder is done starting it.
        async fn again(&self) -> bool {
            if self.over.load(Ordering::SeqCst) {
                return false;
            }
            // Being done tells it as a start does, so it's heard here too.
            self.started.notified().await;
            !self.over.load(Ordering::SeqCst)
        }
    }
}

fn size_of(size: Size) -> pty_process::Size {
    pty_process::Size::new(size.rows, size.cols)
}

/// The record beside a holder's socket, written again as windows join and
/// leave, and taken away once the holder ends or is dropped.
struct Record {
    path: PathBuf,
    staged: PathBuf,
    kept: Mutex<Kept>,
}

/// What the record says, and each joined window by its terminal's key.
struct Kept {
    held: Held,
    windows: Vec<(u64, Window)>,
    next: u64,
    ended: bool,
    /// Whether a change couldn't be written and none has been written
    /// whole since, so the file says what an earlier one did.
    stale: bool,
}

/// What the log says as a record is first left unwritten. `id` is
/// escaped, as `holder --id` takes any words.
fn unwritten_line(id: &str, error: &io::Error) -> String {
    let id = id.as_bytes().escape_ascii();
    format!(
        "mycelium: {id}'s record couldn't be written, so it may say what it last \
         did until a change is written: {error}"
    )
}

/// What the log says once a record left unwritten is written whole.
fn rewritten_line(id: &str) -> String {
    let id = id.as_bytes().escape_ascii();
    format!("mycelium: {id}'s record is written again, whole")
}

impl Record {
    fn write(dir: &Path, held: &Held) -> io::Result<Self> {
        let record = Self {
            path: dir.join(format!("{}.json", held.id)),
            staged: dir.join(format!(".{}.json.tmp", held.id)),
            kept: Mutex::new(Kept {
                held: held.clone(),
                windows: Vec::new(),
                next: 0,
                ended: false,
                stale: false,
            }),
        };
        record.save(&record.kept())?;
        Ok(record)
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Writes the record whole, through a staged file renamed into place,
    /// unless the holder has ended.
    fn save(&self, kept: &Kept) -> io::Result<()> {
        if kept.ended {
            return Ok(());
        }
        let held = Held {
            windows: kept
                .windows
                .iter()
                .map(|(_, window)| window.clone())
                .collect(),
            ..kept.held.clone()
        };
        fs::write(
            &self.staged,
            super::passed::record(&held).map_err(io::Error::other)?,
        )?;
        fs::rename(&self.staged, &self.path)
    }

    /// Makes `change` to what the record says and writes it whole
    /// ([`Self::writes`]), saying on the log what that has to say only
    /// once the record is let go, so the record isn't held while the
    /// log is written. The lines keep the order of the changes, as a
    /// holder's tasks share one thread and nothing here waits between
    /// letting go and saying.
    fn changes(&self, change: impl FnOnce(&mut Kept)) {
        let line = {
            let mut kept = self.kept();
            change(&mut kept);
            self.writes(&mut kept)
        };
        if let Some(line) = line {
            crate::lines::say(&line);
        }
    }

    /// Writes the record whole after a change, answering the line the
    /// log is owed. One that can't be written keeps what it said
    /// before, and the next change writes it whole again: the log says
    /// when the file is first left behind, as what it says may then be
    /// wrong, and when a change is written again. A hold that has
    /// ended writes its record no more, so nothing is written or said
    /// of it. Only a holder with a log says either
    /// line: one a node started, or one in the scope kept apart for a
    /// node's holds. A person's own `mycelium hold` has none.
    fn writes(&self, kept: &mut Kept) -> Option<String> {
        if kept.ended {
            return None;
        }
        match (self.save(kept), kept.stale) {
            (Err(error), false) => {
                kept.stale = true;
                Some(unwritten_line(&kept.held.id, &error))
            }
            (Ok(()), true) => {
                kept.stale = false;
                Some(rewritten_line(&kept.held.id))
            }
            (Err(_), true) | (Ok(()), false) => None,
        }
    }

    /// Adds a joined terminal's window, the latest, answering its key.
    fn joined(&self, mut window: Window) -> u64 {
        let mut key = 0;
        window.joined_at = Some(jiff::Timestamp::now());
        self.changes(|kept| {
            key = kept.next;
            kept.next += 1;
            kept.windows.push((key, window));
        });
        key
    }

    /// Takes away the window of the terminal keyed `key`, which has left.
    fn left(&self, key: u64) {
        self.changes(|kept| kept.windows.retain(|(each, _)| *each != key));
    }

    /// Counts a terminal that joined, said which window it is or not.
    fn sits(&self) {
        self.changes(|kept| {
            kept.held.joined = Some(kept.held.joined.unwrap_or_default().saturating_add(1));
            kept.held.unjoined_since = None;
        });
    }

    /// Counts a terminal that joined as gone, and says since when none
    /// is joined where it was the last.
    fn rises(&self) {
        self.changes(|kept| {
            let left = kept.held.joined.unwrap_or_default().saturating_sub(1);
            kept.held.joined = Some(left);
            if left == 0 {
                kept.held.unjoined_since = Some(jiff::Timestamp::now().to_string());
            }
        });
    }

    /// Says none is joined since now, where none is: its command
    /// comes to name another session than the one it ran, so what it
    /// said of none joined, ever or since it began, it said of that
    /// one, and the session it runs next may have had a terminal
    /// where it ran before. The time is later than the hold's own
    /// start, so it reads as a terminal lost rather than as none
    /// ever joined: listed, never hidden.
    fn names_another(&self) {
        self.changes(|kept| {
            if kept.held.joined == Some(0) {
                kept.held.unjoined_since = Some(jiff::Timestamp::now().to_string());
            }
        });
    }

    /// Says the program is parked, with no process of its own.
    fn parks(&self) {
        self.changes(|kept| {
            kept.held.pid = 0;
            kept.held.parked = true;
        });
    }

    /// Says the program runs again, as `pid`, started with `command`.
    fn runs(&self, pid: u32, command: &[String]) {
        self.changes(|kept| {
            kept.held.pid = pid;
            command.clone_into(&mut kept.held.command);
            kept.held.parked = false;
        });
    }

    /// What it says now of the terminals joined, kept with how the
    /// hold ended.
    fn counted(&self) -> Option<Counted> {
        let kept = self.kept();
        Some(Counted {
            joined: kept.held.joined?,
            unjoined_since: kept.held.unjoined_since.clone(),
        })
    }

    /// Takes the record away for good, so no terminal leaving after can
    /// write it back.
    fn end(&self) {
        self.kept().ended = true;
        // The record is this holder's alone; if it's already gone there is
        // nothing to take away.
        let _ = fs::remove_file(&self.path);
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        self.end();
    }
}

/// A joined terminal in the record's count, taken out of it when
/// dropped: counted once it says its size, the first thing a terminal
/// joining says, so what only asks whether the holder answers, as an
/// end's look and the node's do, is never counted as somebody there.
struct Sat<'a>(&'a Record);

impl<'a> Sat<'a> {
    fn at(record: &'a Record) -> Self {
        record.sits();
        Self(record)
    }
}

impl Drop for Sat<'_> {
    fn drop(&mut self) {
        self.0.rises();
    }
}

/// A joined terminal's window in the record, taken away when dropped.
struct Joined<'a> {
    record: &'a Record,
    key: Option<u64>,
}

impl Joined<'_> {
    /// The terminal says it is `window`, in place of any it said before.
    fn is(&mut self, window: Window) {
        if let Some(key) = self.key.take() {
            self.record.left(key);
        }
        self.key = Some(self.record.joined(window));
    }
}

impl Drop for Joined<'_> {
    fn drop(&mut self) {
        if let Some(key) = self.key.take() {
            self.record.left(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::PathBuf;

    use rustix::process::Signal;
    use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};
    use tokio::sync::{mpsc, oneshot};
    use tokio::task::JoinHandle;

    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::super::environment::Given;
    use super::super::journal::SystemJournal;
    use super::super::{attach, held as listed, name_next, name_resume, next, steers};
    use super::*;

    /// How long a test waits for what it expects to show before failing.
    /// Each wait ends as soon as it is met, so only a failure waits this
    /// long; a loaded Mac ran these tests nearly seven times slower than
    /// Linux and drew the flood test's window past 20 s three times
    /// (2026-11-16).
    const PATIENCE: Duration = Duration::from_secs(60);

    /// Holds as [`super::hold`] does a program whose first start is
    /// on the echo as opened, as a holder told nothing of it is.
    async fn hold(
        holding: &Holding<'_>,
        ready: impl FnOnce(&Held) -> io::Result<()>,
    ) -> io::Result<Option<i32>> {
        super::hold(holding, Echo::AsOpened, ready).await
    }

    /// The size of the window each test joins with. The tests that ask
    /// `stty size` look for its "30 100", so change them with it.
    const WINDOW: Size = Size {
        rows: 30,
        cols: 100,
    };

    /// A program that says "42 set", then its size each time it is told
    /// of a new one, as a program drawing a window does.
    const TOLD_ITS_SIZE: &str = concat!(
        "sh -c 'trap \"stty size\" WINCH; echo $((6 * 7)) set; ",
        "while :; do sleep 0.05; done'\r",
    );

    /// A terminal joined to a holder: what it types, and what it shows.
    struct Joined {
        typing: DuplexStream,
        shown: DuplexStream,
        sizes: mpsc::UnboundedSender<Size>,
        seen: String,
        task: JoinHandle<io::Result<()>>,
    }

    impl Joined {
        fn join(socket: PathBuf, size: Size, window: Option<Window>) -> Self {
            let (typing, input) = tokio::io::duplex(4096);
            let (output, shown) = tokio::io::duplex(1 << 16);
            let (sizes, told) = mpsc::unbounded_channel();
            let task = tokio::spawn(async move {
                attach::join(&socket, size, window, input, output, told).await
            });
            Self {
                typing,
                shown,
                sizes,
                seen: String::new(),
                task,
            }
        }

        async fn types(&mut self, text: &str) {
            let typed = self.typing.write_all(text.as_bytes()).await;
            typed.expect("the terminal types");
        }

        /// Waits until the terminal has shown `wanted`, failing past the
        /// test's patience with what it did show.
        async fn sees(&mut self, wanted: &str) {
            let mut buffer = [0u8; 4096];
            let found = tokio::time::timeout(PATIENCE, async {
                while !self.seen.contains(wanted) {
                    let read = self.shown.read(&mut buffer).await.expect("output read");
                    if read == 0 {
                        return false;
                    }
                    self.seen += &String::from_utf8_lossy(&buffer[..read]);
                }
                true
            })
            .await;
            // Only the end of what it showed, which a flood makes long.
            let shown = self.seen.chars().rev().take(2000).collect::<String>();
            assert!(
                matches!(found, Ok(true)),
                "the terminal never showed {wanted:?}; it showed, ending, {:?}",
                shown.chars().rev().collect::<String>()
            );
        }
    }

    /// How long a flood may take to pass through the holder. Sixteen
    /// megabytes through a terminal took over a minute on a Mac whose load
    /// was 82, and the flood can't be smaller: it must pass what a window
    /// may fall behind by, which reads of up to 8 KB make 8 MB.
    const FLOODED_WITHIN: Duration = Duration::from_secs(300);

    /// Waits until `path` exists, failing past `patience`.
    async fn appears_within(path: &Path, patience: Duration) {
        let mut look = tokio::time::interval(Duration::from_millis(20));
        let found = tokio::time::timeout(patience, async {
            while !path.exists() {
                look.tick().await;
            }
        })
        .await;
        assert!(found.is_ok(), "{} never appeared", path.display());
    }

    /// Opens the pipe at `path` to read, which lets a shell waiting to
    /// write to it go on, and reads it on a thread of its own,
    /// answering what the read came to: nothing read, once no process
    /// holds the pipe open to write. The system's plain read says so
    /// wherever this runs. Both cases that wait on it read the pipe
    /// through the runtime until a Mac had each wait its patience out
    /// (7 December 2026), with nothing to say whether the group ran on
    /// there or the pipe's end went untold. A thread a failure leaves
    /// reading ends with the tests, where a task would keep the runtime
    /// from ending.
    fn read_to_its_end(path: PathBuf) -> oneshot::Receiver<io::Result<usize>> {
        let (read, reading) = oneshot::channel();
        std::thread::spawn(move || {
            let ended = fs::File::open(path).and_then(|mut pipe| {
                let mut buffer = [0u8; 8];
                io::Read::read(&mut pipe, &mut buffer)
            });
            let _ = read.send(ended);
        });
        reading
    }

    /// What the pipe `reading` waits on read as within [`PATIENCE`],
    /// which is nothing once the group `pid` leads has gone. Where it
    /// didn't end, this says whether any of the group was still there,
    /// run on or ended and not yet waited on, so a failure tells a
    /// group the guard missed from a pipe whose end went untold; and
    /// the group is ended here, so a failure leaves none behind.
    async fn ended_with_its_holder(
        reading: oneshot::Receiver<io::Result<usize>>,
        pid: u32,
    ) -> Result<usize, String> {
        let group = i32::try_from(pid).ok().and_then(Pid::from_raw);
        match tokio::time::timeout(PATIENCE, reading).await {
            Ok(Ok(Ok(read))) => Ok(read),
            Ok(unread) => Err(format!("the pipe wasn't read: {unread:?}")),
            Err(_) => {
                let there = group
                    .is_some_and(|group| rustix::process::test_kill_process_group(group).is_ok());
                if let Some(group) = group {
                    let _ = kill_process_group(group, Signal::KILL);
                }
                Err(if there {
                    "some of its group was still there".to_owned()
                } else {
                    "none of its group was there, and the pipe never read as ended".to_owned()
                })
            }
        }
    }

    /// The day file `root`'s timings keep today.
    fn kept_today(root: &Path) -> PathBuf {
        root.join(timings::FOLDER)
            .join(format!("{}.jsonl", jiff::Zoned::now().date()))
    }

    /// The resumes kept in `root`'s timings today, as they stand.
    fn resumes_now(root: &Path) -> Vec<timings::Record> {
        fs::read_to_string(kept_today(root))
            .unwrap_or_default()
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect()
    }

    /// The resumes kept in `root`'s timings today, once there are at
    /// least `count`; a test whose holder has ended checks there are no
    /// more.
    async fn resumes_kept(root: &Path, count: usize) -> Vec<timings::Record> {
        let day = kept_today(root);
        let mut look = tokio::time::interval(Duration::from_millis(20));
        tokio::time::timeout(PATIENCE, async {
            loop {
                let kept = resumes_now(root);
                if kept.len() >= count {
                    return kept;
                }
                look.tick().await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("{count} resumes were never kept in {}", day.display()))
    }

    /// The steps `record` names, in order.
    fn steps_of(record: &timings::Record) -> Vec<&str> {
        record.steps.iter().map(|took| took.step.as_str()).collect()
    }

    /// What the program `holder` held exited with, once the holder ends
    /// with it.
    async fn exited(holder: JoinHandle<io::Result<Option<i32>>>) -> Option<i32> {
        tokio::time::timeout(PATIENCE, holder)
            .await
            .expect("the holder ends with its program")
            .expect("the holder's task ran")
            .expect("it held")
    }

    /// In these tests alone, a program still running as its holder lets
    /// its terminal go is killed with all it started. A test's end drops
    /// its holder where it stands, and nothing else ends a program that
    /// took no terminal, which no terminal's end then hangs up: one led
    /// by awk was still looping seven minutes past its run, starting a
    /// sleep twenty times a second (5 December 2026). The terminal names
    /// the program only until its holder has seen it end, so a group
    /// whose leader the holder saw end, its number free for another to
    /// take, is not the one killed; one that ended unseen as the holder
    /// was dropped is still named, for the instant its number could be
    /// taken anew. The group is the program's own: what it started in
    /// a session of its own runs on, and so does a program whose
    /// holder failed before it had a terminal.
    impl Drop for Terminal {
        fn drop(&mut self) {
            let pid = self.running.load(Ordering::SeqCst);
            if let Some(group) = i32::try_from(pid).ok().and_then(Pid::from_raw) {
                let _ = kill_process_group(group, Signal::KILL);
            }
        }
    }

    /// Holds `sh` in a new folder of held sessions, answering the folder,
    /// the record once it can be joined, and the holder's end.
    async fn holding_sh(root: &Path) -> (PathBuf, Held, JoinHandle<io::Result<Option<i32>>>) {
        holding_sh_through(root, Vec::new()).await
    }

    /// Holds `sh` as [`holding_sh`] does, each start run inside `through`.
    async fn holding_sh_through(
        root: &Path,
        through: Vec<String>,
    ) -> (PathBuf, Held, JoinHandle<io::Result<Option<i32>>>) {
        holding_sh_in(root, through, Given(Vec::new())).await
    }

    /// An environment that has changed at every start, telling which
    /// start it is in `TRIAL_START`.
    #[derive(Default)]
    struct Changing(AtomicUsize);

    impl Environment for Changing {
        fn now(&self) -> Vec<(String, String)> {
            let start = self.0.fetch_add(1, Ordering::SeqCst) + 1;
            vec![("TRIAL_START".to_owned(), start.to_string())]
        }
    }

    /// Holds `sh` as [`holding_sh_through`] does, each start given
    /// `environment` as the person's.
    async fn holding_sh_in(
        root: &Path,
        through: Vec<String>,
        environment: impl Environment + 'static,
    ) -> (PathBuf, Held, JoinHandle<io::Result<Option<i32>>>) {
        holding_in(root, through, environment, vec!["sh".to_owned()], None).await
    }

    /// Holds `command` as [`holding_sh_in`] does `sh`, asking the node at
    /// `node`, if any, for a turn before a command resuming a session
    /// starts.
    async fn holding_in(
        root: &Path,
        through: Vec<String>,
        environment: impl Environment + 'static,
        command: Vec<String>,
        node: Option<PathBuf>,
    ) -> (PathBuf, Held, JoinHandle<io::Result<Option<i32>>>) {
        let dir = root.join("held");
        let folder = root.to_owned();
        // Each end is said on standard error unless a test listens
        // here (`journal_under`), which then reads each as it is said.
        let root_journal = root.join("journal");
        // Each resume is kept in the root's timings, as its machine's.
        let log = Log::at(root.join(timings::FOLDER));
        let (told, ready) = oneshot::channel();
        let holder = {
            let dir = dir.clone();
            tokio::spawn(async move {
                let holding = Holding {
                    dir: &dir,
                    realm: "harbour",
                    id: "trial1",
                    command: &command,
                    through: &through,
                    folder: &folder,
                    environment: &environment,
                    journal: &SystemJournal::at(&root_journal),
                    ending: Ending::Unsignalled,
                    node: node.as_deref(),
                    never_joined: false,
                    timed: Some(Timed {
                        log: &log,
                        machine: "kestrel",
                    }),
                };
                hold(&holding, |held| {
                    let _ = told.send(held.clone());
                    Ok(())
                })
                .await
            })
        };
        let held = ready.await.expect("the holder says it holds");
        (dir, held, holder)
    }

    /// A terminal whose child end has closed, read as ended, and opened
    /// again by its name, as a Mac's holder does at each start, read
    /// through a watch begun before the close, with what the opened end
    /// writes to.
    async fn reopened_terminal() -> (Reading, OwnedFd) {
        use rustix::fs::{Mode, OFlags};
        let (pty, pts) = pty_process::open().expect("a terminal");
        let named = rustix::termios::ttyname(&pts, Vec::new()).expect("its child end's name");
        let reading = Reading::of(&pty).expect("its parent end, watched");
        drop(pts);
        // Linux reads the end as an error and macOS as nothing.
        let mut buffer = [0u8; 64];
        let ended = tokio::time::timeout(PATIENCE, reading.read(&mut buffer))
            .await
            .expect("the closed end reads as ended");
        assert!(
            ended.as_ref().map_or(true, |read| *read == 0),
            "nothing is read: {ended:?}"
        );
        let flags = OFlags::RDWR | OFlags::NOCTTY | OFlags::CLOEXEC;
        let opened = rustix::fs::open(named.as_c_str(), flags, Mode::empty())
            .expect("the child end, opened again");
        // The parent end goes on in the watch's own copy.
        drop(pty);
        (reading, opened)
    }

    /// Counts how often a read asks to be polled again.
    struct Wakes(AtomicUsize);

    impl std::task::Wake for Wakes {
        fn wake(self: Arc<Self>) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// Polls `reading` once for what it reads, and counts the wakes it asks
    /// for: a read with nothing to read waits for the terminal to wake it.
    fn read_once(reading: &Reading) -> (std::task::Poll<io::Result<usize>>, usize) {
        let counted = Arc::new(Wakes(AtomicUsize::new(0)));
        let waker = std::task::Waker::from(counted.clone());
        let mut buffer = [0u8; 64];
        let mut read = std::pin::pin!(reading.read(&mut buffer));
        let polled = read
            .as_mut()
            .poll(&mut std::task::Context::from_waker(&waker));
        (polled, counted.0.load(Ordering::SeqCst))
    }

    #[tokio::test]
    async fn a_watch_from_before_a_start_reads_the_terminal_ended() {
        let (reading, _opened) = reopened_terminal().await;
        let mut buffer = [0u8; 64];
        let read = tokio::time::timeout(PATIENCE, reading.read(&mut buffer))
            .await
            .expect("the old watch reads it ended, rather than ready with nothing");
        assert_eq!(read.expect("the read succeeds"), 0, "nothing is read");
    }

    #[tokio::test]
    async fn a_terminal_opened_again_waits_quietly_for_output() {
        let (mut reading, opened) = reopened_terminal().await;
        reading.started();
        // Reading what it shows first lets the runtime hear all the
        // terminal has said, its child end's close included.
        rustix::io::write(&opened, b"shown").expect("the program shows something");
        let mut buffer = [0u8; 64];
        let read = tokio::time::timeout(PATIENCE, reading.read(&mut buffer))
            .await
            .expect("what it shows is read")
            .expect("the read succeeds");
        assert_eq!(&buffer[..read], b"shown");

        let (polled, wakes) = read_once(&reading);
        assert!(polled.is_pending(), "nothing more is shown: {polled:?}");
        assert_eq!(wakes, 0, "an idle terminal never wakes its reader");
    }

    #[tokio::test]
    async fn a_key_typed_as_soon_as_its_window_is_told_it_parked_wakes_it() {
        let (pty, _pts) = pty_process::open().expect("a terminal");
        let (_, writing) = pty.into_split();
        let (drawn, _) = broadcast::channel(OUTPUT_BACKLOG);
        let terminal = Terminal {
            writing: tokio::sync::Mutex::new(writing),
            size: Mutex::new(WINDOW),
            drawn,
            parked: watch::Sender::new(false),
            running: AtomicU32::new(0),
        };
        let dir = tempfile::tempdir().expect("a temporary folder");
        // Parked before a window is told, the key it types once told, before
        // anything waits for one, is still the wake rather than the program's.
        let parked = terminal.parks();
        assert!(
            terminal.wakes(),
            "the key is a wake, never typed to no program"
        );
        tokio::time::timeout(
            PATIENCE,
            woken(
                parked,
                &terminal,
                &dir.path().join("waking"),
                &dir.path().join("steering"),
            ),
        )
        .await
        .expect("the key typed before the wait still wakes it");
        assert!(!terminal.is_parked(), "woken, it is no longer parked");
    }

    // A lead's ruling of 10 Dec 2026, a term for a Mac: what is held
    // tells a record an earlier boot left by the boot its holder
    // wrote into it, so a holder writes it, and writes it still when
    // a join has it write its record again.
    #[tokio::test]
    async fn a_holder_writes_the_boot_it_holds_in_into_its_record() {
        let Some(boot) = crate::facts::boot_id() else {
            eprintln!("skipped: this machine names no boot");
            return;
        };
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let named = |dir: &Path| {
            let said = fs::read(dir.join("trial1.json")).expect("its record");
            let record: serde_json::Value = serde_json::from_slice(&said).expect("a record");
            record["boot"].as_str().map(str::to_owned)
        };
        assert_eq!(named(&dir), Some(boot.clone()), "the boot it holds in");
        assert_eq!(
            listed(&dir),
            vec![held.clone()],
            "and it is listed as this boot's"
        );

        let mut joined = Joined::join(socket(&dir, &held.id), WINDOW, None);
        joined.types("echo joined $((6 * 7))\r").await;
        joined.sees("joined 42").await;
        assert_eq!(
            named(&dir),
            Some(boot),
            "and still once a join had it written again"
        );
        joined.types("exit 0\r").await;
        assert_eq!(exited(holder).await, Some(0), "it ends as its program does");
    }

    #[tokio::test]
    async fn a_held_program_outlives_the_terminal_that_left_it() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        assert_eq!(listed(&dir), vec![held.clone()], "what is held is listed");

        let size = WINDOW;
        let mut first = Joined::join(socket(&dir, &held.id), size, None);
        first
            .types("echo \"[$MYCELIUM_HELD in $MYCELIUM_REALM] $((40 + 2))\"\r")
            .await;
        first.sees("[trial1 in harbour] 42").await;
        first.task.abort();
        let _ = first.task.await;

        let mut again = Joined::join(socket(&dir, &held.id), size, None);
        again.types("stty size; echo still $((6 * 7))\r").await;
        again.sees("30 100").await;
        again.sees("still 42").await;
        again
            .sizes
            .send(Size {
                rows: 40,
                cols: 120,
            })
            .expect("a new size is told");
        again.types("stty size\r").await;
        again.sees("40 120").await;

        again.types("exit 3\r").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(3), "it answers the program's exit code");
        let left = tokio::time::timeout(PATIENCE, again.task)
            .await
            .expect("the terminal is let go");
        assert!(
            matches!(left, Ok(Ok(()))),
            "a terminal joined to an ended program is let go: {left:?}"
        );
        assert!(listed(&dir).is_empty(), "nothing is listed once it ended");
        assert!(
            !socket(&dir, "trial1").exists() && !dir.join("trial1.json").exists(),
            "its socket and record are gone"
        );
    }

    #[tokio::test]
    async fn a_held_program_has_no_terminal_of_its_own_and_is_still_told_a_new_size() {
        let root = tempfile::tempdir().expect("a temporary folder");
        // Only a process a terminal controls can open /dev/tty, and only
        // such a terminal can be written to over what the program draws.
        // A shell isn't held: on Linux, bash leading its own session takes
        // the terminal as it starts, even with -c, where a Mac gives a
        // terminal only to one that asks. So awk leads, waiting for a line,
        // since what it shows before a window joins is never shown to it,
        // and then starts the shell that is told a new size, which leads
        // no session and so can take no terminal.
        let program = concat!(
            "BEGIN { getline go; ",
            "if ((getline line < \"/dev/tty\") < 0) print \"none\", 6 * 7; ",
            "else print \"its own\"; fflush(); ",
            "system(\"trap 'stty size' WINCH; echo $((6 * 7)) set; ",
            "while :; do sleep 0.05; done\") }",
        );
        let command = ["awk", program].map(str::to_owned).to_vec();
        let (dir, held, _holder) =
            holding_in(root.path(), Vec::new(), Given(Vec::new()), command, None).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("go\n").await;
        window.sees("none 42").await;
        // With no terminal of its own to say so, the holder tells it.
        window.sees("42 set").await;
        window
            .sizes
            .send(Size {
                rows: 40,
                cols: 120,
            })
            .expect("a new size is told");
        window.sees("40 120").await;
    }

    #[tokio::test]
    async fn a_program_still_running_as_its_test_ends_is_ended_with_its_holder() {
        let root = tempfile::tempdir().expect("a temporary folder");
        // Awk leads, as above, so no terminal is taken and none hangs up
        // on what it leads as its holder goes. The shell it starts, which
        // only a word to the whole group reaches, holds a pipe open to
        // write: the pipe reads as ended once the shell and every sleep
        // it started have gone, whoever is left to wait on them, where
        // asking after a process finds one ended and not yet waited on.
        let program = concat!(
            "BEGIN { getline go; ",
            "system(\"mkfifo alive; exec 3> alive; echo $((6 * 7)) set; ",
            "while :; do sleep 0.05; done\") }",
        );
        let command = ["awk", program].map(str::to_owned).to_vec();
        let (dir, held, holder) =
            holding_in(root.path(), Vec::new(), Given(Vec::new()), command, None).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("go\n").await;
        let alive = root.path().join("alive");
        appears_within(&alive, PATIENCE).await;
        // The shell goes on once its pipe has a reader.
        let alive = read_to_its_end(alive);
        window.sees("42 set").await;

        // A test's end drops its holder where it stands, as this does.
        holder.abort();
        let _ = holder.await;
        assert_eq!(
            ended_with_its_holder(alive, held.pid).await,
            Ok(0),
            "the tests' guard ends a program and its group as its holder goes"
        );
    }

    #[tokio::test]
    async fn a_program_started_again_is_ended_with_its_holder_as_its_first_run_was() {
        let root = tempfile::tempdir().expect("a temporary folder");
        // Awk leads, as above. Its first run parks, and the run a key
        // starts after it is the one that loops, so only a guard that
        // follows the program through each start reaches what is left.
        let program = concat!(
            "BEGIN { getline go; ",
            "if (system(\"test -e started\") != 0) { system(\": > started\"); exit 75 } ",
            "system(\"mkfifo alive; exec 3> alive; echo $((6 * 7)) set; ",
            "while :; do sleep 0.05; done\") }",
        );
        let command = ["awk", program].map(str::to_owned).to_vec();
        let (dir, held, holder) =
            holding_in(root.path(), Vec::new(), Given(Vec::new()), command, None).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("go\n").await;
        window.sees("Parked").await;
        listed_parked(&dir, &mut changes, true).await;
        // The key that wakes it is not the program's.
        window.types("x").await;
        let again = listed_parked(&dir, &mut changes, false).await;
        assert!(
            again.pid != 0 && again.pid != held.pid,
            "it runs as a new process"
        );
        window.types("go\n").await;
        let alive = root.path().join("alive");
        appears_within(&alive, PATIENCE).await;
        let alive = read_to_its_end(alive);
        window.sees("42 set").await;

        holder.abort();
        let _ = holder.await;
        assert_eq!(
            ended_with_its_holder(alive, again.pid).await,
            Ok(0),
            "the tests' guard ends the run a key started as its holder goes"
        );
    }

    #[tokio::test]
    async fn a_program_joined_at_the_size_it_has_is_told_its_size_changed() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let size = WINDOW;
        let mut first = Joined::join(socket(&dir, &held.id), size, None);
        // It reads its size only when told, after the sleep it is in, as a
        // program busy drawing reads it after its frame. A shell of its
        // own keeps no job control, so its sleeps share its group and the
        // terminal's word of a new size reaches it every time.
        first.types(TOLD_ITS_SIZE).await;
        first.sees("42 set").await;
        first.task.abort();
        let _ = first.task.await;

        // Told of the nudge and the size back, the program may read only
        // the last, as both can come within one of its sleeps: that it
        // reads its size at all is the word reaching it.
        let mut again = Joined::join(socket(&dir, &held.id), size, None);
        again.sees("30 100").await;
    }

    #[tokio::test]
    async fn a_window_that_falls_behind_a_flood_is_drawn_whole_again() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let size = WINDOW;
        // It draws itself whole whenever it's told its size changed, as pi
        // does, and floods far past what a window may fall behind by, as a
        // build's output can while the window can't keep up. It floods
        // only once told the window showed its first line: flooding at
        // once, a window slow to its first look, as under a loaded gate,
        // fell behind before it had shown that line, and missed it. It
        // heeds a new size only from then: a shell answers one between
        // its sleeps, but only once a flood under way has ended, so told
        // of one as it waited it would draw before the window fell
        // behind. It asks for its modes first, the screen before the
        // mouse, where the holder gives them back screen last, and each
        // line of its flood sets the title to its count, so the window
        // can tell what the holder gave it and how old what follows is.
        let script = root.path().join("floods");
        fs::write(
            &script,
            "printf '\\033[?1049h\\033[?1006h%s\\n' \"$((6 * 7)) set\"\n\
             until [ -e shown ]; do sleep 0.05; done\n\
             trap 'printf \"drawn %s\\n\" whole' WINCH\n\
             awk 'BEGIN { while (i++ < 160000) \
             printf \"\\033]2;%d\\007%088d\\n\", i, 0 }' | cat\n\
             : > flooded\n\
             while :; do sleep 0.05; done\n",
        )
        .expect("the script is written");
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window.types("sh floods\r").await;
        window.sees("42 set").await;
        fs::write(root.path().join("shown"), "").expect("the program is told to flood");
        // The window reads nothing while the program floods, as one whose
        // terminal has stalled, so it falls behind and misses output.
        appears_within(&root.path().join("flooded"), FLOODED_WITHIN).await;
        window.sees("drawn whole").await;
        // Caught up as a window joining is, it is given the modes again,
        // and the title set last with them. What of the flood still
        // waited as it fell behind is let go with what it missed: shown
        // any of it, the window would read a title older than one it had.
        // The title follows the modes at once, as a join gives them, so
        // the newest title stands between what the window had and what
        // follows; a window not given both fails saying what it was.
        window.sees("\u{1b}[?1006h\u{1b}[?1049h\u{1b}]2;").await;
        // A title cut short where the window missed output sets none.
        let titles: Vec<u32> = window
            .seen
            .split("\u{1b}]2;")
            .skip(1)
            .filter_map(|set| set.split_once('\u{7}')?.0.parse().ok())
            .collect();
        assert_eq!(
            titles.windows(2).find(|pair| pair[1] < pair[0]),
            None,
            "a window caught up is shown nothing older than what it was given"
        );
    }

    #[tokio::test]
    async fn a_terminal_joining_later_is_given_the_modes_the_program_asked_for() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let size = WINDOW;
        let mut first = Joined::join(socket(&dir, &held.id), size, None);
        // What is typed comes back as typed, its escapes spelt out, so only
        // the program's own output carries the modes themselves.
        first
            .types("printf '\\033[?1049h\\033[?1006h%s\\n' \"$((6 * 7)) set\"\r")
            .await;
        first.sees("42 set").await;
        first.task.abort();
        let _ = first.task.await;

        let mut again = Joined::join(socket(&dir, &held.id), size, None);
        again.sees("\u{1b}[?1006h\u{1b}[?1049h").await;
    }

    #[tokio::test]
    async fn a_terminal_joining_later_is_given_the_title_the_program_set() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let size = WINDOW;
        let mut first = Joined::join(socket(&dir, &held.id), size, None);
        // Spelt out as typed, so only the program's own output sets it.
        first
            .types("printf '\\033]2;pi --session %s\\007%s\\n' far \"$((6 * 7)) set\"\r")
            .await;
        first.sees("42 set").await;
        first.task.abort();
        let _ = first.task.await;

        let mut again = Joined::join(socket(&dir, &held.id), size, None);
        again.sees("\u{1b}]2;pi --session far\u{7}").await;
    }

    // A held pi copies by asking the terminal to (OSC 52), and only the
    // person's own terminal, wherever it joins from, holds their
    // clipboard: so the ask reaches every joined window as it was sent.
    #[tokio::test]
    async fn a_programs_copy_reaches_every_joined_window_as_it_asked() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_listing, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let kitty = |id: &str| {
            Some(Window {
                terminal: "kitty".to_owned(),
                id: id.to_owned(),
                within: None,
                app_id: None,
                joined_at: None,
            })
        };
        let mut typing = Joined::join(socket(&dir, &held.id), WINDOW, kitty("21"));
        let mut watching = Joined::join(socket(&dir, &held.id), WINDOW, kitty("22"));
        // Joining replays nothing, so the copy waits for both to be joined.
        let both = tokio::time::timeout(PATIENCE, async {
            while listed(&dir).first().map_or(0, |one| one.windows.len()) < 2 {
                changes.recv().await;
            }
        })
        .await;
        assert!(both.is_ok(), "both windows are joined");
        // Spelt out as typed, so only the program's own output asks it.
        typing
            .types("printf '\\033]52;c;%s\\007' \"$(printf copied | base64)\"\r")
            .await;
        let asked = "\u{1b}]52;c;Y29waWVk\u{7}";
        typing.sees(asked).await;
        watching.sees(asked).await;
    }

    // KP0L6A's dafc194f, 9 December 2026: of two sessions said to be in
    // one window, nothing said which was joined there last.
    #[tokio::test]
    async fn a_window_is_listed_with_when_it_was_joined() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let window: Window = serde_json::from_value(serde_json::json!(
            {"terminal": "kitty", "id": "13", "within": "unix:@kitty-6753"}
        ))
        .expect("a window reads");
        let before = jiff::Timestamp::now();
        let _joined = Joined::join(socket(&dir, &held.id), WINDOW, Some(window));
        let listed = tokio::time::timeout(PATIENCE, async {
            loop {
                if let Some(window) = listed(&dir)
                    .first()
                    .and_then(|one| one.windows.first().cloned())
                {
                    return window;
                }
                changes.recv().await;
            }
        })
        .await
        .expect("the window is listed");
        let said = serde_json::to_value(&listed).expect("it writes");
        let at = said["joined_at"].as_str().unwrap_or_default();
        let at: jiff::Timestamp = at.parse().expect("said when it was joined");
        assert!(
            at >= before - jiff::SignedDuration::from_secs(1),
            "joined as the test ran: {at}"
        );
    }

    #[tokio::test]
    async fn a_window_is_listed_only_while_it_is_joined() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let windows = async |changes: &mut mpsc::UnboundedReceiver<()>, wanted: &[&str]| {
            let found = tokio::time::timeout(PATIENCE, async {
                loop {
                    let listed: Vec<String> = listed(&dir)
                        .first()
                        .map(|one| one.windows.iter().map(|window| window.id.clone()).collect())
                        .unwrap_or_default();
                    if listed == wanted {
                        return;
                    }
                    changes.recv().await;
                }
            })
            .await;
            assert!(found.is_ok(), "the windows listed never became {wanted:?}");
        };
        let kitty = |id: &str| {
            Some(Window {
                terminal: "kitty".to_owned(),
                id: id.to_owned(),
                within: Some("unix:@kitty-6753".to_owned()),
                app_id: None,
                joined_at: None,
            })
        };
        let size = WINDOW;

        let mut first = Joined::join(socket(&dir, &held.id), size, kitty("13"));
        first.types("echo one-$((0 + 1))\r").await;
        first.sees("one-1").await;
        let mut second = Joined::join(socket(&dir, &held.id), size, kitty("14"));
        second.types("echo two-$((1 + 1))\r").await;
        second.sees("two-2").await;
        windows(&mut changes, &["13", "14"]).await;

        first.task.abort();
        let _ = first.task.await;
        windows(&mut changes, &["14"]).await;
        second.task.abort();
        let _ = second.task.await;
        windows(&mut changes, &[]).await;

        let mut last = Joined::join(socket(&dir, &held.id), size, None);
        last.types("exit\r").await;
        let _ = tokio::time::timeout(PATIENCE, holder)
            .await
            .expect("the holder ends with its program");
        assert!(
            listed(&dir).is_empty(),
            "a window leaving after can't bring it back"
        );
    }

    // Joel, 9 December 2026: two sessions of his held on other machines
    // lost their windows, and nothing said which sessions they were. A
    // window joined from another machine says no window, so `windows`
    // never listed it: the record said the same with it joined as
    // without.
    #[tokio::test]
    async fn a_record_counts_the_terminals_joined_whether_or_not_they_say_a_window() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let record = dir.join(format!("{}.json", held.id));
        let said = || -> serde_json::Value {
            fs::read(&record)
                .ok()
                .and_then(|bytes| serde_json::from_slice(&bytes).ok())
                .unwrap_or_default()
        };
        let counted = async |changes: &mut mpsc::UnboundedReceiver<()>, wanted: u64| {
            let found = tokio::time::timeout(PATIENCE, async {
                loop {
                    let now = said();
                    if now["joined"] == wanted {
                        return now;
                    }
                    changes.recv().await;
                }
            })
            .await;
            found.unwrap_or_else(|_| panic!("it never counted {wanted} joined: {}", said()))
        };
        let since = |record: &serde_json::Value| -> Option<jiff::Timestamp> {
            record["unjoined_since"].as_str()?.parse().ok()
        };
        let started: jiff::Timestamp = held.since.parse().expect("its start is a time");

        let none = said();
        assert_eq!(
            (&none["joined"], since(&none)),
            (&serde_json::json!(0), Some(started)),
            "none has joined, since its start: {none}"
        );

        // What only connects, as a look whether the holder answers
        // does, is nobody there.
        let looking = std::os::unix::net::UnixStream::connect(socket(&dir, &held.id))
            .expect("the holder is reached");
        let mut first = Joined::join(socket(&dir, &held.id), WINDOW, None);
        first.types("echo one-$((0 + 1))\r").await;
        first.sees("one-1").await;
        let one = counted(&mut changes, 1).await;
        assert_eq!(
            (one.get("unjoined_since"), one.get("windows")),
            (None, None),
            "one that says no window is counted, listed nowhere, and no time said: {one}"
        );
        let mut second = Joined::join(socket(&dir, &held.id), WINDOW, None);
        second.types("echo two-$((1 + 1))\r").await;
        second.sees("two-2").await;
        counted(&mut changes, 2).await;

        first.task.abort();
        let _ = first.task.await;
        counted(&mut changes, 1).await;
        second.task.abort();
        let _ = second.task.await;
        let left = counted(&mut changes, 0).await;
        assert!(
            since(&left).is_some_and(|left| left >= started),
            "the last one leaving says since when: {left}"
        );
        drop(looking);

        let mut last = Joined::join(socket(&dir, &held.id), WINDOW, None);
        last.types("exit\r").await;
        let _ = tokio::time::timeout(PATIENCE, holder)
            .await
            .expect("the holder ends with its program");
    }

    // Council 000090 (F6, F17, F27, F30): a record that couldn't be
    // written as the last terminal left went on saying one was joined,
    // the very thing the count is there to tell, and nothing said so.
    #[test]
    fn a_record_that_cant_be_written_is_said_once_and_written_whole_at_the_next_change() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let since = "2026-12-09T01:00:00Z".to_owned();
        let held = Held {
            id: "c0de57a1".to_owned(),
            command: vec!["pi".to_owned()],
            folder: root.path().to_owned(),
            holder: 1,
            pid: 2,
            parked: false,
            since: since.clone(),
            joined: Some(0),
            unjoined_since: Some(since),
            windows: Vec::new(),
        };
        let record = Record::write(root.path(), &held).expect("its record");
        let read = || -> Held {
            let said = fs::read(&record.path).expect("the record is there");
            serde_json::from_slice(&said).expect("a record")
        };
        let ours = || -> Vec<String> {
            let ours = |line: &String| line.contains("c0de57a1");
            crate::lines::said().into_iter().filter(ours).collect()
        };
        let said = |words: &str| ours().iter().filter(|line| line.contains(words)).count();
        record.sits();
        assert_eq!(read().joined, Some(1), "one joined, and written");

        // Nothing can be written where a folder stands in the staged
        // file's place.
        fs::create_dir(&record.staged).expect("a folder in its way");
        record.rises();
        record.sits();
        record.rises();
        assert_eq!(read().joined, Some(1), "the file says what it last did");
        assert_eq!(
            said("couldn't be written"),
            1,
            "said once, however many changes went unwritten"
        );
        assert!(
            ours()[0].contains("(os error"),
            "and the line names the error: {:?}",
            ours()
        );

        fs::remove_dir(&record.staged).expect("out of its way");
        record.left(7);
        let now = read();
        assert_eq!(
            (now.joined, now.unjoined_since.is_some()),
            (Some(0), true),
            "the next change writes it whole"
        );
        assert_eq!(said("written again"), 1, "and says it is whole again");

        // Our council on this (000103): a second lapse is said as the
        // first was, whichever change meets it, here the one that
        // says its command names another session.
        fs::create_dir(&record.staged).expect("a folder in its way again");
        record.names_another();
        record.sits();
        assert_eq!(said("couldn't be written"), 2, "said again, once");
        // And a hold that ends behind says nothing of a record that
        // is gone, whatever leaves it after.
        record.end();
        fs::remove_dir(&record.staged).expect("out of its way");
        record.rises();
        assert!(!record.path.exists(), "no record is written back");
        let behind: Vec<bool> = ours()
            .iter()
            .map(|line| line.contains("couldn't be written"))
            .collect();
        assert_eq!(behind, [true, false, true], "each line in its turn");
    }

    // Our council on this (000104): each change tells a lapse it meets
    // and one it mends, so none writes the record past the rest and
    // leaves the next lapse unsaid.
    #[test]
    fn each_change_to_a_record_tells_a_lapse_it_meets_and_one_it_mends() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let held = Held {
            id: "c0de57a2".to_owned(),
            command: vec!["pi".to_owned()],
            folder: root.path().to_owned(),
            holder: 1,
            pid: 2,
            parked: false,
            since: "2026-12-09T01:00:00Z".to_owned(),
            joined: Some(0),
            unjoined_since: None,
            windows: Vec::new(),
        };
        let record = Record::write(root.path(), &held).expect("its record");
        let said = |words: &str| {
            let ours = |line: &String| line.contains("c0de57a2") && line.contains(words);
            crate::lines::said().into_iter().filter(ours).count()
        };
        let window = || Window {
            terminal: "kitty".to_owned(),
            id: "7".to_owned(),
            within: None,
            app_id: None,
            joined_at: None,
        };
        let command = ["pi".to_owned()];
        let changes: [(&str, &dyn Fn()); 7] = [
            ("a window joins", &|| {
                record.joined(window());
            }),
            ("a window leaves", &|| record.left(0)),
            ("a terminal joins", &|| record.sits()),
            ("a terminal leaves", &|| record.rises()),
            ("its command names another", &|| record.names_another()),
            ("it parks", &|| record.parks()),
            ("it runs", &|| record.runs(3, &command)),
        ];
        for (round, (change, made)) in changes.iter().enumerate() {
            fs::create_dir(&record.staged).expect("a folder in its way");
            made();
            assert_eq!(said("couldn't be written"), round + 1, "behind as {change}");
            fs::remove_dir(&record.staged).expect("out of its way");
            made();
            assert_eq!(said("written again"), round + 1, "whole as {change}");
        }
    }

    /// Waits until what is listed in `dir` says it is `parked` or not.
    async fn listed_parked(
        dir: &Path,
        changes: &mut mpsc::UnboundedReceiver<()>,
        parked: bool,
    ) -> Held {
        let found = tokio::time::timeout(PATIENCE, async {
            loop {
                if let Some(one) = listed(dir).into_iter().find(|one| one.parked == parked) {
                    return one;
                }
                changes.recv().await;
            }
        })
        .await;
        found.unwrap_or_else(|_| panic!("what is held never listed as parked: {parked}"))
    }

    #[tokio::test]
    async fn a_parked_program_starts_again_on_its_terminal_when_a_key_is_typed() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window.types("echo first $((40 + 2)); exit 75\r").await;
        window.sees("first 42").await;
        window.sees("Parked").await;
        let parked = listed_parked(&dir, &mut changes, true).await;
        assert_eq!(parked.pid, 0, "a parked program has no process");

        // The key that wakes it is not the program's: only what is typed
        // after reaches the shell, whose line would fail with an x before it.
        window.types("x").await;
        let again = listed_parked(&dir, &mut changes, false).await;
        assert!(
            again.pid != 0 && again.pid != held.pid,
            "it runs as a new process"
        );
        window.types("stty size; echo again $((6 * 7))\r").await;
        window.sees("30 100").await;
        window.sees("again 42").await;
    }

    #[tokio::test]
    async fn a_program_whose_pi_host_is_gone_keeps_its_window_and_starts_again_at_a_key() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("echo first $((40 + 2)); echo \"$$ away\" > \"$MYCELIUM_GONE\"; exit 69\r")
            .await;
        // Timed from once it's typed, which is before it exits and its
        // pause begins, so a start within the pause is the key's, and the
        // typing itself spends none of the margin.
        let exiting = Instant::now();
        window.sees("first 42").await;
        window.sees("pi host is away").await;
        let away = listed_parked(&dir, &mut changes, true).await;
        assert_eq!(away.pid, 0, "nothing runs while its pi host is away");

        // A Return, which is harmless to the shell should the pause start it first.
        window.types("\r").await;
        let again = listed_parked(&dir, &mut changes, false).await;
        assert!(
            again.pid != 0 && again.pid != held.pid,
            "it runs again as a new process"
        );
        assert!(
            exiting.elapsed() < GONE_AGAIN,
            "the key started it, before its pause could: {:?}",
            exiting.elapsed()
        );
        window.types("echo again $((6 * 7)); exit 3\r").await;
        window.sees("again 42").await;
        assert_eq!(exited(holder).await, Some(3), "a release still ends it");
    }

    #[tokio::test]
    async fn a_program_exiting_69_for_a_reason_of_its_own_ends_as_any_other() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        // As a tool that is unavailable exits, with no pi host in it.
        window.types("exit 69\r").await;
        assert_eq!(
            exited(holder).await,
            Some(69),
            "a 69 its program never said was its pi host ends the holder"
        );
    }

    // 85PKB2 and KP0L6A (2026-11-25): a pi that quit though nobody asked
    // it to took its window with it, and the person found it closed.
    /// Waits until what is listed in `dir` runs a process other than
    /// `before`, unparked, answering its pid: typed sooner, a key would
    /// go into the gap between runs, which a Mac's terminal may drop.
    async fn runs_anew(dir: &Path, changes: &mut mpsc::UnboundedReceiver<()>, before: u32) -> u32 {
        let found = tokio::time::timeout(PATIENCE, async {
            loop {
                let anew = listed(dir)
                    .into_iter()
                    .find(|one| !one.parked && one.pid != 0 && one.pid != before);
                if let Some(one) = anew {
                    return one.pid;
                }
                changes.recv().await;
            }
        })
        .await;
        found.unwrap_or_else(|_| panic!("nothing ran again after {before}"))
    }

    #[tokio::test]
    async fn a_program_quitting_unasked_starts_again_in_its_window() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("echo first $((40 + 2)); exit 79\r").await;
        window.sees("first 42").await;
        let second = runs_anew(&dir, &mut changes, held.pid).await;
        // As a pi whose name lookup held its exit dies, by its own signal.
        window.types("echo then $((60 + 6)); kill -USR2 $$\r").await;
        window.sees("then 66").await;
        let third = runs_anew(&dir, &mut changes, second).await;
        window.types("echo again $((50 + 5))\r").await;
        window.sees("again 55").await;
        // As one a room runs ends: its first process says the signal
        // that ended the pi below it in its own exit, as a shell does.
        // Its third quit within the minute, which is all the bound lets
        // start again ([`UNASKED_MOST`]): one more here would park it.
        let below = 128 + UNASKED_SIGNAL;
        window
            .types(&format!("echo below $((70 + 7)); exit {below}\r"))
            .await;
        window.sees("below 77").await;
        runs_anew(&dir, &mut changes, third).await;
        window.types("echo once more $((30 + 3))\r").await;
        window.sees("once more 33").await;
        assert!(
            !window.seen.contains("Parked") && !window.seen.contains("parked"),
            "it is never shown as parked: {:?}",
            window.seen
        );
    }

    // A program ended by a signal puts nothing back: one that had its
    // terminal hand each key over as typed, as a join does while it
    // hears keys, left the next start a terminal that reads no line
    // (our council 000135 of 10 December 2026). Whether it echoes is
    // held apart, by the cases after this one.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_program_started_again_reads_by_the_line_though_the_last_read_each_key() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("stty -icanon -isig -echo; echo set $((40 + 2)); kill -USR2 $$\r")
            .await;
        window.sees("set 42").await;
        runs_anew(&dir, &mut changes, held.pid).await;
        let modes = "case \"$(stty -a)\" in *-icanon*|*-isig*) m=typed;; \
                     *icanon*) m=lined;; *) m=unread;; esac";
        window
            .types(&format!("{modes}; echo modes $m $((3 + 4))\r"))
            .await;
        window.sees(" 7").await;
        assert!(
            window.seen.contains("modes lined 7"),
            "the second start reads by the line, and takes its signals' keys, as \
             the first did: {:?}",
            window.seen
        );
    }

    // A program that draws each key itself may put the terminal's
    // echo back as it ends: the runtime under a pi sets the modes it
    // found at its own start again as it exits, by code or by a
    // signal it handles (a run of 10 December 2026). Started again,
    // it takes a while to turn the echo off, and a holder that kept
    // the echo off only where the last run left it off showed every
    // key typed in that while as stray words in the person's window.
    // So the stand-in ends as unkindly: it reads each key and shows
    // none, then puts both back and ends by the signal.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn keys_typed_to_a_program_started_again_are_not_shown_though_the_last_put_its_echo_back()
    {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("stty -icanon -echo; echo set $((40 + 2)); stty icanon echo; kill -USR2 $$\r")
            .await;
        window.sees("set 42").await;
        runs_anew(&dir, &mut changes, held.pid).await;
        window.types("echo across $((3 + 4))\r").await;
        window.sees("across 7").await;
        assert!(
            !window.seen.contains("$((3 + 4))"),
            "the line typed is read and run, and the terminal shows none of it: {:?}",
            window.seen
        );
    }

    // A program that reads each key itself has its terminal echo
    // none, and draws what is typed where it wants it. Ended by a
    // signal and started again, as a session moved in place is, it
    // takes a while to say so again, and a person types on meanwhile.
    // Since every start set the terminal echoing (10 December 2026),
    // those keys were shown in the person's window as stray words,
    // where before they waited unseen for the program to draw them.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn keys_typed_to_a_program_started_again_are_not_shown_where_the_last_showed_none() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("stty -echo; echo set $((40 + 2)); kill -USR2 $$\r")
            .await;
        window.sees("set 42").await;
        runs_anew(&dir, &mut changes, held.pid).await;
        window.types("echo across $((3 + 4))\r").await;
        window.sees("across 7").await;
        assert!(
            !window.seen.contains("$((3 + 4))"),
            "the line typed is read and run, and the terminal shows none of it: {:?}",
            window.seen
        );
    }

    // A hold's first start is on the terminal as it was opened: a
    // line typed to it is shown by the terminal as it is typed, once
    // the shell drew a prompt, which would else part the keys shown.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn keys_typed_to_a_holds_first_program_are_shown() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("PS1=\"drawn $((1 + 1))> \"\r").await;
        window.sees("drawn 2> ").await;
        window.types("echo first $((5 + 6))\r").await;
        window.sees("first 11").await;
        assert!(
            window.seen.contains("$((5 + 6))"),
            "the line typed is shown by the terminal, as well as what it ran: {:?}",
            window.seen
        );
    }

    // A program killed while it read each key itself and showed none
    // leaves both to the one started again, which reads by the line
    // and has none of it shown: the echo alone stays off.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_line_typed_after_a_program_killed_reading_each_key_is_read_whole_and_not_shown() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("stty -icanon -isig -echo; echo set $((40 + 2)); kill -USR2 $$\r")
            .await;
        window.sees("set 42").await;
        runs_anew(&dir, &mut changes, held.pid).await;
        let modes = "case \"$(stty -a)\" in *-icanon*|*-isig*) m=typed;; \
                     *icanon*) m=lined;; *) m=unread;; esac";
        window
            .types(&format!("{modes}; echo modes $m $((3 + 4))\r"))
            .await;
        window.sees("modes lined 7").await;
        assert!(
            !window.seen.contains("$((3 + 4))"),
            "the line typed is read whole and run, and the terminal shows none of \
             it: {:?}",
            window.seen
        );
    }

    // The echo stays off at every start after the first, not at the
    // second alone: a run that set no modes of its own, started
    // after one that turned the echo off, leaves the third start
    // one that shows nothing typed either.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn keys_typed_at_a_third_start_are_not_shown_though_the_second_run_set_no_modes() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("stty -echo; echo set $((40 + 2)); kill -USR2 $$\r")
            .await;
        window.sees("set 42").await;
        let second = runs_anew(&dir, &mut changes, held.pid).await;
        window
            .types("echo second $((8 + 9)); kill -USR2 $$\r")
            .await;
        window.sees("second 17").await;
        runs_anew(&dir, &mut changes, second).await;
        window.types("echo third $((3 + 4))\r").await;
        window.sees("third 7").await;
        assert!(
            !window.seen.contains("$((3 + 4))"),
            "the line typed is read and run, and the terminal shows none of it: {:?}",
            window.seen
        );
    }

    // A program that draws each key itself may put the echo back as
    // it ends, and its holder set the echo off only as the next
    // start began. Whatever reached the terminal between the two,
    // as what is typed behind the key that wakes a parked program,
    // was shown in the person's window as stray words. So the echo
    // is off from the end on, and every other mode as the program
    // left it. No key is typed here: a parked program is given
    // none, and what follows the key that wakes it races its
    // start, so the terminal's modes are read by its name while
    // its program is parked. The stand-in leaves a mode of each
    // kind behind: the line's echo on, and no key taken for a
    // signal.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_parked_programs_terminal_has_its_echo_off_and_its_other_modes_as_left() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        let named = root.path().join("terminal");
        window
            .types(&format!(
                "tty > {}; echo first $((40 + 2)); stty -isig echonl; exit 75\r",
                named.display()
            ))
            .await;
        window.sees("first 42").await;
        listed_parked(&dir, &mut changes, true).await;
        let terminal = fs::read_to_string(&named).expect("the program named its terminal");
        let read = tokio::process::Command::new("stty")
            .args(["-a", "-F", terminal.trim()])
            .output()
            .await
            .expect("stty runs");
        assert!(
            read.status.success(),
            "the terminal named {terminal:?} is read: {}",
            String::from_utf8_lossy(&read.stderr)
        );
        let modes = String::from_utf8_lossy(&read.stdout);
        let set = |asked: &str| modes.split([' ', ';', '\n']).any(|mode| mode == asked);
        assert!(
            set("-echo") && set("-echonl"),
            "its echo is off while it is parked, the line's among it: {modes:?}"
        );
        assert!(
            set("-isig"),
            "every other mode is as its program left it: {modes:?}"
        );
    }

    // A holder told the echo is off has it off from the terminal's
    // opening, before any start sets the modes: what is typed once a
    // first start's wait is over and before that start is made is
    // shown by nothing. A start told the echo is off sets it again
    // itself, so a case that reads the modes after a start can't
    // tell the set at the opening from that one: this one makes no
    // start. The modes are read at the terminal's parent end, which
    // on Linux reads the child end's; one opened as a holder told
    // nothing opens it is left echoing.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn a_terminal_opened_told_the_echo_is_off_has_it_off_before_any_start() {
        use rustix::termios::{LocalModes, tcgetattr};
        let echoes = |first: Echo| {
            let (pty, _end, _) = ChildEnd::open(FIRST_SIZE, first).expect("a terminal");
            let modes = tcgetattr(&pty).expect("the terminal's modes");
            (
                modes.local_modes.contains(LocalModes::ECHO),
                modes.local_modes.contains(LocalModes::ECHONL),
            )
        };
        assert_eq!(
            echoes(Echo::Off),
            (false, false),
            "told the echo is off, it is off as the terminal opens"
        );
        assert!(
            echoes(Echo::AsOpened).0,
            "told nothing, the terminal echoes as it was opened"
        );
    }

    // The modes are set before a start by a set that drops nothing
    // typed and not yet read, since a person types on while a
    // program starts again, and no case held that: a set that
    // drops what was typed passed every one (our council 000137
    // of 10 December 2026). A line typed behind the one that ends
    // the first run waits in the terminal, and the program started
    // again reads it.
    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn what_was_typed_as_a_program_ended_is_read_by_the_one_started_again() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("kill -USR2 $$\recho kept $((5 + 6))\r").await;
        runs_anew(&dir, &mut changes, held.pid).await;
        window.sees("kept 11").await;
    }

    #[tokio::test]
    async fn a_program_quitting_unasked_too_often_is_parked_saying_why() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        let mut pid = held.pid;
        for run in 1..=UNASKED_MOST {
            // The first as a room's first process says its signal, which
            // counts as each does, or the last would start again.
            let code = if run == 1 { 128 + UNASKED_SIGNAL } else { 79 };
            window
                .types(&format!("echo run $(({run} * 11)); exit {code}\r"))
                .await;
            window.sees(&format!("run {}", run * 11)).await;
            pid = runs_anew(&dir, &mut changes, pid).await;
        }
        window.types("echo last $((4 * 11)); exit 79\r").await;
        window.sees("last 44").await;
        window
            .sees("quit unasked 4 times within 60 s, so it's parked")
            .await;
        let parked = listed_parked(&dir, &mut changes, true).await;
        assert_eq!(parked.pid, 0, "one more quit within a minute parks it");
        // One joining later is told why too, as the person coming back is.
        let mut late = Joined::join(socket(&dir, &held.id), WINDOW, None);
        late.sees("so it's parked. A key starts it again.").await;
        drop(late);

        // Its window stayed, so a key starts it again, as any park's,
        // and with as many unasked quits as at first.
        window.types("x").await;
        pid = runs_anew(&dir, &mut changes, pid).await;
        window.types("echo woke $((5 * 7)); exit 79\r").await;
        window.sees("woke 35").await;
        runs_anew(&dir, &mut changes, pid).await;
        window.types("echo woken $((6 * 7)); exit 3\r").await;
        window.sees("woken 42").await;
        assert_eq!(exited(holder).await, Some(3), "a release still ends it");
    }

    #[test]
    fn the_too_often_line_says_the_bound_it_keeps() {
        let line = String::from_utf8_lossy(UNASKED_LINE);
        let said = format!(
            "It quit unasked {} times within {} s",
            UNASKED_MOST + 1,
            UNASKED_WITHIN.as_secs()
        );
        assert!(line.contains(&said), "{line:?} says {said:?}");
    }

    #[test]
    fn only_its_own_code_or_signal_says_a_program_quit_unasked() {
        let exited = |code: i32| ExitStatus::from_raw(code << 8);
        assert!(ended_unasked(exited(UNASKED)), "its code");
        assert!(
            ended_unasked(ExitStatus::from_raw(UNASKED_SIGNAL)),
            "its signal"
        );
        for meant in [0, 1, PARKED, i32::from(GONE)] {
            assert!(!ended_unasked(exited(meant)), "exit {meant} was meant");
        }
        for signal in [Signal::TERM, Signal::KILL, Signal::HUP, Signal::USR1] {
            let signal = signal.as_raw();
            assert!(
                !ended_unasked(ExitStatus::from_raw(signal)),
                "signal {signal}"
            );
        }
    }

    // A room's session runs below a first process of its own, which
    // ends with 128 and the number of the signal that ended its pi, so
    // its holder saw a pi that quit unasked by its signal as an exit it
    // meant, and its window went with it (read from the room's reaper,
    // 5 December 2026).
    #[test]
    fn its_signal_said_by_a_first_process_says_a_program_quit_unasked() {
        let exited = |code: i32| ExitStatus::from_raw(code << 8);
        let below = 128 + UNASKED_SIGNAL;
        assert!(
            ended_unasked(exited(below)),
            "exit {below} is its signal, as a first process says one"
        );
        #[cfg(target_os = "linux")]
        assert_eq!(below, 140, "the number the protocol gives for Linux");
        let others = [Signal::TERM, Signal::KILL, Signal::HUP, Signal::USR1];
        for meant in others.map(|signal| 128 + signal.as_raw()) {
            assert!(
                !ended_unasked(exited(meant)),
                "exit {meant} says another signal"
            );
        }
        for meant in [128, UNASKED_SIGNAL] {
            assert!(!ended_unasked(exited(meant)), "exit {meant} says none");
        }
    }

    #[test]
    fn only_unasked_quits_close_together_count_as_too_often() {
        let start = Instant::now();
        let mut quits = Vec::new();
        for after in 0..UNASKED_MOST {
            let at = start + Duration::from_secs(u64::try_from(after).expect("a few"));
            assert!(
                !quits_too_often(&mut quits, at),
                "quit {after} starts again"
            );
        }
        assert!(
            quits_too_often(&mut quits, start + Duration::from_secs(10)),
            "one more within a minute is too often"
        );
        assert!(
            quits.is_empty(),
            "it is parked, so once woken it starts afresh"
        );
        for after in 0..UNASKED_MOST {
            let at = start + Duration::from_secs(u64::try_from(after).expect("a few"));
            quits_too_often(&mut quits, at);
        }
        // The first, a whole minute before, counts no more, so with only
        // two others this one starts again.
        assert!(
            !quits_too_often(&mut quits, start + UNASKED_WITHIN),
            "a quit a whole minute after the first counts it no more"
        );
        assert_eq!(quits.len(), UNASKED_MOST, "the first is let go: {quits:?}");
        // Those at one and two seconds, and the minute's, are all still
        // within a minute of the next.
        assert!(
            quits_too_often(
                &mut quits,
                start + UNASKED_WITHIN + Duration::from_millis(500)
            ),
            "three within the minute before make one more too often"
        );
        assert!(
            !quits_too_often(&mut quits, start + UNASKED_WITHIN * 3),
            "and a quit after the park is the first again"
        );
        assert_eq!(quits.len(), 1, "only it is counted");
    }

    #[test]
    fn a_holder_starting_takes_away_what_one_before_it_left() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, id) = (root.path(), "window1");
        // A reached left behind would say a host never here was away.
        let left = [
            wake(dir, id),
            again(dir, id),
            next(dir, id),
            steers(dir, id),
            gone(dir, id),
            reached(dir, id),
            // The fence a node said an earlier hold as this id started in
            // would let this one read as that one did.
            dir.join(format!("{id}.fenced")),
        ];
        for file in &left {
            fs::write(file, "harbour-background").expect("a file written");
        }
        let _files = Files::fresh(dir, id);
        let kept: Vec<_> = left.iter().filter(|file| file.exists()).collect();
        assert!(kept.is_empty(), "each is taken away: {kept:?} were kept");
    }

    #[tokio::test]
    async fn a_gone_file_another_process_wrote_ends_it_as_any_exit() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        // A process under it, with a pid of its own, says so for its own
        // reasons, and the program exits 69 as an unavailable tool may.
        window
            .types("sh -c 'echo \"$$ away\" > \"$MYCELIUM_GONE\"'; exit 69\r")
            .await;
        assert_eq!(
            exited(holder).await,
            Some(69),
            "only the program the holder started is heeded"
        );
    }

    #[tokio::test]
    async fn a_program_whose_pi_host_never_ran_here_says_so_and_keeps_its_window() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("echo \"$$ unseen\" > \"$MYCELIUM_GONE\"; exit 69\r")
            .await;
        window
            .sees("No pi host by that name has run here since this window opened")
            .await;
        let away = listed_parked(&dir, &mut changes, true).await;
        assert_eq!(away.pid, 0, "it waits for one, its window kept");
        assert!(
            !window.seen.contains("pi host is away"),
            "it isn't told a host it never had is away: {:?}",
            window.seen
        );
    }

    #[tokio::test]
    async fn a_gone_file_keeps_only_a_69_and_a_release_or_an_end_still_ends_it() {
        for code in [3, 0] {
            let root = tempfile::tempdir().expect("a temporary folder");
            let (dir, held, holder) = holding_sh(root.path()).await;
            let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
            window
                .types(&format!(
                    "echo \"$$ away\" > \"$MYCELIUM_GONE\"; exit {code}\r"
                ))
                .await;
            assert_eq!(
                exited(holder).await,
                Some(code),
                "a gone file before exit {code} ends the holder all the same"
            );
        }
    }

    // A2VLJN and KP0L6A (2026-11-21): a Mac's pi quitting to park hung on
    // a name lookup until a signal ended it, so its holder ended its window.
    #[tokio::test]
    async fn a_program_that_said_it_parks_stays_parked_however_its_quit_ends() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        // A shell takes no TERM, so its end by a signal is a KILL's.
        window
            .types("echo first $((40 + 2)); : > \"$MYCELIUM_PARKED\"; kill -KILL $$\r")
            .await;
        window.sees("first 42").await;
        window.sees("Parked").await;
        let parked = listed_parked(&dir, &mut changes, true).await;
        assert_eq!(parked.pid, 0, "it is parked, with no process");
        assert!(
            !super::super::parked(&dir, &held.id).exists(),
            "its word is taken, so a later run's end is judged on its own"
        );
        window.types("x").await;
        let again = listed_parked(&dir, &mut changes, false).await;
        assert!(
            again.pid != 0 && again.pid != held.pid,
            "a key starts it again as a new process"
        );
        // So does one whose quit a room's first process says as its
        // unasked signal: it said it parks, so it isn't started again.
        let below = 128 + UNASKED_SIGNAL;
        let parks = format!("echo then $((20 + 3)); : > \"$MYCELIUM_PARKED\"; exit {below}\r");
        window.types(&parks).await;
        window.sees("then 23").await;
        let parked = listed_parked(&dir, &mut changes, true).await;
        assert_eq!(parked.pid, 0, "it is parked again, not started");
    }

    #[tokio::test]
    async fn a_program_ended_by_a_signal_having_said_nothing_ends_its_holder() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("kill -KILL $$\r").await;
        assert_eq!(
            exited(holder).await,
            None,
            "a signal's end with no word of parking ends it, as before"
        );
    }

    #[tokio::test]
    async fn a_window_joining_while_its_pi_host_is_away_is_told_so() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let mut first = Joined::join(socket(&dir, &held.id), WINDOW, None);
        first
            .types("echo \"$$ away\" > \"$MYCELIUM_GONE\"; exit 69\r")
            .await;
        first.sees("pi host is away").await;
        // Nothing more is shown until it tries again, so a window joining now
        // is told by the holder itself.
        let mut late = Joined::join(socket(&dir, &held.id), WINDOW, None);
        late.sees("pi host is away").await;
    }

    #[test]
    fn a_gone_programs_pause_doubles_while_its_pi_host_stays_away() {
        assert_eq!(gone_pause(1), GONE_AGAIN, "the first try waits the least");
        assert_eq!(gone_pause(0), GONE_AGAIN, "no run is the same as one");
        assert_eq!(gone_pause(2), GONE_AGAIN * 2, "each try doubles the pause");
        assert_eq!(gone_pause(40), GONE_AGAIN_MOST, "the pause stops growing");
        assert_eq!(gone_pause(u32::MAX), GONE_AGAIN_MOST, "and never wraps");
    }

    #[test]
    fn a_run_long_enough_counts_as_its_pi_host_having_been_back() {
        let brief = GONE_AGAIN;
        assert_eq!(
            gone_runs_after(0, true, brief),
            1,
            "the first gone run counts"
        );
        assert_eq!(gone_runs_after(3, true, brief), 4, "each in a row counts");
        assert_eq!(
            gone_runs_after(3, true, GONE_AGAIN_MOST),
            1,
            "a run that lasted starts the count again"
        );
        assert_eq!(
            gone_runs_after(3, false, brief),
            0,
            "a run not gone ends it"
        );
        assert_eq!(
            gone_runs_after(u32::MAX, true, brief),
            u32::MAX,
            "and never wraps"
        );
    }

    /// What is shown, as a holder makes it, with nobody joined yet, and
    /// nothing said on this thread's log by a test before it.
    fn shown() -> Shown {
        LOGGED.with(|said| said.borrow_mut().clear());
        let (output, _) = broadcast::channel(OUTPUT_BACKLOG);
        Shown {
            modes: Mutex::new(Modes::default()),
            title: Mutex::new(Title::default()),
            output,
            over: watch::Sender::new(false),
            said: Mutex::new(None),
            standing: Mutex::new(None),
            typed: Mutex::new(Vec::new()),
            literal: Mutex::new(false),
            keyed: Mutex::new(false),
            echo: Mutex::new(Vec::new()),
            id: "HELD".to_owned(),
            saying: Mutex::new(None),
            log: logged,
            drew: watch::Sender::new(0),
            tail: Mutex::new(Tail::default()),
        }
    }

    std::thread_local! {
        /// What a test's holder has said on its log, on the test's thread.
        static LOGGED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// Keeps `line` as said on the log, for [`said_on_the_log`].
    fn logged(line: &str) {
        LOGGED.with(|said| said.borrow_mut().push(line.to_owned()));
    }

    /// What this test's holder has said on its log so far, taken away.
    fn said_on_the_log() -> Vec<String> {
        LOGGED.with(|said| std::mem::take(&mut *said.borrow_mut()))
    }

    /// Whether `bytes` hold `line` anywhere.
    fn holds(bytes: &[u8], line: &[u8]) -> bool {
        bytes.windows(line.len()).any(|window| window == line)
    }

    #[test]
    fn the_away_line_stands_over_the_ended_runs_last_output_until_a_start() {
        let shown = shown();
        shown.stands(GONE_LINE);
        // Attach's last words, read only after the holder has spoken.
        shown.show(b"mycelium: the pi host harbour-background can't be reached\r\n");
        let (first, _) = shown.join();
        assert!(
            holds(&first, GONE_LINE),
            "a window joining is told its pi host is away: {:?}",
            String::from_utf8_lossy(&first)
        );
        shown.started();
        let (first, _) = shown.join();
        assert!(
            !holds(&first, GONE_LINE),
            "once it starts again, it no longer says so: {:?}",
            String::from_utf8_lossy(&first)
        );
    }

    #[test]
    fn the_away_line_stands_over_attachs_leaving_in_a_window_already_joined() {
        let shown = shown();
        let (_, mut joined) = shown.join();
        shown.show(b"\x1b[?1049h\x1b[?1004h");
        shown.stands(GONE_LINE);
        // Attach's leaving, read only after the holder has spoken: it turns
        // focus reporting off and goes back to the main screen.
        shown.show(b"\x1b[?1004l\x1b[?1049lmycelium: the pi host has gone\r\n");
        assert!(
            shown.reports_focus(),
            "a focus still wakes it once attach has left"
        );
        let mut seen = Vec::new();
        while let Ok(bytes) = joined.try_recv() {
            seen.extend_from_slice(&bytes);
        }
        let left = seen
            .windows(b"\x1b[?1049l".len())
            .position(|window| window == b"\x1b[?1049l")
            .expect("the window was shown attach leaving");
        assert!(
            holds(&seen[left..], GONE_LINE),
            "the window already joined is told again after it: {:?}",
            String::from_utf8_lossy(&seen)
        );
        shown.started();
        let (_, mut later) = shown.join();
        shown.show(b"what starts draws");
        let mut drawn = Vec::new();
        while let Ok(bytes) = later.try_recv() {
            drawn.extend_from_slice(&bytes);
        }
        assert!(
            !holds(&drawn, GONE_LINE),
            "once it starts again, the line isn't drawn over it: {:?}",
            String::from_utf8_lossy(&drawn)
        );
    }

    #[tokio::test]
    async fn a_program_whose_pi_host_is_gone_starts_again_by_itself() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("echo \"$$ away\" > \"$MYCELIUM_GONE\"; exit 69\r")
            .await;
        window.sees("pi host is away").await;
        listed_parked(&dir, &mut changes, true).await;
        // No key: it tries again once its pause is up, as its host may be back.
        let first = Instant::now();
        let again = listed_parked(&dir, &mut changes, false).await;
        let first = first.elapsed();
        assert!(again.pid != 0, "it runs again with nobody at its window");
        // Its host still away, the next pause is twice the first, the run
        // between too short to count as the host having been back.
        window
            .types("echo \"$$ away\" > \"$MYCELIUM_GONE\"; exit 69\r")
            .await;
        listed_parked(&dir, &mut changes, true).await;
        let second = Instant::now();
        listed_parked(&dir, &mut changes, false).await;
        let second = second.elapsed();
        assert!(
            second >= GONE_AGAIN * 3 / 2,
            "each try in a row waits longer: {first:?}, then {second:?}"
        );
        window.types("echo back $((6 * 7))\r").await;
        window.sees("back 42").await;
        assert_eq!(
            resumes_now(root.path()),
            [],
            "trying again by itself is no resume, as nobody woke it"
        );
    }

    /// A command resuming the session `01a1-ab`, saying so as it starts.
    fn resuming() -> Vec<String> {
        [
            "sh",
            "-c",
            "echo resumed-$1; exec sh",
            "--session",
            "01a1-ab",
        ]
        .map(str::to_owned)
        .to_vec()
    }

    /// A stand-in node at `socket`, answering the first ask it is sent
    /// once `go` is told, and saying what it was asked.
    fn stand_in_node(socket: &Path) -> (oneshot::Sender<()>, JoinHandle<String>) {
        let listener = tokio::net::UnixListener::bind(socket).expect("the node's socket binds");
        let (go, told) = oneshot::channel::<()>();
        let node = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("a holder asks");
            let (reading, mut writing) = stream.into_split();
            let mut asked = String::new();
            tokio::io::AsyncBufReadExt::read_line(
                &mut tokio::io::BufReader::new(reading),
                &mut asked,
            )
            .await
            .expect("its ask is read");
            if told.await.is_ok() {
                let _ = writing.write_all(b"{\"Ok\":\"Turn\"}\n").await;
            }
            asked
        });
        (go, node)
    }

    // Council 000037: a node that took a holder's ask and never answered
    // kept its program waiting until a key.
    #[tokio::test]
    async fn a_program_whose_node_says_nothing_starts_by_itself() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let node = root.path().join("work.sock");
        // It takes the ask, says that the turn waits once it is told
        // to, and keeps the connection, saying nothing more.
        let listener = tokio::net::UnixListener::bind(&node).expect("the node's socket binds");
        let (says, told) = oneshot::channel::<()>();
        let _silent = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("a holder asks");
            let _ = told.await;
            let _ = stream.write_all(b"{\"Ok\":\"Waits\"}\n").await;
            std::future::pending::<()>().await;
        });
        let (dir, held, _holder) = holding_in(
            root.path(),
            Vec::new(),
            Given(Vec::new()),
            resuming(),
            Some(node),
        )
        .await;
        let mut window = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        window.sees("Waiting its turn").await;
        let began = Instant::now();
        says.send(()).expect("the node stands");
        window.sees("resumed-01a1-ab").await;
        assert!(
            began.elapsed() >= Duration::from_secs(10),
            "it starts only once its node has said nothing for ten seconds: {:?}",
            began.elapsed()
        );
        // Its wait is a step of its resume all the same.
        let kept = resumes_kept(root.path(), 1).await;
        assert_eq!(steps_of(&kept[0]), ["turn", "start", "drawn"], "{kept:?}");
    }

    #[tokio::test]
    async fn a_resuming_program_waits_for_its_turn_from_the_node() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let node = root.path().join("work.sock");
        let (go, asked) = stand_in_node(&node);
        let (dir, held, _holder) = holding_in(
            root.path(),
            Vec::new(),
            Given(Vec::new()),
            resuming(),
            Some(node),
        )
        .await;
        assert!(
            held.parked && held.pid == 0,
            "it runs nothing while it waits: {held:?}"
        );
        let mut window = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        window.sees("Waiting its turn").await;
        assert!(
            !window.seen.contains("resumed-"),
            "nothing starts before its turn: {:?}",
            window.seen
        );
        let _ = go.send(());
        // Its program may draw nothing for a while, as an attach waiting on
        // a machine's busy pi host, so the window says it is under way.
        window.sees(REOPENING_SAYS).await;
        window.sees("resumed-01a1-ab").await;
        assert!(
            window.seen.find(REOPENING_SAYS) < window.seen.find("resumed-"),
            "it says so before its program draws: {:?}",
            window.seen
        );
        let asked = asked.await.expect("the node was asked");
        assert_eq!(
            serde_json::from_str::<crate::wire::Request>(&asked).ok(),
            Some(crate::wire::Request::TurnTold {
                session: "01a1-ab".to_owned()
            }),
            "for the session it resumes, told while it waits"
        );
        // Its wait for its turn is a step of its resume, named by the
        // session its program resumes.
        let kept = resumes_kept(root.path(), 1).await;
        let resume = &kept[0];
        assert_eq!(
            (resume.act, resume.subject.as_str()),
            (Act::Resume, "01a1-ab"),
            "{resume:?}"
        );
        assert_eq!(steps_of(resume), ["turn", "start", "drawn"], "{resume:?}");
    }

    #[tokio::test]
    async fn a_key_typed_starts_a_waiting_program_at_once() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let node = root.path().join("work.sock");
        // The node never answers, as one with every place taken.
        let (_never, _node) = stand_in_node(&node);
        let (dir, held, _holder) = holding_in(
            root.path(),
            Vec::new(),
            Given(Vec::new()),
            resuming(),
            Some(node),
        )
        .await;
        let mut window = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        window.sees("Waiting its turn").await;
        window.types("x").await;
        // The key was heard, though its program may not draw for a while.
        window.sees(REOPENING_SAYS).await;
        window.sees("resumed-01a1-ab").await;
        assert!(
            window.seen.find(REOPENING_SAYS) < window.seen.find("resumed-"),
            "it says so before its program draws: {:?}",
            window.seen
        );
        // The key that started it is spent, as a parked program's wake is.
        window.types("echo typed $((6 * 7))\r").await;
        window.sees("typed 42").await;
    }

    /// A stand-in node giving turns as a test adds places: each ask is
    /// counted and waits for a place.
    struct Turnstile {
        asked: Arc<AtomicUsize>,
        places: Arc<tokio::sync::Semaphore>,
    }

    /// A [`Turnstile`] at `socket`, with no place to give yet.
    fn turnstile(socket: &Path) -> Turnstile {
        let listener = tokio::net::UnixListener::bind(socket).expect("the node's socket binds");
        let turnstile = Turnstile {
            asked: Arc::default(),
            places: Arc::new(tokio::sync::Semaphore::new(0)),
        };
        let (asked, places) = (turnstile.asked.clone(), turnstile.places.clone());
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(gives_a_turn(stream, asked.clone(), places.clone()));
            }
        });
        turnstile
    }

    /// Answers the ask on `stream` once a place is free for it. A holder
    /// that stops waiting hangs up, and takes no place.
    async fn gives_a_turn(
        stream: UnixStream,
        asked: Arc<AtomicUsize>,
        places: Arc<tokio::sync::Semaphore>,
    ) {
        use tokio::io::AsyncBufReadExt;
        let (reading, mut writing) = stream.into_split();
        let mut lines = tokio::io::BufReader::new(reading).lines();
        if !matches!(lines.next_line().await, Ok(Some(_))) {
            return;
        }
        asked.fetch_add(1, Ordering::SeqCst);
        tokio::select! {
            place = places.acquire() => {
                if let Ok(place) = place {
                    place.forget();
                    let _ = writing.write_all(b"{\"Ok\":\"Turn\"}\n").await;
                }
            }
            _ = lines.next_line() => {}
        }
    }

    /// Whether the one program held in `dir` runs, rather than being
    /// parked or waiting its turn.
    fn runs_in(dir: &Path) -> bool {
        listed(dir).first().is_some_and(|one| !one.parked)
    }

    /// Waits until `count` of the programs held in `dirs` run.
    async fn run_in(dirs: &[PathBuf], count: usize) {
        let mut look = tokio::time::interval(Duration::from_millis(20));
        tokio::time::timeout(PATIENCE, async {
            while dirs.iter().filter(|dir| runs_in(dir)).count() != count {
                look.tick().await;
            }
        })
        .await
        .unwrap_or_else(|_| panic!("{count} of them never ran at once"));
    }

    // 5 December: a word sent to every session woke 11 to 16 parked pi
    // at once, three times over, and the machine's load reached 70 to 78.
    #[tokio::test]
    async fn parked_programs_woken_together_each_wait_their_turn_and_a_key_starts_one_now() {
        // Two more than a node lets through at once.
        const WOKEN: usize = 6;
        let root = tempfile::tempdir().expect("a temporary folder");
        let node = root.path().join("work.sock");
        let turns = turnstile(&node);
        let mut dirs = Vec::new();
        let mut windows = Vec::new();
        let mut holders = Vec::new();
        for at in 0..WOKEN {
            let folder = root.path().join(at.to_string());
            fs::create_dir(&folder).expect("its folder is made");
            let (dir, held, holder) = holding_in(
                &folder,
                Vec::new(),
                Given(Vec::new()),
                vec!["sh".to_owned()],
                Some(node.clone()),
            )
            .await;
            let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
            // It names what resumes it as it parks, as a pi does.
            window
                .types(&format!(
                    concat!(
                        r#"printf '%s' '["sh","-c","echo resumed-$1; exec sh","--session","s-{}"]'"#,
                        " > \"$MYCELIUM_AGAIN\"; exit 75\r",
                    ),
                    at
                ))
                .await;
            window.sees("Parked").await;
            dirs.push(dir);
            windows.push(window);
            holders.push((held, holder));
        }
        for (dir, (held, _)) in dirs.iter().zip(&holders) {
            fs::write(wake(dir, &held.id), b"{}").expect("its wake is written");
        }

        // Each asks its node before it starts.
        let mut look = tokio::time::interval(Duration::from_millis(20));
        tokio::time::timeout(PATIENCE, async {
            while turns.asked.load(Ordering::SeqCst) < WOKEN {
                assert!(
                    !dirs.iter().any(|dir| runs_in(dir)),
                    "a woken program started before it asked its node for a turn"
                );
                look.tick().await;
            }
        })
        .await
        .expect("each woken program asks its node for a turn");

        // Only those given a turn start, however long the rest wait.
        turns.places.add_permits(WOKEN - 2);
        run_in(&dirs, WOKEN - 2).await;
        tokio::time::sleep(WAKE_LOOK * 2).await;
        let waiting: Vec<usize> = (0..WOKEN).filter(|at| !runs_in(&dirs[*at])).collect();
        assert_eq!(waiting.len(), 2, "two still wait their turn: {waiting:?}");
        let turned = (0..WOKEN)
            .find(|at| !waiting.contains(at))
            .expect("one was given its turn");
        windows[turned].sees(&format!("resumed-s-{turned}")).await;
        // Its wait is a step of its resume, as a first start's is.
        let kept = resumes_kept(&root.path().join(turned.to_string()), 1).await;
        assert_eq!(
            (kept[0].act, kept[0].subject.clone()),
            (Act::Resume, format!("s-{turned}")),
            "{kept:?}"
        );
        assert_eq!(steps_of(&kept[0]), ["turn", "start", "drawn"], "{kept:?}");

        // A key typed in a window starts its program now, with no turn.
        let keyed = waiting[0];
        windows[keyed].sees("Waiting its turn").await;
        windows[keyed].types("x").await;
        windows[keyed].sees(&format!("resumed-s-{keyed}")).await;
        run_in(&dirs, WOKEN - 1).await;
        assert!(!runs_in(&dirs[waiting[1]]), "the last still waits");

        // The one a key started left the queue, so the next place is the
        // last one's.
        turns.places.add_permits(1);
        run_in(&dirs, WOKEN).await;
        windows[waiting[1]]
            .sees(&format!("resumed-s-{}", waiting[1]))
            .await;
        for (dir, (held, _)) in dirs.iter().zip(&holders) {
            assert!(
                !wake(dir, &held.id).exists(),
                "each wake is spent once its program started"
            );
        }
    }

    #[tokio::test]
    async fn a_wake_file_starts_no_program_waiting_its_first_turn() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let node = root.path().join("work.sock");
        let (go, _asked) = stand_in_node(&node);
        let (dir, held, _holder) = holding_in(
            root.path(),
            Vec::new(),
            Given(Vec::new()),
            resuming(),
            Some(node),
        )
        .await;
        let mut window = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        window.sees("Waiting its turn").await;

        // Nothing says a holder looked and let it be, so the wake is
        // given three of the holder's looks to start it, and mustn't.
        let waking = wake(&dir, &held.id);
        fs::write(&waking, b"{}").expect("the wake is written");
        tokio::time::sleep(WAKE_LOOK * 3).await;
        assert!(!runs_in(&dir), "a wake starts nothing before its turn");

        let _ = go.send(());
        window.sees("resumed-01a1-ab").await;
        assert!(
            !waking.exists(),
            "the wake is spent with its turn, so its next park is no restart"
        );
    }

    #[tokio::test]
    async fn a_window_joining_before_its_program_draws_is_told_it_is_reopening() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let node = root.path().join("work.sock");
        let (go, _asked) = stand_in_node(&node);
        // It draws nothing until a line is typed, as an attach waiting on a
        // busy pi host draws nothing until the host answers.
        let silent = [
            "sh",
            "-c",
            "read -r go; echo resumed-$1; exec sh",
            "--session",
            "01a1-ab",
        ]
        .map(str::to_owned)
        .to_vec();
        let (dir, held, _holder) = holding_in(
            root.path(),
            Vec::new(),
            Given(Vec::new()),
            silent,
            Some(node),
        )
        .await;
        let mut first = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        first.sees("Waiting its turn").await;
        let _ = go.send(());
        first.sees(REOPENING_SAYS).await;
        let mut second = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        second.sees(REOPENING_SAYS).await;
        assert!(
            !second.seen.contains("Waiting its turn"),
            "it isn't told it waits once its turn came: {:?}",
            second.seen
        );
        first.types("now\r").await;
        first.sees("resumed-01a1-ab").await;
        second.sees("resumed-01a1-ab").await;
        for window in [&first, &second] {
            assert!(
                !window.seen.contains(STARTING_SAYS),
                "a resume isn't told it's a new start: {:?}",
                window.seen
            );
        }
        // One joining once it drew is told nothing it drew over.
        let mut third = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        third.types("echo late $((2 * 3))\r").await;
        third.sees("late 6").await;
        assert!(
            !third.seen.contains(REOPENING_SAYS),
            "its program has drawn over it: {:?}",
            third.seen
        );
    }

    #[tokio::test]
    async fn a_window_joined_before_a_new_program_draws_is_told_it_is_starting() {
        let root = tempfile::tempdir().expect("a temporary folder");
        // It draws nothing until a line is typed, as pi on a loaded machine
        // draws nothing for minutes.
        let silent = ["sh", "-c", "read -r go; echo drew-$((6 * 7)); exec sh"]
            .map(str::to_owned)
            .to_vec();
        let (dir, held, _holder) =
            holding_in(root.path(), Vec::new(), Given(Vec::new()), silent, None).await;
        let mut first = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        first.sees(STARTING_SAYS).await;
        let mut second = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        second.sees(STARTING_SAYS).await;
        // Typed into the window still blank, echoed back by the terminal
        // before its program has read it.
        first.types("now\r").await;
        first.sees("drew-42").await;
        second.sees("drew-42").await;
        let line = std::str::from_utf8(STARTING_LINE).expect("plain bytes");
        let cleared = std::str::from_utf8(STARTING_CLEARED).expect("plain bytes");
        for window in [&first, &second] {
            let at = |text: &str| {
                window
                    .seen
                    .find(text)
                    .unwrap_or_else(|| panic!("it was shown {text:?}: {:?}", window.seen))
            };
            assert!(
                at(line) < at(cleared)
                    && at(cleared) < at("now\r\n")
                    && at("now\r\n") < at("drew-"),
                "the line stands through the echo, held back until its program draws: {:?}",
                window.seen
            );
            assert_eq!(
                window.seen.matches(cleared).count(),
                1,
                "it is taken away once: {:?}",
                window.seen
            );
        }
        // One joining once it drew is told nothing it drew over.
        let mut third = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        third.types("echo late $((2 * 3))\r").await;
        third.sees("late 6").await;
        assert!(
            !third.seen.contains(STARTING_SAYS),
            "its program has drawn over it: {:?}",
            third.seen
        );
    }

    /// What `given` alone is echoed as, typed after no literal-next key.
    fn echo_of(given: &[u8]) -> Vec<u8> {
        as_echoed(given, &mut false)
    }

    #[test]
    fn what_is_typed_is_kept_as_a_terminal_echoes_it() {
        assert_eq!(
            echo_of(b"a\r\tb\n\x1b[A\x03\x7f\x15\x17"),
            b"a\n\tb\n^[[A^C\x7f\x7f\x7f".to_vec(),
            "line ends as one, control keys by their letter, erasing keys as where they were"
        );
        assert_eq!(
            echo_of(b"\x04a\x11b\x13"),
            b"ab".to_vec(),
            "end of file, stop and start, as a terminal never echoes them"
        );
        assert_eq!(
            echo_of(b"\x16\x04\x16\x7f\x16\r\x16a"),
            b"^\x08^D^\x08^?^\x08^M^\x08a".to_vec(),
            "a key after the literal-next key, as itself"
        );
        let mut literal = false;
        let keys: Vec<Vec<u8>> = [b"\x16", b"\x04", b"\x16", b"\x7f", b"\x04"]
            .iter()
            .map(|key| as_echoed(&key[..], &mut literal))
            .collect();
        assert_eq!(
            keys.concat(),
            b"^\x08^D^\x08^?".to_vec(),
            "a key given apart from the literal-next key before it, as itself, and none after"
        );
    }

    #[test]
    fn the_log_says_why_the_starting_line_went_quoting_the_start_of_what_came() {
        // A quote, a backslash and a right-to-left override, each of which
        // could end or turn the log's own quote, and controls.
        let drawn = [
            b"\x1b]0;\"\\\xe2\x80\xae\x07\n".as_slice(),
            &[b'x'; SHOWN_LOGGED],
        ]
        .concat();
        let stood = Duration::from_millis(5);
        let said = starting_line_went("HELD", stood, "its program drew", Some(&drawn));
        assert_eq!(
            starting_line_went("HELD", stood, "its program drew", None),
            "mycelium: HELD's starting line went after 5ms, as its program drew, \
             unquoted as keys were typed",
            "one quoting nothing says why, never as though nothing came"
        );
        assert_eq!(
            said,
            format!(
                "mycelium: HELD's starting line went after 5ms, as its program drew: \
                 \"\\x1b]0;\\\"\\\\\\xe2\\x80\\xae\\x07\\n{}\", cut at {SHOWN_LOGGED} of the {} \
                 bytes that came",
                "x".repeat(SHOWN_LOGGED - 11),
                drawn.len()
            ),
            "escaped, so nothing a program writes ends the quote or reaches whoever reads the \
             log, and cut to its bound, which it says in the bytes that came"
        );
        let split = [[b'y'; SHOWN_LOGGED - 1].as_slice(), "\u{e9}".as_bytes()].concat();
        assert!(
            starting_line_went("HELD", stood, "its program drew", Some(&split)).ends_with(
                &format!(
                    "{}\\xc3\", cut at 200 of the 201 bytes that came",
                    "y".repeat(199)
                )
            ),
            "cut by bytes before it's escaped, so a character the cut splits is half escaped \
             on the one line, and a sentence of 200 bytes is quoted whole"
        );
        assert!(
            starting_line_went("HELD", stood, "its program drew", Some(&[0x07; 60]))
                .ends_with(&format!(": \"{}\"", "\\x07".repeat(60))),
            "all controls and under its bound, it's quoted whole, each escaped, and says no cut"
        );
        assert!(
            starting_line_went("H\x1b\n", stood, "its program drew", None)
                .starts_with("mycelium: H\\x1b\\n's starting line went"),
            "an id given with controls is escaped too"
        );
    }

    #[test]
    fn the_log_quotes_no_key_typed_while_the_starting_line_stood() {
        let shown = shown();
        shown.says_start();
        shown.show(b"\x1b]0;title\x07");
        let said = said_on_the_log();
        let quoted = |one: &String| {
            one.starts_with("mycelium: HELD's starting line went after ")
                && one.ends_with(", as its program drew: \"\\x1b]0;title\\x07\"")
        };
        assert!(
            matches!(said.as_slice(), [one] if quoted(one)),
            "what came with nothing typed is quoted: {said:?}"
        );
        // Each case's log is read before the next, since a new Shown
        // clears it.
        // An echo read wrong: a terminal that drew before echoing.
        let shown = self::shown();
        shown.says_start();
        shown.keeps_typed(b"secret");
        shown.show(b"\x1b[Hsecret");
        let mut said = said_on_the_log();
        // Its program drawing a key again once its echo came back.
        let again = self::shown();
        again.says_start();
        again.keeps_typed(b"secret");
        again.show(b"secret");
        again.show(b"\x1b[Hsecret");
        said.extend(said_on_the_log());
        // Even a key that left only a literal-next key to come back.
        let literal = self::shown();
        literal.says_start();
        literal.keeps_typed(b"\x16");
        literal.show(b"drew");
        said.extend(said_on_the_log());
        // A key a terminal echoes as nothing, drawn by a program that
        // reads its keys itself.
        let unechoed = self::shown();
        unechoed.says_start();
        unechoed.keeps_typed(b"\x04");
        unechoed.show(b"^Dsecret");
        said.extend(said_on_the_log());
        assert_eq!(said.len(), 4, "each said once: {said:?}");
        let cases = [
            "echo read wrong",
            "a key drawn again",
            "a literal-next key",
            "a key echoed as nothing",
        ];
        for (said, case) in said.iter().zip(cases) {
            // "drew" is the log's own word, so what it quotes is found by
            // its quotes.
            assert!(
                !said.contains("secret") && !said.contains('"'),
                "{case}: no key quoted: {said}"
            );
            assert!(
                said.ends_with("as its program drew, unquoted as keys were typed"),
                "{case}: says why it quotes nothing: {said}"
            );
        }
    }

    #[test]
    fn a_line_end_or_an_erasure_a_read_cuts_leaves_the_starting_line_standing() {
        let cleared = std::str::from_utf8(STARTING_CLEARED).expect("plain bytes");
        let cases: [(&[u8], &[u8]); 3] = [
            (b"hi\r", b"hi\r\n"),
            (b"ab\x15", b"ab\x08 \x08\x08 \x08"),
            (b"ab\x15c", b"ab\x08 \x08\x08 \x08c"),
        ];
        for (typed, echo) in cases {
            for cut in 1..echo.len() {
                let shown = shown();
                shown.says_start();
                let (_, mut joined) = shown.join();
                shown.keeps_typed(typed);
                shown.show(&echo[..cut]);
                shown.show(&echo[cut..]);
                let typed = typed.escape_ascii();
                assert_eq!(
                    sent(&mut joined),
                    "",
                    "{typed} echoed, cut at {cut}: held, the line standing"
                );
                shown.show(b"drawn");
                assert_eq!(
                    sent(&mut joined),
                    format!("{cleared}{}drawn", String::from_utf8_lossy(echo)),
                    "{typed} echoed, cut at {cut}: the line goes as its program draws"
                );
            }
        }
    }

    #[test]
    fn a_held_line_end_drawn_after_goes_once_in_order() {
        let cleared = std::str::from_utf8(STARTING_CLEARED).expect("plain bytes");
        let shown = shown();
        shown.says_start();
        let (_, mut joined) = shown.join();
        shown.keeps_typed(b"hi\r");
        // Its `\r` held for the `\n` to come, the program draws instead.
        shown.show(b"hi\r");
        assert_eq!(sent(&mut joined), "", "held, the line standing");
        shown.show(b"drawn");
        assert_eq!(
            sent(&mut joined),
            format!("{cleared}hi\rdrawn"),
            "the held echo goes once, after the line and before the drawing"
        );
    }

    #[test]
    fn an_echo_is_told_apart_from_drawing() {
        assert_eq!(
            echoed(b"now\n", b"now\r\n"),
            (Vec::new(), 5),
            "a line, echoed"
        );
        assert_eq!(echoed(b"now", b"no"), (b"w".to_vec(), 2), "echoed in part");
        assert_eq!(
            echoed(b"now\n", b"now\r"),
            (b"\n".to_vec(), 4),
            "a line end the read cut is kept to be finished"
        );
        assert_eq!(
            echoed(&echo_of(b"a\x7fb"), b"a\x08 \x08b"),
            (Vec::new(), 5),
            "a key erased between"
        );
        assert_eq!(
            echoed(&echo_of(b"ab\x15c"), b"ab\x08 \x08\x08 \x08c"),
            (Vec::new(), 9),
            "a line killed, erasing each key"
        );
        assert_eq!(
            echoed(&echo_of(b"ab\x15"), b"ab\x08 \x08"),
            (vec![ERASING], 5),
            "a kill is kept through its erasures, as the next read may bring more"
        );
        assert_eq!(
            echoed(&echo_of(b"ab\x15"), b"ab\x08 \x08\x08"),
            (b" \x08\x7f".to_vec(), 6),
            "an erasure the read cut is kept to be finished, before the kill's place"
        );
        assert_eq!(
            echoed(b" \x08\x7f", b" \x08\x08 \x08"),
            (vec![ERASING], 5),
            "and finished by the next read"
        );
        assert_eq!(
            echoed(&echo_of(b"\x7fa"), b"a"),
            (Vec::new(), 1),
            "an erasing key on an empty line, echoed as nothing"
        );
        assert_eq!(
            echoed(b"", b"\x08 \x08drew"),
            (Vec::new(), 0),
            "erasures nobody typed are the program's own"
        );
        assert_eq!(
            echoed(b"ab", b"a\x08 \x08b"),
            (b"b".to_vec(), 1),
            "as are those after a key with no erasing key typed"
        );
        assert_eq!(
            echoed(&echo_of(b"\x04\x13now"), b"now"),
            (Vec::new(), 3),
            "keys a terminal never echoes leave the echo after them to be found"
        );
        assert_eq!(
            echoed(b"", b"drew"),
            (Vec::new(), 0),
            "drawn, nothing typed"
        );
        assert_eq!(
            echoed(b"", b"\r\ndrew"),
            (Vec::new(), 0),
            "a line end nobody typed is the program's own"
        );
        assert_eq!(
            echoed(b"now", b"now\r\n"),
            (Vec::new(), 3),
            "as is one after what was typed"
        );
        assert_eq!(
            echoed(b"now\n", b"now\r\n\x1b[2J"),
            (Vec::new(), 5),
            "drawn in the same read, after the echo"
        );
        assert_eq!(
            echoed(b"now", b"new"),
            (b"ow".to_vec(), 1),
            "drawn, not as typed"
        );
        assert_eq!(
            echoed(b"^[[A", b"^[[A"),
            (Vec::new(), 4),
            "an arrow key, echoed by its letter"
        );
        assert_eq!(
            echoed(b"^[[A", b"\x1b[?1049h"),
            (b"^[[A".to_vec(), 0),
            "an arrow key never echoed isn't the start of what's drawn"
        );
    }

    /// What `joined` has been sent so far, run together.
    fn sent(joined: &mut broadcast::Receiver<Arc<[u8]>>) -> String {
        let mut seen = Vec::new();
        while let Ok(bytes) = joined.try_recv() {
            seen.extend_from_slice(&bytes);
        }
        String::from_utf8_lossy(&seen).into_owned()
    }

    #[test]
    fn the_starting_line_stands_through_an_echo_and_goes_once_as_its_program_draws() {
        let shown = shown();
        shown.says_start();
        let (first, mut joined) = shown.join();
        assert!(holds(&first, STARTING_LINE), "a window joining is told it");
        shown.keeps_typed(b"hi\r");
        shown.show(b"hi\r\n");
        let (first, _) = shown.join();
        assert!(
            holds(&first, STARTING_LINE),
            "one joining after an echo is told it still: {:?}",
            String::from_utf8_lossy(&first)
        );
        assert_eq!(sent(&mut joined), "", "the echo is held back");
        shown.keeps_typed(b"go");
        shown.show(b"go\r\ndrawn");
        shown.show(b"more");
        let (first, _) = shown.join();
        assert!(
            !holds(&first, STARTING_LINE),
            "one joining once it drew isn't: {:?}",
            String::from_utf8_lossy(&first)
        );
        let cleared = std::str::from_utf8(STARTING_CLEARED).expect("plain bytes");
        assert_eq!(
            sent(&mut joined),
            format!("{cleared}hi\r\ngo\r\ndrawnmore"),
            "drawing takes it away once, then the echo held back, then the program's own line end"
        );
        shown.keeps_typed(b"late");
        assert!(
            shown
                .typed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_empty(),
            "nothing typed once it's gone is kept"
        );
    }

    #[test]
    fn a_key_typed_after_the_literal_next_key_on_its_own_is_echoed_as_itself() {
        let shown = shown();
        shown.says_start();
        let (_, mut joined) = shown.join();
        shown.keeps_typed(b"\x16");
        shown.keeps_typed(b"\x04");
        shown.show(b"^\x08^D");
        assert_eq!(sent(&mut joined), "", "its echo is held, the line standing");
        shown.keeps_typed(b"\x04");
        shown.keeps_typed(b"\x16");
        shown.show(b"^D");
        let cleared = std::str::from_utf8(STARTING_CLEARED).expect("plain bytes");
        assert_eq!(
            sent(&mut joined),
            format!("{cleared}^\x08^D^D"),
            "a ^D on its own is never echoed, and the literal-next key after it waits on \
             its own echo, so a ^D that came was drawn"
        );
        // Said again, the line takes a ^D as unechoed, never as the
        // literal-next key's, which went with the line before.
        shown.says_start();
        shown.keeps_typed(b"\x04");
        shown.show(b"^D");
        let line = std::str::from_utf8(STARTING_LINE).expect("plain bytes");
        assert_eq!(
            sent(&mut joined),
            format!("{line}{cleared}^D"),
            "no literal-next key is kept once the line has gone, so a ^D drawn takes the \
             next line away"
        );
    }

    #[test]
    fn what_is_typed_and_echoed_while_it_starts_is_kept_to_a_bound() {
        // Keys, a kill erasing each and keys after, so their echo fills
        // its bound exactly with keys still to be echoed past it.
        let erased = (ECHO_HELD - 1) / (1 + ERASED.len());
        let after = ECHO_HELD - erased * (1 + ERASED.len());
        let typed = [vec![b'a'; erased], vec![0x15], vec![b'a'; TYPED_KEPT + 9]].concat();
        let shown = shown();
        shown.says_start();
        shown.keeps_typed(&typed);
        assert_eq!(
            shown
                .typed
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .len(),
            TYPED_KEPT,
            "typed is kept to its bound"
        );
        let (_, mut joined) = shown.join();
        let held = [vec![b'a'; erased], ERASED.repeat(erased), vec![b'a'; after]].concat();
        assert_eq!(held.len(), ECHO_HELD, "the echo fills the bound");
        shown.show(&held);
        assert_eq!(sent(&mut joined), "", "an echo filling its bound is held");
        shown.show(b"a");
        let cleared = std::str::from_utf8(STARTING_CLEARED).expect("plain bytes");
        let held = std::str::from_utf8(&held).expect("plain bytes");
        assert_eq!(
            sent(&mut joined),
            format!("{cleared}{held}a"),
            "past it, the line goes, and what it held follows"
        );
        let said = said_on_the_log();
        assert!(
            matches!(said.as_slice(), [one] if one.ends_with(
                ", as more echo came than it holds, unquoted as keys were typed"
            )),
            "and the log quotes none of it: {said:?}"
        );
    }

    #[test]
    fn the_starting_line_goes_before_the_holders_next_words_or_an_end() {
        // Each holds an echo, which follows the line's going at once.
        let echoing = |starting: &Shown| {
            starting.keeps_typed(b"x");
            starting.show(b"x");
        };
        let next = |joined: &mut broadcast::Receiver<Arc<[u8]>>| joined.try_recv().ok();
        let said = shown();
        said.says_start();
        let (_, mut joined) = said.join();
        echoing(&said);
        said.says(PARKED_LINE);
        assert_eq!(
            next(&mut joined).as_deref(),
            Some(STARTING_CLEARED),
            "first"
        );
        assert_eq!(next(&mut joined).as_deref(), Some(&b"x"[..]), "its echo");
        assert_eq!(
            next(&mut joined).as_deref(),
            Some(PARKED_LINE),
            "then parked"
        );
        let ended = shown();
        ended.says_start();
        let (_, mut joined) = ended.join();
        echoing(&ended);
        ended.ends();
        assert_eq!(
            next(&mut joined).as_deref(),
            Some(STARTING_CLEARED),
            "a program ending before it drew leaves no line saying it starts"
        );
        assert_eq!(
            next(&mut joined).as_deref(),
            Some(&b"x"[..]),
            "and its echo is shown"
        );
        let away = shown();
        away.says_start();
        let (_, mut joined) = away.join();
        echoing(&away);
        away.stands(GONE_LINE);
        assert_eq!(
            next(&mut joined).as_deref(),
            Some(STARTING_CLEARED),
            "a line that stands takes it away first"
        );
        assert_eq!(
            next(&mut joined).as_deref(),
            Some(&b"x"[..]),
            "then the echo it held"
        );
        // A program parking before it drew is shown its parked words, with
        // a key typed and never echoed meanwhile.
        let parked = shown();
        parked.says_start();
        let (_, mut joined) = parked.join();
        parked.keeps_typed(b"x");
        let words = [FOCUS_ON, PARKED_LINE].concat();
        parked.show(&words);
        let cleared = std::str::from_utf8(STARTING_CLEARED).expect("plain bytes");
        assert_eq!(
            sent(&mut joined),
            format!("{cleared}{}", String::from_utf8_lossy(&words)),
            "parking takes it away before its words"
        );
    }

    #[test]
    fn a_windows_focus_reports_are_told_apart_from_what_it_typed() {
        assert_eq!(focus_of(b"\x1b[I"), (true, Vec::new()), "it came in front");
        assert_eq!(
            focus_of(b"\x1b[O"),
            (false, Vec::new()),
            "it went behind, which says nothing typed"
        );
        assert_eq!(
            focus_of(b"\x1b[Ox\x1b[Iy"),
            (true, b"xy".to_vec()),
            "keys typed between them are kept"
        );
        assert_eq!(
            focus_of(b"\x1b[A"),
            (false, b"\x1b[A".to_vec()),
            "an arrow is a key"
        );
    }

    #[tokio::test]
    async fn a_parked_program_starts_again_as_its_window_comes_in_front() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window.types("echo first $((40 + 2)); exit 75\r").await;
        window.sees("first 42").await;
        window.sees("\u{1b}[?1004h").await;
        window.sees("Parked").await;
        listed_parked(&dir, &mut changes, true).await;
        // One joining while it's parked is asked to say so too.
        let mut later = Joined::join(socket(&dir, &held.id), size, None);
        later.sees("\u{1b}[?1004h").await;

        later.types("\u{1b}[I").await;
        listed_parked(&dir, &mut changes, false).await;
        window.sees("\u{1b}[?1004l").await;
        // Running, it never asked for focus reports, so they don't reach
        // it as keys, whose line would fail with them before it.
        window
            .types("\u{1b}[O\u{1b}[Iecho again $((6 * 7))\r")
            .await;
        window.sees("again 42").await;
    }

    #[tokio::test]
    async fn a_parked_program_starts_again_when_its_wake_file_appears() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window.types("echo \"[$MYCELIUM_WAKE]\"; exit 75\r").await;
        let waking = wake(&dir, &held.id);
        window.sees(&format!("[{}]", waking.display())).await;
        listed_parked(&dir, &mut changes, true).await;

        fs::write(&waking, b"{}").expect("the wake is written");
        listed_parked(&dir, &mut changes, false).await;
        assert!(
            !waking.exists(),
            "the wake is spent once it woke the program"
        );
        window.types("echo woken $((6 * 7)); exit 4\r").await;
        window.sees("woken 42").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(4), "any other exit ends it");
        // Its wake is a resume, timed from the wake to its first drawing,
        // named by its hold, since its program names no session.
        let kept = resumes_kept(root.path(), 1).await;
        assert_eq!(
            kept.len(),
            1,
            "its first start is no resume, and its wake is kept once: {kept:?}"
        );
        let resume = &kept[0];
        assert_eq!(
            (resume.act, resume.subject.as_str(), resume.from.as_str()),
            (Act::Resume, "trial1", "kestrel"),
            "{resume:?}"
        );
        assert_eq!(steps_of(resume), ["start", "drawn"], "{resume:?}");
        assert_eq!(resume.failed, None, "it drew: {resume:?}");
        assert_eq!(
            resume.ms,
            resume.steps.iter().map(|took| took.ms).sum::<u64>(),
            "its whole is its steps: {resume:?}"
        );
    }

    /// Lands `body` in `inbox` as the mesh writes a steer: under another
    /// name first, then renamed whole.
    fn steer_lands(inbox: &Path, name: &str, body: &str) {
        let writing = inbox.join(format!(".{name}"));
        fs::write(&writing, body).expect("the steer is written");
        fs::rename(&writing, inbox.join(name)).expect("the steer lands");
    }

    // 14 November: a talk to a parked pi waited up to a minute for a
    // running one's look to write its wake file.
    #[tokio::test]
    async fn a_parked_program_starts_again_as_a_steer_that_wakes_it_lands_in_its_inbox() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let inbox = root.path().join("steer").join("ZJ62K2");
        fs::create_dir_all(&inbox).expect("the inbox is made");
        let (dir, held, _holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        let said = format!(
            r#"{{"inboxes":["{}"],"wakes":{{"acts":["close"],"talk":true,"resumeWithWords":true}}}}"#,
            inbox.display()
        );
        window
            .types(&format!(
                "printf '%s' '{said}' > \"$MYCELIUM_STEERS\"; exit 75\r"
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;
        let steering = steers(&dir, &held.id);
        assert!(steering.exists(), "the program said where its steers land");

        // Nothing says a holder looked and let it be, so a pause is given
        // two of the holder's looks to wake it, and mustn't.
        steer_lands(&inbox, "1-a.json", r#"{"act":"pause"}"#);
        let paused =
            tokio::time::timeout(WAKE_LOOK * 2, listed_parked(&dir, &mut changes, false)).await;
        assert!(paused.is_err(), "a pause leaves it parked");

        // Only the inbox's watch can wake it here: the holder's look arms
        // only inboxes it hasn't, and no pi writes the wake file. So its
        // waking at all proves a talk wakes it; how fast is the machine's
        // load, said rather than held to, since half a look failed 2 of 3
        // runs on a loaded machine (16 Nov).
        let landed = Instant::now();
        steer_lands(&inbox, "2-b.json", r#"{"text":"are you there?"}"#);
        listed_parked(&dir, &mut changes, false).await;
        eprintln!("a talk woke a parked program in {:?}", landed.elapsed());
        assert!(!steering.exists(), "what it said is spent once it woke");
        assert!(
            inbox.join("2-b.json").exists(),
            "the talk is left for the program to take"
        );
        window.types("echo woken $((6 * 7))\r").await;
        window.sees("woken 42").await;
    }

    #[tokio::test]
    async fn a_program_that_wakes_itself_as_it_parks_restarts_at_once_with_no_parked_line() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","echo restarted $((6 * 7)); read -r line; exit 3"]'"#,
                " > \"$MYCELIUM_AGAIN\"; printf '{}' > \"$MYCELIUM_WAKE\"; exit 75\r",
            ))
            .await;
        window.sees("restarted 42").await;
        assert!(
            !window.seen.contains("Parked"),
            "a restart draws no parked line over the program's last frame"
        );
        assert!(
            !wake(&dir, &held.id).exists(),
            "the wake it wrote is spent by its restart"
        );
        // The first key typed after it went is the program's, never a wake.
        window.types("\r").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(3), "the key reached the restarted command");
    }

    #[tokio::test]
    async fn a_parked_program_starts_again_with_the_command_it_named() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","echo resumed $((6 * 7)); read -r _; exit 3"]'"#,
                " > \"$MYCELIUM_AGAIN\"; exit 75\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        let woken = listed_parked(&dir, &mut changes, false).await;
        window.sees("resumed 42").await;
        assert_eq!(
            woken.command[..2],
            ["sh", "-c"],
            "the record says what it runs now"
        );
        assert!(
            !again(&dir, &held.id).exists(),
            "the command named is taken once read"
        );
        // The command waits for a line, so it's still listed as running
        // when looked for: one that ended at once left its listing gone
        // before a busy builder looked (twice in three runs, 2026-11-08).
        window.types("\r").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(3), "the named command ran");
    }

    /// The word of a sprout's first command that says its seed.
    const SEED: &str = r#"QUEST_WORKFLOW_SPROUT={"v":1,"words":"mend the reef"}"#;

    /// A command, as a program or its node names its next, that says as
    /// `label` the seed its environment holds, or `none`, and runs a
    /// shell; it resumes `session` where one is given.
    fn says_its_seed(label: &str, session: Option<&str>) -> Vec<String> {
        let says = concat!(
            r#"printf "%s has [%s]\n" "$0" "#,
            r#""$(printenv QUEST_WORKFLOW_SPROUT || echo none)"; exec sh"#,
        );
        let resumes = session
            .into_iter()
            .flat_map(|session| ["--session", session]);
        (["sh", "-c", says, label].into_iter().chain(resumes))
            .map(str::to_owned)
            .collect()
    }

    /// What a held shell is typed to name `next` as its next command,
    /// wake itself and park, so it starts again at once as `next`.
    fn starts_again_as(next: &[String]) -> String {
        let next = serde_json::to_string(next).expect("a command, as a program names one");
        format!(
            "printf '%s' '{next}' > \"$MYCELIUM_AGAIN\"; printf '{{}}' > \"$MYCELIUM_WAKE\"; exit 75\r"
        )
    }

    /// What a session its hold gave no seed says its seed is: `none`,
    /// or in a tester's shell that holds one itself, that one, which a
    /// holder hands on as it does the rest of its own environment.
    fn unseeded() -> String {
        std::env::var("QUEST_WORKFLOW_SPROUT").unwrap_or_else(|_| "none".to_owned())
    }

    /// Holds a shell as a sprout's first command does, its seed said as
    /// one of `env`'s words, which the node reads a seed in.
    async fn holding_a_sprout(root: &Path) -> (PathBuf, Held, JoinHandle<io::Result<Option<i32>>>) {
        let command = ["env", SEED, "sh"].map(str::to_owned).to_vec();
        assert!(
            crate::sprout::seed_hash(&command).is_some(),
            "a command the node reads a seed in"
        );
        holding_in(root, Vec::new(), Given(Vec::new()), command, None).await
    }

    /// Has the sprout's first command, a shell, say the seed it was
    /// started with, so a later start that says none is one its hold
    /// gave none, never one whose hold had none to give.
    async fn first_says_its_seed(window: &mut Joined) {
        let (_, seed) = SEED.split_once('=').expect("a variable and its value");
        window
            .types("printf 'first has [%s]\\n' \"$QUEST_WORKFLOW_SPROUT\"\r")
            .await;
        window.sees(&format!("first has [{seed}]")).await;
    }

    // A lead's ruling of 10 December 2026: a sprout's seed is one word of
    // its hold's first command, and a start made again runs the command
    // its program named, or one named for it, in that whole command's
    // place. The hold lays no seed of its own beside that one: keeping
    // what a session was first given is its harness's, and a hold
    // handing it on would give a fresh program the sprout's ask to do a
    // second time.
    #[tokio::test]
    async fn a_sprout_started_again_by_its_own_word_is_given_no_seed_by_its_hold() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_a_sprout(root.path()).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        first_says_its_seed(&mut window).await;
        window
            .types(&starts_again_as(&says_its_seed("fresh", None)))
            .await;
        window.sees(&format!("fresh has [{}]", unseeded())).await;
        window
            .types(&starts_again_as(&says_its_seed("own", Some("s-1"))))
            .await;
        window.sees(&format!("own has [{}]", unseeded())).await;
        window.types("exit 3\r").await;
        assert_eq!(exited(holder).await, Some(3), "the last it named ran");
    }

    #[tokio::test]
    async fn a_parked_sprout_woken_with_a_command_named_for_it_is_given_no_seed_by_its_hold() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_a_sprout(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        first_says_its_seed(&mut window).await;
        window.types("exit 75\r").await;
        listed_parked(&dir, &mut changes, true).await;

        assert!(
            name_next(&dir, &held.id, &says_its_seed("named", None)).expect("a command is named"),
            "a parked program is woken"
        );
        listed_parked(&dir, &mut changes, false).await;
        window.sees(&format!("named has [{}]", unseeded())).await;
        window.types("exit 3\r").await;
        assert_eq!(
            exited(holder).await,
            Some(3),
            "the command named for it ran"
        );
    }

    #[tokio::test]
    async fn a_parked_sprout_its_node_resumes_is_given_no_seed_by_its_hold() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_a_sprout(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        first_says_its_seed(&mut window).await;
        name_resume(&dir, &held.id, &says_its_seed("resumed", Some("s-1")))
            .expect("its resume is named");
        window.types("exit 75\r").await;
        listed_parked(&dir, &mut changes, true).await;

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        listed_parked(&dir, &mut changes, false).await;
        window.sees(&format!("resumed has [{}]", unseeded())).await;
        window.types("exit 3\r").await;
        assert_eq!(
            exited(holder).await,
            Some(3),
            "the command its node resumes it by ran"
        );
    }

    /// A journal that listens where a holder under `root` says each
    /// run's end ([`holding_in`]).
    fn journal_under(root: &Path) -> std::os::unix::net::UnixDatagram {
        let journal =
            std::os::unix::net::UnixDatagram::bind(root.join("journal")).expect("a journal");
        journal
            .set_nonblocking(true)
            .expect("a journal read at once");
        journal
    }

    /// Each entry `journal` has been sent and not yet read here.
    fn journalled(journal: &std::os::unix::net::UnixDatagram) -> Vec<String> {
        let mut entry = vec![0; 4096];
        let mut said = Vec::new();
        while let Ok(read) = journal.recv(&mut entry) {
            said.push(String::from_utf8_lossy(&entry[..read]).into_owned());
        }
        said
    }

    // A seat following a newly laid harness writes its own wake and
    // quits as one that parks does, to be started again at once. The
    // journal said it parked all the same, so a room's log read as a
    // park nobody had asked for (7 December).
    //
    // The council after it (000079): the journal was read only once
    // the holder had ended, so an end said late, as the program was
    // woken, read the same; and the next run was typed to before it
    // ran, into the gap a Mac's terminal may drop a key in.
    #[tokio::test]
    async fn a_program_started_again_at_once_is_journalled_so_and_one_woken_later_as_parked() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let journal = journal_under(root.path());
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types(concat!(
                r#"printf '%s' '["sh"]' > "$MYCELIUM_AGAIN"; "#,
                "printf '{}' > \"$MYCELIUM_WAKE\"; exit 75\r",
            ))
            .await;
        runs_anew(&dir, &mut changes, held.pid).await;
        let said = journalled(&journal);
        let [again] = &said[..] else {
            panic!("its first run's end is said by the time the next runs: {said:?}");
        };
        window.types("echo again $((6 * 7))\r").await;
        window.sees("again 42").await;
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","exit 3"]'"#,
                " > \"$MYCELIUM_AGAIN\"; exit 75\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;
        let said = journalled(&journal);
        let [parked] = &said[..] else {
            panic!("its park is said by the time it stands parked: {said:?}");
        };
        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        assert_eq!(exited(holder).await, Some(3), "the named command ran");
        let said = journalled(&journal);
        let [ended] = &said[..] else {
            panic!("its last run's end is said once: {said:?}");
        };
        assert!(
            again.contains(") quit with its wake written, to start again at once (exit 75)\n")
                && !again.contains("parked"),
            "one whose wake stood as it quit is said to start again at once: {again:?}"
        );
        assert!(
            again.contains("PRIORITY=6\n") && again.contains("EXIT_CODE=exited\nEXIT_STATUS=75\n"),
            "in the words of the exit it was, which is no failure: {again:?}"
        );
        assert!(
            parked.contains(") parked (exit 75)\n"),
            "one that waited to be woken is said to have parked: {parked:?}"
        );
        assert!(
            ended.contains(") exited 3\n"),
            "and the last run's end is its own: {ended:?}"
        );
    }

    // The council after that change (000079): only a 75 beside a wake
    // is a start made again at once, and nothing held the code's half
    // of that. A program that quits unasked with a wake standing is
    // started again too, and its end keeps its own words and warns.
    #[tokio::test]
    async fn a_program_that_quits_unasked_beside_a_wake_is_journalled_by_its_own_exit() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let journal = journal_under(root.path());
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("printf '{}' > \"$MYCELIUM_WAKE\" && exit 79\r")
            .await;
        // A wake that wasn't written leaves the shell running, and one
        // written is taken on this exit by the holder alone.
        runs_anew(&dir, &mut changes, held.pid).await;
        assert!(
            !wake(&dir, &held.id).exists(),
            "the wake stood as it quit, and its holder took it"
        );
        let said = journalled(&journal);
        let [unasked] = &said[..] else {
            panic!("its first run's end is said by the time the next runs: {said:?}");
        };
        assert!(
            unasked.contains(") quit unasked (exit 79)\n")
                && unasked.contains("PRIORITY=4\n")
                && unasked.contains("EXIT_STATUS=79\n")
                && !unasked.contains("start again at once"),
            "a quit unasked is said as one, wake or none: {unasked:?}"
        );
        window.types("exit 3\r").await;
        assert_eq!(exited(holder).await, Some(3), "the program it became ended");
    }

    /// The names of what is left in `dir` of the hold `id`, but the word
    /// of how it ended, which is kept past it on purpose ([`outcome`]).
    fn left_of(dir: &Path, id: &str) -> Vec<String> {
        fs::read_dir(dir)
            .expect("the folder reads")
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| name.trim_start_matches('.').starts_with(id))
            .filter(|name| *name != format!("{id}.ended"))
            .collect()
    }

    // A pi killed as it parked left its next command and its steers behind
    // (2026-11-17, Y2YBTS's 01a1db14), found later as though still held.
    #[tokio::test]
    async fn a_program_killed_as_it_parks_leaves_no_file_of_its_own() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types(concat!(
                r#"printf '%s' '["sh"]' > "$MYCELIUM_AGAIN"; "#,
                r#"printf '%s' '{}' > "$MYCELIUM_WAKE"; "#,
                r#"printf '%s' '["merged"]' > "$MYCELIUM_STEERS"; "#,
                r#"printf '%s' '["sh"]' > "${MYCELIUM_AGAIN%.again}.next"; "#,
                // An interactive shell lets a TERM pass, so it's killed.
                "kill -9 $$\r",
            ))
            .await;
        assert_eq!(exited(holder).await, None, "a killed program gives no code");
        assert_eq!(
            left_of(&dir, &held.id),
            Vec::<String>::new(),
            "an ended holder leaves nothing of its id"
        );
    }

    // A lead's ruling of 10 December 2026: a session whose tree's cut
    // failed began where it stood, and the words that cut a tree
    // can't tell a later run of it so themselves, since on a room
    // they may not write beside the hold. Its node marks the hold
    // for them, `<id>.stood`, and the holder tells each start from
    // then on, a wake's among them, in `MYCELIUM_STOOD`; the mark
    // goes with the hold's other files as it ends.
    #[tokio::test]
    async fn a_hold_marked_as_begun_with_no_tree_tells_each_start_after_so() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("echo \"first ${MYCELIUM_STOOD-unsaid} $((6 * 7))\"\r")
            .await;
        window.sees("first unsaid 42").await;
        fs::write(dir.join(format!("{}.stood", held.id)), b"").expect("its node marks it");
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","echo woken ${MYCELIUM_STOOD-unsaid} $((6 * 7));"#,
                r#" read -r _; exit 3"]' > "$MYCELIUM_AGAIN"; exit 75"#,
                "\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;
        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        window.sees("woken 1 42").await;
        window.types("\r").await;
        assert_eq!(exited(holder).await, Some(3), "the woken program ended");
        assert_eq!(
            left_of(&dir, &held.id),
            Vec::<String>::new(),
            "the mark goes with the hold's other files"
        );
    }

    // And only that mark says so: what the person's environment, or
    // the holder's own, holds under the name reaches no start.
    #[tokio::test]
    async fn a_hold_not_marked_tells_no_start_so_whatever_its_environment_holds() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let person = Given(vec![("MYCELIUM_STOOD", "1")]);
        let (dir, held, _holder) = holding_sh_in(root.path(), Vec::new(), person).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types("echo \"told ${MYCELIUM_STOOD-nothing} $((6 * 7))\"\r")
            .await;
        window.sees("told nothing 42").await;
    }

    // A pi on an old conversation, woken in its window, named itself as it
    // parked over the newer conversation named for it while it ran, and
    // each wake after started the old one again (2026-11-13).
    #[tokio::test]
    async fn a_command_named_for_a_running_program_wins_over_the_one_it_names_as_it_parks() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        let chosen = ["sh", "-c", "echo chosen $((6 * 7)); read -r _; exit 3"].map(str::to_owned);
        assert!(
            !name_next(&dir, &held.id, &chosen).expect("a command is named"),
            "a running program isn't woken"
        );
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","echo its own $((6 * 7)); read -r _; exit 4"]'"#,
                " > \"$MYCELIUM_AGAIN\"; exit 75\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        let woken = listed_parked(&dir, &mut changes, false).await;
        window.sees("chosen 42").await;
        assert_eq!(
            woken.command, chosen,
            "the record says the command named for it"
        );
        assert!(
            !next(&dir, &held.id).exists() && !again(&dir, &held.id).exists(),
            "both commands are taken once read"
        );
        window.types("\r").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(3), "the command named for it ran");
    }

    // A hub's carry of 7 December 2026: a fork's resume, named as the
    // command chosen for it, won over the carry's join its session named
    // as it closed, so its holder started the session at home again.
    #[tokio::test]
    async fn the_command_a_program_names_as_it_parks_wins_over_its_resume() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        let resumes = ["sh", "-c", "echo resumes $((6 * 7)); read -r _; exit 3"].map(str::to_owned);
        name_resume(&dir, &held.id, &resumes).expect("its resume is named");
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","echo its own $((6 * 7)); read -r _; exit 4"]'"#,
                " > \"$MYCELIUM_AGAIN\"; exit 75\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;
        assert!(
            resume(&dir, &held.id).exists(),
            "a resume wakes nothing, and waits for its next start"
        );

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        let woken = listed_parked(&dir, &mut changes, false).await;
        window.sees("its own 42").await;
        assert_eq!(
            woken.command.last().map(String::as_str),
            Some("echo its own $((6 * 7)); read -r _; exit 4"),
            "the record says the command it named"
        );
        assert!(
            !resume(&dir, &held.id).exists() && !again(&dir, &held.id).exists(),
            "both are taken once read, so its resume never waits for a later start"
        );
        window.types("\r").await;
        assert_eq!(exited(holder).await, Some(4), "the command it named ran");
    }

    #[tokio::test]
    async fn a_program_that_names_nothing_as_it_parks_starts_by_its_resume() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        let resumes = ["sh", "-c", "echo resumes $((6 * 7)); read -r _; exit 3"].map(str::to_owned);
        name_resume(&dir, &held.id, &resumes).expect("its resume is named");
        assert!(
            !listed(&dir).iter().any(|one| one.parked),
            "naming it parks and wakes nothing"
        );
        window.types("exit 75\r").await;
        listed_parked(&dir, &mut changes, true).await;

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        let woken = listed_parked(&dir, &mut changes, false).await;
        window.sees("resumes 42").await;
        assert_eq!(woken.command, resumes, "the record says its resume");
        assert!(!resume(&dir, &held.id).exists(), "taken once read");
        window.types("\r").await;
        assert_eq!(exited(holder).await, Some(3), "its resume ran");

        assert_eq!(
            name_resume(&dir, "nothing1", &resumes).map_err(|error| error.kind()),
            Err(io::ErrorKind::NotFound),
            "nothing is held by that id"
        );
    }

    #[tokio::test]
    async fn naming_a_parked_programs_next_command_wakes_it_with_that_command() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        let named = ["sh", "-c", "echo named $((6 * 7)); read -r _; exit 5"].map(str::to_owned);
        assert_eq!(
            name_next(&dir, "nothing1", &named).map_err(|error| error.kind()),
            Err(io::ErrorKind::NotFound),
            "nothing is named for a session not held"
        );
        assert_eq!(
            name_next(&dir, &held.id, &[]).map_err(|error| error.kind()),
            Err(io::ErrorKind::InvalidInput),
            "a command names a program"
        );
        window.types("exit 75\r").await;
        listed_parked(&dir, &mut changes, true).await;

        assert!(
            name_next(&dir, &held.id, &named).expect("a command is named"),
            "a parked program is woken"
        );
        listed_parked(&dir, &mut changes, false).await;
        window.sees("named 42").await;
        window.types("\r").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(5), "the command named for it ran");
    }

    #[tokio::test]
    async fn every_start_of_a_parked_program_runs_inside_the_words_it_was_held_through() {
        let root = tempfile::tempdir().expect("a temporary folder");
        // Words a login shell would stand for: they say so, then run what
        // follows them, as `exec "$@"` does. They wait for a line first, so
        // what they say comes once a window has joined to see it: a window
        // sees only what is shown after it joins.
        let through = [
            "sh",
            "-c",
            r#"read -r _; echo through $((6 * 7)); exec "$@""#,
            "held",
        ]
        .map(str::to_owned)
        .to_vec();
        let (dir, held, holder) = holding_sh_through(root.path(), through).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        assert_eq!(
            held.command,
            ["sh"],
            "the record says the program, not its shell"
        );
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window.types("\r").await;
        window.sees("through 42").await;
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","echo resumed $((6 * 7)); read -r _; exit 3"]'"#,
                " > \"$MYCELIUM_AGAIN\"; exit 75\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;
        window.seen.clear();

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        listed_parked(&dir, &mut changes, false).await;
        window.types("\r").await;
        window.sees("through 42").await;
        window.sees("resumed 42").await;
        window.types("\r").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(3), "the named command ran");
    }

    #[tokio::test]
    async fn a_program_fencing_itself_starts_again_after_a_park_told_the_same_fence() {
        let root = tempfile::tempdir().expect("a temporary folder");
        // The words a node starts pi fencing itself within, as `env` sets
        // them, outside what the program names for its next start.
        let through = [
            "env",
            "PI_SANDBOX=strict",
            "sh",
            "-c",
            r#"read -r _; exec "$@""#,
            "held",
        ]
        .map(str::to_owned)
        .to_vec();
        let (dir, held, holder) = holding_sh_through(root.path(), through).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window.types("\r").await;
        window
            .types(concat!(
                r#"printf '%s' '["sh","-c","echo again in $PI_SANDBOX; read -r _; exit 3"]'"#,
                " > \"$MYCELIUM_AGAIN\"; exit 75\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;
        window.seen.clear();

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        listed_parked(&dir, &mut changes, false).await;
        window.types("\r").await;
        window.sees("again in strict").await;
        window.types("\r").await;
        assert_eq!(
            exited(holder).await,
            Some(3),
            "the named command ran, fenced"
        );
    }

    #[tokio::test]
    async fn a_parked_program_that_cant_start_again_stays_parked_and_says_why() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, holder) = holding_sh(root.path()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window
            .types(concat!(
                r#"printf '%s' '["no-such-program-anywhere"]'"#,
                " > \"$MYCELIUM_AGAIN\"; exit 75\r",
            ))
            .await;
        listed_parked(&dir, &mut changes, true).await;

        let waking = wake(&dir, &held.id);
        fs::write(&waking, b"{}").expect("the wake is written");
        window.sees("couldn't start again").await;
        assert!(!waking.exists(), "the wake is spent though nothing started");
        assert!(!holder.is_finished(), "the holder keeps the session");
        assert!(
            listed(&dir).first().is_some_and(|one| one.parked),
            "it is still listed as parked"
        );

        // A command named again starts at the next wake.
        fs::write(
            again(&dir, &held.id),
            br#"["sh","-c","echo mended $((6 * 7)); read -r _; exit 5"]"#,
        )
        .expect("a command is named again");
        fs::write(&waking, b"{}").expect("the wake is written again");
        listed_parked(&dir, &mut changes, false).await;
        window.sees("mended 42").await;
        window.types("\r").await;
        let ended = exited(holder).await;
        assert_eq!(ended, Some(5), "the mended command ran");
        let kept = resumes_kept(root.path(), 2).await;
        let failed: Vec<Option<&str>> = kept.iter().map(|one| one.failed.as_deref()).collect();
        assert_eq!(
            failed,
            [Some("start"), None],
            "the wake that couldn't start is kept as failed there, before the one \
             that did: {kept:?}"
        );
        assert_eq!(steps_of(&kept[0]), ["start"], "{kept:?}");
    }

    #[tokio::test]
    async fn a_held_program_has_the_persons_environment_under_the_holders_own_words() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let person = Given(vec![
            ("TRIAL_MODEL", "newest"),
            ("MYCELIUM_REALM", "elsewhere"),
            ("KITTY_PID", "1"),
            ("COLUMNS", "120"),
            ("LINES", "40"),
        ]);
        let (dir, held, _holder) = holding_sh_in(root.path(), Vec::new(), person).await;
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window
            .types(concat!(
                "echo \"[$TRIAL_MODEL in $MYCELIUM_REALM, ${KITTY_PID:-no} window, ",
                "$(printenv COLUMNS LINES || echo no) size]\"\r"
            ))
            .await;
        window.sees("[newest in harbour, no window, no size]").await;
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn a_start_on_a_mac_leaves_the_persons_agent() {
        let proxy = Path::new("/run/user/4242/pi-agent.sock");
        assert_eq!(
            [agents(Some(proxy), true), agents(None, false)],
            [Vec::new(), Vec::new()],
            "a Mac runs no proxy, so its sessions sign as the person's do"
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn a_start_names_the_proxy_or_no_agent_and_never_another() {
        let proxy = Path::new("/run/user/4242/pi-agent.sock");
        let said = |value: &str| Some(std::ffi::OsString::from(value));
        assert_eq!(
            agents(Some(proxy), false),
            [
                ("SSH_AUTH_SOCK", said("/run/user/4242/pi-agent.sock")),
                ("SSH_TPM_AUTH_SOCK", None),
            ],
            "with no login script to read it, the agent isn't said again"
        );
        assert_eq!(
            agents(Some(proxy), true),
            [
                ("SSH_AUTH_SOCK", said("/run/user/4242/pi-agent.sock")),
                ("MYCELIUM_AGENT", said("/run/user/4242/pi-agent.sock")),
                ("SSH_TPM_AUTH_SOCK", None),
            ],
            "the proxy, said again for after the profile, and no other agent"
        );
        assert_eq!(
            agents(None, true),
            [
                ("SSH_AUTH_SOCK", None),
                ("MYCELIUM_AGENT", said("")),
                ("SSH_TPM_AUTH_SOCK", None),
            ],
            "where no proxy is known, no agent at all, the person's taken away"
        );
    }

    #[tokio::test]
    #[cfg(target_os = "linux")]
    async fn a_held_program_signs_only_through_the_agents_proxy() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let person = Given(vec![
            ("XDG_RUNTIME_DIR", "/run/user/4242"),
            ("SSH_AUTH_SOCK", "/run/user/4242/every-key.sock"),
            ("SSH_TPM_AUTH_SOCK", "/run/user/4242/every-key.sock"),
        ]);
        let (dir, held, _holder) = holding_sh_in(root.path(), Vec::new(), person).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types(
                "echo \"[agent $SSH_AUTH_SOCK, ${SSH_TPM_AUTH_SOCK-no} other, \
                 ${MYCELIUM_AGENT-unsaid}]\"\r",
            )
            .await;
        window
            .sees("[agent /run/user/4242/pi-agent/agent.sock, no other, unsaid]")
            .await;
    }

    #[tokio::test]
    #[cfg(target_os = "linux")]
    async fn a_program_held_through_a_login_shell_signs_through_the_proxy_after_its_profile() {
        let root = tempfile::tempdir().expect("a temporary folder");
        // A login shell whose profile names the person's own agents again,
        // as a real one does, and then runs the script it is given. A
        // child writes it, so no fork here holds it open as it runs.
        let shell = root.path().join("login-shell");
        crate::stand_in::program(
            &shell,
            "#!/bin/sh\nSSH_AUTH_SOCK=/run/user/4242/every-key.sock\n\
             SSH_TPM_AUTH_SOCK=/run/user/4242/every-key.sock\n\
             export SSH_AUTH_SOCK SSH_TPM_AUTH_SOCK\nshift\nexec /bin/sh -c \"$@\"\n",
        );
        let mut through = crate::hold::start::login_shell("harbour", None);
        through[0] = shell.display().to_string();
        let person = Given(vec![
            ("XDG_RUNTIME_DIR", "/run/user/4242"),
            ("SSH_AUTH_SOCK", "/run/user/4242/every-key.sock"),
        ]);
        let (dir, held, _holder) = holding_sh_in(root.path(), through, person).await;
        let mut window = Joined::join(socket(&dir, &held.id), WINDOW, None);
        window
            .types(
                "echo \"[agent $SSH_AUTH_SOCK, ${SSH_TPM_AUTH_SOCK-no} other, \
                 ${MYCELIUM_AGENT-unsaid}]\"\r",
            )
            .await;
        window
            .sees("[agent /run/user/4242/pi-agent/agent.sock, no other, unsaid]")
            .await;
    }

    #[test]
    fn the_agents_proxy_is_in_the_persons_runtime_folder_else_the_holders_else_none() {
        let person = |runtime: &str| vec![("XDG_RUNTIME_DIR".to_owned(), runtime.to_owned())];
        assert_eq!(
            agents_proxy(&person("/run/user/4242"), Some("/run/user/7")),
            Some(PathBuf::from("/run/user/4242/pi-agent/agent.sock")),
            "the person's runtime folder as it is now"
        );
        assert_eq!(
            agents_proxy(&[], Some("/run/user/7")),
            Some(PathBuf::from("/run/user/7/pi-agent/agent.sock")),
            "the holder's own, where the person's session says none"
        );
        assert_eq!(
            agents_proxy(&person(""), Some("")),
            None,
            "none where neither says one, so no agent is named"
        );
    }

    #[test]
    fn the_agents_proxy_is_in_its_own_folder_else_at_its_old_place() {
        let runtime = tempfile::tempdir().expect("a runtime folder");
        let person = vec![(
            "XDG_RUNTIME_DIR".to_owned(),
            runtime.path().display().to_string(),
        )];
        let (own, old) = (
            runtime.path().join("pi-agent/agent.sock"),
            runtime.path().join("pi-agent.sock"),
        );
        assert_eq!(
            agents_proxy(&person, None),
            Some(own.clone()),
            "its own folder's, where neither is there yet"
        );
        std::os::unix::fs::symlink(&own, &old).expect("the old place links in");
        assert_eq!(
            agents_proxy(&person, None),
            Some(old),
            "the old place, where only it is there"
        );
        fs::create_dir(own.parent().expect("its folder")).expect("its folder is made");
        fs::write(&own, "").expect("the proxy's socket stands in");
        assert_eq!(
            agents_proxy(&person, None),
            Some(own),
            "its own folder's, where both are there"
        );
    }

    #[tokio::test]
    async fn a_woken_program_has_the_persons_environment_as_it_is_then() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) =
            holding_sh_in(root.path(), Vec::new(), Changing::default()).await;
        let (_watching, mut changes) = super::super::watch(&dir).expect("the folder is watched");
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window
            .types("echo \"[start $TRIAL_START]\"; exit 75\r")
            .await;
        window.sees("[start 1]").await;
        listed_parked(&dir, &mut changes, true).await;

        fs::write(wake(&dir, &held.id), b"{}").expect("the wake is written");
        listed_parked(&dir, &mut changes, false).await;
        window.types("echo \"[start $TRIAL_START]\"\r").await;
        window.sees("[start 2]").await;
    }

    #[tokio::test]
    async fn a_program_on_the_holders_path_starts_though_the_persons_lacks_it() {
        // The person's PATH names none of the folders this test's own does,
        // as a service manager's lacks those a developer's shell adds, so
        // `sh` is found only on the holder's own.
        let root = tempfile::tempdir().expect("a temporary folder");
        let (dir, held, _holder) =
            holding_sh_in(root.path(), Vec::new(), Given(vec![("PATH", "/nowhere")])).await;
        let size = WINDOW;
        let mut window = Joined::join(socket(&dir, &held.id), size, None);
        window.types("echo \"[last ${PATH##*:}]\"\r").await;
        window.sees("[last /nowhere]").await;
    }

    #[tokio::test]
    async fn a_program_told_to_end_with_its_holder_saves_on_its_terminal_first() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        let folder = root.path().to_owned();
        let journal = root.path().join("journal");
        // It saves only once it has said so on its terminal, as pi puts its
        // terminal back before it exits, and a while after it's told. It
        // says it's ready once a key is typed, since what it said before a
        // terminal joined isn't shown there.
        let saving = "trap 'sleep 0.3; echo saved || exit 9; exit 0' TERM; \
                      read typed; echo ready; while :; do sleep 0.05; done";
        let (told, ready) = oneshot::channel();
        let holder = {
            let dir = dir.clone();
            tokio::spawn(async move {
                let command = vec!["sh".to_owned(), "-c".to_owned(), saving.to_owned()];
                let holding = Holding {
                    dir: &dir,
                    realm: "harbour",
                    id: "ending1",
                    command: &command,
                    through: &[],
                    folder: &folder,
                    environment: &Given(Vec::new()),
                    journal: &SystemJournal::at(&journal),
                    ending: Ending::Signalled,
                    node: None,
                    never_joined: false,
                    timed: None,
                };
                hold(&holding, |held| {
                    let _ = told.send(held.clone());
                    Ok(())
                })
                .await
            })
        };
        let held = ready.await.expect("the holder says it holds");
        let mut joined = Joined::join(socket(&dir, &held.id), FIRST_SIZE, None);
        joined.types("go\r").await;
        joined.sees("ready").await;

        // Told as its service manager tells it, which tells only the
        // holder here, this test's own process.
        kill_process(rustix::process::getpid(), Signal::TERM).expect("the holder is told to end");
        joined.sees("saved").await;
        let ended = tokio::time::timeout(PATIENCE, holder)
            .await
            .expect("the holder ends once its program has")
            .expect("the holder's task ran");
        assert_eq!(
            ended.expect("it held"),
            Some(0),
            "the program wrote on its terminal and ended as it chose"
        );
    }

    #[tokio::test]
    async fn nothing_is_held_without_a_program() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let holding = Holding {
            dir: &root.path().join("held"),
            realm: "harbour",
            id: "none",
            command: &[],
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let refused = hold(&holding, |_| Ok(())).await;
        assert!(refused.is_err(), "holding nothing is refused");
    }

    #[tokio::test]
    async fn a_program_whose_folder_cant_be_entered_says_which_folder() {
        // Proves a hold that can't start says the folder it couldn't
        // enter. A start on a room naming no folder was answered
        // "couldn't hold pi: Permission denied (os error 13)", naming
        // neither the folder nor what to do (OSPHT4, 5 December 2026).
        use std::os::unix::fs::PermissionsExt as _;

        let root = tempfile::tempdir().expect("a temporary folder");
        let refused = async |id: &str, folder: &Path, program: &str| {
            let command = vec![program.to_owned()];
            let holding = Holding {
                dir: &root.path().join("held"),
                realm: "harbour",
                id,
                command: &command,
                through: &[],
                folder,
                environment: &Given(Vec::new()),
                journal: &SystemJournal::at(&root.path().join("journal")),
                ending: Ending::Unsignalled,
                node: None,
                never_joined: false,
                timed: None,
            };
            hold(&holding, |_| Ok(()))
                .await
                .expect_err("nothing starts")
                .to_string()
        };
        // A folder's name is its asker's word, so it is said escaped
        // and within quotes, and the refusal ends in the holder's own.
        let gone = root.path().join("gone\nfor good");
        let said = refused("nowhere", &gone, "true").await;
        assert!(
            said.contains("gone\\nfor good\"") && said.ends_with("with --folder"),
            "it names the folder, in one line, and how a start names another: {said}"
        );
        // One closed to the account that holds, as a room's login's home
        // was to its node's. Root enters any, so it proves nothing there.
        let closed = root.path().join("closed");
        fs::create_dir(&closed).expect("a folder");
        fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).expect("closed");
        if !rustix::process::geteuid().is_root() {
            let said = refused("closed", &closed, "true").await;
            assert!(
                said.contains("closed\"") && said.contains("can't enter"),
                "a folder closed to the holder is named as one it can't enter: {said}"
            );
        }
        // Any other failure is said as the system says it, of no folder.
        let said = refused("unfound", root.path(), "/no/such/program").await;
        assert!(
            !said.contains("--folder") && !said.contains("can't enter"),
            "a program that isn't there is no fault of its folder: {said}"
        );
    }

    /// Holds `command` until it ends, with a journal listening, and
    /// answers what the holder said and the entry the journal took.
    async fn ended_by(command: &str) -> (io::Result<Option<i32>>, String) {
        let root = tempfile::tempdir().expect("a temporary folder");
        let socket = root.path().join("journal");
        let journal = std::os::unix::net::UnixDatagram::bind(&socket).expect("a journal");
        // An end its socket didn't take is said to standard error
        // instead, so a read with no bound would wait on it for ever.
        journal
            .set_read_timeout(Some(PATIENCE))
            .expect("a journal read within a bound");
        let command = vec!["sh".to_owned(), "-c".to_owned(), command.to_owned()];
        let holding = Holding {
            dir: &root.path().join("held"),
            realm: "harbour",
            id: "ends1",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&socket),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let said = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
            .await
            .expect("the program ends");
        let mut entry = vec![0; 4096];
        let read = journal.recv(&mut entry).expect("its end is said");
        (said, String::from_utf8_lossy(&entry[..read]).into_owned())
    }

    #[tokio::test]
    async fn a_held_programs_end_is_said_in_the_journal() {
        let (said, entry) = ended_by("exit 3").await;
        assert_eq!(said.ok().flatten(), Some(3), "the holder answers its code");
        assert!(
            entry.contains("MYCELIUM_HELD=ends1\n")
                && entry.contains("EXIT_CODE=exited\nEXIT_STATUS=3\n"),
            "an exit is said with its code: {entry:?}"
        );

        let (said, entry) = ended_by("kill -9 $$").await;
        assert_eq!(said.ok().flatten(), None, "a killed program gives no code");
        assert!(
            entry.contains("EXIT_CODE=killed\nEXIT_STATUS=KILL\n")
                && entry.contains("was killed by signal 9 (KILL)"),
            "a kill is said with its signal: {entry:?}"
        );
    }

    // A hold that dies as it starts, as one whose launcher can't find its
    // program does, said only "nothing is held" to whoever asked after it
    // (1 December, a strict start on a room ending 127 at once).
    #[tokio::test]
    async fn a_hold_that_ends_keeps_how_and_the_last_its_program_showed() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        let script = "echo starting; echo 'sh: pi: not found' >&2; exit 127";
        let command = ["sh", "-c", script].map(str::to_owned);
        let holding = Holding {
            dir: &dir,
            realm: "harbour",
            id: "ends2",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("no-journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let said = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
            .await
            .expect("the program ends");
        assert_eq!(said.ok().flatten(), Some(127), "it answers its code");
        let kept = outcome::read(&dir, "ends2")
            .expect("it reads")
            .expect("how it ended is kept");
        assert_eq!(
            (kept.id.as_str(), kept.code, kept.signal, &kept.command[..]),
            ("ends2", Some(127), None, &command[..]),
            "its code and program are kept"
        );
        assert_eq!(
            kept.tail,
            vec!["starting", "sh: pi: not found"],
            "and the last it showed, its errors among it"
        );
        assert!(
            kept.at.parse::<jiff::Timestamp>().is_ok()
                && kept.since.parse::<jiff::Timestamp>().is_ok(),
            "with when it began and ended: {kept:?}"
        );
        assert!(!kept.asked, "it ended on its own");
    }

    // On 7 December a lane's program was killed and its holder kept how,
    // yet nothing said which session that had been: a node started since
    // tells it by the process that wrote the session's presence.
    #[tokio::test]
    async fn a_hold_that_ends_keeps_the_process_its_program_ran_as() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        let ran_as = root.path().join("ran-as");
        let script = "echo $$ > \"$0\"; kill -9 $$";
        let command = ["sh", "-c", script, &ran_as.to_string_lossy()].map(str::to_owned);
        let holding = Holding {
            dir: &dir,
            realm: "harbour",
            id: "ends3",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("no-journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let _ = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
            .await
            .expect("the program ends");
        let said = fs::read_to_string(&ran_as).expect("the program said its process");
        let process: u64 = said.trim().parse().expect("a process");
        let kept = fs::read_to_string(dir.join("ends3.ended")).expect("how it ended is kept");
        let kept: serde_json::Value = serde_json::from_str(&kept).expect("a record");
        assert_eq!(kept["signal"], 9, "it was killed: {kept}");
        assert_eq!(
            kept["pid"], process,
            "and the process its program ran as is kept with how: {kept}"
        );
    }

    // Round council-20261202T074457221-000004: one ended as it waited for
    // its turn, as only being told ends that wait, was kept as unasked.
    #[test]
    fn a_hold_ended_before_its_program_started_ended_as_asked() {
        let status = ExitStatus::from_raw(0);
        assert!(asked_of(None, true), "an end marked as it waited");
        assert!(asked_of(Some((status, true)), false), "marked as it ran");
        assert!(!asked_of(Some((status, false)), true), "ended on its own");
    }

    // Round council-20261202T130025555-000013: any terminate signal or
    // hang-up, as a machine shutting down sends, was kept as an end asked
    // for, though only `holds <id> end` marks one.
    #[test]
    fn a_hold_told_to_end_with_no_mark_isnt_ended_as_asked() {
        assert!(!asked_of(None, false), "told as it waited, unmarked");
    }

    // Round council-20261202T074457221-000004: an end asked for reaches
    // the program first, so its holder saw only a signal it didn't send.
    #[tokio::test]
    async fn a_program_ended_as_its_end_was_asked_is_kept_as_asked() {
        use std::os::unix::fs::DirBuilderExt as _;
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .expect("the held folder");
        // As `holds ID end` does: the mark, then the program's signal.
        let marked = ending(&dir, "asked1");
        let command = ["sh", "-c", r#"echo $$ > "$0"; kill -TERM $$"#].map(str::to_owned);
        let command = [&command[..], &[marked.display().to_string()]].concat();
        let holding = Holding {
            dir: &dir,
            realm: "harbour",
            id: "asked1",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("no-journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let _ = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
            .await
            .expect("the program ends");
        let kept = outcome::read(&dir, "asked1")
            .expect("it reads")
            .expect("how it ended is kept");
        assert_eq!(kept.how(), "was ended as asked", "{kept:?}");
        assert!(!marked.exists(), "and the mark is spent");
    }

    // Round council-20261202T130025555-000013: a mark an end that failed
    // left behind, or any process of the login planted, turned a later
    // run's own exit into an end for good, kept as asked.
    #[tokio::test]
    async fn a_mark_naming_another_run_ends_nothing_of_it() {
        use std::os::unix::fs::DirBuilderExt as _;
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .expect("the held folder");
        // A mark naming a process other than the run's, as one left from
        // an earlier run does.
        let marked = ending(&dir, "stale1");
        let command = ["sh", "-c", r#"echo 1 > "$0"; exit 3"#].map(str::to_owned);
        let command = [&command[..], &[marked.display().to_string()]].concat();
        let holding = Holding {
            dir: &dir,
            realm: "harbour",
            id: "stale1",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("no-journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let _ = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
            .await
            .expect("the program ends");
        let kept = outcome::read(&dir, "stale1")
            .expect("it reads")
            .expect("how it ended is kept");
        assert_eq!(kept.how(), "exited 3", "{kept:?}");
    }

    // The node reads the mark as the program's connection to it
    // closes, to tell a program its hold starts again from one that
    // was asked to end. The holder took the mark away as it read it,
    // which is as the program ends too, so which of the two read it
    // first was chance, and the node that lost left the session
    // standing for a hold that was ending (the round on the change
    // that had the node read it, 5 December 2026). A mark that names
    // the run stays until the holder's files go, after its record.
    #[test]
    fn a_mark_of_this_run_stays_until_the_holders_files_go() {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let marked = ending(dir.path(), "marked1");
        let files = Files::fresh(dir.path(), "marked1");
        for (said, run) in [("77", 77), ("", 0)] {
            fs::write(&marked, said).expect("the mark is written");
            assert!(files.marked_for(run), "it names run {run}");
            assert!(marked.exists(), "and stays for whoever reads it next");
        }
        fs::write(&marked, "78").expect("a mark another run left");
        assert!(!files.marked_for(77), "another run's says nothing of this");
        assert!(!marked.exists(), "and is taken away");
        fs::write(&marked, "77").expect("the mark is written");
        assert!(files.marked_for(77), "it names the run");
        drop(files);
        assert!(!marked.exists(), "it goes with the holder's files");
    }

    /// Whether `id` is listed as held in `dir`.
    fn listed_now(dir: &Path, id: &str) -> bool {
        listed(dir).iter().any(|one| one.id == id)
    }

    // Round council-20261202T074457221-000004: nothing showed how a hold
    // ended is kept before it stops being listed, so nobody asking
    // between finds neither.
    #[tokio::test]
    async fn how_a_hold_ended_is_kept_before_it_stops_being_listed() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        let command = ["sh", "-c", "sleep 0.3; exit 3"].map(str::to_owned);
        let holding = Holding {
            dir: &dir,
            realm: "harbour",
            id: "order1",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("no-journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let watching = async {
            let mut seen = false;
            loop {
                let now = listed_now(&dir, "order1");
                if seen && !now {
                    return outcome::read(&dir, "order1");
                }
                seen |= now;
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
        };
        let (kept, _) = tokio::time::timeout(PATIENCE, async {
            tokio::join!(watching, hold(&holding, |_| Ok(())))
        })
        .await
        .expect("the hold ends");
        let kept = kept
            .expect("it reads")
            .expect("kept by the time it stopped being listed");
        assert_eq!(kept.code, Some(3));
    }

    // Round council-20261202T074457221-000004: a resumed program that
    // couldn't start left no word of why.
    #[tokio::test]
    async fn a_resumed_program_that_cant_start_keeps_why() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        // No node answers here, so its turn comes at once.
        let node = root.path().join("no-node.sock");
        let command = ["/no/such/pi", "--session", "s-1"].map(str::to_owned);
        let holding = Holding {
            dir: &dir,
            realm: "harbour",
            id: "unstarted1",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("no-journal")),
            ending: Ending::Unsignalled,
            node: Some(&node),
            never_joined: false,
            timed: None,
        };
        let said = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
            .await
            .expect("the hold ends");
        assert!(said.is_err(), "it couldn't start");
        let kept = outcome::read(&dir, "unstarted1")
            .expect("it reads")
            .expect("how it ended is kept");
        assert_eq!((kept.code, kept.signal), (None, None), "no run ended");
        assert!(
            kept.tail.iter().any(|line| line.contains("No such file")),
            "why it couldn't start is its last words: {kept:?}"
        );
        let counted = kept.counted.as_ref();
        assert_eq!(
            counted.map(|counted| (counted.joined, counted.unjoined_since.as_deref())),
            Some((0, Some(kept.since.as_str()))),
            "and what its record counted, none joined since it began: {kept:?}"
        );
    }

    // Council 000096 and VTE40Q on the node's half of the count: a
    // hold counts for whichever session its command names, so one
    // told none ever joined, or never joined since it began, that
    // then starts a command naming another session said the same of
    // that one, which may have had a window where it ran before: a
    // lost window hidden. From such a start none is joined since
    // then, a time later than the hold's own, which reads as lost;
    // one that names the same session again says what it said.
    #[tokio::test]
    async fn a_hold_that_comes_to_name_another_session_says_none_joined_only_since_then() {
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        // What it ran, whether it was told none ever joined, the
        // session it comes to name, whether another names that for
        // it rather than its own program, and whether its time moves.
        let cases = [
            ("other1", Some("s-first"), true, "s-other", false, true),
            ("other2", Some("s-first"), false, "s-other", false, true),
            ("same01", Some("s-first"), true, "s-first", false, false),
            ("same02", Some("s-first"), false, "s-first", false, false),
            // One that began its session, as a sprout's does, and
            // names it as it parks, runs the one it began.
            ("began1", None, false, "s-begun", false, false),
            // Anybody's word may name it any session.
            ("began2", None, false, "s-other", true, true),
        ];
        for (id, ran, never_joined, next, anybodys, moves) in cases {
            // It names its next command, or has it named, and starts
            // again at once, nobody joined: the words past the script
            // name sessions and are run as nothing.
            let named = if anybodys {
                crate::hold::next(&dir, id).display().to_string()
            } else {
                "$MYCELIUM_AGAIN".to_owned()
            };
            let script = format!(
                r#"printf '%s' '["sh","-c","exit 3","sh","--session","{next}"]' \
                   > "{named}"; printf '{{}}' > "$MYCELIUM_WAKE"; exit 75"#
            );
            let mut command = vec!["sh".to_owned(), "-c".to_owned(), script, "sh".to_owned()];
            if let Some(ran) = ran {
                command.extend(["--session", ran].map(str::to_owned));
            }
            let holding = Holding {
                dir: &dir,
                realm: "harbour",
                id,
                command: &command,
                through: &[],
                folder: root.path(),
                environment: &Given(Vec::new()),
                journal: &SystemJournal::at(&root.path().join("no-journal")),
                ending: Ending::Unsignalled,
                node: None,
                never_joined,
                timed: None,
            };
            let ended = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
                .await
                .expect("the hold ends");
            assert_eq!(ended.expect("it held"), Some(3), "the named command ran");
            let kept = outcome::read(&dir, id)
                .expect("it reads")
                .expect("how it ended is kept");
            assert_eq!(kept.command.last().map(String::as_str), Some(next));
            let counted = kept.counted.as_ref().expect("it counted");
            let time = |said: &str| said.parse::<jiff::Timestamp>().ok();
            let since = counted.unjoined_since.as_deref();
            let said_before = (!never_joined).then_some(kept.since.as_str());
            assert_eq!(counted.joined, 0, "nobody joined {id}");
            assert_eq!(
                since.and_then(time) > time(&kept.since),
                moves,
                "{id}: none joined since {since:?}, held since {}",
                kept.since
            );
            assert!(
                moves || since == said_before,
                "{id} says as before: {since:?}"
            );
        }
    }

    // Round council-20261202T074457221-000004: what came after a key was
    // typed was kept, its echo among it, where only the first was held.
    #[test]
    fn nothing_is_kept_of_what_shows_once_a_key_is_typed() {
        let shown = shown();
        let _ = shown.shows(b"before\r\n", true);
        shown.keeps_typed(b"hunter2");
        let _ = shown.shows(b"hunter2\r\n", true);
        // What came before the key isn't the program's last words either,
        // which may come days on, so it is let go of too.
        assert!(
            shown.last_words().is_empty(),
            "nothing is kept once a key is typed: {:?}",
            shown.last_words()
        );
        assert!(shown.typed_in(), "and the key is said to have been typed");
    }

    // Round council-20261202T024058544-000007: nothing showed a hold taken
    // again as an id forgets how the last one ended.
    #[tokio::test]
    async fn a_hold_taken_again_as_an_id_forgets_how_the_last_ended() {
        use std::os::unix::fs::DirBuilderExt as _;
        let root = tempfile::tempdir().expect("a temporary folder");
        let dir = root.path().join("held");
        fs::DirBuilder::new()
            .mode(0o700)
            .create(&dir)
            .expect("the held folder");
        let earlier = Outcome {
            id: "again1".to_owned(),
            command: vec!["pi".to_owned()],
            since: "2026-12-01T19:00:00Z".to_owned(),
            at: "2026-12-01T19:00:01Z".to_owned(),
            code: Some(127),
            signal: None,
            tail: Vec::new(),
            asked: false,
            typed: false,
            pid: None,
            counted: None,
        };
        outcome::write(&dir, &earlier).expect("the earlier one is kept");
        // It exits 0 only where the earlier word is gone as it runs.
        let kept = outcome::path(&dir, "again1");
        let script = r#"test ! -e "$0""#;
        let command = ["sh", "-c", script].map(str::to_owned);
        let command = [&command[..], &[kept.display().to_string()]].concat();
        let holding = Holding {
            dir: &dir,
            realm: "harbour",
            id: "again1",
            command: &command,
            through: &[],
            folder: root.path(),
            environment: &Given(Vec::new()),
            journal: &SystemJournal::at(&root.path().join("no-journal")),
            ending: Ending::Unsignalled,
            node: None,
            never_joined: false,
            timed: None,
        };
        let said = tokio::time::timeout(PATIENCE, hold(&holding, |_| Ok(())))
            .await
            .expect("the program ends");
        assert_eq!(
            said.ok().flatten(),
            Some(0),
            "the earlier word is gone while the new hold runs"
        );
    }

    // Round council-20261202T024058544-000007: the holder's own lines, as
    // the one saying it parked, were kept as its program's last words.
    #[test]
    fn a_programs_last_words_are_its_own() {
        let shown = shown();
        shown.showed(b"the program said this\r\n");
        shown.show(b"\r\nParked, its memory given back. A key or a message wakes it.\r\n");
        assert_eq!(shown.last_words(), vec!["the program said this"]);
    }
}
