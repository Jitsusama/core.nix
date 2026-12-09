//! The system daemon's socket: one JSON request a connection, answered
//! with one JSON line. The kernel says who asks, each account may ask each
//! kind of request once a second, and a request is cut off past 64 KiB or
//! a second of silence, so no asker can hold the daemon up. A reply may
//! come later, from elsewhere, while the server hears others.
//!
//! A path crosses as the guard's files keep one (`state::paths`): as it
//! always did when it is UTF-8, so a daemon from before and one from
//! after hear each other, and to the byte when it isn't. Serde refuses
//! such a path, so one root, one disk's mount or one open file so named
//! failed the whole request or reply. A daemon from before reads such a
//! path as one naming nothing. Misread in what is asked of processes, a
//! process sitting in such a folder would be vouched for as touching
//! none of the asker's files, so for the moments of a switch that the
//! two differ that ask sends neither one: an asker says it reads such a
//! path (`raw`), a daemon from before refuses the word and is asked
//! again without it and with no such root, and an asker from before,
//! not saying it, is refused an answer that would hold one, as it
//! always was. The other requests send one as it is: misread, it names
//! a disk the daemon collects nothing on and a folder holding nothing.

use crate::band::Band;
use crate::vouch::Answer;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How often each account may ask the system daemon each kind of request.
pub const ASK_EVERY: Duration = Duration::from_millis(500);

/// The refusal of an ask that came too soon after the last, which an
/// asker meets by asking again once `ASK_EVERY` has passed.
pub const TOO_SOON: &str = "too soon: ask at most twice a second";

/// The refusal of a footprint asked for while another is walked, which an
/// asker meets by asking again once that one has had time to end.
pub const WALKING: &str = "another footprint is being walked: ask again soon";

/// The refusal of leftovers handed over while others are emptied, which
/// an asker meets by leaving its own for its next pass.
pub const EMPTYING: &str = "other leftovers are being emptied: ask again soon";

/// The refusal of leftovers handed over by anything but an account's own
/// guard, which alone moved them aside.
pub const NOT_THE_GUARD: &str = "only an account's guard, in its own unit, hands leftovers over";

/// How the refusal of a request that won't parse opens, as a daemon from
/// before answers a word it doesn't know.
pub const WONT_READ: &str = "the request won't read";

/// The refusal of an answer holding a path that isn't UTF-8, asked for
/// by one that didn't say it reads such a path.
pub const UNREAD_FORM: &str =
    "a path in the answer isn't UTF-8, and the asker didn't say it reads one";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Request {
    /// The processes touching the asker's files beneath these roots, of
    /// those `pids` names, or of every one when it names none, as an
    /// asker from before it did asks.
    Processes {
        #[serde(with = "crate::state::paths::each")]
        roots: Vec<PathBuf>,
        #[serde(default)]
        pids: Vec<u32>,
        /// Whether the asker reads a path that isn't UTF-8 in the raw
        /// form the guard's files keep one. One from before says nothing, reads
        /// such a path as naming nothing, and so would judge a process
        /// sitting in such a folder as touching none of its files; its
        /// answer is refused whole when it would hold one, as it always
        /// was, and it keeps what it can't judge.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        raw: bool,
    },
    /// A user daemon's heartbeat: the filesystems it watches, by a path on
    /// each. Answered with those the system collects garbage on, whose
    /// passes the user daemon then drives.
    Watching {
        #[serde(with = "crate::state::paths::each")]
        paths: Vec<PathBuf>,
    },
    /// The garbage on the filesystem holding `path`, taken as a pass in
    /// `band` would take it. Answered once that pass ends.
    Collect {
        #[serde(with = "crate::state::paths::one")]
        path: PathBuf,
        band: Band,
    },
    /// What the asker's files under each of these paths take on the disk,
    /// which only root can read. Answered once every walk ends.
    Footprint {
        #[serde(with = "crate::state::paths::each")]
        paths: Vec<PathBuf>,
    },
    /// The trashes a pass of the asker's left in this folder of theirs,
    /// holding what only root may remove, as the files of a command run
    /// as root there. Answered once they're emptied.
    Leftovers {
        #[serde(with = "crate::state::paths::one")]
        path: PathBuf,
    },
}

