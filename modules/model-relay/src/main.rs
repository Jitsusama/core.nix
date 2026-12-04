//! `model-relay` answers pi's model requests on a socket and carries them
//! to their one origin over a few long-lived HTTP/2 connections
//! (src/lib.rs says why).
//!
//! systemd hands it its listening socket (`LISTEN_FDS`), and beside it
//! the lend's, named `lend`, and the one it's asked to hand over on,
//! named `control`, when there are those; `--socket`, `--lend-socket` and
//! `--control-socket` bind them itself, as the tests do. It takes the
//! shape every command of ours does (docs/commands.md): its help, usage
//! that says what to try, and failures with named exits.
//!
//! A switch reloads it rather than restarting it, and the reload runs the
//! new build as `model-relay --hand-over CONTROL` with the flags it's to
//! serve with. That asks the running relay, on its control socket, to
//! start this build in its place: it starts it with its own sockets left
//! open across the exec and named in `--taken-over`, waits for it to say
//! it listens, tells systemd the new one is the service's main process
//! now, and leaves as src/lib.rs says. Should the new build not say so
//! within `READY_WITHIN`, it's stopped, the running relay carries on, and
//! the reload passes saying why, so a build that can't serve never takes
//! pi's socket from one that can. A relay that can't be asked, as one
//! started before it could hand over, keeps its build too, and the reload
//! passes saying so, since a failed reload fails the switch. Only a reload
//! not started by its absolute path fails.
//! Only an ask from the very process systemd runs the unit's reload as is
//! taken, as `--systemctl` says it for the unit `--unit` names.
//!
//! Long because telling handed sockets apart, the hand-over's two sides
//! and their tests each need the others close: the sockets a hand-over
//! leaves open are those systemd handed, named the same way.

use std::io::{BufRead, Read, Write};
use std::os::fd::{FromRawFd, RawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, PermissionsExt};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::{ExitCode, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::Duration;

use model_relay::{
    CONNECT_WITHIN, Clocks, DRAINS_WITHIN, HANDED_OVER_ANSWERS_WITHIN, HELD_AT_MOST, IDLE_EXIT,
    Origin, PING_EVERY, Plain, Relay, Roots, SentCount, Stay,
};
use terminal_kit::{Exit, Failure, Help, flags};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::signal::unix::SignalKind;

/// The named flags it reads, every one taking a value.
const FLAGS: [&str; 18] = [
    "--origin",
    "--socket",
    "--connections",
    "--roots",
    "--connect-within",
    "--idle-exit",
    "--drain-within",
    "--lend-socket",
    "--control-socket",
    "--hand-over",
    "--taken-over",
    "--systemctl",
    "--unit",
    "--coding",
    "--told-coding",
    "--ping-every",
    "--line",
    "--hold-at-most",
];

/// Where `--hand-over` sits in `FLAGS`.
const HAND_OVER: usize = 9;
/// Where `--taken-over` sits in `FLAGS`.
const TAKEN_OVER: usize = 10;
/// Where `--systemctl` sits in `FLAGS`.
const SYSTEMCTL: usize = 11;
/// Where `--unit` sits in `FLAGS`.
const UNIT: usize = 12;
/// Where `--coding` sits in `FLAGS`.
const CODING: usize = 13;
/// Where `--told-coding` sits in `FLAGS`.
const TOLD_CODING: usize = 14;
/// Where `--ping-every` sits in `FLAGS`.
const PING_EVERY_FLAG: usize = 15;
/// Where `--line` sits in `FLAGS`.
const LINE: usize = 16;
/// Where `--hold-at-most` sits in `FLAGS`.
const HOLD_AT_MOST: usize = 17;

/// The name systemd gives the lend's socket (`FileDescriptorName`).
const LEND: &str = "lend";
/// The name systemd gives the socket it's asked to hand over on.
const CONTROL: &str = "control";
/// The name pi's socket goes by in `--taken-over`.
const AGENTS: &str = "agents";

/// How long a build started to take over has to say it listens. A relay
/// starts in well under a second; one taking longer is wedged.
const READY_WITHIN: Duration = Duration::from_secs(30);
/// What a build started to take over says on its stdout once it listens.
const READY: &str = "listening";
/// What a relay says on its control socket once it has a hand-over's ask.
const ASKED: &str = "asked";
/// What an answer opens with where the relay couldn't tell whether its
/// asker was the reload, so the reload keeps the build it runs.
const KEPT: &str = "kept: ";
/// How long a hand-over's ask may take to arrive whole.
const ASKED_WITHIN: Duration = Duration::from_secs(5);
/// How long systemctl may take to name the process running the unit's
/// reload: well inside `ASKED_WITHIN`, which the asker waits for `ASKED`
/// in all, so a slow answer is a kept build, said as one, not a refusal.
const SHOWN_WITHIN: Duration = Duration::from_secs(2);
/// The most a hand-over's ask, or its answer, may hold: a path and a few
/// flags.
const ASK_AT_MOST: u64 = 64 * 1024;

/// How many connections it keeps to the origin unless told.
const CONNECTIONS: usize = 4;
/// The most it may be told to keep: still a handful beside the separate
/// sessions' own connections it replaces. Each slot retires its connection
/// for a reset at most once a minute, so a run of resets retires no more
/// than this many a minute, though each retired one stays open while its
/// answers stream. More than the default carries more at once over a lossy
/// path: on 26 November bodies sharing four connections took 7 to 9 s, and
/// ten took 3 to 4 s. Nothing past ten was measured.
const MOST_CONNECTIONS: usize = 16;

/// The first descriptor systemd hands a service it starts for a socket.
const LISTEN_FDS_START: i32 = 3;

/// How long it waits, its counts said, on a name lookup of the origin
/// still running before it leaves anyway. Nothing can cut a lookup, and
/// one waiting on a resolver gone quiet can take tens of seconds, which a
/// relay leaving within its stop timeout hasn't got.
const LOOKUPS_GIVEN: Duration = Duration::from_millis(500);

/// What it says of itself, set as help and read by the check.
fn help() -> Help {
    let connecting = Help::new(
        "model-relay",
        "carries pi's model requests to their origin over a few shared connections",
    )
    .example(
        "model-relay --origin https://models.example --socket relay.sock",
        "answer relay.sock, forwarding to models.example",
    )
    .option("--origin URL", "the one https origin it forwards to")
    .option(
        "--socket PATH",
        "the socket to answer, if systemd hands it none",
    )
    .option(
        "--connections N",
        &format!(
            "how many connections to the origin it keeps, {CONNECTIONS} if not told, at most \
             {MOST_CONNECTIONS}"
        ),
    )
    .option(
        "--lend-socket PATH",
        "a socket for a client that can't go direct, if systemd hands it none",
    )
    .option(
        "--control-socket PATH",
        "a socket to be asked to hand over on, if systemd hands it none",
    )
    .option(
        "--hand-over CONTROL",
        "ask the relay answering CONTROL to hand over to this build, with these flags",
    )
    .option(
        "--taken-over agents=FD,...",
        "serve the sockets a relay handing over left open at these descriptors",
    )
    .option(
        "--systemctl PATH",
        "take a hand-over only from the reload this systemctl names, else none",
    )
    .option(
        "--unit NAME",
        "the unit whose reload alone may ask, with --systemctl",
    )
    .option(
        "--coding on|off",
        "code plain JSON bodies with zstd, or send each as it came; on if not told, and \
         SIGUSR1 turns it off and SIGUSR2 on while it serves",
    )
    .option(
        "--told-coding on|off",
        "what the relay handing over was told to code as it served, over --coding",
    )
    .option(
        "--roots FILE",
        "trust only the roots in this PEM file, not the public ones",
    )
    .option(
        "--connect-within SECONDS",
        &format!(
            "how long a connection to the origin may take to open, {} if not told",
            CONNECT_WITHIN.as_secs()
        ),
    )
    .option(
        "--idle-exit SECONDS",
        &format!(
            "leave once asked nothing this long, {} if not told, never at 0",
            IDLE_EXIT.as_secs()
        ),
    )
    .option(
        "--drain-within SECONDS",
        &format!(
            "once stopped, wait on the answers it holds this long, then cut them, {} if not told",
            DRAINS_WITHIN.as_secs()
        ),
    )
    .option(
        "--ping-every SECONDS",
        &format!(
            "ping each connection this often, giving it up when a ping waits twice as long, {} \
             if not told",
            PING_EVERY.as_secs()
        ),
    );
    pacing(connecting).exit(
        Exit::Failed,
        "it couldn't listen or hear its stop, its roots couldn't be read, or a hand-over \
         wasn't started by its absolute path",
    )
}

/// What its help says of pacing requests nobody waits on, a part of `help`.
fn pacing(help: Help) -> Help {
    help.option(
        "--line card|FILE",
        "while the machine sends near the line's limit, by the default route's card or the \
         count of bytes FILE holds, pace requests nobody waits on; never if not told",
    )
    .option(
        "--hold-at-most SECONDS",
        &format!(
            "while it paces them, hold none of those requests longer than this, {} if not told",
            HELD_AT_MOST.as_secs()
        ),
    )
}

/// The value each named flag was given, in `FLAGS`' order, or a usage
/// failure for a flag it doesn't read or one left without a value.
fn named(args: &[String]) -> Result<Vec<Option<String>>, Failure> {
    let mut given = vec![None; FLAGS.len()];
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let Some(at) = FLAGS.iter().position(|name| name == arg) else {
            return Err(flags::unknown("flag", arg, &FLAGS));
        };
        let value = args.next().ok_or_else(|| {
            Failure::new(Exit::Usage, format!("{arg} needs a value")).try_this("model-relay --help")
        })?;
        given[at] = Some(value.clone());
    }
    Ok(given)
}

