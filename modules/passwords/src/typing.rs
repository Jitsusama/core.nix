//! Whether a secret may be typed into the window the launcher opened over,
//! as Type the Password does while copying is off (ISXEG8's terms for
//! R-type-password, 2026-11-24). A typed password reaches whatever reads
//! that window's keys, so the daemon types only into the window Joel
//! chose, once the launcher has let go of the keys, and never into one an
//! agent reads: a model would see the password and send it on to its
//! provider. A window is an agent's when an agent's process is behind it,
//! among its forebears or below it (ISXEG8, 2026-11-24): pi, pi-spawner,
//! which runs its commands, or mycelium, which holds and attaches pi
//! sessions; the hosted runtime, which runs sessions as node; or anything
//! in the agents' or jobs' slices, where a hosted session and every
//! command it runs are kept, kitty or not, whatever its unit is named: the
//! sessions' kitty lives in the agents' slice, so its windows are never
//! typed into (finding 22 on #6643). Below a window, a session reached by
//! ssh and a multiplexer, whose sessions run out of sight, are refused
//! too. A kitty outside those slices, the one from the package the
//! daemon's kitten comes from, is asked what runs in its focused window
//! instead, since every kitty window shares the one kitty process, once
//! the abstract address it's asked at is shown to be listened at by kitty
//! itself, as the kernel says of a connection there: refused when another
//! program listens there or nothing does, when what it names isn't its
//! own, when an agent runs in it or below it, when a multiplexer stands
//! in front, past which kitty can't see, and when kitty can't say.
//! An X11 window is refused, since niri knows only xwayland-satellite
//! behind it, and any X program can read its keys.
//!
//! This is no full guard, which is why the place stays off until agents
//! are fenced (ISXEG8's R-type-password-spawned, 2026-11-25). An agent
//! set on hiding can start a window through niri, or into a slice or
//! scope of its choosing, that nothing here ties to it; it can write a
//! type straight to the daemon through the shell's own pipes; and it can
//! drive the launcher through its IPC and a virtual keyboard, pressing
//! Return itself. The fence that keeps the shell's pipes, its IPC socket,
//! Wayland and niri's socket from agents closes all three. The daemon
//! looks at the window a second time just before it types, which narrows
//! the race in which the keys move, to another window or to another of
//! kitty's, while the typist types, and doesn't close it: nothing here
//! holds the keys where they were found, so they can still move between
//! that look and the last key typed (findings 33 and 34 on #6643).
//!
//! Long because whether a window may be typed into is one rule, a chain of
//! looks that refuses at the first that fails, and split by look a reader
//! would lose which refusal comes before which.

use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

/// The layer the launcher draws on, as it names itself to niri, which
/// holds the keys while it's open.
const LAUNCHER: &str = "launcher";

/// How long the launcher has to let go of the keys before a type is
/// refused rather than typed into it, as long as a paste waits
/// (modules/quickshell/clipboard): on a loaded builder the launcher took
/// 0.9 s to close.
pub const LETTING_GO: Duration = Duration::from_secs(3);

/// How long kitty has to say what runs in a window.
const KITTY_ANSWERS: Duration = Duration::from_secs(2);

/// The programs that are a session, or hold one: pi itself, and mycelium,
/// which holds pi sessions and attaches a window to one running elsewhere.
const SESSIONS: [&str; 2] = ["pi", "mycelium"];

/// The programs that are an agent's: the sessions, and pi-spawner, which
/// runs a session's commands.
const AGENTS: [&str; 3] = ["pi", "pi-spawner", "mycelium"];

/// The hosted runtime, in a program's path or arguments: it runs pi
/// sessions as node, a name that says nothing.
const RUNTIME: &str = "pi-host-runtime";

/// The slices agents run in: hosted sessions and the sessions' kitty in
/// the agents', every command a session runs in the jobs'. Anything in
/// either is an agent's.
const AGENTS_SLICE: &str = "/agents.slice/";
const JOBS_SLICE: &str = "/jobs.slice/";

/// The programs that hold a terminal's sessions out of kitty's sight.
const MULTIPLEXERS: [&str; 3] = ["tmux", "zellij", "screen"];

/// kitty's process, by the name Linux gives it: Nix's wrapper renames it.
const KITTIES: [&str; 2] = ["kitty", ".kitty-wrapped"];

/// The programs behind X11's windows, by the names Linux gives them
/// (xwayland-satellite cut to 15 letters): niri knows only the one
/// speaking for every X program, and any X program can read the keys
/// typed into another's window.
const X11: [&str; 3] = ["xwayland-satell", "xwayland-satellite", "Xwayland"];

/// Why a window is refused for what runs below it.
const AGENT_RUNS: &str = "an agent runs in that window";
const UNSEEN: &str = "a multiplexer runs in that window, past which nothing can see";
const UNREAD: &str = "what runs in that window can't be read";

/// Why a type is refused while the keys are elsewhere: in no window, as
/// while 1Password's own prompt for Joel's leave closes, or another one.
pub const NOWHERE: &str = "no window has the keys";
pub const MOVED: &str = "the keys went to another window";

