//! Who asked, for an ask only the shell may make, and for the one a
//! portal may make too: Start New Work, which begins new work as Joel
//! (sprout.rs). The agents daemon's socket takes
//! any process of Joel's account, an agent's command among them, and the
//! node judges the daemon as Joel, so a sprout an agent could ask here
//! would start work with more than the agent's own reach. The kernel
//! names the process at the other end by pidfd (`SO_PEERPIDFD`), never a
//! pid an ask says, and its cgroup says which unit runs it: only the
//! shell's unit, under this daemon's own account, and only the unit's
//! main process, as its manager names it, running quickshell's own
//! program. Other programs run in that unit too (pi-ask while Super+S
//! talks, the shell's helpers, their children and orphans), and any of
//! them could run a program named quickshell, so the program alone is a
//! second line, as pineapple's peer.rs holds it (ISXEG8 on #5456).
//! The shell in turn starts new work only from Joel's own Return, never
//! a walk from outside (Agents.qml's sprout).
//!
//! A portal is the person's own window on a session, and starts new work
//! at their `:Sprout`. It runs under no unit of its own: its terminal
//! puts each window's program in a scope named for the terminal's pid
//! and the window. One the person typed lives in a terminal of the
//! account's app slice; one the shell opened for them, at a key or as
//! the machine came up, in the sessions' terminal, a unit of the agents'
//! slice, whose other windows each hold a session and what that runs in
//! place, as a terminal an agent started holds an agent's. So a portal
//! is taken by where it lives: a window of the app slice whose scope
//! names the terminal the portal runs under, the nearest process above
//! it running the store's terminal, so a scope only named as a
//! window's is none; or one of the
//! sessions' terminal's own, that unit's main process as its manager
//! names it, where the portal is that terminal's own child, the program
//! its window was opened to run: what a session starts there is no child
//! of the terminal's, and the session itself is one, told from a portal
//! by its program alone.
//! And by its program, a file of the store by the portal's name
//! ([`portals`]). It replaces itself in place when a newer one is
//! installed, the same process in the same scope. One the person typed
//! that the sorter of busy work (the slices' jobs-sorter) has moved out
//! of its window is refused from then on, and asks by its own road. So
//! is one typed in a shell the person opened from a session's window,
//! which the daemon can't tell from a shell a session opened there, and
//! one under a program that left its terminal's processes, as a
//! multiplexer's server does.
//!
//! A page of the person's says words to a session, or answers one in
//! the person's own words, through the sites' server on this machine
//! (modules/local-sites), which asks here on a connection of its own.
//! That server is taken as the shell is: its unit under this daemon's
//! own account, in the slice its module gives it, and only the unit's
//! main process, running its own program of the store. What is proved
//! is the server's process and nothing of a page: that a page on its
//! acting name asked, in a browser it proved the person's, is the
//! server's to hold (modules/local-sites/src/gate.rs), as the person's
//! key is the shell's. So its words go to the node as pressed on a
//! surface of their own ([`PAGE`]), never the launcher's.
//!
//! What this holds to: a fenced command can't move itself out of its own
//! cgroup, but an unfenced process of Joel's could write itself into the
//! shell's, as any process of his may steer his sessions here already.
//! A portal's proof holds to less: a scope's name is its starter's to
//! choose, and the terminal runs what it is handed, so a process that
//! starts the store's terminal, and a portal beneath it in a scope
//! named for it, passes. The store takes a build of any account's, a
//! file named as the portal or the terminal is among them, and the
//! program is read as the ask is
//! judged, so a process that asked and then became the portal passes.
//! What is above a process is read by pid, which may be another's by
//! the next read.
//! With nothing forged, an unfenced process can have a real portal
//! opened and typed into for it, by the compositor or by the sessions'
//! terminal's own socket, which opens a window and types into any. And
//! a session the person runs in a terminal of their own shares its
//! window with what it starts there, the portal's name the one line
//! between them.
//! The sites' server's proof holds to what the shell's does.
//! Each proof is a fence against habit and mistakes, as the node's own
//! of this daemon is (mycelium's declared.rs), and no boundary.
//! The read is jobs-broker's (../jobs-broker/src/peer.rs), which needs
//! the pidfd for more than this does.

use std::io::{self, Read};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Output, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub mod keyed;

