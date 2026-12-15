//! The door a running portal keeps, by which his launcher has a
//! window he already has open show a cell he chose there (Joel,
//! 2026-12-14, of his launcher: "find agentic work i'm working on
//! and bring it up in my ostiole interface to engage with"). It
//! does what `:e` of that cell's address does and nothing more: it
//! types nothing, answers nothing and starts nothing, and the keys
//! stay the window's.
//!
//! It is a socket under the login's runtime folder, `portal/door/PID`,
//! the name this portal's own process id, beside the file that says
//! the portal runs and in which terminal (`stands`), which is how a
//! caller knows which door is which window's. The folder is the
//! account's alone and so is the socket, and what lay at the name,
//! left by a process of that number that was killed, is taken away
//! before it is made.
//!
//! A caller says one line, `show ADDRESS`, a plain address, and is
//! answered one: `shown`, or `refused: ` and why, or `unanswered: `
//! and why where its window was too slow to say or let the ask go
//! unheard, as one that is ending or still waits for another cell
//! does: that is no word on the
//! cell, so its caller may ask another window. An address is 64
//! letters at the most, here as at every door. One caller is
//! heard at a time, on a thread of the door's own, and each is
//! given a few seconds whole to say its line, so one that connects
//! and says nothing holds the next caller that long and the window
//! never.
//!
//! Nothing proves a caller is his launcher: any program of his
//! account that reaches the folder can ask, and what it can do by
//! asking is move which cell a window shows. So the window says on
//! its line that it was asked from outside, and says to the journal
//! which process asked.

use std::fs::{self, DirBuilder, Permissions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use crate::node;

/// Where the doors are, under the login's runtime folder.
const FOLDER: &str = "portal/door";

/// The word a caller's line begins with.
const SHOW: &str = "show ";

/// What an answer begins with where the window wouldn't show the cell.
const REFUSED: &str = "refused: ";

/// What one begins with where the window said nothing in time.
const UNANSWERED: &str = "unanswered: ";

/// What follows it where the window let the ask go with nothing
/// said, which a window that is ending or still waits for another
/// cell does: no answer will come however long its caller waits.
const LET_GO: &str = "its window let the ask go unheard; ask it again, or ask another";

/// What a line that asks nothing the door takes is refused by,
/// with the bound it holds an address to said in numbers.
const TAKES: &str = "it takes one line, show and a cell's address of at most 64 letters";

/// The most bytes of a caller's line: an address is a few letters.
const MOST: usize = 256;

/// The most letters of a cell's address, at this door and at every
/// other a window is asked by: a node's are a few.
pub const LETTERS: usize = 64;

/// Whether `address` names one cell as a door takes one: letters,
/// figures, - and _ alone, and no more than [`LETTERS`] of them.
#[must_use]
pub fn names_a_cell(address: &str) -> bool {
    node::plain(address) && address.len() <= LETTERS
}

/// How long a caller is given to say its line, the window to say
/// what came of it, and a caller waits on a door.
pub const PATIENCE: Duration = Duration::from_secs(5);

/// What stands before a line a caller chose, wherever an ostiole
/// says it, so no line a program wrote reads as the ostiole's own.
pub const MARK: &str = "said from outside";

/// Why an ask heard only once `PATIENCE` had passed is refused.
pub const TOO_LATE: &str = "its window heard too late to answer";

/// What a caller asked of the window: that it show a cell.
#[derive(Debug)]
pub struct Asked {
    /// The cell's address, a plain one.
    pub address: String,
    /// The process that asked, where the socket says which.
    pub by: Option<u32>,
    /// When it asked: its caller is told the window didn't answer
    /// once `PATIENCE` has passed, and a window that hears it only
    /// then shows nothing for it.
    pub at: Instant,
    /// Where the window says what came of it: shown, or why not.
    pub answer: Sender<Result<Came, Refusal>>,
}

/// A line a caller asked the window to say on its row.
#[derive(Debug)]
pub struct Line {
    /// The words: one line of them, held to what a row takes
    /// before the window hears of it.
    pub words: String,
    /// The process that asked, where the socket says which.
    pub by: Option<u32>,
    /// When it asked: a window that hears it only once `PATIENCE`
    /// has passed says nothing for it.
    pub at: Instant,
    /// Where the window says that it said the line, or why not.
    pub answer: Sender<Result<(), Refusal>>,
}

/// What a caller asked of the window from outside.
#[derive(Debug)]
pub enum Outside {
    /// That it show a cell.
    Show(Asked),
    /// That it say a line on its row.
    Say(Line),
}

/// What came of an ask the window took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Came {
    /// The window shows the cell as it answers.
    Shown,
    /// It has begun to open the cell, and the join isn't made; or
    /// it still waits for that very cell to come, and opens it then.
    Opening,
}