/// The sockets it answers: pi's, the lend's when there's one, and the one
/// it's asked to hand over on when there's that.
struct Handed {
    agents: std::os::unix::net::UnixListener,
    lend: Option<std::os::unix::net::UnixListener>,
    control: Option<std::os::unix::net::UnixListener>,
}

/// Which of `Handed`'s sockets each descriptor is, by its name, pi's named
/// anything else or nothing, or why the names don't say one pi's and at
/// most one of each other.
fn sorted<'a>(named: impl Iterator<Item = (&'a str, RawFd)>) -> Result<[Option<RawFd>; 3], String> {
    let mut sorted = [None; 3];
    for (name, fd) in named {
        let (at, whose) = match name {
            LEND => (1, "the lend's"),
            CONTROL => (2, "the one it's asked to hand over on"),
            _ => (0, "pi's"),
        };
        if sorted[at].replace(fd).is_some() {
            return Err(format!("two of them are {whose}"));
        }
    }
    if sorted[0].is_none() {
        return Err(format!(
            "none of them is pi's, which is named neither {LEND} nor {CONTROL}"
        ));
    }
    Ok(sorted)
}

/// Tells the `count` descriptors systemd handed apart by their `names`
/// (`LISTEN_FDNAMES`), or says why it can't.
fn places(count: &str, names: &str) -> Result<[Option<RawFd>; 3], String> {
    let count: i32 = count
        .parse()
        .ok()
        .filter(|count| (1..=3).contains(count))
        .ok_or_else(|| {
            format!("systemd handed it {count} sockets, where it answers one to three")
        })?;
    let mut given = names.split(':');
    sorted(
        (LISTEN_FDS_START..LISTEN_FDS_START + count)
            .map(|fd| (given.next().unwrap_or_default(), fd)),
    )
    .map_err(|why| format!("of the {count} sockets systemd handed it, named {names:?}, {why}"))
}

/// The listeners at `fds`, as `sorted` found them.
///
/// # Safety
///
/// Each descriptor must be open and listening, this process's alone, and
/// taken by nothing else here.
unsafe fn listeners(fds: [Option<RawFd>; 3]) -> Option<Handed> {
    let at = |fd: Option<RawFd>| {
        fd.map(|fd| {
            // SAFETY: the caller's promise.
            unsafe { std::os::unix::net::UnixListener::from_raw_fd(fd) }
        })
    };
    let [agents, lend, control] = fds;
    Some(Handed {
        agents: at(agents)?,
        lend: at(lend),
        control: at(control),
    })
}

/// The sockets systemd handed it, when it was started for one to three,
/// or why those it handed can't be told apart.
fn handed() -> Result<Option<Handed>, Failure> {
    let ours = std::env::var("LISTEN_PID").is_ok_and(|pid| pid == std::process::id().to_string());
    let Some(count) = std::env::var("LISTEN_FDS").ok().filter(|_| ours) else {
        return Ok(None);
    };
    let names = std::env::var("LISTEN_FDNAMES").unwrap_or_default();
    let fds = places(&count, &names).map_err(|why| {
        Failure::new(
            Exit::Failed,
            "it couldn't tell the sockets systemd handed it apart",
        )
        .because(why)
        .try_this(format!(
            "name the lend's socket {LEND} and the hand-over's {CONTROL} with \
             FileDescriptorName, and pi's anything else or nothing"
        ))
    })?;
    // SAFETY: systemd passed these descriptors, open and listening, for
    // this process alone (LISTEN_PID), and nothing else here takes them.
    Ok(unsafe { listeners(fds) })
}

/// The sockets a relay handing over left open across its exec, as
/// `--taken-over` names them, such as `agents=3,lend=4,control=5`, set to
/// close on this build's own execs again.
fn taken(over: &str) -> Result<Handed, Failure> {
    let unread = || {
        Failure::new(Exit::Usage, "--taken-over names no sockets it can take")
            .try_this("--taken-over agents=3,lend=4,control=5")
    };
    let mut named = Vec::new();
    for pair in over.split(',') {
        let (name, fd) = pair.split_once('=').ok_or_else(unread)?;
        let fd: RawFd = fd.parse().map_err(|_| unread())?;
        // Below 3 are its stdin, stdout and stderr, never a socket.
        if fd < 3 || ![AGENTS, LEND, CONTROL].contains(&name) {
            return Err(unread());
        }
        named.push((name, fd));
    }
    let fds = sorted(named.into_iter()).map_err(|_| unread())?;
    // SAFETY: the relay handing over left these open and listening across
    // its exec for this process alone, named as `--taken-over` says, and
    // nothing else here takes them.
    unsafe { listeners(fds) }.ok_or_else(unread)
}