/// The names quickshell's program goes by: Nix's wrapper runs the real
/// one under this name, and an unwrapped build runs as itself.
const SHELL_PROGRAMS: [&str; 2] = [".quickshell-wrapped", "quickshell"];

/// The shell's unit, whose main process alone may ask.
const SHELL_UNIT: &str = "quickshell.service";

/// The unit of the terminal the shell opens each session's window in: a
/// window it opened to run a portal is the person's as one of their own
/// terminal's is, and its others are sessions'.
const SESSIONS_TERMINAL: &str = "sessions-kitty.service";

/// What a refusal says, whichever check refused.
pub const REFUSED: &str = "only the launcher starts new work here";

/// The surface a sprout the shell asked comes from, as the node is told
/// it. What the word says is that the shell's own process asked this
/// daemon, which is what [`the_shell`] proves of its peer, and the node
/// keeps it only where it proves the asker is this daemon, in the unit
/// and of the program the machine declares for it (mycelium's
/// declared.rs). Of a sprout it says nothing an asker's own line says:
/// whether the ask was the person's own Return is the shell's to hold
/// (the launcher's Sprouting.js refuses a walk from outside), and a
/// start the shell's talk line or a link's offer began is the shell's as
/// well. Of a press of a row's it is said only where the shell's own
/// line says a key of the person's made it (peered.rs's `pressed_on`).
pub const LAUNCHER: &str = "launcher";

/// The surface a sprout the shell's talk line asked comes from: one of
/// the shell's own doors. Only an ask [`the_shell`] proved the shell's
/// may say it (sprout.rs's `door`), since what is proved is the shell's
/// process, and which of its doors the person used is the shell's to
/// tell and no other program's.
pub const LINE: &str = "line";

/// The surface a sprout a portal asked comes from: what the word says is
/// that a portal's program, in a terminal window of the person's own,
/// asked this daemon ([`a_portal`]), and no more than [`LAUNCHER`] does it
/// say that the words were theirs.
pub const PORTAL: &str = "portal";

/// The surface words a page said come from, as the node is told it.
/// `page` says the words are no more than a page's: the daemon proved
/// the sites' server sent them ([`the_sites`]), or their sender said
/// so. It says less than [`LAUNCHER`] does, and less than no surface
/// at all: no key of the person's is proved here, so what reads the
/// word at a session lets nothing be done in the person's name by it
/// alone, which is why a sender's own say is enough for it. Said of a
/// talk and of an answer in words only (`by_page.rs`).
pub const PAGE: &str = "page";

/// The sites' server's unit, whose main process alone is taken for it.
const SITES_UNIT: &str = "local-sites.service";

/// The slice the sites' server's unit runs in, as its module gives it.
const SITES_SLICE: &str = "background.slice";

/// The name the sites' server's program goes by.
const SITES_PROGRAM: &str = "local-sites";

/// What [`the_sites`] says of a connection that isn't the sites'
/// server's, which any program of the account's may be.
pub const NOT_THE_SITES: &str = "it didn't come from the sites' server's main process";

/// The names the portal's program goes by, the one it has and the one
/// it is to take.
const PORTAL_PROGRAMS: [&str; 2] = ["portal", "ostiole"];

/// The names the terminal's program goes by, as the shell's does
/// ([`SHELL_PROGRAMS`]).
const TERMINAL_PROGRAMS: [&str; 2] = [".kitty-wrapped", "kitty"];

/// How many processes above one are read for its terminal: a portal
/// typed in a shell has it two above, and what wraps a shell adds few.
const FOREBEARS: usize = 16;

/// Where a program of the store lives, which holds what was built and
/// nothing a program wrote in place.
const STORE: &str = "/nix/store/";

/// What a sprout's refusal says where what asked is neither surface.
pub const UNPROVED: &str = "new work starts here only for the launcher and for a portal in a \
     terminal window of the person's own, and what asked is neither, so nothing was started: \
     `mycelium sprout` starts it as whoever runs it";

/// What a sprout's refusal says where a portal asked and wasn't shown to
/// be in such a window, so its journal says which half of the proof
/// failed: the daemon's failing to show it, and not where the portal is.
pub const UNWINDOWED: &str = "new work starts here for a portal only in a terminal window of \
     the person's own, and this portal couldn't be shown to be in one, so nothing was \
     started: `mycelium sprout` starts it as whoever runs it";