/// Why a window wouldn't show a cell: a word for a program to
/// read, and the words for whoever reads what it said.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    /// Which refusal it is.
    pub code: Code,
    /// Why, as the door's line and the journal say it.
    pub words: String,
}

/// The refusals a window makes of a cell it was asked to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    /// Its node holds no cell at the address.
    NoCell,
    /// Its node isn't answering, and it holds no cell there; or
    /// it holds one and has no way left to ask its node for it.
    NodeSilent,
    /// It heard the ask once its caller had been told it was slow.
    TooLate,
}

impl Code {
    /// The code as an interface spells it: an ask heard too late
    /// is one the window was too slow for, as its caller was told.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::NoCell => "no-cell",
            Self::NodeSilent => "node-silent",
            Self::TooLate => "too-slow",
        }
    }
}

/// The door of this portal, there until the portal ends.
#[derive(Debug, Default)]
pub struct Door {
    /// The socket, or none where none could be made: the portal
    /// runs all the same, and is shown a cell by his keys alone.
    socket: Option<PathBuf>,
}

impl Door {
    /// Opens this portal's door under the login's runtime `folder`,
    /// and has each cell a caller asks for said to `tell`, which is
    /// the window's to answer. None is opened where the login names
    /// no runtime folder, or the door's folder isn't the account's
    /// own.
    pub fn open(folder: Option<&Path>, tell: impl Fn(Asked) + Send + 'static) -> Self {
        let bound = folder.and_then(|folder| bound(&folder.join(FOLDER)).ok());
        let Some((listener, socket)) = bound else {
            return Self::default();
        };
        std::thread::spawn(move || {
            // A caller that couldn't be taken is no reason to stop
            // hearing the next.
            for caller in listener.incoming().flatten() {
                answer(caller, &tell, PATIENCE);
            }
        });
        Self {
            socket: Some(socket),
        }
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        if let Some(socket) = self.socket.take() {
            // One that can't be removed names a process a caller
            // finds gone.
            let _ = fs::remove_file(socket);
        }
    }
}

/// Makes the door's `folder` and this portal's socket in it, each
/// the account's alone. A folder found there that is a link, or
/// another account's, is refused: a socket made through it would
/// be one somebody else chose the place of.
fn bound(folder: &Path) -> io::Result<(UnixListener, PathBuf)> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let found = fs::symlink_metadata(folder)?;
    // SAFETY: it reads this process's own account and changes nothing.
    let own = unsafe { libc::geteuid() };
    if !found.is_dir() || found.uid() != own {
        return Err(io::Error::other("the door's folder isn't this account's"));
    }
    fs::set_permissions(folder, Permissions::from_mode(0o700))?;
    let socket = folder.join(std::process::id().to_string());
    // What a killed process of this number left: nothing listens there.
    let _ = fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket)?;
    fs::set_permissions(&socket, Permissions::from_mode(0o600))?;
    Ok((listener, socket))
}

/// Hears one caller's line and answers it: what it asked is said to
/// `tell`, and what the window says came of it is said back. A line
/// that asks nothing the door takes is refused with nothing told.
/// A window that says nothing in `patience` is said as unanswered,
/// which refuses nothing: it may hold the cell and be busy. One
/// that let the ask go is said so at once, and as unanswered too.
fn answer(mut caller: UnixStream, tell: &impl Fn(Asked), patience: Duration) {
    let came = heard(&caller, Instant::now() + patience).map(|address| {
        let (answer, answered) = mpsc::channel();
        let by = peer(&caller);
        tell(Asked {
            address,
            by,
            at: Instant::now(),
            answer,
        });
        answered.recv_timeout(patience)
    });
    let line = match came {
        // A cell being opened is shown to this door's callers, who
        // were built before the two were told apart.
        Ok(Ok(Ok(Came::Shown | Came::Opening))) => "shown\n".to_owned(),
        Ok(Ok(Err(Refusal { words: why, .. }))) | Err(why) => format!("{REFUSED}{why}\n"),
        Ok(Err(RecvTimeoutError::Timeout)) => {
            format!("{UNANSWERED}its window didn't answer in time\n")
        }
        Ok(Err(RecvTimeoutError::Disconnected)) => format!("{UNANSWERED}{LET_GO}\n"),
    };
    // A caller that has gone is told nothing.
    let _ = caller.set_write_timeout(Some(patience));
    let _ = caller.write_all(line.as_bytes());
}

