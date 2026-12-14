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
//! is taken by where it lives: a window of the app slice, or one of the
//! sessions' terminal's own, that unit's main process as its manager
//! names it, where the portal is that terminal's own child, the program
//! its window was opened to run, as nothing a session starts there is.
//! And by its program, a file of the store by the portal's name
//! ([`portals`]). It replaces itself in place when a newer one is
//! installed, the same process in the same scope. One the person typed
//! that the sorter of busy work (the slices' jobs-sorter) has moved out
//! of its window is refused from then on, and asks by its own road.
//!
//! What this holds to: a fenced command can't move itself out of its own
//! cgroup, but an unfenced process of Joel's could write itself into the
//! shell's, as any process of his may steer his sessions here already.
//! A portal's proof holds to less: a scope's name is its starter's to
//! choose, the store takes a build of any account's, a file named as
//! the portal is among them, and the program is read as the ask is
//! judged, so a process that asked and then became the portal passes.
//! With nothing forged, an unfenced process can have a real portal
//! opened and typed into for it, by the compositor or by the sessions'
//! terminal's own socket, which opens a window and types into any.
//! Either proof is a fence against habit and mistakes, as the node's own
//! of this daemon is (mycelium's declared.rs), and no boundary.
//! The read is jobs-broker's (../jobs-broker/src/peer.rs), which needs
//! the pidfd for more than this does.

use std::io;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::Command;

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
/// declared.rs). It says nothing an asker's own line says. Whether the
/// ask was the person's own Return is the shell's to hold (the launcher's
/// Sprouting.js refuses a walk from outside), and a start the shell's
/// talk line or a link's offer began is the shell's as well.
pub const LAUNCHER: &str = "launcher";

/// The surface a sprout a portal asked comes from: what the word says is
/// that a portal's program, in a terminal window of the person's own,
/// asked this daemon ([`a_portal`]), and no more than [`LAUNCHER`] does it
/// say that the words were theirs.
pub const PORTAL: &str = "portal";