/// `SO_PEERPIDFD` (Linux 6.5), the same on every architecture the
/// machines run, which the libc crate names only in its newer layout.
const SO_PEERPIDFD: libc::c_int = 77;

/// Whether the process at the other end of `stream` is the shell's, or
/// why it can't be taken for it, in words the shell says.
///
/// # Errors
///
/// Why: it isn't the shell's, it ended before its cgroup could be known
/// to be its own, or the kernel names no peer by pidfd.
pub fn the_shell(stream: &UnixStream) -> Result<(), String> {
    proved(stream, |seen, uid| {
        let shell = takes(seen, uid, || main_pid_of(SHELL_UNIT))?;
        Ok(shell.then_some(()).ok_or(REFUSED))
    })
}

/// Whether the process at the other end of `stream` is the sites'
/// server, or why it can't be taken for it, in words the journal says.
///
/// # Errors
///
/// Why: [`NOT_THE_SITES`] where it is another program's, and else what
/// kept it from being told, as [`the_shell`] says it.
pub fn the_sites(stream: &UnixStream) -> Result<(), String> {
    proved(stream, |seen, uid| {
        let sites = is_the_sites(seen, uid, || main_pid_of(SITES_UNIT))?;
        Ok(sites.then_some(()).ok_or(NOT_THE_SITES))
    })
}

/// Whether the process at the other end of `stream` is a portal in a
/// terminal window of the person's own, or why it can't be taken for
/// one, in words its asker is told.
///
/// # Errors
///
/// Why, as [`the_shell`] says it, a portal's refusal being one of
/// [`portal_or_why`]'s.
pub fn a_portal(stream: &UnixStream) -> Result<(), String> {
    proved(stream, |seen, uid| {
        portal_or_why(seen, uid, || main_pid_of(SESSIONS_TERMINAL))
    })
}

/// Whether `seen` is a portal in a window of the person's ([`portals`]),
/// or what a sprout's refusal says of it: the shell's own words where
/// it is the shell's program in the shell's unit, as a shell not yet
/// that unit's main process is; that it couldn't be shown to be in such
/// a window where it is the portal's program; and else that it is
/// neither surface.
///
/// # Errors
///
/// What `sessions_terminal` gave when the manager couldn't be asked.
pub fn portal_or_why(
    seen: &Seen,
    uid: u32,
    sessions_terminal: impl FnOnce() -> io::Result<u32>,
) -> io::Result<Result<(), &'static str>> {
    if portals(seen, uid, sessions_terminal)? {
        return Ok(Ok(()));
    }
    Ok(Err(
        if of_the_shell(&seen.cgroup, uid) && the_shells_program(&seen.exe) {
            REFUSED
        } else if the_portals_program(&seen.exe) {
            UNWINDOWED
        } else {
            UNPROVED
        },
    ))
}

/// Whether `seen` is a portal in a window of the person's under account
/// `uid`: the portal's program, in a window of the app slice whose
/// scope names the terminal it runs under, or the sessions' terminal's
/// own child in one of its windows, which `sessions_terminal` asks the
/// manager for only once the rest holds.
///
/// # Errors
///
/// What `sessions_terminal` gave when the manager couldn't be asked.
pub fn portals(
    seen: &Seen,
    uid: u32,
    sessions_terminal: impl FnOnce() -> io::Result<u32>,
) -> io::Result<bool> {
    if !the_portals_program(&seen.exe) {
        return Ok(false);
    }
    match window_of(&seen.cgroup, uid) {
        // A scope only named as a window's has no terminal of the pid
        // it names above what runs in it.
        Some(Window::Own(terminal)) => Ok(seen.terminal == Some(terminal)),
        // What a session in such a window starts is no child of the
        // terminal's; the session is one, and isn't the portal's program.
        // 0 where the unit has no main process, which no terminal's pid is.
        Some(Window::Agents(terminal)) => {
            Ok(terminal != 0 && seen.parent == terminal && sessions_terminal()? == terminal)
        }
        None => Ok(false),
    }
}