/// Whether a refusal is the keys being elsewhere, which may pass: once
/// 1Password's prompt goes, niri gives them back to the window before it.
#[must_use]
pub fn elsewhere(why: &str) -> bool {
    why == NOWHERE || why == MOVED
}

/// The window the keys are in, as niri says it.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    pub id: u64,
    pub pid: Option<u32>,
    pub app_id: String,
}

/// Asks niri one question, `ask` as its socket takes it, and answers its
/// reply, or none where niri can't be asked.
fn asked_niri(socket: &Path, ask: &[u8]) -> Option<String> {
    let mut stream = UnixStream::connect(socket).ok()?;
    stream.set_read_timeout(Some(LETTING_GO)).ok()?;
    stream.write_all(ask).ok()?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer).ok()?;
    Some(answer)
}

/// Whether niri's answer to `Layers` says the launcher holds no keys:
/// none when it isn't an answer to that.
#[must_use]
pub fn let_go(answer: &str) -> Option<bool> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let layers = answer.get("Ok")?.get("Layers")?.as_array()?;
    Some(!layers.iter().any(|layer| {
        layer.get("namespace").and_then(Value::as_str) == Some(LAUNCHER)
            && layer.get("keyboard_interactivity").and_then(Value::as_str) != Some("None")
    }))
}

/// The window niri's answer to `FocusedWindow` says has the keys: an
/// inner none where none has, an outer none when it isn't an answer.
#[must_use]
pub fn focused(answer: &str) -> Option<Option<Window>> {
    let answer: Value = serde_json::from_str(answer).ok()?;
    let window = answer.get("Ok")?.get("FocusedWindow")?;
    if window.is_null() {
        return Some(None);
    }
    Some(Some(Window {
        id: window.get("id")?.as_u64()?,
        pid: window
            .get("pid")
            .and_then(Value::as_u64)
            .and_then(|pid| u32::try_from(pid).ok()),
        app_id: window
            .get("app_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
    }))
}

/// Waits until niri says the launcher has let go of the keys, asking
/// afresh each few milliseconds, as niri answers one question a
/// connection. Answers whether it did within `LETTING_GO`.
#[must_use]
pub fn keys_let_go(niri: &Path) -> bool {
    let deadline = Instant::now() + LETTING_GO;
    while Instant::now() < deadline {
        if asked_niri(niri, b"\"Layers\"\n")
            .as_deref()
            .and_then(let_go)
            == Some(true)
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

/// The window niri says has the keys now, or why that can't be told.
///
/// # Errors
///
/// Where niri can't be asked or gave no answer it could read.
pub fn focused_now(niri: &Path) -> Result<Option<Window>, String> {
    asked_niri(niri, b"\"FocusedWindow\"\n")
        .as_deref()
        .and_then(focused)
        .ok_or_else(|| "niri didn't say which window has the keys".to_owned())
}

/// A process's name as Linux gives it, or "" for one that's gone.
fn program(pid: u32) -> String {
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .map(|comm| comm.trim_end().to_owned())
        .unwrap_or_default()
}

/// A process's parent, or none for the first or one that's gone. Its
/// name, in brackets, may hold anything, so it's read past the last.
fn parent(pid: u32) -> Option<u32> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let after = &stat[stat.rfind(')')? + 1..];
    after.split_whitespace().nth(1)?.parse().ok()
}

/// A process's arguments, its program first, or none for one that's gone.
fn arguments(pid: u32) -> Vec<String> {
    std::fs::read(format!("/proc/{pid}/cmdline"))
        .map(|line| {
            line.split(|byte| *byte == 0)
                .filter(|word| !word.is_empty())
                .map(|word| String::from_utf8_lossy(word).into_owned())
                .collect()
        })
        .unwrap_or_default()
}

/// A process's control group as Linux gives it, or "" for one that's gone.
fn cgroup(pid: u32) -> String {
    std::fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default()
}

/// Whether /proc still says what the process at `pid` is: its name and
/// its control group. Every reader here takes a gone process's empty
/// answer for nothing wrong, so one that can't be read must refuse.
fn read(pid: u32) -> bool {
    !program(pid).is_empty() && !cgroup(pid).is_empty()
}

/// Whether the process behind a window still runs: readable, and its
/// program still there, which a zombie's isn't. niri names the process
/// that opened the window's connection, which may have handed it to a
/// child and gone, leaving whatever holds it unread (finding 151 on
/// #6502, 2026-11-25).
fn runs(pid: u32) -> bool {
    read(pid) && std::fs::read_link(format!("/proc/{pid}/exe")).is_ok()
}

/// Why a window whose process is gone is refused.
pub const GONE: &str = "the program that opened that window is gone";

/// Whether a control group, as /proc gives it, is an agent's: in the
/// agents' or the jobs' slice, whatever its unit is named. A scope's name
/// is whoever starts it's to choose, so one named as kitty names its
/// windows' (`kitty-<pid>-<n>.scope`) counts for nothing.
#[must_use]
pub fn agents_group(group: &str) -> bool {
    group.lines().any(|line| {
        let path = line.splitn(3, ':').nth(2).unwrap_or("");
        path.contains(JOBS_SLICE) || path.contains(AGENTS_SLICE)
    })
}

/// Whether a process named so, with these arguments, in this control
/// group, is an agent's. A kitty is judged as anything else: an agent can
/// run kitty's own program from its package, as `setsid -f` with no pi
/// above it, or start it in the agents' slice, so a kitty there is an
/// agent's (ISXEG8's (63), 2026-11-25, and finding 22 on #6643).
#[must_use]
pub fn agents(name: &str, words: &[String], group: &str) -> bool {
    AGENTS.contains(&name) || words.iter().any(|word| word.contains(RUNTIME)) || agents_group(group)
}

/// Whether a control group, as /proc gives it, is in the jobs' slice,
/// where only an agent's commands run.
fn in_jobs(group: &str) -> bool {
    group.lines().any(|line| {
        line.splitn(3, ':')
            .nth(2)
            .unwrap_or("")
            .contains(JOBS_SLICE)
    })
}

/// Whether the process at `pid` is an agent's, as /proc says and `agents`
/// judges, its program's path among its words.
fn an_agent(pid: u32) -> bool {
    let name = program(pid);
    let group = cgroup(pid);
    let exe = std::fs::read_link(format!("/proc/{pid}/exe"))
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut words = arguments(pid);
    if !exe.is_empty() {
        words.push(exe);
    }
    agents(&name, &words, &group)
}

/// The process at `pid` or among its forebears that is an agent's, up to
/// the first, or none. One that can't be read counts, since what it was
/// can't be told.
#[must_use]
pub fn session_above(pid: u32) -> Option<u32> {
    let mut at = Some(pid);
    // A loop in what /proc says can't be, but is never followed forever.
    for _ in 0..4096 {
        let here = at?;
        if !read(here) || an_agent(here) {
            return Some(here);
        }
        at = parent(here).filter(|up| *up != 0 && *up != here);
    }
    None
}

/// Whether `pid` descends from `forebear`, as kitty's own window's
/// processes do.
fn descends(pid: u32, forebear: u32) -> bool {
    let mut at = parent(pid);
    for _ in 0..4096 {
        match at {
            Some(up) if up == forebear => return true,
            Some(up) if up != 0 => at = parent(up),
            _ => return false,
        }
    }
    false
}

/// Why nothing may be typed for what runs anywhere below `pid`, or none:
/// an agent, or a session held or reached by any word naming one, as ssh
/// running mycelium on another machine does, or a multiplexer, whose
/// sessions run beside the terminal rather than below it. A terminal
/// other than kitty can't be asked what it runs, and what kitty says runs
/// in its window may have more below it, so both are read this way.
fn below(pid: u32) -> Option<&'static str> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Some(UNREAD);
    };
    let parents: Vec<(u32, u32)> = entries
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse().ok())
        .filter_map(|child| Some((child, parent(child)?)))
        .collect();
    let mut below = vec![pid];
    let mut seen = 0;
    while seen < below.len() {
        let at = below[seen];
        seen += 1;
        for (child, _) in parents
            .iter()
            .filter(|(child, up)| *up == at && *child != at)
        {
            let (name, words) = (program(*child), arguments(*child));
            if an_agent(*child) || a_sessions(&name, &words) {
                return Some(AGENT_RUNS);
            }
            if multiplexes(&name, &words) {
                return Some(UNSEEN);
            }
            if !below.contains(child) {
                below.push(*child);
            }
        }
    }
    None
}