/// Binds `path` itself, answering only the account that runs it. The
/// socket is made inside a folder of its own that only the account can
/// enter, kept to the account there, and only then linked at `path`, so
/// there's no moment it's open to anyone a loose umask would let in.
///
/// Something at `path` that isn't a socket is left be, and so is a socket
/// a relay answers. One nothing answers, left by a relay that's gone, is
/// taken. A link, unlike a move, fails on finding something there, so two
/// relays starting together can't both take it.
fn bound(path: &Path) -> Result<std::os::unix::net::UnixListener, Failure> {
    let cannot_listen = |why: std::io::Error| {
        Failure::new(Exit::Failed, "it couldn't listen")
            .because(why.to_string())
            .try_this(format!(
                "check that {}'s folder is there and writable",
                path.display()
            ))
    };
    let taken = |why: String| Failure::new(Exit::Failed, "it couldn't listen").because(why);
    match std::fs::symlink_metadata(path) {
        Ok(there) if !there.file_type().is_socket() => {
            return Err(taken(format!(
                "{} is there already, and isn't a socket",
                path.display()
            )));
        }
        Ok(_) if std::os::unix::net::UnixStream::connect(path).is_ok() => {
            return Err(taken(format!(
                "another relay already answers {}",
                path.display()
            )));
        }
        Ok(_) => std::fs::remove_file(path).map_err(cannot_listen)?,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => {}
        Err(why) => return Err(cannot_listen(why)),
    }
    let folder = path.parent().unwrap_or_else(|| Path::new("."));
    let unguessable = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos();
    let private = folder.join(format!(".model-relay-{}-{unguessable}", std::process::id()));
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&private)
        .map_err(cannot_listen)?;
    let made = private.join("socket");
    let listened = std::os::unix::net::UnixListener::bind(&made)
        .and_then(|listener| {
            std::fs::set_permissions(&made, std::fs::Permissions::from_mode(0o600))?;
            std::fs::hard_link(&made, path)?;
            Ok(listener)
        })
        .map_err(|why| {
            if why.kind() == std::io::ErrorKind::AlreadyExists {
                taken(format!("another relay took {} just now", path.display()))
            } else {
                cannot_listen(why)
            }
        });
    // The folder held the socket only on its way to `path`, which links it
    // now if the link was made; neither is anything to keep, and one that
    // can't be removed is the account's own to remove.
    let _ = std::fs::remove_file(&made);
    let _ = std::fs::remove_dir(&private);
    listened
}

/// What a socket that can't be listened on fails as.
fn unlistened(why: &std::io::Error) -> Failure {
    Failure::new(Exit::Failed, "it couldn't listen").because(why.to_string())
}

/// Where its sockets come from, as its flags say.
struct Sockets<'a> {
    socket: Option<&'a str>,
    lend: Option<&'a str>,
    control: Option<&'a str>,
    taken_over: Option<&'a str>,
}

/// The sockets a relay handing over left it, or else those systemd handed
/// it, or else those it binds as `sockets` say, ready to be answered
/// without blocking.
fn listening(sockets: &Sockets<'_>) -> Result<Handed, Failure> {
    let bind = |path: Option<&str>| path.map(|path| bound(Path::new(path))).transpose();
    let handed = match (sockets.taken_over, handed()?, sockets.socket) {
        (Some(over), _, _) => taken(over)?,
        (None, Some(handed), _) => handed,
        (None, None, Some(path)) => Handed {
            agents: bound(Path::new(path))?,
            lend: bind(sockets.lend)?,
            control: bind(sockets.control)?,
        },
        (None, None, None) => {
            return Err(Failure::new(
                Exit::Usage,
                "systemd handed it no socket, and it was given none",
            )
            .try_this("model-relay --origin URL --socket PATH"));
        }
    };
    for listener in [
        Some(&handed.agents),
        handed.lend.as_ref(),
        handed.control.as_ref(),
    ]
    .into_iter()
    .flatten()
    {
        // Those systemd hands and those a hand-over leaves come open across
        // execs, so a build it hands over to would hold each a second time,
        // unnamed, beside the copies `--taken-over` names.
        let socket = socket2::SockRef::from(listener);
        socket
            .set_nonblocking(true)
            .and_then(|()| socket.set_cloexec(true))
            .map_err(|why| unlistened(&why))?;
    }
    Ok(handed)
}

/// Asks the relay answering `control` to hand over to this build, to serve
/// with its own flags but `--hand-over`, and says what it answered.
fn hand_over(control: &str) -> Result<(), Failure> {
    let refused =
        |why: String| Failure::new(Exit::Failed, "the relay didn't hand over").because(why);
    // The build is named as this process was started, as systemd starts a
    // reload by its unit's absolute path: the relay reads it back from the
    // reload's own command line, which it may read across the user namespace
    // each of the unit's processes runs in, where the link to its program
    // is refused.
    // Its words are taken as it was given them, not as the command's kit
    // left them, so they're the very words the relay reads back.
    let words: Vec<_> = std::env::args_os().collect();
    let exe = Path::new(
        words
            .first()
            .map_or(std::ffi::OsStr::new(""), |exe| exe.as_os_str()),
    );
    if !exe.is_absolute() {
        return Err(refused(format!(
            "this build was started as {}, not by its absolute path, as systemd starts it",
            exe.display()
        )));
    }
    let ask = ask_of(words.iter().map(|word| word.as_bytes()));
    // Nothing answers where the control socket isn't listened on yet, as on
    // the first switch to a build that hands over, while the relay may well
    // be running, so it's left on the build it runs, as `kept` says.
    let stream = match std::os::unix::net::UnixStream::connect(control) {
        Ok(stream) => stream,
        Err(why) => {
            kept(&format!("nothing answers {control}: {why}"));
            return Ok(());
        }
    };
    // A relay that can hand over says it has the ask at once; systemd holds
    // the control socket even for one started before it could, which never
    // takes the ask, so only that word tells the two apart in good time.
    let mut heard = std::io::BufReader::new(&stream);
    let mut first = String::new();
    if let Err(why) = stream
        .set_read_timeout(Some(ASKED_WITHIN))
        .and_then(|()| (&stream).write_all(&ask))
        .and_then(|()| stream.shutdown(std::net::Shutdown::Write))
        .and_then(|()| (&mut heard).take(ASK_AT_MOST).read_line(&mut first))
    {
        kept(&format!(
            "nothing took the ask on {control} within {} s, as a relay started before it \
             could hand over takes none: {why}",
            ASKED_WITHIN.as_secs()
        ));
        return Ok(());
    }
    let answer = if first.trim() == ASKED {
        let mut answer = String::new();
        if let Err(why) = stream
            .set_read_timeout(Some(READY_WITHIN + ASKED_WITHIN))
            .and_then(|()| (&mut heard).take(ASK_AT_MOST).read_to_string(&mut answer))
        {
            kept(&format!("the relay at {control} didn't answer: {why}"));
            return Ok(());
        }
        answer
    } else {
        first
    };
    // Started nothing, as it couldn't tell this was the reload: the build
    // it runs is kept, as where nothing answers.
    if let Some(why) = answer.trim().strip_prefix(KEPT.trim_end()) {
        kept(why.trim_start());
        return Ok(());
    }
    match answer.trim().strip_prefix("taken by ") {
        Some(pid) => {
            eprintln!("model-relay: handed over to this build, running as {pid}");
            Ok(())
        }
        // Taken and then left unanswered: the relay left as it took the
        // ask, as one does that has sat idle, and its sockets start this
        // build when next asked, so nothing is wrong.
        None if answer.trim().is_empty() => {
            eprintln!(
                "model-relay: the relay at {control} left before it answered, as an idle one \
                 does, so its sockets start this build when next asked"
            );
            Ok(())
        }
        // Anything else leaves the relay serving on the build it runs, as
        // where this build couldn't start under it or the relay is
        // stopping, so the reload passes and says so rather than failing
        // the switch and every one after it.
        // A restart would start this very build, so it's told to find why
        // first rather than to restart.
        None => {
            eprintln!(
                "model-relay: the relay at {control} didn't take this build: {}; the relay \
                 keeps the build it runs, and a restart would run this one in its place, so \
                 find why it was refused before restarting it",
                answer.trim()
            );
            Ok(())
        }
    }
}