/// The surface the process at the other end of `stream` asks from:
/// the launcher where `shell`, what [`the_shell`] made of it, took it
/// for the shell, and else a portal where it is one.
///
/// # Errors
///
/// Why it is neither, as [`a_portal`] says it; and where `shell` says
/// more than that it isn't the shell, as that the manager couldn't be
/// asked, what `shell` says, which a launcher refused so is told.
pub fn surface(shell: Result<(), String>, stream: &UnixStream) -> Result<&'static str, String> {
    match shell {
        Ok(()) => Ok(LAUNCHER),
        Err(untold) => a_portal(stream)
            .map(|()| PORTAL)
            .map_err(|neither| if untold == REFUSED { neither } else { untold }),
    }
}

/// Whether `judge` takes the process at the other end of `stream`, by
/// what the kernel says of it and this daemon's account, or why not:
/// what `judge` says of it where it judged it another's.
fn proved<Why: Into<String>>(
    stream: &UnixStream,
    judge: impl FnOnce(&Seen, u32) -> io::Result<Result<(), Why>>,
) -> Result<(), String> {
    let untold = |why: io::Error| format!("who asked can't be told: {why}");
    let (pidfd, seen) = peer_of(stream).map_err(untold)?;
    // SAFETY: getuid has no failure and touches no memory.
    let uid = unsafe { libc::getuid() };
    if let Err(refusal) = judge(&seen, uid).map_err(untold)? {
        return Err(refusal.into());
    }
    // Read last, so a pid taken again since any read above can't answer.
    if alive(&pidfd) {
        Ok(())
    } else {
        Err(untold(gone()))
    }
}

/// What was read of the process at the other end of a socket.
#[derive(Debug)]
pub struct Seen {
    /// Its pid, as its pidfd names it.
    pub pid: u32,
    /// What started it, or took it in once that ended, as
    /// `/proc/<pid>/status` names it.
    pub parent: u32,
    /// Its `/proc/<pid>/cgroup`.
    pub cgroup: String,
    /// Where its `/proc/<pid>/exe` points.
    pub exe: String,
    /// The terminal it runs under ([`terminal_above`]), none where it
    /// runs under none.
    pub terminal: Option<u32>,
}

/// Whether `seen` is the shell under account `uid`: in its unit, running
/// its program, and the unit's main process, which `main_pid` asks the
/// manager for only once the rest holds, so nothing else costs a call.
///
/// # Errors
///
/// What `main_pid` gave when the manager couldn't be asked.
pub fn takes(
    seen: &Seen,
    uid: u32,
    main_pid: impl FnOnce() -> io::Result<u32>,
) -> io::Result<bool> {
    if !(of_the_shell(&seen.cgroup, uid) && the_shells_program(&seen.exe)) {
        return Ok(false);
    }
    // 0 when the unit has no main process, which no peer's pid is.
    Ok(main_pid()? == seen.pid)
}

/// Whether `seen` is the sites' server under account `uid`: in its
/// unit, running its program, and the unit's main process, which
/// `main_pid` asks the manager for only once the rest holds, as the
/// shell's is ([`takes`]).
///
/// # Errors
///
/// What `main_pid` gave when the manager couldn't be asked.
pub fn is_the_sites(
    seen: &Seen,
    uid: u32,
    main_pid: impl FnOnce() -> io::Result<u32>,
) -> io::Result<bool> {
    if !(of_the_sites(&seen.cgroup, uid) && the_sites_program(&seen.exe)) {
        return Ok(false);
    }
    // 0 when the unit has no main process, which no peer's pid is.
    Ok(main_pid()? == seen.pid)
}

/// How long the account's manager is waited on to name a unit's main
/// process, as long as the node is for a press (acts.rs), since the
/// manager answers nothing while a switch reloads it. A press or a
/// start waits on it on its own connection, and a manager that never
/// answered held that connection for good.
const MANAGER_PATIENCE: Duration = Duration::from_secs(5);

/// The main process of this account's `unit`, as its manager says it.
fn main_pid_of(unit: &str) -> io::Result<u32> {
    let mut asked = Command::new("systemctl");
    asked.args(["--user", "show", "--property=MainPID", "--value", unit]);
    let patience = MANAGER_PATIENCE;
    main_pid_said(unit, said_within(asked, patience), patience)
}