/// The address a caller's line asks to be shown, read until `until`
/// and no later, however slowly it is said; or why it asks nothing.
fn heard(mut caller: &UnixStream, until: Instant) -> Result<String, String> {
    let late = || "no whole line came in time".to_owned();
    let mut line = Vec::new();
    let mut piece = [0_u8; 64];
    while !line.contains(&b'\n') {
        let left = until.saturating_duration_since(Instant::now());
        if left.is_zero() || caller.set_read_timeout(Some(left)).is_err() {
            return Err(late());
        }
        match caller.read(&mut piece) {
            Ok(read) if read > 0 && line.len() + read <= MOST => {
                line.extend_from_slice(&piece[..read]);
            }
            Ok(read) if read > 0 => return Err("its line is too long".to_owned()),
            _ => return Err(late()),
        }
    }
    asked(&String::from_utf8_lossy(&line))
}

/// The address a line asks to be shown, where it is `show` and a
/// plain address and nothing else; or what the door takes, said
/// with none of the line's own letters.
fn asked(line: &str) -> Result<String, String> {
    let said = line
        .strip_suffix('\n')
        .and_then(|line| line.strip_prefix(SHOW));
    said.filter(|address| names_a_cell(address))
        .map(str::to_owned)
        .ok_or_else(|| TAKES.to_owned())
}

/// The process at the other end of `caller`, as the kernel says it.
#[cfg(target_os = "linux")]
pub(crate) fn peer(caller: &UnixStream) -> Option<u32> {
    use std::os::fd::AsRawFd;
    let mut said = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut size = libc::socklen_t::try_from(size_of::<libc::ucred>()).ok()?;
    // SAFETY: the kernel writes at most `size` bytes, the size of
    // what `said` is, and the socket is open while it is borrowed.
    let got = unsafe {
        libc::getsockopt(
            caller.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut said).cast(),
            &raw mut size,
        )
    };
    u32::try_from(said.pid)
        .ok()
        .filter(|pid| got == 0 && *pid > 0)
}

/// The process at the other end of `caller`, which nothing here
/// asks of this kernel.
#[cfg(not(target_os = "linux"))]
pub(crate) fn peer(_: &UnixStream) -> Option<u32> {
    None
}

/// What came of asking a portal's door.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Its window shows the cell, or is opening it.
    Shown,
    /// Its window, or its door, refused, and says why.
    Refused(String),
    /// Its door answered that its window said nothing of the cell,
    /// or in a word this doesn't know, and why is said: the cell
    /// may be shown by another.
    Unanswered(String),
    /// No portal answered at that door, and why is said.
    NoDoor(String),
}

/// Asks the portal of the process `pid`, by its door under the
/// login's runtime `folder`, to show the cell at `address`, and
/// waits `patience` on each of its steps.
#[must_use]
pub fn ask(folder: &Path, pid: u32, address: &str, patience: Duration) -> Reply {
    let socket = folder.join(FOLDER).join(pid.to_string());
    let said = UnixStream::connect(socket).and_then(|mut door| {
        door.set_write_timeout(Some(patience))?;
        door.set_read_timeout(Some(patience))?;
        door.write_all(format!("{SHOW}{address}\n").as_bytes())?;
        let mut said = String::new();
        door.take(1024).read_to_string(&mut said)?;
        Ok(said)
    });
    match said.as_deref().map(str::trim_end) {
        Ok("shown") => Reply::Shown,
        Ok(said) => match (said.strip_prefix(REFUSED), said.strip_prefix(UNANSWERED)) {
            (Some(why), _) => Reply::Refused(why.to_owned()),
            (_, Some(why)) => Reply::Unanswered(why.to_owned()),
            // A word a door of a later day says is no refusal either.
            _ => Reply::Unanswered("it said nothing this understands".to_owned()),
        },
        Err(why) => Reply::NoDoor(why.to_string()),
    }
}

/// What the program of the process `pid` is called, where this
/// kernel says: for the journal's line of who asked.
#[must_use]
pub fn called(pid: u32) -> Option<String> {
    // A process gone by now, or a kernel that keeps no such file, has
    // no name to say: the journal then says its number alone.
    let said = fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    let plain = |letter: &char| letter.is_ascii_graphic();
    let name: String = said.trim().chars().filter(plain).take(32).collect();
    (!name.is_empty()).then_some(name)
}

#[cfg(test)]
mod tests;