/// Says the relay keeps the build it runs, since `why` it couldn't be asked
/// to hand over, and how to bring this one in. The reload passes all the
/// same: a failed one fails the whole switch, and a machine that goes back
/// on a failed switch would go back on every one after, never taking this
/// build, where the relay left on its old build is only what it was before
/// it could hand over.
fn kept(why: &str) {
    eprintln!(
        "model-relay: {why}; the relay keeps the build it runs, so restart it to run this one: \
         systemctl --user restart model-relay-agents"
    );
}

/// Tells systemd `state` as `sd_notify` does, when it was started to listen
/// for that, or says why it couldn't.
fn notify(state: &str) -> Result<(), String> {
    let Some(path) = std::env::var_os("NOTIFY_SOCKET") else {
        // Started by systemd with no way to tell it its new main process,
        // it would take the new build down with it as it left.
        return match std::env::var_os("INVOCATION_ID") {
            Some(_) => Err(
                "systemd can't be told its new main process: NOTIFY_SOCKET is unset, \
                            so the unit needs NotifyAccess"
                    .to_owned(),
            ),
            None => Ok(()),
        };
    };
    let socket = std::os::unix::net::UnixDatagram::unbound()
        .map_err(|why| format!("systemd's notify socket couldn't be reached: {why}"))?;
    socket
        .send_to(state.as_bytes(), &path)
        .map(|_| ())
        .map_err(|why| {
            format!(
                "systemd couldn't be told {state} at {}: {why}",
                Path::new(&path).display()
            )
        })
}

/// The sockets a hand-over leaves open across the exec, by the names
/// `--taken-over` gives them.
struct Shared {
    named: Vec<(&'static str, std::os::unix::net::UnixListener)>,
}

impl Shared {
    /// Copies of `handed`'s sockets, kept to give a build taking over.
    fn of(handed: &Handed) -> std::io::Result<Shared> {
        let mut named = vec![(AGENTS, handed.agents.try_clone()?)];
        if let Some(lend) = &handed.lend {
            named.push((LEND, lend.try_clone()?));
        }
        if let Some(control) = &handed.control {
            named.push((CONTROL, control.try_clone()?));
        }
        Ok(Shared { named })
    }

    /// Whether each is left open across an exec, as `open` says.
    fn across_exec(&self, open: bool) -> std::io::Result<()> {
        for (_, listener) in &self.named {
            socket2::SockRef::from(listener).set_cloexec(!open)?;
        }
        Ok(())
    }

    /// What `--taken-over` names them as.
    fn taken_over(&self) -> String {
        let named: Vec<String> = self
            .named
            .iter()
            .map(|(name, listener)| format!("{name}={}", listener.as_raw_fd()))
            .collect();
        named.join(",")
    }
}

/// Starts the build `ask` names to take over `shared`, and once it says
/// it listens, makes it systemd's main process, giving back its pid; or
/// stops it and says why.
async fn take_over(
    ask: &[u8],
    shared: &Shared,
    stopping: &AtomicBool,
    coding: &Coding,
) -> Result<u32, String> {
    let mut parts = ask.split(|&byte| byte == 0);
    let exe = std::ffi::OsStr::from_bytes(parts.next().unwrap_or_default());
    if !Path::new(exe).is_absolute() {
        return Err("a hand-over names its build by its whole path".to_owned());
    }
    let args: Vec<&std::ffi::OsStr> = parts.map(std::ffi::OsStr::from_bytes).collect();
    shared
        .across_exec(true)
        .map_err(|why| format!("its sockets couldn't be left open for the new build: {why}"))?;
    let told = coding.told_to(&args);
    let started = std::process::Command::new(exe)
        .args(&args)
        .args(told.iter().flatten())
        .arg(FLAGS[TAKEN_OVER])
        .arg(shared.taken_over())
        .env_remove("LISTEN_PID")
        .env_remove("LISTEN_FDS")
        .env_remove("LISTEN_FDNAMES")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn();
    // Open across this build's later execs, they'd reach whatever else it
    // started; it starts nothing else, but holds them closed all the same.
    let closed = shared.across_exec(false);
    let mut started =
        started.map_err(|why| format!("{} couldn't start: {why}", Path::new(exe).display()))?;
    let pid = started.id();
    let stdout = started.stdout.take();
    let mut child = Starting(Some(started));
    closed.map_err(|why| format!("its sockets couldn't be closed across execs again: {why}"))?;
    let heard = tokio::task::spawn_blocking(move || {
        let mut line = String::new();
        if let Some(stdout) = stdout {
            let _ = std::io::BufReader::new(stdout).read_line(&mut line);
        }
        line
    });
    let ready = match tokio::time::timeout(READY_WITHIN, heard).await {
        Ok(Ok(line)) if line.trim() == READY => Ok(()),
        Ok(Ok(line)) if line.is_empty() => Err(format!(
            "the new build left before it listened: {}",
            child.ended()
        )),
        Ok(Ok(line)) => Err(format!(
            "the new build said {:?}, not that it listens",
            line.trim()
        )),
        Ok(Err(why)) => Err(format!("the new build couldn't be heard: {why}")),
        Err(_) => Err(format!(
            "the new build didn't say it listens within {} s",
            READY_WITHIN.as_secs()
        )),
    };
    // Stopped while the new build started, it may start nothing that
    // outlasts it, as `answer_hand_overs` says.
    let made_main = ready
        .and_then(|()| {
            if stopping.load(Ordering::SeqCst) {
                Err("this relay was stopped as the new build started".to_owned())
            } else {
                Ok(())
            }
        })
        .and_then(|()| notify(&format!("MAINPID={pid}")));
    if let Err(why) = made_main {
        child.ended();
        return Err(why);
    }
    child.made_main();
    // systemd signals this build until it has read the new build's
    // MAINPID, which it does in its own time, so from here each telling
    // this build hears is passed on as it's heard, while it drains; and
    // one heard while the new build started, which it may have missed,
    // is passed on now. The store comes first, so a telling heard
    // between the two is passed on by one or both, and twice is the same.
    coding.handed_to(&args, pid);
    if let Some(plain) = coding.behind(&args, told.is_some()) {
        pass_on(pid, plain);
    }
    Ok(pid)
}

/// A new build not yet made the main process. It's stopped if its
/// hand-over ends half done, as when the relay's runtime ends under it,
/// since a child std starts outlives its handle.
struct Starting(Option<std::process::Child>);

impl Starting {
    /// Stops it, if it still runs, and says how it ended. It's killed
    /// before it's waited on, since one that has closed its output may
    /// still run, and a wait on it would hold the relay's one thread.
    fn ended(&mut self) -> String {
        self.0.take().map_or_else(String::new, |mut child| {
            let _ = child.kill();
            child
                .wait()
                .map_or_else(|why| why.to_string(), |status| status.to_string())
        })
    }