/// Whether a process named so is one of X11's, behind every X window.
#[must_use]
pub fn x11s(name: &str) -> bool {
    X11.contains(&name)
}

/// Whether a program named so, with these arguments, is a multiplexer,
/// whose sessions kitty can't see past: tmux names its client "tmux: client".
#[must_use]
pub fn multiplexes(name: &str, words: &[String]) -> bool {
    let one = |word: &str| {
        let base = word.rsplit('/').next().unwrap_or(word);
        MULTIPLEXERS
            .iter()
            .any(|multiplexer| base == *multiplexer || base.starts_with(&format!("{multiplexer}:")))
    };
    one(name) || words.first().is_some_and(|first| one(first))
}

/// Whether a program named so, with these arguments, is a session or
/// holds one: pi or mycelium by its name, or by any word naming one, as
/// ssh running mycelium on another machine does.
#[must_use]
pub fn a_sessions(name: &str, words: &[String]) -> bool {
    let named = |word: &str| {
        let base = word.rsplit('/').next().unwrap_or(word);
        SESSIONS.contains(&base)
    };
    named(name) || words.iter().any(|word| named(word))
}

/// Whether a process named so, run from `exe`, in this control group, is
/// a kitty to ask what it runs: named as kitty is, run from the package
/// the daemon's kitten comes from, `from`, and outside the jobs' slice,
/// where only an agent's commands run. Anything else named kitty, as a
/// program renamed to answer for it, is refused outright. It only chooses
/// which kitty to ask: one in an agent's slice is refused before it's
/// asked, as `session_above` finds it an agent's.
#[must_use]
pub fn kitty_believed(name: &str, exe: &str, group: &str, from: Option<&Path>) -> bool {
    KITTIES.contains(&name)
        && from.is_some_and(|from| Path::new(exe).starts_with(from))
        && !in_jobs(group)
}