impl Request {
    fn kind(&self) -> &'static str {
        match self {
            Request::Processes { .. } => "processes",
            Request::Watching { .. } => "watching",
            Request::Collect { .. } => "collect",
            Request::Footprint { .. } => "footprint",
            Request::Leftovers { .. } => "leftovers",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Reply {
    Answer(Answer),
    /// Of the paths watched, those on a filesystem the system collects on.
    Collects(#[serde(with = "crate::state::paths::each")] Vec<PathBuf>),
    /// How the collecting pass ended.
    Collected(String),
    /// The bytes on the disk under each path asked about, in order: None
    /// where the asker doesn't own it, or it isn't on Btrfs or is gone.
    Footprints(Vec<Option<u64>>),
    /// The trashes left in the asker's folder are emptied.
    Emptied,
    Error(String),
}

/// A connection waiting for its reply, which may be sent from any thread.
pub struct Responder {
    stream: UnixStream,
}

impl Responder {
    pub fn new(stream: UnixStream) -> Responder {
        Responder { stream }
    }

    /// The process that asks, as the kernel knew it when it connected, or
    /// none where the kernel doesn't say, as a Mac's doesn't.
    pub fn asker(&self) -> Option<u32> {
        #[cfg(target_os = "linux")]
        let pid = credentials(&self.stream)
            .ok()
            .and_then(|credentials| u32::try_from(credentials.pid).ok())
            .filter(|pid| *pid != 0);
        #[cfg(not(target_os = "linux"))]
        let pid = None;
        pid
    }

    /// Sends the reply and closes the connection. An asker that went away
    /// hears nothing, which is its own concern.
    pub fn send(mut self, reply: &Reply) {
        let mut line = serde_json::to_vec(reply).unwrap_or_else(|error| {
            serde_json::to_vec(&Reply::Error(format!("the answer won't go: {error}")))
                .unwrap_or_default()
        });
        line.push(b'\n');
        let _ = self.stream.write_all(&line);
    }
}

/// The most a request may hold.
const REQUEST_LIMIT: u64 = 64 << 10;
/// The most an answer may hold.
const ANSWER_LIMIT: u64 = 16 << 20;
/// How long an asker may take to send its request.
const PATIENCE: Duration = Duration::from_secs(1);

pub struct Server {
    listener: UnixListener,
    every: Duration,
    asked: HashMap<(u32, &'static str), Instant>,
}

impl Server {
    /// Listens at `path`, which any account may connect to, replacing a
    /// socket an earlier run left. Each account may ask once `every`.
    pub fn bind(path: &Path, every: Duration) -> io::Result<Server> {
        if let Ok(meta) = fs::symlink_metadata(path)
            && meta.file_type().is_socket()
        {
            fs::remove_file(path)?;
        }
        let listener = UnixListener::bind(path)?;
        fs::set_permissions(path, fs::Permissions::from_mode(0o666))?;
        Ok(Server {
            listener,
            every,
            asked: HashMap::new(),
        })
    }

    /// Takes one connection and hands its request to `handle`, with the
    /// connection to reply on, now or later.
    pub fn serve(&mut self, handle: &mut dyn FnMut(u32, Request, Responder)) -> io::Result<()> {
        let (stream, _) = self.listener.accept()?;
        match self.read(&stream) {
            Ok((uid, request)) => handle(uid, request, Responder::new(stream)),
            Err(why) => Responder::new(stream).send(&Reply::Error(why)),
        }
        Ok(())
    }

    fn read(&mut self, stream: &UnixStream) -> Result<(u32, Request), String> {
        let uid = peer(stream).map_err(|error| format!("who asks can't be told: {error}"))?;
        stream
            .set_read_timeout(Some(PATIENCE))
            .and_then(|()| stream.set_write_timeout(Some(PATIENCE)))
            .map_err(|error| error.to_string())?;
        // Read before refusing anything: a connection closed with its
        // request unread is reset, and the asker never hears why.
        let mut line = Vec::new();
        BufReader::new(stream.take(REQUEST_LIMIT))
            .read_until(b'\n', &mut line)
            .map_err(|error| format!("reading the request: {error}"))?;
        if !line.ends_with(b"\n") {
            return Err("a request is one line of at most 64 KiB".to_owned());
        }
        let request: Request =
            serde_json::from_slice(&line).map_err(|error| format!("{WONT_READ}: {error}"))?;
        let now = Instant::now();
        let turn = (uid, request.kind());
        if self
            .asked
            .get(&turn)
            .is_some_and(|at| now.duration_since(*at) < self.every)
        {
            return Err(TOO_SOON.to_owned());
        }
        self.asked.insert(turn, now);
        Ok((uid, request))
    }
}

/// The account on the other end of a socket, as the kernel says.
#[cfg(target_os = "linux")]
fn peer(stream: &UnixStream) -> io::Result<u32> {
    Ok(credentials(stream)?.uid)
}

/// The process on the other end of a socket, its account and its group,
/// as the kernel took them when it connected.
#[cfg(target_os = "linux")]
fn credentials(stream: &UnixStream) -> io::Result<libc::ucred> {
    let mut credentials = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut size =
        libc::socklen_t::try_from(std::mem::size_of::<libc::ucred>()).map_err(io::Error::other)?;
    // SAFETY: credentials is a ucred of the size given, which the kernel
    // fills in for SO_PEERCRED.
    let done = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut credentials).cast(),
            &raw mut size,
        )
    };
    if done != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(credentials)
}

/// The account on the other end of a socket, as macOS's kernel says.
#[cfg(target_os = "macos")]
fn peer(stream: &UnixStream) -> io::Result<u32> {
    let mut credentials = std::mem::MaybeUninit::<libc::xucred>::zeroed();
    let mut size =
        libc::socklen_t::try_from(std::mem::size_of::<libc::xucred>()).map_err(io::Error::other)?;
    // SAFETY: credentials is an xucred of the size given, which the kernel
    // fills in for LOCAL_PEERCRED.
    let done = unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_LOCAL,
            libc::LOCAL_PEERCRED,
            credentials.as_mut_ptr().cast(),
            &raw mut size,
        )
    };
    if done != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the kernel filled it in, as it answered 0.
    let credentials = unsafe { credentials.assume_init() };
    if credentials.cr_version != libc::XUCRED_VERSION {
        return Err(io::Error::other(
            "the kernel's credentials are of another version",
        ));
    }
    Ok(credentials.cr_uid)
}