    /// Leaves it running, as systemd's main process now.
    fn made_main(mut self) {
        self.0.take();
    }
}

impl Drop for Starting {
    fn drop(&mut self) {
        self.ended();
    }
}

/// Answers asks to hand over on `control` until one is taken, then says so
/// on `handed_over`. One that comes once it's `stopping` is refused, as a
/// relay that's stopped may not start another, and so is one from any
/// process but the reload `systemctl` names.
async fn answer_hand_overs(
    control: tokio::net::UnixListener,
    shared: Shared,
    stopping: Arc<AtomicBool>,
    stay: Stay,
    handed_over: tokio::sync::oneshot::Sender<()>,
    its_reload: Option<ItsReload>,
    coding: Coding,
) {
    loop {
        let mut stream = match control.accept().await {
            Ok((stream, _)) => stream,
            Err(why) => {
                eprintln!("model-relay: couldn't take a hand-over's ask: {why}");
                tokio::time::sleep(ASKED_WITHIN).await;
                continue;
            }
        };
        let mut ask = Vec::new();
        let read = tokio::time::timeout(
            ASKED_WITHIN,
            (&mut stream).take(ASK_AT_MOST).read_to_end(&mut ask),
        )
        .await;
        // Only an ask is worth asking systemd about, not a look.
        let asker = if matches!(read, Ok(Ok(length)) if length > 0) {
            asked_by_its_reload(&stream, &ask, its_reload.as_ref()).await
        } else {
            Ok(())
        };
        let taken = match (read, asker) {
            // Asked nothing, as by a look at whether it listens.
            (Ok(Ok(0)), _) => continue,
            (Ok(Ok(_)), _) if stopping.load(Ordering::SeqCst) => {
                Err("this relay is stopping, so it hands over to nothing".to_owned())
            }
            (Ok(Ok(_)), Err(why)) => Err(why),
            (Ok(Ok(_)), Ok(())) => {
                // Its asker waits only `ASKED_WITHIN` for this, and one
                // that has hung up was told to restart the relay, so
                // nothing is started for it.
                if stream
                    .write_all(format!("{ASKED}\n").as_bytes())
                    .await
                    .is_err()
                {
                    eprintln!(
                        "model-relay: a hand-over's asker left before it heard its ask was \
                         taken, so nothing was started"
                    );
                    continue;
                }
                // Kept while the new build starts, so a quiet relay doesn't
                // leave idle under it.
                let _staying = stay.keep();
                take_over(&ask, &shared, &stopping, &coding).await
            }
            (Ok(Err(why)), _) => Err(format!("its ask couldn't be read: {why}")),
            (Err(_), _) => Err(format!(
                "its ask didn't arrive within {} s",
                ASKED_WITHIN.as_secs()
            )),
        };
        let answer = match &taken {
            Ok(pid) => format!("taken by pid {pid}\n"),
            Err(why) => format!("{why}\n"),
        };
        // One that has hung up is told nothing, and its build was started
        // or refused all the same.
        let _ = stream.write_all(answer.as_bytes()).await;
        match taken {
            Ok(pid) => {
                eprintln!("model-relay: a new build took its sockets over, as pid {pid}");
                let _ = handed_over.send(());
                return;
            }
            Err(why) => eprintln!("model-relay: a hand-over was refused: {why}"),
        }
    }
}

/// What a relay codes: what its unit's flags said, and what it has been
/// told since.
struct Coding {
    /// Whether its `--coding` said to send bodies as they came.
    set_plain: bool,
    now: Plain,
    /// The new build it handed over to, once there is one that hears a
    /// telling, to pass on each it hears; 0 till then.
    successor: Arc<AtomicU32>,
}

/// Whether a build started with `args` would send bodies as they came by
/// its last `--coding`, or `None` when its words hold none, as a build's
/// from before either telling was heard.
fn theirs(args: &[&std::ffi::OsStr]) -> Option<bool> {
    args.windows(2)
        .rfind(|pair| pair[0] == FLAGS[CODING])
        .map(|pair| pair[1] == "off")
}

impl Coding {
    /// Takes the build started with `args`, as `pid`, for the one each
    /// telling heard from now is passed on to, unless its words hold no
    /// `--coding`, as either telling ends a build from before them.
    fn handed_to(&self, args: &[&std::ffi::OsStr], pid: u32) {
        if theirs(args).is_some() {
            self.successor.store(pid, Ordering::SeqCst);
        }
    }

    /// What a new build started with `args` is told of a telling, so a
    /// test's hour, on or off, holds across a switch: nothing while this
    /// relay does as its flags say, nor once the new build's `--coding`
    /// differs from this one's, as a machine's changed setting is meant
    /// to win. A build whose words hold no `--coding` is told nothing,
    /// as one from before it refuses `--told-coding`.
    fn told_to(&self, args: &[&std::ffi::OsStr]) -> Option<[&'static str; 2]> {
        let theirs = theirs(args)?;
        let now = self.now.sends_plain();
        (theirs == self.set_plain && now != self.set_plain)
            .then_some([FLAGS[TOLD_CODING], if now { "off" } else { "on" }])
    }