/// The package a kitten comes from, two folders above it, which kitty's
/// own program is in too.
#[must_use]
pub fn kittys_package(kitten: &str) -> Option<&Path> {
    Path::new(kitten)
        .parent()?
        .parent()
        .filter(|from| from.components().count() > 1)
}

/// Whether the process at `pid` is a kitty to ask, as `kitty_believed` says.
fn kitty(pid: u32, from: Option<&Path>) -> bool {
    let exe = std::fs::read_link(format!("/proc/{pid}/exe"))
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    kitty_believed(&program(pid), &exe, &cgroup(pid), from)
}

/// Where kitty at `pid` listens for remote control: what it was started
/// with, else the address kitty.conf's `listen_on` names by its pid.
#[must_use]
pub fn listens_on(words: &[String], pid: u32) -> String {
    let mut given = words.iter();
    while let Some(word) = given.next() {
        if let Some(address) = word.strip_prefix("--listen-on=") {
            return address.to_owned();
        }
        if word == "--listen-on"
            && let Some(address) = given.next()
        {
            return address.clone();
        }
    }
    format!("unix:@kitty-{pid}")
}

/// Whether kitty listening at `address` can be the only one to answer
/// there: an abstract address, which none can take from it while it
/// holds it, once it's shown to (`kitty_holds`). A socket's file can be
/// removed and bound again by any program of Joel's, which would then
/// answer for kitty (finding 152 on #6502, 2026-11-25).
#[must_use]
pub fn kittys_alone(address: &str) -> bool {
    address.starts_with("unix:@")
}

/// Why a kitty listening elsewhere is refused.
pub const OPENLY: &str = "that kitty listens where any program of yours could answer for it";

/// Why a kitty is refused whose abstract address another holds, or nothing does.
pub const UNHELD: &str = "that kitty's address isn't held by kitty";

/// The inode of the socket listening at the abstract `name`, as the
/// kernel's `sock_diag` says of every unix socket listening in this
/// network namespace: none where nothing listens there, or where the
/// kernel can't be asked or answers what can't be read, so a doubt
/// refuses kitty rather than letting another in. Only one stream socket can
/// be bound at an abstract name, though a socket of another type may share
/// it, so only stream sockets are matched, as kitten connects to (findings
/// 3, 18 and 22 on #6643's round of 29 Nov), and `sock_diag` gives each name as its bytes
/// and their length, so no table of names written as text is read, which
/// a name holding a newline could forge a row of (findings 26, 28 and 31
/// on #6643). Nothing connects to the listener, so one that never
/// accepts can't hold a type up.
fn listening(name: &[u8]) -> Option<u32> {
    let asked = dump_request()?;
    // SAFETY: socket only makes a descriptor, owned by `socket` below.
    let made = unsafe {
        libc::socket(
            libc::AF_NETLINK,
            libc::SOCK_DGRAM | libc::SOCK_CLOEXEC,
            libc::NETLINK_SOCK_DIAG,
        )
    };
    if made == -1 {
        return None;
    }
    // SAFETY: `made` is the socket just made, which nothing else owns.
    let socket = unsafe { OwnedFd::from_raw_fd(made) };
    // SAFETY: send reads `asked.len()` bytes of `asked`, all within it.
    let sent = unsafe { libc::send(socket.as_raw_fd(), asked.as_ptr().cast(), asked.len(), 0) };
    if usize::try_from(sent).ok() != Some(asked.len()) {
        return None;
    }
    // An abstract name's bytes as the kernel gives them: a nul, then the
    // name, which nothing ends.
    let wanted = [&[0][..], name].concat();
    let mut answer = vec![0_u8; 1 << 16];
    loop {
        // SAFETY: recv writes at most `answer.len()` bytes into `answer`.
        let got = unsafe {
            libc::recv(
                socket.as_raw_fd(),
                answer.as_mut_ptr().cast(),
                answer.len(),
                0,
            )
        };
        let got = usize::try_from(got).ok().filter(|got| *got > 0)?;
        match answered(answer.get(..got)?, &wanted) {
            Answered::Found(inode) => return Some(inode),
            Answered::Ended => return None,
            Answered::More => {}
        }
    }
}

/// `sock_diag`'s ask for every unix socket listening, each with its name: a
/// netlink header, then `unix_diag_req` as `linux/unix_diag.h` lays it out.
fn dump_request() -> Option<Vec<u8>> {
    const SOCK_DIAG_BY_FAMILY: u16 = 20;
    const TCP_LISTEN: u32 = 10;
    const UDIAG_SHOW_NAME: u32 = 1;
    const LENGTH: u32 = 16 + 24;
    let flags = u16::try_from(libc::NLM_F_REQUEST | libc::NLM_F_DUMP).ok()?;
    let family = u8::try_from(libc::AF_UNIX).ok()?;
    let mut asked = Vec::new();
    asked.extend(LENGTH.to_ne_bytes());
    asked.extend(SOCK_DIAG_BY_FAMILY.to_ne_bytes());
    asked.extend(flags.to_ne_bytes());
    // The ask's sequence and port, which the kernel fills in for one sent
    // from a socket of its own.
    asked.extend([0; 8]);
    // Its family and protocol, and the padding after them.
    asked.extend([family, 0, 0, 0]);
    asked.extend((1_u32 << TCP_LISTEN).to_ne_bytes());
    // Any inode, since every one is asked for.
    asked.extend(0_u32.to_ne_bytes());
    asked.extend(UDIAG_SHOW_NAME.to_ne_bytes());
    // Any cookie, which only an ask for one socket reads.
    asked.extend([0; 8]);
    Some(asked)
}