/// What `command` said, waited on for `patience` and no longer: one
/// that has not closed what it writes to by then is killed and waited
/// out, so nothing waits on it for good and none is left behind. Three
/// things no command asked here does are outside that: one that closes
/// both and runs on is waited on still; one that fills what it writes
/// its errors to before closing the other is read as silent, since the
/// two are read in turn; and what a child of its own holds open is read
/// on by a thread left behind.
fn said_within(mut command: Command, patience: Duration) -> io::Result<Output> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let pipes = child.stdout.take().zip(child.stderr.take());
    let (done, waited) = mpsc::channel();
    thread::spawn(move || {
        let read = pipes
            .ok_or_else(|| io::Error::other("it was given nothing to write to"))
            .and_then(|(mut out, mut err)| {
                let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
                out.read_to_end(&mut stdout)?;
                err.read_to_end(&mut stderr)?;
                Ok((stdout, stderr))
            });
        let _ = done.send(read);
    });
    if let Ok(read) = waited.recv_timeout(patience) {
        let (stdout, stderr) = read?;
        return Ok(Output {
            status: child.wait()?,
            stdout,
            stderr,
        });
    }
    let _ = given_up(child);
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "it didn't answer in time",
    ))
}

/// Ends `child`, a command given up on, and waits it out, so no process
/// of it is left: how it ended.
fn given_up(mut child: Child) -> io::Result<ExitStatus> {
    child.kill()?;
    child.wait()
}

/// The main process the manager's answer `said` names for `unit`, the
/// answer waited on for `patience`.
fn main_pid_said(unit: &str, said: io::Result<Output>, patience: Duration) -> io::Result<u32> {
    let said = said.map_err(|why| {
        if why.kind() == io::ErrorKind::TimedOut {
            io::Error::new(
                io::ErrorKind::TimedOut,
                format!(
                    "systemd didn't say the main process of {unit} within {} s; asking again works \
                     once it answers",
                    patience.as_secs()
                ),
            )
        } else {
            why
        }
    })?;
    if !said.status.success() {
        return Err(io::Error::other(format!(
            "systemd couldn't say the main process of {unit}: {}",
            String::from_utf8_lossy(&said.stderr).trim()
        )));
    }
    String::from_utf8_lossy(&said.stdout)
        .trim()
        .parse()
        .map_err(|_| io::Error::other(format!("systemd named no main process for {unit}")))
}

/// Whether `exe`, as `/proc/<pid>/exe` points, is quickshell's own
/// program.
pub fn the_shells_program(exe: &str) -> bool {
    Path::new(exe)
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| SHELL_PROGRAMS.contains(&name))
}

/// Whether `cgroup`, as `/proc/<pid>/cgroup` says it, is the shell's own
/// unit under account `uid`: its unified line, that account's manager's
/// session slice and the shell's unit in it, never a unit inside it, nor
/// one merely named like it in another slice, as `systemd-run --user
/// --unit quickshell` could start while the shell isn't running.
pub fn of_the_shell(cgroup: &str, uid: u32) -> bool {
    in_unit(cgroup, uid, "session.slice", SHELL_UNIT)
}

/// Whether `cgroup`, as `/proc/<pid>/cgroup` says it, is the sites'
/// server's own unit under account `uid`, held as the shell's is
/// ([`of_the_shell`]).
pub fn of_the_sites(cgroup: &str, uid: u32) -> bool {
    in_unit(cgroup, uid, SITES_SLICE, SITES_UNIT)
}

/// Whether `cgroup` is `unit` itself, in `slice` of account `uid`'s
/// manager.
fn in_unit(cgroup: &str, uid: u32, slice: &str, unit: &str) -> bool {
    let Some(path) = cgroup.lines().find_map(|line| line.strip_prefix("0::")) else {
        return false;
    };
    let steps: Vec<&str> = path.split('/').collect();
    match steps.as_slice() {
        ["", "user.slice", account, manager, within, named] => {
            *account == format!("user-{uid}.slice")
                && *manager == format!("user@{uid}.service")
                && *within == slice
                && *named == unit
        }
        _ => false,
    }
}

/// Whether `exe`, as `/proc/<pid>/exe` points, is the portal's
/// program by its name: a file of the store by one of its names, in a
/// package's `bin`, so no copy written into a home or a build folder
/// passes for it, though a build of the account's own by that name does.
pub fn the_portals_program(exe: &str) -> bool {
    stores_program(exe).is_some_and(|name| PORTAL_PROGRAMS.contains(&name))
}