/// How often an asker waiting on a reply looks whether it has been told
/// to stop, so a wait of seconds never holds up a guard's stop.
const LOOK_EVERY: Duration = Duration::from_millis(250);

/// Asks the daemon listening at `path`, waiting at most `timeout` to send
/// the request and `timeout` in all for the reply, which a stop waiting
/// for the guard cuts short. A reply of an error is an error.
pub fn ask(path: &Path, request: &Request, timeout: Duration) -> io::Result<Reply> {
    let mut stream = UnixStream::connect(path)?;
    stream.set_read_timeout(Some(timeout.min(LOOK_EVERY)))?;
    stream.set_write_timeout(Some(timeout))?;
    let mut line = serde_json::to_vec(request).map_err(io::Error::other)?;
    line.push(b'\n');
    stream.write_all(&line)?;
    let until = Instant::now() + timeout;
    let mut reply = Vec::new();
    let mut reading = (&mut stream).take(ANSWER_LIMIT);
    // What came before a look is kept, and reading goes on after it.
    while let Err(error) = reading.read_to_end(&mut reply) {
        let waiting = matches!(
            error.kind(),
            io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
        );
        if !waiting || Instant::now() >= until {
            return Err(error);
        }
        if crate::commands::stop_waiting() {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "stopping"));
        }
    }
    match serde_json::from_slice(&reply) {
        Ok(Reply::Error(why)) => Err(io::Error::other(why)),
        Ok(reply) => Ok(reply),
        Err(error) => Err(io::Error::new(io::ErrorKind::InvalidData, error)),
    }
}