/// What one read of `sock_diag`'s answer said of the socket sought.
enum Answered {
    /// The inode of the socket it named.
    Found(u32),
    /// That the answer ended without it, or went wrong.
    Ended,
    /// That more of the answer is to come.
    More,
}

/// What one read of `sock_diag`'s `messages` says of the socket named
/// `wanted`: its inode, that the answer has ended without it, or that more
/// is to come. A message the kernel says went wrong, or one that can't be
/// read as netlink lays it out, ends the answer.
fn answered(mut messages: &[u8], wanted: &[u8]) -> Answered {
    const HEADER: usize = 16;
    while !messages.is_empty() {
        let length = word(messages, 0).and_then(|length| usize::try_from(length).ok());
        let Some(length) = length.filter(|length| *length >= HEADER) else {
            return Answered::Ended;
        };
        let (Some(message), Some(kind)) = (messages.get(..length), half(messages, 4)) else {
            return Answered::Ended;
        };
        let kind = libc::c_int::from(kind);
        if kind == libc::NLMSG_DONE || kind == libc::NLMSG_ERROR {
            return Answered::Ended;
        }
        if let Some(inode) = message
            .get(HEADER..)
            .and_then(|socket| named(socket, wanted))
        {
            return Answered::Found(inode);
        }
        messages = messages.get(aligned(length)..).unwrap_or_default();
    }
    Answered::More
}

/// The inode of the one socket `sock_diag` says of in `socket`, its
/// `unix_diag_msg` and then its attributes, where it's a stream socket and
/// one of its attributes gives its name as `wanted`.
fn named(socket: &[u8], wanted: &[u8]) -> Option<u32> {
    const UNIX_DIAG_NAME: u16 = 0;
    if libc::c_int::from(*socket.get(1)?) != libc::SOCK_STREAM {
        return None;
    }
    let inode = word(socket, 4)?;
    let mut attributes = socket.get(16..)?;
    while !attributes.is_empty() {
        let length = usize::from(half(attributes, 0)?);
        if length < 4 {
            return None;
        }
        if half(attributes, 2)? == UNIX_DIAG_NAME && attributes.get(4..length)? == wanted {
            return Some(inode);
        }
        attributes = attributes.get(aligned(length)..).unwrap_or_default();
    }
    None
}

/// The four bytes of `bytes` at `at`, as a number in this machine's order.
fn word(bytes: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_ne_bytes(bytes.get(at..at + 4)?.try_into().ok()?))
}

/// The two bytes of `bytes` at `at`, as a number in this machine's order.
fn half(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_ne_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

/// `length` rounded up to the four bytes netlink aligns each part to.
fn aligned(length: usize) -> usize {
    length.next_multiple_of(4)
}

/// Whether the process at `pid` holds the socket whose inode is `inode`,
/// among the descriptors the kernel lists for it. One whose descriptors
/// can't be listed, as one that has ended, isn't shown to hold it, and so
/// is refused.
fn holds(pid: u32, inode: u32) -> bool {
    let held = format!("socket:[{inode}]");
    std::fs::read_dir(format!("/proc/{pid}/fd")).is_ok_and(|descriptors| {
        descriptors.flatten().any(|descriptor| {
            std::fs::read_link(descriptor.path()).is_ok_and(|to| to == Path::new(&held))
        })
    })
}

/// Whether holding kitty's socket is taken alone where the kernel can't
/// name who made it listen: only in the daemon's tests' own build
/// (`kitty_holds` says why).
const HOLDING_ALONE_WITHOUT_PIDFDS: bool = cfg!(feature = "tests-on-kernels-without-pidfds");

/// Who made the socket listening at an abstract name listen, as the kernel
/// says of a connection to it.
#[derive(Clone, Copy, Debug)]
enum Maker {
    /// The live process with this pid.
    Made(u32),
    /// None the kernel can name, as one before 6.5 gives no pidfd, so
    /// kitty is refused but where `kitty_holds` says.
    Unasked,
    /// None: nothing listens, none is let in at once, or what the kernel
    /// said can't be read, so kitty is refused.
    Unknown,
}

/// The live process that made the socket listening at the abstract `name`
/// listen, as the kernel says of a connection to it (`Maker`). The kernel
/// goes on naming that process's pid after it has ended and its pid has
/// gone to another, so it's asked for as a pidfd, which names that one
/// process alone, and its pid is read from the kernel's own fdinfo of it,
/// where an ended one's is -1 (findings 38, 40, 44 and 45 on #6643). A
/// queue that's full lets none in at once, so a listener that never
/// accepts can't hold a type up. The connection is closed once it's
/// answered, before anything is sent.
fn made_listen(name: &[u8]) -> Maker {
    made_listen_by(name).unwrap_or(Maker::Unknown)
}

/// `made_listen`, where none is any doubt but the kernel's not knowing
/// the option.
fn made_listen_by(name: &[u8]) -> Option<Maker> {
    // SAFETY: socket only makes a descriptor, owned by `socket` below.
    let made = unsafe {
        libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_CLOEXEC | libc::SOCK_NONBLOCK,
            0,
        )
    };
    if made == -1 {
        return None;
    }
    // SAFETY: `made` is the socket just made, which nothing else owns.
    let socket = unsafe { OwnedFd::from_raw_fd(made) };
    let (at, length) = abstract_address(name)?;
    // SAFETY: connect reads `length` bytes of `at`, all within it.
    let connected = unsafe { libc::connect(socket.as_raw_fd(), (&raw const at).cast(), length) };
    if connected != 0 {
        return None;
    }
    let mut peer: libc::c_int = -1;
    let whole = std::mem::size_of::<libc::c_int>();
    let mut size = libc::socklen_t::try_from(whole).ok()?;
    // SAFETY: getsockopt writes at most `size` bytes into `peer`, its own
    // size, and says how many it wrote in `size`.
    let asked = unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERPIDFD,
            (&raw mut peer).cast(),
            &raw mut size,
        )
    };
    if asked != 0 {
        let unknown = std::io::Error::last_os_error().raw_os_error() == Some(libc::ENOPROTOOPT);
        return unknown.then_some(Maker::Unasked);
    }
    if usize::try_from(size).ok() != Some(whole) || peer < 0 {
        return None;
    }
    // SAFETY: `peer` is the pidfd the kernel just made, which nothing
    // else owns.
    let peer = unsafe { OwnedFd::from_raw_fd(peer) };
    // A pidfd whose fdinfo can't be read names no one, so kitty is
    // refused, as at every doubt here.
    let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{}", peer.as_raw_fd())).ok()?;
    // An ended listener's pid is said as -1, which no u32 reads as, and
    // one outside the daemon's pid namespace as 0.
    info.lines()
        .find_map(|line| line.strip_prefix("Pid:"))
        .and_then(|pid| pid.trim().parse::<u32>().ok())
        .filter(|pid| *pid != 0)
        .map(Maker::Made)
}