/// Whether `exe`, as `/proc/<pid>/exe` points, is the sites' server's
/// program by its name, held as the portal's is
/// ([`the_portals_program`]).
pub fn the_sites_program(exe: &str) -> bool {
    stores_program(exe) == Some(SITES_PROGRAM)
}

/// The name of the program `exe` is, where it is a file of the store
/// in a package's `bin`, and none where it is any other file.
fn stores_program(exe: &str) -> Option<&str> {
    let steps = exe.strip_prefix(STORE)?;
    match steps.split('/').collect::<Vec<_>>().as_slice() {
        [package, "bin", name] if !package.is_empty() => Some(name),
        _ => None,
    }
}

/// Which terminal a window's scope is of.
#[derive(Debug, PartialEq, Eq)]
pub enum Window {
    /// One of the account's app slice, where the person's own run, by
    /// the pid its scope names.
    Own(u32),
    /// One of the agents' slice, by the pid its scope names: the
    /// sessions' terminal's where that is its main process, and else one
    /// an agent started.
    Agents(u32),
}

/// The window `cgroup`, as `/proc/<pid>/cgroup` says it, is under
/// account `uid`, none where it is no window's: its unified line, that
/// account's manager's app or agents' slice and in it a scope named as
/// the terminal names a window's, never a unit inside one. The name is
/// its starter's to choose, so it says where a portal was put and not
/// who put it there.
pub fn window_of(cgroup: &str, uid: u32) -> Option<Window> {
    let path = cgroup.lines().find_map(|line| line.strip_prefix("0::"))?;
    let steps: Vec<&str> = path.split('/').collect();
    let ["", "user.slice", account, manager, slice, scope] = steps.as_slice() else {
        return None;
    };
    if *account != format!("user-{uid}.slice") || *manager != format!("user@{uid}.service") {
        return None;
    }
    let terminal = terminal_of(scope)?;
    match *slice {
        "app.slice" => Some(Window::Own(terminal)),
        "agents.slice" => Some(Window::Agents(terminal)),
        _ => None,
    }
}

/// The terminal's pid in `scope`, where that is the name the terminal
/// gives a window's scope: `kitty-`, its pid, `-`, the window's count
/// and `.scope`, each number digits alone.
fn terminal_of(scope: &str) -> Option<u32> {
    let digits =
        |number: &str| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit());
    let (pid, count) = scope
        .strip_prefix("kitty-")
        .and_then(|rest| rest.strip_suffix(".scope"))
        .and_then(|numbers| numbers.split_once('-'))?;
    (digits(pid) && digits(count))
        .then(|| pid.parse().ok())
        .flatten()
}

/// Whether `exe`, as `/proc/<pid>/exe` points, is the terminal's
/// program by its name, held as the portal's is
/// ([`the_portals_program`]).
pub fn the_terminals_program(exe: &str) -> bool {
    stores_program(exe).is_some_and(|name| TERMINAL_PROGRAMS.contains(&name))
}

/// The nearest process above one started by `parent` that runs the
/// terminal's program, within [`FOREBEARS`] of it: `kin` says what
/// started a process and its program, empty where that can't be read,
/// and none of one that has ended. Each is read as it runs, so the one
/// named was alive then.
pub fn terminal_above(parent: u32, kin: impl Fn(u32) -> Option<(u32, String)>) -> Option<u32> {
    let mut pid = parent;
    for _ in 0..FOREBEARS {
        // 1 starts everything, and 0 is what the kernel itself started.
        if pid <= 1 {
            return None;
        }
        let (above, exe) = kin(pid)?;
        if the_terminals_program(&exe) {
            return Some(pid);
        }
        pid = above;
    }
    None
}

/// What started process `pid` and where its program points, as `procs`,
/// a `/proc`, says them: the program empty where it is another
/// account's to read.
fn kin_in(procs: &Path, pid: u32) -> Option<(u32, String)> {
    let of = procs.join(pid.to_string());
    // A process that has ended has no status left to read: nothing
    // is its kin, and the walk that asked ends with no terminal.
    let above = parent_in(&std::fs::read_to_string(of.join("status")).ok()?)?;
    let exe = std::fs::read_link(of.join("exe")).ok();
    let exe = exe.map(|exe| exe.to_string_lossy().into_owned());
    Some((above, exe.unwrap_or_default()))
}