/// The names the portal's program goes by, the one it has and the one
/// it is to take.
const PORTAL_PROGRAMS: [&str; 2] = ["portal", "ostiole"];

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
/// `uid`: the portal's program, in a window of a terminal of the app
/// slice, or the sessions' terminal's own child in one of its windows,
/// which `sessions_terminal` asks the manager for only once the rest
/// holds.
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
        Some(Window::Own) => Ok(true),
        // A session in such a window, and what it starts, is no child of
        // the terminal's. 0 where the unit has no main process, which no
        // terminal's pid is.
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
fn proved(
    stream: &UnixStream,
    judge: impl FnOnce(&Seen, u32) -> io::Result<Result<(), &'static str>>,
) -> Result<(), String> {
    let untold = |why: io::Error| format!("who asked can't be told: {why}");
    let (pidfd, seen) = peer_of(stream).map_err(untold)?;
    // SAFETY: getuid has no failure and touches no memory.
    let uid = unsafe { libc::getuid() };
    if let Err(refusal) = judge(&seen, uid).map_err(untold)? {
        return Err(refusal.to_owned());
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

/// The main process of this account's `unit`, as its manager says it.
fn main_pid_of(unit: &str) -> io::Result<u32> {
    let said = Command::new("systemctl")
        .args(["--user", "show", "--property=MainPID", "--value", unit])
        .output()?;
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
    let Some(path) = cgroup.lines().find_map(|line| line.strip_prefix("0::")) else {
        return false;
    };
    let steps: Vec<&str> = path.split('/').collect();
    match steps.as_slice() {
        [
            "",
            "user.slice",
            account,
            manager,
            "session.slice",
            "quickshell.service",
        ] => *account == format!("user-{uid}.slice") && *manager == format!("user@{uid}.service"),
        _ => false,
    }
}

/// Whether `exe`, as `/proc/<pid>/exe` points, is the portal's
/// program by its name: a file of the store by one of its names, in a
/// package's `bin`, so no copy written into a home or a build folder
/// passes for it, though a build of the account's own by that name does.
pub fn the_portals_program(exe: &str) -> bool {
    let Some(steps) = exe.strip_prefix(STORE) else {
        return false;
    };
    match steps.split('/').collect::<Vec<_>>().as_slice() {
        [package, "bin", name] => !package.is_empty() && PORTAL_PROGRAMS.contains(name),
        _ => false,
    }
}

/// Which terminal a window's scope is of.
#[derive(Debug, PartialEq, Eq)]
pub enum Window {
    /// One of the account's app slice, where the person's own run.
    Own,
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
        "app.slice" => Some(Window::Own),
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

/// The pidfd of the process at the other end of `stream`, and its pid,
/// parent, cgroup and program, read through that pid: `alive` on the pidfd after
/// they're judged says whether they were its own.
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
    let parent = std::fs::read_to_string(format!("/proc/{pid}/status"))?
        .lines()
        .find_map(|line| line.strip_prefix("PPid:"))
        .and_then(|parent| parent.trim().parse::<u32>().ok())
        .ok_or_else(gone)?;
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup"))?;
    let exe = std::fs::read_link(format!("/proc/{pid}/exe"))?
        .to_string_lossy()
        .into_owned();
    let seen = Seen {
        pid,
        parent,
        cgroup,
        exe,
    };
    Ok((pidfd, seen))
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
mod tests {
    use super::*;

    const SESSION: &str = "0::/user.slice/user-1000.slice/user@1000.service/session.slice";

    #[test]
    fn only_the_shells_own_unit_is_the_shell() {
        assert!(
            of_the_shell(&format!("{SESSION}/quickshell.service\n"), 1000),
            "the shell's unit"
        );
        assert!(
            !of_the_shell(&format!("{SESSION}/quickshell.service\n"), 1001),
            "the shell's unit under another account"
        );
        for other in [
            "0::/user.slice/user-1000.slice/user@1000.service/app.slice/pi-host.service\n"
                .to_owned(),
            format!("{SESSION}/quickshell.service/fenced.scope\n"),
            format!("{SESSION}/not-quickshell.service\n"),
            format!("{SESSION}/quickshell.service.d\n"),
            "0::/user.slice/user-1000.slice/user@1000.service/app.slice/quickshell.service\n"
                .to_owned(),
            "0::/user.slice/user-1000.slice/user@1001.service/session.slice/quickshell.service\n"
                .to_owned(),
            "0::/system.slice/session.slice/quickshell.service\n".to_owned(),
            "0::/x/user.slice/user-1000.slice/user@1000.service/session.slice/quickshell.service\n"
                .to_owned(),
            "0::/user.slice/user-someone.slice/user@someone.service/session.slice/quickshell.service\n"
                .to_owned(),
            "0::/user.slice/user-.slice/user@.service/session.slice/quickshell.service\n".to_owned(),
            "0::/\n".to_owned(),
            String::new(),
            "1:name=systemd:/quickshell.service\n".to_owned(),
        ] {
            assert!(!of_the_shell(&other, 1000), "{other:?} isn't the shell");
        }
    }

    #[test]
    fn only_quickshells_own_program_is_the_shell() {
        for shell in [
            "/nix/store/2mr2gyg6-quickshell-0.3.2/bin/.quickshell-wrapped",
            "/nix/store/2mr2gyg6-quickshell-0.3.2/bin/quickshell",
        ] {
            assert!(the_shells_program(shell), "{shell} is the shell's");
        }
        // What runs beside it in its unit: pi-ask's pi and bash, its helpers.
        for other in [
            "/nix/store/giny1jia-nodejs-22.23.5/bin/node",
            "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
            "/run/current-system/sw/bin/litra",
            "/nix/store/x/bin/quickshell-helper",
            "",
        ] {
            assert!(!the_shells_program(other), "{other:?} isn't the shell's");
        }
    }

    fn in_the_shells_unit(pid: u32, exe: &str) -> Seen {
        Seen {
            pid,
            parent: 2_210,
            cgroup: format!("{SESSION}/quickshell.service\n"),
            exe: exe.to_owned(),
        }
    }

    const WRAPPED: &str = "/nix/store/2mr2gyg6-quickshell-0.3.2/bin/.quickshell-wrapped";

    #[test]
    fn only_the_shells_main_process_is_the_shell() {
        let shell = in_the_shells_unit(4_106_561, WRAPPED);
        assert!(
            takes(&shell, 1000, || Ok(4_106_561)).expect("asked"),
            "the unit's main process"
        );
        // A helper in the unit, or its child or orphan, running a program
        // named quickshell: the store's own with its own QML, or a copy.
        assert!(
            !takes(&in_the_shells_unit(4_200_000, WRAPPED), 1000, || Ok(
                4_106_561
            ))
            .expect("asked"),
            "a process beside the main one isn't the shell"
        );
        assert!(
            !takes(&shell, 1000, || Ok(0)).expect("asked"),
            "no main process, as while the shell restarts, is no shell"
        );
        assert!(
            takes(&shell, 1000, || Err(io::Error::other("no bus"))).is_err(),
            "a manager that can't be asked refuses"
        );
    }

    #[test]
    fn the_manager_is_asked_only_once_the_rest_holds() {
        let asked = || -> io::Result<u32> { panic!("the manager was asked") };
        let node = in_the_shells_unit(4_106_561, "/nix/store/giny1jia-nodejs-22.23.5/bin/node");
        assert!(
            !takes(&node, 1000, asked).expect("not asked"),
            "pi-ask's pi"
        );
        let elsewhere = Seen {
            cgroup: format!("{SESSION}/not-quickshell.service\n"),
            ..in_the_shells_unit(4_106_561, WRAPPED)
        };
        assert!(
            !takes(&elsewhere, 1000, asked).expect("not asked"),
            "another unit"
        );
    }

    const APPS: &str = "0::/user.slice/user-1000.slice/user@1000.service/app.slice";

    #[test]
    fn only_a_scope_named_for_a_terminals_window_is_a_window() {
        for window in ["kitty-495074-0.scope", "kitty-7-12.scope"] {
            assert_eq!(
                window_of(&format!("{APPS}/{window}\n"), 1000),
                Some(Window::Own),
                "{window} in the app slice is a window of their own terminal"
            );
        }
        let agents = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice";
        assert_eq!(
            window_of(&format!("{agents}/kitty-22063-0.scope\n"), 1000),
            Some(Window::Agents(22063)),
            "one in the agents' slice is a window of the terminal its scope names"
        );
        for other in [
            // What ran on the person's machine beside their portal: a
            // held pi, a hosted session's command and the pi hosts.
            format!("{agents}/mycelium-pi-5e55.scope\n"),
            format!(
                "{}/jobs-work.slice/pi-spawner-1.scope\n",
                agents.replace("agents", "jobs")
            ),
            format!("{}/kitty-1-0.scope\n", agents.replace("agents", "jobs")),
            format!("{agents}/pi-host-work-attended.service\n"),
            format!("{APPS}/kitty-495074-0.scope/inner.scope\n"),
            format!("{APPS}/app.slice/kitty-495074-0.scope\n"),
            format!("{APPS}/kitty-495074.scope\n"),
            format!("{APPS}/kitty--0.scope\n"),
            format!("{APPS}/kitty-495074-.scope\n"),
            format!("{APPS}/kitty-495074-0-1.scope\n"),
            format!("{APPS}/kitty-4a-0.scope\n"),
            format!("{APPS}/kitty-99999999999-0.scope\n"),
            format!("{APPS}/kitty-495074-0.service\n"),
            format!("{APPS}/akitty-495074-0.scope\n"),
            format!("{APPS}/foot-495074-0.scope\n"),
            format!("{SESSION}/kitty-495074-0.scope\n"),
            format!("{}/kitty-1-0.scope\n", APPS.replace("@1000", "@1001")),
            format!(
                "{}/kitty-1-0.scope\n",
                APPS.replace("user-1000", "user-1001")
            ),
            "0::/system.slice/app.slice/kitty-1-0.scope\n".to_owned(),
            "1:name=systemd:/app.slice/kitty-1-0.scope\n".to_owned(),
            "0::/\n".to_owned(),
            String::new(),
        ] {
            assert_eq!(window_of(&other, 1000), None, "{other:?} is no window");
        }
        assert_eq!(
            window_of(&format!("{APPS}/kitty-495074-0.scope\n"), 1001),
            None,
            "a window under another account"
        );
    }

    const PORTALS: &str = "/nix/store/spp4qpnn-portal-0.1.0/bin/portal";

    fn in_scope(scope: &str, exe: &str) -> Seen {
        Seen {
            pid: 495_194,
            parent: 495_100,
            cgroup: format!("{scope}\n"),
            exe: exe.to_owned(),
        }
    }

    #[test]
    fn only_the_portals_program_in_a_window_of_the_persons_is_a_portal() {
        let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
        let own = format!("{APPS}/kitty-495074-0.scope");
        assert!(
            portals(&in_scope(&own, PORTALS), 1000, unasked).expect("not asked"),
            "the portal in a window of their own terminal"
        );
        // The commonest thing in such a window, and a pi they started there.
        for other in [
            "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
            "/nix/store/giny1jia-nodejs-22.23.5/bin/node",
        ] {
            assert!(
                !portals(&in_scope(&own, other), 1000, unasked).expect("not asked"),
                "{other} in a window is no portal"
            );
        }
        let unit = format!("{SESSION}/quickshell.service");
        assert!(
            !portals(&in_scope(&unit, PORTALS), 1000, unasked).expect("not asked"),
            "the portal outside any window is no portal of theirs"
        );
        let sessions = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice";
        let theirs = format!("{sessions}/kitty-22063-0.scope");
        let opened = || Seen {
            parent: 22063,
            ..in_scope(&theirs, PORTALS)
        };
        assert!(
            portals(&opened(), 1000, || Ok(22063)).expect("asked"),
            "the portal the sessions' terminal opened a window to run, as the shell asks it"
        );
        assert!(
            !portals(&opened(), 1000, || Ok(31000)).expect("asked"),
            "the portal in a terminal an agent started is none of theirs"
        );
        assert!(
            !portals(&opened(), 1000, || Ok(0)).expect("asked"),
            "nor one whose terminal is the sessions' no longer, as between its restarts"
        );
        // What a session's window holds: the session, and what it starts.
        assert!(
            !portals(&in_scope(&theirs, PORTALS), 1000, unasked).expect("not asked"),
            "the portal a session started in its own window is none of theirs"
        );
        assert!(
            !portals(
                &in_scope(&theirs, "/nix/store/x-bash/bin/bash"),
                1000,
                unasked
            )
            .expect("not asked"),
            "the manager is asked only of the portal's program"
        );
        let none = Seen {
            parent: 0,
            ..in_scope(&format!("{sessions}/kitty-0-0.scope"), PORTALS)
        };
        assert!(
            !portals(&none, 1000, unasked).expect("not asked"),
            "no main process, as while the sessions' terminal starts, names no terminal"
        );
        assert!(
            portals(&opened(), 1000, || Err(io::Error::other("no bus"))).is_err(),
            "a manager that can't be asked refuses"
        );
    }

    #[test]
    fn what_isnt_proved_is_told_which_it_is() {
        let unasked = || -> io::Result<u32> { panic!("the manager was asked") };
        let own = format!("{APPS}/kitty-495074-0.scope");
        let unit = format!("{SESSION}/quickshell.service");
        let moved = "0::/user.slice/user-1000.slice/user@1000.service/jobs.slice/\
                     jobs-awaited.slice/work-2214-3404643.scope";
        let sessions = "0::/user.slice/user-1000.slice/user@1000.service/agents.slice";
        assert_eq!(
            portal_or_why(&in_scope(&own, PORTALS), 1000, unasked).expect("not asked"),
            Ok(()),
            "the portal in a window of their own is refused nothing"
        );
        for (scope, exe, wanted, which) in [
            (
                &*unit,
                WRAPPED,
                REFUSED,
                "a shell not its unit's main process",
            ),
            (
                &*own,
                WRAPPED,
                UNPROVED,
                "a program by the shell's name outside its unit",
            ),
            (&*unit, PORTALS, UNWINDOWED, "the portal in a unit"),
            (
                moved,
                PORTALS,
                UNWINDOWED,
                "the portal the sorter of busy work moved",
            ),
            (
                &*format!("{sessions}/kitty-22063-0.scope"),
                PORTALS,
                UNWINDOWED,
                "the portal a session started in its own window",
            ),
            (
                &*own,
                "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
                UNPROVED,
                "any other program",
            ),
        ] {
            assert_eq!(
                portal_or_why(&in_scope(scope, exe), 1000, unasked).expect("not asked"),
                Err(wanted),
                "{which}"
            );
        }
        for words in [UNPROVED, UNWINDOWED] {
            assert!(
                words.ends_with("`mycelium sprout` starts it as whoever runs it"),
                "a refusal a portal is told ends on the road that works from there: {words}"
            );
        }
    }

    #[test]
    fn only_the_stores_own_portal_is_a_portals_program() {
        for portal in [
            "/nix/store/spp4qpnn-portal-0.1.0/bin/portal",
            "/nix/store/ii8xkz17-ostiole-0.2.0/bin/ostiole",
        ] {
            assert!(the_portals_program(portal), "{portal} is the portal's");
        }
        for other in [
            "/home/someone/bin/portal",
            "/tmp/nix/store/x-portal/bin/portal",
            "/nix/store/portal",
            "/nix/store//bin/portal",
            "/nix/store/x-portal-0.1.0/bin/portal-record",
            "/nix/store/x-portal-0.1.0/libexec/portal",
            "/nix/store/x-portal-0.1.0/bin/sub/portal",
            "/nix/store/x-portal-0.1.0/bin/portal (deleted)",
            "/nix/store/hasnvc0j-bash-5.3p20/bin/bash",
            "nix/store/x-portal-0.1.0/bin/portal",
            "",
        ] {
            assert!(!the_portals_program(other), "{other:?} isn't the portal's");
        }
    }

    #[test]
    fn what_the_shell_proved_is_the_launcher_and_what_is_neither_says_so() {
        let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
        assert_eq!(
            surface(Ok(()), &ours),
            Ok(LAUNCHER),
            "the shell, proved, asks from the launcher"
        );
        let neither = surface(Err(REFUSED.to_owned()), &ours).expect_err("this test is neither");
        // As below: the lent builders' kernel names no peer by pidfd.
        assert!(
            neither == UNPROVED || neither.contains("names no peer by pidfd"),
            "a sprout's refusal says both surfaces and the way on: {neither}"
        );
        let no_bus = "who asked can't be told: no bus".to_owned();
        assert_eq!(
            surface(Err(no_bus.clone()), &ours),
            Err(no_bus),
            "a shell that couldn't be told for one is told why, and not that it is neither"
        );
    }

    #[test]
    fn a_process_not_the_shells_is_refused() {
        let (ours, _theirs) = UnixStream::pair().expect("a socket pair");
        let refused = the_shell(&ours).expect_err("this test isn't the shell");
        // The lent builders run Linux 6.1, where who asked can't be told;
        // there that refusal is what's held to.
        assert!(
            refused == REFUSED || refused.contains("names no peer by pidfd"),
            "it says why: {refused}"
        );
    }
}