    /// Whether a new build started with `args`, `told` or not, does other
    /// than this relay was told while it started, and so what it must be
    /// told to: plain or not. Nothing once its `--coding` differs from
    /// this one's, as a changed setting wins, nor to a build whose words
    /// hold no `--coding`, as either telling ends one from before them.
    fn behind(&self, args: &[&std::ffi::OsStr], told: bool) -> Option<bool> {
        let theirs = theirs(args)?;
        if theirs != self.set_plain {
            return None;
        }
        // Told, it starts as this relay was told, which was other than
        // its setting; untold, as its setting says.
        let starts = theirs != told;
        let now = self.now.sends_plain();
        (now != starts).then_some(now)
    }
}

/// Tells the build at `pid` to send bodies as they came, or to code them,
/// as a signal to it would, and says so on the journal.
fn pass_on(pid: u32, plain: bool) {
    let (signal, name) = if plain {
        (libc::SIGUSR1, "send each body as it came")
    } else {
        (libc::SIGUSR2, "code plain bodies")
    };
    let sent = libc::pid_t::try_from(pid).is_ok_and(|pid| {
        // SAFETY: kill reads its two integers and touches no memory of
        // this process's.
        unsafe { libc::kill(pid, signal) == 0 }
    });
    if sent {
        eprintln!("model-relay: told to {name} as it handed over, so it tells the new build too");
    } else {
        eprintln!(
            "model-relay: told to {name} as it handed over, but couldn't tell the new build: {}",
            std::io::Error::last_os_error()
        );
    }
}

/// How a relay is told which process runs its unit's reload: the
/// systemctl to ask, and its unit, by the flags it was started with,
/// which nothing outside its unit can change. Its cgroup could name
/// another unit, as the account may move it.
struct ItsReload {
    systemctl: PathBuf,
    unit: String,
}

/// Whether the ask on `stream` came from the very process systemd runs
/// this relay's unit's reload as, by systemctl's word, or says why not.
/// The control socket sits in the account's runtime folder, which units of
/// the account kept off the network see too, and an ask names the program
/// to run with pi's socket and the network. Being in the unit's cgroup
/// proves nothing, since the account may move any process of its own
/// there; only systemd names its reload. Told no systemctl and unit, it
/// takes no ask at all. Where systemctl can't say, or the reload's ask
/// isn't what it runs, the answer opens with `KEPT`, so a reload keeps the
/// build it runs rather than failing the switch, as it does where nothing
/// answers.
async fn asked_by_its_reload(
    stream: &tokio::net::UnixStream,
    ask: &[u8],
    its_reload: Option<&ItsReload>,
) -> Result<(), String> {
    let pid = stream
        .peer_cred()
        .map_err(|why| format!("its asker couldn't be told: {why}"))?
        .pid()
        .ok_or_else(|| "its asker's process couldn't be told".to_owned())?;
    let Some(ItsReload { systemctl, unit }) = its_reload else {
        return Err(format!(
            "this relay was named no {} and {} to ask which process runs its reload, so it \
             takes no hand-over",
            FLAGS[SYSTEMCTL], FLAGS[UNIT]
        ));
    };
    let unsaid = |why: String| {
        format!(
            "{KEPT}{} couldn't say which process runs {unit}'s reload, {why}",
            systemctl.display()
        )
    };
    let shown = tokio::time::timeout(
        SHOWN_WITHIN,
        tokio::process::Command::new(systemctl)
            .args(["--user", "show", "--property=ControlPID", "--value", unit])
            .stdin(Stdio::null())
            .kill_on_drop(true)
            .output(),
    )
    .await
    .map_err(|_| {
        unsaid(format!(
            "as it said nothing within {} s",
            SHOWN_WITHIN.as_secs()
        ))
    })?
    .map_err(|why| unsaid(format!("as it couldn't be run: {why}")))?;
    let reload = String::from_utf8_lossy(&shown.stdout).trim().to_owned();
    // systemd says 0 where no reload runs, which no asker's pid is.
    let named = reload.parse::<u32>().ok().filter(|named| *named != 0);
    match (shown.status.success(), named) {
        (true, Some(named)) if named == pid.unsigned_abs() => match what_it_runs(named) {
            Ok(runs) if runs == ask => Ok(()),
            // The reload is a later build than this relay, so the two may put
            // an ask together apart, as where a later build renames a flag;
            // its reload then keeps the build it runs rather than failing the
            // switch. Nothing named is started either way.
            Ok(_) => Err(format!(
                "{KEPT}its ask isn't the build and flags systemd runs {unit}'s reload with, so \
                 it may not hand it over"
            )),
            Err(why) => Err(format!("{KEPT}what {unit}'s reload runs is unknown, {why}")),
        },
        (true, Some(_) | None)
            if !reload.is_empty() && reload.bytes().all(|b| b.is_ascii_digit()) =>
        {
            Err(format!(
                "its asker, pid {pid}, isn't the process systemd runs {unit}'s reload as \
             ({reload:?}), so it may not hand it over"
            ))
        }
        _ => Err(unsaid(format!(
            "as it ended {} saying {reload:?}: {}",
            shown.status,
            String::from_utf8_lossy(&shown.stderr).trim()
        ))),
    }
}

/// The ask the process `pid` sends, read from what it runs: the build it
/// was started as and its flags but `--hand-over`, as `hand_over` puts
/// them. Read from the process rather than trusted from the ask, so an
/// ask agrees with what the reload runs. It binds nothing a process on
/// that pid chose for itself, since its command line is its own: what
/// keeps any other process from asking is systemd naming the asker as the
/// reload at the moment it asks. It's read from the command line
/// systemd started the reload with, not the link to its program: each of
/// the unit's processes runs in a user namespace of its own, and on
/// 2026-11-29 the relay's sandbox was refused that link of its reload with
/// a permission error, while its command line read.
fn what_it_runs(pid: u32) -> Result<Vec<u8>, String> {
    let line = std::fs::read(format!("/proc/{pid}/cmdline"))
        .map_err(|why| format!("as its command line couldn't be read: {why}"))?;
    Ok(ask_of(
        line.strip_suffix(&[0])
            .unwrap_or(&line)
            .split(|&byte| byte == 0),
    ))
}

/// The ask a relay started with `words` sends: the build it was started as
/// and its flags but `--hand-over` and its socket, each ended from the next
/// by a NUL. One way for the asker and the relay checking it, so the two
/// never put the same words apart.
fn ask_of<'a>(mut words: impl Iterator<Item = &'a [u8]>) -> Vec<u8> {
    let mut ask = words.next().unwrap_or_default().to_vec();
    while let Some(word) = words.next() {
        if word == FLAGS[HAND_OVER].as_bytes() {
            words.next();
            continue;
        }
        ask.push(0);
        ask.extend_from_slice(word);
    }
    ask
}

/// Whether `given`, as `flag`'s on or off, says to send bodies as they
/// came; not given, it codes them.
fn sends_plain(given: Option<&str>, flag: &str) -> Result<bool, Failure> {
    match given {
        None | Some("on") => Ok(false),
        Some("off") => Ok(true),
        Some(_) => Err(Failure::new(Exit::Usage, format!("{flag} takes on or off"))),
    }
}

/// A number of seconds a flag was given, or `default` when it wasn't.
fn seconds(given: Option<&str>, flag: &str, default: Duration) -> Result<Duration, Failure> {
    given.map_or(Ok(default), |text| {
        text.parse::<u64>()
            .map(Duration::from_secs)
            .map_err(|_| Failure::new(Exit::Usage, format!("{flag} takes whole seconds")))
    })
}

/// Listens and forwards until it's stopped.
fn serve(args: &[String]) -> Result<(), Failure> {
    let given = named(args)?;
    let origin = given[0].as_deref().ok_or_else(|| {
        Failure::new(Exit::Usage, "it needs --origin").try_this("model-relay --help")
    })?;
    let origin = Origin::parse(origin).map_err(|why| {
        Failure::new(Exit::Usage, "its --origin can't be forwarded to")
            .because(why)
            .try_this("give an https origin alone, such as https://models.example")
    })?;
    let connections = match given[2].as_deref() {
        None => CONNECTIONS,
        Some(text) => text
            .parse()
            .ok()
            .filter(|count| (1..=MOST_CONNECTIONS).contains(count))
            .ok_or_else(|| {
                Failure::new(
                    Exit::Usage,
                    format!("--connections takes 1 to {MOST_CONNECTIONS}"),
                )
            })?,
    };
    let roots = match given[3].as_deref() {
        None => Roots::public(),
        Some(file) => Roots::from_pem(Path::new(file))
            .map_err(|why| Failure::new(Exit::Failed, "its roots couldn't be read").because(why))?,
    };
    let connect_within = seconds(given[4].as_deref(), "--connect-within", CONNECT_WITHIN)?;
    if connect_within.is_zero() {
        return Err(Failure::new(
            Exit::Usage,
            "--connect-within takes at least a second",
        ));
    }
    let idle_exit = seconds(given[5].as_deref(), "--idle-exit", IDLE_EXIT)?;
    let drains_within = seconds(given[6].as_deref(), "--drain-within", DRAINS_WITHIN)?;
    // None would cut every answer in hand at a stop, which is what the
    // drain is for.
    if drains_within.is_zero() {
        return Err(Failure::new(
            Exit::Usage,
            "--drain-within takes at least a second",
        ));
    }
    // A build that took over waits out the longest the one it took over
    // from may still answer before it counts itself idle: it's systemd's
    // main process, so its leaving would take the unit down, and with it
    // the answers the other still holds. It keeps that longer clock for as
    // long as it runs, and one told never to leave idle still never does.
    let idle_exit = if given[TAKEN_OVER].is_some() && !idle_exit.is_zero() {
        idle_exit.max(HANDED_OVER_ANSWERS_WITHIN)
    } else {
        idle_exit
    };
    let ping_every = seconds(
        given[PING_EVERY_FLAG].as_deref(),
        "--ping-every",
        PING_EVERY,
    )?;
    if ping_every.is_zero() {
        return Err(Failure::new(
            Exit::Usage,
            "--ping-every takes at least a second",
        ));
    }
    let clocks = Clocks {
        connect_within,
        idle_exit: (!idle_exit.is_zero()).then_some(idle_exit),
        drains_within,
        ping_every,
    };
    let set_plain = sends_plain(given[CODING].as_deref(), "--coding")?;
    let told_plain = given[TOLD_CODING]
        .as_deref()
        .map(|told| sends_plain(Some(told), "--told-coding"))
        .transpose()?;
    let relay = Relay::new(origin, connections, roots, clocks)
        .map_err(|why| Failure::new(Exit::Failed, "its TLS couldn't be set up").because(why))?;
    let relay = yielding(relay, &given)?;
    relay
        .plain()
        .start(told_plain.unwrap_or(set_plain), told_plain.is_some());
    answer(relay, &given)
}