/// The socket address of the abstract `name`, and its length: a nul, then
/// the name, which nothing ends. None for a name too long for it.
fn abstract_address(name: &[u8]) -> Option<(libc::sockaddr_un, libc::socklen_t)> {
    let mut at = libc::sockaddr_un {
        sun_family: libc::sa_family_t::try_from(libc::AF_UNIX).ok()?,
        sun_path: [0; 108],
    };
    let path = at.sun_path.get_mut(1..=name.len())?;
    for (slot, byte) in path.iter_mut().zip(name) {
        *slot = libc::c_char::from_ne_bytes([*byte]);
    }
    let length = std::mem::offset_of!(libc::sockaddr_un, sun_path) + 1 + name.len();
    Some((at, libc::socklen_t::try_from(length).ok()?))
}

/// Whether kitty at `pid` itself made the socket listening at its abstract
/// `address` listen, and holds it still. An abstract name can be bound
/// first by any program of Joel's, as kitty's is foretold by its pid, or
/// be free since that kitty listens nowhere, and whoever answers kitten
/// there picks the window and what runs in it; none can listen at it while
/// kitty does (finding 23 on #6643). Holding the socket alone isn't
/// enough: a socket's inode is a 32-bit number the kernel gives again, so
/// a squatter making sockets could have its listener's equal one kitty
/// holds (findings 8 and 21 on #6643's round of 29 Nov). Only kitty can
/// have made its own socket listen. A kernel before 6.5 can't say who
/// did, so there typing is refused, as at any other doubt. The daemon's
/// tests alone, built with `tests-on-kernels-without-pidfds` on build
/// machines whose kernel may be older, take holding the socket alone
/// there, so the refusals past this one are still proven on them; a
/// machine's own build never takes it.
fn kitty_holds(pid: u32, address: &str) -> bool {
    let Some(name) = address.strip_prefix("unix:@") else {
        return false;
    };
    held_by(
        made_listen(name.as_bytes()),
        pid,
        HOLDING_ALONE_WITHOUT_PIDFDS,
        || listening(name.as_bytes()).is_some_and(|inode| holds(pid, inode)),
    )
}

/// `kitty_holds`'s judgement, apart from the kernel it asks: whether kitty
/// at `pid` holds its address, given who `made` the socket there listen,
/// whether holding it stands alone where the kernel can't say who did
/// (`alone`, as `HOLDING_ALONE_WITHOUT_PIDFDS`), and whether kitty holds
/// the socket listening there (`held`), asked only once the maker is
/// settled, so a refused maker costs no look at the socket table.
fn held_by(made: Maker, pid: u32, alone: bool, held: impl FnOnce() -> bool) -> bool {
    let made = match made {
        Maker::Made(by) => by == pid,
        Maker::Unasked => alone,
        Maker::Unknown => false,
    };
    made && held()
}