/// What `procs`, a `/proc`, says of process `pid`.
fn seen_in(procs: &Path, pid: u32) -> io::Result<Seen> {
    let of = procs.join(pid.to_string());
    let parent = parent_in(&std::fs::read_to_string(of.join("status"))?)
        .ok_or_else(|| io::Error::other("the kernel named no parent for the process asking"))?;
    let cgroup = std::fs::read_to_string(of.join("cgroup"))?;
    let exe = std::fs::read_link(of.join("exe"))?;
    Ok(Seen {
        pid,
        parent,
        cgroup,
        exe: exe.to_string_lossy().into_owned(),
        terminal: terminal_above(parent, |pid| kin_in(procs, pid)),
    })
}

/// The pidfd of the process at the other end of `stream`, and its pid,
/// parent, cgroup, program and terminal, read through that pid: `alive`
/// on the pidfd after they're judged says whether they were its own.
fn peer_of(stream: &UnixStream) -> io::Result<(OwnedFd, Seen)> {
    let mut fd: libc::c_int = -1;
    let mut length = libc::socklen_t::try_from(size_of::<libc::c_int>())
        .map_err(|_| io::Error::from(io::ErrorKind::InvalidInput))?;
    // SAFETY: SO_PEERPIDFD writes one descriptor into an int of the size
    // `length` gives, and the socket is open for the call.
    let read = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            SO_PEERPIDFD,
            (&raw mut fd).cast(),
            &raw mut length,
        )
    };
    if read != 0 || fd < 0 {
        let error = io::Error::last_os_error();
        // A pid alone could be another process's by the time it's read,
        // so a kernel before 6.5 is refused rather than trusted.
        return Err(if error.raw_os_error() == Some(libc::ENOPROTOOPT) {
            io::Error::new(
                io::ErrorKind::Unsupported,
                "this kernel names no peer by pidfd (Linux 6.5 and later do)",
            )
        } else {
            error
        });
    }
    // SAFETY: the kernel just handed this descriptor to this process, and
    // nothing else holds it.
    let pidfd = unsafe { OwnedFd::from_raw_fd(fd) };
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", pidfd.as_raw_fd()))?;
    // `-1` once the process has ended, `0` for one in no namespace of
    // this daemon's.
    let pid = info
        .lines()
        .find_map(|line| line.strip_prefix("Pid:"))
        .and_then(|pid| pid.trim().parse::<u32>().ok())
        .filter(|pid| *pid > 0)
        .ok_or_else(gone)?;
    Ok((pidfd, seen_in(Path::new("/proc"), pid)?))
}

/// The parent's pid in `status`, as `/proc/<pid>/status` reads: its
/// `PPid` line, the first that opens so, since the kernel writes the
/// process's name above it with any line break in it escaped.
fn parent_in(status: &str) -> Option<u32> {
    status
        .lines()
        .find_map(|line| line.strip_prefix("PPid:"))
        .and_then(|parent| parent.trim().parse().ok())
}

/// The process at the other end of a connection, for what it alone may
/// take back: told from another by its pid while both run, and known
/// to have ended by its pidfd, so a pid given out again is no claim on
/// what the one before it said.
#[derive(Debug)]
pub struct Process {
    pid: u32,
    pidfd: OwnedFd,
}

impl Process {
    /// The process at the other end of `stream`.
    ///
    /// # Errors
    ///
    /// Says why it couldn't be read, as where it has ended.
    pub fn of(stream: &UnixStream) -> io::Result<Self> {
        let (pidfd, seen) = peer_of(stream)?;
        Ok(Self {
            pid: seen.pid,
            pidfd,
        })
    }

    /// Whether it still runs.
    #[must_use]
    pub fn runs(&self) -> bool {
        alive(&self.pidfd)
    }

    /// Whether `other` is this same process.
    #[must_use]
    pub fn is(&self, other: &Self) -> bool {
        self.pid == other.pid
    }
}

/// Whether the process a pidfd stands for still runs: its pidfd reads
/// as ready once it has ended.
fn alive(pidfd: &OwnedFd) -> bool {
    let mut asked = libc::pollfd {
        fd: pidfd.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: one pollfd, for a descriptor this process holds open.
    let ready = unsafe { libc::poll(&raw mut asked, 1, 0) };
    ready == 0
}

fn gone() -> io::Error {
    io::Error::new(io::ErrorKind::NotFound, "the process asking ended")
}

#[cfg(test)]
mod tests;