/// `relay`, yielding to the line where `given` names one, holding no
/// request past what it names.
fn yielding(relay: Relay, given: &[Option<String>]) -> Result<Relay, Failure> {
    let held_at_most = seconds(
        given[HOLD_AT_MOST].as_deref(),
        "--hold-at-most",
        HELD_AT_MOST,
    )?;
    // None would never hold a request at all, which is no line to yield to.
    if held_at_most.is_zero() {
        return Err(Failure::new(
            Exit::Usage,
            "--hold-at-most takes at least a second",
        ));
    }
    Ok(match given[LINE].as_deref() {
        None => relay,
        Some("card") => relay.yielding_to(SentCount::Card, held_at_most),
        Some(count) => relay.yielding_to(SentCount::Count(count.into()), held_at_most),
    })
}

/// Answers the sockets `given` names, or those systemd or a relay handing
/// over left it, until `relay` leaves.
fn answer(relay: Relay, given: &[Option<String>]) -> Result<(), Failure> {
    let handed = listening(&Sockets {
        socket: given[1].as_deref(),
        lend: given[7].as_deref(),
        control: given[8].as_deref(),
        taken_over: given[TAKEN_OVER].as_deref(),
    })?;
    // Kept only by a relay that can be asked to hand over.
    let shared = handed
        .control
        .is_some()
        .then(|| Shared::of(&handed))
        .transpose()
        .map_err(|why| unlistened(&why))?;
    let taking_over = given[TAKEN_OVER].is_some();
    let successor = Arc::new(AtomicU32::new(0));
    let coding = Coding {
        set_plain: given[CODING].as_deref() == Some("off"),
        now: relay.plain(),
        successor: Arc::clone(&successor),
    };
    let its_reload =
        given[SYSTEMCTL]
            .as_deref()
            .zip(given[UNIT].as_deref())
            .map(|(systemctl, unit)| ItsReload {
                systemctl: PathBuf::from(systemctl),
                unit: unit.to_owned(),
            });
    let Handed {
        agents: listener,
        lend,
        control,
    } = handed;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|why| Failure::new(Exit::Failed, "it couldn't start").because(why.to_string()))?;
    let served = runtime.block_on(async move {
        let listener =
            tokio::net::UnixListener::from_std(listener).map_err(|why| unlistened(&why))?;
        let lend = lend
            .map(tokio::net::UnixListener::from_std)
            .transpose()
            .map_err(|why| unlistened(&why))?;
        let control = control
            .map(tokio::net::UnixListener::from_std)
            .transpose()
            .map_err(|why| unlistened(&why))?;
        let stopping = Arc::new(AtomicBool::new(false));
        let (handed_over, taken) = tokio::sync::oneshot::channel();
        if let (Some(control), Some(shared)) = (control, shared) {
            tokio::spawn(answer_hand_overs(
                control,
                shared,
                Arc::clone(&stopping),
                relay.stay(),
                handed_over,
                its_reload,
                coding,
            ));
        }
        // systemd stops it with SIGTERM, which it takes as its word to
        // leave once its answers end rather than at once, and a second as
        // its word to leave now. Each is heard for as long as it runs,
        // since taking SIGTERM ends its default of leaving at once.
        let mut terminate =
            tokio::signal::unix::signal(SignalKind::terminate()).map_err(|why| {
                Failure::new(Exit::Failed, "it couldn't hear its stop").because(why.to_string())
            })?;
        // Room for a second stop close behind a first not yet read, since
        // the second says something the first doesn't; a third says nothing
        // new. Stops that come between two reads of `terminate` are heard
        // as one, as tokio's signals are.
        let (stop, stops) = tokio::sync::mpsc::channel(2);
        tokio::spawn(async move {
            while terminate.recv().await.is_some() {
                stopping.store(true, Ordering::SeqCst);
                let _ = stop.try_send(());
            }
        });
        // Heard before it says it listens, as their default would end it.
        hear_tellings(&relay.plain(), &successor)?;
        // The relay handing over waits on this to make it the main process,
        // so it's said once every socket is answered and its stop heard.
        if taking_over {
            let mut stdout = std::io::stdout();
            writeln!(stdout, "{READY}")
                .and_then(|()| stdout.flush())
                .map_err(|why| {
                    Failure::new(Exit::Failed, "it couldn't say it listens")
                        .because(why.to_string())
                })?;
        }
        Ok(relay.serve_until(listener, lend, stops, taken).await)
    });
    // Dropped, the runtime would wait on a lookup for as long as it took.
    runtime.shutdown_timeout(LOOKUPS_GIVEN);
    // The answers it cut count only as the runtime drops them, just now.
    served?.say();
    Ok(())
}

fn main() -> ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        match named(&context.args)?[HAND_OVER].as_deref() {
            Some(control) => hand_over(control),
            None => serve(&context.args),
        }
    })
}