/// What kitty's `ls` says runs in the window that has its keys: each
/// foreground process's id and arguments, from its focused OS window's
/// active tab's active window. None where it names no such window.
#[must_use]
pub fn foreground(listed: &str) -> Option<Vec<(Option<u32>, Vec<String>)>> {
    let listed: Value = serde_json::from_str(listed).ok()?;
    let (_, window) = keyed(&listed)?;
    let processes = window.get("foreground_processes")?.as_array()?;
    Some(
        processes
            .iter()
            .map(|process| {
                let pid = process
                    .get("pid")
                    .and_then(Value::as_u64)
                    .and_then(|pid| u32::try_from(pid).ok());
                let words = process
                    .get("cmdline")
                    .and_then(Value::as_array)
                    .map(|words| {
                        words
                            .iter()
                            .filter_map(Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                (pid, words)
            })
            .collect(),
    )
}

/// The tab and the window in it that kitty's `ls` says have its keys:
/// its focused OS window's active tab, and that tab's active window.
fn keyed(listed: &Value) -> Option<(&Value, &Value)> {
    let flag = |of: &Value, name: &str| of.get(name).and_then(Value::as_bool) == Some(true);
    let os = listed
        .as_array()?
        .iter()
        .find(|os| flag(os, "is_focused"))?;
    let tab = os
        .get("tabs")?
        .as_array()?
        .iter()
        .find(|tab| flag(tab, "is_focused") || flag(tab, "is_active"))?;
    let window = tab
        .get("windows")?
        .as_array()?
        .iter()
        .find(|window| flag(window, "is_focused") || flag(window, "is_active"))?;
    Some((tab, window))
}

/// The window kitty's `ls` says has its keys, by kitty's own id, and
/// whether it stands alone: the only window in its group of the tab's.
/// An overlay shares its window's group, and one put behind still takes
/// the keys (kitty's `overlay_behind`), so any other window there counts.
/// None where kitty names no such window or no id for it.
#[must_use]
pub fn kitty_window(listed: &str) -> Option<(u64, bool)> {
    let listed: Value = serde_json::from_str(listed).ok()?;
    let (tab, window) = keyed(&listed)?;
    let id = window.get("id")?.as_u64()?;
    let alone = tab
        .get("groups")
        .and_then(Value::as_array)
        .is_some_and(|groups| {
            groups.iter().any(|group| {
                group
                    .get("windows")
                    .and_then(Value::as_array)
                    .is_some_and(|windows| windows.len() == 1 && windows[0].as_u64() == Some(id))
            })
        });
    Some((id, alone))
}

/// Why a kitty window is refused while another lies over it, or kitty
/// doesn't say none does.
pub const OVERLAID: &str = "another window may lie over that one in kitty";

/// A window a secret may be typed into: its app id, and kitty's own id
/// for the window in it with the keys, where it's a kitty's.
#[derive(Clone, Debug, PartialEq)]
pub struct Fit {
    pub app: String,
    pub kitty: Option<u64>,
}

/// What kitty listening at `address` says runs in its focused window,
/// asked through `kitty`, the program, within `KITTY_ANSWERS`.
fn kitty_says(kitty: &str, address: &str) -> Result<String, String> {
    let mut asked = Command::new(kitty)
        .args(["@", "--to", address, "ls"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|why| format!("kitty can't be asked what runs in it: {why}"))?;
    let mut out = asked.stdout.take();
    let reading = std::thread::spawn(move || {
        let mut said = String::new();
        if let Some(out) = out.as_mut() {
            let _ = out.read_to_string(&mut said);
        }
        said
    });
    let deadline = Instant::now() + KITTY_ANSWERS;
    loop {
        match asked.try_wait() {
            Ok(Some(ended)) if ended.success() => break,
            Ok(Some(_)) => return Err("kitty didn't say what runs in it".to_owned()),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(10));
            }
            _ => {
                let _ = asked.kill();
                let _ = asked.wait();
                return Err("kitty didn't say what runs in it in time".to_owned());
            }
        }
    }
    reading
        .join()
        .map_err(|_| "kitty didn't say what runs in it".to_owned())
}

/// Whether a secret may be typed into `window`, the one the launcher
/// opened over, as niri says it has the keys now: answers its app id, or
/// why not with the app id as far as it's known. `kitty_program` is the
/// program to ask a terminal with, none where none is named, which
/// refuses any terminal.
///
/// # Errors
///
/// Where another window has the keys, niri says not whose it is, the
/// program that opened it is gone, an agent reads it, or it's a terminal
/// that runs an agent, a multiplexer, or can't say what it runs, a kitty
/// listening where another could answer, or a kitty window another may
/// lie over, or a kitty that doesn't itself listen at its address.
pub fn fit(niri: &Path, window: u64, kitty_program: Option<&str>) -> Result<Fit, (String, String)> {
    let unknown = |why: String| (String::new(), why);
    let Some(focused) = focused_now(niri).map_err(unknown)? else {
        return Err(unknown(NOWHERE.to_owned()));
    };
    let app = focused.app_id;
    let from = kitty_program.and_then(kittys_package);
    let refused = |why: &str| Err((app.clone(), why.to_owned()));
    let fits = || {
        Ok(Fit {
            app: app.clone(),
            kitty: None,
        })
    };
    if focused.id != window {
        return refused(MOVED);
    }
    let Some(pid) = focused.pid else {
        return refused("niri didn't say whose window it is");
    };
    if !runs(pid) {
        return refused(GONE);
    }
    let name = program(pid);
    if x11s(&name) {
        return refused("that window is X11's, where any X program can read its keys");
    }
    if session_above(pid).is_some() {
        return refused("an agent reads that window");
    }
    let Some(kitty_program) = kitty_program else {
        if KITTIES.contains(&name.as_str()) {
            return refused("kitty can't be asked what runs in it");
        }
        return below(pid).map_or_else(fits, refused);
    };
    if !kitty(pid, from) {
        if KITTIES.contains(&name.as_str()) {
            return refused("that kitty isn't the one kitten asks");
        }
        return below(pid).map_or_else(fits, refused);
    }
    let address = listens_on(&arguments(pid), pid);
    if !kittys_alone(&address) {
        return refused(OPENLY);
    }
    if !kitty_holds(pid, &address) {
        return refused(UNHELD);
    }
    let said = match kitty_says(kitty_program, &address) {
        Ok(said) => said,
        Err(why) => return refused(&why),
    };
    let Some(running) = foreground(&said) else {
        return refused("kitty didn't say what runs in its window");
    };
    let Some((kitty_window, alone)) = kitty_window(&said) else {
        return refused("kitty didn't say which of its windows has the keys");
    };
    if !alone {
        return refused(OVERLAID);
    }
    // What kitty says runs there must be kitty's own, each by its id, or
    // whatever answered as kitty could name anything.
    if running.is_empty()
        || running
            .iter()
            .any(|(process, _)| process.is_none_or(|process| !descends(process, pid)))
    {
        return refused("kitty named nothing of its own running in its window");
    }
    let named = |pid: &Option<u32>| pid.map(program).unwrap_or_default();
    if running
        .iter()
        .any(|(pid, words)| multiplexes(&named(pid), words))
    {
        return refused("kitty can't see past the multiplexer in that terminal");
    }
    let session = running.iter().any(|(pid, words)| {
        a_sessions(&named(pid), words) || pid.and_then(session_above).is_some()
    });
    if session {
        return refused("an agent runs in that terminal");
    }
    match running
        .iter()
        .find_map(|(process, _)| process.and_then(below))
    {
        Some(UNSEEN) => refused("kitty can't see past the multiplexer in that terminal"),
        Some(UNREAD) => refused(UNREAD),
        Some(_) => refused("an agent runs in that terminal"),
        None => Ok(Fit {
            app: app.clone(),
            kitty: Some(kitty_window),
        }),
    }
}

/// One journal line for one type, as journald's native socket takes it:
/// the entry's title, the window's app id and how it ended, never the
/// secret. Each value is made one line, since a newline would start
/// another field.
#[must_use]
pub fn journal_line(title: &str, app: &str, outcome: &str, why: &str) -> String {
    let plain = |value: &str| value.replace(|c: char| c.is_control(), " ");
    let (title, app, why) = (plain(title), plain(app), plain(why));
    // A type refused before any window was read has no app to name.
    let into = if app.is_empty() {
        String::new()
    } else {
        format!(" into {app}")
    };
    let message = if why.is_empty() {
        format!("{outcome} {title:?}{into}")
    } else {
        format!("{outcome} {title:?}{into}: {why}")
    };
    [
        ("SYSLOG_IDENTIFIER", "passwords".to_owned()),
        (
            "PRIORITY",
            if why.is_empty() { "6" } else { "5" }.to_owned(),
        ),
        ("MESSAGE", message),
        ("PASSWORDS_TYPED_TITLE", title),
        ("PASSWORDS_TYPED_APP_ID", app),
        ("PASSWORDS_TYPED", outcome.to_owned()),
    ]
    .iter()
    .fold(String::new(), |mut said, (field, value)| {
        use std::fmt::Write as _;
        let _ = writeln!(said, "{field}={value}");
        said
    })
}

/// What standard error is told a type's line said, where the journal
/// didn't take it: how it ended, where and why, with the entry's
/// title by its length alone. The journal keeps a title in a field
/// of its own; standard error is a pipe the shell reads and says
/// again as a warning of its own, where what he keeps a password for
/// has no place.
fn aside_words(title: &str, app: &str, outcome: &str, why: &str) -> String {
    let mut said = format!("{outcome} an entry with a title of {} bytes", title.len());
    if !app.is_empty() {
        said.push_str(" into ");
        said.push_str(app);
    }
    if !why.is_empty() {
        said.push_str(": ");
        said.push_str(why);
    }
    said
}

/// Tells the journal at `journal` one line of a type, and standard
/// error where the journal didn't take it, in this daemon's name,
/// so a type the journal lost is seen rather than silent. It waits
/// on neither: a type is told with the lock of the one type at a
/// time held, and a line that waited held every later type off.
pub fn tell(journal: &std::path::Path, title: &str, app: &str, outcome: &str, why: &str) {
    let line = journal_line(title, app, outcome, why);
    let aside = secret_asks::aside::standard_error();
    match secret_asks::told::send(journal, &line) {
        Ok(()) => aside.owed(journal),
        Err(lost) => aside.say(&secret_asks::told::lost(
            "passwords",
            &aside_words(title, app, outcome, why),
            "",
            &lost.to_string(),
        )),
    }
}

#[cfg(test)]
#[path = "typing_tests.rs"]
mod tests;