/// Hears SIGUSR1, which tells it to send each body as it came, and SIGUSR2,
/// to code plain ones again, so a test of what coding saves flips it with
/// no restart; once it has handed over to `successor`, each is passed on.
fn hear_tellings(switch: &Plain, successor: &Arc<AtomicU32>) -> Result<(), Failure> {
    for (kind, plain) in [
        (SignalKind::user_defined1(), true),
        (SignalKind::user_defined2(), false),
    ] {
        let mut told = tokio::signal::unix::signal(kind).map_err(|why| {
            Failure::new(Exit::Failed, "it couldn't hear what to code").because(why.to_string())
        })?;
        let (switch, successor) = (switch.clone(), Arc::clone(successor));
        tokio::spawn(async move {
            while told.recv().await.is_some() {
                switch.set(plain);
                // Handed over, it's passed on, as `take_over` says.
                let pid = successor.load(Ordering::SeqCst);
                if pid != 0 {
                    pass_on(pid, plain);
                }
            }
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Coding, places};
    use model_relay::{Clocks, Origin, Relay, Roots};
    use std::ffi::OsStr;
    use std::sync::Arc;

    /// What a relay codes whose `--coding` said `set_plain`, sending plain
    /// now as `now_plain` says.
    fn coding(set_plain: bool, now_plain: bool) -> Coding {
        let relay = Relay::new(
            Origin::parse("https://models.example").expect("an origin"),
            1,
            Roots::public(),
            Clocks::default(),
        )
        .expect("a relay");
        relay.plain().set(now_plain);
        Coding {
            set_plain,
            now: relay.plain(),
            successor: Arc::default(),
        }
    }

    /// What such a relay tells a build its hand-over starts with `theirs`
    /// as the new build's `--coding`, or with none.
    fn told(set_plain: bool, now_plain: bool, theirs: Option<&str>) -> Option<[&'static str; 2]> {
        coding(set_plain, now_plain).told_to(&words(theirs))
    }

    /// A new build's words, with `theirs` as its `--coding`, or with none.
    fn words(theirs: Option<&str>) -> Vec<&OsStr> {
        let mut words = vec![OsStr::new("--origin"), OsStr::new("https://models.example")];
        if let Some(theirs) = theirs {
            words.extend([OsStr::new("--coding"), OsStr::new(theirs)]);
        }
        words
    }

    #[test]
    fn a_hand_over_tells_only_a_telling_off_an_unchanged_setting() {
        const TOLD_ON: Option<[&str; 2]> = Some(["--told-coding", "on"]);
        const TOLD_OFF: Option<[&str; 2]> = Some(["--told-coding", "off"]);
        // (its setting is plain, it sends plain now, the new build's
        // --coding, what the new build is told)
        for (set_plain, now_plain, theirs, expected) in [
            // Doing as its setting says, it tells nothing.
            (false, false, Some("on"), None),
            (true, true, Some("off"), None),
            // Told otherwise, it tells a new build of the same setting.
            (false, true, Some("on"), TOLD_OFF),
            (true, false, Some("off"), TOLD_ON),
            // A changed setting wins, whatever it was told.
            (false, true, Some("off"), None),
            (true, false, Some("on"), None),
            (false, false, Some("off"), None),
            (true, true, Some("on"), None),
            // A build with no word for coding is told nothing.
            (false, true, None, None),
            (true, false, None, None),
            (false, false, None, None),
            (true, true, None, None),
        ] {
            assert_eq!(
                told(set_plain, now_plain, theirs),
                expected,
                "a relay set plain {set_plain} and plain now {now_plain} told a build whose \
                 --coding is {theirs:?} the wrong thing"
            );
        }
    }

    #[test]
    fn the_last_coding_of_the_new_builds_words_is_the_one_read() {
        let coding = coding(false, true);
        let words = ["--coding", "off", "--coding", "on"].map(OsStr::new);

        assert_eq!(
            coding.told_to(&words),
            Some(["--told-coding", "off"]),
            "a build given --coding twice wasn't read by its last"
        );
    }

    /// A switch back to a generation from before the tellings starts a
    /// build either telling would end, so none heard while it drains goes
    /// to it, whatever this build's setting.
    #[test]
    fn only_a_new_build_with_a_word_for_coding_is_passed_tellings_on() {
        const PID: u32 = 4242;
        for (set_plain, theirs, expected) in [
            (false, Some("on"), PID),
            (false, Some("off"), PID),
            (true, Some("off"), PID),
            (false, None, 0),
            (true, None, 0),
        ] {
            let coding = coding(set_plain, set_plain);
            coding.handed_to(&words(theirs), PID);

            assert_eq!(
                coding.successor.load(std::sync::atomic::Ordering::SeqCst),
                expected,
                "a relay set plain {set_plain}, handing to a build whose --coding is \
                 {theirs:?}, took the wrong build to pass tellings on to"
            );
        }
    }

    #[test]
    fn a_telling_heard_while_the_new_build_started_is_passed_on_unless_its_setting_won() {
        // (its setting is plain, it sends plain once the new build is
        // main, the new build's --coding, what it was told, what it's
        // told now)
        for (set_plain, now_plain, theirs, told_at_start, expected) in [
            // Untold, the new build does as its setting says.
            (false, true, Some("on"), false, Some(true)),
            (false, false, Some("on"), false, None),
            (true, false, Some("off"), false, Some(false)),
            (true, true, Some("off"), false, None),
            // Told, it does other than its setting.
            (false, false, Some("on"), true, Some(false)),
            (false, true, Some("on"), true, None),
            (true, true, Some("off"), true, Some(true)),
            (true, false, Some("off"), true, None),
            // A changed setting wins, whatever it was told.
            (false, true, Some("off"), false, None),
            (false, false, Some("off"), false, None),
            (true, false, Some("on"), false, None),
            (true, true, Some("on"), false, None),
            // A build with no word for coding is ended by either telling.
            (false, true, None, false, None),
            (true, false, None, false, None),
        ] {
            let coding = coding(set_plain, now_plain);

            assert_eq!(
                coding.behind(&words(theirs), told_at_start),
                expected,
                "a relay set plain {set_plain}, plain now {now_plain}, handing to a build \
                 whose --coding is {theirs:?}, told {told_at_start}, passed on the wrong thing"
            );
        }
    }

    #[test]
    fn one_socket_unnamed_or_named_by_its_unit_is_pis() {
        for names in ["", "model-relay-agents.socket"] {
            assert_eq!(
                places("1", names),
                Ok([Some(3), None, None]),
                "one socket named {names:?} wasn't taken as pi's"
            );
        }
    }

    #[test]
    fn one_socket_named_the_lends_is_refused_as_leaving_pi_none() {
        let refused = places("1", "lend");
        assert!(
            refused
                .as_ref()
                .is_err_and(|why| why.contains("none of them is pi's")),
            "one socket named the lend's wasn't refused as leaving pi none: {refused:?}"
        );
    }

    #[test]
    fn sockets_are_told_apart_by_their_names_in_any_order() {
        for (count, names, sorted) in [
            (
                "2",
                "model-relay-agents.socket:lend",
                [Some(3), Some(4), None],
            ),
            (
                "2",
                "lend:model-relay-agents.socket",
                [Some(4), Some(3), None],
            ),
            (
                "2",
                "control:model-relay-agents.socket",
                [Some(4), None, Some(3)],
            ),
            (
                "3",
                "control:lend:model-relay-agents.socket",
                [Some(5), Some(4), Some(3)],
            ),
        ] {
            assert_eq!(
                places(count, names),
                Ok(sorted),
                "{count} sockets named {names:?} weren't told apart as pi's, the lend's \
                 and the hand-over's"
            );
        }
    }

    #[test]
    fn sockets_not_one_pis_and_one_of_each_other_are_refused_saying_their_names() {
        for (count, names) in [
            ("2", "a.socket:b.socket"),
            ("2", "lend:lend"),
            ("2", ""),
            ("2", "a.socket:b.socket:lend"),
            ("3", "lend:control:control"),
        ] {
            let refused = places(count, names);
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|why| why.contains(&format!("{names:?}"))),
                "{count} sockets named {names:?} weren't refused saying their names: \
                 {refused:?}"
            );
        }
    }

    #[test]
    fn any_other_count_of_sockets_is_refused_saying_how_many() {
        for count in ["0", "4", "two"] {
            let refused = places(count, "lend");
            assert!(
                refused
                    .as_ref()
                    .is_err_and(|why| why.contains(&format!("handed it {count} sockets"))),
                "{count} sockets weren't refused saying how many: {refused:?}"
            );
        }
    }
}
